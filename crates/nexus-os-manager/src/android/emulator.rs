use crate::android::{validate_avd_name, AdbManager, AndroidError, AndroidSdkDetails};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fs::OpenOptions;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmulatorLaunchOptions {
    pub avd_name: String,
    pub ram_mb: Option<u64>,
    pub gpu_mode: Option<String>,
    pub no_window: bool,
    pub no_snapshot_load: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AndroidRuntimeState {
    pub avd_name: String,
    pub pid: Option<u32>,
    pub serial: Option<String>,
    pub state: String,
    pub started_at: Option<DateTime<Utc>>,
    pub stopped_at: Option<DateTime<Utc>>,
    pub stdout_log_path: Option<String>,
    pub stderr_log_path: Option<String>,
    pub last_error: Option<String>,
}

impl AndroidRuntimeState {
    pub fn load(path: &Path) -> Result<Option<Self>, AndroidError> {
        if !path.is_file() {
            return Ok(None);
        }
        let raw = std::fs::read_to_string(path)?;
        serde_json::from_str(&raw)
            .map(Some)
            .map_err(|e| AndroidError::Validation(format!("corrupt android runtime state: {e}")))
    }

    pub fn save(&self, path: &Path) -> Result<(), AndroidError> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| AndroidError::Validation(format!("serialize runtime state: {e}")))?;
        std::fs::write(path, json)?;
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmulatorHostMetrics {
    pub pid: u32,
    pub cpu_percent: f32,
    pub memory_used_mb: u64,
    pub uptime_seconds: u64,
}

pub struct AndroidEmulatorManager;

impl AndroidEmulatorManager {
    pub fn find_running_serial(adb: &AdbManager, avd_name: &str) -> Option<String> {
        let devices = adb.list_devices().ok()?;
        for d in devices {
            if d.is_emulator {
                if let Some(name) = adb.emu_avd_name(&d.serial) {
                    if name == avd_name {
                        return Some(d.serial);
                    }
                }
            }
        }
        None
    }

    pub fn start(
        sdk: &AndroidSdkDetails,
        opts: &EmulatorLaunchOptions,
        runtime_path: &Path,
        stdout_log: &Path,
        stderr_log: &Path,
    ) -> Result<AndroidRuntimeState, AndroidError> {
        validate_avd_name(&opts.avd_name)?;
        let emulator_bin = sdk
            .emulator_path
            .as_deref()
            .map(PathBuf::from)
            .filter(|p| p.is_file())
            .ok_or_else(|| AndroidError::ToolMissing("emulator".to_string()))?;

        let adb = AdbManager::new(sdk.adb_path.as_ref().map(PathBuf::from));
        if let Some(serial) = Self::find_running_serial(&adb, &opts.avd_name) {
            return Err(AndroidError::AvdAlreadyRunning(
                opts.avd_name.clone(),
                None,
                Some(serial),
            ));
        }
        if let Ok(Some(existing)) = AndroidRuntimeState::load(runtime_path) {
            if let Some(pid) = existing.pid {
                if is_pid_alive(pid) {
                    return Err(AndroidError::AvdAlreadyRunning(
                        opts.avd_name.clone(),
                        Some(pid),
                        existing.serial,
                    ));
                }
            }
        }

        let args = build_emulator_args(opts)?;
        for p in [stdout_log, stderr_log] {
            if let Some(parent) = p.parent() {
                std::fs::create_dir_all(parent)?;
            }
        }
        let out_file = OpenOptions::new().create(true).write(true).truncate(true).open(stdout_log)?;
        let err_file = OpenOptions::new().create(true).write(true).truncate(true).open(stderr_log)?;

        let mut cmd = Command::new(&emulator_bin);
        cmd.args(&args)
            .stdin(Stdio::null())
            .stdout(Stdio::from(out_file))
            .stderr(Stdio::from(err_file));
        if let Some(dir) = &sdk.sdk_dir {
            cmd.env("ANDROID_HOME", dir).env("ANDROID_SDK_ROOT", dir);
        }
        #[cfg(windows)]
        cmd.creation_flags(CREATE_NEW_PROCESS_GROUP);

        let child = cmd.spawn().map_err(|e| AndroidError::CommandFailed {
            program: "emulator".to_string(),
            exit_code: None,
            detail: e.to_string(),
        })?;
        let pid = child.id();

        let state = AndroidRuntimeState {
            avd_name: opts.avd_name.clone(),
            pid: Some(pid),
            serial: None,
            state: "starting".to_string(),
            started_at: Some(Utc::now()),
            stopped_at: None,
            stdout_log_path: Some(stdout_log.display().to_string()),
            stderr_log_path: Some(stderr_log.display().to_string()),
            last_error: None,
        };
        state.save(runtime_path)?;
        Ok(state)
    }

    pub fn reconcile(
        sdk: &AndroidSdkDetails,
        avd_name: &str,
        runtime_path: &Path,
    ) -> Result<AndroidRuntimeState, AndroidError> {
        let adb = AdbManager::new(sdk.adb_path.as_ref().map(PathBuf::from));
        let mut rt = AndroidRuntimeState::load(runtime_path)?.unwrap_or(AndroidRuntimeState {
            avd_name: avd_name.to_string(),
            pid: None,
            serial: None,
            state: "stopped".to_string(),
            started_at: None,
            stopped_at: None,
            stdout_log_path: None,
            stderr_log_path: None,
            last_error: None,
        });

        let running_serial = Self::find_running_serial(&adb, avd_name);
        let pid_alive = rt.pid.is_some_and(is_pid_alive);

        if let Some(serial) = running_serial {
            rt.serial = Some(serial.clone());
            if adb.is_boot_completed(&serial) {
                rt.state = "booted".to_string();
            } else {
                rt.state = "running".to_string();
            }
        } else if pid_alive {
            rt.state = "starting".to_string();
        } else if matches!(rt.state.as_str(), "starting" | "running" | "booted" | "stopping") {
            let stderr_tail = rt
                .stderr_log_path
                .as_deref()
                .and_then(|p| std::fs::read_to_string(p).ok())
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty());
            if stderr_tail.is_some() && rt.serial.is_none() {
                rt.state = "failed".to_string();
                rt.last_error = stderr_tail;
            } else {
                rt.state = "stopped".to_string();
            }
            rt.pid = None;
            rt.serial = None;
            rt.stopped_at = Some(Utc::now());
        }

        rt.save(runtime_path)?;
        Ok(rt)
    }

    pub fn stop(
        sdk: &AndroidSdkDetails,
        avd_name: &str,
        runtime_path: &Path,
        force: bool,
    ) -> Result<AndroidRuntimeState, AndroidError> {
        let adb = AdbManager::new(sdk.adb_path.as_ref().map(PathBuf::from));
        let mut rt = Self::reconcile(sdk, avd_name, runtime_path)?;
        if !force {
            if let Some(serial) = &rt.serial {
                let _ = adb.emu_kill(serial);
            }
        }
        if let Some(pid) = rt.pid {
            if force || is_pid_alive(pid) {
                std::thread::sleep(std::time::Duration::from_millis(if force { 0 } else { 2500 }));
                if is_pid_alive(pid) {
                    force_kill_pid(pid)?;
                }
            }
        }
        rt.pid = None;
        rt.serial = None;
        rt.state = "stopped".to_string();
        rt.stopped_at = Some(Utc::now());
        rt.save(runtime_path)?;
        Ok(rt)
    }
}

pub fn build_emulator_args(opts: &EmulatorLaunchOptions) -> Result<Vec<String>, AndroidError> {
    validate_avd_name(&opts.avd_name)?;
    let mut args = vec!["-avd".to_string(), opts.avd_name.clone()];
    if let Some(ram) = opts.ram_mb {
        if !(512..=8192).contains(&ram) {
            return Err(AndroidError::Validation(format!(
                "emulator ram_mb must be between 512 and 8192, got {ram}"
            )));
        }
        args.push("-memory".to_string());
        args.push(ram.to_string());
    }
    if let Some(gpu) = opts.gpu_mode.as_deref().filter(|s| !s.trim().is_empty()) {
        args.push("-gpu".to_string());
        args.push(gpu.to_string());
    } else {
        args.push("-gpu".to_string());
        args.push("auto".to_string());
    }
    if opts.no_window {
        args.push("-no-window".to_string());
    }
    if opts.no_snapshot_load {
        args.push("-no-snapshot-load".to_string());
    }
    args.push("-no-boot-anim".to_string());
    Ok(args)
}

pub fn is_pid_alive(pid: u32) -> bool {
    let mut sys = System::new();
    let target = Pid::from_u32(pid);
    sys.refresh_processes_specifics(
        ProcessesToUpdate::Some(&[target]),
        true,
        ProcessRefreshKind::new(),
    );
    sys.process(target).is_some()
}

pub fn query_emulator_host_metrics(
    pid: u32,
    started_at: Option<DateTime<Utc>>,
) -> Option<EmulatorHostMetrics> {
    let mut sys = System::new();
    let target = Pid::from_u32(pid);
    sys.refresh_processes_specifics(
        ProcessesToUpdate::Some(&[target]),
        true,
        ProcessRefreshKind::new().with_cpu().with_memory(),
    );
    let p = sys.process(target)?;
    let uptime_seconds = started_at
        .map(|s| (Utc::now() - s).num_seconds().max(0) as u64)
        .unwrap_or_else(|| p.run_time());
    Some(EmulatorHostMetrics {
        pid,
        cpu_percent: p.cpu_usage(),
        memory_used_mb: p.memory() / (1024 * 1024),
        uptime_seconds,
    })
}

fn force_kill_pid(pid: u32) -> Result<(), AndroidError> {
    #[cfg(windows)]
    {
        let _ = Command::new("taskkill")
            .args(["/PID", &pid.to_string(), "/T", "/F"])
            .output()?;
    }
    #[cfg(not(windows))]
    {
        let _ = Command::new("kill")
            .args(["-9", &pid.to_string()])
            .output()?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_safe_emulator_args() {
        let args = build_emulator_args(&EmulatorLaunchOptions {
            avd_name: "Nexus_API35".to_string(),
            ram_mb: Some(2048),
            gpu_mode: None,
            no_window: false,
            no_snapshot_load: true,
        })
        .unwrap();
        assert_eq!(args[0], "-avd");
        assert_eq!(args[1], "Nexus_API35");
        assert!(args.contains(&"2048".to_string()));
        assert!(args.contains(&"-no-snapshot-load".to_string()));
    }
}
