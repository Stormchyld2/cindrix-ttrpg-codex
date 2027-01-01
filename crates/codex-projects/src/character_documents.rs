//! Characters as Markdown documents of the campaign folder.
//!
//! A character is one ordinary document under `Characters/`, with the stable identity and frontmatter every other
//! record of the folder has. What the interface knows about a character is written into the document's readable
//! sections and into one fenced record; this module only finds, reads and writes the files, through the same document
//! service as every other page (atomic writes, conflict checks, a copy kept before a change, a trash that can be
//! restored). The interface decides what a section holds, so a section it does not know is carried over untouched.
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value as Json;
use walkdir::WalkDir;

use crate::document::service::{delete_document, read_document, save_document, CatalystDocument, DocumentIdentity};

type Result<T> = std::result::Result<T, String>;

/// Where characters live. Templates and pictures beside them are not characters.
pub const FOLDER: &str = "Characters";
const SKIPPED: &[&str] = &["Character Templates", "Portraits & Tokens"];
/// Creatures the interface makes are documents of the same kind, kept with the campaign's own creatures.
const CREATURES: &str = "Creatures & Monsters/Custom Creatures";
const LEGACY: &str = "Records/people.json";

#[derive(Serialize)]
pub struct CharacterFile {
    pub path: String,
    pub id: String,
    pub title: String,
    pub metadata: Json,
    pub body: String,
    pub hash: String,
}
#[derive(Serialize)]
pub struct Problem {
    pub path: String,
    pub reason: String,
}
#[derive(Serialize)]
pub struct Listing {
    pub files: Vec<CharacterFile>,
    pub problems: Vec<Problem>,
}
#[derive(Serialize, Debug)]
pub struct Saved {
    pub path: String,
    pub id: String,
    pub hash: String,
}
#[derive(Deserialize)]
pub struct SaveInput {
    /// Existing file, or none for a new one.
    pub path: Option<String>,
    /// Folder of a new file.
    #[serde(default)]
    pub folder: String,
    /// The identity to give a new file, when it already has one (a migrated character).
    pub id: Option<String>,
    pub title: String,
    /// Keys to set. A null removes the key. Every other key of the file stays as it was.
    #[serde(default)]
    pub metadata: BTreeMap<String, Json>,
    pub body: String,
    /// The hash of the file as it was read. Empty for a new file.
    #[serde(default)]
    pub hash: String,
}

fn view(doc: &CatalystDocument) -> CharacterFile {
    CharacterFile {
        path: doc.relative_path.to_string_lossy().replace('\\', "/"),
        id: doc.identity.id.clone(),
        title: doc.title.clone().unwrap_or_default(),
        metadata: serde_json::to_value(&doc.metadata).unwrap_or(Json::Null),
        body: doc.body.clone(),
        hash: doc.source_hash.clone(),
    }
}

/// Every character document of the folder.
pub fn list(root: &Path) -> Result<Listing> {
    let mut out = Listing { files: vec![], problems: vec![] };
    let mut paths: Vec<PathBuf> = vec![];
    for folder in [FOLDER, CREATURES] {
        let base = root.join(folder);
        if !base.is_dir() {
            continue;
        }
        paths.extend(
            WalkDir::new(&base)
                .follow_links(false)
                .into_iter()
                .filter_entry(|e| !(e.depth() == 1 && e.file_type().is_dir() && SKIPPED.iter().any(|s| e.file_name() == *s)))
                .filter_map(|e| e.ok())
                .filter(|e| e.file_type().is_file() && e.path().extension().is_some_and(|x| x.eq_ignore_ascii_case("md")))
                .map(|e| e.into_path()),
        );
    }
    paths.sort();
    for p in paths {
        let rel = p.strip_prefix(root).map_err(|e| e.to_string())?.to_path_buf();
        let shown = rel.to_string_lossy().replace('\\', "/");
        if p.file_name().is_some_and(|n| n.eq_ignore_ascii_case("README.md")) {
            continue;
        }
        match read_document(root, &rel) {
            Ok(doc) if doc.identity.document_type == "character" => out.files.push(view(&doc)),
            Ok(_) => {}
            Err(reason) => out.problems.push(Problem { path: shown, reason }),
        }
    }
    Ok(out)
}

fn file_name(title: &str) -> String {
    let clean: String = title
        .chars()
        .map(|c| if c.is_alphanumeric() || c == ' ' || c == '-' || c == '_' || c == '\'' { c } else { ' ' })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let clean: String = clean.chars().take(80).collect();
    if clean.is_empty() { "Unnamed character".into() } else { clean }
}
fn unused(root: &Path, folder: &str, title: &str) -> PathBuf {
    let name = file_name(title);
    let mut n = 1;
    loop {
        let file = if n == 1 { format!("{name}.md") } else { format!("{name} {n}.md") };
        let rel = Path::new(folder).join(file);
        if !root.join(&rel).exists() {
            return rel;
        }
        n += 1;
    }
}
fn folder_ok(folder: &str) -> Result<()> {
    let under = Path::new(folder).components().all(|c| matches!(c, std::path::Component::Normal(_)));
    if under && !folder.is_empty() && !folder.contains("..") { Ok(()) } else { Err("That folder is not inside the campaign.".into()) }
}

/// Save one character. An existing file keeps every key and section that the caller did not name, and is refused
/// when it changed after it was read.
pub fn save(root: &Path, input: SaveInput) -> Result<Saved> {
    let patch = |metadata: &mut BTreeMap<String, serde_yaml::Value>| -> Result<()> {
        for (k, v) in &input.metadata {
            if k == "catalyst" || k == "lithomark" || k == "title" { return Err(format!("'{k}' is reserved.")); }
            if v.is_null() { metadata.remove(k); } else { metadata.insert(k.clone(), serde_yaml::to_value(v).map_err(|e| e.to_string())?); }
        }
        Ok(())
    };
    let title = input.title.trim().to_string();
    let doc = match &input.path {
        Some(path) => {
            let rel = Path::new(path);
            let mut doc = read_document(root, rel)?;
            if doc.identity.document_type != "character" {
                return Err("That file is not a character.".into());
            }
            if doc.source_hash != input.hash {
                return Err(format!("Document conflict: '{path}' changed on disk after it was loaded."));
            }
            patch(&mut doc.metadata)?;
            doc.title = Some(title).filter(|t| !t.is_empty());
            doc.body = input.body.clone();
            doc
        }
        None => {
            folder_ok(&input.folder)?;
            let rel = unused(root, &input.folder, &title);
            let id = match &input.id {
                Some(id) => id.clone(),
                None => format!("chr-{}", uuid::Uuid::new_v4().hyphenated()),
            };
            let mut doc = CatalystDocument {
                identity: DocumentIdentity { document_type: "character".into(), id },
                title: Some(title).filter(|t| !t.is_empty()),
                metadata: BTreeMap::new(),
                body: input.body.clone(),
                relative_path: rel,
                source_hash: String::new(),
            };
            patch(&mut doc.metadata)?;
            doc
        }
    };
    let expected = input.path.as_ref().map(|_| input.hash.as_str());
    save_document(root, &doc, expected)?;
    let back = read_document(root, &doc.relative_path)?;
    Ok(Saved { path: back.relative_path.to_string_lossy().replace('\\', "/"), id: back.identity.id, hash: back.source_hash })
}

/// Take a character's document out of the folder. It goes to the trash, where it can be restored.
pub fn remove(root: &Path, path: &str, hash: &str) -> Result<()> {
    delete_document(root, Path::new(path), hash).map(|_| ())
}

/// The characters that earlier versions kept in `Records/people.json`, as they were written. None when there are none.
pub fn legacy_people(root: &Path) -> Result<Option<String>> {
    let file = root.join(LEGACY);
    match fs::read_to_string(&file) {
        Ok(t) => Ok(Some(t)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("Could not read {LEGACY}: {e}")),
    }
}
/// Set the old file aside once every character in it has been read back from its document. It is not deleted.
pub fn retire_legacy_people(root: &Path) -> Result<Option<String>> {
    let file = root.join(LEGACY);
    if !file.is_file() {
        return Ok(None);
    }
    let mut n = 0;
    let target = loop {
        let name = if n == 0 { "people.migrated.json".to_string() } else { format!("people.migrated-{n}.json") };
        let t = file.with_file_name(name);
        if !t.exists() { break t; }
        n += 1;
    };
    fs::rename(&file, &target).map_err(|e| format!("Could not set {LEGACY} aside: {e}"))?;
    Ok(Some(target.strip_prefix(root).map(|p| p.to_string_lossy().replace('\\', "/")).unwrap_or_default()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::campaign_wizard::{create_campaign, NewCampaignInput};

    fn campaign() -> (tempfile::TempDir, PathBuf) {
        let dir = tempfile::tempdir().unwrap();
        let input: NewCampaignInput = serde_json::from_value(serde_json::json!({
            "project_root": dir.path().to_string_lossy(), "name": "Test Campaign", "setup_mode": "guided",
            "party": { "name": "Party", "players": [ { "player_name": "Sam", "character_name": "Kael", "concept": "A scout" }, { "player_name": "Ari", "character_name": "Lyra" } ] },
            "npcs": [ { "name": "Captain Mara", "description": "A captain" } ]
        })).unwrap();
        let made = create_campaign(&input).unwrap();
        let root = PathBuf::from(made.paths.root);
        (dir, root)
    }
    #[test]
    fn the_wizards_characters_are_found_and_kept_when_saved() {
        let (_d, root) = campaign();
        let list = list(&root).unwrap();
        let kael = list.files.iter().find(|f| f.title == "Kael").expect("Kael is found");
        assert!(kael.id.starts_with("chr-"));
        let saved = save(&root, SaveInput {
            path: Some(kael.path.clone()), folder: String::new(), id: None, title: "Kael".into(),
            metadata: BTreeMap::from([("status".into(), Json::String("incomplete".into()))]),
            body: format!("{}\n\n## Sheet\n\nwritten\n", kael.body.trim_end()), hash: kael.hash.clone(),
        }).unwrap();
        assert_eq!(saved.id, kael.id, "the identity stays");
        let again = list_after(&root);
        let k = again.files.iter().find(|f| f.id == kael.id).unwrap();
        assert_eq!(k.metadata["status"], "incomplete");
        assert_eq!(k.metadata["player"], kael.metadata["player"], "a key that was not named stays");
        assert!(k.body.contains("written"));
        // A second save from the old read is refused.
        let stale = save(&root, SaveInput { path: Some(kael.path.clone()), folder: String::new(), id: None, title: "Kael".into(), metadata: BTreeMap::new(), body: "lost".into(), hash: kael.hash.clone() });
        assert!(stale.unwrap_err().contains("conflict"));
    }
    fn list_after(root: &Path) -> Listing { list(root).unwrap() }
    #[test]
    fn a_new_character_gets_its_own_file_and_identity() {
        let dir = tempfile::tempdir().unwrap();
        let a = save(dir.path(), SaveInput { path: None, folder: "Characters/Player Characters".into(), id: None, title: "Rook".into(), metadata: BTreeMap::new(), body: "## Concept\n\nx\n".into(), hash: String::new() }).unwrap();
        let b = save(dir.path(), SaveInput { path: None, folder: "Characters/Player Characters".into(), id: None, title: "Rook".into(), metadata: BTreeMap::new(), body: String::new(), hash: String::new() }).unwrap();
        assert_ne!(a.path, b.path);
        assert_ne!(a.id, b.id);
        assert!(save(dir.path(), SaveInput { path: None, folder: "../out".into(), id: None, title: "x".into(), metadata: BTreeMap::new(), body: String::new(), hash: String::new() }).is_err());
    }
    #[test]
    fn the_old_file_is_set_aside_and_not_deleted() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir_all(dir.path().join("Records")).unwrap();
        fs::write(dir.path().join(LEGACY), "[]").unwrap();
        assert_eq!(legacy_people(dir.path()).unwrap().as_deref(), Some("[]"));
        assert_eq!(retire_legacy_people(dir.path()).unwrap().as_deref(), Some("Records/people.migrated.json"));
        assert!(legacy_people(dir.path()).unwrap().is_none());
        assert_eq!(fs::read_to_string(dir.path().join("Records/people.migrated.json")).unwrap(), "[]");
    }
}
