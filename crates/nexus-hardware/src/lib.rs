use nexus_api::{AccelerationType, OsType, ResourceBudgetDto, VirtualizationReportDto};
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::process::Command;
use sysinfo::System;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HostHardwareInfo {
    pub os_name: String,
    pub os_version: String,
    pub host_arch: String,
    pub cpu_brand: String,
    pub physical_cores: usize,
    pub logical_processors: usize,
    pub total_ram_mb: u64,
    pub available_ram_mb: u64,
    pub gpu_name: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SensorKind {
    Gps,
    Accelerometer,
    Gyroscope,
    Proximity,
    Light,
    Battery,
    Camera,
    Microphone,
    Network,
    Rotation,
    DeviceTime,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SensorCapability {
    pub sensor: SensorKind,
    pub supported: bool,
    pub mechanism: String,
}

/// Declares honest sensor support per OS family (no fake claims).
pub fn sensor_capabilities_for(os: OsType) -> Vec<SensorCapability> {
    let entries: &[(SensorKind, bool, &str)] = match os {
        OsType::Android => &[
            (SensorKind::Gps, true, "Planned via Android Emulator console / adb emu geo fix"),
            (SensorKind::Accelerometer, true, "Planned via Android Emulator gRPC / sensor set"),
            (SensorKind::Gyroscope, true, "Planned via Android Emulator gRPC / sensor set"),
            (SensorKind::Proximity, true, "Planned via Android Emulator sensor set"),
            (SensorKind::Light, true, "Planned via Android Emulator sensor set"),
            (SensorKind::Battery, true, "Planned via adb shell dumpsys battery"),
            (SensorKind::Camera, true, "Planned via Android Emulator virtualscene/webcam"),
            (SensorKind::Microphone, true, "Planned via host audio passthrough"),
            (SensorKind::Network, true, "Planned via Android Emulator network speed/latency"),
            (SensorKind::Rotation, true, "Planned via adb settings / emulator rotate"),
            (SensorKind::DeviceTime, true, "Planned via host sync / adb shell"),
        ],
        OsType::NexusOs => &[
            (SensorKind::Gps, false, "Planned NEXUS OS virtio/IPC sensor service (Milestone 5)"),
            (SensorKind::Accelerometer, false, "Planned NEXUS OS sensor daemon (Milestone 5)"),
            (SensorKind::Gyroscope, false, "Planned NEXUS OS sensor daemon (Milestone 5)"),
            (SensorKind::Proximity, false, "Not yet wired"),
            (SensorKind::Light, false, "Not yet wired"),
            (SensorKind::Battery, false, "Planned QEMU battery device / sysfs mock"),
            (SensorKind::Camera, false, "Not yet wired"),
            (SensorKind::Microphone, false, "Not yet wired"),
            (SensorKind::Network, false, "Planned QEMU user-mode networking (slirp)"),
            (SensorKind::Rotation, false, "Planned NEXUS OS compositor orientation event"),
            (SensorKind::DeviceTime, false, "Planned RTC passthrough"),
        ],
        OsType::KaiOs => &[
            (SensorKind::Gps, false, "Simulator-only mock planned (Milestone 6)"),
            (SensorKind::Accelerometer, false, "Not connected to genuine KaiOS hardware"),
            (SensorKind::Gyroscope, false, "Not connected to genuine KaiOS hardware"),
            (SensorKind::Proximity, false, "Not supported on feature-phone target"),
            (SensorKind::Light, false, "Not supported on feature-phone target"),
            (SensorKind::Battery, false, "Simulator-only mock planned (Milestone 6)"),
            (SensorKind::Camera, false, "Not yet wired"),
            (SensorKind::Microphone, false, "Not yet wired"),
            (SensorKind::Network, false, "Simulator-only throttling planned (Milestone 6)"),
            (SensorKind::Rotation, false, "Fixed portrait feature-phone profile"),
            (SensorKind::DeviceTime, false, "Host clock preview in simulator"),
        ],
        OsType::IosSimulator => &[
            (SensorKind::Gps, false, "UI simulator only; genuine iOS requires Apple macOS/Xcode"),
            (SensorKind::Accelerometer, false, "UI simulator only"),
            (SensorKind::Gyroscope, false, "UI simulator only"),
            (SensorKind::Proximity, false, "UI simulator only"),
            (SensorKind::Light, false, "UI simulator only"),
            (SensorKind::Battery, false, "UI preview state only (Milestone 6)"),
            (SensorKind::Camera, false, "Not supported on Windows iOS UI simulator"),
            (SensorKind::Microphone, false, "Not supported on Windows iOS UI simulator"),
            (SensorKind::Network, false, "UI preview state only"),
            (SensorKind::Rotation, false, "UI viewport orientation toggle (Milestone 6)"),
            (SensorKind::DeviceTime, false, "Host clock preview"),
        ],
    };

    entries
        .iter()
        .map(|(sensor, supported, mechanism)| SensorCapability {
            sensor: *sensor,
            supported: *supported,
            mechanism: (*mechanism).to_string(),
        })
        .collect()
}

pub fn detect_host_hardware() -> HostHardwareInfo {
    let mut sys = System::new_all();
    sys.refresh_all();

    let cpu_brand = sys
        .cpus()
        .first()
        .map(|c| c.brand().trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Unknown CPU".to_string());

    let physical_cores = sys.physical_core_count().unwrap_or(0);
    let logical_processors = sys.cpus().len();
    let total_ram_mb = sys.total_memory() / (1024 * 1024);
    let available_ram_mb = sys.available_memory() / (1024 * 1024);

    let os_name = System::name().unwrap_or_else(|| std::env::consts::OS.to_string());
    let os_version = System::os_version().unwrap_or_else(|| "unknown".to_string());

    let gpu_name = detect_primary_gpu();

    HostHardwareInfo {
        os_name,
        os_version,
        host_arch: std::env::consts::ARCH.to_string(),
        cpu_brand,
        physical_cores,
        logical_processors,
        total_ram_mb,
        available_ram_mb,
        gpu_name,
    }
}

/// Computes conservative VM resource limits tailored to host RAM (especially 16 GB machines).
pub fn compute_resource_budget(
    total_ram_mb: u64,
    logical_processors: usize,
    available_ram_mb: u64,
    min_host_headroom_mb: u64,
) -> ResourceBudgetDto {
    let max_safe_vm_ram_mb = if total_ram_mb <= 18_000 {
        4096
    } else if total_ram_mb <= 34_000 {
        8192
    } else {
        16384
    };
    let recommended_default_ram_mb = 2048.min(max_safe_vm_ram_mb);
    let max_safe_vm_vcpus = (logical_processors / 2).clamp(2, 6) as u32;
    let recommended_default_vcpus = 2.min(max_safe_vm_vcpus);
    let max_concurrent_heavy_vms = if total_ram_mb <= 18_000 { 1 } else { 2 };

    let low_memory_warning = available_ram_mb < recommended_default_ram_mb + min_host_headroom_mb;
    let low_memory_message = if low_memory_warning {
        Some(format!(
            "Only {available_ram_mb} MB RAM currently free (need ~{} MB for a 2048 MB VM plus {min_host_headroom_mb} MB host headroom). Close unused apps before starting heavy VMs.",
            recommended_default_ram_mb + min_host_headroom_mb
        ))
    } else {
        None
    };

    ResourceBudgetDto {
        recommended_default_ram_mb,
        max_safe_vm_ram_mb,
        recommended_default_vcpus,
        max_safe_vm_vcpus,
        max_concurrent_heavy_vms,
        low_memory_warning,
        low_memory_message,
    }
}

/// Detects Windows/host virtualization capabilities without modifying system state.
pub fn detect_virtualization_capabilities() -> VirtualizationReportDto {
    #[cfg(windows)]
    {
        let whpx_dll_present = Path::new("C:\\Windows\\System32\\WinHvPlatform.dll").exists();
        let probe = query_windows_virtualization();

        let hypervisor_present = probe.hypervisor_present.unwrap_or(false);
        let wmi_vt_flag = probe.vt_firmware_enabled;

        let vt_status_note = interpret_vt_status(
            hypervisor_present,
            wmi_vt_flag,
            probe.hypervisor_platform_state.as_deref(),
            whpx_dll_present,
        );

        let recommended_acceleration = if whpx_dll_present
            && probe
                .hypervisor_platform_state
                .as_deref()
                .map(|s| s == "Enabled")
                .unwrap_or(hypervisor_present)
        {
            AccelerationType::Whpx
        } else {
            AccelerationType::Tcg
        };

        VirtualizationReportDto {
            hypervisor_present,
            vbs_running: probe.vbs_running,
            whpx_dll_present,
            hypervisor_platform_feature: probe.hypervisor_platform_state,
            virtual_machine_platform_feature: probe.virtual_machine_platform_state,
            wmi_vt_flag,
            vt_status_note,
            recommended_acceleration,
            qemu_installed: false,
            qemu_version: None,
            qemu_bin_dir: None,
            qemu_targets: Vec::new(),
            qemu_accelerators: Vec::new(),
        }
    }

    #[cfg(not(windows))]
    {
        let kvm_present = Path::new("/dev/kvm").exists();
        let recommended = if kvm_present {
            AccelerationType::Kvm
        } else if cfg!(target_os = "macos") {
            AccelerationType::Hvf
        } else {
            AccelerationType::Tcg
        };
        VirtualizationReportDto {
            hypervisor_present: kvm_present || cfg!(target_os = "macos"),
            vbs_running: None,
            whpx_dll_present: false,
            hypervisor_platform_feature: None,
            virtual_machine_platform_feature: None,
            wmi_vt_flag: None,
            vt_status_note: "Non-Windows host capability probe".to_string(),
            recommended_acceleration: recommended,
            qemu_installed: false,
            qemu_version: None,
            qemu_bin_dir: None,
            qemu_targets: Vec::new(),
            qemu_accelerators: Vec::new(),
        }
    }
}

pub fn interpret_vt_status(
    hypervisor_present: bool,
    wmi_vt_flag: Option<bool>,
    whp_feature_state: Option<&str>,
    whpx_dll_present: bool,
) -> String {
    if hypervisor_present && wmi_vt_flag == Some(false) {
        if whpx_dll_present && whp_feature_state == Some("Enabled") {
            "Hypervisor (Hyper-V/VBS) is active and masking WMI VT-x flags. Windows Hypervisor Platform (WHPX) is enabled and usable for x86_64 acceleration.".to_string()
        } else {
            "Hypervisor is active and masking WMI VT-x flags; verify Windows Hypervisor Platform feature state before assuming WHPX is usable.".to_string()
        }
    } else if wmi_vt_flag == Some(true) {
        "Hardware virtualization firmware flag reports enabled.".to_string()
    } else if whpx_dll_present && whp_feature_state == Some("Enabled") {
        "Windows Hypervisor Platform DLL is present and feature is enabled.".to_string()
    } else {
        "Hardware virtualization could not be confirmed; software emulation (TCG) may be required.".to_string()
    }
}

#[derive(Debug, Default, Deserialize)]
struct WinVirtProbe {
    hypervisor_present: Option<bool>,
    vt_firmware_enabled: Option<bool>,
    vbs_running: Option<bool>,
    hypervisor_platform_state: Option<String>,
    virtual_machine_platform_state: Option<String>,
}

#[cfg(windows)]
fn query_windows_virtualization() -> WinVirtProbe {
    // Fixed, literal PowerShell script with zero interpolated user input.
    let script = r#"
$cs = Get-CimInstance Win32_ComputerSystem -ErrorAction SilentlyContinue
$cpu = Get-CimInstance Win32_Processor -ErrorAction SilentlyContinue | Select-Object -First 1
$dg = Get-CimInstance -Namespace root\Microsoft\Windows\DeviceGuard -ClassName Win32_DeviceGuard -ErrorAction SilentlyContinue
$whp = Get-CimInstance Win32_OptionalFeature -Filter "Name='HypervisorPlatform'" -ErrorAction SilentlyContinue
$vmp = Get-CimInstance Win32_OptionalFeature -Filter "Name='VirtualMachinePlatform'" -ErrorAction SilentlyContinue
function Map-State($v) { if ($v -eq 1) { 'Enabled' } elseif ($v -eq 2) { 'Disabled' } else { 'Unknown' } }
[pscustomobject]@{
  hypervisor_present = if ($cs) { [bool]$cs.HypervisorPresent } else { $null }
  vt_firmware_enabled = if ($cpu) { [bool]$cpu.VirtualizationFirmwareEnabled } else { $null }
  vbs_running = if ($dg) { ($dg.VirtualizationBasedSecurityStatus -eq 2) } else { $null }
  hypervisor_platform_state = if ($whp) { Map-State $whp.InstallState } else { $null }
  virtual_machine_platform_state = if ($vmp) { Map-State $vmp.InstallState } else { $null }
} | ConvertTo-Json -Compress
"#;

    let output = Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .output();

    let Ok(out) = output else {
        return WinVirtProbe::default();
    };
    if !out.status.success() {
        return WinVirtProbe::default();
    }
    serde_json::from_slice(&out.stdout).unwrap_or_default()
}

fn detect_primary_gpu() -> Option<String> {
    #[cfg(windows)]
    {
        let script = r#"(Get-CimInstance Win32_VideoController -ErrorAction SilentlyContinue | Select-Object -First 1 -ExpandProperty Name)"#;
        let out = Command::new("powershell.exe")
            .args(["-NoProfile", "-NonInteractive", "-Command", script])
            .output()
            .ok()?;
        if !out.status.success() {
            return None;
        }
        let name = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if name.is_empty() { None } else { Some(name) }
    }
    #[cfg(not(windows))]
    {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn budget_warns_when_free_ram_is_low() {
        let budget = compute_resource_budget(16_095, 12, 2_268, 2_048);
        assert_eq!(budget.recommended_default_ram_mb, 2_048);
        assert_eq!(budget.max_safe_vm_ram_mb, 4_096);
        assert_eq!(budget.max_concurrent_heavy_vms, 1);
        assert!(budget.low_memory_warning);
        assert!(budget.low_memory_message.is_some());
    }

    #[test]
    fn budget_ok_when_plenty_of_ram_is_free() {
        let budget = compute_resource_budget(16_384, 12, 8_192, 2_048);
        assert!(!budget.low_memory_warning);
        assert!(budget.low_memory_message.is_none());
    }

    #[test]
    fn interprets_masked_vt_flag_under_hypervisor() {
        let note = interpret_vt_status(true, Some(false), Some("Enabled"), true);
        assert!(note.contains("WHPX"));
        assert!(note.contains("masking"));
    }

    #[test]
    fn ios_simulator_never_claims_genuine_sensors() {
        let caps = sensor_capabilities_for(OsType::IosSimulator);
        assert!(caps.iter().all(|c| !c.supported));
    }
}
