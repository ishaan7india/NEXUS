// Prevents an additional console window on Windows in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod state;

use nexus_core::{init_tracing, NexusCore};
use state::AppState;

fn main() {
    init_tracing("info");
    let core = NexusCore::open_default().expect("failed to initialize NEXUS Core");
    let app_state = AppState::new(core);

    tauri::Builder::default()
        .manage(app_state)
        .invoke_handler(tauri::generate_handler![
            commands::get_system_info,
            commands::run_doctor,
            commands::get_os_catalog,
            commands::get_alpine_image_info,
            commands::get_storage_summary,
            commands::get_settings_snapshot,
            commands::get_recent_activity,
            commands::list_devices,
            commands::create_device,
            commands::delete_device,
            commands::list_vms,
            commands::create_vm,
            commands::inspect_vm,
            commands::get_vm_status,
            commands::start_vm,
            commands::stop_vm,
            commands::delete_vm,
            commands::get_vm_logs,
            commands::clear_vm_logs,
        ])
        .run(tauri::generate_context!())
        .expect("error while running NEXUS Studio");
}
