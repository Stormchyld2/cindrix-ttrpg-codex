//! Campaigns, characters, maps, notes and settings as files.
//!
//! The interface keeps its working copy in the web view's storage, which is quick but can be cleared or lost with the
//! web view. Every change is also written here: complete or not at all, with dated copies. At the start the interface
//! takes back whatever its own storage has lost.
use crate::runtime::log_line;
use codex_vault::error::{Diagnostic, VaultError};
use codex_vault::identity::hash;
use codex_vault::store::{Kind, Store};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, Condvar, Mutex, MutexGuard};

type Result<T> = std::result::Result<T, VaultError>;
const MAX_KEY: usize = 200;

/// `text` is exactly what the interface stored. None records a deliberate removal.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Record {
    pub key: String,
    pub text: Option<String>,
}
#[derive(Serialize)]
pub struct AllRecords {
    pub records: Vec<Record>,
    pub diagnostics: Vec<Diagnostic>,
}

#[derive(Default)]
struct Queue {
    /// Newest text for each key not yet on disk.
    waiting: HashMap<String, Option<String>>,
    order: Vec<String>,
    writing: bool,
    stop: bool,
}
struct Shared {
    store: Store,
    queue: Mutex<Queue>,
    changed: Condvar,
}
pub struct Records {
    shared: Arc<Shared>,
    writer: Mutex<Option<std::thread::JoinHandle<()>>>,
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}
/// A readable file name that cannot collide or leave the folder.
fn file_name(key: &str) -> String {
    let plain: String = key.chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '-' }).take(60).collect();
    format!("{plain}-{}", &hash(key.as_bytes())[..8])
}

impl Records {
    /// `failed` is told when something could not be saved, with the key and the reason.
    pub fn new(data: &Path, failed: impl Fn(&str, &VaultError) + Send + 'static) -> Self {
        let shared = Arc::new(Shared { store: Store::new(data.join("records")), queue: Mutex::default(), changed: Condvar::new() });
        let s = shared.clone();
        let writer = std::thread::Builder::new().name("records".into()).spawn(move || loop {
            let (key, text) = {
                let mut q = lock(&s.queue);
                loop {
                    if !q.order.is_empty() {
                        let key = q.order.remove(0);
                        let text = q.waiting.remove(&key).flatten();
                        q.writing = true;
                        break (key, text);
                    }
                    if q.stop {
                        return;
                    }
                    q = s.changed.wait(q).unwrap_or_else(|e| e.into_inner());
                }
            };
            let name = file_name(&key);
            if let Err(e) = s.store.save(&Kind { name: &name, steps: &[] }, &Record { key: key.clone(), text }) {
                log_line("error", &format!("record not saved: {key} {} {}", e.code, e.message));
                failed(&key, &e);
            }
            lock(&s.queue).writing = false;
            s.changed.notify_all();
        });
        Self { shared, writer: Mutex::new(writer.inspect_err(|e| log_line("error", &format!("record writer: {e}"))).ok()) }
    }

    /// Returns at once; the newest text for a key wins.
    pub fn put(&self, key: String, text: Option<String>) -> Result<()> {
        if key.is_empty() || key.len() > MAX_KEY {
            return Err(VaultError::new("record.invalid-key", "That is not a usable record name."));
        }
        let mut q = lock(&self.shared.queue);
        if q.waiting.insert(key.clone(), text).is_none() {
            q.order.push(key);
        }
        self.shared.changed.notify_all();
        Ok(())
    }

    pub fn load(&self) -> AllRecords {
        self.flush();
        let mut out = AllRecords { records: vec![], diagnostics: vec![] };
        let dir = self.shared.store.dir();
        let json = |p: &Path| p.file_name().and_then(|n| n.to_str()).and_then(|n| n.strip_suffix(".json")).map(str::to_string);
        let mut names: Vec<String> = std::fs::read_dir(dir).into_iter().flatten().flatten().filter_map(|e| json(&e.path())).collect();
        // A record whose file is gone may still have copies.
        names.extend(std::fs::read_dir(dir.join("backups")).into_iter().flatten().flatten().filter_map(|e| json(&e.path())).filter_map(|n| n.rsplit_once('.').map(|x| x.0.to_string())));
        names.sort();
        names.dedup();
        for name in names.iter().filter(|n| !n.contains(".damaged-") && !n.starts_with('.')) {
            match self.shared.store.load::<Record>(&Kind { name, steps: &[] }) {
                Ok(l) => {
                    out.diagnostics.extend(l.diagnostics);
                    if file_name(&l.value.key) == *name {
                        if l.origin == codex_vault::store::Origin::Backup {
                            // Make the recovered text the current file again.
                            let _ = self.put(l.value.key.clone(), l.value.text.clone());
                        }
                        out.records.push(l.value);
                    }
                }
                Err(e) => out.diagnostics.push(e.into()),
            }
        }
        out
    }

    /// Wait until everything handed over is on disk.
    pub fn flush(&self) {
        if lock(&self.writer).is_none() {
            return;
        }
        let mut q = lock(&self.shared.queue);
        while !q.order.is_empty() || q.writing {
            q = self.shared.changed.wait(q).unwrap_or_else(|e| e.into_inner());
        }
    }
    pub fn stop(&self) {
        lock(&self.shared.queue).stop = true;
        self.shared.changed.notify_all();
        // The writer finishes what is waiting first.
        if let Some(w) = lock(&self.writer).take() {
            let _ = w.join();
        }
    }
}

#[tauri::command]
pub async fn records_load(app: tauri::AppHandle) -> Result<AllRecords> {
    use tauri::Manager;
    tauri::async_runtime::spawn_blocking(move || app.state::<Records>().load()).await.map_err(|e| VaultError::new("app.internal", e.to_string()))
}
/// Not async on purpose: calls arrive in order, and handing over is quick.
#[tauri::command]
pub fn record_put(records: tauri::State<'_, Records>, key: String, text: Option<String>) -> Result<()> {
    records.put(key, text)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn records(d: &Path) -> Records {
        Records::new(d, |_, _| {})
    }
    fn get(r: &AllRecords, key: &str) -> Option<Option<String>> {
        r.records.iter().find(|x| x.key == key).map(|x| x.text.clone())
    }

    #[test]
    fn text_comes_back_exactly_after_a_restart_and_removals_are_kept() {
        let d = tempfile::tempdir().unwrap();
        let r = records(d.path());
        let odd = "{ \"b\":1,  \"a\": 1.0, \"é\":\"\u{0}\" }";
        r.put("app:campaign".into(), Some(odd.into())).unwrap();
        r.put("app-campaign".into(), Some("2".into())).unwrap();
        r.put("gone".into(), Some("1".into())).unwrap();
        r.put("gone".into(), None).unwrap();
        r.stop();
        let l = records(d.path()).load();
        assert_eq!(get(&l, "app:campaign"), Some(Some(odd.into())));
        assert_eq!(get(&l, "app-campaign"), Some(Some("2".into())), "similar names stay apart");
        assert_eq!(get(&l, "gone"), Some(None));
        assert!(l.diagnostics.is_empty());
    }

    #[test]
    fn the_newest_text_wins_and_stopping_waits_for_it() {
        let d = tempfile::tempdir().unwrap();
        let r = records(d.path());
        for i in 0..500 {
            r.put("k".into(), Some(i.to_string())).unwrap();
        }
        r.stop();
        assert_eq!(get(&records(d.path()).load(), "k"), Some(Some("499".into())));
    }

    #[test]
    fn a_damaged_or_missing_file_comes_back_from_its_copy() {
        for damage in [true, false] {
            let d = tempfile::tempdir().unwrap();
            let r = records(d.path());
            for t in ["1", "2"] {
                r.put("k".into(), Some(t.into())).unwrap();
                r.flush();
            }
            r.stop();
            let f = d.path().join("records").join(format!("{}.json", file_name("k")));
            if damage { std::fs::write(&f, "{ha").unwrap() } else { std::fs::remove_file(&f).unwrap() }
            let r = records(d.path());
            let l = r.load();
            r.stop();
            assert_eq!(get(&l, "k"), Some(Some("1".into())));
            assert!(!l.diagnostics.is_empty());
            let l = records(d.path()).load();
            assert!(l.diagnostics.is_empty(), "said once: {:?}", l.diagnostics);
        }
    }

    #[test]
    fn a_failed_save_is_reported() {
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join("records"), "in the way").unwrap();
        let (tx, rx) = std::sync::mpsc::channel();
        let r = Records::new(d.path(), move |k, _| tx.send(k.to_string()).unwrap());
        r.put("k".into(), Some("1".into())).unwrap();
        r.flush();
        assert_eq!(rx.recv().unwrap(), "k");
        assert!(r.put(String::new(), None).is_err());
        assert!(r.put("x".repeat(201), None).is_err());
    }
}
