//! Safe files: writes that are complete or did not happen, dated backups, and recovery from damage.
use crate::error::{Diagnostic, Result, VaultError};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::Value;
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const TEMP_MARK: &str = ".cindrix-tmp-";
const BACKUPS: usize = 5;
/// Besides the newest copies, the last copy of each earlier day, so a mistake noticed days later can be undone.
const BACKUP_DAYS: usize = 7;
const DAY: u64 = 86_400_000;

/// Replace a file in one step. A crash or a full disk leaves either the old file or the new one, never a mixture.
pub fn atomic_write(path: &Path, bytes: &[u8]) -> Result<()> {
    static N: AtomicU32 = AtomicU32::new(0);
    let dir = path.parent().ok_or_else(|| VaultError::new("fs.io", "The file has no folder."))?;
    fs::create_dir_all(dir).map_err(|e| VaultError::io("create the folder", dir, &e))?;
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    // A short name in the same folder, so the final rename stays on one drive.
    let temp = dir.join(format!("{TEMP_MARK}{}-{}-{}", std::process::id(), N.fetch_add(1, Ordering::Relaxed), &name.chars().take(20).collect::<String>()));
    let written = (|| {
        let mut f = OpenOptions::new().write(true).create_new(true).open(&temp)?;
        f.write_all(bytes)?;
        f.sync_all()?;
        drop(f);
        if let Ok(m) = fs::metadata(path) {
            if m.permissions().readonly() {
                return Err(std::io::Error::new(std::io::ErrorKind::PermissionDenied, "the file is marked read-only"));
            }
            #[cfg(unix)]
            fs::set_permissions(&temp, m.permissions())?;
        }
        replace(&temp, path)?;
        // Make the rename itself last. Windows has no equivalent for folders and does not need it on NTFS.
        #[cfg(unix)]
        File::open(dir)?.sync_all()?;
        Ok(())
    })();
    written.map_err(|e: std::io::Error| {
        let _ = fs::remove_file(&temp);
        VaultError::io("save the file", path, &e)
    })
}

/// Virus scanners, sync tools and editors hold files open for a moment on Windows, so try a few times.
fn replace(from: &Path, to: &Path) -> std::io::Result<()> {
    let mut wait = 15;
    loop {
        match fs::rename(from, to) {
            Err(e) if cfg!(windows) && wait < 500 && matches!(e.raw_os_error(), Some(5 | 32 | 33)) => {
                std::thread::sleep(Duration::from_millis(wait));
                wait *= 2;
            }
            r => return r,
        }
    }
}

/// Remove unfinished files left by a crash. Only our own, and only when no longer being written.
pub fn clean_temp(dir: &Path) -> usize {
    let old = |p: &Path| fs::metadata(p).and_then(|m| m.modified()).is_ok_and(|t| SystemTime::now().duration_since(t).is_ok_and(|d| d > Duration::from_secs(60)));
    fs::read_dir(dir).into_iter().flatten().flatten().filter(|e| e.file_name().to_string_lossy().starts_with(TEMP_MARK) && old(&e.path()) && fs::remove_file(e.path()).is_ok()).count()
}

pub fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

/// Every state file: what it is, its version, and the data.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Envelope {
    format: String,
    format_version: u32,
    #[serde(default)]
    saved_at: u64,
    data: Value,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Origin {
    /// Nothing saved yet.
    New,
    File,
    /// The file was damaged; an earlier copy was used.
    Backup,
    /// The file and every copy were damaged.
    Lost,
}
#[derive(Debug)]
pub struct Loaded<T> {
    pub value: T,
    pub origin: Origin,
    pub diagnostics: Vec<Diagnostic>,
}

/// Upgrades data by one version.
pub type Step = fn(Value) -> std::result::Result<Value, String>;

/// One kind of state file: its name, its current version, and how to bring older versions forward.
pub struct Kind<'a> {
    pub name: &'a str,
    /// `steps[0]` takes version 1 to 2, and so on. The current version is `steps.len() + 1`.
    pub steps: &'static [Step],
}
impl Kind<'_> {
    fn version(&self) -> u32 {
        self.steps.len() as u32 + 1
    }
}

/// A folder of JSON state files. Never inside a vault.
#[derive(Debug, Clone)]
pub struct Store {
    dir: PathBuf,
}
impl Store {
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        Self { dir: dir.into() }
    }
    pub fn dir(&self) -> &Path {
        &self.dir
    }
    fn file(&self, k: &Kind) -> PathBuf {
        self.dir.join(format!("{}.json", k.name))
    }
    fn backups(&self) -> PathBuf {
        self.dir.join("backups")
    }

    /// Copies of a file, newest first.
    pub fn backup_files(&self, name: &str) -> Vec<PathBuf> {
        let start = format!("{name}.");
        let mut v: Vec<PathBuf> = fs::read_dir(self.backups()).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.file_name().is_some_and(|n| n.to_string_lossy().strip_prefix(&start).is_some_and(|r| r.strip_suffix(".json").is_some_and(|d| d.bytes().all(|b| b.is_ascii_digit()))))).collect();
        v.sort_by(|a, b| b.cmp(a));
        v
    }

    fn decode<T: DeserializeOwned>(&self, k: &Kind, path: &Path) -> std::result::Result<(T, u32), (bool, String)> {
        let text = fs::read(path).map_err(|e| (false, e.to_string()))?;
        let e: Envelope = serde_json::from_slice(&text).map_err(|e| (false, format!("it is not complete or not valid JSON ({e})")))?;
        let format = format!("cindrix-{}", k.name);
        if e.format != format {
            return Err((false, format!("it says it is \"{}\", not \"{format}\"", e.format)));
        }
        if e.format_version > k.version() {
            return Err((true, format!("it was saved by a newer Codex (version {}; this build reads up to {})", e.format_version, k.version())));
        }
        if e.format_version == 0 {
            return Err((false, "it has no usable version".into()));
        }
        let mut data = e.data;
        for (i, step) in k.steps.iter().enumerate().skip(e.format_version as usize - 1) {
            data = step(data).map_err(|m| (false, format!("the update from version {} to {} failed: {m}", i + 1, i + 2)))?;
        }
        Ok((serde_json::from_value(data).map_err(|e| (false, format!("its contents are not valid: {e}")))?, e.format_version))
    }

    /// Read a state file. Damage is set aside, not deleted, and the newest good copy is used instead.
    /// A file from a newer Codex is an error, so it is never replaced by this one.
    pub fn load<T: DeserializeOwned + Default>(&self, k: &Kind) -> Result<Loaded<T>> {
        clean_temp(&self.dir);
        let path = self.file(k);
        let mut diagnostics = vec![];
        let shown = crate::paths::display(&path);
        let missing = !path.exists();
        if !missing {
            match self.decode::<T>(k, &path) {
                Ok((value, version)) => {
                    if version < k.version() {
                        // Keep the older file exactly as it was before anything writes the new form.
                        self.copy_to_backup(k, &path)?;
                        diagnostics.push(Diagnostic::info("state.migrated", format!("{} was updated from version {version} to {}. The earlier file is in backups.", k.name, k.version())).at(shown));
                    }
                    return Ok(Loaded { value, origin: Origin::File, diagnostics });
                }
                Err((true, why)) => return Err(VaultError::new("state.newer-version", format!("{} was not opened: {why}. Nothing was changed.", k.name)).at(shown)),
                Err((false, why)) => {
                    let aside = self.dir.join(format!("{}.damaged-{}.json", k.name, now_ms()));
                    let kept = fs::rename(&path, &aside).is_ok();
                    diagnostics.push(Diagnostic::warn("state.damaged", format!("{} could not be used: {why}.{}", k.name, if kept { " The damaged file was kept beside it." } else { "" })).at(shown.clone()));
                }
            }
        }
        for b in self.backup_files(k.name) {
            if let Ok((value, _)) = self.decode::<T>(k, &b) {
                if missing {
                    diagnostics.push(Diagnostic::warn("state.missing", format!("{} was missing.", k.name)).at(shown.clone()));
                }
                diagnostics.push(Diagnostic::warn("state.recovered", format!("{} was restored from the copy {}.", k.name, b.file_name().unwrap_or_default().to_string_lossy())).at(shown));
                return Ok(Loaded { value, origin: Origin::Backup, diagnostics });
            }
        }
        let origin = if diagnostics.is_empty() { Origin::New } else { Origin::Lost };
        Ok(Loaded { value: T::default(), origin, diagnostics })
    }

    /// Save a state file. The file it replaces is copied to backups first, if it is good and differs.
    pub fn save<T: Serialize>(&self, k: &Kind, value: &T) -> Result<()> {
        let path = self.file(k);
        let data = serde_json::to_value(value).map_err(|e| VaultError::new("state.invalid", e.to_string()))?;
        if let Ok(old) = fs::read(&path) {
            match serde_json::from_slice::<Envelope>(&old) {
                Ok(e) if e.format_version > k.version() => return Err(VaultError::new("state.newer-version", format!("{} was saved by a newer Codex and was not replaced.", k.name)).at(crate::paths::display(&path))),
                Ok(e) if e.data == data && e.format_version == k.version() => return Ok(()),
                Ok(_) => self.copy_to_backup(k, &path)?,
                Err(_) => {} // Damaged: load() deals with it; never let it push a good copy out of backups.
            }
        }
        let text = serde_json::to_vec_pretty(&Envelope { format: format!("cindrix-{}", k.name), format_version: k.version(), saved_at: now_ms(), data }).map_err(|e| VaultError::new("state.invalid", e.to_string()))?;
        atomic_write(&path, &text)
    }

    /// Keep one copy a minute, so quick changes do not push out every older state.
    fn copy_to_backup(&self, k: &Kind, path: &Path) -> Result<()> {
        let bytes = fs::read(path).map_err(|e| VaultError::io("read", path, &e))?;
        let have = self.backup_files(k.name);
        let old_version = serde_json::from_slice::<Envelope>(&bytes).is_ok_and(|e| e.format_version < k.version());
        if !old_version && have.first().is_some_and(|b| now_ms().saturating_sub(copied_at(b)) < 60_000) {
            return Ok(());
        }
        atomic_write(&self.backups().join(format!("{}.{:015}.json", k.name, now_ms())), &bytes)?;
        let mut days: Vec<u64> = vec![];
        for (i, b) in self.backup_files(k.name).iter().enumerate() {
            let day = copied_at(b) / DAY;
            let last_of_day = !days.contains(&day);
            if last_of_day {
                days.push(day);
            }
            if i >= BACKUPS && !(last_of_day && days.len() <= BACKUP_DAYS) {
                let _ = fs::remove_file(b);
            }
        }
        Ok(())
    }
}

fn copied_at(p: &Path) -> u64 {
    p.file_stem().and_then(|s| s.to_string_lossy().rsplit('.').next().and_then(|d| d.parse().ok())).unwrap_or(0)
}

/// Keep a dated copy of a document before it is replaced. Copies live outside the vault.
pub fn backup_document(dir: &Path, rel: &str, bytes: &[u8]) -> Result<PathBuf> {
    let hash = crate::identity::hash(rel.as_bytes());
    let to = dir.join(&hash[..16]).join(format!("{:015}-{}", now_ms(), crate::paths::file_name(rel)));
    atomic_write(&to, bytes)?;
    Ok(to)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    const V1: Kind = Kind { name: "thing", steps: &[] };
    const V2: Kind = Kind { name: "thing", steps: &[|v| v.get("n").cloned().map(|n| json!({ "count": n })).ok_or("no n".into())] };
    fn store() -> (tempfile::TempDir, Store) {
        let d = tempfile::tempdir().unwrap();
        let s = Store::new(d.path().join("state"));
        (d, s)
    }

    #[test]
    fn round_trip_and_first_start() {
        let (_d, s) = store();
        let l: Loaded<Value> = s.load(&V1).unwrap();
        assert_eq!((l.origin, l.diagnostics.len()), (Origin::New, 0));
        s.save(&V1, &json!({"n": 1})).unwrap();
        let l: Loaded<Value> = s.load(&V1).unwrap();
        assert_eq!((l.value, l.origin), (json!({"n": 1}), Origin::File));
    }

    #[test]
    fn damage_is_kept_aside_and_the_last_good_copy_used() {
        let (_d, s) = store();
        s.save(&V1, &json!({"n": 1})).unwrap();
        s.save(&V1, &json!({"n": 2})).unwrap(); // copies n=1
        let f = s.file(&V1);
        let whole = fs::read(&f).unwrap();
        fs::write(&f, &whole[..whole.len() / 2]).unwrap(); // an interrupted write by something else
        let l: Loaded<Value> = s.load(&V1).unwrap();
        assert_eq!((l.value, l.origin), (json!({"n": 1}), Origin::Backup));
        assert_eq!(l.diagnostics.iter().map(|d| d.code.as_str()).collect::<Vec<_>>(), ["state.damaged", "state.recovered"]);
        assert!(fs::read_dir(s.dir()).unwrap().flatten().any(|e| e.file_name().to_string_lossy().contains("damaged")));
        for b in s.backup_files("thing") {
            fs::write(b, "").unwrap();
        }
        fs::write(&f, "\0\0\0").unwrap();
        assert_eq!(s.load::<Value>(&V1).unwrap().origin, Origin::Lost);
    }

    #[test]
    fn a_newer_file_is_never_replaced() {
        let (_d, s) = store();
        s.save(&V2, &json!({"count": 1})).unwrap();
        let before = fs::read(s.file(&V1)).unwrap();
        assert_eq!(s.load::<Value>(&V1).unwrap_err().code, "state.newer-version");
        assert_eq!(s.save(&V1, &json!({"n": 5})).unwrap_err().code, "state.newer-version");
        assert_eq!(fs::read(s.file(&V1)).unwrap(), before);
    }

    #[test]
    fn migration_keeps_the_old_file_and_failure_changes_nothing() {
        let (_d, s) = store();
        s.save(&V1, &json!({"n": 7})).unwrap();
        let old = fs::read(s.file(&V1)).unwrap();
        let l: Loaded<Value> = s.load(&V2).unwrap();
        assert_eq!((l.value, l.diagnostics[0].code.as_str()), (json!({"count": 7}), "state.migrated"));
        assert_eq!(fs::read(&s.backup_files("thing")[0]).unwrap(), old);

        let (_d, s) = store();
        s.save(&V1, &json!({"other": 7})).unwrap();
        let l: Loaded<Value> = s.load(&V2).unwrap();
        assert_eq!((l.origin, l.diagnostics[0].code.as_str()), (Origin::Lost, "state.damaged"));
        assert!(l.diagnostics[0].message.contains("failed: no n"));
    }

    #[test]
    fn a_failed_write_leaves_the_old_file_and_no_litter() {
        let (d, _) = store();
        let target = d.path().join("folder");
        fs::create_dir_all(target.join("x")).unwrap(); // a folder cannot be replaced by a file
        assert!(atomic_write(&target, b"new").is_err());
        assert!(target.join("x").is_dir());
        let f = d.path().join("ro.json");
        fs::write(&f, "old").unwrap();
        let mut p = fs::metadata(&f).unwrap().permissions();
        p.set_readonly(true);
        fs::set_permissions(&f, p.clone()).unwrap();
        assert_eq!(atomic_write(&f, b"new").unwrap_err().code, "fs.permission-denied");
        assert_eq!(fs::read(&f).unwrap(), b"old");
        assert!(!fs::read_dir(d.path()).unwrap().flatten().any(|e| e.file_name().to_string_lossy().contains("tmp")));
        #[allow(clippy::permissions_set_readonly_false)]
        p.set_readonly(false);
        fs::set_permissions(&f, p).unwrap();
    }

    #[test]
    fn copies_are_limited() {
        let (_d, s) = store();
        for i in 0..9 {
            atomic_write(&s.backups().join(format!("thing.{i:015}.json")), b"{}").unwrap();
        }
        atomic_write(&s.backups().join("thing-other.000000000000001.json"), b"{}").unwrap();
        s.save(&V1, &json!(1)).unwrap();
        s.save(&V1, &json!(2)).unwrap();
        assert_eq!(s.backup_files("thing").len(), BACKUPS);
        assert_eq!(s.backup_files("thing-other").len(), 1);
    }

    #[test]
    fn the_last_copy_of_each_day_is_kept_for_a_week() {
        let (_d, s) = store();
        let today = now_ms() / DAY;
        for back in 1..=12 {
            for part in [1, 2] {
                atomic_write(&s.backups().join(format!("thing.{:015}.json", (today - back) * DAY + part)), b"{}").unwrap();
            }
        }
        s.save(&V1, &json!(1)).unwrap();
        s.save(&V1, &json!(2)).unwrap();
        let left: Vec<u64> = s.backup_files("thing").iter().map(|p| copied_at(p)).collect();
        for back in 1..=6 {
            assert!(left.contains(&((today - back) * DAY + 2)), "{back} days ago: {left:?}");
        }
        assert!(left.len() <= BACKUPS + BACKUP_DAYS);
        assert!(left.iter().all(|t| t / DAY >= today - 7));
    }
}
