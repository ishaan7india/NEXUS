use crate::{CoreError, NexusCore};
use chrono::Utc;
use nexus_api::{AccelerationType, Architecture};
use nexus_device::{CreateVmRecordRequest, VmRecord, VmStateUpdate};
use nexus_hardware::detect_host_hardware;
use nexus_storage::StorageError;
use nexus_vm::{
    allocate_local_qmp_port, assess_vm_memory, build_qemu_args, clear_log,
    default_boot_markers, effective_acceleration, export_log, query_host_process_metrics,
    read_log_tail, reconcile_runtime, spawn_detached_process, stop_runtime_process, DiskInfo,
    MemoryAssessment, MemoryDecision, QemuBackend, VmConfig, VmError, VmMetrics, VmRuntimeState,
    VmState,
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
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VmStopResult {
    pub id: String,
    pub state: VmState,
    pub graceful: bool,
    pub message: String,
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
        let Some(mut rt) = VmRuntimeState::load(&rt_path)? else {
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
        let runtime = VmRuntimeState::load(&QemuBackend::runtime_path(&vm_dir))?;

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
        let Some(mut rt) = VmRuntimeState::load(&rt_path)? else {
            return Ok(VmStopResult {
                id: rec.id,
                state: VmState::Stopped,
                graceful: true,
                message: "VM is not running.".to_string(),
            });
        };

        let graceful = stop_runtime_process(&mut rt, force, Duration::from_secs(10))?;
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
