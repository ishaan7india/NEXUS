use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;

/// Standardized implementation status for every NEXUS feature and platform module.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ImplementationStatus {
    Planned,
    InProgress,
    Implemented,
    Tested,
    Blocked,
}

impl fmt::Display for ImplementationStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Planned => write!(f, "PLANNED"),
            Self::InProgress => write!(f, "IN_PROGRESS"),
            Self::Implemented => write!(f, "IMPLEMENTED"),
            Self::Tested => write!(f, "TESTED"),
            Self::Blocked => write!(f, "BLOCKED"),
        }
    }
}

/// Supported target operating system families.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum OsType {
    Android,
    IosSimulator,
    KaiOs,
    NexusOs,
}

impl OsType {
    pub fn display_name(&self) -> &'static str {
        match self {
            Self::Android => "Android",
            Self::IosSimulator => "iOS Simulator",
            Self::KaiOs => "KaiOS",
            Self::NexusOs => "NEXUS OS",
        }
    }

    pub fn execution_mode(&self) -> ExecutionMode {
        match self {
            Self::Android => ExecutionMode::OfficialEmulator,
            Self::IosSimulator => ExecutionMode::UiSimulator,
            Self::KaiOs => ExecutionMode::DevelopmentSimulator,
            Self::NexusOs => ExecutionMode::NativeVirtualization,
        }
    }

    pub fn default_architecture(&self) -> Architecture {
        match self {
            Self::Android => Architecture::X86_64,
            Self::IosSimulator => Architecture::Arm64,
            Self::KaiOs => Architecture::X86_64,
            Self::NexusOs => Architecture::Arm64,
        }
    }

    pub fn all() -> &'static [OsType] {
        &[
            Self::Android,
            Self::IosSimulator,
            Self::KaiOs,
            Self::NexusOs,
        ]
    }
}

impl fmt::Display for OsType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Android => write!(f, "android"),
            Self::IosSimulator => write!(f, "ios-simulator"),
            Self::KaiOs => write!(f, "kaios"),
            Self::NexusOs => write!(f, "nexus-os"),
        }
    }
}

impl FromStr for OsType {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "android" => Ok(Self::Android),
            "ios" | "ios-simulator" | "ios_simulator" => Ok(Self::IosSimulator),
            "kaios" | "kai-os" | "kai_os" => Ok(Self::KaiOs),
            "nexus" | "nexus-os" | "nexus_os" => Ok(Self::NexusOs),
            other => Err(format!(
                "unsupported OS type '{other}'. Expected one of: android, kaios, ios-simulator, nexus-os"
            )),
        }
    }
}

/// Clearly distinguishes genuine VM execution from simulators.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExecutionMode {
    NativeVirtualization,
    OfficialEmulator,
    DevelopmentSimulator,
    UiSimulator,
}

impl fmt::Display for ExecutionMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NativeVirtualization => write!(f, "native_virtualization"),
            Self::OfficialEmulator => write!(f, "official_emulator"),
            Self::DevelopmentSimulator => write!(f, "development_simulator"),
            Self::UiSimulator => write!(f, "ui_simulator"),
        }
    }
}

/// Supported guest CPU architectures.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Architecture {
    Arm64,
    X86_64,
}

impl fmt::Display for Architecture {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Arm64 => write!(f, "arm64"),
            Self::X86_64 => write!(f, "x86_64"),
        }
    }
}

impl FromStr for Architecture {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "arm64" | "aarch64" => Ok(Self::Arm64),
            "x86_64" | "amd64" | "x64" => Ok(Self::X86_64),
            other => Err(format!(
                "unsupported architecture '{other}'. Expected one of: arm64, x86_64"
            )),
        }
    }
}

/// Hardware/software acceleration mechanism for virtualization backends.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AccelerationType {
    Whpx,
    HyperV,
    Kvm,
    Hvf,
    Tcg,
    None,
}

impl fmt::Display for AccelerationType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Whpx => write!(f, "whpx"),
            Self::HyperV => write!(f, "hyper-v"),
            Self::Kvm => write!(f, "kvm"),
            Self::Hvf => write!(f, "hvf"),
            Self::Tcg => write!(f, "tcg"),
            Self::None => write!(f, "none"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CheckStatus {
    Pass,
    Warn,
    Fail,
    Info,
}

impl fmt::Display for CheckStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Pass => write!(f, "PASS"),
            Self::Warn => write!(f, "WARN"),
            Self::Fail => write!(f, "FAIL"),
            Self::Info => write!(f, "INFO"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DoctorCheck {
    pub id: String,
    pub category: String,
    pub status: CheckStatus,
    pub summary: String,
    pub detail: String,
    pub remediation: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DoctorReport {
    pub generated_at: DateTime<Utc>,
    pub overall_status: CheckStatus,
    pub passed: usize,
    pub warnings: usize,
    pub failed: usize,
    pub checks: Vec<DoctorCheck>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OsEntry {
    pub os_type: OsType,
    pub display_name: String,
    pub execution_mode: ExecutionMode,
    pub implementation_status: ImplementationStatus,
    pub genuine_os_execution: bool,
    pub default_architecture: Architecture,
    pub available_locally: bool,
    pub detected_path: Option<String>,
    pub installed_versions: Vec<String>,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolPresence {
    pub name: String,
    pub found: bool,
    pub path: Option<String>,
    pub version: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StorageReportDto {
    pub workspace_root: String,
    pub resolved_backing_path: String,
    pub is_subst_mapped: bool,
    pub subst_source_drive: Option<String>,
    pub mount_point: String,
    pub total_bytes: u64,
    pub available_bytes: u64,
    pub cloud_sync_risk: bool,
    pub cloud_sync_reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VirtualizationReportDto {
    pub hypervisor_present: bool,
    pub vbs_running: Option<bool>,
    pub whpx_dll_present: bool,
    pub hypervisor_platform_feature: Option<String>,
    pub virtual_machine_platform_feature: Option<String>,
    pub wmi_vt_flag: Option<bool>,
    pub vt_status_note: String,
    pub recommended_acceleration: AccelerationType,
    pub qemu_installed: bool,
    pub qemu_version: Option<String>,
    pub qemu_bin_dir: Option<String>,
    pub qemu_targets: Vec<String>,
    pub qemu_accelerators: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceBudgetDto {
    pub recommended_default_ram_mb: u64,
    pub max_safe_vm_ram_mb: u64,
    pub recommended_default_vcpus: u32,
    pub max_safe_vm_vcpus: u32,
    pub max_concurrent_heavy_vms: u32,
    pub low_memory_warning: bool,
    pub low_memory_message: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemReport {
    pub nexus_version: String,
    pub generated_at: DateTime<Utc>,
    pub os_name: String,
    pub os_version: String,
    pub host_arch: String,
    pub cpu_brand: String,
    pub physical_cores: usize,
    pub logical_processors: usize,
    pub total_ram_mb: u64,
    pub available_ram_mb: u64,
    pub gpu_name: Option<String>,
    pub storage: StorageReportDto,
    pub virtualization: VirtualizationReportDto,
    pub resource_budget: ResourceBudgetDto,
    pub tools: Vec<ToolPresence>,
}
