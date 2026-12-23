// Prevents an additional console window on Windows in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod android_commands;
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
            commands::list_nexus_os_images,
            commands::verify_nexus_os_image,
            commands::create_nexus_os_vm,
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
            commands::pause_vm,
            commands::resume_vm,
            commands::restart_vm,
            commands::set_vm_display_backend,
            commands::vm_serial_send,
            commands::list_vm_snapshots,
            commands::create_vm_snapshot,
            commands::restore_vm_snapshot,
            commands::delete_vm_snapshot,
            commands::export_vm_bundle,
            commands::save_settings,
            commands::get_first_run_report,
            commands::complete_first_run,
            android_commands::get_android_overview,
            android_commands::run_android_doctor,
            android_commands::create_android_avd,
            android_commands::start_android_avd,
            android_commands::stop_android_avd,
            android_commands::delete_android_avd,
            android_commands::list_adb_devices,
            android_commands::get_android_device_info,
            android_commands::list_android_packages,
            android_commands::install_android_apk,
            android_commands::uninstall_android_package,
            android_commands::launch_android_app,
            android_commands::force_stop_android_app,
            android_commands::get_android_logcat,
            android_commands::clear_android_logcat,
        ])
        .run(tauri::generate_context!())
        .expect("error while running NEXUS Studio");
}
