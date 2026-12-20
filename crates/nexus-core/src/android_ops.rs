use crate::{CoreError, NexusCore};
use nexus_hardware::{detect_host_hardware, detect_virtualization_capabilities};
use nexus_os_manager::android::{
    query_emulator_host_metrics, AdbDevice, AdbManager, AndroidDeviceInfo, AndroidDoctorReport,
    AndroidEmulatorManager, AndroidError, AndroidRuntimeState, AndroidSdkDetails,
    AndroidSdkDiscovery, AvdConfigOptions, AvdInfo, AvdManager, EmulatorHostMetrics,
    EmulatorLaunchOptions,
};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AndroidAvdView {
    pub info: AvdInfo,
    pub runtime: AndroidRuntimeState,
    /// Host-side emulator process metrics (NOT Android guest OS metrics).
    pub host_process_metrics: Option<EmulatorHostMetrics>,
    pub memory_warning: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AndroidOverview {
    pub sdk: AndroidSdkDetails,
    pub doctor: AndroidDoctorReport,
    pub avds: Vec<AndroidAvdView>,
    pub adb_devices: Vec<AdbDevice>,
    pub running_emulators: usize,
}

impl From<AndroidError> for CoreError {
    fn from(value: AndroidError) -> Self {
        CoreError::Config(value.to_string())
    }
}

impl NexusCore {
    pub fn configured_android_sdk(&self) -> Option<&str> {
        (!self.config.android.sdk_dir.trim().is_empty())
            .then_some(self.config.android.sdk_dir.as_str())
    }

    pub fn android_sdk_details(&self) -> AndroidSdkDetails {
        AndroidSdkDiscovery::discover(self.configured_android_sdk())
    }

    pub fn android_doctor(&self) -> AndroidDoctorReport {
        let virt = detect_virtualization_capabilities();
        let whpx_ok = virt.whpx_dll_present
            && virt.hypervisor_platform_feature.as_deref() == Some("Enabled");
        AndroidSdkDiscovery::doctor(self.configured_android_sdk(), whpx_ok)
    }

    pub fn android_adb(&self) -> AdbManager {
        let sdk = self.android_sdk_details();
        AdbManager::new(sdk.adb_path.map(PathBuf::from))
    }

    fn android_runtime_path(&self, avd_name: &str) -> PathBuf {
        self.storage
            .vms_dir()
            .join(format!("android-{avd_name}"))
            .join("runtime.json")
    }

    pub fn android_overview(&self) -> AndroidOverview {
        let sdk = self.android_sdk_details();
        let doctor = self.android_doctor();
        let avds = self.android_avd_list().unwrap_or_default();
        let adb_devices = self
            .android_adb()
            .list_devices()
            .unwrap_or_default();
        let running_emulators = avds
            .iter()
            .filter(|a| matches!(a.runtime.state.as_str(), "starting" | "running" | "booted"))
            .count();

        AndroidOverview {
            sdk,
            doctor,
            avds,
            adb_devices,
            running_emulators,
        }
    }

    pub fn android_avd_list(&self) -> Result<Vec<AndroidAvdView>, CoreError> {
        let sdk = self.android_sdk_details();
        let hw = detect_host_hardware();
        let avds = AvdManager::list_avds();
        let mut out = Vec::with_capacity(avds.len());
        for info in avds {
            let rt_path = self.android_runtime_path(&info.name);
            let runtime = AndroidEmulatorManager::reconcile(&sdk, &info.name, &rt_path)?;
            let host_process_metrics = runtime
                .pid
                .and_then(|pid| query_emulator_host_metrics(pid, runtime.started_at));
            let requested = info.ram_mb.unwrap_or(2048);
            let est_total = requested + 512;
            let memory_warning = if hw.available_ram_mb < est_total + 1024 {
                Some(format!(
                    "Tight RAM: AVD requests {requested} MB (+~512 MB emulator overhead = {est_total} MB), host has {} MB free.",
                    hw.available_ram_mb
                ))
            } else {
                None
            };
            out.push(AndroidAvdView {
                info,
                runtime,
                host_process_metrics,
                memory_warning,
            });
        }
        Ok(out)
    }

    pub fn android_avd_inspect(&self, name: &str) -> Result<AndroidAvdView, CoreError> {
        let sdk = self.android_sdk_details();
        let info = AvdManager::inspect_avd(name)?;
        let rt_path = self.android_runtime_path(&info.name);
        let runtime = AndroidEmulatorManager::reconcile(&sdk, &info.name, &rt_path)?;
        let host_process_metrics = runtime
            .pid
            .and_then(|pid| query_emulator_host_metrics(pid, runtime.started_at));
        let hw = detect_host_hardware();
        let requested = info.ram_mb.unwrap_or(2048);
        let memory_warning = (hw.available_ram_mb < requested + 1536).then(|| {
            format!(
                "Host free RAM ({} MB) is tight for {requested} MB Android AVD (+~512 MB overhead).",
                hw.available_ram_mb
            )
        });
        Ok(AndroidAvdView {
            info,
            runtime,
            host_process_metrics,
            memory_warning,
        })
    }

    pub fn android_avd_create(&self, opts: &AvdConfigOptions) -> Result<AvdInfo, CoreError> {
        let sdk = self.android_sdk_details();
        let created = AvdManager::create_avd(&sdk, opts)?;
        let _ = self.vms.log_event(
            &format!("android-{}", created.name),
            "android.avd.create",
            &format!(
                "Created Android AVD '{}' (API {}, {}, {} MB RAM)",
                created.name,
                created.api_level.as_deref().unwrap_or("?"),
                created.abi.as_deref().unwrap_or("?"),
                created.ram_mb.unwrap_or(0)
            ),
        );
        Ok(created)
    }

    pub fn android_avd_start(
        &self,
        name: &str,
        ram_mb: Option<u64>,
        no_window: bool,
        force_memory: bool,
    ) -> Result<AndroidRuntimeState, CoreError> {
        let sdk = self.android_sdk_details();
        let info = AvdManager::inspect_avd(name)?;

        // Cross-runtime safeguard: avoid running QEMU VM + Android Emulator simultaneously by default.
        let active_qemu: Vec<String> = self
            .vm_list()?
            .into_iter()
            .filter(|v| matches!(v.state.as_str(), "starting" | "running" | "booted" | "paused"))
            .map(|v| format!("{} ({})", v.name, v.id))
            .collect();
        if !active_qemu.is_empty() && !force_memory {
            return Err(CoreError::Config(format!(
                "Refusing simultaneous guest launch on 16 GB host: QEMU VM(s) active: {}. Stop them first or pass --force-memory.",
                active_qemu.join(", ")
            )));
        }

        // Memory safeguard before launching emulator.
        let hw = detect_host_hardware();
        let requested_ram = ram_mb.or(info.ram_mb).unwrap_or(2048);
        let est_total = requested_ram + 512;
        if hw.available_ram_mb <= est_total && !force_memory {
            return Err(CoreError::Config(format!(
                "Insufficient free host RAM for Android AVD '{name}': need ~{est_total} MB ({requested_ram} MB guest + 512 MB emulator overhead), only {} MB free. Close apps or pass --force-memory.",
                hw.available_ram_mb
            )));
        }

        let rt_path = self.android_runtime_path(name);
        let stdout_log = self.storage.logs_dir().join(format!("android-{name}-stdout.log"));
        let stderr_log = self.storage.logs_dir().join(format!("android-{name}-stderr.log"));

        let rt = AndroidEmulatorManager::start(
            &sdk,
            &EmulatorLaunchOptions {
                avd_name: name.to_string(),
                ram_mb: Some(requested_ram),
                gpu_mode: None,
                no_window,
                no_snapshot_load: false,
            },
            &rt_path,
            &stdout_log,
            &stderr_log,
        )?;
        let _ = self.vms.log_event(
            &format!("android-{name}"),
            "android.avd.start",
            &format!("Launched Android Emulator for AVD '{name}' (pid={:?}, ram={requested_ram} MB)", rt.pid),
        );
        Ok(rt)
    }

    pub fn android_avd_stop(&self, name: &str, force: bool) -> Result<AndroidRuntimeState, CoreError> {
        let sdk = self.android_sdk_details();
        let rt_path = self.android_runtime_path(name);
        let rt = AndroidEmulatorManager::stop(&sdk, name, &rt_path, force)?;
        let _ = self.vms.log_event(
            &format!("android-{name}"),
            "android.avd.stop",
            &format!("Stopped Android AVD '{name}' (force={force})"),
        );
        Ok(rt)
    }

    pub fn android_avd_delete(&self, name: &str, confirmed: bool) -> Result<(), CoreError> {
        let sdk = self.android_sdk_details();
        let rt_path = self.android_runtime_path(name);
        if let Ok(rt) = AndroidEmulatorManager::reconcile(&sdk, name, &rt_path) {
            if matches!(rt.state.as_str(), "starting" | "running" | "booted") {
                return Err(CoreError::Config(format!(
                    "Cannot delete running AVD '{name}'. Stop it first."
                )));
            }
        }
        AvdManager::delete_avd(&sdk, name, confirmed)?;
        let _ = self.vms.log_event(
            &format!("android-{name}"),
            "android.avd.delete",
            &format!("Deleted Android AVD '{name}'"),
        );
        Ok(())
    }

    pub fn android_adb_devices(&self) -> Result<Vec<AdbDevice>, CoreError> {
        Ok(self.android_adb().list_devices()?)
    }

    pub fn android_device_info(&self, serial: &str) -> Result<AndroidDeviceInfo, CoreError> {
        Ok(self.android_adb().device_info(serial)?)
    }

    pub fn android_list_packages(
        &self,
        serial: &str,
        third_party_only: bool,
    ) -> Result<Vec<String>, CoreError> {
        Ok(self.android_adb().list_packages(serial, third_party_only)?)
    }

    pub fn android_install_apk(&self, serial: &str, apk_path: &Path) -> Result<String, CoreError> {
        let res = self.android_adb().install_apk(serial, apk_path)?;
        let _ = self.vms.log_event(
            serial,
            "android.apk.install",
            &format!("Installed APK '{}' on {serial}", apk_path.display()),
        );
        Ok(res)
    }

    pub fn android_uninstall_package(
        &self,
        serial: &str,
        package: &str,
    ) -> Result<String, CoreError> {
        let res = self.android_adb().uninstall_package(serial, package)?;
        let _ = self.vms.log_event(
            serial,
            "android.apk.uninstall",
            &format!("Uninstalled '{package}' from {serial}"),
        );
        Ok(res)
    }

    pub fn android_launch_app(&self, serial: &str, package: &str) -> Result<String, CoreError> {
        Ok(self.android_adb().launch_app(serial, package)?)
    }

    pub fn android_force_stop(&self, serial: &str, package: &str) -> Result<(), CoreError> {
        Ok(self.android_adb().force_stop(serial, package)?)
    }

    pub fn android_logcat(
        &self,
        serial: &str,
        lines: usize,
        filter: Option<&str>,
    ) -> Result<Vec<String>, CoreError> {
        Ok(self.android_adb().read_logcat(serial, lines, filter)?)
    }

    pub fn android_clear_logcat(&self, serial: &str) -> Result<(), CoreError> {
        Ok(self.android_adb().clear_logcat(serial)?)
    }

    pub fn android_push_file(
        &self,
        serial: &str,
        local: &Path,
        remote: &str,
    ) -> Result<String, CoreError> {
        Ok(self.android_adb().push_file(serial, local, remote)?)
    }

    pub fn android_pull_file(
        &self,
        serial: &str,
        remote: &str,
        local: &Path,
    ) -> Result<String, CoreError> {
        Ok(self.android_adb().pull_file(serial, remote, local)?)
    }
}
