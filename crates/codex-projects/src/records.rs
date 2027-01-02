//! The table records of a campaign: sessions, NPCs, factions, maps, notes, characters. They are kept in the campaign's
//! own folder as `Records/<name>.json`, with their pictures in `Records/Pictures`, so that copying the folder copies
//! the whole campaign. What is inside a record belongs to the interface; here it only has to be JSON.
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use base64::Engine;
use codex_vault::store::atomic_write;
use serde::Serialize;

pub const FOLDER: &str = "Records";
const MAX_PICTURE: usize = 8 * 1024 * 1024;
type Result<T> = std::result::Result<T, String>;

#[derive(Serialize)]
pub struct Record {
    pub text: String,
    pub hash: String,
}

fn hash(bytes: &[u8]) -> String {
    codex_vault::identity::hash(bytes)
}
/// Names are ours, so anything else is a mistake or an attempt to leave the folder.
fn checked(name: &str, extra: &str) -> Result<()> {
    let ok = !name.is_empty() && name.len() <= 80 && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || extra.contains(c));
    if ok { Ok(()) } else { Err("That record name is not valid.".into()) }
}
fn file(name: &str) -> Result<PathBuf> {
    checked(name, "")?;
    Ok(Path::new(FOLDER).join(format!("{name}.json")))
}

pub fn load(root: &Path) -> Result<BTreeMap<String, Record>> {
    let mut found = BTreeMap::new();
    let dir = root.join(FOLDER);
    if !dir.exists() {
        return Ok(found);
    }
    for entry in fs::read_dir(&dir).map_err(|e| format!("The campaign's records cannot be read: {e}"))?.flatten() {
        let path = entry.path();
        let Some(name) = path.file_stem().and_then(|n| n.to_str()).filter(|n| checked(n, "").is_ok()) else { continue };
        if path.extension().and_then(|e| e.to_str()) != Some("json") || !path.is_file() {
            continue;
        }
        let bytes = fs::read(&path).map_err(|e| format!("{name}: {e}"))?;
        let hash = hash(&bytes);
        let text = String::from_utf8(bytes).map_err(|_| format!("{name} is not text."))?;
        // The campaign's records are also documents; one changed outside the program is read in here.
        let text = if name == "campaign" { crate::campaign_documents::apply(root, &text).map(|(t, _)| t).unwrap_or(text) } else { text };
        found.insert(name.to_string(), Record { text, hash });
    }
    Ok(found)
}

/// `known` is the hash the interface last read or wrote, or empty when it knows of no file.
pub fn save(root: &Path, name: &str, text: &str, known: &str) -> Result<String> {
    let relative = file(name)?;
    serde_json::from_str::<serde::de::IgnoredAny>(text).map_err(|e| format!("The record is not valid and was not saved: {e}"))?;
    let path = root.join(&relative);
    let now = fs::read(&path).ok().map(|b| hash(&b)).unwrap_or_default();
    if now != known {
        return Err(format!("{} was changed by another program since it was opened.", relative.display()));
    }
    crate::copies::keep(root, &relative, &path)?;
    fs::create_dir_all(root.join(FOLDER)).map_err(|e| e.to_string())?;
    atomic_write(&path, text.as_bytes()).map_err(|e| e.message)?;
    if name == "campaign" {
        crate::campaign_documents::project(root, text).map_err(|e| format!("The campaign's record documents could not be written: {e}"))?;
    }
    Ok(hash(text.as_bytes()))
}

/// The page where a campaign states its own backgrounds, species and creation choices, as tables. It is an ordinary page
/// of the campaign, so it can be read and changed in any editor.
pub const OPTIONS: &str = "Rules/Character Options.md";
pub fn load_options(root: &Path) -> Result<Record> {
    match fs::read(root.join(OPTIONS)) {
        Ok(b) => Ok(Record { hash: hash(&b), text: String::from_utf8(b).map_err(|_| format!("{OPTIONS} is not text."))? }),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Record { text: String::new(), hash: String::new() }),
        Err(e) => Err(format!("{OPTIONS} cannot be read: {e}")),
    }
}
pub fn save_options(root: &Path, text: &str, known: &str) -> Result<String> {
    if load_options(root)?.hash != known {
        return Err(format!("{OPTIONS} was changed by another program since it was opened."));
    }
    let path = root.join(OPTIONS);
    crate::copies::keep(root, Path::new(OPTIONS), &path)?;
    fs::create_dir_all(path.parent().unwrap()).map_err(|e| e.to_string())?;
    atomic_write(&path, text.as_bytes()).map_err(|e| e.message)?;
    Ok(hash(text.as_bytes()))
}

const KINDS: [(&str, &str); 4] = [("png", "image/png"), ("jpg", "image/jpeg"), ("webp", "image/webp"), ("gif", "image/gif")];

pub fn save_picture(root: &Path, id: &str, name: &str, kind: &str, data: &str) -> Result<()> {
    checked(id, "")?;
    let extension = KINDS.iter().find(|k| k.1 == kind).ok_or("That picture type is not supported.")?.0;
    let bytes = base64::engine::general_purpose::STANDARD.decode(data).map_err(|_| "The picture did not arrive whole.".to_string())?;
    if bytes.is_empty() || bytes.len() > MAX_PICTURE {
        return Err("The picture is empty or too large.".into());
    }
    let dir = root.join(FOLDER).join("Pictures");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    atomic_write(&dir.join(format!("{id}.{extension}")), &bytes).map_err(|e| e.message)?;
    if !name.is_empty() {
        atomic_write(&dir.join(format!("{id}.name.txt")), name.chars().filter(|c| !c.is_control()).take(200).collect::<String>().as_bytes()).map_err(|e| e.message)?;
    }
    Ok(())
}

#[derive(Serialize)]
pub struct Picture {
    pub id: String,
    pub path: String,
    pub name: String,
    pub kind: &'static str,
}
pub fn list_pictures(root: &Path) -> Result<Vec<Picture>> {
    let dir = root.join(FOLDER).join("Pictures");
    let mut found: Vec<Picture> = fs::read_dir(&dir).into_iter().flatten().flatten().filter_map(|e| {
        let path = e.path();
        let (id, ext) = (path.file_stem()?.to_str()?, path.extension()?.to_str()?);
        let kind = KINDS.iter().find(|k| k.0 == ext)?.1;
        checked(id, "").ok()?;
        Some(Picture { name: fs::read_to_string(dir.join(format!("{id}.name.txt"))).unwrap_or_else(|_| format!("{id}.{ext}")), path: format!("{FOLDER}/Pictures/{id}.{ext}"), id: id.into(), kind })
    }).collect();
    found.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_options_page_is_kept_and_a_change_made_elsewhere_is_not_written_over() {
        let d = tempfile::tempdir().unwrap();
        assert_eq!(load_options(d.path()).unwrap().hash, "");
        let h = save_options(d.path(), "# Options\n", "").unwrap();
        assert_eq!(load_options(d.path()).unwrap().text, "# Options\n");
        fs::write(d.path().join(OPTIONS), "mine").unwrap();
        assert!(save_options(d.path(), "theirs", &h).unwrap_err().contains("another program"));
        assert_eq!(fs::read_to_string(d.path().join(OPTIONS)).unwrap(), "mine");
    }

    #[test]
    fn a_record_is_saved_read_back_and_never_written_over_someone_elses_change() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        assert!(load(root).unwrap().is_empty());
        let first = save(root, "campaign", r#"{"day":1}"#, "").unwrap();
        assert_eq!(load(root).unwrap()["campaign"].hash, first);
        let second = save(root, "campaign", r#"{"day":2}"#, &first).unwrap();
        assert!(save(root, "campaign", r#"{"day":3}"#, &first).unwrap_err().contains("another program"));
        assert!(save(root, "campaign", "{broken", &second).is_err());
        assert_eq!(load(root).unwrap()["campaign"].text, r#"{"day":2}"#);
    }
    #[test]
    fn names_cannot_leave_the_folder() {
        let dir = tempfile::tempdir().unwrap();
        for name in ["../x", "a/b", "", "c:x", "a.b"] {
            assert!(save(dir.path(), name, "{}", "").is_err(), "{name}");
            assert!(save_picture(dir.path(), name, "", "image/png", "AAAA").is_err(), "{name}");
        }
        assert!(!dir.path().join(FOLDER).exists());
    }
    #[test]
    fn pictures_are_ordinary_image_files() {
        let dir = tempfile::tempdir().unwrap();
        save_picture(dir.path(), "map-1", "Harbour.png", "image/png", "iVBORw==").unwrap();
        assert!(save_picture(dir.path(), "x", "", "image/svg+xml", "AAAA").is_err());
        let list = list_pictures(dir.path()).unwrap();
        assert_eq!((list.len(), list[0].path.as_str(), list[0].name.as_str()), (1, "Records/Pictures/map-1.png", "Harbour.png"));
        assert_eq!(crate::story_development::read_story_asset(dir.path(), Path::new(&list[0].path)).unwrap(), [0x89, b'P', b'N', b'G']);
    }
}
