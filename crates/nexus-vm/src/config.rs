use nexus_api::{AccelerationType, Architecture};
use serde::{Deserialize, Serialize};
use std::fmt;
use std::path::PathBuf;
use std::str::FromStr;
use thiserror::Error;

pub type VmId = String;

#[derive(Debug, Error)]
pub enum VmError {
    #[error("QEMU is not installed or not found on this host (searched configured paths, PATH, and standard Windows directories). Install with: winget install SoftwareFreedomConservancy.QEMU")]
    QemuNotInstalled,

    #[error("qemu-img is not installed or not found on this host. Install QEMU with: winget install SoftwareFreedomConservancy.QEMU")]
    QemuImgNotInstalled,

    #[error("QEMU target binary for architecture '{0}' was not found")]
    TargetBinaryMissing(Architecture),

    #[error("VM '{0}' not found")]
    NotFound(VmId),

    #[error("VM '{0}' is already running (pid={1})")]
    AlreadyRunning(VmId, u32),

    #[error("invalid VM configuration: {0}")]
    InvalidConfig(String),

    #[error("invalid state transition for VM '{id}': cannot transition from {from} to {to}")]
    InvalidStateTransition {
        id: VmId,
        from: VmState,
        to: VmState,
    },

    #[error("insufficient host memory to start VM safely: {0}")]
    InsufficientHostMemory(String),

    #[error("disk error: {0}")]
    Disk(String),

    #[error("console/log error: {0}")]
    Console(String),

    #[error("operation '{operation}' is not yet implemented: {detail}")]
    NotImplemented { operation: String, detail: String },

    #[error("process execution failed: {0}")]
    Process(String),

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}

/// Distinct lifecycle states. `Booted` MUST only be set when real guest boot evidence is observed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VmState {
    Created,
    Starting,
    Running,
    Booted,
    Paused,
    Stopping,
    Stopped,
    Failed,
}

impl fmt::Display for VmState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Created => write!(f, "CREATED"),
            Self::Starting => write!(f, "STARTING"),
            Self::Running => write!(f, "RUNNING"),
            Self::Booted => write!(f, "BOOTED"),
            Self::Paused => write!(f, "PAUSED"),
            Self::Stopping => write!(f, "STOPPING"),
            Self::Stopped => write!(f, "STOPPED"),
            Self::Failed => write!(f, "FAILED"),
        }
    }
}

impl FromStr for VmState {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "created" => Ok(Self::Created),
            "starting" => Ok(Self::Starting),
            "running" => Ok(Self::Running),
            "booted" => Ok(Self::Booted),
            "paused" => Ok(Self::Paused),
            "stopping" => Ok(Self::Stopping),
            "stopped" => Ok(Self::Stopped),
            "failed" | "error" => Ok(Self::Failed),
            other => Err(format!("unknown VM state '{other}'")),
        }
    }
}

impl VmState {
    pub fn is_active(&self) -> bool {
        matches!(self, Self::Starting | Self::Running | Self::Booted | Self::Paused | Self::Stopping)
    }

    pub fn can_transition_to(&self, next: VmState) -> bool {
        if *self == next {
            return true;
        }
        match (*self, next) {
            // Starting a VM from idle/failed states
            (Self::Created | Self::Stopped | Self::Failed, Self::Starting) => true,
            // Startup progresses to Running or fails
            (Self::Starting, Self::Running | Self::Booted | Self::Failed | Self::Stopped) => true,
            // Running can prove Booted, pause, stop, or crash
            (Self::Running, Self::Booted | Self::Paused | Self::Stopping | Self::Stopped | Self::Failed) => true,
            // Booted can pause, stop, or crash
            (Self::Booted, Self::Paused | Self::Stopping | Self::Stopped | Self::Failed) => true,
            // Paused can resume or stop or fail
            (Self::Paused, Self::Running | Self::Booted | Self::Stopping | Self::Stopped | Self::Failed) => true,
            // Stopping resolves to Stopped or Failed
            (Self::Stopping, Self::Stopped | Self::Failed) => true,
            // Recovery to Failed is always allowed for active states
            _ => false,
        }
    }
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

fn default_machine_type() -> String {
    "virt".to_string()
}

fn default_cpu_model() -> String {
    "cortex-a57".to_string()
}

fn default_disk_size_gb() -> u32 {
    4
}

fn default_host_arch() -> String {
    std::env::consts::ARCH.to_string()
}

pub fn default_boot_markers() -> Vec<String> {
    vec![
        "NEXUS_OS_BOOT_COMPLETE".to_string(),
        "nexus login:".to_string(),
        "Welcome to Alpine".to_string(),
        "localhost login:".to_string(),
        " login:".to_string(),
    ]
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PortForwardRule {
    pub protocol: String,
    pub host_port: u16,
    pub guest_port: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VmConfig {
    pub arch: Architecture,
    pub vcpus: u32,
    pub ram_mb: u64,
    pub disk_path: Option<PathBuf>,
    #[serde(default)]
    pub iso_path: Option<PathBuf>,
    pub kernel_path: Option<PathBuf>,
    pub initrd_path: Option<PathBuf>,
    pub cmdline: Option<String>,
    pub acceleration: AccelerationType,
    pub enable_serial_console: bool,
    pub enable_user_network: bool,
    #[serde(default)]
    pub port_forwards: Vec<PortForwardRule>,
    pub display_backend: String,
    #[serde(default = "default_machine_type")]
    pub machine_type: String,
    #[serde(default = "default_cpu_model")]
    pub cpu_model: String,
    #[serde(default = "default_disk_size_gb")]
    pub disk_size_gb: u32,
    #[serde(default)]
    pub serial_log_path: Option<PathBuf>,
    #[serde(default)]
    pub serial_port: Option<u16>,
    #[serde(default)]
    pub qmp_port: Option<u16>,
    #[serde(default = "default_boot_markers")]
    pub boot_markers: Vec<String>,
    #[serde(default = "default_host_arch")]
    pub host_arch: String,
}

impl VmConfig {
    /// Conservative Milestone 2 ARM64 default tuned for a 16 GB Windows host.
    pub fn default_arm64() -> Self {
        Self {
            arch: Architecture::Arm64,
            vcpus: 2,
            ram_mb: 512,
            disk_path: None,
            iso_path: None,
            kernel_path: None,
            initrd_path: None,
            cmdline: Some("console=ttyAMA0 earlycon=pl011,0x9000000 rdinit=/init".to_string()),
            acceleration: AccelerationType::Tcg,
            enable_serial_console: true,
            enable_user_network: true,
            port_forwards: Vec::new(),
            display_backend: "none".to_string(),
            machine_type: "virt".to_string(),
            cpu_model: "cortex-a57".to_string(),
            disk_size_gb: 4,
            serial_log_path: None,
            serial_port: None,
            qmp_port: None,
            boot_markers: default_boot_markers(),
            host_arch: std::env::consts::ARCH.to_string(),
        }
    }

    pub fn validate(&self) -> Result<(), VmError> {
        if self.vcpus == 0 || self.vcpus > 16 {
            return Err(VmError::InvalidConfig(format!(
                "vcpus must be between 1 and 16, got {}",
                self.vcpus
            )));
        }
        if self.ram_mb < 128 || self.ram_mb > 16_384 {
            return Err(VmError::InvalidConfig(format!(
                "ram_mb must be between 128 and 16384, got {}",
                self.ram_mb
            )));
        }
        if self.disk_size_gb == 0 || self.disk_size_gb > 256 {
            return Err(VmError::InvalidConfig(format!(
                "disk_size_gb must be between 1 and 256, got {}",
                self.disk_size_gb
            )));
        }
        if self.machine_type.trim().is_empty()
            || !self
                .machine_type
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | ',' | '='))
        {
            return Err(VmError::InvalidConfig(format!(
                "invalid machine_type '{}'",
                self.machine_type
            )));
        }
        if self.cpu_model.trim().is_empty()
            || !self
                .cpu_model
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | ',' | '=' | '+'))
        {
            return Err(VmError::InvalidConfig(format!(
                "invalid cpu_model '{}'",
                self.cpu_model
            )));
        }
        if self.display_backend.trim().is_empty()
            || !self
                .display_backend
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | ',' | '='))
        {
            return Err(VmError::InvalidConfig(format!(
                "invalid display_backend '{}'",
                self.display_backend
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

/// Host-side QEMU process metrics. Explicitly NOT guest OS CPU/RAM utilization.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VmMetrics {
    pub id: VmId,
    pub cpu_percent: f32,
    pub memory_used_mb: u64,
    pub uptime_seconds: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MemoryDecision {
    Ok,
    Warn,
    Refuse,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryAssessment {
    pub decision: MemoryDecision,
    pub requested_vm_ram_mb: u64,
    pub estimated_overhead_mb: u64,
    pub total_estimated_mb: u64,
    pub available_host_ram_mb: u64,
    pub projected_remaining_mb: i64,
    pub message: String,
}

/// Evaluates whether launching a VM with `requested_vm_ram_mb` is safe for the host.
pub fn assess_vm_memory(
    requested_vm_ram_mb: u64,
    available_host_ram_mb: u64,
    max_allowed_vm_ram_mb: u64,
    min_host_headroom_mb: u64,
) -> MemoryAssessment {
    // TCG software emulation + QEMU metadata overhead is roughly 25% of guest RAM (min 128 MB).
    let estimated_overhead_mb = (requested_vm_ram_mb / 4).max(128);
    let total_estimated_mb = requested_vm_ram_mb.saturating_add(estimated_overhead_mb);
    let projected_remaining_mb = available_host_ram_mb as i64 - total_estimated_mb as i64;

    let (decision, message) = if requested_vm_ram_mb > max_allowed_vm_ram_mb {
        (
            MemoryDecision::Refuse,
            format!(
                "Requested {requested_vm_ram_mb} MB exceeds configured Milestone 2 safe limit of {max_allowed_vm_ram_mb} MB."
            ),
        )
    } else if projected_remaining_mb <= 0 {
        (
            MemoryDecision::Refuse,
            format!(
                "Insufficient free host RAM: VM needs ~{total_estimated_mb} MB ({requested_vm_ram_mb} MB guest + {estimated_overhead_mb} MB QEMU overhead), but only {available_host_ram_mb} MB is free. Close background apps or reduce VM RAM."
            ),
        )
    } else if (projected_remaining_mb as u64) < min_host_headroom_mb {
        (
            MemoryDecision::Warn,
            format!(
                "Tight host RAM: launching ~{total_estimated_mb} MB ({requested_vm_ram_mb} MB guest + {estimated_overhead_mb} MB overhead) with {available_host_ram_mb} MB free leaves only {projected_remaining_mb} MB headroom (recommended minimum: {min_host_headroom_mb} MB)."
            ),
        )
    } else {
        (
            MemoryDecision::Ok,
            format!(
                "Memory check OK: ~{total_estimated_mb} MB estimated ({requested_vm_ram_mb} MB guest + {estimated_overhead_mb} MB overhead), leaving ~{projected_remaining_mb} MB free host RAM."
            ),
        )
    };

    MemoryAssessment {
        decision,
        requested_vm_ram_mb,
        estimated_overhead_mb,
        total_estimated_mb,
        available_host_ram_mb,
        projected_remaining_mb,
        message,
    }
}
