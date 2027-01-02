//! Earlier versions of a document, and snapshots of a whole project.
//!
//! Versions are the dated copies `copies` keeps with the application's data. A snapshot is asked for by the user and is
//! an ordinary folder in the project, `Exports & Print/Snapshots/<name>/`, so it can be read and carried without Codex.
//! Bringing something back always keeps what is there now as a version first.
use std::fs;
use std::io::Write as _;
use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};
use walkdir::WalkDir;

use crate::commands::staging::replace_file_atomically;
use crate::copies;

const SNAPSHOTS: &str = "Exports & Print/Snapshots";
const MANIFEST: &str = "snapshot.json";
const TEXT: [&str; 5] = ["md", "yaml", "yml", "json", "jsonl"];

#[derive(Serialize)]
pub struct Version { pub id: String, pub at: u64, pub words: usize }

/// A path inside the project, without `..`, links or anything absolute.
fn inside(root: &Path, relative: &str) -> Result<PathBuf, String> {
    let rel = Path::new(relative);
    if relative.is_empty() || !rel.components().all(|c| matches!(c, Component::Normal(_))) { return Err("That file is not in this project.".into()); }
    let mut at = root.to_path_buf();
    for part in rel.components() {
        at.push(part);
        if fs::symlink_metadata(&at).is_ok_and(|m| m.file_type().is_symlink()) { return Err("That path goes through a link.".into()); }
    }
    Ok(at)
}

pub fn versions(root: &Path, path: &str) -> Result<Vec<Version>, String> {
    inside(root, path)?;
    Ok(copies::list(root, path).into_iter().rev().filter_map(|(id, at, file)| {
        let words = fs::read_to_string(file).ok()?.split_whitespace().count();
        Some(Version { id, at, words })
    }).collect())
}
pub fn version(root: &Path, path: &str, id: &str) -> Result<String, String> {
    inside(root, path)?;
    let (_, _, file) = copies::list(root, path).into_iter().find(|(i, ..)| i == id).ok_or("That version is no longer kept.")?;
    fs::read_to_string(file).map_err(|e| format!("The version could not be read: {e}"))
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot { #[serde(default)] pub id: String, pub name: String, pub made: String, pub files: usize }
#[derive(Serialize)]
pub struct SnapshotFile { pub path: String, /** "same", "changed" or "gone" against the project now. */ pub now: &'static str }

/// The project's own text: documents, plans and records. Pictures, sounds, exports and hidden folders are not text.
fn texts(root: &Path) -> impl Iterator<Item = (PathBuf, String)> + '_ {
    WalkDir::new(root).into_iter().filter_entry(move |e| {
        e.depth() == 0 || !(e.file_name().to_string_lossy().starts_with('.') || (e.depth() == 1 && e.file_name() == crate::export::FOLDER && e.path().starts_with(root)))
    }).filter_map(Result::ok).filter(|e| e.file_type().is_file() && e.path().extension().and_then(|x| x.to_str()).is_some_and(|x| TEXT.contains(&x)))
        .filter_map(move |e| { let rel = e.path().strip_prefix(root).ok()?.to_string_lossy().replace('\\', "/"); Some((e.path().to_path_buf(), rel)) })
}
fn snapshot_dir(root: &Path, id: &str) -> Result<PathBuf, String> {
    if id.contains(['/', '\\']) { return Err("That is not a snapshot.".into()); }
    let dir = inside(root, &format!("{SNAPSHOTS}/{id}"))?;
    if dir.join(MANIFEST).is_file() { Ok(dir) } else { Err("That snapshot is no longer there.".into()) }
}

pub fn make_snapshot(root: &Path, name: &str) -> Result<Snapshot, String> {
    let name: String = name.trim().chars().map(|c| if c.is_control() || r#"<>:"/\|?*"#.contains(c) { ' ' } else { c }).take(60).collect();
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ").trim_end_matches('.').to_string();
    let now = chrono::Local::now();
    let id = format!("{} {}", now.format("%Y-%m-%d %H%M%S"), if name.is_empty() { "Snapshot" } else { &name });
    let holder = inside(root, SNAPSHOTS)?;
    fs::create_dir_all(&holder).map_err(|e| format!("The snapshot folder could not be made: {e}"))?;
    let (dir, work) = (holder.join(&id), holder.join(format!(".making {id}")));
    if dir.exists() { return Err("A snapshot with this name was just made.".into()); }
    let fill = || -> std::io::Result<usize> {
        let mut n = 0;
        for (from, rel) in texts(root) {
            let to = work.join("files").join(&rel);
            fs::create_dir_all(to.parent().unwrap_or(&work))?;
            fs::copy(&from, &to)?;
            n += 1;
        }
        fs::create_dir_all(&work)?;
        let made = Snapshot { id: id.clone(), name: name.clone(), made: now.to_rfc3339(), files: n };
        fs::write(work.join(MANIFEST), serde_json::to_vec_pretty(&made)?)?;
        // Only a complete one gets its name.
        fs::rename(&work, &dir)?;
        Ok(n)
    };
    match fill() {
        Ok(files) => Ok(Snapshot { id, name, made: now.to_rfc3339(), files }),
        Err(e) => { let _ = fs::remove_dir_all(&work); Err(format!("The snapshot was not made: {e}")) }
    }
}
pub fn list_snapshots(root: &Path) -> Result<Vec<Snapshot>, String> {
    let mut all: Vec<Snapshot> = fs::read_dir(inside(root, SNAPSHOTS)?).into_iter().flatten().flatten().filter_map(|e| {
        let s: Snapshot = serde_json::from_slice(&fs::read(e.path().join(MANIFEST)).ok()?).ok()?;
        // The folder's own name is what finds it, also after someone renamed it.
        Some(Snapshot { id: e.file_name().to_string_lossy().into_owned(), ..s })
    }).filter(|s| !s.id.starts_with('.')).collect();
    all.sort_by(|a, b| b.made.cmp(&a.made));
    Ok(all)
}
pub fn snapshot_files(root: &Path, id: &str) -> Result<Vec<SnapshotFile>, String> {
    let files = snapshot_dir(root, id)?.join("files");
    let mut all: Vec<SnapshotFile> = texts(&files).map(|(kept, path)| {
        let now = match fs::read(root.join(&path)) { Err(_) => "gone", Ok(b) if fs::read(&kept).is_ok_and(|k| k == b) => "same", Ok(_) => "changed" };
        SnapshotFile { path, now }
    }).collect();
    all.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(all)
}
pub fn snapshot_text(root: &Path, id: &str, path: &str) -> Result<String, String> {
    fs::read_to_string(inside(&snapshot_dir(root, id)?.join("files"), path)?).map_err(|e| format!("It could not be read: {e}"))
}
/// Put files back as they were. Files made since stay where they are.
pub fn restore_snapshot(root: &Path, id: &str, paths: &[String]) -> Result<usize, String> {
    let files = snapshot_dir(root, id)?.join("files");
    let mut plan = Vec::new();
    // Everything is read and every present version kept before anything is written.
    for path in paths {
        let (from, to) = (inside(&files, path)?, inside(root, path)?);
        let bytes = fs::read(&from).map_err(|e| format!("{path} is not in the snapshot: {e}"))?;
        if fs::read(&to).is_ok_and(|now| now == bytes) { continue; }
        copies::keep_now(root, path, &to)?;
        plan.push((path, to, bytes));
    }
    for (n, (path, to, bytes)) in plan.iter().enumerate() {
        let write = || { fs::create_dir_all(to.parent().unwrap_or(root)).map_err(|e| e.to_string())?; replace_file_atomically(to, |f| f.write_all(bytes).map_err(|e| e.to_string())) };
        write().map_err(|e| format!("{path} was not put back ({e}). {n} of {} files were.", plan.len()))?;
    }
    Ok(plan.len())
}
pub fn delete_snapshot(root: &Path, id: &str) -> Result<(), String> {
    fs::remove_dir_all(snapshot_dir(root, id)?).map_err(|e| format!("The snapshot was not deleted: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn project() -> (tempfile::TempDir, tempfile::TempDir) {
        let (root, data) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        copies::register(root.path(), data.path().into());
        for (p, t) in [("Manuscript/One.md", "one"), ("Worldbuilding/Gate.md", "gate"), ("Assets/x.png", "png"), (".trash/old.md", "old"), ("Exports & Print/out.md", "out")] {
            let to = root.path().join(p); fs::create_dir_all(to.parent().unwrap()).unwrap(); fs::write(to, t).unwrap();
        }
        (root, data)
    }

    #[test]
    fn a_snapshot_brings_back_what_changed_and_keeps_what_was_there() {
        let (r, _data) = project();
        let root = r.path();
        let s = make_snapshot(root, "Before: the/edit").unwrap();
        assert_eq!((s.files, s.name.as_str()), (2, "Before the edit"));
        fs::write(root.join("Manuscript/One.md"), "worse").unwrap();
        fs::remove_file(root.join("Worldbuilding/Gate.md")).unwrap();
        fs::write(root.join("Worldbuilding/New.md"), "new").unwrap();
        let files = snapshot_files(root, &s.id).unwrap();
        assert_eq!(files.iter().map(|f| (f.path.as_str(), f.now)).collect::<Vec<_>>(), [("Manuscript/One.md", "changed"), ("Worldbuilding/Gate.md", "gone")]);
        let all: Vec<String> = files.into_iter().map(|f| f.path).collect();
        assert_eq!(restore_snapshot(root, &s.id, &all).unwrap(), 2);
        assert_eq!(fs::read_to_string(root.join("Manuscript/One.md")).unwrap(), "one");
        assert_eq!(fs::read_to_string(root.join("Worldbuilding/New.md")).unwrap(), "new");
        let old = versions(root, "Manuscript/One.md").unwrap();
        assert_eq!(version(root, "Manuscript/One.md", &old[0].id).unwrap(), "worse");
        // A second snapshot does not hold the first.
        std::thread::sleep(std::time::Duration::from_millis(1100));
        assert_eq!(make_snapshot(root, "").unwrap().files, 3);
        assert_eq!(list_snapshots(root).unwrap().len(), 2);
        delete_snapshot(root, &s.id).unwrap();
        assert_eq!(list_snapshots(root).unwrap().len(), 1);
    }

    #[test]
    fn nothing_outside_is_read_written_or_deleted() {
        let (r, _data) = project();
        let root = r.path();
        let s = make_snapshot(root, "a").unwrap();
        for bad in ["../x.md", "/etc/hosts", "", "a/../../b.md"] {
            assert!(versions(root, bad).is_err() && version(root, bad, "1").is_err(), "{bad}");
            assert!(snapshot_text(root, &s.id, bad).is_err() && restore_snapshot(root, &s.id, &[bad.into()]).is_err(), "{bad}");
        }
        for bad in ["..", "../..", ".", "", "../../Manuscript"] { assert!(delete_snapshot(root, bad).is_err(), "{bad}"); }
        assert!(root.join("Manuscript/One.md").exists());
    }
}
