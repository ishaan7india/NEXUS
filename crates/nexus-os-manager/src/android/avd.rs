use crate::android::{AndroidError, AndroidSdkDetails};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AvdInfo {
    pub name: String,
    pub path: String,
    pub api_level: Option<String>,
    pub abi: Option<String>,
    pub tag: Option<String>,
    pub system_image_rel: Option<String>,
    pub device_name: Option<String>,
    pub ram_mb: Option<u64>,
    pub disk_size: Option<String>,
    pub screen_width: Option<u32>,
    pub screen_height: Option<u32>,
    pub screen_density: Option<u32>,
    pub gpu_mode: Option<String>,
    pub orientation: Option<String>,
    pub camera_front: Option<String>,
    pub camera_back: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AvdConfigOptions {
    pub name: String,
    pub system_image_package: String,
    pub device_profile: Option<String>,
    pub ram_mb: Option<u64>,
    pub disk_gb: Option<u32>,
    pub screen_width: Option<u32>,
    pub screen_height: Option<u32>,
    pub screen_density: Option<u32>,
}

pub struct AvdManager;

impl AvdManager {
    pub fn avd_home() -> Option<PathBuf> {
        if let Some(v) = std::env::var_os("ANDROID_AVD_HOME") {
            return Some(PathBuf::from(v));
        }
        let home = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME"))?;
        Some(PathBuf::from(home).join(".android").join("avd"))
    }

    pub fn list_avds() -> Vec<AvdInfo> {
        let Some(root) = Self::avd_home() else {
            return Vec::new();
        };
        list_avds_in_dir(&root)
    }

    pub fn inspect_avd(name: &str) -> Result<AvdInfo, AndroidError> {
        validate_avd_name(name)?;
        Self::list_avds()
            .into_iter()
            .find(|a| a.name == name)
            .ok_or_else(|| AndroidError::AvdNotFound(name.to_string()))
    }

    pub fn create_avd(
        sdk: &AndroidSdkDetails,
        opts: &AvdConfigOptions,
    ) -> Result<AvdInfo, AndroidError> {
        validate_avd_name(&opts.name)?;
        if !sdk.installed {
            return Err(AndroidError::SdkNotInstalled);
        }
        let avdmanager = sdk
            .avdmanager_path
            .as_deref()
            .map(PathBuf::from)
            .filter(|p| p.is_file())
            .ok_or_else(|| AndroidError::ToolMissing("avdmanager".to_string()))?;
        if sdk.java_path.is_none() {
            return Err(AndroidError::JavaMissing);
        }
        if !sdk
            .installed_system_images
            .iter()
            .any(|img| img.package_id == opts.system_image_package)
        {
            return Err(AndroidError::Validation(format!(
                "system image '{}' is not installed locally",
                opts.system_image_package
            )));
        }
        if Self::list_avds().iter().any(|a| a.name == opts.name) {
            return Err(AndroidError::AvdAlreadyExists(opts.name.clone()));
        }

        let mut args = vec![
            "create".to_string(),
            "avd".to_string(),
            "-n".to_string(),
            opts.name.clone(),
            "-k".to_string(),
            opts.system_image_package.clone(),
        ];
        if let Some(dev) = opts.device_profile.as_deref().filter(|s| !s.trim().is_empty()) {
            args.push("-d".to_string());
            args.push(dev.to_string());
        }

        let mut child = run_batch_command(&avdmanager, &args, sdk.sdk_dir.as_deref())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        if let Some(mut stdin) = child.stdin.take() {
            // Answer "Do you wish to create a custom hardware profile? [no]"
            let _ = stdin.write_all(b"no\n");
        }
        let out = child.wait_with_output()?;
        if !out.status.success() {
            return Err(AndroidError::CommandFailed {
                program: "avdmanager".to_string(),
                exit_code: out.status.code(),
                detail: format!(
                    "{}{}",
                    String::from_utf8_lossy(&out.stdout).trim(),
                    String::from_utf8_lossy(&out.stderr).trim()
                ),
            });
        }

        // Apply conservative RAM / disk / display settings into config.ini if requested.
        let avd_info = Self::inspect_avd(&opts.name)?;
        let cfg_path = PathBuf::from(&avd_info.path).join("config.ini");
        if cfg_path.is_file() {
            let mut updates: Vec<(&str, String)> = Vec::new();
            if let Some(ram) = opts.ram_mb {
                if !(512..=8192).contains(&ram) {
                    return Err(AndroidError::Validation(format!(
                        "AVD ram_mb must be between 512 and 8192, got {ram}"
                    )));
                }
                updates.push(("hw.ramSize", ram.to_string()));
            }
            if let Some(disk_gb) = opts.disk_gb {
                if !(1..=64).contains(&disk_gb) {
                    return Err(AndroidError::Validation(format!(
                        "AVD disk_gb must be between 1 and 64, got {disk_gb}"
                    )));
                }
                updates.push(("disk.dataPartition.size", format!("{disk_gb}G")));
            }
            if let Some(w) = opts.screen_width {
                updates.push(("hw.lcd.width", w.to_string()));
            }
            if let Some(h) = opts.screen_height {
                updates.push(("hw.lcd.height", h.to_string()));
            }
            if let Some(d) = opts.screen_density {
                updates.push(("hw.lcd.density", d.to_string()));
            }
            if !updates.is_empty() {
                let raw = std::fs::read_to_string(&cfg_path)?;
                let refs: Vec<(&str, &str)> = updates
                    .iter()
                    .map(|(k, v)| (*k, v.as_str()))
                    .collect();
                let updated = update_ini_keys(&raw, &refs);
                std::fs::write(&cfg_path, updated)?;
            }
        }

        Self::inspect_avd(&opts.name)
    }

    pub fn delete_avd(
        sdk: &AndroidSdkDetails,
        name: &str,
        confirmed: bool,
    ) -> Result<(), AndroidError> {
        validate_avd_name(name)?;
        if !confirmed {
            return Err(AndroidError::DeletionNotConfirmed(name.to_string()));
        }
        let avdmanager = sdk
            .avdmanager_path
            .as_deref()
            .map(PathBuf::from)
            .filter(|p| p.is_file())
            .ok_or_else(|| AndroidError::ToolMissing("avdmanager".to_string()))?;
        let out = run_batch_command(
            &avdmanager,
            &["delete".to_string(), "avd".to_string(), "-n".to_string(), name.to_string()],
            sdk.sdk_dir.as_deref(),
        )
        .output()?;
        if !out.status.success() {
            return Err(AndroidError::CommandFailed {
                program: "avdmanager".to_string(),
                exit_code: out.status.code(),
                detail: String::from_utf8_lossy(&out.stderr).trim().to_string(),
            });
        }
        Ok(())
    }
}

pub fn list_avd_names() -> Vec<String> {
    AvdManager::list_avds().into_iter().map(|a| a.name).collect()
}

pub fn list_avds_in_dir(avd_root: &Path) -> Vec<AvdInfo> {
    let Ok(entries) = std::fs::read_dir(avd_root) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for entry in entries.flatten() {
        let ini_path = entry.path();
        if ini_path.extension().and_then(|s| s.to_str()) != Some("ini") {
            continue;
        }
        let Some(name) = ini_path.file_stem().map(|s| s.to_string_lossy().to_string()) else {
            continue;
        };
        let ini_content = std::fs::read_to_string(&ini_path).unwrap_or_default();
        let ini_map = parse_avd_config_ini(&ini_content);
        let avd_dir = ini_map
            .get("path")
            .map(PathBuf::from)
            .unwrap_or_else(|| avd_root.join(format!("{name}.avd")));
        let cfg_content = std::fs::read_to_string(avd_dir.join("config.ini")).unwrap_or_default();
        let cfg = parse_avd_config_ini(&cfg_content);

        let sysdir = cfg.get("image.sysdir.1").cloned();
        let api_level = sysdir.as_deref().and_then(extract_api_from_sysdir).or_else(|| {
            ini_map
                .get("target")
                .and_then(|t| t.strip_prefix("android-"))
                .map(ToString::to_string)
        });

        out.push(AvdInfo {
            name,
            path: avd_dir.display().to_string(),
            api_level,
            abi: cfg.get("abi.type").cloned(),
            tag: cfg.get("tag.id").cloned(),
            system_image_rel: sysdir,
            device_name: cfg.get("hw.device.name").cloned(),
            ram_mb: cfg.get("hw.ramSize").and_then(|v| v.parse::<u64>().ok()),
            disk_size: cfg.get("disk.dataPartition.size").cloned(),
            screen_width: cfg.get("hw.lcd.width").and_then(|v| v.parse::<u32>().ok()),
            screen_height: cfg.get("hw.lcd.height").and_then(|v| v.parse::<u32>().ok()),
            screen_density: cfg.get("hw.lcd.density").and_then(|v| v.parse::<u32>().ok()),
            gpu_mode: cfg.get("hw.gpu.mode").cloned(),
            orientation: cfg.get("hw.initialOrientation").cloned(),
            camera_front: cfg.get("hw.camera.front").cloned(),
            camera_back: cfg.get("hw.camera.back").cloned(),
        });
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

pub fn validate_avd_name(name: &str) -> Result<(), AndroidError> {
    let trimmed = name.trim();
    if trimmed.is_empty() || trimmed.len() > 64 {
        return Err(AndroidError::Validation(
            "AVD name must be between 1 and 64 characters".to_string(),
        ));
    }
    if !trimmed
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
    {
        return Err(AndroidError::Validation(
            "AVD name may only contain letters, digits, '.', '_', and '-'".to_string(),
        ));
    }
    Ok(())
}

pub fn parse_avd_config_ini(content: &str) -> HashMap<String, String> {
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

pub fn update_ini_keys(content: &str, updates: &[(&str, &str)]) -> String {
    let mut seen = vec![false; updates.len()];
    let mut lines: Vec<String> = content
        .lines()
        .map(|line| {
            let trimmed = line.trim();
            if let Some((k, _)) = trimmed.split_once('=') {
                let key = k.trim();
                for (idx, (uk, uv)) in updates.iter().enumerate() {
                    if key == *uk {
                        seen[idx] = true;
                        return format!("{uk}={uv}");
                    }
                }
            }
            line.to_string()
        })
        .collect();
    for (idx, (uk, uv)) in updates.iter().enumerate() {
        if !seen[idx] {
            lines.push(format!("{uk}={uv}"));
        }
    }
    let mut out = lines.join("\n");
    out.push('\n');
    out
}

fn extract_api_from_sysdir(sysdir: &str) -> Option<String> {
    for seg in sysdir.split(['/', '\\']) {
        if let Some(api) = seg.strip_prefix("android-") {
            return Some(api.to_string());
        }
    }
    None
}

fn run_batch_command(bat_path: &Path, args: &[String], sdk_dir: Option<&str>) -> Command {
    #[cfg(windows)]
    let mut cmd = {
        let mut c = Command::new("cmd.exe");
        c.arg("/C").arg(bat_path).args(args);
        c
    };
    #[cfg(not(windows))]
    let mut cmd = {
        let mut c = Command::new(bat_path);
        c.args(args);
        c
    };
    if let Some(dir) = sdk_dir {
        cmd.env("ANDROID_HOME", dir).env("ANDROID_SDK_ROOT", dir);
    }
    cmd
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_avd_names() {
        assert!(validate_avd_name("NEXUS_Android_35").is_ok());
        assert!(validate_avd_name("bad name with spaces").is_err());
        assert!(validate_avd_name("../escape").is_err());
        assert!(validate_avd_name("").is_err());
    }

    #[test]
    fn parses_avd_directory_and_updates_ini_keys() {
        let tmp = tempfile::tempdir().unwrap();
        let avd_dir = tmp.path().join("Nexus35.avd");
        std::fs::create_dir_all(&avd_dir).unwrap();
        std::fs::write(
            tmp.path().join("Nexus35.ini"),
            format!("path={}\ntarget=android-35\n", avd_dir.display()),
        )
        .unwrap();
        std::fs::write(
            avd_dir.join("config.ini"),
            "abi.type=x86_64\nhw.ramSize=2048\nhw.lcd.width=1080\nhw.lcd.height=2400\nhw.lcd.density=420\ndisk.dataPartition.size=6G\nimage.sysdir.1=system-images\\android-35\\default\\x86_64\\\n",
        )
        .unwrap();

        let avds = list_avds_in_dir(tmp.path());
        assert_eq!(avds.len(), 1);
        assert_eq!(avds[0].name, "Nexus35");
        assert_eq!(avds[0].api_level.as_deref(), Some("35"));
        assert_eq!(avds[0].abi.as_deref(), Some("x86_64"));
        assert_eq!(avds[0].ram_mb, Some(2048));
        assert_eq!(avds[0].screen_width, Some(1080));

        let updated = update_ini_keys("hw.ramSize=1536\nfoo=bar\n", &[("hw.ramSize", "2048"), ("disk.dataPartition.size", "6G")]);
        assert!(updated.contains("hw.ramSize=2048"));
        assert!(updated.contains("disk.dataPartition.size=6G"));
        assert!(updated.contains("foo=bar"));
    }
}
