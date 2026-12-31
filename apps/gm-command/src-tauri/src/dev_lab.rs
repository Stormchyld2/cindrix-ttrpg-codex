//! The Dev Lab workspace. Everything it does is in the `devlab-workspace` crate; this only passes calls on. It opens
//! nothing and starts nothing until one of its screens is used, and Codex Studio never calls it.
use crate::runtime::log_line;
use devlab_workspace::Lab;
use serde_json::Value;
use std::path::Path;
use std::sync::Arc;
use tauri::{AppHandle, Emitter};

pub struct DevLab(Arc<Lab>);

pub fn state(data: &Path, app: AppHandle) -> DevLab {
    DevLab(Arc::new(Lab::new(data, move |view| {
        let _ = app.emit_to("main", "dev-lab-session", view);
    })))
}

#[tauri::command]
pub async fn dev_lab_call(lab: tauri::State<'_, DevLab>, op: String, args: Value) -> Result<Value, String> {
    let lab = lab.0.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let r = lab.call(&op, args);
        if let Err(e) = &r {
            // The words of a question or an action are the user's own, so only the operation is logged.
            log_line("info", &format!("dev lab {op} refused length={}", e.len()));
        }
        r
    })
    .await
    .map_err(|e| format!("The Dev Lab stopped unexpectedly: {e}"))?
}
