//! The campaign on paper: what to print so the game can go on without a computer.
//!
//! Everything printed is a Markdown page of the campaign folder (or a page made here from the table record, which is still
//! JSON), gathered in the order a table needs it: the rules in force, the party, the people, the world, the adventures and
//! the sessions, with the forms to fill in by hand. Nothing here is the only copy of anything: the pages are read, never
//! changed, and what is made here is a projection that is made again whenever it is asked for. Whether something was printed
//! is kept in a small cache (`Exports & Print/.print-state.json`); deleting it loses no gameplay information.
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use serde::Serialize;
use serde_json::Value as Json;
use walkdir::WalkDir;

use crate::document::service::{create_document, read_document, save_document};

type Result<T> = std::result::Result<T, String>;

const OUT: &str = "Exports & Print/Campaign Package";
const STATE: &str = "Exports & Print/.print-state.json";
/// Folders in the order of the table, and what to call each part of the package.
const ORDER: &[(&str, &str)] = &[
    ("Rules & Mechanics", "House rules and rules references"),
    ("Characters/Player Characters", "The party"),
    ("Characters/Non-Player Characters", "People"),
    ("Creatures & Monsters", "Creatures"),
    ("Worldbuilding", "The world"),
    ("Adventures", "Adventures"),
    ("Encounters", "Encounters"),
    ("Sessions", "Sessions"),
];
const LEFT_OUT: &[&str] = &["Exports & Print", "Records", "Character Templates", "Portraits & Tokens", ".catalyst"];

#[derive(Serialize, Debug)]
pub struct Section { pub title: String, pub pages: Vec<String> }
#[derive(Serialize, Debug)]
pub struct Plan {
    pub mode: String,
    pub pages: Vec<String>,
    pub sections: Vec<Section>,
    /// Pages made here from other records, each made again on every request.
    pub generated: Vec<String>,
    pub note: String,
}

fn stamp(p: &Path) -> u64 {
    fs::metadata(p).and_then(|m| m.modified()).ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_millis() as u64)
}
fn slashed(p: &Path) -> String { p.to_string_lossy().replace('\\', "/") }

fn last_printed(root: &Path) -> u64 {
    fs::read_to_string(root.join(STATE)).ok().and_then(|t| serde_json::from_str::<Json>(&t).ok()).and_then(|v| v["printed"].as_u64()).unwrap_or(0)
}
/// Say that everything up to now was printed. A cache of the printing only.
pub fn mark_printed(root: &Path) -> Result<u64> {
    let now = std::time::SystemTime::now().duration_since(UNIX_EPOCH).map_err(|e| e.to_string())?.as_millis() as u64;
    let file = root.join(STATE);
    if let Some(dir) = file.parent() { fs::create_dir_all(dir).map_err(|e| e.to_string())?; }
    fs::write(&file, serde_json::json!({ "printed": now, "note": "A cache of when the campaign was last printed. It can be deleted." }).to_string()).map_err(|e| e.to_string())?;
    Ok(now)
}

// ── Pages made here ────────────────────────────────────────────────────────

fn write_page(root: &Path, name: &str, title: &str, body: &str) -> Result<String> {
    let rel = Path::new(OUT).join(format!("{name}.md"));
    if root.join(&rel).is_file() {
        let mut doc = read_document(root, &rel)?;
        doc.title = Some(title.into());
        doc.body = body.into();
        let hash = doc.source_hash.clone();
        save_document(root, &doc, Some(&hash))?;
    } else {
        let mut doc = create_document(root, &rel, "note", Some(title), body)?;
        doc.metadata.insert("generated".into(), serde_yaml::Value::Bool(true));
        save_document(root, &doc, None)?;
    }
    Ok(slashed(&rel))
}

fn scalar(v: &Json) -> Option<String> {
    match v {
        Json::String(s) if !s.trim().is_empty() => Some(s.trim().replace('\n', " ")),
        Json::Number(n) => Some(n.to_string()),
        Json::Bool(b) => Some(if *b { "yes".into() } else { "no".into() }),
        _ => None,
    }
}
fn label(k: &str) -> String {
    let mut out = String::new();
    for (i, c) in k.chars().enumerate() {
        if c.is_uppercase() && i > 0 { out.push(' '); out.push(c.to_ascii_lowercase()); } else if i == 0 { out.extend(c.to_uppercase()); } else { out.push(c); }
    }
    out
}
fn name_of(o: &Json) -> String {
    for k in ["name", "title", "label", "summary"] { if let Some(s) = o.get(k).and_then(scalar) { return s; } }
    "(unnamed)".into()
}
fn facts(o: &serde_json::Map<String, Json>, players_only: bool, out: &mut String) {
    for (k, v) in o {
        if matches!(k.as_str(), "id" | "name" | "title" | "personId" | "personKey") { continue; }
        if players_only && matches!(k.as_str(), "notes" | "gmNotes" | "secret" | "secrets") { continue; }
        if let Some(s) = scalar(v) { out.push_str(&format!("- {}: {s}\n", label(k))); }
        else if let Json::Array(a) = v { if !a.is_empty() { out.push_str(&format!("- {}: {} entries\n", label(k), a.len())); } }
    }
}

/// The table record (`Records/campaign.json`), which is still JSON, written out as text that can be read and filled in by hand.
fn table_record(root: &Path, for_players: bool) -> Result<String> {
    let text = fs::read_to_string(root.join("Records/campaign.json")).unwrap_or_default();
    let mut v: Json = serde_json::from_str(&text).unwrap_or(Json::Null);
    if let Some(c) = v.get("campaign").cloned() { v = c; }
    let Some(root_obj) = v.as_object() else {
        return Ok("This campaign has no table record yet. Use the forms at the end of the package.\n".into());
    };
    let mut out = String::from("Generated from the campaign's table record each time the package is made. Change the record in the program, or write on the printed page and enter it later.\n\n");
    for key in ["sessions", "pcs", "npcs", "locations", "factions", "clues", "threads", "handouts", "prep", "encounters", "trackers", "resources"] {
        let Some(Json::Array(items)) = root_obj.get(key) else { continue };
        let items: Vec<&Json> = items.iter().filter(|i| !(for_players && matches!(i.get("visibility").and_then(|x| x.as_str()), Some("gm") | Some("gm-only")))).collect();
        if items.is_empty() { continue; }
        out.push_str(&format!("## {}\n\n", match key { "pcs" => "Party list".to_string(), "npcs" => "NPCs".into(), other => label(other) }));
        for i in items {
            out.push_str(&format!("### {}\n\n", name_of(i)));
            if let Some(o) = i.as_object() { facts(o, for_players, &mut out); }
            out.push('\n');
        }
    }
    if let Some(Json::Object(c)) = root_obj.get("calendar") {
        out.push_str("## Calendar\n\n");
        facts(c, for_players, &mut out);
        out.push('\n');
    }
    Ok(out)
}

fn rules_in_force(root: &Path) -> String {
    let mut out = String::from("The rules this campaign runs on. Each is an independent document with its own version: keep the version that is written here with the printed copy.\n\n");
    match crate::campaign_wizard::read_campaign_manifest(root) {
        Ok(c) => {
            out.push_str(&format!("- Rules pack: {}{}\n", c.rules.custom_system_name.clone().filter(|s| !s.trim().is_empty()).unwrap_or(c.rules.pack_id.clone()), if c.rules.pack_version.is_empty() { String::new() } else { format!(" (version {})", c.rules.pack_version) }));
            if let Some(e) = &c.rules.edition { out.push_str(&format!("- Edition: {e}\n")); }
            if let Some(l) = &c.rules.starting_level { out.push_str(&format!("- Starting level: {l}\n")); }
            if let Some(d) = &c.rules.difficulty { out.push_str(&format!("- Difficulty: {d}\n")); }
            if let Some(m) = &c.rules.house_rules_mode { out.push_str(&format!("- House rules: {m}\n")); }
            out.push_str(&format!("- Play mode: {}; dice: {}\n", c.play.mode, c.play.dice));
        }
        Err(_) => out.push_str("- The campaign file that names the rules could not be read.\n"),
    }
    out.push_str("\nThe rulebook itself is the library named above. Print the parts you need from the Rules Library, or keep the book at the table. Automatic features of the program (roll tables, countdowns, calendar) each have a by-hand equivalent: roll the dice on the table's own table, tick the countdown on the form, write the date on the session log.\n");
    out
}

const FORMS: &str = "Blank forms to copy. Nothing here adds a rule: these only give a place to write what the game already asks you to keep.\n\n\
## Session log\n\n| Date in the game | Date at the table | Who was there | What happened | Open threads |\n| --- | --- | --- | --- | --- |\n|  |  |  |  |  |\n|  |  |  |  |  |\n|  |  |  |  |  |\n\n\
## Order of play\n\n| Order | Name | Health now / max | Conditions | Notes |\n| --- | --- | --- | --- | --- |\n|  |  |  |  |  |\n|  |  |  |  |  |\n|  |  |  |  |  |\n|  |  |  |  |  |\n\n\
## Countdowns\n\n| Countdown | Steps | Ticked | What happens at the end |\n| --- | --- | --- | --- |\n|  |  |  |  |\n|  |  |  |  |\n\n\
## Goods and funds\n\n| Who | Item | How many | Where it is | Funds |\n| --- | --- | --- | --- | --- |\n|  |  |  |  |  |\n|  |  |  |  |  |\n\n\
## People met\n\n| Name | Who they are | Where | What they want | Attitude |\n| --- | --- | --- | --- | --- |\n|  |  |  |  |  |\n|  |  |  |  |  |\n\n\
## Clues and objectives\n\n| Clue or objective | Found or done | Who knows | Leads to |\n| --- | --- | --- | --- |\n|  |  |  |  |\n|  |  |  |  |\n\n\
## Character sheet\n\nWrite the sheet by the open rules' own character sheet form, in the Printable Forms of the program, or on this page:\n\n| Name | Player | Concept |\n| --- | --- | --- |\n|  |  |  |\n\n| Attribute | Score |\n| --- | --- |\n|  |  |\n|  |  |\n\n| Skill | Rating |\n| --- | --- |\n|  |  |\n|  |  |\n";

fn included(root: &Path, rel: &Path) -> bool {
    let first = rel.components().next().map(|c| c.as_os_str().to_string_lossy().into_owned()).unwrap_or_default();
    if LEFT_OUT.iter().any(|l| first == *l) { return false; }
    let shown = slashed(rel);
    if LEFT_OUT.iter().any(|l| shown.contains(&format!("/{l}/"))) { return false; }
    rel.file_name().is_some_and(|n| !n.eq_ignore_ascii_case("README.md")) && root.join(rel).is_file()
}

/// Make the pages of a package and say which pages, in what order, make it up. `mode` is `complete` or `updates`.
pub fn prepare(root: &Path, mode: &str, for_players: bool) -> Result<Plan> {
    if mode != "complete" && mode != "updates" {
        return Err("The package is either the complete campaign or the updates since it was last printed.".into());
    }
    let since = if mode == "updates" { last_printed(root) } else { 0 };
    let mut generated = vec![];
    generated.push(write_page(root, "1 Rules in force", "Rules in force", &rules_in_force(root))?);
    let record = table_record(root, for_players)?;
    generated.push(write_page(root, "2 Table record", "Table record", &record)?);
    generated.push(write_page(root, "9 Blank forms", "Blank forms", FORMS)?);

    let mut seen = BTreeSet::new();
    let mut sections = vec![Section { title: "Rules in force".into(), pages: vec![generated[0].clone()] }, Section { title: "Table record".into(), pages: vec![generated[1].clone()] }];
    let mut walk = |folder: &str, title: &str, sections: &mut Vec<Section>| {
        let base = root.join(folder);
        if !base.is_dir() { return; }
        let mut pages: Vec<String> = WalkDir::new(&base).follow_links(false).into_iter().filter_map(|e| e.ok())
            .filter(|e| e.file_type().is_file() && e.path().extension().is_some_and(|x| x.eq_ignore_ascii_case("md")))
            .filter_map(|e| e.path().strip_prefix(root).ok().map(|r| r.to_path_buf()))
            .filter(|r| included(root, r) && (since == 0 || stamp(&root.join(r)) > since))
            .map(|r| slashed(&r)).filter(|p| seen.insert(p.clone())).collect();
        pages.sort();
        if !pages.is_empty() { sections.push(Section { title: title.into(), pages }); }
    };
    for (folder, title) in ORDER { walk(folder, title, &mut sections); }
    // Anything else in the campaign folder that is a page.
    let mut others: Vec<String> = fs::read_dir(root).map_err(|e| e.to_string())?.filter_map(|e| e.ok()).filter(|e| e.path().is_dir()).map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| !LEFT_OUT.contains(&n.as_str()) && !n.starts_with('.') && !ORDER.iter().any(|(f, _)| f.split('/').next() == Some(n.as_str()))).collect();
    others.sort();
    for n in others { walk(&n, &n, &mut sections); }
    // Characters not under the two known folders.
    walk("Characters", "Other characters", &mut sections);
    sections.push(Section { title: "Blank forms".into(), pages: vec![generated[2].clone()] });
    let pages: Vec<PathBuf> = sections.iter().flat_map(|s| s.pages.iter().map(PathBuf::from)).collect();
    let pages: Vec<String> = pages.iter().map(|p| slashed(p)).collect();
    let note = if mode == "updates" {
        if since == 0 { "Nothing was printed before, so this is the complete campaign.".into() } else { format!("Pages changed since the campaign was last printed ({} of them), with the rules in force, the table record and the forms.", pages.len().saturating_sub(3)) }
    } else { "The complete campaign.".into() };
    Ok(Plan { mode: mode.into(), pages, sections, generated, note })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page(root: &Path, rel: &str, body: &str) {
        let mut doc = create_document(root, Path::new(rel), "note", Some(rel), body).unwrap();
        doc.metadata.insert("visibility".into(), serde_yaml::Value::String("gm-only".into()));
        save_document(root, &doc, None).unwrap();
    }

    #[test]
    fn a_package_gathers_the_campaign_in_the_order_of_the_table() {
        let t = tempfile::tempdir().unwrap();
        let root = t.path();
        fs::write(root.join("project.yaml"), "x").unwrap();
        page(root, "Characters/Player Characters/Kael.md", "Kael");
        page(root, "Worldbuilding/Settlements & Locations/Saltmere.md", "Saltmere");
        page(root, "Sessions/Session Logs/One.md", "One");
        page(root, "Exports & Print/Old.md", "Not part");
        fs::create_dir_all(root.join("Records")).unwrap();
        fs::write(root.join("Records/campaign.json"), r#"{"name":"Harbour","sessions":[{"name":"Session one","date":"Day 1"}],"trackers":[{"name":"Storm","steps":6,"visibility":"gm"},{"name":"Fair","steps":3}],"calendar":{"day":4}}"#).unwrap();
        let p = prepare(root, "complete", false).unwrap();
        let order: Vec<&str> = p.sections.iter().map(|s| s.title.as_str()).collect();
        assert_eq!(order, ["Rules in force", "Table record", "The party", "The world", "Sessions", "Blank forms"]);
        assert!(!p.pages.iter().any(|x| x.contains("Old.md")), "earlier exports are not printed again");
        let record = fs::read_to_string(root.join(OUT).join("2 Table record.md")).unwrap();
        assert!(record.contains("### Storm") && record.contains("### Session one") && record.contains("- Day: 4"), "{record}");
        let players = prepare(root, "complete", true).unwrap();
        assert_eq!(players.pages.len(), p.pages.len());
        assert!(!fs::read_to_string(root.join(OUT).join("2 Table record.md")).unwrap().contains("### Storm"), "a countdown for the gamemaster only is not on the players' copy");
        assert!(fs::read_to_string(root.join(OUT).join("9 Blank forms.md")).unwrap().contains("## Session log"));
    }

    #[test]
    fn updates_are_what_changed_since_the_last_printing_and_the_cache_is_not_the_record() {
        let t = tempfile::tempdir().unwrap();
        let root = t.path();
        page(root, "Characters/Player Characters/Kael.md", "Kael");
        let first = prepare(root, "updates", false).unwrap();
        assert!(first.pages.iter().any(|p| p.contains("Kael")) && first.note.contains("complete"));
        mark_printed(root).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(30));
        let none = prepare(root, "updates", false).unwrap();
        assert!(!none.pages.iter().any(|p| p.contains("Kael")), "{:?}", none.pages);
        page(root, "Characters/Player Characters/Lyra.md", "Lyra");
        let one = prepare(root, "updates", false).unwrap();
        assert!(one.pages.iter().any(|p| p.contains("Lyra")) && !one.pages.iter().any(|p| p.contains("Kael")));
        fs::remove_file(root.join(STATE)).unwrap();
        assert!(prepare(root, "updates", false).unwrap().pages.iter().any(|p| p.contains("Kael")), "without the cache everything is printed again; nothing is lost");
    }
}
