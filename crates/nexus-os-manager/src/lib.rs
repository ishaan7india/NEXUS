pub mod android;
pub mod nexus_os;

use nexus_api::{Architecture, ExecutionMode, ImplementationStatus, OsEntry, OsType, ToolPresence};
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone)]
pub struct AndroidSdkStatus {
    pub sdk_dir: Option<PathBuf>,
    pub adb_path: Option<PathBuf>,
    pub emulator_path: Option<PathBuf>,
    pub sdkmanager_path: Option<PathBuf>,
    pub avdmanager_path: Option<PathBuf>,
    pub installed_system_images: Vec<String>,
    pub avds: Vec<String>,
}

pub struct OsManager {
    configured_android_sdk: Option<String>,
}

impl OsManager {
    pub fn new(configured_android_sdk: Option<String>) -> Self {
        Self {
            configured_android_sdk,
        }
    }

    pub fn discover_android_sdk(&self) -> AndroidSdkStatus {
        let mut candidate_roots: Vec<PathBuf> = Vec::new();
        if let Some(dir) = self.configured_android_sdk.as_deref().filter(|s| !s.trim().is_empty()) {
            candidate_roots.push(PathBuf::from(dir));
        }
        for env_key in ["ANDROID_HOME", "ANDROID_SDK_ROOT"] {
            if let Some(val) = std::env::var_os(env_key) {
                candidate_roots.push(PathBuf::from(val));
            }
        }
        if let Some(local_app_data) = std::env::var_os("LOCALAPPDATA") {
            candidate_roots.push(PathBuf::from(local_app_data).join("Android").join("Sdk"));
        }

        let sdk_dir = candidate_roots.into_iter().find(|p| p.is_dir());
        let exe = if cfg!(windows) { ".exe" } else { "" };
        let bat = if cfg!(windows) { ".bat" } else { "" };

        let adb_path = sdk_dir
            .as_ref()
            .map(|r| r.join("platform-tools").join(format!("adb{exe}")))
            .filter(|p| p.is_file())
            .or_else(|| find_on_path(&format!("adb{exe}")));

        let emulator_path = sdk_dir
            .as_ref()
            .map(|r| r.join("emulator").join(format!("emulator{exe}")))
            .filter(|p| p.is_file())
            .or_else(|| find_on_path(&format!("emulator{exe}")));

        let sdkmanager_path = sdk_dir
            .as_ref()
            .and_then(|r| {
                let p = r.join("cmdline-tools").join("latest").join("bin").join(format!("sdkmanager{bat}"));
                p.is_file().then_some(p)
            })
            .or_else(|| find_on_path(&format!("sdkmanager{bat}")));

        let avdmanager_path = sdk_dir
            .as_ref()
            .and_then(|r| {
                let p = r.join("cmdline-tools").join("latest").join("bin").join(format!("avdmanager{bat}"));
                p.is_file().then_some(p)
            })
            .or_else(|| find_on_path(&format!("avdmanager{bat}")));

        let installed_system_images = sdk_dir
            .as_ref()
            .map(|r| scan_android_system_images(&r.join("system-images")))
            .unwrap_or_default();

        let avds = scan_android_avds();

        AndroidSdkStatus {
            sdk_dir,
            adb_path,
            emulator_path,
            sdkmanager_path,
            avdmanager_path,
            installed_system_images,
            avds,
        }
    }

    pub fn list_operating_systems(&self, qemu_installed: bool) -> Vec<OsEntry> {
        self.list_operating_systems_with_images_dir(qemu_installed, None)
    }

    pub fn list_operating_systems_with_images_dir(
        &self,
        qemu_installed: bool,
        images_dir: Option<&Path>,
    ) -> Vec<OsEntry> {
        let android = self.discover_android_sdk();
        let android_ready = android.sdk_dir.is_some()
            && android.adb_path.is_some()
            && android.emulator_path.is_some();
        let nexus_images = images_dir
            .map(|d| nexus_os::discover_nexus_os_images(d, false))
            .unwrap_or_default();
        let nexus_ready_images: Vec<&nexus_os::DiscoveredNexusOsImage> =
            nexus_images.iter().filter(|i| i.files_present && i.verified).collect();
        let nexus_available = qemu_installed && !nexus_ready_images.is_empty();
        let nexus_versions: Vec<String> = nexus_ready_images
            .iter()
            .map(|i| i.manifest.version.clone())
            .collect();
        let nexus_path = nexus_ready_images
            .last()
            .map(|i| i.image_dir.display().to_string());

        vec![
            OsEntry {
                os_type: OsType::Android,
                display_name: "Android".to_string(),
                execution_mode: ExecutionMode::OfficialEmulator,
                implementation_status: if android_ready {
                    ImplementationStatus::Implemented
                } else {
                    ImplementationStatus::Planned
                },
                genuine_os_execution: true,
                default_architecture: Architecture::X86_64,
                available_locally: android_ready,
                detected_path: android.sdk_dir.as_ref().map(|p| p.display().to_string()),
                installed_versions: android.installed_system_images,
                notes: if android_ready {
                    "Android SDK, Emulator, and ADB detected and wired through NEXUS Core.".to_string()
                } else {
                    "Android SDK / Emulator / ADB not detected. Run scripts/setup-android-sdk.ps1 (after approval) or install Android Studio.".to_string()
                },
            },
            OsEntry {
                os_type: OsType::NexusOs,
                display_name: "NEXUS OS".to_string(),
                execution_mode: ExecutionMode::NativeVirtualization,
                implementation_status: if nexus_available {
                    ImplementationStatus::Implemented
                } else {
                    ImplementationStatus::Planned
                },
                genuine_os_execution: true,
                default_architecture: Architecture::Arm64,
                available_locally: nexus_available,
                detected_path: nexus_path,
                installed_versions: nexus_versions,
                notes: if nexus_available {
                    format!(
                        "NEXUS OS manifest image(s) detected with QEMU ({}).",
                        nexus_ready_images
                            .last()
                            .map(|i| i.manifest.kernel_version.as_str())
                            .unwrap_or("arm64")
                    )
                } else if qemu_installed {
                    "QEMU detected. Export a NEXUS OS manifest image into images/nexus-os/<version>/.".to_string()
                } else {
                    "Independent ARM64 Linux-based mobile OS (Milestone 5). Requires QEMU and a built NEXUS OS image.".to_string()
                },
            },
            OsEntry {
                os_type: OsType::KaiOs,
                display_name: "KaiOS".to_string(),
                execution_mode: ExecutionMode::DevelopmentSimulator,
                implementation_status: ImplementationStatus::Implemented,
                genuine_os_execution: false,
                default_architecture: Architecture::X86_64,
                available_locally: true,
                detected_path: Some("NEXUS Studio (KaiOS Sim)".to_string()),
                installed_versions: vec!["simulator-1.0".to_string()],
                notes: "Built-in feature-phone development simulator (240x320/320x426, D-pad/T9, manifest.webapp validator). NOT genuine KaiOS/Gecko execution.".to_string(),
            },
            OsEntry {
                os_type: OsType::IosSimulator,
                display_name: "iOS Simulator".to_string(),
                execution_mode: ExecutionMode::UiSimulator,
                implementation_status: ImplementationStatus::Implemented,
                genuine_os_execution: false,
                default_architecture: Architecture::Arm64,
                available_locally: true,
                detected_path: Some("NEXUS Studio (iOS Sim)".to_string()),
                installed_versions: vec!["ui-sim-1.0".to_string()],
                notes: "Built-in Windows UI/navigation & responsive viewport simulator only — NOT genuine iOS execution (subject to Apple hardware/software licensing).".to_string(),
            },
        ]
    }

    pub fn detect_common_tools(&self) -> Vec<ToolPresence> {
        let android = self.discover_android_sdk();
        let exe = if cfg!(windows) { ".exe" } else { "" };
        let specs: Vec<(&str, Vec<&str>, Option<PathBuf>)> = vec![
            ("git", vec!["--version"], find_on_path(&format!("git{exe}"))),
            ("rustc", vec!["--version"], find_on_path(&format!("rustc{exe}"))),
            ("cargo", vec!["--version"], find_on_path(&format!("cargo{exe}"))),
            ("node", vec!["--version"], find_on_path(&format!("node{exe}"))),
            ("npm", vec!["--version"], find_on_path(if cfg!(windows) { "npm.cmd" } else { "npm" })),
            ("pnpm", vec!["--version"], find_on_path(if cfg!(windows) { "pnpm.cmd" } else { "pnpm" })),
            ("python", vec!["--version"], find_on_path(&format!("python{exe}"))),
            ("qemu-system-aarch64", vec!["--version"], find_on_path(&format!("qemu-system-aarch64{exe}"))),
            ("qemu-system-x86_64", vec!["--version"], find_on_path(&format!("qemu-system-x86_64{exe}"))),
            ("qemu-img", vec!["--version"], find_on_path(&format!("qemu-img{exe}"))),
            ("adb", vec!["version"], android.adb_path),
            ("emulator", vec!["-version"], android.emulator_path),
            ("sdkmanager", vec!["--version"], android.sdkmanager_path),
            ("java", vec!["-version"], find_on_path(&format!("java{exe}"))),
        ];

        specs
            .into_iter()
            .map(|(name, args, path)| {
                let version = path.as_deref().and_then(|p| probe_version(p, &args));
                ToolPresence {
                    name: name.to_string(),
                    found: path.is_some(),
                    path: path.map(|p| p.display().to_string()),
                    version,
                }
            })
            .collect()
    }
}

pub fn find_on_path(filename: &str) -> Option<PathBuf> {
    let path_var = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path_var) {
        let candidate = dir.join(filename);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

fn probe_version(bin: &Path, args: &[&str]) -> Option<String> {
    let out = Command::new(bin).args(args).output().ok()?;
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    let combined = if stdout.trim().is_empty() { stderr } else { stdout };
    combined.lines().next().map(|l| l.trim().to_string()).filter(|s| !s.is_empty())
}

fn scan_android_system_images(root: &Path) -> Vec<String> {
    let mut found = Vec::new();
    let Ok(apis) = std::fs::read_dir(root) else {
        return found;
    };
    for api in apis.flatten() {
        let api_name = api.file_name().to_string_lossy().to_string();
        if let Ok(tags) = std::fs::read_dir(api.path()) {
            for tag in tags.flatten() {
                let tag_name = tag.file_name().to_string_lossy().to_string();
                if let Ok(abis) = std::fs::read_dir(tag.path()) {
                    for abi in abis.flatten() {
                        let abi_name = abi.file_name().to_string_lossy().to_string();
                        found.push(format!("{api_name};{tag_name};{abi_name}"));
                    }
                }
            }
        }
    }
    found.sort();
    found
}

fn scan_android_avds() -> Vec<String> {
    let home = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME"));
    let Some(home) = home else { return Vec::new() };
    let avd_dir = PathBuf::from(home).join(".android").join("avd");
    let Ok(entries) = std::fs::read_dir(avd_dir) else {
        return Vec::new();
    };
    let mut names: Vec<String> = entries
        .flatten()
        .filter_map(|e| {
            let p = e.path();
            if p.extension().and_then(|s| s.to_str()) == Some("ini") {
                p.file_stem().map(|s| s.to_string_lossy().to_string())
            } else {
                None
            }
        })
        .collect();
    names.sort();
    names
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn os_catalog_is_honest_about_simulation() {
        let mgr = OsManager::new(None);
        let list = mgr.list_operating_systems(false);
        assert_eq!(list.len(), 4);

        let ios = list.iter().find(|o| o.os_type == OsType::IosSimulator).unwrap();
        assert!(!ios.genuine_os_execution);
        assert_eq!(ios.execution_mode, ExecutionMode::UiSimulator);

        let kai = list.iter().find(|o| o.os_type == OsType::KaiOs).unwrap();
        assert!(!kai.genuine_os_execution);
        assert_eq!(kai.execution_mode, ExecutionMode::DevelopmentSimulator);

        let android = list.iter().find(|o| o.os_type == OsType::Android).unwrap();
        assert!(android.genuine_os_execution);
    }
}
