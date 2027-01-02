/// Every command the interface may call. Each window gets only those its capability file lists.
const COMMANDS: &[&str] = &[
    "list_monitors", "open_cast_window", "close_cast_window",
    "lan_cast_start", "lan_cast_stop", "lan_cast_show", "lan_cast_blank",
    "dlna_discover", "dlna_push", "dlna_stop",
    "companion_start", "companion_stop", "companion_publish", "companion_catalogue", "companion_publish_assets", "companion_take",
    "vault_restore", "vault_choose", "vault_open", "vault_close", "vault_forget", "vault_summary", "vault_refresh",
    "vault_documents", "vault_tables", "vault_table_list", "vault_forms", "vault_form_page", "vault_attachments", "vault_document", "vault_source", "vault_search", "vault_search_files", "vault_diagnostics",
    "vault_place", "vault_picture", "vault_open_file", "open_address",
    "runtime_info", "runtime_ready", "runtime_log", "runtime_log_tail",
    "records_load", "record_put",
    "project_call", "project_current", "project_open", "project_close", "project_audio", "project_picture", "project_pick",
    "dev_lab_call",
];

fn main() {
    println!("cargo:rerun-if-changed=../../../libraries");
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(tauri_build::AppManifest::new().commands(COMMANDS))).expect("Tauri build step failed")
}
