use async_trait::async_trait;
use nexus_api::{AccelerationType, Architecture};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::process::Command;
use thiserror::Error;

pub type VmId = String;

#[derive(Debug, Error)]
pub enum VmError {
    #[error("QEMU is not installed or not found on this host (searched PATH and standard directories)")]
    QemuNotInstalled,

    #[error("QEMU target binary for architecture '{0}' was not found")]
    TargetBinaryMissing(Architecture),

    #[error("VM '{0}' not found")]
    NotFound(VmId),

    #[error("invalid VM configuration: {0}")]
    InvalidConfig(String),

    #[error("operation '{operation}' is not yet implemented in Milestone 1: {detail}")]
    NotImplemented { operation: String, detail: String },

    #[error("process execution failed: {0}")]
    Process(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VmState {
    Stopped,
    Provisioning,
    Starting,
    Running,
    Paused,
    Stopping,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackendCapabilities {
    pub backend_name: String,
    pub available: bool,
    pub version: Option<String>,
    pub binary_dir: Option<String>,
    pub supported_architectures: Vec<Architecture>,
    pub available_accelerators: Vec<AccelerationType>,
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VmConfig {
    pub arch: Architecture,
    pub vcpus: u32,
    pub ram_mb: u64,
    pub disk_path: Option<PathBuf>,
    pub kernel_path: Option<PathBuf>,
    pub initrd_path: Option<PathBuf>,
    pub cmdline: Option<String>,
    pub acceleration: AccelerationType,
    pub enable_serial_console: bool,
    pub enable_user_network: bool,
    pub display_backend: String,
}

impl VmConfig {
    pub fn validate(&self) -> Result<(), VmError> {
        if self.vcpus == 0 || self.vcpus > 16 {
            return Err(VmError::InvalidConfig(format!(
                "vcpus must be between 1 and 16, got {}",
                self.vcpus
            )));
        }
        if self.ram_mb < 256 || self.ram_mb > 16_384 {
            return Err(VmError::InvalidConfig(format!(
                "ram_mb must be between 256 and 16384, got {}",
                self.ram_mb
            )));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VmSpec {
    pub id: VmId,
    pub name: String,
    pub config: VmConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VmStatus {
    pub id: VmId,
    pub state: VmState,
    pub pid: Option<u32>,
    pub last_error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VmMetrics {
    pub id: VmId,
    pub cpu_percent: f32,
    pub memory_used_mb: u64,
    pub uptime_seconds: u64,
}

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

/// Result of scanning the host for QEMU executables.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QemuInstallation {
    pub installed: bool,
    pub binary_dir: Option<PathBuf>,
    pub qemu_system_aarch64: Option<PathBuf>,
    pub qemu_system_x86_64: Option<PathBuf>,
    pub qemu_img: Option<PathBuf>,
    pub version: Option<String>,
    pub accelerators: Vec<String>,
}

pub struct QemuDiscovery;

impl QemuDiscovery {
    pub fn discover(configured_dir: Option<&str>) -> QemuInstallation {
        let mut search_dirs: Vec<PathBuf> = Vec::new();
        if let Some(dir) = configured_dir.filter(|s| !s.trim().is_empty()) {
            search_dirs.push(PathBuf::from(dir));
        }

        if let Some(path_var) = std::env::var_os("PATH") {
            for p in std::env::split_paths(&path_var) {
                search_dirs.push(p);
            }
        }

        #[cfg(windows)]
        {
            search_dirs.push(PathBuf::from(r"C:\Program Files\qemu"));
            search_dirs.push(PathBuf::from(r"C:\Program Files (x86)\qemu"));
        }

        let exe = if cfg!(windows) { ".exe" } else { "" };
        let aarch64_name = format!("qemu-system-aarch64{exe}");
        let x86_64_name = format!("qemu-system-x86_64{exe}");
        let img_name = format!("qemu-img{exe}");

        let qemu_system_aarch64 = find_in_dirs(&search_dirs, &aarch64_name);
        let qemu_system_x86_64 = find_in_dirs(&search_dirs, &x86_64_name);
        let qemu_img = find_in_dirs(&search_dirs, &img_name);

        let installed = qemu_system_aarch64.is_some() || qemu_system_x86_64.is_some();
        let binary_dir = qemu_system_aarch64
            .as_ref()
            .or(qemu_system_x86_64.as_ref())
            .and_then(|p| p.parent().map(Path::to_path_buf));

        let probe_bin = qemu_system_x86_64.as_ref().or(qemu_system_aarch64.as_ref());
        let (version, accelerators) = if let Some(bin) = probe_bin {
            (probe_qemu_version(bin), probe_qemu_accelerators(bin))
        } else {
            (None, Vec::new())
        };

        QemuInstallation {
            installed,
            binary_dir,
            qemu_system_aarch64,
            qemu_system_x86_64,
            qemu_img,
            version,
            accelerators,
        }
    }
}

fn find_in_dirs(dirs: &[PathBuf], filename: &str) -> Option<PathBuf> {
    for dir in dirs {
        let candidate = dir.join(filename);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

fn probe_qemu_version(bin: &Path) -> Option<String> {
    let out = Command::new(bin).arg("--version").output().ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    text.lines().next().map(|l| l.trim().to_string())
}

fn probe_qemu_accelerators(bin: &Path) -> Vec<String> {
    let Ok(out) = Command::new(bin).args(["-accel", "help"]).output() else {
        return Vec::new();
    };
    if !out.status.success() {
        return Vec::new();
    }
    parse_qemu_accel_help(&String::from_utf8_lossy(&out.stdout))
}

pub fn parse_qemu_accel_help(output: &str) -> Vec<String> {
    output
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.to_ascii_lowercase().starts_with("accelerators"))
        .map(ToString::to_string)
        .collect()
}

/// Builds a safe, argument-array QEMU command line (no shell string concatenation).
pub fn build_qemu_args(config: &VmConfig) -> Result<Vec<String>, VmError> {
    config.validate()?;
    let mut args = Vec::new();

    match config.arch {
        Architecture::Arm64 => {
            args.extend(["-machine", "virt", "-cpu", "cortex-a57"].into_iter().map(String::from));
        }
        Architecture::X86_64 => {
            args.extend(["-machine", "q35"].into_iter().map(String::from));
        }
    }

    match config.acceleration {
        AccelerationType::Whpx => {
            args.extend(["-accel", "whpx,kernel-irqchip=off"].into_iter().map(String::from));
        }
        AccelerationType::Kvm => {
            args.extend(["-accel", "kvm"].into_iter().map(String::from));
        }
        AccelerationType::Hvf => {
            args.extend(["-accel", "hvf"].into_iter().map(String::from));
        }
        _ => {
            args.extend(["-accel", "tcg"].into_iter().map(String::from));
        }
    }

    args.push("-smp".to_string());
    args.push(config.vcpus.to_string());
    args.push("-m".to_string());
    args.push(format!("{}M", config.ram_mb));

    if let Some(kernel) = &config.kernel_path {
        args.push("-kernel".to_string());
        args.push(kernel.display().to_string());
    }
    if let Some(initrd) = &config.initrd_path {
        args.push("-initrd".to_string());
        args.push(initrd.display().to_string());
    }
    if let Some(cmdline) = &config.cmdline {
        args.push("-append".to_string());
        args.push(cmdline.clone());
    }
    if let Some(disk) = &config.disk_path {
        args.push("-drive".to_string());
        args.push(format!("file={},if=virtio,format=qcow2", disk.display()));
    }

    if config.enable_user_network {
        args.extend(
            ["-netdev", "user,id=net0", "-device", "virtio-net-device,netdev=net0"]
                .into_iter()
                .map(String::from),
        );
    }

    if config.enable_serial_console {
        args.extend(["-serial", "stdio"].into_iter().map(String::from));
    }

    Ok(args)
}

pub struct QemuBackend {
    configured_dir: Option<String>,
}

impl QemuBackend {
    pub fn new(configured_dir: Option<String>) -> Self {
        Self { configured_dir }
    }

    pub fn discover(&self) -> QemuInstallation {
        QemuDiscovery::discover(self.configured_dir.as_deref())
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
            state: VmState::Stopped,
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
            detail: "Guest kernel/disk provisioning and QEMU process supervision land in Milestone 2.".to_string(),
        })
    }

    async fn stop_vm(&self, _id: &VmId) -> Result<VmStatus, VmError> {
        Err(VmError::NotImplemented {
            operation: "stop_vm".to_string(),
            detail: "VM process lifecycle lands in Milestone 2.".to_string(),
        })
    }

    async fn pause_vm(&self, _id: &VmId) -> Result<VmStatus, VmError> {
        Err(VmError::NotImplemented {
            operation: "pause_vm".to_string(),
            detail: "QMP pause/resume lands in Milestone 2.".to_string(),
        })
    }

    async fn resume_vm(&self, _id: &VmId) -> Result<VmStatus, VmError> {
        Err(VmError::NotImplemented {
            operation: "resume_vm".to_string(),
            detail: "QMP pause/resume lands in Milestone 2.".to_string(),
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
            detail: "Live VM metrics require running QEMU process supervision (Milestone 2).".to_string(),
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
    fn parses_accel_help_output() {
        let sample = "Accelerators supported in QEMU binary:\ntcg\nwhpx\n";
        assert_eq!(parse_qemu_accel_help(sample), vec!["tcg", "whpx"]);
    }

    #[test]
    fn builds_arm64_qemu_args_safely() {
        let cfg = VmConfig {
            arch: Architecture::Arm64,
            vcpus: 2,
            ram_mb: 2048,
            disk_path: None,
            kernel_path: Some(PathBuf::from("Image")),
            initrd_path: None,
            cmdline: Some("console=ttyAMA0".to_string()),
            acceleration: AccelerationType::Tcg,
            enable_serial_console: true,
            enable_user_network: true,
            display_backend: "none".to_string(),
        };
        let args = build_qemu_args(&cfg).unwrap();
        assert!(args.contains(&"virt".to_string()));
        assert!(args.contains(&"cortex-a57".to_string()));
        assert!(args.contains(&"2048M".to_string()));
        assert!(args.contains(&"tcg".to_string()));
    }

    #[test]
    fn rejects_invalid_vm_config() {
        let cfg = VmConfig {
            arch: Architecture::Arm64,
            vcpus: 0,
            ram_mb: 2048,
            disk_path: None,
            kernel_path: None,
            initrd_path: None,
            cmdline: None,
            acceleration: AccelerationType::Tcg,
            enable_serial_console: false,
            enable_user_network: false,
            display_backend: "none".to_string(),
        };
        assert!(cfg.validate().is_err());
    }
}
