//! Desktop UI process (spec §9). The UI never touches audio: it only talks
//! to `blackcanary-engine` over the local IPC socket. A UI crash therefore
//! cannot cause raw audio to pass through.

use bc_ipc::EngineStatus;

/// Phase 0: the IPC client is not wired yet, so report a truthful
/// "stopped / not protected" status rather than anything optimistic.
#[tauri::command]
fn engine_status() -> EngineStatus {
    EngineStatus::stopped()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![engine_status])
        .run(tauri::generate_context!())
        .unwrap_or_else(|e| {
            eprintln!("failed to start Black Canary: {e}");
            std::process::exit(1);
        });
}
