// Empêche l'ouverture d'une console Windows en release.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! `timbre` — application Tauri (partie Rust) : commands + tray + client daemon.

mod commands;
mod ipc_client;
mod tray;

fn main() {
    let result = tauri::Builder::default()
        .setup(|app| {
            if let Err(e) = tray::setup_tray(app) {
                tracing::warn!(error = %e, "tray non initialisé");
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::daemon_connect,
            commands::daemon_status,
            commands::get_profile,
            commands::list_devices,
            commands::set_toggle,
            commands::set_device,
            commands::set_master_gain,
            commands::set_eq_band,
            commands::set_eq_bands,
            commands::set_compressor,
            commands::set_hrtf_file,
            commands::search_autoeq,
            commands::apply_autoeq,
            commands::list_profiles,
            commands::load_profile,
            commands::save_profile
        ])
        .run(tauri::generate_context!());
    if let Err(e) = result {
        eprintln!("Timbre: échec de lancement: {e}");
        std::process::exit(1);
    }
}
