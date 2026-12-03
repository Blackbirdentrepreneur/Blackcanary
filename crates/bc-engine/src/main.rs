//! `blackcanary-engine` — the real-time engine process (spec §3.2).
//!
//! Phase 0 skeleton. It deliberately does nothing with audio: there is no
//! approved model yet (spec rule 9), so the engine refuses to start
//! protection and the virtual microphone (once it exists) stays silent.
//!
//! Phase 2 wires: capture → pipeline → EngineRunner → output publisher,
//! plus the IPC server (Unix domain socket, current-user only).

use bc_privacy_controller::PrivacyController;

fn main() {
    let controller = PrivacyController::new();
    let version = env!("CARGO_PKG_VERSION");
    println!(
        "blackcanary-engine {version} — state: {:?}, output allowed: {}",
        controller.state(),
        controller.output_allowed()
    );
    println!("No approved anonymization model is installed. Protection cannot start.");
    std::process::exit(2);
}
