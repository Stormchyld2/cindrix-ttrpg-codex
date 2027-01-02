//! Project folders: campaigns, worlds, adventures and manuscripts.
//!
//! What a project is and how its files change is in the `codex-projects` crate. The open project is also a vault of
//! the shared vault service, so search, links and noticing outside changes are the same as for a rules library.
use crate::runtime::log_line;
use codex_projects::api::{reads_only, Projects as Files};
use codex_vault::authority::Access;
use codex_vault::service::{Changes, Summary, VaultService};
use codex_vault::store::{Kind, Store};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::Path;
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Manager};
use tauri_plugin_dialog::DialogExt;

type Result<T> = std::result::Result<T, String>;
const OPEN: Kind = Kind { name: "open-project", steps: &[] };

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct Saved {
    project: Option<String>,
}
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenProject {
    pub id: String,
    pub vault: Summary,
}
#[derive(Serialize)]
pub struct Current {
    project: Option<OpenProject>,
    /// Why the last project could not be opened.
    problem: Option<String>,
}

pub struct Projects {
    files: Files,
    vaults: Arc<VaultService>,
    store: Store,
    open: Mutex<Option<OpenProject>>,
    /// Told when our own change altered the open project's index.
    tell: Box<dyn Fn(Changes) + Send + Sync>,
}

impl Projects {
    pub fn new(data: &Path, vaults: Arc<VaultService>, tell: impl Fn(Changes) + Send + Sync + 'static) -> Self {
        Self { files: Files::new(data), vaults, store: Store::new(data), open: Mutex::default(), tell: Box::new(tell) }
    }
    fn lock(&self) -> std::sync::MutexGuard<'_, Option<OpenProject>> {
        self.open.lock().unwrap_or_else(|e| e.into_inner())
    }
    fn remember(&self, project: Option<String>) -> Result<()> {
        self.store.save(&OPEN, &Saved { project }).map_err(|e| e.message)
    }

    pub fn open(&self, id: &str) -> Result<OpenProject> {
        let root = self.files.root(id)?;
        let (vault, _) = self.vaults.open(&root, Access::ReadWrite).map_err(|e| e.message)?;
        self.vaults.watch(&vault.id).map_err(|e| e.message)?;
        let now = OpenProject { id: id.into(), vault };
        let before = self.lock().replace(now.clone());
        if let Some(b) = before.filter(|b| b.vault.id != now.vault.id) {
            self.vaults.close(&b.vault.id);
        }
        self.remember(Some(id.into()))?;
        log_line("info", &format!("project open id={id} documents={}", now.vault.documents));
        Ok(now)
    }
    pub fn close(&self) -> Result<()> {
        if let Some(b) = self.lock().take() {
            self.vaults.close(&b.vault.id);
        }
        self.remember(None)
    }
    pub fn current(&self) -> Current {
        if let Some(p) = self.lock().clone() {
            return Current { project: Some(p), problem: None };
        }
        match self.store.load::<Saved>(&OPEN).map(|l| l.value.project) {
            Ok(Some(id)) => match self.open(&id) {
                Ok(p) => Current { project: Some(p), problem: None },
                Err(e) => Current { project: None, problem: Some(e) },
            },
            Ok(None) => Current { project: None, problem: None },
            Err(e) => Current { project: None, problem: Some(e.message) },
        }
    }

    pub fn call(&self, project: Option<&str>, op: &str, args: &Value) -> Result<Value> {
        let done = match project {
            Some(id) => self.files.call_in(id, op, args),
            None => self.files.call(op, args),
        }
        .inspect_err(|e| log_line("warn", &format!("project {op}: {e}")))?;
        if !reads_only(op) {
            // Our own change is known at once instead of when the system reports it.
            let vault = self.lock().as_ref().filter(|p| Some(p.id.as_str()) == project).map(|p| p.vault.id.clone());
            if let Some(v) = vault {
                match self.vaults.refresh(&v) {
                    Ok(c) if !c.is_empty() => (self.tell)(c),
                    Ok(_) => {}
                    Err(e) => log_line("warn", &format!("project index: {}", e.message)),
                }
            }
        }
        Ok(done)
    }
}

async fn work<T: Send + 'static>(app: AppHandle, f: impl FnOnce(&Projects) -> Result<T> + Send + 'static) -> Result<T> {
    tauri::async_runtime::spawn_blocking(move || {
        f(&app.state::<Projects>())
    })
    .await
    .map_err(|e| {
        log_line("error", &format!("project task: {e}"));
        "The Codex could not finish that. The log has the details.".to_string()
    })?
}

#[tauri::command]
pub async fn project_call(app: AppHandle, project: Option<String>, op: String, args: Value) -> Result<Value> {
    work(app, move |p| p.call(project.as_deref(), &op, &args)).await
}
#[tauri::command]
pub async fn project_current(app: AppHandle) -> Result<Current> {
    work(app, |p| Ok(p.current())).await
}
#[tauri::command]
pub async fn project_open(app: AppHandle, project: String) -> Result<OpenProject> {
    work(app, move |p| p.open(&project)).await
}
#[tauri::command]
pub async fn project_close(app: AppHandle) -> Result<()> {
    work(app, |p| p.close()).await
}
#[tauri::command]
pub async fn project_audio(app: AppHandle, project: String, path: String) -> Result<tauri::ipc::Response> {
    work(app, move |p| p.files.audio(&project, &path).map(tauri::ipc::Response::new)).await
}
#[tauri::command]
pub async fn project_picture(app: AppHandle, project: String, path: String) -> Result<tauri::ipc::Response> {
    work(app, move |p| p.files.picture(&project, &path).map(tauri::ipc::Response::new)).await
}
/// Ask with the system's own dialog. Empty when the user cancels.
#[tauri::command]
pub async fn project_pick(app: AppHandle, what: String) -> Result<Vec<String>> {
    let dialogs = app.clone();
    work(app, move |_| {
        let d = dialogs.dialog().file();
        let picked = match what.as_str() {
            "folder" => d.set_title("Choose a folder").blocking_pick_folder().map(|f| vec![f]),
            "audio" => d.set_title("Add sounds").add_filter("Sound", &["mp3", "ogg", "oga", "opus", "wav", "flac", "m4a", "aac", "webm"]).blocking_pick_files(),
            "manuscript" => d.set_title("Choose the manuscript to bring in").add_filter("Manuscript", &["md", "markdown", "yw7", "pltr", "scrivx", "nwx"]).blocking_pick_file().map(|f| vec![f]),
            "import" => d.set_title("Choose the file to import").add_filter("RPG content", &["md", "markdown", "json", "xml", "zip", "mod", "pdf", "png", "jpg", "jpeg", "webp", "gif", "svg"]).blocking_pick_file().map(|f| vec![f]),
            "backup" => d.set_title("Choose the backup").add_filter("Backup", &["zip"]).blocking_pick_file().map(|f| vec![f]),
            _ => return Err("Nothing to choose.".into()),
        };
        picked.unwrap_or_default().into_iter().map(|f| f.into_path().map(|p| p.display().to_string()).map_err(|e| e.to_string())).collect()
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_open_project_is_searchable_and_comes_back_after_a_restart() {
        let (data, holder) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let service = || Arc::new(VaultService::new(data.path(), vec![], None));
        let v = service();
        let p = Projects::new(data.path(), v.clone(), |_| {});
        let made = p.call(None, "create_campaign", &json!({ "input": { "project_root": holder.path().join("Ash"), "name": "Ash", "setup_mode": "blank", "rules": { "pack_id": "cindrix-foundation" } } })).unwrap();
        let id = made["manifest"]["project_id"].as_str().unwrap();
        let open = p.open(id).unwrap();
        let doc = p.call(Some(id), "create_document", &json!({ "template": "empty", "folder": "Worldbuilding", "title": "Salt Gate" })).unwrap();
        // The shared index has it at once, under the document's own id.
        let found = v.documents(&open.vault.id).unwrap().into_iter().find(|d| d.title == "Salt Gate").unwrap();
        assert_eq!(found.id, doc["id"].as_str().unwrap());
        drop(p);
        let p = Projects::new(data.path(), service(), |_| {});
        assert_eq!(p.current().project.unwrap().id, id);
        p.close().unwrap();
        assert!(Projects::new(data.path(), service(), |_| {}).current().project.is_none());
    }
}
