use crate::state::AppState;
use nexus_core::AndroidOverview;
use nexus_os_manager::android::{
    AdbDevice, AndroidDeviceInfo, AndroidDoctorReport, AndroidRuntimeState, AvdConfigOptions,
    AvdInfo,
};
use serde::Deserialize;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tauri::State;

async fn run_blocking<T, F>(
    core: Arc<Mutex<nexus_core::NexusCore>>,
    f: F,
) -> Result<T, String>
where
    T: Send + 'static,
    F: FnOnce(&nexus_core::NexusCore) -> Result<T, String> + Send + 'static,
{
    tauri::async_runtime::spawn_blocking(move || {
        let guard = core
            .lock()
            .map_err(|_| "internal backend lock poisoned".to_string())?;
        f(&guard)
    })
    .await
    .map_err(|e| format!("background task failed: {e}"))?
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateAvdPayload {
    pub name: String,
    pub system_image_package: String,
    pub device_profile: Option<String>,
    pub ram_mb: Option<u64>,
    pub disk_gb: Option<u32>,
    pub screen_width: Option<u32>,
    pub screen_height: Option<u32>,
    pub screen_density: Option<u32>,
}

#[tauri::command]
pub async fn get_android_overview(state: State<'_, AppState>) -> Result<AndroidOverview, String> {
    run_blocking(state.core.clone(), |c| Ok(c.android_overview())).await
}

#[tauri::command]
pub async fn run_android_doctor(state: State<'_, AppState>) -> Result<AndroidDoctorReport, String> {
    run_blocking(state.core.clone(), |c| Ok(c.android_doctor())).await
}

#[tauri::command]
pub async fn create_android_avd(
    state: State<'_, AppState>,
    payload: CreateAvdPayload,
) -> Result<AvdInfo, String> {
    run_blocking(state.core.clone(), move |c| {
        c.android_avd_create(&AvdConfigOptions {
            name: payload.name,
            system_image_package: payload.system_image_package,
            device_profile: payload.device_profile,
            ram_mb: payload.ram_mb,
            disk_gb: payload.disk_gb,
            screen_width: payload.screen_width,
            screen_height: payload.screen_height,
            screen_density: payload.screen_density,
        })
        .map_err(|e| e.to_string())
    })
    .await
}

#[tauri::command]
pub async fn start_android_avd(
    state: State<'_, AppState>,
    name: String,
    ram_mb: Option<u64>,
    force_memory: Option<bool>,
) -> Result<AndroidRuntimeState, String> {
    let force = force_memory.unwrap_or(false);
    run_blocking(state.core.clone(), move |c| {
        c.android_avd_start(&name, ram_mb, false, force)
            .map_err(|e| e.to_string())
    })
    .await
}

#[tauri::command]
pub async fn stop_android_avd(
    state: State<'_, AppState>,
    name: String,
    force: Option<bool>,
) -> Result<AndroidRuntimeState, String> {
    let force = force.unwrap_or(false);
    run_blocking(state.core.clone(), move |c| {
        c.android_avd_stop(&name, force).map_err(|e| e.to_string())
    })
    .await
}

#[tauri::command]
pub async fn delete_android_avd(
    state: State<'_, AppState>,
    name: String,
    confirmed: bool,
) -> Result<(), String> {
    run_blocking(state.core.clone(), move |c| {
        c.android_avd_delete(&name, confirmed)
            .map_err(|e| e.to_string())
    })
    .await
}

#[tauri::command]
pub async fn list_adb_devices(state: State<'_, AppState>) -> Result<Vec<AdbDevice>, String> {
    run_blocking(state.core.clone(), |c| {
        c.android_adb_devices().map_err(|e| e.to_string())
    })
    .await
}

#[tauri::command]
pub async fn get_android_device_info(
    state: State<'_, AppState>,
    serial: String,
) -> Result<AndroidDeviceInfo, String> {
    run_blocking(state.core.clone(), move |c| {
        c.android_device_info(&serial).map_err(|e| e.to_string())
    })
    .await
}

#[tauri::command]
pub async fn list_android_packages(
    state: State<'_, AppState>,
    serial: String,
    third_party_only: Option<bool>,
) -> Result<Vec<String>, String> {
    let only3p = third_party_only.unwrap_or(true);
    run_blocking(state.core.clone(), move |c| {
        c.android_list_packages(&serial, only3p)
            .map_err(|e| e.to_string())
    })
    .await
}

#[tauri::command]
pub async fn install_android_apk(
    state: State<'_, AppState>,
    serial: String,
    apk_path: String,
) -> Result<String, String> {
    run_blocking(state.core.clone(), move |c| {
        c.android_install_apk(&serial, &PathBuf::from(apk_path))
            .map_err(|e| e.to_string())
    })
    .await
}

#[tauri::command]
pub async fn uninstall_android_package(
    state: State<'_, AppState>,
    serial: String,
    package: String,
) -> Result<String, String> {
    run_blocking(state.core.clone(), move |c| {
        c.android_uninstall_package(&serial, &package)
            .map_err(|e| e.to_string())
    })
    .await
}

#[tauri::command]
pub async fn launch_android_app(
    state: State<'_, AppState>,
    serial: String,
    package: String,
) -> Result<String, String> {
    run_blocking(state.core.clone(), move |c| {
        c.android_launch_app(&serial, &package)
            .map_err(|e| e.to_string())
    })
    .await
}

#[tauri::command]
pub async fn force_stop_android_app(
    state: State<'_, AppState>,
    serial: String,
    package: String,
) -> Result<(), String> {
    run_blocking(state.core.clone(), move |c| {
        c.android_force_stop(&serial, &package)
            .map_err(|e| e.to_string())
    })
    .await
}

#[tauri::command]
pub async fn get_android_logcat(
    state: State<'_, AppState>,
    serial: String,
    lines: Option<usize>,
    filter: Option<String>,
) -> Result<Vec<String>, String> {
    let n = lines.unwrap_or(150).clamp(1, 2000);
    run_blocking(state.core.clone(), move |c| {
        c.android_logcat(&serial, n, filter.as_deref())
            .map_err(|e| e.to_string())
    })
    .await
}

#[tauri::command]
pub async fn clear_android_logcat(
    state: State<'_, AppState>,
    serial: String,
) -> Result<(), String> {
    run_blocking(state.core.clone(), move |c| {
        c.android_clear_logcat(&serial).map_err(|e| e.to_string())
    })
    .await
}
