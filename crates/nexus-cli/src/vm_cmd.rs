use clap::Subcommand;
use nexus_api::Architecture;
use nexus_core::{CreateNexusOsVmOptions, CreateVmOptions, NexusCore};
use std::io::{Read, Seek, SeekFrom};
use std::path::PathBuf;
use std::time::Duration;

#[derive(Subcommand)]
pub enum VmCommands {
    /// List provisioned QEMU virtual machines.
    List,
    /// Create a new virtual machine configuration (ARM64 Linux defaults tuned for 16 GB RAM host).
    Create {
        #[arg(long)]
        name: String,
        #[arg(long, default_value = "arm64")]
        arch: Architecture,
        #[arg(long)]
        machine: Option<String>,
        #[arg(long)]
        cpu: Option<String>,
        #[arg(long)]
        vcpus: Option<u32>,
        #[arg(long)]
        ram_mb: Option<u64>,
        #[arg(long)]
        disk_gb: Option<u32>,
        #[arg(long)]
        disk: Option<PathBuf>,
        /// Optional read-only ISO image (attached as virtio-blk for ARM64 live/offline boot media).
        #[arg(long)]
        iso: Option<PathBuf>,
        /// Create a new QCOW2 virtual disk image via qemu-img.
        #[arg(long)]
        create_disk: bool,
        #[arg(long)]
        kernel: Option<PathBuf>,
        #[arg(long)]
        initrd: Option<PathBuf>,
        #[arg(long)]
        cmdline: Option<String>,
        #[arg(long)]
        display: Option<String>,
        /// Provision directly from a checksum-verified NEXUS OS manifest version (e.g. 0.1.0).
        #[arg(long)]
        from_nexus_os: Option<String>,
        #[arg(long)]
        no_net: bool,
        #[arg(long)]
        no_serial: bool,
    },
    /// Send a command to a running VM's managed localhost serial console and print output.
    SerialExec {
        vm_id: String,
        #[arg(long)]
        cmd: String,
        #[arg(long, default_value_t = 3)]
        wait_secs: u64,
    },
    /// Start a virtual machine as a managed QEMU child process.
    Start {
        vm_id: String,
        /// Override host memory safeguard warning/refusal (use with caution).
        #[arg(long)]
        force_memory: bool,
    },
    /// Stop a running virtual machine (graceful QMP powerdown with forced fallback).
    Stop {
        vm_id: String,
        #[arg(long)]
        force: bool,
    },
    /// Show live reconciled status (CREATED/STARTING/RUNNING/BOOTED/STOPPED/FAILED).
    Status { vm_id: String },
    /// Inspect full VM configuration, disk metadata, memory assessment, and host process metrics.
    Inspect { vm_id: String },
    /// View, follow, export, or clear serial console logs.
    Logs {
        vm_id: String,
        #[arg(long, default_value_t = 50)]
        lines: usize,
        #[arg(long)]
        follow: bool,
        #[arg(long)]
        export: Option<PathBuf>,
        #[arg(long)]
        clear: bool,
        #[arg(long)]
        yes: bool,
    },
    /// Stream the VM serial console log live (Ctrl+C to detach without stopping the VM).
    Console { vm_id: String },
    /// Delete VM metadata (requires --yes; virtual disk preserved unless --delete-disk is set).
    Delete {
        vm_id: String,
        #[arg(long)]
        yes: bool,
        #[arg(long)]
        delete_disk: bool,
    },
    /// Pause a running VM via QMP `stop`.
    Pause { vm_id: String },
    /// Resume a paused VM via QMP `cont`.
    Resume { vm_id: String },
    /// Stop and restart a VM.
    Restart {
        vm_id: String,
        #[arg(long)]
        force_memory: bool,
    },
    /// Set VM display backend (none, gtk, or sdl).
    Display {
        vm_id: String,
        backend: String,
    },
    /// Manage VM snapshots (qcow2 native or raw-copy ext4).
    Snapshot {
        #[command(subcommand)]
        command: SnapshotSubcommands,
    },
    /// Export VM configuration bundle JSON (with disk SHA-256 metadata).
    Export {
        vm_id: String,
        #[arg(long)]
        out: PathBuf,
    },
    /// Import VM configuration bundle JSON.
    Import {
        #[arg(long)]
        bundle: PathBuf,
        #[arg(long)]
        name: Option<String>,
    },
}

#[derive(Subcommand)]
pub enum SnapshotSubcommands {
    List { vm_id: String },
    Create { vm_id: String, name: String },
    Restore { vm_id: String, name: String },
    Delete {
        vm_id: String,
        name: String,
        #[arg(long)]
        yes: bool,
    },
}

pub fn handle_vm(command: VmCommands, core: &NexusCore, as_json: bool) -> Result<(), String> {
    match command {
        VmCommands::List => {
            let vms = core.vm_list().map_err(|e| e.to_string())?;
            if as_json {
                print_json(&vms)?;
            } else if vms.is_empty() {
                println!("No virtual machines configured yet.");
                println!("Create one with: nexus vm create --name \"NEXUS ARM64\"");
            } else {
                println!(
                    "{:<14} {:<18} {:<8} {:<8} {:<8} {:<10} {}",
                    "ID", "NAME", "ARCH", "RAM(MB)", "VCPU", "STATE", "PID"
                );
                println!("{}", "-".repeat(78));
                for vm in vms {
                    println!(
                        "{:<14} {:<18} {:<8} {:<8} {:<8} {:<10} {}",
                        vm.id,
                        truncate(&vm.name, 18),
                        vm.architecture,
                        vm.ram_mb,
                        vm.vcpus,
                        vm.state.to_ascii_uppercase(),
                        vm.pid.map(|p| p.to_string()).unwrap_or_else(|| "-".to_string())
                    );
                }
            }
        }
        VmCommands::Create {
            name,
            arch,
            machine,
            cpu,
            vcpus,
            ram_mb,
            disk_gb,
            disk,
            iso,
            create_disk,
            kernel,
            initrd,
            cmdline,
            display,
            from_nexus_os,
            no_net,
            no_serial,
        } => {
            let rec = if let Some(ver) = from_nexus_os {
                core.nexus_os_create_vm(&CreateNexusOsVmOptions {
                    name,
                    version: Some(ver),
                    vcpus,
                    ram_mb,
                })
                .map_err(|e| e.to_string())?
            } else {
                core.vm_create(&CreateVmOptions {
                    name,
                    architecture: arch,
                    machine_type: machine,
                    cpu_model: cpu,
                    vcpus,
                    ram_mb,
                    disk_gb,
                    disk_path: disk,
                    iso_path: iso,
                    create_disk,
                    kernel_path: kernel,
                    initrd_path: initrd,
                    cmdline,
                    display_backend: display,
                    enable_user_network: !no_net,
                    enable_serial_console: !no_serial,
                })
                .map_err(|e| e.to_string())?
            };
            if as_json {
                print_json(&rec)?;
            } else {
                println!("Created VM {} ('{}')", rec.id, rec.name);
                println!(
                    "  Arch/Machine: {} / {} (cpu: {})",
                    rec.architecture, rec.machine_type, rec.cpu_model
                );
                println!(
                    "  Resources:    {} vCPU | {} MB RAM | {} GB disk | accel: {}",
                    rec.vcpus, rec.ram_mb, rec.disk_gb, rec.acceleration
                );
                if let Some(k) = &rec.kernel_path {
                    println!("  Kernel:       {k}");
                }
                if let Some(i) = &rec.initrd_path {
                    println!("  Initrd:       {i}");
                }
                if let Some(d) = &rec.disk_path {
                    println!("  Disk:         {d}");
                }
                if let Some(i) = &rec.iso_path {
                    println!("  ISO:          {i}");
                }
                if let Some(s) = &rec.serial_log_path {
                    println!("  Serial Log:   {s}");
                }
            }
        }
        VmCommands::Start {
            vm_id,
            force_memory,
        } => {
            let view = core
                .vm_start(&vm_id, force_memory)
                .map_err(|e| e.to_string())?;
            if as_json {
                print_json(&view)?;
            } else {
                println!("VM {} ('{}') -> {}", view.id, view.name, view.state);
                if let Some(pid) = view.pid {
                    println!("  PID:        {pid}");
                }
                if let Some(ev) = &view.boot_evidence {
                    println!("  Boot Proof: {ev}");
                }
                if let Some(err) = &view.last_error {
                    println!("  Last Error: {err}");
                }
                if let Some(log) = &view.serial_log_path {
                    println!("  Serial Log: {log}");
                }
            }
            if view.state == nexus_vm::VmState::Failed {
                return Err(format!(
                    "VM '{}' failed to start: {}",
                    view.id,
                    view.last_error.unwrap_or_else(|| "unknown error".to_string())
                ));
            }
        }
        VmCommands::Stop { vm_id, force } => {
            let res = core.vm_stop(&vm_id, force).map_err(|e| e.to_string())?;
            if as_json {
                print_json(&res)?;
            } else {
                println!("VM {} -> {} ({})", res.id, res.state, res.message);
            }
        }
        VmCommands::Status { vm_id } => {
            let view = core.vm_status(&vm_id).map_err(|e| e.to_string())?;
            if as_json {
                print_json(&view)?;
            } else {
                println!("VM {} ('{}'): {}", view.id, view.name, view.state);
                println!(
                    "  PID:        {}",
                    view.pid.map(|p| p.to_string()).unwrap_or_else(|| "-".to_string())
                );
                if let Some(ev) = &view.boot_evidence {
                    println!("  Boot Proof: {ev}");
                }
                if let Some(err) = &view.last_error {
                    println!("  Last Error: {err}");
                }
            }
        }
        VmCommands::Inspect { vm_id } => {
            let info = core.vm_inspect(&vm_id).map_err(|e| e.to_string())?;
            if as_json {
                print_json(&info)?;
            } else {
                println!("VM {} ('{}')", info.record.id, info.record.name);
                println!("  State:        {}", info.record.state.to_ascii_uppercase());
                println!(
                    "  Arch/Machine: {} / {} (cpu: {})",
                    info.record.architecture, info.record.machine_type, info.record.cpu_model
                );
                println!(
                    "  Accel:        {} (effective)",
                    info.effective_acceleration
                );
                if let Some(note) = &info.acceleration_note {
                    println!("  Accel Note:   {note}");
                }
                println!(
                    "  Config:       {} vCPU | {} MB RAM | {} GB disk | display: {}",
                    info.record.vcpus,
                    info.record.ram_mb,
                    info.record.disk_gb,
                    info.record.display_backend
                );
                println!("  Memory Check: {:?} — {}", info.memory_assessment.decision, info.memory_assessment.message);
                if let Some(disk) = &info.disk_info {
                    println!(
                        "  Disk Image:   {} ({}, virtual {:.2} GB, actual {:.2} MB)",
                        disk.filename,
                        disk.format,
                        disk.virtual_size_bytes as f64 / (1024.0 * 1024.0 * 1024.0),
                        disk.actual_size_bytes as f64 / (1024.0 * 1024.0)
                    );
                } else if let Some(note) = &info.disk_status_note {
                    println!("  Disk Note:    {note}");
                }
                if let Some(m) = &info.host_process_metrics {
                    println!(
                        "  Host Process: CPU {:.1}% | RSS {} MB | uptime {}s (HOST QEMU metrics, not guest OS)",
                        m.cpu_percent, m.memory_used_mb, m.uptime_seconds
                    );
                } else {
                    println!("  Host Process: not running");
                }
                if let Some(rt) = &info.runtime {
                    if let Some(ev) = &rt.boot_evidence {
                        println!("  Boot Proof:   {ev}");
                    }
                    if let Some(err) = &rt.last_error {
                        println!("  Last Error:   {err}");
                    }
                }
            }
        }
        VmCommands::Logs {
            vm_id,
            lines,
            follow,
            export,
            clear,
            yes,
        } => {
            if clear {
                core.vm_clear_logs(&vm_id, yes).map_err(|e| e.to_string())?;
                println!("Cleared serial console log for '{vm_id}'.");
                return Ok(());
            }
            if let Some(dest) = export {
                let bytes = core
                    .vm_export_logs(&vm_id, &dest)
                    .map_err(|e| e.to_string())?;
                println!("Exported {bytes} bytes to {}", dest.display());
                return Ok(());
            }
            if follow {
                let path = core.vm_serial_log_path(&vm_id).map_err(|e| e.to_string())?;
                follow_log_file(&path, lines)?;
                return Ok(());
            }
            let out = core.vm_logs(&vm_id, lines).map_err(|e| e.to_string())?;
            if as_json {
                print_json(&out)?;
            } else if out.is_empty() {
                println!("(serial log is empty)");
            } else {
                for line in out {
                    println!("{line}");
                }
            }
        }
        VmCommands::Console { vm_id } => {
            let path = core.vm_serial_log_path(&vm_id).map_err(|e| e.to_string())?;
            println!("Streaming serial console for '{vm_id}' ({})", path.display());
            println!("Note: read-only detached serial stream; press Ctrl+C to detach (VM keeps running).");
            follow_log_file(&path, 80)?;
        }
        VmCommands::SerialExec {
            vm_id,
            cmd,
            wait_secs,
        } => {
            let out = core
                .vm_serial_send(&vm_id, &cmd, wait_secs)
                .map_err(|e| e.to_string())?;
            print!("{out}");
        }
        VmCommands::Delete {
            vm_id,
            yes,
            delete_disk,
        } => {
            let rec = core
                .vm_delete(&vm_id, yes, delete_disk)
                .map_err(|e| e.to_string())?;
            if as_json {
                print_json(&rec)?;
            } else {
                println!(
                    "Deleted VM {} ('{}') [disk_deleted={delete_disk}]",
                    rec.id, rec.name
                );
            }
        }
        VmCommands::Pause { vm_id } => {
            let v = core.vm_pause(&vm_id).map_err(|e| e.to_string())?;
            if as_json { print_json(&v)?; } else { println!("VM {} -> {}", v.id, v.state); }
        }
        VmCommands::Resume { vm_id } => {
            let v = core.vm_resume(&vm_id).map_err(|e| e.to_string())?;
            if as_json { print_json(&v)?; } else { println!("VM {} -> {}", v.id, v.state); }
        }
        VmCommands::Restart { vm_id, force_memory } => {
            let v = core.vm_restart(&vm_id, force_memory).map_err(|e| e.to_string())?;
            if as_json { print_json(&v)?; } else { println!("VM {} -> {} (PID {:?})", v.id, v.state, v.pid); }
        }
        VmCommands::Display { vm_id, backend } => {
            let rec = core.vm_set_display_backend(&vm_id, &backend).map_err(|e| e.to_string())?;
            if as_json { print_json(&rec)?; } else { println!("VM {} display_backend={}", rec.id, rec.display_backend); }
        }
        VmCommands::Snapshot { command } => match command {
            SnapshotSubcommands::List { vm_id } => {
                let list = core.vm_snapshot_list(&vm_id).map_err(|e| e.to_string())?;
                if as_json {
                    print_json(&list)?;
                } else if list.is_empty() {
                    println!("No snapshots for VM '{vm_id}'.");
                } else {
                    for s in list {
                        println!("{:<24} {:<10} {}", s.name, s.kind, s.created_at.as_deref().unwrap_or("-"));
                    }
                }
            }
            SnapshotSubcommands::Create { vm_id, name } => {
                let s = core.vm_snapshot_create(&vm_id, &name).map_err(|e| e.to_string())?;
                if as_json { print_json(&s)?; } else { println!("Created snapshot '{}' ({}) on {vm_id}.", s.name, s.kind); }
            }
            SnapshotSubcommands::Restore { vm_id, name } => {
                core.vm_snapshot_restore(&vm_id, &name).map_err(|e| e.to_string())?;
                println!("Restored snapshot '{name}' on {vm_id}.");
            }
            SnapshotSubcommands::Delete { vm_id, name, yes } => {
                core.vm_snapshot_delete(&vm_id, &name, yes).map_err(|e| e.to_string())?;
                println!("Deleted snapshot '{name}' on {vm_id}.");
            }
        },
        VmCommands::Export { vm_id, out } => {
            let bundle = core.vm_export_bundle(&vm_id, &out).map_err(|e| e.to_string())?;
            if as_json { print_json(&bundle)?; } else { println!("Exported VM '{}' to {}", bundle.vm.id, out.display()); }
        }
        VmCommands::Import { bundle, name } => {
            let rec = core.vm_import_bundle(&bundle, name).map_err(|e| e.to_string())?;
            if as_json { print_json(&rec)?; } else { println!("Imported VM '{}' ({})", rec.name, rec.id); }
        }
    }
    Ok(())
}

fn follow_log_file(path: &PathBuf, initial_lines: usize) -> Result<(), String> {
    if path.exists() {
        let lines = nexus_vm::read_log_tail(path, initial_lines).map_err(|e| e.to_string())?;
        for l in lines {
            println!("{l}");
        }
    } else {
        println!("(waiting for serial log file to be created: {})", path.display());
    }

    let mut offset = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    loop {
        std::thread::sleep(Duration::from_millis(350));
        if let Ok(meta) = std::fs::metadata(path) {
            if meta.len() < offset {
                offset = 0;
            }
            if meta.len() > offset {
                if let Ok(mut file) = std::fs::File::open(path) {
                    if file.seek(SeekFrom::Start(offset)).is_ok() {
                        let mut buf = Vec::new();
                        if file.read_to_end(&mut buf).is_ok() {
                            offset += buf.len() as u64;
                            print!("{}", String::from_utf8_lossy(&buf));
                        }
                    }
                }
            }
        }
    }
}

fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let mut out: String = s.chars().take(max.saturating_sub(1)).collect();
        out.push('…');
        out
    }
}

fn print_json<T: serde::Serialize>(val: &T) -> Result<(), String> {
    let text = serde_json::to_string_pretty(val).map_err(|e| e.to_string())?;
    println!("{text}");
    Ok(())
}
