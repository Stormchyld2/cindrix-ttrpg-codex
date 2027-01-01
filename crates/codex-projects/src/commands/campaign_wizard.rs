//! Tauri boundary for the local-file New Campaign Wizard seeder.

use std::path::PathBuf;
use uuid::Uuid;

use crate::campaign_wizard::{self, NewCampaignInput, NewCampaignProject};
use crate::project_registry;

pub fn create_new_campaign(
    input: NewCampaignInput,
    data: &std::path::Path,
) -> Result<NewCampaignProject, String> {
    let created = campaign_wizard::create_campaign(&input)?;
    let id = Uuid::parse_str(&created.manifest.project_id)
        .map_err(|e| format!("Invalid new campaign identity: {e}"))?;
    // The campaign is already durable on disk. Register its verified location
    // so Home and reopen work without SQLite.
    project_registry::remember(data, id, &PathBuf::from(&created.paths.root))?;
    Ok(created)
}

#[derive(Clone, Debug, serde::Serialize)]
pub struct CampaignDashboardSummary {
    pub ruleset: String,
    pub edition: Option<String>,
    pub starting_level: Option<String>,
    pub party_name: Option<String>,
    pub expected_players: Option<String>,
    pub play_mode: String,
    pub session_schedule: Option<String>,
    pub sessions_planned: usize,
    pub sessions_logged: usize,
    pub adventure_records: usize,
    pub encounters: usize,
    pub npcs: usize,
    pub world_entries: usize,
    pub latest_session_plan: Option<String>,
    /// What the Campaign Builder wrote into the overview and the locations: read back, never guessed.
    pub premise: String,
    pub start_date: String,
    pub starting_location: String,
    pub player_characters: usize,
}

/// The text under a `## Heading` of a document body, up to the next heading.
fn section_text(body: &str, heading: &str) -> String {
    let mut on = false;
    let mut out = Vec::new();
    for line in body.lines() {
        if let Some(h) = line.strip_prefix("## ") { if on { break; } on = h.trim().eq_ignore_ascii_case(heading); continue; }
        if on { out.push(line); }
    }
    out.join("\n").trim().to_string()
}

fn markdown_files(root: &std::path::Path, folder: &str) -> Result<Vec<std::path::PathBuf>, String> {
    let base = root.join(folder);
    if !base.exists() { return Ok(Vec::new()); }
    let mut files = Vec::new();
    for entry in walkdir::WalkDir::new(base).follow_links(false).max_depth(12) {
        let entry = entry.map_err(|e| format!("Cannot read campaign folder {folder}: {e}"))?;
        if entry.file_type().is_file()
            && entry.path().extension().and_then(|s| s.to_str())
                .map(|s| s.eq_ignore_ascii_case("md")).unwrap_or(false) {
            files.push(entry.path().to_path_buf());
        }
    }
    files.sort();
    Ok(files)
}

/// Read actual campaign YAML and file-backed records without manuscript metrics.
pub fn get_campaign_dashboard_summary(
    project_root: String,
) -> Result<CampaignDashboardSummary, String> {
    let root = std::path::PathBuf::from(project_root);
    if !root.is_absolute() { return Err("Campaign path must be absolute.".into()); }
    let campaign = campaign_wizard::read_campaign_manifest(&root)?;
    let plans = markdown_files(&root, "Sessions/Session Plans")?;
    let latest_session_plan = plans.last()
        .and_then(|p| p.file_stem().and_then(|s| s.to_str()))
        .map(str::to_string);
    let overview = crate::document::service::read_document(&root, std::path::Path::new(campaign_wizard::OVERVIEW_PATH)).ok();
    let meta_text = |d: &crate::document::service::CatalystDocument, k: &str| d.metadata.get(k).and_then(|v| v.as_str()).unwrap_or("").to_string();
    let mut starting_location = String::new();
    for f in markdown_files(&root, "Worldbuilding/Settlements & Locations")? {
        let Ok(rel) = f.strip_prefix(&root) else { continue };
        if let Ok(d) = crate::document::service::read_document(&root, rel) {
            if d.metadata.get("starting_location").and_then(|v| v.as_bool()) == Some(true) { starting_location = d.title.clone().unwrap_or_else(|| f.file_stem().and_then(|s| s.to_str()).unwrap_or("").to_string()); break; }
        }
    }
    let player_characters = markdown_files(&root, "Characters/Player Characters")?.iter().filter(|p| !p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.eq_ignore_ascii_case("README.md"))).count();
    Ok(CampaignDashboardSummary {
        premise: overview.as_ref().map(|d| section_text(&d.body, "Campaign Summary")).unwrap_or_default(),
        start_date: overview.as_ref().map(|d| meta_text(d, "start_date")).unwrap_or_default(),
        starting_location,
        player_characters,
        ruleset: campaign.rules.custom_system_name
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| campaign.rules.pack_id.clone()),
        edition: campaign.rules.edition,
        starting_level: campaign.rules.starting_level,
        party_name: campaign.party.name,
        expected_players: campaign.party.expected_players,
        play_mode: campaign.play.mode,
        session_schedule: campaign.play.schedule,
        sessions_planned: plans.len(),
        sessions_logged: markdown_files(&root, "Sessions/Session Logs")?.len(),
        adventure_records: markdown_files(&root, "Adventures")?.len(),
        encounters: markdown_files(&root, "Encounters")?.len(),
        npcs: markdown_files(&root, "Characters/Non-Player Characters")?.len(),
        world_entries: markdown_files(&root, "Worldbuilding")?.len(),
        latest_session_plan,
    })
}

/// Campaign Settings: title (project.yaml) and table configuration (campaign.yaml).
pub fn get_campaign_settings(project_root: String) -> Result<campaign_wizard::CampaignSettings, String> {
    let root = PathBuf::from(project_root);
    if !root.is_absolute() { return Err("Campaign path must be absolute.".into()); }
    campaign_wizard::read_campaign_settings(&root)
}

pub fn update_campaign_settings(
    project_root: String,
    settings: campaign_wizard::CampaignSettings,
) -> Result<campaign_wizard::CampaignSettings, String> {
    let root = PathBuf::from(project_root);
    if !root.is_absolute() { return Err("Campaign path must be absolute.".into()); }
    campaign_wizard::write_campaign_settings(&root, &settings)?;
    campaign_wizard::read_campaign_settings(&root)
}
