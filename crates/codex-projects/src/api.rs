//! The one door into project folders.
//!
//! A project is named by its id. Its folder is looked up in the registry and checked against the project's own
//! `project.yaml` on every call, so the interface never decides which folder is written to. Every operation takes and
//! gives JSON, which keeps the desktop shell a single thin command and lets tests use exactly what the interface uses.
use std::path::{Path, PathBuf};

use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::commands::{campaign_wizard as campaign, entity_templates as templates, link_resolver as links, manuscript_ops as writing, rpg_import, soundboard, story_development as world};
use crate::{arrange, canon_chronology, canon_continuity, canon_event, canon_store, dice_sessions, gm_screen, new_book_foundation, project_discovery, project_registry, records};

use crate::review::rounds;

type Result<T> = std::result::Result<T, String>;

/// What can be said of any project. A campaign has its own settings besides.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct ProjectSettings { title: String, author: String, genre: String, description: String, words: Option<i32>, pages: Option<i32> }

pub struct Projects {
    data: PathBuf,
}

fn arg<T: DeserializeOwned>(args: &Value, key: &str) -> Result<T> {
    serde_json::from_value(args.get(key).cloned().unwrap_or(Value::Null)).map_err(|e| format!("'{key}' is not valid: {e}"))
}
fn out<T: Serialize>(value: Result<T>) -> Result<Value> {
    serde_json::to_value(value?).map_err(|e| e.to_string())
}

/// Operations that only read. Anything else may have changed the folder.
pub fn reads_only(op: &str) -> bool {
    ["get_", "list_", "preview_", "review_", "load_", "resolve_", "analyze_", "reconstruct_"].iter().any(|p| op.starts_with(p))
}

impl Projects {
    pub fn new(data: impl Into<PathBuf>) -> Self {
        Self { data: data.into() }
    }

    /// The verified folder of a known project.
    pub fn root(&self, id: &str) -> Result<PathBuf> {
        let id = Uuid::parse_str(id).map_err(|_| "That project id is not valid.".to_string())?;
        let root = project_registry::lookup(&self.data, id)?.ok_or("That project's folder cannot be found. Open its folder again.")?;
        crate::copies::register(&root, self.data.join("project-copies").join(id.to_string()));
        Ok(root)
    }

    /// Add an existing project folder to the list.
    pub fn open_folder(&self, folder: &Path) -> Result<crate::models::Project> {
        let project = project_discovery::project_from_root(&folder.to_path_buf())?;
        project_registry::remember(&self.data, project.id, folder)?;
        Ok(project)
    }

    /// Operations that are not about one open project.
    pub fn call(&self, op: &str, a: &Value) -> Result<Value> {
        match op {
            "list_projects" => out(project_registry::list_projects_and_missing(&self.data)),
            "open_project_folder" => out(self.open_folder(&PathBuf::from(arg::<String>(a, "path")?.trim().trim_matches('"')))),
            "forget_project" => {
                let id = Uuid::parse_str(&arg::<String>(a, "id")?).map_err(|e| e.to_string())?;
                out(project_registry::forget(&self.data, id))
            }
            "create_game" => {
                let dest = PathBuf::from(arg::<String>(a, "path")?.trim().trim_matches('"'));
                let template = arg::<Option<String>>(a, "template")?.map(|t| PathBuf::from(t.trim().trim_matches('"'))).filter(|t| !t.as_os_str().is_empty());
                let inherited = arg::<Option<Vec<String>>>(a, "inherited")?.unwrap_or_default();
                crate::game_builder::create(crate::game_builder::NewGame { dest: &dest, name: &arg::<String>(a, "name")?, template: template.as_deref(), inherited })?;
                out(self.open_folder(&dest))
            }
            "adopt_game" => {
                let dest = PathBuf::from(arg::<String>(a, "path")?.trim().trim_matches('"'));
                crate::game_builder::adopt(&dest, arg::<Option<Vec<String>>>(a, "inherited")?.unwrap_or_default())?;
                out(self.open_folder(&dest))
            }
            "create_campaign" => out(campaign::create_new_campaign(arg(a, "input")?, &self.data)),
            "create_book" => {
                let made = new_book_foundation::create_new_book(&arg(a, "input")?)?;
                self.open_folder(Path::new(&made.paths.root))?;
                out(Ok(made))
            }
            "create_project" => {
                let project = project_discovery::create_file_project(&PathBuf::from(arg::<String>(a, "path")?), &arg::<String>(a, "title")?, &arg::<String>(a, "kind")?)?;
                project_registry::remember(&self.data, project.id, Path::new(project.project_root.as_deref().unwrap_or_default()))?;
                out(Ok(project))
            }
            "open_example" => out(self.open_folder(&crate::example_campaign::open_example(&PathBuf::from(arg::<String>(a, "folder")?.trim().trim_matches('"')))?)),
            "restore_backup" => {
                // An id is free when the folder that had it is gone.
                let taken = |id| project_registry::lookup(&self.data, id).ok().flatten().is_some_and(|f| f.join("project.yaml").is_file());
                out(self.open_folder(&crate::backup::restore(&arg::<String>(a, "file")?, &arg::<String>(a, "to")?, taken)?))
            }
            "get_author" => Ok(std::fs::read(self.data.join("author.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or(json!({ "name": "", "contact": "" }))),
            "save_author" => {
                let text = serde_json::to_vec_pretty(&json!({ "name": arg::<String>(a, "name")?, "contact": arg::<String>(a, "contact")? })).map_err(|e| e.to_string())?;
                std::fs::create_dir_all(&self.data).map_err(|e| e.to_string())?;
                out(crate::commands::staging::replace_file_atomically(&self.data.join("author.json"), |f| std::io::Write::write_all(f, &text).map_err(|e| e.to_string())))
            }
            "get_templates" => out(templates::get_entity_template_registry(&self.data)),
            "save_template" => out(templates::save_user_entity_template(&self.data, arg(a, "input")?)),
            "delete_template" => out(templates::delete_user_entity_template(&self.data, arg(a, "path")?)),
            _ => Err(format!("Unknown operation '{op}'.")),
        }
    }

    /// Operations on one project's folder.
    pub fn call_in(&self, id: &str, op: &str, a: &Value) -> Result<Value> {
        let folder = self.root(id)?;
        let data = self.data.as_path();
        let root = || folder.to_string_lossy().into_owned();
        let id = || id.to_string();
        let path = || arg::<String>(a, "path");
        let hash = || arg::<String>(a, "hash");
        let uuid = || Uuid::parse_str(&id()).map_err(|e| e.to_string());
        match op {
            // Campaign
            "get_campaign_summary" => out(campaign::get_campaign_dashboard_summary(root())),
            "get_campaign_settings" => out(campaign::get_campaign_settings(root())),
            "save_campaign_settings" => out(campaign::update_campaign_settings(root(), arg(a, "settings")?)),

            "get_project_settings" => out(crate::project_root::read_project_manifest(&folder)),
            "save_project_settings" => {
                let mut m = crate::project_root::read_project_manifest(&folder)?;
                let s: ProjectSettings = arg(a, "settings")?;
                let text = |v: String| Some(v.trim().to_string()).filter(|v| !v.is_empty());
                m.title = text(s.title).ok_or("Give the project a title.")?;
                (m.author_pen_name, m.genre, m.description) = (text(s.author), text(s.genre), text(s.description));
                (m.word_target, m.target_page_count) = (s.words.filter(|n| *n > 0), s.pages.filter(|n| *n > 0));
                m.modified_at = Some(chrono::Utc::now().to_rfc3339());
                out(crate::project_root::save_project_manifest(&folder, uuid()?, &m))
            }

            "make_backup" => out(crate::backup::make(&folder, &crate::project_root::read_project_manifest(&folder)?.title, &arg::<String>(a, "to")?)),

            // World documents
            "get_world" => out(world::get_story_development_index(root())),
            "get_folders" => out(templates::get_story_development_folders(root())),
            "create_folder" => out(templates::create_story_development_folder(root(), arg(a, "parent")?, arg(a, "name")?)),
            "get_document" => out(world::get_story_development_document(root(), path()?)),
            "adopt_document" => out(world::adopt_story_development_document(root(), path()?, hash()?)),
            "create_document" => out(templates::create_story_document_from_template(
                data,
                templates::CreateFromTemplateInput {
                    project_root: root(),
                    template_id: arg(a, "template")?,
                    destination_folder: arg(a, "folder")?,
                    title: arg(a, "title")?,
                    fields: a.get("fields").filter(|v| !v.is_null()).map_or(Ok(Default::default()), |_| arg(a, "fields"))?,
                },
            )),
            "save_field" => out(world::update_story_development_metadata(root(), path()?, arg(a, "key")?, arg(a, "value")?, hash()?)),
            "save_body" => out(world::update_story_development_body(root(), path()?, arg(a, "body")?, hash()?)),
            "save_source" => out(world::update_story_development_source(root(), path()?, arg(a, "source")?, hash()?)),
            "move_document" => {
                let to: String = arg(a, "to")?;
                let moved = world::move_story_development_document(root(), path()?, to.clone(), hash()?)?;
                crate::copies::moved(&folder, &path()?, &to);
                out(Ok(moved))
            }
            "delete_document" => out(world::delete_story_development_document(root(), path()?, hash()?)),
            "duplicate_document" => out(crate::archive::duplicate(&folder, Uuid::parse_str(&id()).map_err(|e| e.to_string())?, &path()?)),
            "archive_document" => out(crate::archive::archive(&folder, Uuid::parse_str(&id()).map_err(|e| e.to_string())?, &path()?, &hash()?)),
            "unarchive_document" => out(crate::archive::put_back(&folder, Uuid::parse_str(&id()).map_err(|e| e.to_string())?, &path()?, &hash()?)),
            "list_archive" => out(Ok(crate::archive::list(&folder))),
            "list_versions" => out(crate::history::versions(&folder, &path()?)),
            "get_version" => out(crate::history::version(&folder, &path()?, &arg::<String>(a, "version")?)),
            "restore_version" => {
                let text = crate::history::version(&folder, &path()?, &arg::<String>(a, "version")?)?;
                crate::copies::keep_now(&folder, &path()?, &folder.join(path()?))?;
                out(world::update_story_development_source(root(), path()?, text, hash()?))
            }
            "make_snapshot" => out(crate::history::make_snapshot(&folder, &arg::<String>(a, "name")?)),
            "list_snapshots" => out(crate::history::list_snapshots(&folder)),
            "get_snapshot" => out(crate::history::snapshot_files(&folder, &arg::<String>(a, "snapshot")?)),
            "get_snapshot_text" => out(crate::history::snapshot_text(&folder, &arg::<String>(a, "snapshot")?, &path()?)),
            "restore_snapshot" => out(crate::history::restore_snapshot(&folder, &arg::<String>(a, "snapshot")?, &arg::<Vec<String>>(a, "paths")?)),
            "delete_snapshot" => out(crate::history::delete_snapshot(&folder, &arg::<String>(a, "snapshot")?)),
            "list_trash" => out(world::list_story_development_trash(root())),
            "restore_trash" => out(world::restore_story_development_trash(root(), arg(a, "entry")?, hash()?)),
            "preview_template" => out(templates::preview_story_document_template(data, root(), path()?, arg(a, "template")?)),
            "apply_template" => out(templates::apply_story_document_template(data, root(), path()?, arg(a, "template")?, hash()?)),
            "resolve_link" => out(links::resolve_project_link(root(), arg(a, "query")?)),
            "get_backlinks" => out(links::get_project_backlinks(root(), arg(a, "id")?)),

            // Files left by an interrupted save
            "list_recovery" => out(world::list_document_recovery_candidates(root())),
            "preview_recovery" => out(world::preview_document_recovery_candidate(root(), path()?)),
            "review_recovery" => out(world::review_document_recovery_restore(root(), path()?)),
            "restore_recovery" => out(world::restore_document_recovery_candidate(root(), path()?, arg(a, "artifactHash")?, arg(a, "destinationHash")?)),

            // Canon and continuity
            "list_facts" => out(canon_store::list_facts(&folder).map(|v| v.into_iter().map(|r| json!({ "value": r.record, "hash": r.source_hash })).collect::<Vec<_>>())),
            "list_relationships" => out(canon_store::list_relationships(&folder).map(|v| v.into_iter().map(|r| json!({ "value": r.record, "hash": r.source_hash })).collect::<Vec<_>>())),
            "save_fact" => out(canon_store::save_fact(&folder, &arg(a, "value")?, arg::<Option<String>>(a, "hash")?.as_deref())),
            "save_relationship" => out(canon_store::save_relationship(&folder, &arg(a, "value")?, arg::<Option<String>>(a, "hash")?.as_deref())),
            "get_event_canon" => out(canon_event::read_event_canon(&folder, Path::new(&path()?))),
            "save_event_canon" => out(canon_event::save_event_canon(&folder, Path::new(&path()?), &arg(a, "value")?, &hash()?)),
            "analyze_continuity" => out(canon_continuity::analyze_project(&folder)),
            "reconstruct_state" => out(canon_chronology::reconstruct_from_project(&folder, &arg::<String>(a, "id")?, &arg::<String>(a, "date")?)),

            // Adventures and manuscript
            "get_outline" => out(writing::get_file_outline(root())),
            "start_outline" => out(writing::initialize_file_outline(root())),
            "save_outline" => out(writing::save_file_outline(root(), arg(a, "outline")?, hash()?)),
            "get_manuscript" => out(writing::get_write_projection(root(), id())),
            "create_chapter" => out(writing::create_file_chapter(root(), id(), arg(a, "title")?, arg(a, "synopsis")?)),
            "reorder_chapters" => out(writing::reorder_file_chapters(root(), id(), arg(a, "chapters")?)),
            "create_scene" => {
                let text = |k: &str| arg::<Option<String>>(a, k).map(Option::unwrap_or_default);
                out(writing::create_file_scene(root(), id(), arg(a, "chapter")?, arg(a, "title")?, text("synopsis")?, text("pov")?, text("location")?, text("purpose")?, text("reveal")?))
            }
            "rename_chapter" => out(arrange::rename_chapter(&folder, uuid()?, arg(a, "chapter")?, &arg::<String>(a, "title")?)),
            "rename_scene" => out(arrange::rename_scene(&folder, uuid()?, arg(a, "scene")?, &arg::<String>(a, "title")?)),
            "summarize" => out(arrange::summarize(&folder, uuid()?, arg(a, "id")?, &arg::<String>(a, "text")?)),
            "move_scene" => out(arrange::move_scene(&folder, uuid()?, arg(a, "scene")?, arg(a, "chapter")?, arg(a, "index")?)),
            "separate_scenes" => out(arrange::separate(&folder, uuid()?, arg(a, "chapter")?)),
            "archive_scene" => out(arrange::archive_scene(&folder, uuid()?, arg(a, "scene")?)),
            "save_scene_details" => out(writing::update_file_scene_metadata(root(), arg(a, "scene")?, arg(a, "details")?)),
            "save_chapter" => out(writing::save_file_chapter_prose(root(), id(), arg(a, "chapter")?, arg(a, "html")?, arg(a, "before")?)),
            "save_scene" => out(writing::save_file_scene_prose(root(), id(), arg(a, "scene")?, arg(a, "html")?, arg(a, "before")?)),
            "get_writing_stats" => out(writing::get_file_writing_stats(root(), id())),
            "get_chapter_files" => out(writing::get_chapter_files(root(), id())),
            "save_writing_goal" => out(writing::set_writing_goal(root(), arg(a, "words")?)),
            "reset_writing_session" => out(writing::reset_file_writing_session(root())),

            // Table
            // Game Builder
            "get_game" => out(crate::game_builder::read_config(&folder).and_then(|config| {
                let (docs, problems) = crate::game_builder::list(&folder)?;
                Ok(json!({ "config": config, "docs": docs, "problems": problems, "folders": crate::game_builder::DESIGNATED, "states": crate::game_builder::CANON_STATES, "verification": crate::game_builder::verify(&folder).ok() }))
            })),
            "get_game_verification" => out(crate::game_builder::verify(&folder)),
            "save_game_config" => out(crate::game_builder::save_config(&folder, arg(a, "config")?)),
            "create_game_doc" => out(crate::game_builder::create_doc(&folder, arg(a, "input")?)),
            "save_game_doc" => out(crate::game_builder::save_doc(&folder, &path()?, &arg::<String>(a, "title")?, &arg::<String>(a, "body")?, &hash()?)),
            "set_game_canon" => out(crate::game_builder::set_canon(&folder, &path()?, &arg::<String>(a, "state")?, &hash()?)),
            "promote_game_doc" => out(crate::game_builder::promote(&folder, &path()?, &arg::<String>(a, "to")?, &hash()?)),
            "rename_game_doc" => out(crate::game_builder::rename(&folder, &path()?, &arg::<String>(a, "to")?)),
            "remove_game_doc" => out(crate::game_builder::remove(&folder, &path()?, &hash()?)),
            // The campaign on paper
            "prepare_package" => out(crate::campaign_package::prepare(&folder, &arg::<String>(a, "mode")?, arg::<Option<bool>>(a, "forPlayers")?.unwrap_or(false))),
            "mark_package_printed" => out(crate::campaign_package::mark_printed(&folder)),
            "load_characters" => out(crate::character_documents::list(&folder)),
            "save_character" => out(crate::character_documents::save(&folder, arg(a, "input")?)),
            "remove_character" => out(crate::character_documents::remove(&folder, &arg::<String>(a, "path")?, &hash()?)),
            "load_legacy_people" => out(crate::character_documents::legacy_people(&folder)),
            "retire_legacy_people" => out(crate::character_documents::retire_legacy_people(&folder)),
            "load_records" => out(records::load(&folder)),
            "save_record" => out(records::save(&folder, &arg::<String>(a, "name")?, &arg::<String>(a, "text")?, &hash()?)),
            "load_options" => out(records::load_options(&folder)),
            "save_options" => out(records::save_options(&folder, &arg::<String>(a, "text")?, &hash()?)),
            "list_pictures" => out(records::list_pictures(&folder)),
            "save_picture" => out(records::save_picture(&folder, &arg::<String>(a, "id")?, &arg::<String>(a, "name")?, &arg::<String>(a, "kind")?, &arg::<String>(a, "data")?)),
            "load_gm_screen" => out(gm_screen::load_gm_screen(root())),
            "save_gm_screen" => out(gm_screen::save_gm_screen(root(), arg(a, "layout")?)),
            "list_audio" => out(soundboard::list_soundboard_audio(root())),
            "load_soundboard" => out(soundboard::load_soundboard_layout(root())),
            "save_soundboard" => out(soundboard::save_soundboard_layout(root(), arg(a, "layout")?)),
            "import_audio" => out(soundboard::import_soundboard_audio(root(), arg(a, "files")?)),
            "start_dice_session" => out(dice_sessions::start_dice_session(root(), arg(a, "title")?)),
            "append_roll" => out(dice_sessions::append_dice_roll(root(), arg(a, "session")?, arg(a, "roll")?)),
            "get_dice_session" => out(dice_sessions::get_dice_session_history(root(), arg(a, "session")?)),
            "list_dice_sessions" => out(dice_sessions::list_dice_sessions(root())),

            // Copies for others to read
            "list_exports" => out(crate::export::list(&folder)),
            "get_print" => out(crate::export::for_print(&folder, id(), &arg(a, "options")?)),
            "export" => out(crate::export::export(&folder, id(), &arg(a, "options")?)),

            // Readers of the manuscript, and comments
            "list_reviews" => out(rounds::list(&folder)),
            "send_review" => { let title = crate::project_root::read_project_manifest(&folder)?.title; out(rounds::send(&folder, &id(), &title, arg(a, "review")?)) }
            "return_review" => out(rounds::take_back(&folder, Path::new(path()?.trim().trim_matches('"')))),
            "decide_review" => out(rounds::decide(&folder, &arg::<String>(a, "review")?, &arg::<String>(a, "change")?, &arg::<String>(a, "decision")?)),
            "list_comments" => out(rounds::comments(&folder)),
            "save_comment" => out(rounds::save_comment(&folder, arg(a, "comment")?)),
            "delete_comment" => out(rounds::delete_comment(&folder, &arg::<String>(a, "comment")?)),

            // Import
            "preview_import" => out(rpg_import::preview_rpg_content_import(path()?, arg(a, "format")?)),
            "import" => out(rpg_import::apply_rpg_content_import(path()?, root(), arg(a, "format")?)),
            "preview_manuscript" => out(crate::manuscript_import::preview(Path::new(path()?.trim().trim_matches('"')))),
            "import_manuscript" => out(crate::manuscript_import::apply(data, &folder, &id(), Path::new(path()?.trim().trim_matches('"')))),
            _ => Err(format!("Unknown project operation '{op}'.")),
        }
    }

    pub fn audio(&self, id: &str, path: &str) -> Result<Vec<u8>> {
        crate::soundboard::read_audio_file(&self.root(id)?, path)
    }
    pub fn picture(&self, id: &str, path: &str) -> Result<Vec<u8>> {
        crate::story_development::read_story_asset(&self.root(id)?, Path::new(path))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn campaign(p: &Projects, folder: &Path) -> String {
        let made = p.call("create_campaign", &json!({ "input": { "project_root": folder, "name": "Ash Road", "setup_mode": "quick-start", "rules": { "pack_id": "cindrix-foundation" } } })).unwrap();
        made["manifest"]["project_id"].as_str().unwrap().to_string()
    }

    #[test]
    fn a_campaign_is_made_filled_and_found_again() {
        let (data, holder) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let p = Projects::new(data.path());
        let id = campaign(&p, &holder.path().join("Ash Road"));
        let doc = p.call_in(&id, "create_document", &json!({ "template": "empty", "folder": "Worldbuilding", "title": "Salt Gate" })).unwrap();
        let path = doc["relative_path"].as_str().unwrap();
        let saved = p.call_in(&id, "save_body", &json!({ "path": path, "body": "A gate of salt.", "hash": doc["source_hash"] })).unwrap();
        assert!(p.call_in(&id, "save_body", &json!({ "path": path, "body": "lost", "hash": doc["source_hash"] })).is_err(), "an old copy never overwrites");
        let again = Projects::new(data.path());
        assert_eq!(again.call_in(&id, "get_document", &json!({ "path": path })).unwrap()["body"], saved["body"]);
        assert_eq!(again.call("list_projects", &Value::Null).unwrap()[0]["name"], "Ash Road");
        assert_eq!(again.call_in(&id, "get_campaign_summary", &Value::Null).unwrap()["world_entries"], 1);
        // Trash and back.
        again.call_in(&id, "delete_document", &json!({ "path": path, "hash": saved["source_hash"] })).unwrap();
        let bin = again.call_in(&id, "list_trash", &Value::Null).unwrap();
        again.call_in(&id, "restore_trash", &json!({ "entry": bin[0]["entry_id"], "hash": bin[0]["source_hash"] })).unwrap();
        assert!(again.call_in(&id, "get_document", &json!({ "path": path })).is_ok());
    }

    #[test]
    fn a_note_from_another_program_becomes_a_page_without_losing_anything() {
        let (data, holder) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let root = holder.path().join("C");
        let p = Projects::new(data.path());
        let id = campaign(&p, &root);
        for (name, text) in [("Plain.md", "# The quay\n\nWet *stone*.\n"), ("Own.md", "---\ntags: [sea]   # mine\naliases:\n- Quay\n---\nWet.\n"), ("Windows.md", "---\r\nmood: grim\r\n---\r\nWet.\r\n"), ("Empty.md", "")] {
            let path = format!("Worldbuilding/{name}");
            std::fs::write(root.join(&path), text).unwrap();
            assert!(p.call_in(&id, "get_document", &json!({ "path": path })).is_err());
            assert!(p.call_in(&id, "adopt_document", &json!({ "path": path, "hash": "old" })).is_err());
            assert_eq!(std::fs::read_to_string(root.join(&path)).unwrap(), text);
            let hash = crate::review::integrity::sha256_hex(text.as_bytes());
            let d = p.call_in(&id, "adopt_document", &json!({ "path": path, "hash": hash })).unwrap();
            let now = std::fs::read_to_string(root.join(&path)).unwrap();
            // Taking out what was put in gives back the note, to the letter.
            let end = if text.contains('\r') { "\r\n" } else { "\n" };
            let put = format!("catalyst:{end}  type: note{end}  id: {}{end}", d["id"].as_str().unwrap());
            let rest = now.replacen(&put, "", 1);
            assert_eq!(rest.strip_prefix("---\n---\n\n").unwrap_or(&rest), text);
            assert!(p.call_in(&id, "adopt_document", &json!({ "path": path, "hash": d["source_hash"] })).is_err(), "only once");
            assert!(p.call_in(&id, "save_source", &json!({ "path": path, "source": format!("{now}More."), "hash": d["source_hash"] })).is_ok());
        }
    }

    #[test]
    fn nothing_outside_the_project_can_be_read_or_written() {
        let (data, holder) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        std::fs::write(holder.path().join("secret.md"), "---\ntitle: x\n---\n").unwrap();
        let p = Projects::new(data.path());
        let id = campaign(&p, &holder.path().join("C"));
        for path in ["../secret.md", "/etc/hosts", "Worldbuilding/../../secret.md"] {
            assert!(p.call_in(&id, "get_document", &json!({ "path": path })).is_err(), "{path}");
            assert!(p.picture(&id, path).is_err() && p.audio(&id, path).is_err(), "{path}");
        }
        for folder in ["..", "../out", "Assets"] {
            assert!(p.call_in(&id, "create_document", &json!({ "template": "empty", "folder": folder, "title": "x" })).is_err(), "{folder}");
        }
        assert!(p.call_in(&Uuid::new_v4().to_string(), "get_world", &Value::Null).is_err());
    }

    #[test]
    fn a_campaign_whose_folder_is_gone_does_not_hide_the_others() {
        let (data, holder) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let p = Projects::new(data.path());
        campaign(&p, &holder.path().join("One"));
        campaign(&p, &holder.path().join("Two"));
        std::fs::remove_dir_all(holder.path().join("One")).unwrap();
        std::fs::write(holder.path().join("Two/project.yaml"), "not: [valid").unwrap();
        let list = p.call("list_projects", &Value::Null).unwrap();
        assert_eq!(list.as_array().unwrap().len(), 2);
        assert!(list.as_array().unwrap().iter().all(|x| x["problem"].is_string()));
    }

    #[test]
    fn prose_goes_to_its_chapter_and_back_without_losing_marks_or_another_programs_change() {
        let (data, home) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let p = Projects::new(data.path());
        let made = p.call("create_project", &json!({ "path": home.path().join("Tide"), "title": "Tide", "kind": "novel" })).unwrap();
        let id = made["id"].as_str().unwrap();
        let m = p.call_in(id, "create_chapter", &json!({ "title": "The Bell", "synopsis": "" })).unwrap();
        let chapter = m["chapters"][0]["id"].as_str().unwrap().to_string();
        let html = "<p>It <strong>rang</strong> <em>twice</em>.</p><hr><p style=\"text-align: center\"><u>Later</u></p>";
        let save = |html: &str, before: &str| p.call_in(id, "save_chapter", &json!({ "chapter": chapter, "html": html, "before": before }));
        let shown = |m: &Value| m["scenes_by_chapter"][&chapter].as_array().unwrap().iter().map(|s| s["prose"].as_str().unwrap()).filter(|s| !s.is_empty()).collect::<Vec<_>>().join("<hr>");
        assert_eq!(shown(&save(html, "").unwrap()), html);
        assert_eq!(shown(&save(html, html).unwrap()), html, "a second save changes nothing");
        let files = p.call_in(id, "get_chapter_files", &json!({})).unwrap();
        let path = home.path().join("Tide").join(files[0]["path"].as_str().unwrap());
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("It **rang** *twice*."), "{text}");
        std::fs::write(&path, text.replace("twice", "once")).unwrap();
        assert!(save("<p>mine</p>", html).unwrap_err().contains("another program"));
        let now = shown(&p.call_in(id, "get_manuscript", &json!({})).unwrap());
        std::fs::write(&path, std::fs::read_to_string(&path).unwrap() + "\n| a | b |\n|---|---|\n| 1 | 2 |\n").unwrap();
        assert_eq!(p.call_in(id, "get_chapter_files", &json!({})).unwrap()[0]["not_editable"], json!(["a table"]));
        assert!(save("<p>mine</p>", &shown(&p.call_in(id, "get_manuscript", &json!({})).unwrap())).unwrap_err().contains("a table"));
        assert!(now.contains("once") && std::fs::read_to_string(&path).unwrap().contains("| 1 | 2 |"));
        assert_eq!(p.call_in(id, "get_writing_stats", &json!({})).unwrap()["today_words"], 4);
    }

    #[test]
    fn operations_that_read_are_named_so() {
        for op in ["get_world", "list_trash", "preview_import", "load_soundboard"] { assert!(reads_only(op)); }
        for op in ["save_body", "import", "create_document", "start_outline", "move_document", "delete_document", "restore_trash", "append_roll"] { assert!(!reads_only(op)); }
    }

    #[test]
    fn chapters_are_copied_set_aside_and_brought_back_with_their_plan() {
        let (data, home) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let p = Projects::new(data.path());
        let made = p.call("create_project", &json!({ "path": home.path().join("Tide"), "title": "Tide", "kind": "novel" })).unwrap();
        let id = made["id"].as_str().unwrap();
        let go = |op: &str, a: Value| p.call_in(id, op, &a).unwrap_or_else(|e| panic!("{op}: {e}"));
        for t in ["One", "Two", "Three"] { go("create_chapter", json!({ "title": t, "synopsis": "" })); }
        go("create_scene", json!({ "chapter": "Two", "title": "The Gate", "synopsis": "It opens." }));
        let m = go("get_manuscript", Value::Null);
        let titles = |m: &Value| m["chapters"].as_array().unwrap().iter().map(|c| c["title"].as_str().unwrap().to_string()).collect::<Vec<_>>();
        let two = m["chapters"][1]["id"].as_str().unwrap().to_string();
        let scene = m["scenes_by_chapter"][&two][0]["id"].as_str().unwrap().to_string();
        go("save_scene", json!({ "scene": scene, "html": "<p>The gate opened.</p>", "before": null }));
        // An outline with a plotline on the scene.
        let o = go("start_outline", Value::Null);
        let mut plan = o["outline"].clone();
        let line = Uuid::new_v4().to_string();
        plan["plotlines"] = json!([{ "id": line, "title": "Salt" }]);
        plan["chapters"][1]["scenes"][0]["plotline_ids"] = json!([line]);
        go("save_outline", json!({ "outline": plan, "hash": o["source_hash"] }));

        let world = |t: &str| { let w = go("get_document", json!({ "path": t })); (w["relative_path"].as_str().unwrap().to_string(), w["source_hash"].as_str().unwrap().to_string()) };
        let (path, hash) = world("Manuscript/Chapter 02 - Two.md");
        let copy = go("duplicate_document", json!({ "path": path }));
        let m = go("get_manuscript", Value::Null);
        assert_eq!(titles(&m), ["One", "Two", "Two (copy)", "Three"]);
        assert_eq!(copy, "Manuscript/Chapter 02 - Two (copy).md");
        let new = m["chapters"][2]["id"].as_str().unwrap();
        assert_eq!(m["scenes_by_chapter"][new][0]["prose"], "<p>The gate opened.</p>");
        assert_ne!(m["scenes_by_chapter"][new][0]["id"], scene.as_str());

        let at = go("archive_document", json!({ "path": path, "hash": hash }));
        assert_eq!(at, "Archive/Manuscript/Chapter 02 - Two.md");
        assert_eq!(titles(&go("get_manuscript", Value::Null)), ["One", "Two (copy)", "Three"]);
        let o = go("get_outline", Value::Null);
        assert_eq!(o["outline"]["chapters"].as_array().unwrap().len(), 3);
        assert_eq!(o["outline"]["set_aside"][0]["scenes"][0]["plotline_ids"][0], line.as_str());
        let list = go("list_archive", Value::Null);
        assert_eq!((list.as_array().unwrap().len(), list[0]["title"].as_str()), (1, Some("Two")));
        // The outline can be changed again, with the archived chapter away.
        go("save_outline", json!({ "outline": o["outline"], "hash": o["source_hash"] }));
        go("unarchive_document", json!({ "path": at, "hash": list[0]["hash"] }));
        let m = go("get_manuscript", Value::Null);
        assert_eq!(titles(&m), ["One", "Two", "Two (copy)", "Three"]);
        assert!(m["scenes_by_chapter"][&two][0]["prose"] == "<p>The gate opened.</p>");
        let o = go("get_outline", Value::Null);
        assert!(o["outline"].get("set_aside").is_none());
        let back = o["outline"]["chapters"].as_array().unwrap().iter().find(|c| c["id"] == two.as_str()).unwrap().clone();
        assert_eq!(back["scenes"][0]["plotline_ids"][0], line.as_str());
        // The order chosen in Writing holds, with an outline too.
        let ids: Vec<Value> = ["One", "Two", "Three", "Two (copy)"].iter().map(|t| m["chapters"].as_array().unwrap().iter().find(|c| c["title"] == *t).unwrap()["id"].clone()).collect();
        assert_eq!(titles(&go("reorder_chapters", json!({ "chapters": ids }))), ["One", "Two", "Three", "Two (copy)"]);
    }

    #[test]
    fn an_earlier_version_can_be_read_and_brought_back_also_after_a_move() {
        let (data, holder) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let p = Projects::new(data.path());
        let id = campaign(&p, &holder.path().join("C"));
        let go = |op: &str, a: Value| p.call_in(&id, op, &a).unwrap_or_else(|e| panic!("{op}: {e}"));
        let d = go("create_document", json!({ "template": "empty", "folder": "Worldbuilding", "title": "Gate" }));
        let d = go("save_body", json!({ "path": d["relative_path"], "body": "Salt.", "hash": d["source_hash"] }));
        let d = go("move_document", json!({ "path": d["relative_path"], "to": "Worldbuilding/Door.md", "hash": d["source_hash"] }));
        let path = "Worldbuilding/Door.md";
        let v = go("list_versions", json!({ "path": path }));
        assert_eq!(v.as_array().unwrap().len(), 1);
        let old = go("get_version", json!({ "path": path, "version": v[0]["id"] }));
        assert!(!old.as_str().unwrap().contains("Salt."));
        assert!(p.call_in(&id, "restore_version", &json!({ "path": path, "version": v[0]["id"], "hash": "stale" })).is_err());
        let back = go("restore_version", json!({ "path": path, "version": v[0]["id"], "hash": d["source_hash"] }));
        assert_eq!(back["source"], old);
        let v = go("list_versions", json!({ "path": path }));
        assert!(go("get_version", json!({ "path": path, "version": v[0]["id"] })).as_str().unwrap().contains("Salt."), "what was there is kept");
    }

    #[test]
    fn an_archived_chapter_returns_to_its_place_with_its_versions() {
        let (data, home) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let p = Projects::new(data.path());
        let id = campaign(&p, &home.path().join("C"));
        let go = |op: &str, a: Value| p.call_in(&id, op, &a).unwrap_or_else(|e| panic!("{op}: {e}"));
        let titles = |m: Value| m["chapters"].as_array().unwrap().iter().map(|c| c["title"].as_str().unwrap().to_string()).collect::<Vec<_>>();
        let m = go("create_chapter", json!({ "title": "The Bell", "synopsis": "" }));
        go("save_chapter", json!({ "chapter": m["chapters"][0]["id"], "html": "<p>One.</p>", "before": null }));
        let path = "Manuscript/Chapter 01 - The Bell.md";
        go("duplicate_document", json!({ "path": path }));
        assert_eq!(titles(go("get_manuscript", Value::Null)), ["The Bell", "The Bell (copy)"]);
        let hash = go("get_document", json!({ "path": path }))["source_hash"].clone();
        go("archive_document", json!({ "path": path, "hash": hash }));
        let a = go("list_archive", Value::Null);
        go("unarchive_document", json!({ "path": a[0]["path"], "hash": a[0]["hash"] }));
        assert_eq!(titles(go("get_manuscript", Value::Null)), ["The Bell", "The Bell (copy)"]);
        assert_eq!(go("list_versions", json!({ "path": path })).as_array().unwrap().len(), 1);
    }
}
