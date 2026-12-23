use crate::{CoreError, NexusCore};
use chrono::Utc;
use nexus_api::{AccelerationType, Architecture};
use nexus_device::{CreateVmRecordRequest, VmRecord, VmStateUpdate};
use nexus_hardware::detect_host_hardware;
use nexus_storage::StorageError;
use nexus_vm::{
    allocate_local_qmp_port, assess_vm_memory, build_qemu_args, clear_log,
    default_boot_markers, effective_acceleration, export_log, pause_runtime_process,
    query_host_process_metrics, read_log_tail, reconcile_runtime, resume_runtime_process,
    spawn_detached_process, stop_runtime_process, validate_snapshot_name, DiskInfo,
    MemoryAssessment, MemoryDecision, QemuBackend, SnapshotEntry, VmConfig, VmError, VmMetrics,
    VmRuntimeState, VmState,
};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::time::Duration;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateVmOptions {
    pub name: String,
    pub architecture: Architecture,
    pub machine_type: Option<String>,
    pub cpu_model: Option<String>,
    pub vcpus: Option<u32>,
    pub ram_mb: Option<u64>,
    pub disk_gb: Option<u32>,
    pub disk_path: Option<PathBuf>,
    pub iso_path: Option<PathBuf>,
    pub create_disk: bool,
    pub kernel_path: Option<PathBuf>,
    pub initrd_path: Option<PathBuf>,
    pub cmdline: Option<String>,
    pub display_backend: Option<String>,
    pub enable_user_network: bool,
    pub enable_serial_console: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VmStatusView {
    pub id: String,
    pub name: String,
    pub state: VmState,
    pub pid: Option<u32>,
    pub boot_evidence: Option<String>,
    pub last_error: Option<String>,
    pub serial_log_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VmInspectReport {
    pub record: VmRecord,
    pub effective_acceleration: AccelerationType,
    pub acceleration_note: Option<String>,
    pub runtime: Option<VmRuntimeState>,
    /// Host-side QEMU process metrics (NOT guest OS utilization).
    pub host_process_metrics: Option<VmMetrics>,
    pub disk_info: Option<DiskInfo>,
    pub disk_status_note: Option<String>,
    pub memory_assessment: MemoryAssessment,
    /// Guest IP parsed from latest guest DHCP lease (None if guest has not leased an IP).
    #[serde(default)]
    pub guest_ip: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VmStopResult {
    pub id: String,
    pub state: VmState,
    pub graceful: bool,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VmExportBundle {
    pub schema_version: u32,
    pub exported_at: String,
    pub vm: VmRecord,
    pub disk_sha256: Option<String>,
    pub disk_size_bytes: Option<u64>,
}

impl NexusCore {
    pub fn vm_list(&self) -> Result<Vec<VmRecord>, CoreError> {
        let mut records = self.vms.list()?;
        for rec in &mut records {
            if let Ok(view) = self.reconcile_vm_record(rec) {
                rec.state = view.state.to_string().to_ascii_lowercase();
                rec.pid = view.pid;
                rec.boot_evidence = view.boot_evidence;
                rec.last_error = view.last_error;
            }
        }
        Ok(records)
    }

    pub fn vm_create(&self, opts: &CreateVmOptions) -> Result<VmRecord, CoreError> {
        let defaults = &self.config.vm_defaults;
        let vcpus = opts.vcpus.unwrap_or(defaults.vcpus);
        let ram_mb = opts.ram_mb.unwrap_or(defaults.ram_mb);
        let disk_gb = opts.disk_gb.unwrap_or(defaults.disk_gb);
        let machine_type = opts
            .machine_type
            .clone()
            .unwrap_or_else(|| match opts.architecture {
                Architecture::Arm64 => "virt".to_string(),
                Architecture::X86_64 => "q35".to_string(),
            });
        let cpu_model = opts
            .cpu_model
            .clone()
            .unwrap_or_else(|| match opts.architecture {
                Architecture::Arm64 => "cortex-a57".to_string(),
                Architecture::X86_64 => "qemu64".to_string(),
            });
        let display_backend = opts
            .display_backend
            .clone()
            .unwrap_or_else(|| "none".to_string());

        let requested_accel = match opts.architecture {
            Architecture::Arm64 => AccelerationType::Tcg,
            Architecture::X86_64 => AccelerationType::Whpx,
        };
        let (eff_accel, _) =
            effective_acceleration(opts.architecture, requested_accel, std::env::consts::ARCH);

        let cmdline = opts.cmdline.clone().or_else(|| {
            if opts.architecture == Architecture::Arm64 {
                Some("console=ttyAMA0 earlycon=pl011,0x9000000 rdinit=/init".to_string())
            } else {
                None
            }
        });

        let preview_cfg = VmConfig {
            arch: opts.architecture,
            vcpus,
            ram_mb,
            disk_path: opts.disk_path.clone(),
            iso_path: opts.iso_path.clone(),
            kernel_path: opts.kernel_path.clone(),
            initrd_path: opts.initrd_path.clone(),
            cmdline: cmdline.clone(),
            acceleration: eff_accel,
            enable_serial_console: opts.enable_serial_console,
            enable_user_network: opts.enable_user_network,
            port_forwards: Vec::new(),
            display_backend: display_backend.clone(),
            machine_type: machine_type.clone(),
            cpu_model: cpu_model.clone(),
            disk_size_gb: disk_gb,
            serial_log_path: None,
            serial_port: None,
            qmp_port: None,
            boot_markers: default_boot_markers(),
            host_arch: std::env::consts::ARCH.to_string(),
        };
        preview_cfg.validate()?;

        if opts.create_disk {
            self.storage.ensure_free_space(disk_gb as f64)?;
        }

        let resolved_disk = opts.disk_path.clone();
        let rec = self.vms.create(&CreateVmRecordRequest {
            name: opts.name.clone(),
            architecture: opts.architecture,
            machine_type,
            cpu_model,
            vcpus,
            ram_mb,
            disk_gb,
            disk_path: resolved_disk.as_ref().map(|p| p.display().to_string()),
            iso_path: opts.iso_path.as_ref().map(|p| p.display().to_string()),
            kernel_path: opts.kernel_path.as_ref().map(|p| p.display().to_string()),
            initrd_path: opts.initrd_path.as_ref().map(|p| p.display().to_string()),
            cmdline,
            acceleration: eff_accel,
            display_backend,
            enable_serial_console: opts.enable_serial_console,
            enable_user_network: opts.enable_user_network,
            serial_log_path: None,
        })?;

        let vm_dir = self.storage.resolve_vm_dir(&rec.id)?;
        std::fs::create_dir_all(&vm_dir)?;
        let serial_log = self.storage.resolve_vm_log_path(&format!("{}-serial", rec.id))?;
        self.vms
            .set_serial_log_path(&rec.id, &serial_log.display().to_string())?;

        // Optionally create a real QCOW2 virtual disk via qemu-img.
        if opts.create_disk {
            let disk_mgr = self.qemu.disk_manager();
            let target_disk = resolved_disk
                .unwrap_or_else(|| self.storage.images_dir().join(format!("{}.qcow2", rec.id)));
            if let Err(err) = disk_mgr.create_disk(&target_disk, disk_gb, "qcow2") {
                // Clean up metadata record so we don't leave a half-provisioned VM pretending its disk exists.
                let _ = self.vms.delete(&rec.id);
                return Err(err.into());
            }
            self.vms
                .set_disk_path(&rec.id, &target_disk.display().to_string())?;
            let _ = self.vms.log_event(
                &rec.id,
                "vm.disk.create",
                &format!("Created {} GB QCOW2 disk at {}", disk_gb, target_disk.display()),
            );
            let final_rec = self.vms.get(&rec.id)?;
            self.write_vm_config_snapshot(&vm_dir, &final_rec)?;
            return Ok(final_rec);
        }

        let final_rec = self.vms.get(&rec.id)?;
        self.write_vm_config_snapshot(&vm_dir, &final_rec)?;
        tracing::info!(vm_id = %final_rec.id, arch = %final_rec.architecture, "Created VM");
        Ok(final_rec)
    }

    fn write_vm_config_snapshot(&self, vm_dir: &Path, rec: &VmRecord) -> Result<(), CoreError> {
        let json = serde_json::to_string_pretty(rec)
            .map_err(|e| CoreError::Config(format!("failed to serialize VM config: {e}")))?;
        std::fs::write(vm_dir.join("vm.json"), json)?;
        Ok(())
    }

    fn record_to_vm_config(&self, rec: &VmRecord, qmp_port: Option<u16>, serial_port: Option<u16>) -> VmConfig {
        VmConfig {
            arch: rec.architecture,
            vcpus: rec.vcpus,
            ram_mb: rec.ram_mb,
            disk_path: rec.disk_path.as_ref().map(PathBuf::from),
            iso_path: rec.iso_path.as_ref().map(PathBuf::from),
            kernel_path: rec.kernel_path.as_ref().map(PathBuf::from),
            initrd_path: rec.initrd_path.as_ref().map(PathBuf::from),
            cmdline: rec.cmdline.clone(),
            acceleration: rec.acceleration,
            enable_serial_console: rec.enable_serial_console,
            enable_user_network: rec.enable_user_network,
            port_forwards: Vec::new(),
            display_backend: rec.display_backend.clone(),
            machine_type: rec.machine_type.clone(),
            cpu_model: rec.cpu_model.clone(),
            disk_size_gb: rec.disk_gb,
            serial_log_path: rec.serial_log_path.as_ref().map(PathBuf::from),
            serial_port,
            qmp_port,
            boot_markers: default_boot_markers(),
            host_arch: std::env::consts::ARCH.to_string(),
        }
    }

    pub(crate) fn reconcile_vm_record(&self, rec: &VmRecord) -> Result<VmStatusView, CoreError> {
        let vm_dir = self.storage.resolve_vm_dir(&rec.id)?;
        let rt_path = QemuBackend::runtime_path(&vm_dir);
        let Some(mut rt) = VmRuntimeState::load(&rt_path).unwrap_or_else(|e| {
            tracing::warn!(vm_id = %rec.id, "Recovering from corrupt runtime.json: {e}");
            None
        }) else {
            let state = rec.state.parse::<VmState>().unwrap_or(VmState::Created);
            return Ok(VmStatusView {
                id: rec.id.clone(),
                name: rec.name.clone(),
                state,
                pid: rec.pid,
                boot_evidence: rec.boot_evidence.clone(),
                last_error: rec.last_error.clone(),
                serial_log_path: rec.serial_log_path.clone(),
            });
        };

        let prev_state = rt.state;
        let prev_boot = rt.boot_evidence.clone();
        reconcile_runtime(&mut rt, &default_boot_markers());

        if rt.state != prev_state || rt.boot_evidence != prev_boot {
            rt.save(&rt_path)?;
            let last_boot_at = if prev_boot.is_none() && rt.boot_evidence.is_some() {
                let _ = self.vms.log_event(
                    &rec.id,
                    "vm.booted",
                    &format!(
                        "Guest boot evidence detected: {}",
                        rt.boot_evidence.as_deref().unwrap_or("")
                    ),
                );
                rt.boot_detected_at
            } else {
                None
            };
            self.vms.update_state(
                &rec.id,
                &VmStateUpdate {
                    state: rt.state.to_string().to_ascii_lowercase(),
                    pid: rt.pid,
                    qmp_port: rt.qmp_port,
                    boot_evidence: rt.boot_evidence.clone(),
                    last_exit_code: rt.last_exit_code,
                    last_error: rt.last_error.clone(),
                    last_boot_at,
                },
            )?;
        }

        Ok(VmStatusView {
            id: rec.id.clone(),
            name: rec.name.clone(),
            state: rt.state,
            pid: rt.pid,
            boot_evidence: rt.boot_evidence,
            last_error: rt.last_error,
            serial_log_path: rec.serial_log_path.clone(),
        })
    }

    pub fn vm_status(&self, id: &str) -> Result<VmStatusView, CoreError> {
        let rec = self.vms.get(id)?;
        self.reconcile_vm_record(&rec)
    }

    pub fn vm_inspect(&self, id: &str) -> Result<VmInspectReport, CoreError> {
        let rec = self.vms.get(id)?;
        let _ = self.reconcile_vm_record(&rec)?;
        let rec = self.vms.get(id)?;

        let vm_dir = self.storage.resolve_vm_dir(&rec.id)?;
        let runtime = VmRuntimeState::load(&QemuBackend::runtime_path(&vm_dir))
            .unwrap_or_else(|e| {
                tracing::warn!(vm_id = %rec.id, "Ignoring corrupt runtime.json during inspect: {e}");
                None
            });
        let guest_ip = rec
            .serial_log_path
            .as_deref()
            .and_then(|p| nexus_vm::read_log_all_lossy(Path::new(p)).ok())
            .and_then(|content| extract_latest_dhcp_ip(nexus_vm::latest_run_slice(&content)));

        let host_process_metrics = runtime
            .as_ref()
            .and_then(|rt| rt.pid.map(|pid| (pid, rt.started_at)))
            .and_then(|(pid, started)| query_host_process_metrics(&rec.id, pid, started));

        let (eff_accel, accel_note) =
            effective_acceleration(rec.architecture, rec.acceleration, std::env::consts::ARCH);

        let (disk_info, disk_status_note) = match &rec.disk_path {
            Some(p) => {
                let path = Path::new(p);
                let disk_mgr = self.qemu.disk_manager();
                if !path.exists() {
                    (None, Some(format!("Configured disk '{p}' does not exist yet.")))
                } else if !disk_mgr.is_available() {
                    (None, Some("qemu-img not installed; cannot inspect disk metadata.".to_string()))
                } else {
                    match disk_mgr.inspect_disk(path) {
                        Ok(info) => (Some(info), None),
                        Err(e) => (None, Some(e.to_string())),
                    }
                }
            }
            None => (None, Some("No virtual disk attached (initramfs/live boot mode).".to_string())),
        };

        let hw = detect_host_hardware();
        let memory_assessment = assess_vm_memory(
            rec.ram_mb,
            hw.available_ram_mb,
            self.config.vm_defaults.max_ram_mb,
            self.config.vm_defaults.min_host_headroom_mb,
        );

        Ok(VmInspectReport {
            record: rec,
            effective_acceleration: eff_accel,
            acceleration_note: accel_note,
            runtime,
            host_process_metrics,
            disk_info,
            disk_status_note,
            memory_assessment,
            guest_ip,
        })
    }

    pub fn vm_start(&self, id: &str, force_memory: bool) -> Result<VmStatusView, CoreError> {
        let rec = self.vms.get(id)?;
        let current = self.reconcile_vm_record(&rec)?;
        if let Some(pid) = current.pid {
            if current.state.is_active() {
                return Err(VmError::AlreadyRunning(rec.id, pid).into());
            }
        }

        // Cross-runtime safeguard: avoid running QEMU VM + Android Emulator simultaneously by default.
        if !force_memory {
            let active_android: Vec<String> = self
                .android_adb()
                .list_devices()
                .unwrap_or_default()
                .into_iter()
                .filter(|d| d.is_emulator && d.state == "device")
                .map(|d| d.serial)
                .collect();
            if !active_android.is_empty() {
                return Err(CoreError::Config(format!(
                    "Refusing simultaneous guest launch on 16 GB host: Android emulator(s) active: {}. Stop them first or pass --force-memory.",
                    active_android.join(", ")
                )));
            }
        }

        // 1. Verify QEMU executable is actually installed.
        let qemu_info = self.qemu.discover();
        if !qemu_info.installed {
            return Err(VmError::QemuNotInstalled.into());
        }
        let target_bin = match rec.architecture {
            Architecture::Arm64 => qemu_info.qemu_system_aarch64,
            Architecture::X86_64 => qemu_info.qemu_system_x86_64,
        }
        .ok_or(VmError::TargetBinaryMissing(rec.architecture))?;

        // 2. Verify boot artifacts exist (never pretend an unprovisioned VM booted).
        if rec.kernel_path.is_none() && rec.disk_path.is_none() {
            return Err(VmError::InvalidConfig(
                "VM has neither a kernel image nor a virtual disk configured. Provide --kernel/--initrd (e.g. Alpine Linux ARM64) or --disk.".to_string(),
            )
            .into());
        }
        if let Some(k) = &rec.kernel_path {
            if !Path::new(k).is_file() {
                return Err(VmError::InvalidConfig(format!("kernel file not found: '{k}'")).into());
            }
        }
        if let Some(i) = &rec.initrd_path {
            if !Path::new(i).is_file() {
                return Err(VmError::InvalidConfig(format!("initrd file not found: '{i}'")).into());
            }
        }
        if let Some(d) = &rec.disk_path {
            if !Path::new(d).is_file() {
                return Err(VmError::InvalidConfig(format!("disk image not found: '{d}'")).into());
            }
        }
        if let Some(iso) = &rec.iso_path {
            if !Path::new(iso).is_file() {
                return Err(VmError::InvalidConfig(format!("ISO image not found: '{iso}'")).into());
            }
        }

        // 3. Enforce host memory safeguards before launching QEMU.
        let hw = detect_host_hardware();
        let mem = assess_vm_memory(
            rec.ram_mb,
            hw.available_ram_mb,
            self.config.vm_defaults.max_ram_mb,
            self.config.vm_defaults.min_host_headroom_mb,
        );
        match mem.decision {
            MemoryDecision::Refuse if !force_memory => {
                return Err(VmError::InsufficientHostMemory(mem.message).into());
            }
            MemoryDecision::Refuse => {
                tracing::warn!(vm_id = %rec.id, "Memory safeguard overridden by --force-memory: {}", mem.message);
            }
            MemoryDecision::Warn => {
                tracing::warn!(vm_id = %rec.id, "{}", mem.message);
            }
            MemoryDecision::Ok => {}
        }

        // 4. Prepare serial & stderr logs + QMP port.
        let vm_dir = self.storage.resolve_vm_dir(&rec.id)?;
        std::fs::create_dir_all(&vm_dir)?;
        let serial_log = rec
            .serial_log_path
            .as_ref()
            .map(PathBuf::from)
            .unwrap_or_else(|| self.storage.logs_dir().join(format!("{}-serial.log", rec.id)));
        let stdout_log = self.storage.logs_dir().join(format!("{}-qemu-stdout.log", rec.id));
        let stderr_log = self.storage.logs_dir().join(format!("{}-qemu-stderr.log", rec.id));

        // Reset previous run's stderr/serial header cleanly with timestamp marker.
        if let Some(parent) = serial_log.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let header = format!(
            "\n--- NEXUS VM {} START ({}) ---\n",
            rec.id,
            Utc::now().to_rfc3339()
        );
        use std::io::Write;
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&serial_log) {
            let _ = f.write_all(header.as_bytes());
        }
        let _ = std::fs::write(&stderr_log, b"");

        let qmp_port = allocate_local_qmp_port()?;
        // Direct-kernel writable-disk guests (e.g. NEXUS OS) expose a localhost serial TCP socket
        // while still appending all output to serial_log_path; ISO-backed Alpine stays on file:.
        let serial_port = if rec.enable_serial_console && rec.iso_path.is_none() && rec.disk_path.is_some() {
            Some(allocate_local_qmp_port()?)
        } else {
            None
        };
        let mut cfg = self.record_to_vm_config(&rec, Some(qmp_port), serial_port);
        cfg.serial_log_path = Some(serial_log.clone());
        let args = build_qemu_args(&cfg)?;

        let pid = spawn_detached_process(&target_bin, &args, &stdout_log, &stderr_log)?;
        let now = Utc::now();
        let mut rt = VmRuntimeState {
            vm_id: rec.id.clone(),
            pid: Some(pid),
            program: target_bin.display().to_string(),
            state: VmState::Starting,
            qmp_port: Some(qmp_port),
            serial_port,
            serial_log_path: Some(serial_log.clone()),
            stderr_log_path: Some(stderr_log),
            started_at: Some(now),
            stopped_at: None,
            boot_detected_at: None,
            boot_evidence: None,
            last_exit_code: None,
            last_error: None,
            shutdown_graceful: None,
            shutdown_kind: None,
        };

        // Brief grace wait to catch immediate QEMU launch failures (e.g. bad flag / missing DLL).
        std::thread::sleep(Duration::from_millis(750));
        reconcile_runtime(&mut rt, &default_boot_markers());

        let rt_path = QemuBackend::runtime_path(&vm_dir);
        rt.save(&rt_path)?;

        self.vms.update_state(
            &rec.id,
            &VmStateUpdate {
                state: rt.state.to_string().to_ascii_lowercase(),
                pid: rt.pid,
                qmp_port: rt.qmp_port,
                boot_evidence: rt.boot_evidence.clone(),
                last_exit_code: rt.last_exit_code,
                last_error: rt.last_error.clone(),
                last_boot_at: rt.boot_detected_at,
            },
        )?;
        let _ = self.vms.log_event(
            &rec.id,
            "vm.start",
            &format!(
                "Spawned {} (pid={:?}, state={}, qmp={qmp_port})",
                target_bin.display(),
                rt.pid,
                rt.state
            ),
        );

        Ok(VmStatusView {
            id: rec.id,
            name: rec.name,
            state: rt.state,
            pid: rt.pid,
            boot_evidence: rt.boot_evidence,
            last_error: rt.last_error,
            serial_log_path: Some(serial_log.display().to_string()),
        })
    }

    pub fn vm_stop(&self, id: &str, force: bool) -> Result<VmStopResult, CoreError> {
        let rec = self.vms.get(id)?;
        let vm_dir = self.storage.resolve_vm_dir(&rec.id)?;
        let rt_path = QemuBackend::runtime_path(&vm_dir);
        let Some(mut rt) = VmRuntimeState::load(&rt_path).unwrap_or_else(|e| {
            tracing::warn!(vm_id = %rec.id, "Recovering from corrupt runtime.json: {e}");
            None
        }) else {
            return Ok(VmStopResult {
                id: rec.id,
                state: VmState::Stopped,
                graceful: true,
                message: "VM is not running.".to_string(),
            });
        };

        let graceful = stop_runtime_process(&mut rt, force, Duration::from_secs(25))?;
        rt.save(&rt_path)?;
        self.vms.update_state(
            &rec.id,
            &VmStateUpdate {
                state: "stopped".to_string(),
                pid: None,
                qmp_port: rt.qmp_port,
                boot_evidence: rt.boot_evidence.clone(),
                last_exit_code: rt.last_exit_code,
                last_error: rt.last_error.clone(),
                last_boot_at: rt.boot_detected_at,
            },
        )?;
        let mode = if graceful { "graceful (QMP)" } else { "forced" };
        let _ = self
            .vms
            .log_event(&rec.id, "vm.stop", &format!("Stopped VM ({mode})"));

        Ok(VmStopResult {
            id: rec.id,
            state: VmState::Stopped,
            graceful,
            message: format!("VM stopped ({mode})."),
        })
    }

    pub fn vm_pause(&self, id: &str) -> Result<VmStatusView, CoreError> {
        let rec = self.vms.get(id)?;
        let vm_dir = self.storage.resolve_vm_dir(&rec.id)?;
        let rt_path = QemuBackend::runtime_path(&vm_dir);
        let mut rt = VmRuntimeState::load(&rt_path)?
            .ok_or_else(|| VmError::Process(format!("VM '{id}' has no active runtime")))?;
        pause_runtime_process(&mut rt)?;
        rt.save(&rt_path)?;
        self.vms.update_state(
            &rec.id,
            &VmStateUpdate {
                state: "paused".to_string(),
                pid: rt.pid,
                qmp_port: rt.qmp_port,
                boot_evidence: rt.boot_evidence.clone(),
                last_exit_code: rt.last_exit_code,
                last_error: rt.last_error.clone(),
                last_boot_at: rt.boot_detected_at,
            },
        )?;
        let _ = self.vms.log_event(&rec.id, "vm.pause", "Paused VM via QMP stop");
        Ok(VmStatusView {
            id: rec.id,
            name: rec.name,
            state: VmState::Paused,
            pid: rt.pid,
            boot_evidence: rt.boot_evidence,
            last_error: rt.last_error,
            serial_log_path: rec.serial_log_path,
        })
    }

    pub fn vm_resume(&self, id: &str) -> Result<VmStatusView, CoreError> {
        let rec = self.vms.get(id)?;
        let vm_dir = self.storage.resolve_vm_dir(&rec.id)?;
        let rt_path = QemuBackend::runtime_path(&vm_dir);
        let mut rt = VmRuntimeState::load(&rt_path)?
            .ok_or_else(|| VmError::Process(format!("VM '{id}' has no active runtime")))?;
        resume_runtime_process(&mut rt)?;
        rt.save(&rt_path)?;
        self.vms.update_state(
            &rec.id,
            &VmStateUpdate {
                state: rt.state.to_string().to_ascii_lowercase(),
                pid: rt.pid,
                qmp_port: rt.qmp_port,
                boot_evidence: rt.boot_evidence.clone(),
                last_exit_code: rt.last_exit_code,
                last_error: rt.last_error.clone(),
                last_boot_at: rt.boot_detected_at,
            },
        )?;
        let _ = self.vms.log_event(&rec.id, "vm.resume", "Resumed VM via QMP cont");
        Ok(VmStatusView {
            id: rec.id,
            name: rec.name,
            state: rt.state,
            pid: rt.pid,
            boot_evidence: rt.boot_evidence,
            last_error: rt.last_error,
            serial_log_path: rec.serial_log_path,
        })
    }

    pub fn vm_restart(&self, id: &str, force_memory: bool) -> Result<VmStatusView, CoreError> {
        let status = self.vm_status(id)?;
        if status.state.is_active() {
            let _ = self.vm_stop(id, false)?;
            std::thread::sleep(Duration::from_millis(500));
        }
        self.vm_start(id, force_memory)
    }

    pub fn vm_set_display_backend(&self, id: &str, backend: &str) -> Result<VmRecord, CoreError> {
        let norm = backend.trim().to_ascii_lowercase();
        if !matches!(norm.as_str(), "none" | "gtk" | "sdl") {
            return Err(CoreError::Config(format!(
                "Unsupported display backend '{backend}'. Expected one of: none, gtk, sdl."
            )));
        }
        let rec = self.vms.get(id)?;
        let status = self.reconcile_vm_record(&rec)?;
        if status.state.is_active() {
            return Err(VmError::AlreadyRunning(rec.id, status.pid.unwrap_or(0)).into());
        }
        self.vms.set_display_backend(&rec.id, &norm)?;
        let updated = self.vms.get(&rec.id)?;
        let vm_dir = self.storage.resolve_vm_dir(&updated.id)?;
        self.write_vm_config_snapshot(&vm_dir, &updated)?;
        let _ = self.vms.log_event(
            &updated.id,
            "vm.display",
            &format!("Display backend set to '{norm}'"),
        );
        Ok(updated)
    }

    fn is_qcow2_disk(disk_path: &Path) -> bool {
        disk_path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("qcow2"))
    }

    pub fn vm_snapshot_list(&self, id: &str) -> Result<Vec<SnapshotEntry>, CoreError> {
        let rec = self.vms.get(id)?;
        let Some(disk_str) = rec.disk_path.as_deref() else {
            return Ok(Vec::new());
        };
        let disk_path = Path::new(disk_str);
        if Self::is_qcow2_disk(disk_path) {
            if !disk_path.is_file() {
                return Ok(Vec::new());
            }
            return Ok(self.qemu.disk_manager().list_snapshots(disk_path)?);
        }
        let snap_dir = self.storage.resolve_vm_dir(&rec.id)?.join("snapshots");
        let Ok(entries) = std::fs::read_dir(snap_dir) else {
            return Ok(Vec::new());
        };
        let mut out = Vec::new();
        for entry in entries.flatten() {
            let p = entry.path();
            if p.extension().and_then(|e| e.to_str()) == Some("ext4") {
                if let Some(stem) = p.file_stem().and_then(|s| s.to_str()) {
                    let meta = std::fs::metadata(&p).ok();
                    let size_bytes = meta.as_ref().map(|m| m.len());
                    let created_at = meta
                        .and_then(|m| m.modified().ok())
                        .map(|t| chrono::DateTime::<Utc>::from(t).to_rfc3339());
                    out.push(SnapshotEntry {
                        name: stem.to_string(),
                        kind: "raw-copy".to_string(),
                        size_bytes,
                        created_at,
                    });
                }
            }
        }
        out.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(out)
    }

    pub fn vm_snapshot_create(&self, id: &str, name: &str) -> Result<SnapshotEntry, CoreError> {
        let valid_name = validate_snapshot_name(name)?;
        let rec = self.vms.get(id)?;
        let status = self.reconcile_vm_record(&rec)?;
        if status.state.is_active() {
            return Err(VmError::AlreadyRunning(rec.id, status.pid.unwrap_or(0)).into());
        }
        let disk_str = rec.disk_path.as_deref().ok_or_else(|| {
            CoreError::Config("VM has no persistent virtual disk to snapshot.".to_string())
        })?;
        let disk_path = Path::new(disk_str);
        if !disk_path.is_file() {
            return Err(CoreError::Config(format!(
                "VM disk '{}' not found.",
                disk_path.display()
            )));
        }

        let entry = if Self::is_qcow2_disk(disk_path) {
            self.qemu
                .disk_manager()
                .create_snapshot(disk_path, &valid_name)?;
            SnapshotEntry {
                name: valid_name.clone(),
                kind: "qcow2".to_string(),
                size_bytes: None,
                created_at: Some(Utc::now().to_rfc3339()),
            }
        } else {
            let snap_dir = self.storage.resolve_vm_dir(&rec.id)?.join("snapshots");
            std::fs::create_dir_all(&snap_dir)?;
            let dest = snap_dir.join(format!("{valid_name}.ext4"));
            if dest.exists() {
                return Err(CoreError::Config(format!(
                    "Snapshot '{valid_name}' already exists."
                )));
            }
            let size_bytes = std::fs::metadata(disk_path)?.len();
            self.storage
                .ensure_free_space((size_bytes as f64 / (1024.0 * 1024.0 * 1024.0)).max(0.25))?;
            std::fs::copy(disk_path, &dest)?;
            SnapshotEntry {
                name: valid_name.clone(),
                kind: "raw-copy".to_string(),
                size_bytes: Some(size_bytes),
                created_at: Some(Utc::now().to_rfc3339()),
            }
        };
        let _ = self.vms.log_event(
            &rec.id,
            "vm.snapshot.create",
            &format!("Created {} snapshot '{}'", entry.kind, valid_name),
        );
        Ok(entry)
    }

    pub fn vm_snapshot_restore(&self, id: &str, name: &str) -> Result<(), CoreError> {
        let valid_name = validate_snapshot_name(name)?;
        let rec = self.vms.get(id)?;
        let status = self.reconcile_vm_record(&rec)?;
        if status.state.is_active() {
            return Err(VmError::AlreadyRunning(rec.id, status.pid.unwrap_or(0)).into());
        }
        let disk_str = rec.disk_path.as_deref().ok_or_else(|| {
            CoreError::Config("VM has no persistent virtual disk.".to_string())
        })?;
        let disk_path = Path::new(disk_str);
        if Self::is_qcow2_disk(disk_path) {
            self.qemu
                .disk_manager()
                .apply_snapshot(disk_path, &valid_name)?;
        } else {
            let snap_file = self
                .storage
                .resolve_vm_dir(&rec.id)?
                .join("snapshots")
                .join(format!("{valid_name}.ext4"));
            if !snap_file.is_file() {
                return Err(CoreError::Config(format!(
                    "Snapshot '{valid_name}' not found."
                )));
            }
            std::fs::copy(&snap_file, disk_path)?;
        }
        let _ = self.vms.log_event(
            &rec.id,
            "vm.snapshot.restore",
            &format!("Restored snapshot '{valid_name}'"),
        );
        Ok(())
    }

    pub fn vm_snapshot_delete(&self, id: &str, name: &str, confirmed: bool) -> Result<(), CoreError> {
        let valid_name = validate_snapshot_name(name)?;
        if !confirmed {
            return Err(CoreError::Storage(StorageError::DeletionNotConfirmed {
                path: valid_name,
            }));
        }
        let rec = self.vms.get(id)?;
        let status = self.reconcile_vm_record(&rec)?;
        if status.state.is_active() {
            return Err(VmError::AlreadyRunning(rec.id, status.pid.unwrap_or(0)).into());
        }
        let disk_str = rec.disk_path.as_deref().ok_or_else(|| {
            CoreError::Config("VM has no persistent virtual disk.".to_string())
        })?;
        let disk_path = Path::new(disk_str);
        if Self::is_qcow2_disk(disk_path) {
            self.qemu
                .disk_manager()
                .delete_snapshot(disk_path, &valid_name)?;
        } else {
            let snap_file = self
                .storage
                .resolve_vm_dir(&rec.id)?
                .join("snapshots")
                .join(format!("{valid_name}.ext4"));
            if !snap_file.is_file() {
                return Err(CoreError::Config(format!(
                    "Snapshot '{valid_name}' not found."
                )));
            }
            std::fs::remove_file(snap_file)?;
        }
        let _ = self.vms.log_event(
            &rec.id,
            "vm.snapshot.delete",
            &format!("Deleted snapshot '{valid_name}'"),
        );
        Ok(())
    }

    pub fn vm_export_bundle(&self, id: &str, dest_path: &Path) -> Result<VmExportBundle, CoreError> {
        let rec = self.vms.get(id)?;
        let (disk_sha256, disk_size_bytes) = match rec.disk_path.as_deref().map(Path::new) {
            Some(p) if p.is_file() => (
                nexus_os_manager::nexus_os::sha256_file(p).ok(),
                std::fs::metadata(p).ok().map(|m| m.len()),
            ),
            _ => (None, None),
        };
        let bundle = VmExportBundle {
            schema_version: 1,
            exported_at: Utc::now().to_rfc3339(),
            vm: rec,
            disk_sha256,
            disk_size_bytes,
        };
        if let Some(parent) = dest_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(&bundle)
            .map_err(|e| CoreError::Config(format!("failed to serialize bundle: {e}")))?;
        std::fs::write(dest_path, json)?;
        let _ = self.vms.log_event(
            &bundle.vm.id,
            "vm.export",
            &format!("Exported VM bundle to {}", dest_path.display()),
        );
        Ok(bundle)
    }

    pub fn vm_import_bundle(&self, src_path: &Path, new_name: Option<String>) -> Result<VmRecord, CoreError> {
        let raw = std::fs::read_to_string(src_path)?;
        let bundle: VmExportBundle = serde_json::from_str(&raw)
            .map_err(|e| CoreError::Config(format!("invalid VM export bundle: {e}")))?;
        if bundle.schema_version != 1 {
            return Err(CoreError::Config(format!(
                "unsupported VM bundle schema_version {}",
                bundle.schema_version
            )));
        }
        let imported_name = new_name
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| format!("{} (Imported)", bundle.vm.name));
        self.vm_create(&CreateVmOptions {
            name: imported_name,
            architecture: bundle.vm.architecture,
            machine_type: Some(bundle.vm.machine_type),
            cpu_model: Some(bundle.vm.cpu_model),
            vcpus: Some(bundle.vm.vcpus),
            ram_mb: Some(bundle.vm.ram_mb),
            disk_gb: Some(bundle.vm.disk_gb),
            disk_path: None,
            iso_path: bundle.vm.iso_path.map(PathBuf::from).filter(|p| p.is_file()),
            create_disk: false,
            kernel_path: bundle.vm.kernel_path.map(PathBuf::from).filter(|p| p.is_file()),
            initrd_path: bundle.vm.initrd_path.map(PathBuf::from).filter(|p| p.is_file()),
            cmdline: bundle.vm.cmdline,
            display_backend: Some(bundle.vm.display_backend),
            enable_user_network: bundle.vm.enable_user_network,
            enable_serial_console: bundle.vm.enable_serial_console,
        })
    }

    pub fn vm_logs(&self, id: &str, lines: usize) -> Result<Vec<String>, CoreError> {
        let rec = self.vms.get(id)?;
        let log_path = rec
            .serial_log_path
            .as_ref()
            .map(PathBuf::from)
            .unwrap_or_else(|| self.storage.logs_dir().join(format!("{}-serial.log", rec.id)));
        Ok(read_log_tail(&log_path, lines)?)
    }

    pub fn vm_serial_log_path(&self, id: &str) -> Result<PathBuf, CoreError> {
        let rec = self.vms.get(id)?;
        Ok(rec
            .serial_log_path
            .as_ref()
            .map(PathBuf::from)
            .unwrap_or_else(|| self.storage.logs_dir().join(format!("{}-serial.log", rec.id))))
    }

    pub fn vm_export_logs(&self, id: &str, dest: &Path) -> Result<u64, CoreError> {
        let path = self.vm_serial_log_path(id)?;
        Ok(export_log(&path, dest)?)
    }

    pub fn vm_clear_logs(&self, id: &str, confirmed: bool) -> Result<(), CoreError> {
        let path = self.vm_serial_log_path(id)?;
        clear_log(&path, confirmed)?;
        let _ = self
            .vms
            .log_event(id, "vm.logs.clear", "Cleared serial console log");
        Ok(())
    }

    pub fn vm_delete(
        &self,
        id: &str,
        confirmed: bool,
        delete_disk: bool,
    ) -> Result<VmRecord, CoreError> {
        let rec = self.vms.get(id)?;
        if !confirmed {
            return Err(CoreError::Storage(StorageError::DeletionNotConfirmed {
                path: rec.disk_path.unwrap_or_else(|| rec.id.clone()),
            }));
        }
        // Refuse deleting active VM without stopping first.
        let status = self.reconcile_vm_record(&rec)?;
        if status.pid.is_some() && status.state.is_active() {
            return Err(VmError::AlreadyRunning(rec.id, status.pid.unwrap_or(0)).into());
        }

        if delete_disk {
            if let Some(disk_str) = &rec.disk_path {
                let disk_path = Path::new(disk_str);
                if disk_path.is_file() {
                    let canon_images = std::fs::canonicalize(self.storage.images_dir())?;
                    let canon_disk = std::fs::canonicalize(disk_path)?;
                    if !canon_disk.starts_with(&canon_images) {
                        return Err(CoreError::Storage(StorageError::PathTraversal {
                            candidate: canon_disk.display().to_string(),
                            root: canon_images.display().to_string(),
                        }));
                    }
                    std::fs::remove_file(canon_disk)?;
                }
            }
        }

        let vm_dir = self.storage.resolve_vm_dir(&rec.id)?;
        if vm_dir.exists() {
            let _ = self.storage.safe_delete_vm_dir(&vm_dir, true);
        }

        let deleted = self.vms.delete(id)?;
        Ok(deleted)
    }
}

fn extract_latest_dhcp_ip(log_slice: &str) -> Option<String> {
    // Matches BusyBox udhcpc output: "udhcpc: lease of 10.0.2.15 obtained from 10.0.2.2"
    let mut found = None;
    for line in log_slice.lines() {
        if let Some(rest) = line.split("lease of ").nth(1) {
            if let Some(ip) = rest.split_whitespace().next() {
                if ip.split('.').count() == 4
                    && ip.split('.').all(|oct| oct.parse::<u8>().is_ok())
                {
                    found = Some(ip.to_string());
                }
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SettingsPatch;

    #[test]
    fn extracts_guest_dhcp_ip_and_validates_first_run_report() {
        let log = "udhcpc: started\nudhcpc: lease of 10.0.2.15 obtained from 10.0.2.2\n";
        assert_eq!(extract_latest_dhcp_ip(log).as_deref(), Some("10.0.2.15"));
        assert_eq!(extract_latest_dhcp_ip("no lease yet"), None);

        let tmp = tempfile::tempdir().unwrap();
        let core = NexusCore::open_at(tmp.path().to_path_buf()).unwrap();
        assert!(!core.is_first_run_complete());
        let report = core.first_run_check();
        assert!(report.items.len() >= 6);
        core.mark_first_run_complete().unwrap();
        assert!(core.is_first_run_complete());
    }

    #[test]
    fn raw_ext4_snapshot_export_import_display_and_settings_work() {
        let tmp = tempfile::tempdir().unwrap();
        let mut core = NexusCore::open_at(tmp.path().to_path_buf()).unwrap();

        let vm = core
            .vm_create(&CreateVmOptions {
                name: "Lifecycle Test".to_string(),
                architecture: Architecture::Arm64,
                machine_type: Some("virt".to_string()),
                cpu_model: Some("cortex-a57".to_string()),
                vcpus: Some(2),
                ram_mb: Some(512),
                disk_gb: Some(1),
                disk_path: None,
                iso_path: None,
                create_disk: false,
                kernel_path: None,
                initrd_path: None,
                cmdline: None,
                display_backend: Some("none".to_string()),
                enable_user_network: true,
                enable_serial_console: true,
            })
            .unwrap();

        let disk_path = core.storage.images_dir().join(format!("{}.ext4", vm.id));
        std::fs::write(&disk_path, b"state-v1").unwrap();
        core.vms
            .set_disk_path(&vm.id, &disk_path.display().to_string())
            .unwrap();

        // Display backend validation
        assert!(core.vm_set_display_backend(&vm.id, "invalid-x").is_err());
        let updated = core.vm_set_display_backend(&vm.id, "sdl").unwrap();
        assert_eq!(updated.display_backend, "sdl");

        // Snapshot create/list/restore/delete for raw ext4
        let snap = core.vm_snapshot_create(&vm.id, "clean_1").unwrap();
        assert_eq!(snap.kind, "raw-copy");
        assert_eq!(core.vm_snapshot_list(&vm.id).unwrap().len(), 1);
        std::fs::write(&disk_path, b"state-v2-dirty").unwrap();
        core.vm_snapshot_restore(&vm.id, "clean_1").unwrap();
        assert_eq!(std::fs::read(&disk_path).unwrap(), b"state-v1");
        assert!(core.vm_snapshot_delete(&vm.id, "clean_1", false).is_err());
        core.vm_snapshot_delete(&vm.id, "clean_1", true).unwrap();
        assert!(core.vm_snapshot_list(&vm.id).unwrap().is_empty());

        // Export & import bundle
        let bundle_path = tmp.path().join("exported.json");
        let bundle = core.vm_export_bundle(&vm.id, &bundle_path).unwrap();
        assert!(bundle.disk_sha256.is_some());
        let imported = core
            .vm_import_bundle(&bundle_path, Some("Imported Clone".to_string()))
            .unwrap();
        assert_eq!(imported.name, "Imported Clone");
        assert_eq!(imported.display_backend, "sdl");

        // Settings validation & persistence
        assert!(core
            .save_local_settings(&SettingsPatch {
                default_vm_ram_mb: Some(9999),
                ..Default::default()
            })
            .is_err());
        let saved = core
            .save_local_settings(&SettingsPatch {
                default_vm_ram_mb: Some(768),
                max_vm_ram_mb: Some(1536),
                ..Default::default()
            })
            .unwrap();
        assert_eq!(saved.default_vm_ram_mb, 768);
        assert!(tmp
            .path()
            .join("configurations")
            .join("nexus.local.toml")
            .is_file());
    }
}
