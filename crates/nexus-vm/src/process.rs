use crate::config::{VmError, VmMetrics, VmState};
use crate::console::{detect_boot_evidence, latest_run_slice, read_log_all_lossy};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fs::OpenOptions;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;

/// Exact classification of how a VM last stopped (never fakes forced termination as graceful).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShutdownKind {
    Graceful,
    Forced,
    Crashed,
    HostTerminated,
}

/// Persistent runtime metadata written atomically to `<vm_dir>/runtime.json` so CLI invocations
/// (`start`, `status`, `logs`, `stop`) and Studio share genuine live state.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VmRuntimeState {
    pub vm_id: String,
    pub pid: Option<u32>,
    pub program: String,
    pub state: VmState,
    pub qmp_port: Option<u16>,
    #[serde(default)]
    pub serial_port: Option<u16>,
    pub serial_log_path: Option<PathBuf>,
    pub stderr_log_path: Option<PathBuf>,
    pub started_at: Option<DateTime<Utc>>,
    pub stopped_at: Option<DateTime<Utc>>,
    pub boot_detected_at: Option<DateTime<Utc>>,
    pub boot_evidence: Option<String>,
    pub last_exit_code: Option<i32>,
    pub last_error: Option<String>,
    pub shutdown_graceful: Option<bool>,
    #[serde(default)]
    pub shutdown_kind: Option<ShutdownKind>,
}

impl VmRuntimeState {
    pub fn load(path: &Path) -> Result<Option<Self>, VmError> {
        if !path.is_file() {
            return Ok(None);
        }
        let raw = std::fs::read_to_string(path)?;
        let parsed = serde_json::from_str(&raw)
            .map_err(|e| VmError::Process(format!("corrupt runtime state '{}': {e}", path.display())))?;
        Ok(Some(parsed))
    }

    pub fn save(&self, path: &Path) -> Result<(), VmError> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| VmError::Process(format!("failed to serialize runtime state: {e}")))?;
        // Atomic write via temp file + rename so crashes never leave truncated JSON.
        let tmp_path = path.with_extension("json.tmp");
        std::fs::write(&tmp_path, json)?;
        if let Err(e) = std::fs::rename(&tmp_path, path) {
            let _ = std::fs::remove_file(&tmp_path);
            return Err(VmError::Io(e));
        }
        Ok(())
    }
}

/// Picks an unused ephemeral localhost TCP port for QMP control.
pub fn allocate_local_qmp_port() -> Result<u16, VmError> {
    let listener = TcpListener::bind(("127.0.0.1", 0))?;
    Ok(listener.local_addr()?.port())
}

/// Spawns a detached supervised process using a safe argument array (no shell).
pub fn spawn_detached_process(
    program: &Path,
    args: &[String],
    stdout_log: &Path,
    stderr_log: &Path,
) -> Result<u32, VmError> {
    if !program.is_file() {
        return Err(VmError::Process(format!(
            "executable '{}' not found",
            program.display()
        )));
    }
    for p in [stdout_log, stderr_log] {
        if let Some(parent) = p.parent() {
            std::fs::create_dir_all(parent)?;
        }
    }

    let stdout_file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(stdout_log)?;
    let stderr_file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(stderr_log)?;

    let mut cmd = Command::new(program);
    cmd.args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::from(stdout_file))
        .stderr(Stdio::from(stderr_file));

    #[cfg(windows)]
    cmd.creation_flags(CREATE_NEW_PROCESS_GROUP);

    let child = cmd.spawn().map_err(|e| {
        VmError::Process(format!("failed to spawn '{}': {e}", program.display()))
    })?;
    Ok(child.id())
}

/// Queries live OS process status and host-side CPU/RAM metrics.
pub fn query_host_process_metrics(vm_id: &str, pid: u32, started_at: Option<DateTime<Utc>>) -> Option<VmMetrics> {
    let mut sys = System::new();
    let target = Pid::from_u32(pid);
    sys.refresh_processes_specifics(
        ProcessesToUpdate::Some(&[target]),
        true,
        ProcessRefreshKind::new().with_cpu().with_memory(),
    );
    let proc_info = sys.process(target)?;
    let uptime_seconds = started_at
        .map(|s| (Utc::now() - s).num_seconds().max(0) as u64)
        .unwrap_or_else(|| proc_info.run_time());
    Some(VmMetrics {
        id: vm_id.to_string(),
        cpu_percent: proc_info.cpu_usage(),
        memory_used_mb: proc_info.memory() / (1024 * 1024),
        uptime_seconds,
    })
}

pub fn is_process_alive(pid: u32) -> bool {
    let mut sys = System::new();
    let target = Pid::from_u32(pid);
    sys.refresh_processes_specifics(
        ProcessesToUpdate::Some(&[target]),
        true,
        ProcessRefreshKind::new(),
    );
    sys.process(target).is_some()
}

/// Reconciles stored runtime state against actual OS PID liveness and serial boot evidence.
pub fn reconcile_runtime(runtime: &mut VmRuntimeState, boot_markers: &[String]) {
    let alive = runtime.pid.is_some_and(is_process_alive);

    if let Some(serial_path) = &runtime.serial_log_path {
        if runtime.boot_evidence.is_none() {
            if let Ok(content) = read_log_all_lossy(serial_path) {
                if let Some(ev) = detect_boot_evidence(latest_run_slice(&content), boot_markers) {
                    runtime.boot_evidence = Some(ev.matched_line);
                    runtime.boot_detected_at = Some(Utc::now());
                }
            }
        }
    }

    if alive {
        if runtime.boot_evidence.is_some() {
            if runtime.state != VmState::Paused && runtime.state != VmState::Stopping {
                runtime.state = VmState::Booted;
            }
        } else if matches!(runtime.state, VmState::Created | VmState::Starting) {
            runtime.state = VmState::Running;
        }
    } else if runtime.state.is_active() {
        // Process exited without us marking it Stopped cleanly.
        let stderr_tail = runtime
            .stderr_log_path
            .as_deref()
            .and_then(|p| read_log_all_lossy(p).ok())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());

        if runtime.state == VmState::Stopping {
            runtime.state = VmState::Stopped;
            runtime.stopped_at = Some(Utc::now());
        } else if runtime.boot_evidence.is_none() && stderr_tail.is_some() {
            runtime.state = VmState::Failed;
            runtime.stopped_at = Some(Utc::now());
            runtime.shutdown_graceful = Some(false);
            runtime.shutdown_kind = Some(ShutdownKind::Crashed);
            runtime.last_error = stderr_tail
                .map(|s| s.lines().rev().take(3).collect::<Vec<_>>().into_iter().rev().collect::<Vec<_>>().join(" | "));
        } else if runtime.boot_evidence.is_none() {
            runtime.state = VmState::Stopped;
            runtime.stopped_at = Some(Utc::now());
            runtime.shutdown_graceful = Some(false);
            runtime.shutdown_kind = Some(ShutdownKind::HostTerminated);
        } else {
            runtime.state = VmState::Stopped;
            runtime.stopped_at = Some(Utc::now());
            if runtime.shutdown_kind.is_none() {
                runtime.shutdown_graceful = Some(false);
                runtime.shutdown_kind = Some(ShutdownKind::HostTerminated);
            }
        }
        runtime.pid = None;
    }
}

/// Sends a QMP command sequence (`qmp_capabilities` then `command`) over localhost TCP.
pub fn send_qmp_command(port: u16, command: &str) -> Result<(), VmError> {
    let addr = format!("127.0.0.1:{port}");
    let mut stream = TcpStream::connect_timeout(
        &addr.parse().map_err(|e| VmError::Process(format!("bad QMP addr: {e}")))?,
        Duration::from_millis(800),
    )
    .map_err(|e| VmError::Process(format!("failed to connect QMP at {addr}: {e}")))?;

    let _ = stream.set_read_timeout(Some(Duration::from_millis(1200)));
    let _ = stream.set_write_timeout(Some(Duration::from_millis(1200)));

    let mut reader = BufReader::new(stream.try_clone()?);
    let mut greeting = String::new();
    let _ = reader.read_line(&mut greeting);

    stream.write_all(b"{\"execute\":\"qmp_capabilities\"}\r\n")?;
    stream.flush()?;
    let mut cap_reply = String::new();
    let _ = reader.read_line(&mut cap_reply);

    let payload = format!("{{\"execute\":\"{command}\"}}\r\n");
    stream.write_all(payload.as_bytes())?;
    stream.flush()?;
    let mut cmd_reply = String::new();
    let _ = reader.read_line(&mut cmd_reply);
    if cmd_reply.contains("\"error\"") {
        return Err(VmError::Process(format!(
            "QMP command '{command}' failed: {}",
            cmd_reply.trim()
        )));
    }
    Ok(())
}

/// Pauses a running/booted VM via QMP `stop`.
pub fn pause_runtime_process(runtime: &mut VmRuntimeState) -> Result<(), VmError> {
    let Some(pid) = runtime.pid.filter(|p| is_process_alive(*p)) else {
        return Err(VmError::Process("VM is not running".to_string()));
    };
    let port = runtime
        .qmp_port
        .ok_or_else(|| VmError::Process(format!("VM PID {pid} has no QMP control port")))?;
    send_qmp_command(port, "stop")?;
    runtime.state = VmState::Paused;
    Ok(())
}

/// Resumes a paused VM via QMP `cont`.
pub fn resume_runtime_process(runtime: &mut VmRuntimeState) -> Result<(), VmError> {
    let Some(pid) = runtime.pid.filter(|p| is_process_alive(*p)) else {
        return Err(VmError::Process("VM is not running".to_string()));
    };
    let port = runtime
        .qmp_port
        .ok_or_else(|| VmError::Process(format!("VM PID {pid} has no QMP control port")))?;
    send_qmp_command(port, "cont")?;
    runtime.state = if runtime.boot_evidence.is_some() {
        VmState::Booted
    } else {
        VmState::Running
    };
    Ok(())
}

/// Stops a VM gracefully via QMP (`system_powerdown`), falling back to QMP `quit` then forced kill.
/// Returns `true` ONLY when `system_powerdown` completed clean guest shutdown before timeout
/// (never marks QMP `quit` fallback as graceful guest shutdown).
pub fn stop_runtime_process(
    runtime: &mut VmRuntimeState,
    force: bool,
    graceful_timeout: Duration,
) -> Result<bool, VmError> {
    let Some(pid) = runtime.pid else {
        runtime.state = VmState::Stopped;
        runtime.stopped_at = Some(Utc::now());
        return Ok(true);
    };

    if !is_process_alive(pid) {
        runtime.pid = None;
        runtime.state = VmState::Stopped;
        runtime.stopped_at = Some(Utc::now());
        return Ok(true);
    }

    runtime.state = VmState::Stopping;
    let mut graceful = false;

    if !force {
        if let Some(port) = runtime.qmp_port {
            if send_qmp_command(port, "system_powerdown").is_ok()
                && wait_for_exit(pid, graceful_timeout)
            {
                graceful = true;
            } else {
                // QMP `quit` terminates QEMU without guaranteeing guest rcK / fs unmount.
                let _ = send_qmp_command(port, "quit");
                let _ = wait_for_exit(pid, Duration::from_secs(3));
            }
        }
    }

    if !graceful && is_process_alive(pid) {
        force_kill_pid(pid)?;
        let _ = wait_for_exit(pid, Duration::from_secs(5));
    }

    runtime.pid = None;
    runtime.state = VmState::Stopped;
    runtime.stopped_at = Some(Utc::now());
    runtime.shutdown_graceful = Some(graceful);
    runtime.shutdown_kind = Some(if graceful {
        ShutdownKind::Graceful
    } else {
        ShutdownKind::Forced
    });
    Ok(graceful)
}

fn wait_for_exit(pid: u32, timeout: Duration) -> bool {
    let deadline = Instant::now() + timeout;
    while Instant::now() < deadline {
        if !is_process_alive(pid) {
            return true;
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    !is_process_alive(pid)
}

fn force_kill_pid(pid: u32) -> Result<(), VmError> {
    #[cfg(windows)]
    {
        let out = Command::new("taskkill")
            .args(["/PID", &pid.to_string(), "/T", "/F"])
            .output()
            .map_err(|e| VmError::Process(format!("taskkill failed: {e}")))?;
        if !out.status.success() && is_process_alive(pid) {
            let stderr = String::from_utf8_lossy(&out.stderr);
            return Err(VmError::Process(format!(
                "failed to terminate PID {pid}: {}",
                stderr.trim()
            )));
        }
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let out = Command::new("kill")
            .args(["-9", &pid.to_string()])
            .output()
            .map_err(|e| VmError::Process(format!("kill failed: {e}")))?;
        if !out.status.success() && is_process_alive(pid) {
            return Err(VmError::Process(format!("failed to terminate PID {pid}")));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runtime_state_roundtrips_and_fails_cleanly_on_missing_exe() {
        let tmp = tempfile::tempdir().unwrap();
        let err = spawn_detached_process(
            Path::new("Z:\\no-such-emulator-nexus.exe"),
            &[],
            &tmp.path().join("out.log"),
            &tmp.path().join("err.log"),
        );
        assert!(err.is_err());

        let state_path = tmp.path().join("runtime.json");
        let rt = VmRuntimeState {
            vm_id: "vm-test".to_string(),
            pid: Some(12345),
            program: "qemu-system-aarch64".to_string(),
            state: VmState::Running,
            qmp_port: Some(4444),
            serial_port: None,
            serial_log_path: None,
            stderr_log_path: None,
            started_at: Some(Utc::now()),
            stopped_at: None,
            boot_detected_at: None,
            boot_evidence: None,
            last_exit_code: None,
            last_error: None,
            shutdown_graceful: None,
            shutdown_kind: None,
        };
        rt.save(&state_path).unwrap();
        let loaded = VmRuntimeState::load(&state_path).unwrap().unwrap();
        assert_eq!(loaded.vm_id, "vm-test");
        assert_eq!(loaded.qmp_port, Some(4444));
    }

    #[test]
    fn spawns_and_stops_real_mock_process_and_detects_boot_marker() {
        let tmp = tempfile::tempdir().unwrap();
        let stdout_log = tmp.path().join("serial.log");
        let stderr_log = tmp.path().join("stderr.log");

        #[cfg(windows)]
        let (prog, args) = (
            PathBuf::from(r"C:\Windows\System32\cmd.exe"),
            vec![
                "/C".to_string(),
                "echo Welcome to Alpine Linux && ping -n 20 127.0.0.1 > nul".to_string(),
            ],
        );
        #[cfg(not(windows))]
        let (prog, args) = (
            PathBuf::from("/bin/sh"),
            vec!["-c".to_string(), "echo 'Welcome to Alpine Linux'; sleep 20".to_string()],
        );

        let pid = spawn_detached_process(&prog, &args, &stdout_log, &stderr_log).unwrap();
        std::thread::sleep(Duration::from_millis(400));

        let mut rt = VmRuntimeState {
            vm_id: "vm-mock".to_string(),
            pid: Some(pid),
            program: prog.display().to_string(),
            state: VmState::Starting,
            qmp_port: None,
            serial_port: None,
            serial_log_path: Some(stdout_log),
            stderr_log_path: Some(stderr_log),
            started_at: Some(Utc::now()),
            stopped_at: None,
            boot_detected_at: None,
            boot_evidence: None,
            last_exit_code: None,
            last_error: None,
            shutdown_graceful: None,
            shutdown_kind: None,
        };

        let markers = vec!["Welcome to Alpine".to_string()];
        reconcile_runtime(&mut rt, &markers);
        assert_eq!(rt.state, VmState::Booted);
        assert!(rt.boot_evidence.is_some());

        let metrics = query_host_process_metrics("vm-mock", pid, rt.started_at);
        assert!(metrics.is_some());

        let graceful = stop_runtime_process(&mut rt, true, Duration::from_secs(1)).unwrap();
        assert!(!graceful);
        assert_eq!(rt.state, VmState::Stopped);
        assert!(!is_process_alive(pid));
    }

    #[test]
    fn reconcile_marks_crashed_process_with_stderr_as_failed() {
        let tmp = tempfile::tempdir().unwrap();
        let stderr_log = tmp.path().join("stderr.log");
        std::fs::write(&stderr_log, "qemu-system-aarch64: kernel not found\n").unwrap();

        let mut rt = VmRuntimeState {
            vm_id: "vm-crash".to_string(),
            pid: Some(999_999_999),
            program: "qemu-system-aarch64".to_string(),
            state: VmState::Starting,
            qmp_port: None,
            serial_port: None,
            serial_log_path: None,
            stderr_log_path: Some(stderr_log),
            started_at: Some(Utc::now()),
            stopped_at: None,
            boot_detected_at: None,
            boot_evidence: None,
            last_exit_code: None,
            last_error: None,
            shutdown_graceful: None,
            shutdown_kind: None,
        };

        reconcile_runtime(&mut rt, &[]);
        assert_eq!(rt.state, VmState::Failed);
        assert!(rt.last_error.unwrap().contains("kernel not found"));
    }
}
