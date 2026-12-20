use crate::android::AndroidError;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdbDevice {
    pub serial: String,
    pub state: String,
    pub product: Option<String>,
    pub model: Option<String>,
    pub device: Option<String>,
    pub transport_id: Option<String>,
    pub is_emulator: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatteryInfo {
    pub level: Option<u32>,
    pub status: Option<String>,
    pub powered: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AndroidDeviceInfo {
    pub serial: String,
    pub model: Option<String>,
    pub manufacturer: Option<String>,
    pub android_version: Option<String>,
    pub api_level: Option<String>,
    pub abi: Option<String>,
    pub screen_size: Option<String>,
    pub screen_density: Option<String>,
    pub boot_completed: bool,
    pub battery: BatteryInfo,
}

pub struct AdbManager {
    adb_path: Option<PathBuf>,
}

impl AdbManager {
    pub fn new(adb_path: Option<PathBuf>) -> Self {
        Self { adb_path }
    }

    pub fn is_available(&self) -> bool {
        self.adb_path.as_ref().is_some_and(|p| p.is_file())
    }

    fn require_adb(&self) -> Result<&Path, AndroidError> {
        self.adb_path
            .as_deref()
            .filter(|p| p.is_file())
            .ok_or_else(|| AndroidError::ToolMissing("adb".to_string()))
    }

    fn run(&self, args: &[&str]) -> Result<String, AndroidError> {
        let bin = self.require_adb()?;
        let out = Command::new(bin).args(args).output()?;
        if !out.status.success() {
            let stderr = String::from_utf8_lossy(&out.stderr);
            let stdout = String::from_utf8_lossy(&out.stdout);
            return Err(AndroidError::CommandFailed {
                program: "adb".to_string(),
                exit_code: out.status.code(),
                detail: format!("{} {}", stderr.trim(), stdout.trim())
                    .trim()
                    .to_string(),
            });
        }
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    }

    pub fn list_devices(&self) -> Result<Vec<AdbDevice>, AndroidError> {
        let out = self.run(&["devices", "-l"])?;
        Ok(parse_adb_devices(&out))
    }

    pub fn get_prop(&self, serial: &str, prop: &str) -> Result<String, AndroidError> {
        validate_serial(serial)?;
        if !prop
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
        {
            return Err(AndroidError::Validation(format!("invalid property '{prop}'")));
        }
        let out = self.run(&["-s", serial, "shell", "getprop", prop])?;
        Ok(out.trim().to_string())
    }

    pub fn is_boot_completed(&self, serial: &str) -> bool {
        self.get_prop(serial, "sys.boot_completed")
            .map(|v| v == "1")
            .unwrap_or(false)
    }

    pub fn emu_avd_name(&self, serial: &str) -> Option<String> {
        if validate_serial(serial).is_err() {
            return None;
        }
        let out = self.run(&["-s", serial, "emu", "avd", "name"]).ok()?;
        out.lines()
            .map(str::trim)
            .find(|l| !l.is_empty() && *l != "OK")
            .map(ToString::to_string)
    }

    pub fn emu_kill(&self, serial: &str) -> Result<(), AndroidError> {
        validate_serial(serial)?;
        let _ = self.run(&["-s", serial, "emu", "kill"])?;
        Ok(())
    }

    pub fn device_info(&self, serial: &str) -> Result<AndroidDeviceInfo, AndroidError> {
        validate_serial(serial)?;
        let non_empty = |s: Result<String, AndroidError>| {
            s.ok().map(|v| v.trim().to_string()).filter(|v| !v.is_empty())
        };
        let screen_size = self
            .run(&["-s", serial, "shell", "wm", "size"])
            .ok()
            .and_then(|s| s.lines().last().map(|l| l.trim().to_string()));
        let screen_density = self
            .run(&["-s", serial, "shell", "wm", "density"])
            .ok()
            .and_then(|s| s.lines().last().map(|l| l.trim().to_string()));
        let battery = self
            .run(&["-s", serial, "shell", "dumpsys", "battery"])
            .map(|s| parse_battery_dumpsys(&s))
            .unwrap_or(BatteryInfo {
                level: None,
                status: None,
                powered: None,
            });
        let boot_completed = self.is_boot_completed(serial);

        Ok(AndroidDeviceInfo {
            serial: serial.to_string(),
            model: non_empty(self.get_prop(serial, "ro.product.model")),
            manufacturer: non_empty(self.get_prop(serial, "ro.product.manufacturer")),
            android_version: non_empty(self.get_prop(serial, "ro.build.version.release")),
            api_level: non_empty(self.get_prop(serial, "ro.build.version.sdk")),
            abi: non_empty(self.get_prop(serial, "ro.product.cpu.abi")),
            screen_size,
            screen_density,
            boot_completed,
            battery,
        })
    }

    pub fn list_packages(&self, serial: &str, third_party_only: bool) -> Result<Vec<String>, AndroidError> {
        validate_serial(serial)?;
        let out = if third_party_only {
            self.run(&["-s", serial, "shell", "pm", "list", "packages", "-3"])?
        } else {
            self.run(&["-s", serial, "shell", "pm", "list", "packages"])?
        };
        Ok(parse_pm_list_packages(&out))
    }

    pub fn install_apk(&self, serial: &str, apk_path: &Path) -> Result<String, AndroidError> {
        validate_serial(serial)?;
        validate_apk_path(apk_path)?;
        let apk_str = apk_path.display().to_string();
        self.run(&["-s", serial, "install", "-r", &apk_str])
    }

    pub fn uninstall_package(&self, serial: &str, package: &str) -> Result<String, AndroidError> {
        validate_serial(serial)?;
        validate_package_name(package)?;
        self.run(&["-s", serial, "uninstall", package])
    }

    pub fn launch_app(&self, serial: &str, package: &str) -> Result<String, AndroidError> {
        validate_serial(serial)?;
        validate_package_name(package)?;
        self.run(&[
            "-s",
            serial,
            "shell",
            "monkey",
            "-p",
            package,
            "-c",
            "android.intent.category.LAUNCHER",
            "1",
        ])
    }

    pub fn force_stop(&self, serial: &str, package: &str) -> Result<(), AndroidError> {
        validate_serial(serial)?;
        validate_package_name(package)?;
        let _ = self.run(&["-s", serial, "shell", "am", "force-stop", package])?;
        Ok(())
    }

    pub fn read_logcat(
        &self,
        serial: &str,
        lines: usize,
        filter: Option<&str>,
    ) -> Result<Vec<String>, AndroidError> {
        validate_serial(serial)?;
        let count = lines.clamp(1, 2000).to_string();
        let raw = self.run(&["-s", serial, "logcat", "-d", "-t", &count])?;
        let needle = filter.map(|s| s.trim().to_ascii_lowercase()).filter(|s| !s.is_empty());
        Ok(raw
            .lines()
            .filter(|l| match &needle {
                Some(n) => l.to_ascii_lowercase().contains(n),
                None => true,
            })
            .map(ToString::to_string)
            .collect())
    }

    pub fn clear_logcat(&self, serial: &str) -> Result<(), AndroidError> {
        validate_serial(serial)?;
        let _ = self.run(&["-s", serial, "logcat", "-c"])?;
        Ok(())
    }

    pub fn push_file(&self, serial: &str, local: &Path, remote: &str) -> Result<String, AndroidError> {
        validate_serial(serial)?;
        if !local.is_file() {
            return Err(AndroidError::Validation(format!(
                "local file '{}' does not exist",
                local.display()
            )));
        }
        validate_remote_path(remote)?;
        let local_str = local.display().to_string();
        self.run(&["-s", serial, "push", &local_str, remote])
    }

    pub fn pull_file(&self, serial: &str, remote: &str, local: &Path) -> Result<String, AndroidError> {
        validate_serial(serial)?;
        validate_remote_path(remote)?;
        let local_str = local.display().to_string();
        self.run(&["-s", serial, "pull", remote, &local_str])
    }

    pub fn list_shared_storage(&self, serial: &str, subpath: Option<&str>) -> Result<Vec<String>, AndroidError> {
        validate_serial(serial)?;
        let target = match subpath.map(str::trim).filter(|s| !s.is_empty()) {
            Some(p) => {
                validate_remote_path(p)?;
                p
            }
            None => "/sdcard",
        };
        let out = self.run(&["-s", serial, "shell", "ls", "-1", target])?;
        Ok(out
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .map(ToString::to_string)
            .collect())
    }
}

pub fn parse_adb_devices(output: &str) -> Vec<AdbDevice> {
    let mut devices = Vec::new();
    for line in output.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty()
            || trimmed.starts_with("List of devices")
            || trimmed.starts_with('*')
        {
            continue;
        }
        let mut parts = trimmed.split_whitespace();
        let Some(serial) = parts.next() else { continue };
        let Some(state) = parts.next() else { continue };
        let mut product = None;
        let mut model = None;
        let mut device = None;
        let mut transport_id = None;
        for token in parts {
            if let Some((k, v)) = token.split_once(':') {
                match k {
                    "product" => product = Some(v.to_string()),
                    "model" => model = Some(v.to_string()),
                    "device" => device = Some(v.to_string()),
                    "transport_id" => transport_id = Some(v.to_string()),
                    _ => {}
                }
            }
        }
        devices.push(AdbDevice {
            is_emulator: serial.starts_with("emulator-"),
            serial: serial.to_string(),
            state: state.to_string(),
            product,
            model,
            device,
            transport_id,
        });
    }
    devices
}

pub fn parse_pm_list_packages(output: &str) -> Vec<String> {
    let mut pkgs: Vec<String> = output
        .lines()
        .filter_map(|l| l.trim().strip_prefix("package:").map(|p| p.trim().to_string()))
        .filter(|p| !p.is_empty())
        .collect();
    pkgs.sort();
    pkgs
}

pub fn parse_battery_dumpsys(output: &str) -> BatteryInfo {
    let mut level = None;
    let mut status = None;
    let mut powered = None;
    for line in output.lines() {
        let t = line.trim();
        if let Some(v) = t.strip_prefix("level:") {
            level = v.trim().parse::<u32>().ok();
        } else if let Some(v) = t.strip_prefix("status:") {
            status = Some(v.trim().to_string());
        } else if let Some(v) = t.strip_prefix("AC powered:") {
            if v.trim() == "true" {
                powered = Some("AC".to_string());
            }
        } else if let Some(v) = t.strip_prefix("USB powered:") {
            if v.trim() == "true" && powered.is_none() {
                powered = Some("USB".to_string());
            }
        }
    }
    BatteryInfo {
        level,
        status,
        powered,
    }
}

pub fn validate_serial(serial: &str) -> Result<(), AndroidError> {
    let t = serial.trim();
    if t.is_empty()
        || !t
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | ':'))
    {
        return Err(AndroidError::Validation(format!("invalid ADB serial '{serial}'")));
    }
    Ok(())
}

pub fn validate_package_name(pkg: &str) -> Result<(), AndroidError> {
    let t = pkg.trim();
    let parts: Vec<&str> = t.split('.').collect();
    if parts.len() < 2
        || parts.iter().any(|p| {
            p.is_empty()
                || !p.chars().next().is_some_and(|c| c.is_ascii_alphabetic())
                || !p.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        })
    {
        return Err(AndroidError::Validation(format!(
            "invalid Android package name '{pkg}'"
        )));
    }
    Ok(())
}

pub fn validate_apk_path(path: &Path) -> Result<(), AndroidError> {
    if !path.is_file() {
        return Err(AndroidError::Validation(format!(
            "APK file '{}' does not exist",
            path.display()
        )));
    }
    let is_apk = path
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("apk"));
    if !is_apk {
        return Err(AndroidError::Validation(format!(
            "expected a .apk file, got '{}'",
            path.display()
        )));
    }
    Ok(())
}

pub fn validate_remote_path(remote: &str) -> Result<(), AndroidError> {
    let t = remote.trim();
    if !t.starts_with('/') || t.contains('\0') || t.contains("..") {
        return Err(AndroidError::Validation(format!(
            "invalid remote Android path '{remote}'"
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_adb_devices_list() {
        let raw = "List of devices attached\nemulator-5554\tdevice product:sdk_gphone64_x86_64 model:sdk_gphone64_x86_64 device:emu64xa transport_id:1\n";
        let list = parse_adb_devices(raw);
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].serial, "emulator-5554");
        assert!(list[0].is_emulator);
        assert_eq!(list[0].state, "device");
        assert_eq!(list[0].model.as_deref(), Some("sdk_gphone64_x86_64"));
    }

    #[test]
    fn parses_pm_packages_and_battery() {
        let pkgs = parse_pm_list_packages("package:org.example.app\npackage:com.android.demo\n");
        assert_eq!(pkgs, vec!["com.android.demo", "org.example.app"]);

        let bat = parse_battery_dumpsys("  AC powered: false\n  USB powered: true\n  status: 2\n  level: 85\n");
        assert_eq!(bat.level, Some(85));
        assert_eq!(bat.powered.as_deref(), Some("USB"));
    }

    #[test]
    fn validates_package_names_and_apk_paths() {
        assert!(validate_package_name("com.example.nexus").is_ok());
        assert!(validate_package_name("bad;rm -rf /").is_err());
        assert!(validate_package_name("singleword").is_err());

        let tmp = tempfile::tempdir().unwrap();
        let fake_txt = tmp.path().join("notes.txt");
        std::fs::write(&fake_txt, "hi").unwrap();
        assert!(validate_apk_path(&fake_txt).is_err());

        let fake_apk = tmp.path().join("app.apk");
        std::fs::write(&fake_apk, b"PK").unwrap();
        assert!(validate_apk_path(&fake_apk).is_ok());

        assert!(validate_remote_path("/sdcard/Download/test.txt").is_ok());
        assert!(validate_remote_path("../escape").is_err());
    }
}
