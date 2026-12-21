pub mod android_cmd;
mod vm_cmd;

use android_cmd::{handle_android, AndroidCommands};
use clap::{Parser, Subcommand};
use nexus_api::{Architecture, OsType};
use nexus_core::{init_tracing, NexusCore};
use nexus_device::{CreateDeviceRequest, DeviceConfigPatch};
use std::process::ExitCode;
use vm_cmd::{handle_vm, VmCommands};

#[derive(Parser)]
#[command(
    name = "nexus",
    version,
    about = "NEXUS — Universal Mobile Emulation & Operating System Platform CLI"
)]
struct Cli {
    /// Emit machine-readable JSON output where supported.
    #[arg(long, global = true)]
    json: bool,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Host hardware, storage, and virtualization information.
    System {
        #[command(subcommand)]
        command: SystemCommands,
    },
    /// Manage virtual mobile devices.
    Device {
        #[command(subcommand)]
        command: DeviceCommands,
    },
    /// Manage official Android SDK, AVDs, Emulator, and ADB (Milestone 4).
    Android {
        #[command(subcommand)]
        command: AndroidCommands,
    },
    /// Manage QEMU virtual machines (Milestone 2).
    Vm {
        #[command(subcommand)]
        command: VmCommands,
    },
    /// List supported operating systems and local runtime availability.
    Os {
        #[command(subcommand)]
        command: OsCommands,
    },
    /// Show activity logs for a device.
    Logs {
        device_id: String,
        #[arg(long, default_value_t = 30)]
        lines: usize,
    },
    /// Run environment diagnostics for virtualization, storage, and toolchains.
    Doctor,
}

#[derive(Subcommand)]
enum SystemCommands {
    /// Display host hardware, storage backing path, virtualization, and tool presence.
    Info,
}

#[derive(Subcommand)]
enum OsCommands {
    /// List operating system targets and honest execution modes.
    List,
    /// Inspect discovered NEXUS OS manifest images (with optional SHA-256 verification).
    NexusOs {
        #[arg(long)]
        verify: bool,
    },
}

#[derive(Subcommand)]
enum DeviceCommands {
    /// List provisioned virtual devices.
    List,
    /// Create a new virtual device record and storage directory.
    Create {
        #[arg(long)]
        name: String,
        #[arg(long)]
        os: OsType,
        #[arg(long)]
        arch: Option<Architecture>,
        #[arg(long)]
        os_version: Option<String>,
        #[arg(long)]
        manufacturer: Option<String>,
        #[arg(long)]
        vcpus: Option<u32>,
        #[arg(long)]
        ram_mb: Option<u64>,
        #[arg(long)]
        disk_gb: Option<u32>,
    },
    /// Update hardware or display configuration of a device.
    Configure {
        device_id: String,
        #[arg(long)]
        name: Option<String>,
        #[arg(long)]
        vcpus: Option<u32>,
        #[arg(long)]
        ram_mb: Option<u64>,
        #[arg(long)]
        width: Option<u32>,
        #[arg(long)]
        height: Option<u32>,
        #[arg(long)]
        dpi: Option<u32>,
    },
    /// Start a virtual device (Milestone 2+ runtime required).
    Start { device_id: String },
    /// Stop a running virtual device.
    Stop { device_id: String },
    /// Delete a virtual device (requires --yes; storage preserved unless --delete-storage is set).
    Delete {
        device_id: String,
        #[arg(long)]
        yes: bool,
        #[arg(long)]
        delete_storage: bool,
    },
    /// Create a snapshot for a virtual device (Milestone 7).
    Snapshot {
        device_id: String,
        #[arg(long, default_value = "snapshot")]
        name: String,
    },
}

#[tokio::main]
async fn main() -> ExitCode {
    let cli = Cli::parse();
    init_tracing("warn");

    let core = match NexusCore::open_default() {
        Ok(c) => c,
        Err(err) => {
            eprintln!("error: failed to initialize NEXUS Core: {err}");
            return ExitCode::FAILURE;
        }
    };

    match run(cli, &core).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(msg) => {
            eprintln!("error: {msg}");
            ExitCode::FAILURE
        }
    }
}

async fn run(cli: Cli, core: &NexusCore) -> Result<(), String> {
    let as_json = cli.json;
    match cli.command {
        Commands::System {
            command: SystemCommands::Info,
        } => {
            let report = core.system_info();
            if as_json {
                print_json(&report)?;
            } else {
                println!("NEXUS v{}", report.nexus_version);
                println!("Host OS:        {} {}", report.os_name, report.os_version);
                println!("Architecture:   {}", report.host_arch);
                println!(
                    "CPU:            {} ({} cores / {} logical)",
                    report.cpu_brand, report.physical_cores, report.logical_processors
                );
                println!(
                    "Memory:         {} MB free / {} MB total",
                    report.available_ram_mb, report.total_ram_mb
                );
                if let Some(gpu) = &report.gpu_name {
                    println!("GPU:            {gpu}");
                }
                println!("\nStorage:");
                println!("  Workspace:    {}", report.storage.workspace_root);
                println!("  Backing Path: {}", report.storage.resolved_backing_path);
                if report.storage.is_subst_mapped {
                    println!(
                        "  Drive Map:    subst ({}) -> local path",
                        report.storage.subst_source_drive.as_deref().unwrap_or("?")
                    );
                }
                let total_gb = report.storage.total_bytes as f64 / (1024.0 * 1024.0 * 1024.0);
                let free_gb = report.storage.available_bytes as f64 / (1024.0 * 1024.0 * 1024.0);
                println!(
                    "  Capacity:     {free_gb:.1} GB free / {total_gb:.1} GB total ({})",
                    report.storage.mount_point
                );
                println!(
                    "  Cloud Risk:   {}",
                    if report.storage.cloud_sync_risk { "YES" } else { "no" }
                );

                println!("\nVirtualization:");
                println!("  Hypervisor:   {}", report.virtualization.hypervisor_present);
                println!("  WHPX DLL:     {}", report.virtualization.whpx_dll_present);
                if let Some(f) = &report.virtualization.hypervisor_platform_feature {
                    println!("  WHP Feature:  {f}");
                }
                if let Some(f) = &report.virtualization.virtual_machine_platform_feature {
                    println!("  VMP Feature:  {f}");
                }
                println!("  Accel Rec:    {}", report.virtualization.recommended_acceleration);
                println!("  QEMU:         {}", if report.virtualization.qemu_installed {
                    report.virtualization.qemu_version.as_deref().unwrap_or("installed")
                } else {
                    "not installed"
                });
                println!("  Note:         {}", report.virtualization.vt_status_note);

                println!("\nResource Budget (16 GB Host Tuned):");
                println!(
                    "  Default VM:   {} MB RAM, {} vCPUs",
                    report.resource_budget.recommended_default_ram_mb,
                    report.resource_budget.recommended_default_vcpus
                );
                println!(
                    "  Max Safe VM:  {} MB RAM, {} vCPUs (max {} heavy VM concurrent)",
                    report.resource_budget.max_safe_vm_ram_mb,
                    report.resource_budget.max_safe_vm_vcpus,
                    report.resource_budget.max_concurrent_heavy_vms
                );
                if let Some(warn) = &report.resource_budget.low_memory_message {
                    println!("  WARNING:      {warn}");
                }
            }
        }
        Commands::Doctor => {
            let report = core.doctor();
            if as_json {
                print_json(&report)?;
            } else {
                println!(
                    "NEXUS Doctor — Overall: {} ({} pass, {} warn, {} fail)",
                    report.overall_status, report.passed, report.warnings, report.failed
                );
                println!();
                for check in &report.checks {
                    println!("[{:<4}] {} — {}", check.status, check.id, check.summary);
                    println!("       {}", check.detail);
                    if let Some(rem) = &check.remediation {
                        println!("       hint: {rem}");
                    }
                }
            }
            if report.failed > 0 {
                return Err("doctor reported one or more failing checks".to_string());
            }
        }
        Commands::Android { command } => {
            handle_android(command, core, as_json)?;
        }
        Commands::Vm { command } => {
            handle_vm(command, core, as_json)?;
        }
        Commands::Os { command } => match command {
            OsCommands::List => {
                let entries = core.os_list();
                if as_json {
                    print_json(&entries)?;
                } else {
                    println!("{:<15} {:<24} {:<12} {:<8} {}", "OS", "MODE", "STATUS", "GENUINE", "LOCAL");
                    println!("{}", "-".repeat(78));
                    for e in entries {
                        println!(
                            "{:<15} {:<24} {:<12} {:<8} {}",
                            e.os_type,
                            e.execution_mode,
                            e.implementation_status,
                            if e.genuine_os_execution { "yes" } else { "sim" },
                            if e.available_locally { "ready" } else { "missing" }
                        );
                    }
                }
            }
            OsCommands::NexusOs { verify } => {
                let images = core.nexus_os_images(verify);
                if as_json {
                    print_json(&images)?;
                } else if images.is_empty() {
                    println!("No NEXUS OS manifest images discovered under images/nexus-os/.");
                } else {
                    for img in images {
                        println!(
                            "{} {} ({}) — {} / {} / {} | kernel={} | verified={} (checksums_checked={})",
                            img.manifest.os_name,
                            img.manifest.version,
                            img.manifest.codename,
                            img.manifest.architecture,
                            img.manifest.machine_type,
                            img.manifest.cpu_model,
                            img.manifest.kernel_version,
                            img.verified,
                            img.checksums_checked
                        );
                        println!("  Manifest: {}", img.manifest_path.display());
                        println!("  Kernel:   {}", img.kernel_path.display());
                        println!("  Rootfs:   {}", img.rootfs_path.display());
                        if let Some(err) = &img.verification_error {
                            println!("  Error:    {err}");
                        }
                    }
                }
            }
        },
        Commands::Device { command } => match command {
            DeviceCommands::List => {
                let devices = core.device_list().map_err(|e| e.to_string())?;
                if as_json {
                    print_json(&devices)?;
                } else if devices.is_empty() {
                    println!("No virtual devices configured yet.");
                    println!("Create one with: nexus device create --name \"My Android\" --os android");
                } else {
                    println!("{:<14} {:<20} {:<15} {:<8} {:<8} {}", "ID", "NAME", "OS", "ARCH", "RAM(MB)", "STATUS");
                    println!("{}", "-".repeat(78));
                    for d in devices {
                        println!(
                            "{:<14} {:<20} {:<15} {:<8} {:<8} {}",
                            d.id, d.name, d.os_type, d.architecture, d.hardware.ram_mb, d.status
                        );
                    }
                }
            }
            DeviceCommands::Create {
                name,
                os,
                arch,
                os_version,
                manufacturer,
                vcpus,
                ram_mb,
                disk_gb,
            } => {
                let dev = core
                    .device_create(&CreateDeviceRequest {
                        name,
                        manufacturer,
                        os_type: os,
                        os_version,
                        architecture: arch,
                        vcpus,
                        ram_mb,
                        disk_gb,
                    })
                    .map_err(|e| e.to_string())?;
                if as_json {
                    print_json(&dev)?;
                } else {
                    println!("Created device {} ('{}')", dev.id, dev.name);
                    println!("  OS:      {} ({})", dev.os_type, dev.os_version);
                    println!(
                        "  HW:      {} | {} vCPU | {} MB RAM | {} GB disk",
                        dev.architecture, dev.hardware.vcpus, dev.hardware.ram_mb, dev.hardware.disk_gb
                    );
                    println!("  Storage: {}", dev.storage_path);
                }
            }
            DeviceCommands::Configure {
                device_id,
                name,
                vcpus,
                ram_mb,
                width,
                height,
                dpi,
            } => {
                let dev = core
                    .device_configure(
                        &device_id,
                        &DeviceConfigPatch {
                            name,
                            vcpus,
                            ram_mb,
                            width,
                            height,
                            dpi,
                        },
                    )
                    .map_err(|e| e.to_string())?;
                if as_json {
                    print_json(&dev)?;
                } else {
                    println!(
                        "Updated {} ('{}'): {} vCPU, {} MB RAM, {}x{} @ {}dpi",
                        dev.id,
                        dev.name,
                        dev.hardware.vcpus,
                        dev.hardware.ram_mb,
                        dev.hardware.screen.width,
                        dev.hardware.screen.height,
                        dev.hardware.screen.dpi
                    );
                }
            }
            DeviceCommands::Start { device_id } => {
                let status = core.device_start(&device_id).await.map_err(|e| e.to_string())?;
                if as_json {
                    print_json(&status)?;
                } else {
                    println!("Device {} state: {:?}", status.id, status.state);
                }
            }
            DeviceCommands::Stop { device_id } => {
                let status = core.device_stop(&device_id).await.map_err(|e| e.to_string())?;
                if as_json {
                    print_json(&status)?;
                } else {
                    println!("Device {} state: {:?}", status.id, status.state);
                }
            }
            DeviceCommands::Delete {
                device_id,
                yes,
                delete_storage,
            } => {
                let dev = core
                    .device_delete(&device_id, yes, delete_storage)
                    .map_err(|e| e.to_string())?;
                if as_json {
                    print_json(&dev)?;
                } else {
                    println!(
                        "Deleted device {} ('{}') [storage_deleted={delete_storage}]",
                        dev.id, dev.name
                    );
                }
            }
            DeviceCommands::Snapshot { device_id, name } => {
                let snap = core
                    .device_snapshot(&device_id, &name)
                    .await
                    .map_err(|e| e.to_string())?;
                println!("Created snapshot: {snap}");
            }
        },
        Commands::Logs { device_id, lines } => {
            let entries = core.device_logs(&device_id, lines).map_err(|e| e.to_string())?;
            if as_json {
                print_json(&entries)?;
            } else if entries.is_empty() {
                println!("No activity logs recorded for '{device_id}'.");
            } else {
                for entry in entries {
                    println!(
                        "{}  [{:<16}]  {}",
                        entry.created_at.format("%Y-%m-%d %H:%M:%S UTC"),
                        entry.action,
                        entry.detail
                    );
                }
            }
        }
    }
    Ok(())
}

fn print_json<T: serde::Serialize>(val: &T) -> Result<(), String> {
    let text = serde_json::to_string_pretty(val).map_err(|e| e.to_string())?;
    println!("{text}");
    Ok(())
}
