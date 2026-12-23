pub mod args;
pub mod config;
pub mod console;
pub mod discovery;
pub mod disk;
pub mod process;

pub use args::{build_qemu_args, effective_acceleration};
pub use config::{
    assess_vm_memory, default_boot_markers, BackendCapabilities, MemoryAssessment, MemoryDecision,
    VmConfig, VmError, VmId, VmMetrics, VmSpec, VmState, VmStatus,
};
pub use console::{clear_log, detect_boot_evidence, export_log, latest_run_slice, read_log_all_lossy, read_log_tail, BootEvidence};
pub use discovery::{
    parse_qemu_accel_help, parse_qemu_cpu_help, parse_qemu_display_help, parse_qemu_machine_help,
    QemuDiscovery, QemuInstallation,
};
pub use disk::{
    parse_qemu_img_info_json, parse_qemu_img_snapshot_list, validate_disk_format,
    validate_disk_path, validate_snapshot_name, DiskInfo, QemuImgManager, SnapshotEntry,
};
pub use process::{
    allocate_local_qmp_port, is_process_alive, pause_runtime_process, query_host_process_metrics,
    reconcile_runtime, resume_runtime_process, send_qmp_command, spawn_detached_process,
    stop_runtime_process, ShutdownKind, VmRuntimeState,
};

use async_trait::async_trait;
use nexus_api::{AccelerationType, Architecture};
use std::path::PathBuf;

/// Common abstraction implemented by QEMU and (in Milestone 4) the Android Emulator backend.
#[async_trait]
pub trait VirtualizationBackend: Send + Sync {
    async fn detect_capabilities(&self) -> Result<BackendCapabilities, VmError>;
    async fn create_vm(&self, spec: &VmSpec) -> Result<VmStatus, VmError>;
    async fn configure_vm(&self, id: &VmId, config: &VmConfig) -> Result<(), VmError>;
    async fn start_vm(&self, id: &VmId) -> Result<VmStatus, VmError>;
    async fn stop_vm(&self, id: &VmId) -> Result<VmStatus, VmError>;
    async fn pause_vm(&self, id: &VmId) -> Result<VmStatus, VmError>;
    async fn resume_vm(&self, id: &VmId) -> Result<VmStatus, VmError>;
    async fn delete_vm(&self, id: &VmId, delete_storage: bool) -> Result<(), VmError>;
    async fn get_vm_status(&self, id: &VmId) -> Result<VmStatus, VmError>;
    async fn get_vm_metrics(&self, id: &VmId) -> Result<VmMetrics, VmError>;
    async fn create_snapshot(&self, id: &VmId, name: &str) -> Result<String, VmError>;
    async fn restore_snapshot(&self, id: &VmId, snapshot: &str) -> Result<(), VmError>;
}

pub struct QemuBackend {
    configured_dir: Option<String>,
    aarch64_override: Option<String>,
    qemu_img_override: Option<String>,
}

impl QemuBackend {
    pub fn new(configured_dir: Option<String>) -> Self {
        Self {
            configured_dir,
            aarch64_override: None,
            qemu_img_override: None,
        }
    }

    pub fn with_overrides(
        configured_dir: Option<String>,
        aarch64_override: Option<String>,
        qemu_img_override: Option<String>,
    ) -> Self {
        Self {
            configured_dir,
            aarch64_override,
            qemu_img_override,
        }
    }

    pub fn discover(&self) -> QemuInstallation {
        QemuDiscovery::discover_with_overrides(
            self.configured_dir.as_deref(),
            self.aarch64_override.as_deref(),
            self.qemu_img_override.as_deref(),
        )
    }

    pub fn disk_manager(&self) -> QemuImgManager {
        QemuImgManager::new(self.discover().qemu_img)
    }

    pub fn runtime_path(vm_dir: &std::path::Path) -> PathBuf {
        vm_dir.join("runtime.json")
    }
}

#[async_trait]
impl VirtualizationBackend for QemuBackend {
    async fn detect_capabilities(&self) -> Result<BackendCapabilities, VmError> {
        let info = self.discover();
        let mut supported_architectures = Vec::new();
        if info.qemu_system_aarch64.is_some() {
            supported_architectures.push(Architecture::Arm64);
        }
        if info.qemu_system_x86_64.is_some() {
            supported_architectures.push(Architecture::X86_64);
        }
        let available_accelerators = info
            .accelerators
            .iter()
            .filter_map(|a| match a.to_ascii_lowercase().as_str() {
                "whpx" => Some(AccelerationType::Whpx),
                "kvm" => Some(AccelerationType::Kvm),
                "hvf" => Some(AccelerationType::Hvf),
                "tcg" => Some(AccelerationType::Tcg),
                _ => None,
            })
            .collect();

        let mut notes = Vec::new();
        if !info.installed {
            notes.push("QEMU not detected. Install QEMU for Windows (winget install SoftwareFreedomConservancy.QEMU) to enable Milestone 2 VM boot.".to_string());
        } else {
            notes.push("Note: on x86_64 Windows hosts, WHPX accelerates x86_64 guests only; ARM64 guests require TCG software emulation.".to_string());
        }

        Ok(BackendCapabilities {
            backend_name: "qemu".to_string(),
            available: info.installed,
            version: info.version,
            binary_dir: info.binary_dir.map(|p| p.display().to_string()),
            supported_architectures,
            available_accelerators,
            notes,
        })
    }

    async fn create_vm(&self, spec: &VmSpec) -> Result<VmStatus, VmError> {
        spec.config.validate()?;
        Ok(VmStatus {
            id: spec.id.clone(),
            state: VmState::Created,
            pid: None,
            last_error: None,
        })
    }

    async fn configure_vm(&self, _id: &VmId, config: &VmConfig) -> Result<(), VmError> {
        config.validate()
    }

    async fn start_vm(&self, _id: &VmId) -> Result<VmStatus, VmError> {
        let info = self.discover();
        if !info.installed {
            return Err(VmError::QemuNotInstalled);
        }
        Err(VmError::NotImplemented {
            operation: "start_vm".to_string(),
            detail: "Use NexusCore::vm_start(id) for managed QEMU lifecycle with SQLite persistence and memory safeguards.".to_string(),
        })
    }

    async fn stop_vm(&self, _id: &VmId) -> Result<VmStatus, VmError> {
        Err(VmError::NotImplemented {
            operation: "stop_vm".to_string(),
            detail: "Use NexusCore::vm_stop(id) for QMP graceful shutdown and forced fallback.".to_string(),
        })
    }

    async fn pause_vm(&self, _id: &VmId) -> Result<VmStatus, VmError> {
        Err(VmError::NotImplemented {
            operation: "pause_vm".to_string(),
            detail: "QMP stop/cont pause support is scheduled for Milestone 3/7.".to_string(),
        })
    }

    async fn resume_vm(&self, _id: &VmId) -> Result<VmStatus, VmError> {
        Err(VmError::NotImplemented {
            operation: "resume_vm".to_string(),
            detail: "QMP stop/cont resume support is scheduled for Milestone 3/7.".to_string(),
        })
    }

    async fn delete_vm(&self, _id: &VmId, _delete_storage: bool) -> Result<(), VmError> {
        Ok(())
    }

    async fn get_vm_status(&self, id: &VmId) -> Result<VmStatus, VmError> {
        Ok(VmStatus {
            id: id.clone(),
            state: VmState::Stopped,
            pid: None,
            last_error: None,
        })
    }

    async fn get_vm_metrics(&self, _id: &VmId) -> Result<VmMetrics, VmError> {
        Err(VmError::NotImplemented {
            operation: "get_vm_metrics".to_string(),
            detail: "Use NexusCore::vm_inspect(id) for live host-side QEMU process metrics.".to_string(),
        })
    }

    async fn create_snapshot(&self, _id: &VmId, _name: &str) -> Result<String, VmError> {
        Err(VmError::NotImplemented {
            operation: "create_snapshot".to_string(),
            detail: "Snapshot management lands in Milestone 7.".to_string(),
        })
    }

    async fn restore_snapshot(&self, _id: &VmId, _snapshot: &str) -> Result<(), VmError> {
        Err(VmError::NotImplemented {
            operation: "restore_snapshot".to_string(),
            detail: "Snapshot management lands in Milestone 7.".to_string(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vm_state_transitions_enforce_lifecycle() {
        assert!(VmState::Created.can_transition_to(VmState::Starting));
        assert!(VmState::Starting.can_transition_to(VmState::Running));
        assert!(VmState::Running.can_transition_to(VmState::Booted));
        assert!(VmState::Booted.can_transition_to(VmState::Stopping));
        assert!(VmState::Stopping.can_transition_to(VmState::Stopped));
        assert!(!VmState::Created.can_transition_to(VmState::Booted));
    }

    #[test]
    fn memory_safeguard_warns_and_refuses_unsafe_allocations() {
        // 512 MB guest + 128 MB overhead = 640 MB estimated.
        let refuse = assess_vm_memory(512, 600, 1024, 512);
        assert_eq!(refuse.decision, MemoryDecision::Refuse);

        let over_limit = assess_vm_memory(2048, 8000, 1024, 512);
        assert_eq!(over_limit.decision, MemoryDecision::Refuse);

        let warn = assess_vm_memory(512, 900, 1024, 512);
        assert_eq!(warn.decision, MemoryDecision::Warn);

        let ok = assess_vm_memory(512, 2048, 1024, 512);
        assert_eq!(ok.decision, MemoryDecision::Ok);
    }
}
