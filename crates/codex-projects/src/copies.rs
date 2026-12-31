//! Dated copies of project documents before they are replaced, kept with the application data and never in the project.
//!
//! The editor saves often, so one copy is kept for each few minutes of work, and the newest ones for each document.
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex, MutexGuard};

use codex_vault::store::{backup_document, now_ms};

const APART_MS: u64 = 3 * 60 * 1000;
const KEPT: usize = 40;

/// Project folder → where its copies go.
static PLACES: LazyLock<Mutex<HashMap<PathBuf, PathBuf>>> = LazyLock::new(Mutex::default);
fn places() -> MutexGuard<'static, HashMap<PathBuf, PathBuf>> {
    PLACES.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn register(root: &Path, dir: PathBuf) {
    places().insert(root.to_path_buf(), dir);
}

fn copies(dir: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).collect();
    v.sort();
    v
}
fn made_at(p: &Path) -> u64 {
    p.file_name().and_then(|n| n.to_str()).and_then(|n| n.split('-').next()).and_then(|n| n.parse().ok()).unwrap_or(0)
}

/// Keep the current content of `path` unless a recent copy exists. A copy that cannot be made stops the save.
pub fn keep(root: &Path, relative: &Path, path: &Path) -> Result<(), String> {
    let Some(place) = places().get(root).cloned() else { return Ok(()) };
    let Ok(bytes) = fs::read(path) else { return Ok(()) };
    let rel = relative.to_string_lossy().replace('\\', "/");
    let dir = place.join(&codex_vault::identity::hash(rel.as_bytes())[..16]);
    let old = copies(&dir);
    if old.last().is_some_and(|l| now_ms().saturating_sub(made_at(l)) < APART_MS) {
        return Ok(());
    }
    backup_document(&place, &rel, &bytes).map_err(|e| format!("The previous version could not be kept, so nothing was saved: {}", e.message))?;
    for extra in old.iter().take((old.len() + 1).saturating_sub(KEPT)) {
        let _ = fs::remove_file(extra);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_the_version_before_a_run_of_saves() {
        let (root, data) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let file = root.path().join("a.md");
        register(root.path(), data.path().into());
        for text in ["first", "second", "third"] {
            fs::write(&file, text).unwrap();
            keep(root.path(), Path::new("a.md"), &file).unwrap();
        }
        let made: Vec<PathBuf> = fs::read_dir(data.path()).unwrap().flatten().flat_map(|d| copies(&d.path())).collect();
        assert_eq!(made.len(), 1);
        assert_eq!(fs::read_to_string(&made[0]).unwrap(), "first");
    }
}
