use crate::state::AppState;
use nexus_api::{Architecture, DoctorReport, OsEntry, OsType, SystemReport};
use nexus_core::{
    AlpineImageInfo, CreateNexusOsVmOptions, CreateVmOptions, FirstRunReport, SettingsPatch,
    SettingsSnapshot, StorageSummary, VmExportBundle, VmInspectReport, VmStatusView, VmStopResult,
};
use nexus_device::{ActivityEntry, CreateDeviceRequest, DeviceRecord, VmRecord};
use nexus_os_manager::nexus_os::{DiscoveredNexusOsImage, NexusOsDiscoveryReport};
use nexus_vm::SnapshotEntry;
use serde::Deserialize;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tauri::State;

#[derive(Debug, Clone, Deserialize)]
pub struct CreateVmPayload {
    pub name: String,
    pub architecture: Architecture,
    pub machine_type: Option<String>,
    pub cpu_model: Option<String>,
    pub vcpus: Option<u32>,
    pub ram_mb: Option<u64>,
    pub disk_gb: Option<u32>,
    pub disk_path: Option<String>,
    pub iso_path: Option<String>,
    pub create_disk: bool,
    pub kernel_path: Option<String>,
    pub initrd_path: Option<String>,
    pub cmdline: Option<String>,
    pub display_backend: Option<String>,
    pub enable_user_network: bool,
    pub enable_serial_console: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateNexusOsVmPayload {
    pub name: String,
    pub version: Option<String>,
    pub vcpus: Option<u32>,
    pub ram_mb: Option<u64>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateDevicePayload {
    pub name: String,
    pub manufacturer: Option<String>,
    pub os_type: OsType,
    pub os_version: Option<String>,
    pub architecture: Option<Architecture>,
    pub vcpus: Option<u32>,
    pub ram_mb: Option<u64>,
    pub disk_gb: Option<u32>,
}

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

async fn run_blocking_mut<T, F>(
    core: Arc<Mutex<nexus_core::NexusCore>>,
    f: F,
) -> Result<T, String>
where
    T: Send + 'static,
    F: FnOnce(&mut nexus_core::NexusCore) -> Result<T, String> + Send + 'static,
{
    tauri::async_runtime::spawn_blocking(move || {
        let mut guard = core
            .lock()
            .map_err(|_| "internal backend lock poisoned".to_string())?;
        f(&mut guard)
    })
    .await
    .map_err(|e| format!("background task failed: {e}"))?
}

#[tauri::command]
pub async fn get_system_info(state: State<'_, AppState>) -> Result<SystemReport, String> {
    run_blocking(state.core.clone(), |c| Ok(c.system_info())).await
}

#[tauri::command]
pub async fn run_doctor(state: State<'_, AppState>) -> Result<DoctorReport, String> {
    run_blocking(state.core.clone(), |c| Ok(c.doctor())).await
}

#[tauri::command]
pub async fn get_os_catalog(state: State<'_, AppState>) -> Result<Vec<OsEntry>, String> {
    run_blocking(state.core.clone(), |c| Ok(c.os_list())).await
}

#[tauri::command]
pub async fn get_alpine_image_info(state: State<'_, AppState>) -> Result<AlpineImageInfo, String> {
    run_blocking(state.core.clone(), |c| Ok(c.alpine_image_info())).await
}

#[tauri::command]
pub async fn list_nexus_os_images(
    state: State<'_, AppState>,
    verify_checksums: Option<bool>,
) -> Result<NexusOsDiscoveryReport, String> {
    let verify = verify_checksums.unwrap_or(false);
    run_blocking(state.core.clone(), move |c| {
        Ok(c.nexus_os_discovery_report(verify))
    })
    .await
}

#[tauri::command]
pub async fn verify_nexus_os_image(
    state: State<'_, AppState>,
    version: String,
) -> Result<DiscoveredNexusOsImage, String> {
    run_blocking(state.core.clone(), move |c| {
        c.nexus_os_verify_image(&version).map_err(|e| e.to_string())
    })
    .await
}

#[tauri::command]
pub async fn create_nexus_os_vm(
    state: State<'_, AppState>,
    payload: CreateNexusOsVmPayload,
) -> Result<VmRecord, String> {
    run_blocking(state.core.clone(), move |c| {
        c.nexus_os_create_vm(&CreateNexusOsVmOptions {
            name: payload.name,
            version: payload.version,
            vcpus: payload.vcpus,
            ram_mb: payload.ram_mb,
        })
        .map_err(|e| e.to_string())
    })
    .await
}

#[tauri::command]
pub async fn get_storage_summary(state: State<'_, AppState>) -> Result<StorageSummary, String> {
    run_blocking(state.core.clone(), |c| Ok(c.storage_summary())).await
}

#[tauri::command]
pub async fn get_settings_snapshot(state: State<'_, AppState>) -> Result<SettingsSnapshot, String> {
    run_blocking(state.core.clone(), |c| Ok(c.settings_snapshot())).await
}

#[tauri::command]
pub async fn get_recent_activity(
    state: State<'_, AppState>,
    limit: Option<usize>,
) -> Result<Vec<ActivityEntry>, String> {
    let lim = limit.unwrap_or(25).clamp(1, 100);
    run_blocking(state.core.clone(), move |c| {
        c.recent_activity(lim).map_err(|e| e.to_string())
    })
    .await
}

#[tauri::command]
pub async fn list_devices(state: State<'_, AppState>) -> Result<Vec<DeviceRecord>, String> {
    run_blocking(state.core.clone(), |c| {
        c.device_list().map_err(|e| e.to_string())
    })
    .await
}

#[tauri::command]
pub async fn create_device(
    state: State<'_, AppState>,
    payload: CreateDevicePayload,
) -> Result<DeviceRecord, String> {
    run_blocking(state.core.clone(), move |c| {
        c.device_create(&CreateDeviceRequest {
            name: payload.name,
            manufacturer: payload.manufacturer,
            os_type: payload.os_type,
            os_version: payload.os_version,
            architecture: payload.architecture,
            vcpus: payload.vcpus,
            ram_mb: payload.ram_mb,
            disk_gb: payload.disk_gb,
        })
        .map_err(|e| e.to_string())
    })
    .await
}

#[tauri::command]
pub async fn delete_device(
    state: State<'_, AppState>,
    id: String,
    confirmed: bool,
    delete_storage: bool,
) -> Result<DeviceRecord, String> {
    run_blocking(state.core.clone(), move |c| {
        c.device_delete(&id, confirmed, delete_storage)
            .map_err(|e| e.to_string())
    })
    .await
}

#[tauri::command]
pub async fn list_vms(state: State<'_, AppState>) -> Result<Vec<VmRecord>, String> {
    run_blocking(state.core.clone(), |c| c.vm_list().map_err(|e| e.to_string())).await
}

#[tauri::command]
pub async fn create_vm(
    state: State<'_, AppState>,
    payload: CreateVmPayload,
) -> Result<VmRecord, String> {
    let opts = payload_to_opts(payload);
    run_blocking(state.core.clone(), move |c| {
        c.vm_create(&opts).map_err(|e| e.to_string())
    })
    .await
}

pub fn payload_to_opts(p: CreateVmPayload) -> CreateVmOptions {
    CreateVmOptions {
        name: p.name,
        architecture: p.architecture,
        machine_type: p.machine_type,
        cpu_model: p.cpu_model,
        vcpus: p.vcpus,
        ram_mb: p.ram_mb,
        disk_gb: p.disk_gb,
        disk_path: p.disk_path.filter(|s| !s.trim().is_empty()).map(PathBuf::from),
        iso_path: p.iso_path.filter(|s| !s.trim().is_empty()).map(PathBuf::from),
        create_disk: p.create_disk,
        kernel_path: p.kernel_path.filter(|s| !s.trim().is_empty()).map(PathBuf::from),
        initrd_path: p.initrd_path.filter(|s| !s.trim().is_empty()).map(PathBuf::from),
        cmdline: p.cmdline.filter(|s| !s.trim().is_empty()),
        display_backend: p.display_backend.filter(|s| !s.trim().is_empty()),
        enable_user_network: p.enable_user_network,
        enable_serial_console: p.enable_serial_console,
    }
}

#[tauri::command]
pub async fn inspect_vm(state: State<'_, AppState>, id: String) -> Result<VmInspectReport, String> {
    run_blocking(state.core.clone(), move |c| {
        c.vm_inspect(&id).map_err(|e| e.to_string())
    })
    .await
}

#[tauri::command]
pub async fn get_vm_status(state: State<'_, AppState>, id: String) -> Result<VmStatusView, String> {
    run_blocking(state.core.clone(), move |c| {
        c.vm_status(&id).map_err(|e| e.to_string())
    })
    .await
}

#[tauri::command]
pub async fn start_vm(
    state: State<'_, AppState>,
    id: String,
    force_memory: Option<bool>,
) -> Result<VmStatusView, String> {
    let force = force_memory.unwrap_or(false);
    run_blocking(state.core.clone(), move |c| {
        c.vm_start(&id, force).map_err(|e| e.to_string())
    })
    .await
}

#[tauri::command]
pub async fn stop_vm(
    state: State<'_, AppState>,
    id: String,
    force: Option<bool>,
) -> Result<VmStopResult, String> {
    let force = force.unwrap_or(false);
    run_blocking(state.core.clone(), move |c| {
        c.vm_stop(&id, force).map_err(|e| e.to_string())
    })
    .await
}

#[tauri::command]
pub async fn delete_vm(
    state: State<'_, AppState>,
    id: String,
    confirmed: bool,
    delete_disk: bool,
) -> Result<VmRecord, String> {
    run_blocking(state.core.clone(), move |c| {
        c.vm_delete(&id, confirmed, delete_disk)
            .map_err(|e| e.to_string())
    })
    .await
}

#[tauri::command]
pub async fn get_vm_logs(
    state: State<'_, AppState>,
    id: String,
    lines: Option<usize>,
) -> Result<Vec<String>, String> {
    let max_lines = lines.unwrap_or(200).clamp(1, 2000);
    run_blocking(state.core.clone(), move |c| {
        c.vm_logs(&id, max_lines).map_err(|e| e.to_string())
    })
    .await
}

#[tauri::command]
pub async fn clear_vm_logs(
    state: State<'_, AppState>,
    id: String,
    confirmed: bool,
) -> Result<(), String> {
    run_blocking(state.core.clone(), move |c| {
        c.vm_clear_logs(&id, confirmed).map_err(|e| e.to_string())
    })
    .await
}

#[tauri::command]
pub async fn pause_vm(state: State<'_, AppState>, id: String) -> Result<VmStatusView, String> {
    run_blocking(state.core.clone(), move |c| {
        c.vm_pause(&id).map_err(|e| e.to_string())
    })
    .await
}

#[tauri::command]
pub async fn resume_vm(state: State<'_, AppState>, id: String) -> Result<VmStatusView, String> {
    run_blocking(state.core.clone(), move |c| {
        c.vm_resume(&id).map_err(|e| e.to_string())
    })
    .await
}

#[tauri::command]
pub async fn restart_vm(
    state: State<'_, AppState>,
    id: String,
    force_memory: Option<bool>,
) -> Result<VmStatusView, String> {
    let force = force_memory.unwrap_or(false);
    run_blocking(state.core.clone(), move |c| {
        c.vm_restart(&id, force).map_err(|e| e.to_string())
    })
    .await
}

#[tauri::command]
pub async fn set_vm_display_backend(
    state: State<'_, AppState>,
    id: String,
    backend: String,
) -> Result<VmRecord, String> {
    run_blocking(state.core.clone(), move |c| {
        c.vm_set_display_backend(&id, &backend)
            .map_err(|e| e.to_string())
    })
    .await
}

#[tauri::command]
pub async fn vm_serial_send(
    state: State<'_, AppState>,
    id: String,
    command: String,
    wait_secs: Option<u64>,
) -> Result<String, String> {
    let wait = wait_secs.unwrap_or(3).clamp(1, 15);
    run_blocking(state.core.clone(), move |c| {
        c.vm_serial_send(&id, &command, wait)
            .map_err(|e| e.to_string())
    })
    .await
}

#[tauri::command]
pub async fn list_vm_snapshots(
    state: State<'_, AppState>,
    id: String,
) -> Result<Vec<SnapshotEntry>, String> {
    run_blocking(state.core.clone(), move |c| {
        c.vm_snapshot_list(&id).map_err(|e| e.to_string())
    })
    .await
}

#[tauri::command]
pub async fn create_vm_snapshot(
    state: State<'_, AppState>,
    id: String,
    name: String,
) -> Result<SnapshotEntry, String> {
    run_blocking(state.core.clone(), move |c| {
        c.vm_snapshot_create(&id, &name).map_err(|e| e.to_string())
    })
    .await
}

#[tauri::command]
pub async fn restore_vm_snapshot(
    state: State<'_, AppState>,
    id: String,
    name: String,
) -> Result<(), String> {
    run_blocking(state.core.clone(), move |c| {
        c.vm_snapshot_restore(&id, &name).map_err(|e| e.to_string())
    })
    .await
}

#[tauri::command]
pub async fn delete_vm_snapshot(
    state: State<'_, AppState>,
    id: String,
    name: String,
    confirmed: bool,
) -> Result<(), String> {
    run_blocking(state.core.clone(), move |c| {
        c.vm_snapshot_delete(&id, &name, confirmed)
            .map_err(|e| e.to_string())
    })
    .await
}

#[tauri::command]
pub async fn export_vm_bundle(
    state: State<'_, AppState>,
    id: String,
    dest_path: String,
) -> Result<VmExportBundle, String> {
    run_blocking(state.core.clone(), move |c| {
        c.vm_export_bundle(&id, &PathBuf::from(dest_path))
            .map_err(|e| e.to_string())
    })
    .await
}

#[tauri::command]
pub async fn save_settings(
    state: State<'_, AppState>,
    patch: SettingsPatch,
) -> Result<SettingsSnapshot, String> {
    run_blocking_mut(state.core.clone(), move |c| {
        c.save_local_settings(&patch).map_err(|e| e.to_string())
    })
    .await
}

#[tauri::command]
pub async fn get_first_run_report(state: State<'_, AppState>) -> Result<FirstRunReport, String> {
    run_blocking(state.core.clone(), |c| Ok(c.first_run_check())).await
}

#[tauri::command]
pub async fn complete_first_run(state: State<'_, AppState>) -> Result<(), String> {
    run_blocking(state.core.clone(), |c| {
        c.mark_first_run_complete().map_err(|e| e.to_string())
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use nexus_core::NexusCore;

    #[test]
    fn ipc_state_and_payload_mapping_work_with_isolated_core() {
        let tmp = tempfile::tempdir().unwrap();
        let core = NexusCore::open_at(tmp.path().to_path_buf()).unwrap();
        let state = AppState::new(core);

        let opts = payload_to_opts(CreateVmPayload {
            name: "IPC Test VM".to_string(),
            architecture: Architecture::Arm64,
            machine_type: Some("virt".to_string()),
            cpu_model: Some("cortex-a57".to_string()),
            vcpus: Some(2),
            ram_mb: Some(512),
            disk_gb: Some(4),
            disk_path: Some("   ".to_string()),
            iso_path: None,
            create_disk: false,
            kernel_path: None,
            initrd_path: None,
            cmdline: None,
            display_backend: None,
            enable_user_network: true,
            enable_serial_console: true,
        });
        assert!(opts.disk_path.is_none());

        let created = state
            .with_core(|c| c.vm_create(&opts).map_err(|e| e.to_string()))
            .unwrap();
        let listed = state
            .with_core(|c| c.vm_list().map_err(|e| e.to_string()))
            .unwrap();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].id, created.id);

        // Delete requires confirmation
        assert!(state
            .with_core(|c| c.vm_delete(&created.id, false, false).map_err(|e| e.to_string()))
            .is_err());

        state
            .with_core(|c| c.vm_delete(&created.id, true, false).map_err(|e| e.to_string()))
            .unwrap();
        let snap = state.with_core(|c| Ok(c.settings_snapshot())).unwrap();
        assert_eq!(snap.default_vm_ram_mb, 512);
    }

    #[test]
    fn nexus_os_ipc_helpers_discover_verify_and_create_isolated_vm() {
        let tmp = tempfile::tempdir().unwrap();
        let core = NexusCore::open_at(tmp.path().to_path_buf()).unwrap();
        let rel_dir = core.storage().images_dir().join("nexus-os").join("0.2.0");
        std::fs::create_dir_all(&rel_dir).unwrap();
        let kpath = rel_dir.join("Image");
        let rpath = rel_dir.join("rootfs.ext4");
        std::fs::write(&kpath, b"ipc-kernel").unwrap();
        std::fs::write(&rpath, b"ipc-rootfs").unwrap();
        let manifest = serde_json::json!({
            "schema_version": 1,
            "os_id": "nexus",
            "os_name": "NEXUS OS",
            "version": "0.2.0",
            "codename": "foundations",
            "milestone": "M5.3",
            "build_profile": "standard",
            "root_auth": "sha-crypt-shadow",
            "non_root_user": "nexus",
            "ssh_enabled": false,
            "architecture": "arm64",
            "machine_type": "virt",
            "cpu_model": "cortex-a57",
            "kernel_version": "6.18.7-nexus",
            "buildroot_version": "2026.02.3",
            "buildroot_branch": "2026.02.x",
            "init_system": "busybox-init",
            "libc": "glibc",
            "rootfs_format": "ext4",
            "rootfs_label": "NEXUS_ROOT",
            "recommended_ram_mb": 512,
            "recommended_vcpus": 2,
            "recommended_cmdline": "root=/dev/vda rootwait rw console=ttyAMA0",
            "boot_markers": ["NEXUS_OS_BOOT_COMPLETE", "nexus login:"],
            "built_at_utc": "2026-12-23T14:06:10Z",
            "artifacts": {
                "kernel": { "file": "Image", "size_bytes": 10, "sha256": nexus_os_manager::nexus_os::sha256_file(&kpath).unwrap() },
                "rootfs": { "file": "rootfs.ext4", "size_bytes": 10, "sha256": nexus_os_manager::nexus_os::sha256_file(&rpath).unwrap() }
            }
        });
        std::fs::write(rel_dir.join("manifest.json"), manifest.to_string()).unwrap();

        let state = AppState::new(core);
        let report = state
            .with_core(|c| Ok(c.nexus_os_discovery_report(false)))
            .unwrap();
        assert_eq!(report.images.len(), 1);
        assert!(report.invalid_releases.is_empty());

        let verified = state
            .with_core(|c| c.nexus_os_verify_image("0.2.0").map_err(|e| e.to_string()))
            .unwrap();
        assert!(verified.verified && verified.checksums_checked);

        let vm = state
            .with_core(|c| {
                c.nexus_os_create_vm(&CreateNexusOsVmOptions {
                    name: "IPC NEXUS OS".to_string(),
                    version: Some("0.2.0".to_string()),
                    vcpus: Some(2),
                    ram_mb: Some(512),
                })
                .map_err(|e| e.to_string())
            })
            .unwrap();
        assert!(vm.disk_path.as_deref().unwrap().ends_with(&format!("{}.ext4", vm.id)));
        assert!(state
            .with_core(|c| c.nexus_os_verify_image("0.9.9").map_err(|e| e.to_string()))
            .is_err());
    }
}
