//! Cindrix Codex desktop shell.
//!
//! The app runs in the webview. The shell adds casting: a second, chrome-free
//! window (label "cast") that the GM window feeds with player-facing images,
//! placed fullscreen on a chosen monitor (a TV or projector on HDMI, or a
//! wireless display Windows has added as a monitor). It loads the same bundled
//! page with `?cast=1`, so it needs no network.

mod cast_server;
mod companion;
mod dev_lab;
mod dlna;
mod projects;
mod records;
mod runtime;
mod vaults;

use serde::Serialize;
use std::sync::Mutex;
use tauri::{AppHandle, Manager, PhysicalPosition, WebviewUrl, WebviewWindowBuilder};

const CAST_LABEL: &str = "cast";

#[derive(Serialize)]
struct MonitorInfo {
    index: usize,
    name: String,
    width: u32,
    height: u32,
    primary: bool,
}

#[tauri::command]
fn list_monitors(app: AppHandle) -> Result<Vec<MonitorInfo>, String> {
    let monitors = app.available_monitors().map_err(|e| e.to_string())?;
    let primary = app.primary_monitor().map_err(|e| e.to_string())?;
    Ok(monitors
        .iter()
        .enumerate()
        .map(|(i, m)| MonitorInfo {
            index: i,
            name: m.name().cloned().unwrap_or_else(|| format!("Display {}", i + 1)),
            width: m.size().width,
            height: m.size().height,
            primary: primary.as_ref().map_or(false, |p| p.position() == m.position() && p.size() == m.size()),
        })
        .collect())
}

#[tauri::command]
fn open_cast_window(app: AppHandle, monitor: Option<usize>) -> Result<(), String> {
    if let Some(w) = app.get_webview_window(CAST_LABEL) {
        w.set_focus().ok();
        return Ok(());
    }
    let monitors = app.available_monitors().map_err(|e| e.to_string())?;
    let target = monitor.and_then(|i| monitors.get(i));
    let window = WebviewWindowBuilder::new(&app, CAST_LABEL, WebviewUrl::App("index.html?cast=1".into()))
        .title("Codex cast display")
        .inner_size(1280.0, 720.0)
        .decorations(false)
        .focused(false)
        .build()
        .map_err(|e| e.to_string())?;
    if let Some(m) = target {
        // Move onto the chosen monitor first, then go fullscreen there.
        window
            .set_position(PhysicalPosition::new(m.position().x, m.position().y))
            .map_err(|e| e.to_string())?;
    }
    window.set_fullscreen(true).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn close_cast_window(app: AppHandle) -> Result<(), String> {
    if let Some(w) = app.get_webview_window(CAST_LABEL) {
        w.close().map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// The optional local-network cast server (off until the GM starts it).
#[derive(Default)]
struct LanCast(Mutex<Option<cast_server::Server>>);

#[derive(Serialize)]
struct LanInfo {
    port: u16,
    key: String,
    /// Addresses to open on the TV or tablet, e.g. http://192.168.1.20:8787/?k=...
    urls: Vec<String>,
}

#[tauri::command]
fn lan_cast_start(state: tauri::State<'_, LanCast>) -> Result<LanInfo, String> {
    let mut slot = state.0.lock().map_err(|e| e.to_string())?;
    if slot.is_none() {
        *slot = Some(cast_server::Server::start(8787).map_err(|e| e.to_string())?);
    }
    let s = slot.as_ref().unwrap();
    let urls = cast_server::lan_ip()
        .map(|ip| vec![format!("http://{}:{}/?k={}", ip, s.port, s.key)])
        .unwrap_or_default();
    Ok(LanInfo { port: s.port, key: s.key.clone(), urls })
}

#[tauri::command]
fn lan_cast_stop(state: tauri::State<'_, LanCast>) -> Result<(), String> {
    *state.0.lock().map_err(|e| e.to_string())? = None;
    Ok(())
}

/// Raw request body = image bytes; the `x-mime` header carries the type.
#[tauri::command]
fn lan_cast_show(state: tauri::State<'_, LanCast>, request: tauri::ipc::Request<'_>) -> Result<(), String> {
    let mime = request
        .headers()
        .get("x-mime")
        .and_then(|v| v.to_str().ok())
        .ok_or("missing image type")?
        .to_string();
    let tauri::ipc::InvokeBody::Raw(bytes) = request.body() else {
        return Err("expected raw image bytes".into());
    };
    match state.0.lock().map_err(|e| e.to_string())?.as_ref() {
        Some(server) => server.show(&mime, bytes.clone()),
        None => Ok(()),
    }
}

#[tauri::command]
fn lan_cast_blank(state: tauri::State<'_, LanCast>) -> Result<(), String> {
    if let Some(server) = state.0.lock().map_err(|e| e.to_string())?.as_ref() {
        server.blank();
    }
    Ok(())
}

/// The optional Codex Player Companion link (player page + per-character requests).
#[derive(Default)]
struct Companion(Mutex<Option<companion::Server>>);

#[derive(Serialize)]
struct CompanionInfo {
    port: u16,
    /// Base addresses players open; the page then needs an access key (`?t=`).
    urls: Vec<String>,
}

#[tauri::command]
fn companion_start(state: tauri::State<'_, Companion>) -> Result<CompanionInfo, String> {
    let mut slot = state.0.lock().map_err(|e| e.to_string())?;
    if slot.is_none() {
        *slot = Some(companion::Server::start(8788).map_err(|e| e.to_string())?);
    }
    let port = slot.as_ref().unwrap().port;
    let urls = cast_server::lan_ip().map(|ip| vec![format!("http://{}:{}/", ip, port)]).unwrap_or_default();
    Ok(CompanionInfo { port, urls })
}

#[tauri::command]
fn companion_stop(state: tauri::State<'_, Companion>) -> Result<(), String> {
    *state.0.lock().map_err(|e| e.to_string())? = None;
    Ok(())
}

/// The Codex's own tokens and already-filtered views. Never a campaign.
#[tauri::command]
fn companion_publish(state: tauri::State<'_, Companion>, tokens: std::collections::HashMap<String, String>, views: std::collections::HashMap<String, String>) -> Result<(), String> {
    match state.0.lock().map_err(|e| e.to_string())?.as_ref() {
        Some(server) => server.publish(tokens, views),
        None => Ok(()),
    }
}

#[tauri::command]
fn companion_catalogue(state: tauri::State<'_, Companion>, json: String) -> Result<(), String> {
    match state.0.lock().map_err(|e| e.to_string())?.as_ref() {
        Some(server) => server.publish_catalogue(json),
        None => Ok(()),
    }
}

/// Replace the files the Codex grants to one character: (id, mime, base64 bytes). Rejected whole if any is bad.
#[tauri::command]
fn companion_publish_assets(state: tauri::State<'_, Companion>, character: String, files: Vec<(String, String, String)>) -> Result<(), String> {
    match state.0.lock().map_err(|e| e.to_string())?.as_ref() {
        Some(server) => server.publish_assets(&character, files),
        None => Ok(()),
    }
}

#[tauri::command]
fn companion_take(state: tauri::State<'_, Companion>) -> Result<Vec<serde_json::Value>, String> {
    match state.0.lock().map_err(|e| e.to_string())?.as_ref() {
        Some(server) => server.take(),
        None => Ok(Vec::new()),
    }
}

/// TVs found by the last search. The webview picks one by id, so it can never
/// aim the app at an address of its own choosing.
#[derive(Default)]
struct Dlna(Mutex<Vec<dlna::Renderer>>);

#[tauri::command]
async fn dlna_discover(state: tauri::State<'_, Dlna>) -> Result<Vec<dlna::Renderer>, String> {
    let found = tauri::async_runtime::spawn_blocking(|| dlna::discover(std::time::Duration::from_secs(4)))
        .await
        .map_err(|e| e.to_string())??;
    *state.0.lock().map_err(|e| e.to_string())? = found.clone();
    Ok(found)
}

fn renderer(state: &Dlna, id: &str) -> Result<dlna::Renderer, String> {
    state.0.lock().map_err(|e| e.to_string())?.iter().find(|r| r.id == id).cloned().ok_or_else(|| "That TV was not found. Search again.".to_string())
}

/// Ask the TV to show the picture now on the cast display. Needs Wi-Fi sharing on,
/// because the TV fetches the image from this PC.
#[tauri::command]
async fn dlna_push(lan: tauri::State<'_, LanCast>, dlna_state: tauri::State<'_, Dlna>, id: String) -> Result<(), String> {
    let r = renderer(&dlna_state, &id)?;
    let (url, mime) = {
        let slot = lan.0.lock().map_err(|e| e.to_string())?;
        let server = slot.as_ref().ok_or("Start sharing on Wi-Fi first: the TV loads the image from this PC.")?;
        let (seq, mime) = server.current().ok_or("Show an image first.")?;
        let ip = cast_server::lan_ip().ok_or("Could not find this PC's Wi-Fi address.")?;
        let ext = match mime.as_str() { "image/png" => "png", "image/jpeg" => "jpg", "image/webp" => "webp", _ => "gif" };
        (format!("http://{}:{}/image.{}?k={}&s={}", ip, server.port, ext, server.key, seq), mime)
    };
    tauri::async_runtime::spawn_blocking(move || dlna::push(&r, &url, &mime)).await.map_err(|e| e.to_string())?
}

#[tauri::command]
async fn dlna_stop(state: tauri::State<'_, Dlna>, id: String) -> Result<(), String> {
    let r = renderer(&state, &id)?;
    tauri::async_runtime::spawn_blocking(move || dlna::stop(&r)).await.map_err(|e| e.to_string())?
}

/// The main window, which may open empty windows for undocked panes and nothing else. The main window fills them itself:
/// they run no code of their own, load no address and have no permission to call a command.
fn open_main_window(app: &AppHandle) -> tauri::Result<()> {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use tauri::webview::NewWindowResponse;
    static NEXT: AtomicUsize = AtomicUsize::new(1);
    let config = app.config().app.windows.iter().find(|w| w.label == "main").cloned().expect("the main window is configured");
    let handle = app.clone();
    let window = WebviewWindowBuilder::from_config(app, &config)?;
    // Tests drive the packaged program through the web view's own debugging port. Without the variable there is none.
    #[cfg(windows)]
    let window = match std::env::var("CINDRIX_CODEX_TEST_PORT").ok().and_then(|p| p.parse::<u16>().ok()) {
        Some(port) => window.additional_browser_args(&format!("--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection --autoplay-policy=no-user-gesture-required --remote-debugging-port={port}")),
        None => window,
    };
    window
        .on_new_window(move |url, features| {
            if url.as_str() != "about:blank" || handle.webview_windows().keys().filter(|l| l.starts_with("pane-")).count() >= 12 {
                return NewWindowResponse::Deny;
            }
            let label = format!("pane-{}", NEXT.fetch_add(1, Ordering::Relaxed));
            match WebviewWindowBuilder::new(&handle, label, WebviewUrl::External(url))
                .window_features(features)
                .title("Cindrix Codex")
                .on_navigation(|to| to.as_str() == "about:blank")
                .on_document_title_changed(|w, title| {
                    // The main window asks for a pane's window to be closed by this title.
                    if title == "cindrix:close-pane" { w.close().ok(); } else { w.set_title(&title).ok(); }
                })
                .build()
            {
                Ok(window) => NewWindowResponse::Create { window },
                Err(e) => {
                    runtime::log_line("warn", &format!("pane window: {e}"));
                    NewWindowResponse::Deny
                }
            }
        })
        .build()?;
    Ok(())
}

/// Returns the exit code.
pub fn run() -> i32 {
    let context = tauri::generate_context!();
    let Some(data) = runtime::data_dir(&context.config().identifier) else {
        runtime::fatal("Windows did not say where application data belongs, so the Codex cannot start safely.");
        return 1;
    };
    let version = context.package_info().version.to_string();
    let run = match runtime::Runtime::start(data, &version) {
        Ok(r) => r,
        Err(e) => {
            runtime::fatal(&e);
            return 1;
        }
    };
    runtime::record_panics();
    let log = run.info.log_file.clone();
    let data = run.data.clone();

    let mut builder = tauri::Builder::default();
    // Two copies would write the same files. A second start brings the first window forward instead.
    #[cfg(windows)]
    if std::env::var_os(runtime::DATA_DIR_VARIABLE).is_none() {
        builder = builder.plugin(tauri_plugin_single_instance::init(|app, _, _| {
            if let Some(w) = app.get_webview_window("main") {
                w.unminimize().ok();
                w.set_focus().ok();
            }
        }));
    }
    builder = builder
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(run)
        .manage(LanCast::default())
        .manage(Dlna::default())
        .manage(Companion::default())
        .setup(move |app| {
            let handle = app.handle().clone();
            let open = vaults::Vaults::new(&data, move |c| vaults::tell(&handle, c)).map_err(|e| e.message)?;
            let handle = app.handle().clone();
            app.manage(projects::Projects::new(&data, open.service(), move |c| vaults::tell(&handle, c)));
            app.manage(open);
            let handle = app.handle().clone();
            app.manage(dev_lab::state(&data, handle));
            let handle = app.handle().clone();
            app.manage(records::Records::new(&data, move |key, e| {
                use tauri::Emitter;
                let _ = handle.emit_to("main", "record-failed", (key, e.message.clone()));
            }));
            open_main_window(app.handle())?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![list_monitors, open_cast_window, close_cast_window, lan_cast_start, lan_cast_stop, lan_cast_show, lan_cast_blank, dlna_discover, dlna_push, dlna_stop, companion_start, companion_stop, companion_publish, companion_catalogue, companion_publish_assets, companion_take, vaults::vault_restore, vaults::vault_choose, vaults::vault_open, vaults::vault_close, vaults::vault_forget, vaults::vault_summary, vaults::vault_refresh, vaults::vault_documents, vaults::vault_tables, vaults::vault_table_list, vaults::vault_forms, vaults::vault_form_page, vaults::vault_attachments, vaults::vault_document, vaults::vault_source, vaults::vault_search, vaults::vault_search_files, vaults::vault_diagnostics, vaults::vault_place, vaults::vault_picture, vaults::vault_open_file, vaults::open_address, vaults::runtime_info, vaults::runtime_ready, vaults::runtime_log, vaults::runtime_log_tail, records::records_load, records::record_put, projects::project_call, projects::project_current, projects::project_open, projects::project_close, projects::project_audio, projects::project_picture, projects::project_pick, dev_lab::dev_lab_call]);
    let app = match builder.build(context) {
        Ok(a) => a,
        Err(e) => {
            runtime::fatal(&runtime::start_failure(&e, &log));
            return 1;
        }
    };
    app.run_return(|app, event| match event {
        // Closing the main window ends the program, whatever else is still open.
        tauri::RunEvent::WindowEvent { label, event: tauri::WindowEvent::Destroyed, .. } if label == "main" => app.exit(0),
        tauri::RunEvent::Exit => {
            if let Some(v) = app.try_state::<vaults::Vaults>() {
                v.close_all();
            }
            if let Some(r) = app.try_state::<records::Records>() {
                r.stop();
            }
            app.state::<runtime::Runtime>().close();
        }
        _ => {}
    })
}
