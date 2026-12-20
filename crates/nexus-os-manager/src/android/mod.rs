pub mod adb;
pub mod avd;
pub mod emulator;
pub mod sdk;

pub use adb::{
    parse_adb_devices, parse_battery_dumpsys, parse_pm_list_packages, validate_apk_path,
    validate_package_name, validate_remote_path, AdbDevice, AdbManager, AndroidDeviceInfo,
    BatteryInfo,
};
pub use avd::{
    parse_avd_config_ini, update_ini_keys, validate_avd_name, AvdConfigOptions, AvdInfo, AvdManager,
};
pub use emulator::{
    build_emulator_args, is_pid_alive, query_emulator_host_metrics, AndroidEmulatorManager,
    AndroidRuntimeState, EmulatorHostMetrics, EmulatorLaunchOptions,
};
pub use sdk::{
    parse_source_properties, scan_system_images_detailed, AndroidDoctorReport,
    AndroidSdkDetails, AndroidSdkDiscovery, SystemImageInfo,
};

use thiserror::Error;

#[derive(Debug, Error)]
pub enum AndroidError {
    #[error("Android SDK is not installed or not configured. Set ANDROID_HOME or android.sdk_dir in configurations/nexus.local.toml.")]
    SdkNotInstalled,

    #[error("required Android tool '{0}' was not found")]
    ToolMissing(String),

    #[error("Java runtime (JDK 17+) was not found; required for sdkmanager and avdmanager")]
    JavaMissing,

    #[error("AVD '{0}' not found")]
    AvdNotFound(String),

    #[error("AVD '{0}' already exists; refusing to overwrite")]
    AvdAlreadyExists(String),

    #[error("AVD '{0}' is already running (pid={1:?}, serial={2:?})")]
    AvdAlreadyRunning(String, Option<u32>, Option<String>),

    #[error("invalid input: {0}")]
    Validation(String),

    #[error("deletion refused for AVD '{0}': explicit confirmation required")]
    DeletionNotConfirmed(String),

    #[error("command '{program}' failed (exit {exit_code:?}): {detail}")]
    CommandFailed {
        program: String,
        exit_code: Option<i32>,
        detail: String,
    },

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}
