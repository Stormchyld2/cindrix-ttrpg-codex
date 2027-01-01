//! The vault commands the interface can call. They are thin: all rules are in the `codex-vault` crate, and the open
//! folders are held here, so the interface names a vault by id and never passes a folder to read from.
use crate::runtime::log_line;
use codex_vault::authority::{Access, LibraryDefinition};
use codex_vault::error::{Diagnostic, VaultError};
use codex_vault::scan::FileEntry;
use codex_vault::search::{Query, Results};
use codex_vault::service::{Changes, DocumentItem, DocumentView, FoundTable, Summary, TableItem, VaultService};
use codex_vault::store::{Kind, Store};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;

type Result<T> = std::result::Result<T, VaultError>;

/// The only place the application names the libraries it ships knowledge of.
const LIBRARIES: [&str; 1] = [include_str!("../../../../libraries/cindrix-foundation/library.yaml")];
const WORKSPACE: Kind = Kind { name: "workspace", steps: &[] };
const RECENT: usize = 12;
/// Files the system may open in another program. Everything else, programs above all, is only shown in its folder.
const OPENABLE: [&str; 21] = ["pdf", "png", "jpg", "jpeg", "gif", "webp", "svg", "txt", "csv", "tsv", "json", "yaml", "yml", "html", "htm", "docx", "odt", "xlsx", "ods", "pptx", "epub"];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KnownVault {
    pub id: String,
    pub path: String,
    pub title: String,
    pub access: Access,
}
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Place {
    pub document: String,
    pub anchor: Option<String>,
}
/// What to put back after a restart.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Workspace {
    /// Most recent first.
    pub vaults: Vec<KnownVault>,
    pub selected: Option<String>,
    /// Last document read, by vault id.
    pub places: BTreeMap<String, Place>,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Restored {
    pub workspace: Workspace,
    pub vault: Option<Summary>,
    /// Why the last vault could not be opened. It stays selected, so it can be tried again.
    pub problem: Option<VaultError>,
    pub notes: Vec<Diagnostic>,
}

pub struct Vaults {
    service: Arc<VaultService>,
    store: Store,
    workspace: Mutex<Workspace>,
    notes: Vec<Diagnostic>,
}

impl Vaults {
    pub fn new(data: &Path, tell: impl Fn(Changes) + Send + Sync + 'static) -> Result<Self> {
        let libraries = LIBRARIES.iter().map(|t| LibraryDefinition::parse(t)).collect::<Result<Vec<_>>>()?;
        let store = Store::new(data.to_path_buf());
        // A workspace from a newer Codex is not overwritten: this run starts empty and saving is refused.
        let (workspace, notes) = match store.load::<Workspace>(&WORKSPACE) {
            Ok(l) => (l.value, l.diagnostics),
            Err(e) => (Workspace::default(), vec![e.into()]),
        };
        for n in &notes {
            log_line("warn", &format!("workspace: {} {}", n.code, n.message));
        }
        Ok(Self { service: Arc::new(VaultService::new(data, libraries, Some(Arc::new(tell)))), store, workspace: Mutex::new(workspace), notes })
    }

    /// The one vault service of the application.
    pub fn service(&self) -> Arc<VaultService> {
        self.service.clone()
    }

    fn change(&self, f: impl FnOnce(&mut Workspace)) -> Result<()> {
        let mut w = self.workspace.lock().unwrap_or_else(|e| e.into_inner());
        let before = w.clone();
        f(&mut w);
        if *w == before {
            return Ok(());
        }
        self.store.save(&WORKSPACE, &*w).inspect_err(|e| log_line("error", &format!("workspace not saved: {} {}", e.code, e.message)))
    }

    pub fn open(&self, path: &Path, access: Access) -> Result<Summary> {
        let (s, _) = self.service.open(path, access).inspect_err(|e| log_line("warn", &format!("vault not opened: {} {}", e.code, e.message)))?;
        self.service.watch(&s.id)?;
        log_line("info", &format!("vault open id={} documents={} library={}", s.id, s.documents, s.library.as_ref().map_or("none", |l| &l.id)));
        self.change(|w| {
            w.vaults.retain(|v| v.id != s.id);
            w.vaults.insert(0, KnownVault { id: s.id.clone(), path: s.path.clone(), title: s.title.clone(), access });
            w.vaults.truncate(RECENT);
            let Workspace { vaults, places, .. } = w;
            places.retain(|id, _| vaults.iter().any(|v| v.id == *id));
            w.selected = Some(s.id.clone());
        })?;
        Ok(s)
    }

    pub fn restore(&self) -> Restored {
        let w = self.workspace.lock().unwrap_or_else(|e| e.into_inner()).clone();
        let last = w.selected.as_ref().and_then(|id| w.vaults.iter().find(|v| v.id == *id)).cloned();
        let (vault, problem) = match last.map(|v| self.open(&PathBuf::from(v.path), v.access)) {
            Some(Ok(s)) => (Some(s), None),
            Some(Err(e)) => (None, Some(e)),
            None => (None, None),
        };
        Restored { workspace: self.workspace.lock().unwrap_or_else(|e| e.into_inner()).clone(), vault, problem, notes: self.notes.clone() }
    }

    pub fn close(&self, id: &str) -> Result<()> {
        self.service.close(id);
        self.change(|w| if w.selected.as_deref() == Some(id) { w.selected = None })
    }
    pub fn close_all(&self) {
        self.service.open_ids().iter().for_each(|id| self.service.close(id));
    }
}

/// Vault work can take a second or wait for a slow drive, so it never runs on the window's thread.
async fn work<T: Send + 'static>(app: AppHandle, f: impl FnOnce(&Vaults) -> Result<T> + Send + 'static) -> Result<T> {
    tauri::async_runtime::spawn_blocking(move || f(&app.state::<Vaults>())).await.map_err(|e| {
        log_line("error", &format!("vault task: {e}"));
        VaultError::new("app.internal", "The Codex could not finish that. The log has the details.")
    })?
}

#[tauri::command]
pub async fn vault_restore(app: AppHandle) -> Result<Restored> {
    work(app, |v| Ok(v.restore())).await
}
/// Ask for a folder with the system's own dialog. None when the user cancels.
#[tauri::command]
pub async fn vault_choose(app: AppHandle) -> Result<Option<Summary>> {
    let dialogs = app.clone();
    work(app, move |v| {
        let Some(folder) = dialogs.dialog().file().set_title("Choose a vault folder").blocking_pick_folder() else { return Ok(None) };
        let path = folder.into_path().map_err(|e| VaultError::new("vault.unavailable", e.to_string()))?;
        v.open(&path, Access::ReadOnly).map(Some)
    })
    .await
}
#[tauri::command]
pub async fn vault_open(app: AppHandle, path: String) -> Result<Summary> {
    work(app, move |v| {
        // Windows' "Copy as path" adds quotation marks.
        let path = PathBuf::from(path.trim().trim_matches('"'));
        if !path.is_absolute() {
            return Err(VaultError::new("vault.not-absolute", "Enter the full path of the folder."));
        }
        v.open(&path, Access::ReadOnly)
    })
    .await
}
#[tauri::command]
pub async fn vault_close(app: AppHandle, vault: String) -> Result<()> {
    work(app, move |v| v.close(&vault)).await
}
#[tauri::command]
pub async fn vault_forget(app: AppHandle, vault: String) -> Result<()> {
    work(app, move |v| {
        v.close(&vault)?;
        v.change(|w| {
            w.vaults.retain(|k| k.id != vault);
            w.places.remove(&vault);
        })
    })
    .await
}
#[tauri::command]
pub async fn vault_summary(app: AppHandle, vault: String) -> Result<Summary> {
    work(app, move |v| v.service.summary(&vault)).await
}
/// `rebuild` reads every file again instead of only those that look changed.
#[tauri::command]
pub async fn vault_refresh(app: AppHandle, vault: String, rebuild: bool) -> Result<Changes> {
    work(app, move |v| if rebuild { v.service.rebuild(&vault) } else { v.service.refresh(&vault) }).await
}
/// Rule tables, found by the headings of their columns.
#[tauri::command]
pub async fn vault_tables(app: AppHandle, vault: String, headers: Vec<Vec<String>>) -> Result<Vec<FoundTable>> {
    work(app, move |v| v.service.tables(&vault, &headers)).await
}
/// Every table in force, without its text.
#[tauri::command]
pub async fn vault_table_list(app: AppHandle, vault: String) -> Result<Vec<TableItem>> {
    work(app, move |v| v.service.table_list(&vault)).await
}
/// The library's sheets for printing.
#[tauri::command]
pub async fn vault_forms(app: AppHandle, vault: String) -> Result<Vec<codex_vault::forms::Form>> {
    work(app, move |v| v.service.forms(&vault)).await
}
#[tauri::command]
pub async fn vault_form_page(app: AppHandle, vault: String, path: String) -> Result<String> {
    work(app, move |v| v.service.form_page(&vault, &path)).await
}
#[tauri::command]
pub async fn vault_documents(app: AppHandle, vault: String) -> Result<Vec<DocumentItem>> {
    work(app, move |v| v.service.documents(&vault)).await
}
#[tauri::command]
pub async fn vault_attachments(app: AppHandle, vault: String) -> Result<Vec<FileEntry>> {
    work(app, move |v| v.service.attachments(&vault)).await
}
#[tauri::command]
pub async fn vault_document(app: AppHandle, vault: String, key: String) -> Result<DocumentView> {
    work(app, move |v| v.service.document(&vault, &key)).await
}
#[tauri::command]
pub async fn vault_source(app: AppHandle, vault: String, path: String) -> Result<String> {
    work(app, move |v| v.service.source(&vault, &path)).await
}
#[tauri::command]
pub async fn vault_search(app: AppHandle, vault: String, query: Query) -> Result<Results> {
    work(app, move |v| v.service.search(&vault, &query)).await
}
#[tauri::command]
pub async fn vault_search_files(app: AppHandle, vault: String, text: String, limit: usize, everything: bool) -> Result<codex_vault::files::FileResults> {
    work(app, move |v| v.service.search_files(&vault, &text, limit, everything)).await
}
#[tauri::command]
pub async fn vault_diagnostics(app: AppHandle, vault: String) -> Result<Vec<Diagnostic>> {
    work(app, move |v| v.service.diagnostics(&vault)).await
}
#[tauri::command]
pub async fn vault_place(app: AppHandle, vault: String, place: Place) -> Result<()> {
    work(app, move |v| v.change(|w| if w.vaults.iter().any(|k| k.id == vault) { w.places.insert(vault, place); })).await
}
/// The bytes of a picture in the vault.
#[tauri::command]
pub async fn vault_picture(app: AppHandle, vault: String, path: String) -> Result<tauri::ipc::Response> {
    work(app, move |v| v.service.bytes(&vault, &path).map(tauri::ipc::Response::new)).await
}
/// Open a vault file in the program the system uses for it, or show it in its folder. Says which.
#[tauri::command]
pub async fn vault_open_file(app: AppHandle, vault: String, path: String) -> Result<&'static str> {
    let opener = app.clone();
    work(app, move |v| {
        let real = v.service.real_path(&vault, &path)?;
        // The system's programs do not all accept the \\?\ form.
        let shown = codex_vault::paths::display(&real);
        let safe = OPENABLE.contains(&codex_vault::paths::extension(&path).as_str());
        let done = if safe { opener.opener().open_path(shown, None::<&str>) } else { opener.opener().reveal_item_in_dir(shown) };
        done.map_err(|e| VaultError::new("app.open-failed", format!("The system could not open it: {e}")).at(path))?;
        Ok(if safe { "opened" } else { "shown" })
    })
    .await
}
/// Open a web or mail address in the user's browser. The interface asks first.
#[tauri::command]
pub async fn open_address(app: AppHandle, address: String) -> Result<()> {
    if !web_address(&address) {
        return Err(VaultError::new("app.address-refused", "Only web and mail addresses can be opened."));
    }
    app.opener().open_url(address, None::<&str>).map_err(|e| VaultError::new("app.open-failed", format!("The system could not open it: {e}")))
}
fn web_address(a: &str) -> bool {
    let l = a.to_ascii_lowercase();
    ["http://", "https://", "mailto:"].iter().any(|s| l.starts_with(s) && l.len() > s.len()) && !a.chars().any(|c| c.is_control() || c.is_whitespace() || c == '"')
}

#[tauri::command]
pub fn runtime_info(runtime: State<'_, crate::runtime::Runtime>) -> crate::runtime::RuntimeInfo {
    runtime.info.clone()
}
#[tauri::command]
pub fn runtime_ready(runtime: State<'_, crate::runtime::Runtime>) {
    runtime.ready();
}
/// Errors in the interface go to the same log.
#[tauri::command]
pub fn runtime_log(level: String, message: String) {
    let level = if ["info", "warn", "error"].contains(&level.as_str()) { level } else { "info".into() };
    log_line(&level, &format!("interface: {message}"));
}
#[tauri::command]
pub fn runtime_log_tail(runtime: State<'_, crate::runtime::Runtime>) -> String {
    crate::runtime::log_tail(Path::new(&runtime.info.log_file), 200)
}

pub fn tell(app: &AppHandle, c: Changes) {
    log_line("info", &format!("vault changed id={} added={} changed={} removed={} moved={} available={:?}", c.vault, c.added.len(), c.changed.len(), c.removed.len(), c.moved.len(), c.available));
    let _ = app.emit_to("main", "vault-changed", c);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vaults(data: &Path) -> Vaults {
        Vaults::new(data, |_| {}).unwrap()
    }

    #[test]
    fn the_last_vault_and_document_come_back_after_a_restart() {
        let (data, folder) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        std::fs::write(folder.path().join("A.md"), "# A\n").unwrap();
        let v = vaults(data.path());
        assert!(v.restore().vault.is_none());
        let id = v.open(folder.path(), Access::ReadOnly).unwrap().id;
        let place = Place { document: "A.md".into(), anchor: Some("a".into()) };
        v.change(|w| { w.places.insert(id.clone(), place.clone()); }).unwrap();
        v.close_all();
        drop(v);
        let r = vaults(data.path()).restore();
        assert_eq!(r.vault.unwrap().id, id);
        assert_eq!(r.workspace.places[&id], place);

        // Closing a vault on purpose is remembered too.
        let v = vaults(data.path());
        v.restore();
        v.close(&id).unwrap();
        let r = vaults(data.path()).restore();
        assert!(r.vault.is_none() && r.problem.is_none());
        assert_eq!(r.workspace.vaults.len(), 1, "still offered");
    }

    #[test]
    fn a_missing_vault_is_reported_and_stays_selected() {
        let (data, holder) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let (here, away) = (holder.path().join("v"), holder.path().join("w"));
        std::fs::create_dir(&here).unwrap();
        let id = vaults(data.path()).open(&here, Access::ReadOnly).unwrap().id;
        std::fs::rename(&here, &away).unwrap();
        let r = vaults(data.path()).restore();
        assert_eq!(r.problem.unwrap().code, "vault.not-found");
        assert_eq!(r.workspace.selected.as_ref(), Some(&id));
        std::fs::rename(&away, &here).unwrap();
        assert_eq!(vaults(data.path()).restore().vault.unwrap().id, id);
    }

    #[test]
    fn a_damaged_workspace_uses_the_last_good_copy_or_starts_clean() {
        let (data, folder) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        vaults(data.path()).open(folder.path(), Access::ReadOnly).unwrap();
        std::fs::write(data.path().join("workspace.json"), "{ damaged").unwrap();
        let r = vaults(data.path()).restore();
        assert!(!r.notes.is_empty(), "the user is told");
    }

    #[test]
    fn only_web_and_mail_addresses() {
        for a in ["https://example.com/a?b=c", "HTTP://x.y", "mailto:a@b.c"] {
            assert!(web_address(a), "{a}");
        }
        for a in ["file:///c:/x", "javascript:alert(1)", "https://", "C:\\x.exe", "ms-settings:", "https://x y", "http://x\n", ""] {
            assert!(!web_address(a), "{a}");
        }
    }

    #[test]
    fn programs_are_never_opened() {
        for e in ["exe", "bat", "cmd", "ps1", "lnk", "url", "js", "vbs", "msi", "scr", "com", "hta", "docm", "sh", ""] {
            assert!(!OPENABLE.contains(&e));
        }
    }
}
