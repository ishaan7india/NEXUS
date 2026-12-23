pub mod android_ops;
pub mod nexus_os_ops;
pub mod vm_ops;

pub use android_ops::{AndroidAvdView, AndroidOverview};
pub use nexus_os_ops::CreateNexusOsVmOptions;

use chrono::Utc;
pub use vm_ops::{CreateVmOptions, VmExportBundle, VmInspectReport, VmStatusView, VmStopResult};
use nexus_api::{
    CheckStatus, DoctorCheck, DoctorReport, OsEntry, SystemReport,
};
use nexus_device::{
    ActivityEntry, CreateDeviceRequest, DeviceConfigPatch, DeviceError, DeviceRecord,
    DeviceRepository, VmRepository,
};
use nexus_hardware::{
    compute_resource_budget, detect_host_hardware, detect_virtualization_capabilities,
};
use nexus_os_manager::OsManager;
use nexus_storage::{StorageError, StorageManager};
use nexus_vm::{QemuBackend, VirtualizationBackend, VmError, VmStatus};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use thiserror::Error;

pub const NEXUS_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Error)]
pub enum CoreError {
    #[error("configuration error: {0}")]
    Config(String),

    #[error(transparent)]
    Storage(#[from] StorageError),

    #[error(transparent)]
    Device(#[from] DeviceError),

    #[error(transparent)]
    Vm(#[from] VmError),

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NexusConfig {
    pub paths: PathsConfig,
    pub host_limits: HostLimitsConfig,
    pub qemu: QemuConfig,
    #[serde(default)]
    pub vm_defaults: VmDefaultsConfig,
    pub android: AndroidConfig,
    pub logging: LoggingConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VmDefaultsConfig {
    pub ram_mb: u64,
    pub max_ram_mb: u64,
    pub vcpus: u32,
    pub disk_gb: u32,
    pub min_host_headroom_mb: u64,
}

impl Default for VmDefaultsConfig {
    fn default() -> Self {
        Self {
            ram_mb: 512,
            max_ram_mb: 1024,
            vcpus: 2,
            disk_gb: 4,
            min_host_headroom_mb: 512,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PathsConfig {
    pub images_dir: String,
    pub vms_dir: String,
    pub logs_dir: String,
    pub database_path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HostLimitsConfig {
    pub max_concurrent_heavy_vms: u32,
    pub default_vm_ram_mb: u64,
    pub max_recommended_vm_ram_mb: u64,
    pub default_vm_vcpus: u32,
    pub max_recommended_vm_vcpus: u32,
    pub default_vm_disk_gb: u32,
    pub min_free_disk_gb: f64,
    pub min_host_headroom_ram_mb: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QemuConfig {
    pub binary_dir: String,
    #[serde(default)]
    pub aarch64_binary: String,
    #[serde(default)]
    pub img_binary: String,
    pub preferred_accel_windows: String,
    pub fallback_accel: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AndroidConfig {
    pub sdk_dir: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoggingConfig {
    pub level: String,
    pub file_enabled: bool,
}

impl Default for NexusConfig {
    fn default() -> Self {
        Self {
            paths: PathsConfig {
                images_dir: "images".to_string(),
                vms_dir: "virtual-machines".to_string(),
                logs_dir: "logs".to_string(),
                database_path: "virtual-machines/nexus.db".to_string(),
            },
            host_limits: HostLimitsConfig {
                max_concurrent_heavy_vms: 1,
                default_vm_ram_mb: 2048,
                max_recommended_vm_ram_mb: 4096,
                default_vm_vcpus: 2,
                max_recommended_vm_vcpus: 4,
                default_vm_disk_gb: 8,
                min_free_disk_gb: 10.0,
                min_host_headroom_ram_mb: 2048,
            },
            qemu: QemuConfig {
                binary_dir: String::new(),
                aarch64_binary: String::new(),
                img_binary: String::new(),
                preferred_accel_windows: "whpx".to_string(),
                fallback_accel: "tcg".to_string(),
            },
            vm_defaults: VmDefaultsConfig::default(),
            android: AndroidConfig {
                sdk_dir: String::new(),
            },
            logging: LoggingConfig {
                level: "info".to_string(),
                file_enabled: true,
            },
        }
    }
}

pub struct NexusCore {
    config: NexusConfig,
    storage: StorageManager,
    devices: DeviceRepository,
    pub(crate) vms: VmRepository,
    qemu: QemuBackend,
    os_manager: OsManager,
}

impl NexusCore {
    /// Initializes NEXUS Core by discovering the workspace root and opening local SQLite state.
    pub fn open_default() -> Result<Self, CoreError> {
        let root = discover_workspace_root();
        Self::open_at(root)
    }

    pub fn open_at(workspace_root: PathBuf) -> Result<Self, CoreError> {
        let config = load_config(&workspace_root)?;
        let storage = StorageManager::new(
            &workspace_root,
            &config.paths.images_dir,
            &config.paths.vms_dir,
            &config.paths.logs_dir,
        )?;
        storage.ensure_directories()?;

        let db_path = if Path::new(&config.paths.database_path).is_absolute() {
            PathBuf::from(&config.paths.database_path)
        } else {
            workspace_root.join(&config.paths.database_path)
        };
        let devices = DeviceRepository::open(&db_path)?;
        let vms = VmRepository::open(&db_path)?;

        let qemu_dir = (!config.qemu.binary_dir.trim().is_empty())
            .then(|| config.qemu.binary_dir.clone());
        let qemu_aarch64 = (!config.qemu.aarch64_binary.trim().is_empty())
            .then(|| config.qemu.aarch64_binary.clone());
        let qemu_img = (!config.qemu.img_binary.trim().is_empty())
            .then(|| config.qemu.img_binary.clone());
        let android_dir = (!config.android.sdk_dir.trim().is_empty())
            .then(|| config.android.sdk_dir.clone());

        Ok(Self {
            config,
            storage,
            devices,
            vms,
            qemu: QemuBackend::with_overrides(qemu_dir, qemu_aarch64, qemu_img),
            os_manager: OsManager::new(android_dir),
        })
    }

    pub fn config(&self) -> &NexusConfig {
        &self.config
    }

    pub fn storage(&self) -> &StorageManager {
        &self.storage
    }

    pub fn system_info(&self) -> SystemReport {
        let hw = detect_host_hardware();
        let storage = self.storage.inspect_workspace_storage();
        let mut virt = detect_virtualization_capabilities();
        let qemu_info = self.qemu.discover();
        virt.qemu_installed = qemu_info.installed;
        virt.qemu_version = qemu_info.version.clone();
        virt.qemu_bin_dir = qemu_info.binary_dir.as_ref().map(|p| p.display().to_string());
        virt.qemu_accelerators = qemu_info.accelerators.clone();
        if qemu_info.qemu_system_aarch64.is_some() {
            virt.qemu_targets.push("aarch64".to_string());
        }
        if qemu_info.qemu_system_x86_64.is_some() {
            virt.qemu_targets.push("x86_64".to_string());
        }

        let resource_budget = compute_resource_budget(
            hw.total_ram_mb,
            hw.logical_processors,
            hw.available_ram_mb,
            self.config.host_limits.min_host_headroom_ram_mb,
        );

        let tools = self.os_manager.detect_common_tools();

        SystemReport {
            nexus_version: NEXUS_VERSION.to_string(),
            generated_at: Utc::now(),
            os_name: hw.os_name,
            os_version: hw.os_version,
            host_arch: hw.host_arch,
            cpu_brand: hw.cpu_brand,
            physical_cores: hw.physical_cores,
            logical_processors: hw.logical_processors,
            total_ram_mb: hw.total_ram_mb,
            available_ram_mb: hw.available_ram_mb,
            gpu_name: hw.gpu_name,
            storage,
            virtualization: virt,
            resource_budget,
            tools,
        }
    }

    pub fn doctor(&self) -> DoctorReport {
        let report = self.system_info();
        let mut checks = Vec::new();

        // Storage & subst check
        let avail_gb = report.storage.available_bytes as f64 / (1024.0 * 1024.0 * 1024.0);
        checks.push(DoctorCheck {
            id: "storage.workspace".to_string(),
            category: "storage".to_string(),
            status: if avail_gb >= self.config.host_limits.min_free_disk_gb {
                CheckStatus::Pass
            } else {
                CheckStatus::Fail
            },
            summary: format!("Workspace storage ({avail_gb:.1} GB free on {})", report.storage.mount_point),
            detail: if report.storage.is_subst_mapped {
                format!(
                    "{} resolves via subst ({}) to {}",
                    report.storage.workspace_root,
                    report.storage.subst_source_drive.as_deref().unwrap_or("?"),
                    report.storage.resolved_backing_path
                )
            } else {
                format!("Backing path: {}", report.storage.resolved_backing_path)
            },
            remediation: if report.storage.is_subst_mapped {
                Some("Note: Windows subst drive mappings are non-persistent across reboots unless recreated at logon.".to_string())
            } else {
                None
            },
        });

        checks.push(DoctorCheck {
            id: "storage.cloud_sync".to_string(),
            category: "storage".to_string(),
            status: if report.storage.cloud_sync_risk {
                CheckStatus::Warn
            } else {
                CheckStatus::Pass
            },
            summary: if report.storage.cloud_sync_risk {
                "Cloud-sync risk detected on workspace path".to_string()
            } else {
                "Workspace is on a local non-cloud-synced path".to_string()
            },
            detail: report
                .storage
                .cloud_sync_reason
                .clone()
                .unwrap_or_else(|| "No cloud-sync folder markers detected.".to_string()),
            remediation: if report.storage.cloud_sync_risk {
                Some("Move virtual-machines/ and images/ outside cloud-synced folders via configurations/nexus.local.toml.".to_string())
            } else {
                None
            },
        });

        // Memory check
        checks.push(DoctorCheck {
            id: "host.memory".to_string(),
            category: "hardware".to_string(),
            status: if report.resource_budget.low_memory_warning {
                CheckStatus::Warn
            } else {
                CheckStatus::Pass
            },
            summary: format!(
                "Host RAM: {} MB free / {} MB total",
                report.available_ram_mb, report.total_ram_mb
            ),
            detail: report
                .resource_budget
                .low_memory_message
                .clone()
                .unwrap_or_else(|| "Sufficient memory headroom for default 2048 MB VM.".to_string()),
            remediation: if report.resource_budget.low_memory_warning {
                Some("Close memory-heavy background apps before launching Android or Linux VMs.".to_string())
            } else {
                None
            },
        });

        // Virtualization check
        checks.push(DoctorCheck {
            id: "virt.acceleration".to_string(),
            category: "virtualization".to_string(),
            status: if report.virtualization.whpx_dll_present
                && report.virtualization.hypervisor_platform_feature.as_deref() == Some("Enabled")
            {
                CheckStatus::Pass
            } else {
                CheckStatus::Warn
            },
            summary: format!(
                "Recommended acceleration: {}",
                report.virtualization.recommended_acceleration
            ),
            detail: report.virtualization.vt_status_note.clone(),
            remediation: if report.virtualization.hypervisor_platform_feature.as_deref() != Some("Enabled") {
                Some("Enable Windows Hypervisor Platform in Windows Features if hardware acceleration is needed.".to_string())
            } else {
                None
            },
        });

        // QEMU check
        let qemu_info = self.qemu.discover();
        checks.push(DoctorCheck {
            id: "virt.qemu".to_string(),
            category: "virtualization".to_string(),
            status: if report.virtualization.qemu_installed {
                CheckStatus::Pass
            } else {
                CheckStatus::Warn
            },
            summary: if report.virtualization.qemu_installed {
                format!(
                    "QEMU installed ({})",
                    report.virtualization.qemu_version.as_deref().unwrap_or("version unknown")
                )
            } else {
                "QEMU not installed (required for Milestone 2 & NEXUS OS)".to_string()
            },
            detail: if report.virtualization.qemu_installed {
                format!(
                    "Targets: {:?} | Accels: {:?} | ARM64 on x86_64 uses TCG software emulation (WHPX is x86_64-only).",
                    report.virtualization.qemu_targets, report.virtualization.qemu_accelerators
                )
            } else {
                "Searched configured overrides, PATH, C:\\Program Files\\qemu, and C:\\Program Files (x86)\\qemu.".to_string()
            },
            remediation: if !report.virtualization.qemu_installed {
                Some("Install QEMU for Windows (e.g. winget install SoftwareFreedomConservancy.QEMU) and ensure it is on PATH.".to_string())
            } else {
                None
            },
        });

        checks.push(DoctorCheck {
            id: "virt.qemu_img".to_string(),
            category: "virtualization".to_string(),
            status: if qemu_info.qemu_img.is_some() {
                CheckStatus::Pass
            } else {
                CheckStatus::Warn
            },
            summary: if qemu_info.qemu_img.is_some() {
                format!(
                    "qemu-img installed ({})",
                    qemu_info.qemu_img_version.as_deref().unwrap_or("version unknown")
                )
            } else {
                "qemu-img not installed (required for QCOW2 disk management)".to_string()
            },
            detail: format!("path={:?}", qemu_info.qemu_img),
            remediation: if qemu_info.qemu_img.is_none() {
                Some("Installed together with QEMU (winget install SoftwareFreedomConservancy.QEMU).".to_string())
            } else {
                None
            },
        });

        // Android SDK check
        let android_sdk = self.os_manager.discover_android_sdk();
        let android_ok = android_sdk.sdk_dir.is_some()
            && android_sdk.adb_path.is_some()
            && android_sdk.emulator_path.is_some();
        checks.push(DoctorCheck {
            id: "os.android_sdk".to_string(),
            category: "platforms".to_string(),
            status: if android_ok {
                CheckStatus::Pass
            } else {
                CheckStatus::Info
            },
            summary: if android_ok {
                "Android SDK, ADB, and Emulator detected".to_string()
            } else {
                "Android SDK not installed (required for Milestone 4)".to_string()
            },
            detail: format!(
                "sdk_dir={:?}, adb={:?}, emulator={:?}",
                android_sdk.sdk_dir, android_sdk.adb_path, android_sdk.emulator_path
            ),
            remediation: if !android_ok {
                Some("Install Android Studio or official Android SDK Command-Line Tools + Platform-Tools + Emulator.".to_string())
            } else {
                None
            },
        });

        let passed = checks.iter().filter(|c| c.status == CheckStatus::Pass).count();
        let warnings = checks.iter().filter(|c| c.status == CheckStatus::Warn).count();
        let failed = checks.iter().filter(|c| c.status == CheckStatus::Fail).count();
        let overall_status = if failed > 0 {
            CheckStatus::Fail
        } else if warnings > 0 {
            CheckStatus::Warn
        } else {
            CheckStatus::Pass
        };

        DoctorReport {
            generated_at: Utc::now(),
            overall_status,
            passed,
            warnings,
            failed,
            checks,
        }
    }

    pub fn os_list(&self) -> Vec<OsEntry> {
        let qemu_installed = self.qemu.discover().installed;
        self.os_manager
            .list_operating_systems_with_images_dir(qemu_installed, Some(self.storage.images_dir()))
    }

    pub fn device_list(&self) -> Result<Vec<DeviceRecord>, CoreError> {
        Ok(self.devices.list()?)
    }

    pub fn device_get(&self, id: &str) -> Result<DeviceRecord, CoreError> {
        Ok(self.devices.get(id)?)
    }

    pub fn device_create(&self, req: &CreateDeviceRequest) -> Result<DeviceRecord, CoreError> {
        let min_disk = req
            .disk_gb
            .unwrap_or(self.config.host_limits.default_vm_disk_gb) as f64;
        self.storage.ensure_free_space(min_disk)?;

        let record = self.devices.create(req, self.storage.vms_dir())?;
        let vm_dir = self.storage.resolve_vm_dir(&record.id)?;
        std::fs::create_dir_all(&vm_dir)?;
        tracing::info!(device_id = %record.id, os = %record.os_type, "Created virtual device");
        Ok(record)
    }

    pub fn device_configure(
        &self,
        id: &str,
        patch: &DeviceConfigPatch,
    ) -> Result<DeviceRecord, CoreError> {
        let record = self.devices.configure(id, patch)?;
        tracing::info!(device_id = %record.id, "Updated device configuration");
        Ok(record)
    }

    pub fn device_delete(
        &self,
        id: &str,
        confirmed: bool,
        delete_storage: bool,
    ) -> Result<DeviceRecord, CoreError> {
        if !confirmed {
            let dev = self.devices.get(id)?;
            return Err(CoreError::Storage(StorageError::DeletionNotConfirmed {
                path: dev.storage_path,
            }));
        }
        let dev = self.devices.get(id)?;
        if delete_storage {
            let vm_dir = self.storage.resolve_vm_dir(&dev.id)?;
            self.storage.safe_delete_vm_dir(&vm_dir, true)?;
        }
        let removed = self.devices.delete(id)?;
        tracing::info!(device_id = %removed.id, deleted_storage = delete_storage, "Deleted virtual device");
        Ok(removed)
    }

    pub async fn device_start(&self, id: &str) -> Result<VmStatus, CoreError> {
        let _dev = self.devices.get(id)?;
        let status = self.qemu.start_vm(&id.to_string()).await?;
        Ok(status)
    }

    pub async fn device_stop(&self, id: &str) -> Result<VmStatus, CoreError> {
        let _dev = self.devices.get(id)?;
        let status = self.qemu.stop_vm(&id.to_string()).await?;
        Ok(status)
    }

    pub async fn device_snapshot(&self, id: &str, name: &str) -> Result<String, CoreError> {
        let _dev = self.devices.get(id)?;
        Ok(self.qemu.create_snapshot(&id.to_string(), name).await?)
    }

    pub fn device_logs(&self, id: &str, lines: usize) -> Result<Vec<ActivityEntry>, CoreError> {
        let _dev = self.devices.get(id)?;
        Ok(self.devices.recent_activity(Some(id), lines)?)
    }

    pub fn recent_activity(&self, limit: usize) -> Result<Vec<ActivityEntry>, CoreError> {
        Ok(self.devices.recent_activity(None, limit)?)
    }

    pub fn qemu_info(&self) -> nexus_vm::QemuInstallation {
        self.qemu.discover()
    }

    pub fn alpine_image_info(&self) -> AlpineImageInfo {
        let base = self.storage.images_dir().join("alpine-arm64");
        let iso = base.join("alpine-virt-3.25.1-aarch64.iso");
        let kernel = base.join("boot").join("vmlinuz-virt");
        let initrd = base.join("boot").join("initramfs-virt");
        let modloop = base.join("boot").join("modloop-virt");
        let file_size = |p: &Path| std::fs::metadata(p).ok().map(|m| m.len());
        let ready = iso.is_file() && kernel.is_file() && initrd.is_file();
        AlpineImageInfo {
            version: "3.25.1".to_string(),
            arch: "aarch64".to_string(),
            ready,
            iso_path: iso.is_file().then(|| iso.display().to_string()),
            iso_bytes: file_size(&iso),
            kernel_path: kernel.is_file().then(|| kernel.display().to_string()),
            kernel_bytes: file_size(&kernel),
            initrd_path: initrd.is_file().then(|| initrd.display().to_string()),
            initrd_bytes: file_size(&initrd),
            modloop_path: modloop.is_file().then(|| modloop.display().to_string()),
            modloop_bytes: file_size(&modloop),
        }
    }

    pub fn storage_summary(&self) -> StorageSummary {
        let report = self.storage.inspect_workspace_storage();
        StorageSummary {
            workspace: report,
            images_bytes: dir_size_bytes(self.storage.images_dir()),
            vms_bytes: dir_size_bytes(self.storage.vms_dir()),
            logs_bytes: dir_size_bytes(self.storage.logs_dir()),
        }
    }

    pub fn settings_snapshot(&self) -> SettingsSnapshot {
        let qemu = self.qemu.discover();
        let storage = self.storage.inspect_workspace_storage();
        SettingsSnapshot {
            workspace_root: storage.workspace_root,
            resolved_backing_path: storage.resolved_backing_path,
            is_subst_mapped: storage.is_subst_mapped,
            images_dir: self.storage.images_dir().display().to_string(),
            vms_dir: self.storage.vms_dir().display().to_string(),
            logs_dir: self.storage.logs_dir().display().to_string(),
            database_path: self.config.paths.database_path.clone(),
            qemu_binary_dir: qemu.binary_dir.map(|p| p.display().to_string()),
            qemu_aarch64_path: qemu.qemu_system_aarch64.map(|p| p.display().to_string()),
            qemu_x86_64_path: qemu.qemu_system_x86_64.map(|p| p.display().to_string()),
            qemu_img_path: qemu.qemu_img.map(|p| p.display().to_string()),
            qemu_version: qemu.version,
            qemu_img_version: qemu.qemu_img_version,
            default_vm_ram_mb: self.config.vm_defaults.ram_mb,
            max_vm_ram_mb: self.config.vm_defaults.max_ram_mb,
            default_vm_vcpus: self.config.vm_defaults.vcpus,
            default_vm_disk_gb: self.config.vm_defaults.disk_gb,
            min_host_headroom_mb: self.config.vm_defaults.min_host_headroom_mb,
            max_concurrent_heavy_vms: self.config.host_limits.max_concurrent_heavy_vms,
        }
    }

    pub fn first_run_complete_path(&self) -> PathBuf {
        self.storage
            .workspace_root()
            .join("configurations")
            .join("first-run.json")
    }

    pub fn is_first_run_complete(&self) -> bool {
        self.first_run_complete_path().is_file()
    }

    pub fn mark_first_run_complete(&self) -> Result<(), CoreError> {
        let path = self.first_run_complete_path();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let body = serde_json::json!({
            "completed_at": Utc::now().to_rfc3339(),
            "nexus_version": NEXUS_VERSION,
        });
        std::fs::write(path, serde_json::to_string_pretty(&body).unwrap_or_default())?;
        Ok(())
    }

    /// Comprehensive read-only dependency & environment check for the First-Run Setup Wizard.
    /// Never downloads, installs, or fakes presence of any component.
    pub fn first_run_check(&self) -> FirstRunReport {
        let sys = self.system_info();
        let android = self.os_manager.discover_android_sdk();
        let nexus_os = self.nexus_os_discovery_report(false);
        let avail_gb = sys.storage.available_bytes as f64 / (1024.0 * 1024.0 * 1024.0);
        let wsl_available = cfg!(windows)
            && std::process::Command::new("wsl.exe")
                .args(["--status"])
                .output()
                .map(|o| o.status.success())
                .unwrap_or(false);
        let workspace_writable = {
            let probe = self.storage.logs_dir().join(".nexus-write-probe");
            let ok = std::fs::write(&probe, b"ok").is_ok();
            let _ = std::fs::remove_file(&probe);
            ok
        };

        let items = vec![
            FirstRunCheckItem {
                id: "host.memory".to_string(),
                label: "Host Memory".to_string(),
                required: true,
                installed: sys.total_ram_mb >= 4096,
                detail: format!("{} MB free / {} MB total", sys.available_ram_mb, sys.total_ram_mb),
                remediation: (sys.available_ram_mb < 1500)
                    .then(|| "Close unused applications to free RAM before booting VMs (512 MB default ARM64, 2.5+ GB for Android API 35).".to_string()),
            },
            FirstRunCheckItem {
                id: "host.storage".to_string(),
                label: "Workspace Storage & Permissions".to_string(),
                required: true,
                installed: workspace_writable && avail_gb >= 2.0,
                detail: format!("{} ({avail_gb:.1} GB free, writable={workspace_writable})", sys.storage.resolved_backing_path),
                remediation: (!workspace_writable || avail_gb < 2.0)
                    .then(|| "Ensure the workspace directory is writable and has at least 2 GB free space.".to_string()),
            },
            FirstRunCheckItem {
                id: "virt.qemu".to_string(),
                label: "QEMU (ARM64 Linux & NEXUS OS)".to_string(),
                required: false,
                installed: sys.virtualization.qemu_installed,
                detail: sys.virtualization.qemu_version.clone().unwrap_or_else(|| "Not installed".to_string()),
                remediation: (!sys.virtualization.qemu_installed)
                    .then(|| "winget install SoftwareFreedomConservancy.QEMU".to_string()),
            },
            FirstRunCheckItem {
                id: "virt.whpx".to_string(),
                label: "Windows Hypervisor Platform (x86_64 Android)".to_string(),
                required: false,
                installed: sys.virtualization.whpx_dll_present
                    && sys.virtualization.hypervisor_platform_feature.as_deref() == Some("Enabled"),
                detail: format!(
                    "WHPX DLL={} | Feature={}",
                    sys.virtualization.whpx_dll_present,
                    sys.virtualization.hypervisor_platform_feature.as_deref().unwrap_or("unknown")
                ),
                remediation: (sys.virtualization.hypervisor_platform_feature.as_deref() != Some("Enabled"))
                    .then(|| "Enable 'Windows Hypervisor Platform' in Windows Features and reboot.".to_string()),
            },
            FirstRunCheckItem {
                id: "os.android".to_string(),
                label: "Android SDK, Emulator & ADB".to_string(),
                required: false,
                installed: android.sdk_dir.is_some()
                    && android.adb_path.is_some()
                    && android.emulator_path.is_some(),
                detail: android
                    .sdk_dir
                    .as_ref()
                    .map(|p| format!("{} ({} system image(s), {} AVD(s))", p.display(), android.installed_system_images.len(), android.avds.len()))
                    .unwrap_or_else(|| "Not installed (optional)".to_string()),
                remediation: (android.sdk_dir.is_none())
                    .then(|| "Install Eclipse Temurin JDK 17 + official Android SDK Command-line Tools into %LOCALAPPDATA%\\Android\\Sdk.".to_string()),
            },
            FirstRunCheckItem {
                id: "os.nexus".to_string(),
                label: "NEXUS OS Manifest Releases".to_string(),
                required: false,
                installed: nexus_os.images.iter().any(|i| i.files_present && i.verified),
                detail: format!(
                    "{} valid release(s), {} invalid directory(ies)",
                    nexus_os.images.len(),
                    nexus_os.invalid_releases.len()
                ),
                remediation: nexus_os
                    .images
                    .is_empty()
                    .then(|| "Export a verified NEXUS OS release into images/nexus-os/<version>/.".to_string()),
            },
            FirstRunCheckItem {
                id: "dev.wsl2".to_string(),
                label: "WSL2 (NEXUS OS Buildroot Builds)".to_string(),
                required: false,
                installed: wsl_available,
                detail: if wsl_available {
                    "WSL2 available for Buildroot OS rebuilds".to_string()
                } else {
                    "Not detected (only needed to compile NEXUS OS from source)".to_string()
                },
                remediation: (!wsl_available)
                    .then(|| "wsl --install -d Ubuntu-24.04".to_string()),
            },
        ];

        FirstRunReport {
            completed: self.is_first_run_complete(),
            workspace_root: sys.storage.workspace_root,
            resolved_backing_path: sys.storage.resolved_backing_path,
            is_subst_mapped: sys.storage.is_subst_mapped,
            items,
        }
    }

    /// Validates and persists user overrides to `configurations/nexus.local.toml`.
    /// Never overwrites `configurations/nexus.default.toml`.
    pub fn save_local_settings(&mut self, patch: &SettingsPatch) -> Result<SettingsSnapshot, CoreError> {
        let mut next = self.config.clone();
        if let Some(v) = patch.default_vm_ram_mb {
            if !(128..=4096).contains(&v) {
                return Err(CoreError::Config("default_vm_ram_mb must be between 128 and 4096".to_string()));
            }
            next.vm_defaults.ram_mb = v;
        }
        if let Some(v) = patch.max_vm_ram_mb {
            if !(256..=8192).contains(&v) {
                return Err(CoreError::Config("max_vm_ram_mb must be between 256 and 8192".to_string()));
            }
            next.vm_defaults.max_ram_mb = v;
        }
        if next.vm_defaults.ram_mb > next.vm_defaults.max_ram_mb {
            return Err(CoreError::Config("default_vm_ram_mb cannot exceed max_vm_ram_mb".to_string()));
        }
        if let Some(v) = patch.default_vm_vcpus {
            if !(1..=8).contains(&v) {
                return Err(CoreError::Config("default_vm_vcpus must be between 1 and 8".to_string()));
            }
            next.vm_defaults.vcpus = v;
        }
        if let Some(v) = patch.default_vm_disk_gb {
            if !(1..=128).contains(&v) {
                return Err(CoreError::Config("default_vm_disk_gb must be between 1 and 128".to_string()));
            }
            next.vm_defaults.disk_gb = v;
        }
        if let Some(v) = patch.min_host_headroom_mb {
            if !(256..=8192).contains(&v) {
                return Err(CoreError::Config("min_host_headroom_mb must be between 256 and 8192".to_string()));
            }
            next.vm_defaults.min_host_headroom_mb = v;
        }
        if let Some(v) = patch.max_concurrent_heavy_vms {
            if !(1..=4).contains(&v) {
                return Err(CoreError::Config("max_concurrent_heavy_vms must be between 1 and 4".to_string()));
            }
            next.host_limits.max_concurrent_heavy_vms = v;
        }
        if let Some(dir) = &patch.qemu_binary_dir {
            next.qemu.binary_dir = dir.trim().to_string();
        }
        if let Some(p) = &patch.qemu_aarch64_path {
            next.qemu.aarch64_binary = p.trim().to_string();
        }
        if let Some(p) = &patch.qemu_img_path {
            next.qemu.img_binary = p.trim().to_string();
        }
        if let Some(dir) = &patch.android_sdk_dir {
            next.android.sdk_dir = dir.trim().to_string();
        }

        let cfg_dir = self.storage.workspace_root().join("configurations");
        std::fs::create_dir_all(&cfg_dir)?;
        let local_path = cfg_dir.join("nexus.local.toml");
        let serialized = toml::to_string_pretty(&next)
            .map_err(|e| CoreError::Config(format!("failed to serialize settings: {e}")))?;
        let tmp_path = cfg_dir.join("nexus.local.toml.tmp");
        std::fs::write(&tmp_path, serialized)?;
        std::fs::rename(&tmp_path, &local_path)?;

        let qemu_dir = (!next.qemu.binary_dir.is_empty()).then(|| next.qemu.binary_dir.clone());
        let qemu_a64 = (!next.qemu.aarch64_binary.is_empty()).then(|| next.qemu.aarch64_binary.clone());
        let qemu_img = (!next.qemu.img_binary.is_empty()).then(|| next.qemu.img_binary.clone());
        let android_dir = (!next.android.sdk_dir.is_empty()).then(|| next.android.sdk_dir.clone());
        self.qemu = QemuBackend::with_overrides(qemu_dir, qemu_a64, qemu_img);
        self.os_manager = OsManager::new(android_dir);
        self.config = next;
        Ok(self.settings_snapshot())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FirstRunCheckItem {
    pub id: String,
    pub label: String,
    pub required: bool,
    pub installed: bool,
    pub detail: String,
    pub remediation: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FirstRunReport {
    pub completed: bool,
    pub workspace_root: String,
    pub resolved_backing_path: String,
    pub is_subst_mapped: bool,
    pub items: Vec<FirstRunCheckItem>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SettingsPatch {
    pub qemu_binary_dir: Option<String>,
    pub qemu_aarch64_path: Option<String>,
    pub qemu_img_path: Option<String>,
    pub android_sdk_dir: Option<String>,
    pub default_vm_ram_mb: Option<u64>,
    pub max_vm_ram_mb: Option<u64>,
    pub default_vm_vcpus: Option<u32>,
    pub default_vm_disk_gb: Option<u32>,
    pub min_host_headroom_mb: Option<u64>,
    pub max_concurrent_heavy_vms: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlpineImageInfo {
    pub version: String,
    pub arch: String,
    pub ready: bool,
    pub iso_path: Option<String>,
    pub iso_bytes: Option<u64>,
    pub kernel_path: Option<String>,
    pub kernel_bytes: Option<u64>,
    pub initrd_path: Option<String>,
    pub initrd_bytes: Option<u64>,
    pub modloop_path: Option<String>,
    pub modloop_bytes: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StorageSummary {
    pub workspace: nexus_api::StorageReportDto,
    pub images_bytes: u64,
    pub vms_bytes: u64,
    pub logs_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SettingsSnapshot {
    pub workspace_root: String,
    pub resolved_backing_path: String,
    pub is_subst_mapped: bool,
    pub images_dir: String,
    pub vms_dir: String,
    pub logs_dir: String,
    pub database_path: String,
    pub qemu_binary_dir: Option<String>,
    pub qemu_aarch64_path: Option<String>,
    pub qemu_x86_64_path: Option<String>,
    pub qemu_img_path: Option<String>,
    pub qemu_version: Option<String>,
    pub qemu_img_version: Option<String>,
    pub default_vm_ram_mb: u64,
    pub max_vm_ram_mb: u64,
    pub default_vm_vcpus: u32,
    pub default_vm_disk_gb: u32,
    pub min_host_headroom_mb: u64,
    pub max_concurrent_heavy_vms: u32,
}

fn dir_size_bytes(dir: &Path) -> u64 {
    let mut total = 0u64;
    let Ok(entries) = std::fs::read_dir(dir) else {
        return 0;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            total = total.saturating_add(dir_size_bytes(&path));
        } else if let Ok(meta) = entry.metadata() {
            total = total.saturating_add(meta.len());
        }
    }
    total
}

pub fn discover_workspace_root() -> PathBuf {
    if let Some(env_root) = std::env::var_os("NEXUS_ROOT") {
        let p = PathBuf::from(env_root);
        if p.is_dir() {
            return p;
        }
    }

    let mut candidates = Vec::new();
    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd);
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            candidates.push(parent.to_path_buf());
        }
    }

    for start in candidates {
        for ancestor in start.ancestors() {
            if ancestor
                .join("configurations")
                .join("nexus.default.toml")
                .is_file()
            {
                return ancestor.to_path_buf();
            }
        }
    }

    // Installed desktop app support: check user pointer, existing N:\NEXUS, or safe per-user dir.
    #[cfg(windows)]
    if let Some(local_app_data) = std::env::var_os("LOCALAPPDATA") {
        let base = PathBuf::from(local_app_data).join("NEXUS");
        let pointer = base.join("workspace.txt");
        if let Ok(raw) = std::fs::read_to_string(&pointer) {
            let p = PathBuf::from(raw.trim());
            if p.is_dir() {
                return p;
            }
        }
        let standard = PathBuf::from(r"N:\NEXUS");
        if standard
            .join("configurations")
            .join("nexus.default.toml")
            .is_file()
        {
            return standard;
        }
        let fallback = base.join("workspace");
        let _ = std::fs::create_dir_all(&fallback);
        return fallback;
    }

    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

pub fn load_config(workspace_root: &Path) -> Result<NexusConfig, CoreError> {
    let local_path = workspace_root.join("configurations").join("nexus.local.toml");
    let default_path = workspace_root
        .join("configurations")
        .join("nexus.default.toml");

    let target = if local_path.is_file() {
        local_path
    } else if default_path.is_file() {
        default_path
    } else {
        return Ok(NexusConfig::default());
    };

    let raw = std::fs::read_to_string(&target)?;
    toml::from_str::<NexusConfig>(&raw)
        .map_err(|e| CoreError::Config(format!("failed to parse '{}': {e}", target.display())))
}

pub fn init_tracing(level: &str) {
    let filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new(level));
    let _ = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(false)
        .with_writer(std::io::stderr)
        .try_init();
}

#[cfg(test)]
mod tests {
    use super::*;
    use nexus_api::OsType;

    #[test]
    fn opens_core_and_creates_device_with_isolated_tempdir() {
        let tmp = tempfile::tempdir().unwrap();
        let core = NexusCore::open_at(tmp.path().to_path_buf()).unwrap();
        let created = core
            .device_create(&CreateDeviceRequest {
                name: "Test Nexus OS".to_string(),
                manufacturer: None,
                os_type: OsType::NexusOs,
                os_version: None,
                architecture: None,
                vcpus: Some(2),
                ram_mb: Some(1024),
                disk_gb: Some(4),
            })
            .unwrap();

        let list = core.device_list().unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].id, created.id);

        assert!(core.device_delete(&created.id, false, true).is_err());
        assert_eq!(core.device_list().unwrap().len(), 1);

        core.device_delete(&created.id, true, true).unwrap();
        assert!(core.device_list().unwrap().is_empty());
    }

    #[test]
    fn vm_lifecycle_guards_and_persistence_work() {
        let tmp = tempfile::tempdir().unwrap();
        let core = NexusCore::open_at(tmp.path().to_path_buf()).unwrap();
        let vm = core
            .vm_create(&CreateVmOptions {
                name: "NEXUS ARM64".to_string(),
                architecture: nexus_api::Architecture::Arm64,
                machine_type: None,
                cpu_model: None,
                vcpus: None,
                ram_mb: None,
                disk_gb: None,
                disk_path: None,
                iso_path: None,
                create_disk: false,
                kernel_path: None,
                initrd_path: None,
                cmdline: None,
                display_backend: None,
                enable_user_network: true,
                enable_serial_console: true,
            })
            .unwrap();

        assert_eq!(vm.ram_mb, 512);
        assert_eq!(vm.vcpus, 2);
        assert_eq!(vm.machine_type, "virt");
        assert_eq!(vm.state, "created");

        // Starting without QEMU or boot media must return an explicit error.
        assert!(core.vm_start(&vm.id, false).is_err());

        // Deleting without confirmation must be refused.
        assert!(core.vm_delete(&vm.id, false, false).is_err());
        assert_eq!(core.vm_list().unwrap().len(), 1);

        core.vm_delete(&vm.id, true, false).unwrap();
        assert!(core.vm_list().unwrap().is_empty());
    }
}
