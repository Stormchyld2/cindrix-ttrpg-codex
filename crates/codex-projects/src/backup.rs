//! A whole project in one zip file, and back.
//!
//! The file is an ordinary zip of the folder, so a backup can be opened without this program. Bringing one back always
//! makes a new folder: nothing that exists is written over.
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use serde::Serialize;
use uuid::Uuid;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

type Result<T> = std::result::Result<T, String>;
const MANIFEST: &str = "project.yaml";
/// More than any campaign needs, and little enough that a hostile file cannot fill a disk.
const MOST_FILES: usize = 200_000;
const MOST_BYTES: u64 = 64 * 1024 * 1024 * 1024;

#[derive(Debug, Serialize)]
pub struct Made {
    pub path: String,
    pub files: usize,
    pub bytes: u64,
}

fn safe(name: &str) -> String {
    let s: String = name.chars().map(|c| if c.is_control() || "<>:\"/\\|?*".contains(c) { '-' } else { c }).take(80).collect();
    let s = s.trim_matches(|c: char| c == '.' || c.is_whitespace());
    if s.is_empty() { "Campaign".into() } else { s.into() }
}
fn folder(path: &str) -> Result<PathBuf> {
    let p = PathBuf::from(path.trim().trim_matches('"'));
    if p.is_absolute() && p.is_dir() { Ok(p) } else { Err("Choose a folder that exists.".into()) }
}
/// Pictures and sounds are packed already.
fn method(path: &Path) -> CompressionMethod {
    let e = path.extension().and_then(|e| e.to_str()).unwrap_or_default().to_lowercase();
    if ["png", "jpg", "jpeg", "webp", "gif", "mp3", "ogg", "oga", "opus", "flac", "m4a", "aac", "webm", "zip", "docx", "epub", "pdf"].contains(&e.as_str()) { CompressionMethod::Stored } else { CompressionMethod::Deflated }
}

pub fn make(root: &Path, title: &str, to: &str) -> Result<Made> {
    let to = folder(to)?;
    let real = |p: &Path| p.canonicalize().map_err(|e| e.to_string());
    if real(&to)?.starts_with(real(root)?) { return Err("Choose a place outside this campaign's own folder.".into()); }
    let name = safe(title);
    let day = chrono::Local::now().format("%Y-%m-%d %H%M");
    let file = (1..).map(|n| to.join(if n == 1 { format!("{name} {day}.zip") } else { format!("{name} {day} ({n}).zip") })).find(|p| !p.exists()).unwrap();
    let mut temp = tempfile::NamedTempFile::new_in(&to).map_err(|e| format!("Nothing can be written there: {e}"))?;
    let mut sums = vec![];
    {
        let mut z = ZipWriter::new(temp.as_file_mut());
        for e in walkdir::WalkDir::new(root).follow_links(false).sort_by_file_name() {
            let e = e.map_err(|e| format!("A file could not be read, so no backup was made: {e}"))?;
            let rel = e.path().strip_prefix(root).map_err(|e| e.to_string())?.to_string_lossy().replace('\\', "/");
            if rel.is_empty() { continue; }
            if e.file_type().is_dir() { z.add_directory(format!("{name}/{rel}"), SimpleFileOptions::default()).map_err(|e| e.to_string())?; continue; }
            if !e.file_type().is_file() { continue; }
            let why = |x: io::Error| format!("{rel} could not be saved, so no backup was made: {x}");
            let mut f = File::open(e.path()).map_err(why)?;
            let big = f.metadata().map_err(why)?.len() >= u32::MAX as u64 / 2;
            z.start_file(format!("{name}/{rel}"), SimpleFileOptions::default().compression_method(method(e.path())).large_file(big)).map_err(|e| e.to_string())?;
            sums.push((format!("{name}/{rel}"), io::copy(&mut f, &mut z).map_err(why)?));
        }
        z.finish().map_err(|e| format!("The backup could not be finished: {e}"))?;
    }
    temp.as_file().sync_all().map_err(|e| e.to_string())?;
    // Read it all again. Each entry carries a checksum, so a damaged file fails here and not on the day it is needed.
    let mut z = ZipArchive::new(temp.reopen().map_err(|e| e.to_string())?).map_err(|e| format!("The backup could not be read back: {e}"))?;
    let mut bytes = 0;
    for (n, size) in &sums {
        let mut f = z.by_name(n).map_err(|e| format!("The backup could not be read back: {e}"))?;
        if io::copy(&mut f, &mut io::sink()).map_err(|e| format!("The backup could not be read back: {n}: {e}"))? != *size { return Err(format!("The backup could not be read back: {n}.")); }
        bytes += size;
    }
    temp.persist_noclobber(&file).map_err(|e| e.to_string())?;
    Ok(Made { path: file.to_string_lossy().into_owned(), files: sums.len(), bytes })
}

/// Unpack a backup into a new folder inside `to`. `taken` says whether a project id is already in use here; then the
/// copy gets an id of its own and both stay usable.
pub fn restore(file: &str, to: &str, taken: impl Fn(Uuid) -> bool) -> Result<PathBuf> {
    let to = folder(to)?;
    let no = || "This file is not a backup of a campaign or project.".to_string();
    let mut z = ZipArchive::new(File::open(file.trim().trim_matches('"')).map_err(|e| format!("The file cannot be opened: {e}"))?).map_err(|_| no())?;
    if z.len() > MOST_FILES { return Err("The file holds too much to be a backup.".into()); }
    let top = z.file_names().map(|n| n.replace('\\', "/")).filter(|n| n == MANIFEST || n.strip_suffix(MANIFEST).is_some_and(|d| d.ends_with('/') && d.matches('/').count() == 1)).min_by_key(|n| n.len()).ok_or_else(no)?;
    let top = top.trim_end_matches(MANIFEST).to_string();
    let temp = tempfile::Builder::new().prefix(".bringing-back-").tempdir_in(&to).map_err(|e| format!("Nothing can be written there: {e}"))?;
    let mut total = 0u64;
    for i in 0..z.len() {
        let mut f = z.by_index(i).map_err(|e| e.to_string())?;
        let whole = f.name().replace('\\', "/");
        let Some(rel) = whole.strip_prefix(&top).filter(|r| !r.is_empty()) else { continue };
        if f.is_symlink() || rel.contains(':') || rel.split('/').any(|p| p == "..") || rel.starts_with('/') { return Err(format!("The file is not safe to unpack: {whole}")); }
        let target = temp.path().join(rel);
        if f.is_dir() { fs::create_dir_all(&target).map_err(|e| e.to_string())?; continue; }
        fs::create_dir_all(target.parent().ok_or_else(no)?).map_err(|e| e.to_string())?;
        let mut out = fs::OpenOptions::new().write(true).create_new(true).open(&target).map_err(|e| format!("{rel}: {e}"))?;
        total += io::copy(&mut (&mut f).take(MOST_BYTES - total + 1), &mut out).map_err(|e| format!("The backup is damaged at {rel}: {e}"))?;
        if total > MOST_BYTES { return Err("The file holds too much to be a backup.".into()); }
    }
    let mut m = crate::project_root::read_project_manifest(temp.path())?;
    if Uuid::parse_str(&m.project_id).is_ok_and(&taken) {
        let was = std::mem::replace(&mut m.project_id, Uuid::new_v4().to_string());
        m.title = format!("{} (brought back)", m.title);
        let at = temp.path().join(MANIFEST);
        // Only these two change. Anything else other modules keep in the file stays.
        let mut all: serde_yaml::Mapping = serde_yaml::from_str(&fs::read_to_string(&at).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
        all.insert("project_id".into(), m.project_id.clone().into());
        all.insert("title".into(), m.title.clone().into());
        fs::write(&at, serde_yaml::to_string(&all).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
        crate::project_root::read_project_manifest(temp.path())?;
        // A campaign's own settings name it once more, and are refused when the two differ.
        let at = temp.path().join("campaign.yaml");
        if at.is_file() {
            let text = fs::read_to_string(&at).map_err(|e| e.to_string())?;
            fs::write(&at, text.replace(&was, &m.project_id)).map_err(|e| e.to_string())?;
            crate::campaign_wizard::read_campaign_manifest(temp.path())?;
        }
    }
    let name = safe(&m.title);
    let home = (1..).map(|n| to.join(if n == 1 { name.clone() } else { format!("{name} {n}") })).find(|p| !p.exists()).unwrap();
    fs::rename(temp.path(), &home).map_err(|e| format!("The folder could not be put in its place: {e}"))?;
    let _ = temp.keep(); // It has its name now; there is nothing left to take away.
    Ok(home)
}

#[cfg(test)]
mod tests {
    use crate::api::Projects;
    use serde_json::{json, Value};
    use std::fs;
    use std::io::Write;

    fn all(root: &std::path::Path) -> Vec<(String, Vec<u8>)> {
        walkdir::WalkDir::new(root).sort_by_file_name().into_iter().flatten().filter(|e| e.file_type().is_file()).map(|e| (e.path().strip_prefix(root).unwrap().to_string_lossy().into_owned(), fs::read(e.path()).unwrap())).collect()
    }

    #[test]
    fn a_backup_holds_everything_and_comes_back_beside_the_original() {
        let (data, holder, safe) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let p = Projects::new(data.path());
        let root = holder.path().join("Ash");
        let made = p.call("create_campaign", &json!({ "input": { "project_root": root, "name": "Ash: Road", "setup_mode": "quick-start", "rules": { "pack_id": "cindrix-foundation" } } })).unwrap();
        let id = made["manifest"]["project_id"].as_str().unwrap().to_string();
        fs::create_dir_all(root.join("Assets/Sound")).unwrap();
        fs::write(root.join("Assets/Sound/rain.ogg"), (0..200_000u32).flat_map(|n| n.to_le_bytes()).collect::<Vec<_>>()).unwrap();
        fs::write(root.join("Worldbuilding/Ünter Brücke.md"), "Wet.\r\n").unwrap();
        let to = safe.path().to_string_lossy().into_owned();
        assert!(p.call_in(&id, "make_backup", &json!({ "to": root.join("Assets") })).unwrap_err().contains("outside"));
        let b = p.call_in(&id, "make_backup", &json!({ "to": to })).unwrap();
        let again = p.call_in(&id, "make_backup", &json!({ "to": to })).unwrap();
        assert_ne!(b["path"], again["path"], "an earlier backup is never written over");
        assert_eq!(b["files"], all(&root).len());
        assert_eq!(fs::read_dir(safe.path()).unwrap().count(), 2, "nothing half made is left");

        // Beside the original it gets its own identity, and everything else is the same.
        let copy = p.call("restore_backup", &json!({ "file": b["path"], "to": to })).unwrap();
        assert_ne!(copy["id"], id);
        let home = p.root(copy["id"].as_str().unwrap()).unwrap();
        let but = |v: Vec<(String, Vec<u8>)>| v.into_iter().filter(|f| f.0 != "project.yaml" && f.0 != "campaign.yaml").collect::<Vec<_>>();
        assert_eq!(but(all(&home)), but(all(&root)));
        assert!(p.call_in(copy["id"].as_str().unwrap(), "get_campaign_summary", &Value::Null).is_ok());
        // Windows may write the same folder in a short and a long form.
        assert_eq!(p.root(&id).unwrap().canonicalize().unwrap(), root.canonicalize().unwrap(), "the original is still the original");

        // With the original gone it is that campaign again, to the letter.
        let before = all(&root);
        fs::remove_dir_all(&root).unwrap();
        let back = p.call("restore_backup", &json!({ "file": b["path"], "to": to })).unwrap();
        assert_eq!(back["id"], id);
        assert_eq!(all(&p.root(&id).unwrap()), before);
    }

    #[test]
    fn a_file_that_is_no_backup_or_reaches_out_leaves_nothing() {
        let (data, to) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let p = Projects::new(data.path());
        let out = tempfile::tempdir().unwrap();
        let file = out.path().join("x.zip");
        for names in [vec!["a/readme.md"], vec!["a/project.yaml", "a/../../evil.md"], vec!["a/project.yaml", "a/C:evil.md"], vec!["a/project.yaml"]] {
            let mut z = zip::ZipWriter::new(fs::File::create(&file).unwrap());
            for n in names { z.start_file(n, zip::write::SimpleFileOptions::default()).unwrap(); z.write_all(b"x").unwrap(); }
            z.finish().unwrap();
            assert!(p.call("restore_backup", &json!({ "file": file, "to": to.path() })).is_err());
            assert_eq!(fs::read_dir(to.path()).unwrap().count(), 0);
        }
        fs::write(&file, "not a zip").unwrap();
        assert!(p.call("restore_backup", &json!({ "file": file, "to": to.path() })).is_err());
    }
}
