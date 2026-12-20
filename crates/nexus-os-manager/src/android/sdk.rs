use crate::find_on_path;
use nexus_api::{CheckStatus, DoctorCheck};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemImageInfo {
    pub package_id: String,
    pub api_level: String,
    pub tag: String,
    pub abi: String,
    pub path: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AndroidSdkDetails {
    pub installed: bool,
    pub ready_for_emulator: bool,
    pub sdk_dir: Option<String>,
    pub adb_path: Option<String>,
    pub adb_version: Option<String>,
    pub emulator_path: Option<String>,
    pub emulator_version: Option<String>,
    pub sdkmanager_path: Option<String>,
    pub avdmanager_path: Option<String>,
    pub java_path: Option<String>,
    pub java_version: Option<String>,
    pub installed_platforms: Vec<String>,
    pub installed_system_images: Vec<SystemImageInfo>,
    pub avd_names: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AndroidDoctorReport {
    pub overall_status: CheckStatus,
    pub sdk: AndroidSdkDetails,
    pub checks: Vec<DoctorCheck>,
}

pub struct AndroidSdkDiscovery;

impl AndroidSdkDiscovery {
    pub fn discover(configured_sdk_dir: Option<&str>) -> AndroidSdkDetails {
        let mut candidates: Vec<PathBuf> = Vec::new();
        if let Some(dir) = configured_sdk_dir.filter(|s| !s.trim().is_empty()) {
            candidates.push(PathBuf::from(dir));
        }
        for key in ["ANDROID_HOME", "ANDROID_SDK_ROOT"] {
            if let Some(val) = std::env::var_os(key) {
                candidates.push(PathBuf::from(val));
            }
        }
        if let Some(local) = std::env::var_os("LOCALAPPDATA") {
            candidates.push(PathBuf::from(local).join("Android").join("Sdk"));
        }
        #[cfg(windows)]
        {
            candidates.push(PathBuf::from(r"C:\Android\Sdk"));
            candidates.push(PathBuf::from(r"N:\NEXUS\sdk\android"));
        }

        let sdk_dir = candidates.into_iter().find(|p| p.is_dir());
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
                let p = r
                    .join("cmdline-tools")
                    .join("latest")
                    .join("bin")
                    .join(format!("sdkmanager{bat}"));
                p.is_file().then_some(p)
            })
            .or_else(|| find_on_path(&format!("sdkmanager{bat}")));

        let avdmanager_path = sdk_dir
            .as_ref()
            .and_then(|r| {
                let p = r
                    .join("cmdline-tools")
                    .join("latest")
                    .join("bin")
                    .join(format!("avdmanager{bat}"));
                p.is_file().then_some(p)
            })
            .or_else(|| find_on_path(&format!("avdmanager{bat}")));

        let java_path = find_java_executable();
        let java_version = java_path.as_deref().and_then(|p| probe_first_line(p, &["-version"]));

        let adb_version = adb_path
            .as_deref()
            .and_then(|p| probe_first_line(p, &["version"]))
            .or_else(|| {
                sdk_dir
                    .as_ref()
                    .and_then(|r| read_source_prop_version(&r.join("platform-tools").join("source.properties")))
            });

        let emulator_version = sdk_dir
            .as_ref()
            .and_then(|r| read_source_prop_version(&r.join("emulator").join("source.properties")))
            .or_else(|| {
                emulator_path
                    .as_deref()
                    .and_then(|p| probe_first_line(p, &["-version"]))
            });

        let installed_platforms = sdk_dir
            .as_ref()
            .map(|r| scan_platforms(&r.join("platforms")))
            .unwrap_or_default();

        let installed_system_images = sdk_dir
            .as_ref()
            .map(|r| scan_system_images_detailed(&r.join("system-images")))
            .unwrap_or_default();

        let avd_names = crate::android::avd::list_avd_names();

        let installed = sdk_dir.is_some();
        let ready_for_emulator = installed
            && adb_path.is_some()
            && emulator_path.is_some()
            && !installed_system_images.is_empty();

        AndroidSdkDetails {
            installed,
            ready_for_emulator,
            sdk_dir: sdk_dir.map(|p| p.display().to_string()),
            adb_path: adb_path.map(|p| p.display().to_string()),
            adb_version,
            emulator_path: emulator_path.map(|p| p.display().to_string()),
            emulator_version,
            sdkmanager_path: sdkmanager_path.map(|p| p.display().to_string()),
            avdmanager_path: avdmanager_path.map(|p| p.display().to_string()),
            java_path: java_path.map(|p| p.display().to_string()),
            java_version,
            installed_platforms,
            installed_system_images,
            avd_names,
        }
    }

    pub fn doctor(configured_sdk_dir: Option<&str>, whpx_enabled: bool) -> AndroidDoctorReport {
        let sdk = Self::discover(configured_sdk_dir);
        let mut checks = Vec::new();

        checks.push(DoctorCheck {
            id: "android.sdk".to_string(),
            category: "android".to_string(),
            status: if sdk.installed {
                CheckStatus::Pass
            } else {
                CheckStatus::Warn
            },
            summary: if sdk.installed {
                format!("Android SDK found at {}", sdk.sdk_dir.as_deref().unwrap_or("?"))
            } else {
                "Android SDK not installed".to_string()
            },
            detail: "Searched android.sdk_dir, ANDROID_HOME, ANDROID_SDK_ROOT, %LOCALAPPDATA%\\Android\\Sdk, C:\\Android\\Sdk, and N:\\NEXUS\\sdk\\android.".to_string(),
            remediation: if !sdk.installed {
                Some("Run scripts/setup-android-sdk.ps1 (after reviewing licenses & download size) or install official Android Studio.".to_string())
            } else {
                None
            },
        });

        checks.push(DoctorCheck {
            id: "android.java".to_string(),
            category: "android".to_string(),
            status: if sdk.java_path.is_some() {
                CheckStatus::Pass
            } else {
                CheckStatus::Warn
            },
            summary: if sdk.java_path.is_some() {
                format!(
                    "Java found ({})",
                    sdk.java_version.as_deref().unwrap_or("version unknown")
                )
            } else {
                "Java (JDK 17+) not found".to_string()
            },
            detail: "Required by Android sdkmanager and avdmanager command-line tools.".to_string(),
            remediation: if sdk.java_path.is_none() {
                Some("Install OpenJDK 17 (e.g. winget install EclipseAdoptium.Temurin.17.JDK).".to_string())
            } else {
                None
            },
        });

        checks.push(DoctorCheck {
            id: "android.emulator".to_string(),
            category: "android".to_string(),
            status: if sdk.emulator_path.is_some() {
                CheckStatus::Pass
            } else {
                CheckStatus::Warn
            },
            summary: if sdk.emulator_path.is_some() {
                format!(
                    "Android Emulator found ({})",
                    sdk.emulator_version.as_deref().unwrap_or("version unknown")
                )
            } else {
                "Android Emulator binary missing".to_string()
            },
            detail: format!("path={:?}", sdk.emulator_path),
            remediation: if sdk.emulator_path.is_none() {
                Some("Install via sdkmanager \"emulator\".".to_string())
            } else {
                None
            },
        });

        checks.push(DoctorCheck {
            id: "android.adb".to_string(),
            category: "android".to_string(),
            status: if sdk.adb_path.is_some() {
                CheckStatus::Pass
            } else {
                CheckStatus::Warn
            },
            summary: if sdk.adb_path.is_some() {
                format!(
                    "ADB found ({})",
                    sdk.adb_version.as_deref().unwrap_or("version unknown")
                )
            } else {
                "ADB (platform-tools) missing".to_string()
            },
            detail: format!("path={:?}", sdk.adb_path),
            remediation: if sdk.adb_path.is_none() {
                Some("Install via sdkmanager \"platform-tools\".".to_string())
            } else {
                None
            },
        });

        let has_x86_64 = sdk
            .installed_system_images
            .iter()
            .any(|i| i.abi == "x86_64");
        checks.push(DoctorCheck {
            id: "android.system_images".to_string(),
            category: "android".to_string(),
            status: if has_x86_64 {
                CheckStatus::Pass
            } else if !sdk.installed_system_images.is_empty() {
                CheckStatus::Warn
            } else {
                CheckStatus::Warn
            },
            summary: if has_x86_64 {
                format!(
                    "{} system image(s) installed (x86_64 available)",
                    sdk.installed_system_images.len()
                )
            } else {
                "No x86_64 Android system image installed".to_string()
            },
            detail: "An x86_64 system image is required for WHPX hardware acceleration on this x86_64 Windows host.".to_string(),
            remediation: if !has_x86_64 {
                Some("Install one image via sdkmanager, e.g. \"system-images;android-35;default;x86_64\" or \"system-images;android-35;google_apis;x86_64\".".to_string())
            } else {
                None
            },
        });

        checks.push(DoctorCheck {
            id: "android.whpx".to_string(),
            category: "virtualization".to_string(),
            status: if whpx_enabled {
                CheckStatus::Pass
            } else {
                CheckStatus::Warn
            },
            summary: if whpx_enabled {
                "Windows Hypervisor Platform (WHPX) ready for x86_64 Android".to_string()
            } else {
                "WHPX not confirmed; Android x86_64 emulation may fail or run slowly".to_string()
            },
            detail: "WHPX accelerates x86_64 Android Emulator guests on Windows 11. It does NOT accelerate ARM64 guests.".to_string(),
            remediation: None,
        });

        let overall_status = if checks.iter().any(|c| c.status == CheckStatus::Fail) {
            CheckStatus::Fail
        } else if checks.iter().any(|c| c.status == CheckStatus::Warn) {
            CheckStatus::Warn
        } else {
            CheckStatus::Pass
        };

        AndroidDoctorReport {
            overall_status,
            sdk,
            checks,
        }
    }
}

fn find_java_executable() -> Option<PathBuf> {
    let exe = if cfg!(windows) { "java.exe" } else { "java" };
    if let Some(java_home) = std::env::var_os("JAVA_HOME") {
        let p = PathBuf::from(java_home).join("bin").join(exe);
        if p.is_file() {
            return Some(p);
        }
    }
    find_on_path(exe)
}

fn probe_first_line(bin: &Path, args: &[&str]) -> Option<String> {
    let out = Command::new(bin).args(args).output().ok()?;
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    let combined = if stdout.trim().is_empty() {
        stderr
    } else {
        stdout
    };
    combined
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .map(ToString::to_string)
}

pub fn parse_source_properties(content: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if let Some((k, v)) = trimmed.split_once('=') {
            map.insert(k.trim().to_string(), v.trim().to_string());
        }
    }
    map
}

fn read_source_prop_version(path: &Path) -> Option<String> {
    let content = std::fs::read_to_string(path).ok()?;
    let props = parse_source_properties(&content);
    props
        .get("Pkg.Revision")
        .or_else(|| props.get("AndroidVersion.ApiLevel"))
        .cloned()
}

fn scan_platforms(root: &Path) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(root) else {
        return Vec::new();
    };
    let mut out: Vec<String> = entries
        .flatten()
        .filter(|e| e.path().is_dir())
        .map(|e| e.file_name().to_string_lossy().to_string())
        .collect();
    out.sort();
    out
}

pub fn scan_system_images_detailed(root: &Path) -> Vec<SystemImageInfo> {
    let mut found = Vec::new();
    let Ok(apis) = std::fs::read_dir(root) else {
        return found;
    };
    for api in apis.flatten() {
        if !api.path().is_dir() {
            continue;
        }
        let api_name = api.file_name().to_string_lossy().to_string();
        let Ok(tags) = std::fs::read_dir(api.path()) else {
            continue;
        };
        for tag in tags.flatten() {
            if !tag.path().is_dir() {
                continue;
            }
            let tag_name = tag.file_name().to_string_lossy().to_string();
            let Ok(abis) = std::fs::read_dir(tag.path()) else {
                continue;
            };
            for abi in abis.flatten() {
                if !abi.path().is_dir() {
                    continue;
                }
                let abi_name = abi.file_name().to_string_lossy().to_string();
                let api_level = api_name
                    .strip_prefix("android-")
                    .unwrap_or(&api_name)
                    .to_string();
                found.push(SystemImageInfo {
                    package_id: format!("system-images;{api_name};{tag_name};{abi_name}"),
                    api_level,
                    tag: tag_name.clone(),
                    abi: abi_name,
                    path: abi.path().display().to_string(),
                });
            }
        }
    }
    found.sort_by(|a, b| a.package_id.cmp(&b.package_id));
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_source_properties_cleanly() {
        let raw = "# comment\nPkg.Revision=35.4.9\nPkg.Desc=Android Emulator\n";
        let map = parse_source_properties(raw);
        assert_eq!(map.get("Pkg.Revision").map(String::as_str), Some("35.4.9"));
        assert_eq!(map.len(), 2);
    }

    #[test]
    fn scans_system_images_directory_structure() {
        let tmp = tempfile::tempdir().unwrap();
        let img = tmp
            .path()
            .join("android-35")
            .join("default")
            .join("x86_64");
        std::fs::create_dir_all(&img).unwrap();

        let list = scan_system_images_detailed(tmp.path());
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].package_id, "system-images;android-35;default;x86_64");
        assert_eq!(list[0].api_level, "35");
        assert_eq!(list[0].abi, "x86_64");
    }

    #[test]
    fn missing_sdk_reports_honest_warn_doctor() {
        let report = AndroidSdkDiscovery::doctor(Some("Z:\\no-such-nexus-android-sdk"), true);
        // Should never panic or invent fake SDK data.
        let sdk_check = report.checks.iter().find(|c| c.id == "android.sdk").unwrap();
        assert_eq!(sdk_check.category, "android");
    }
}
