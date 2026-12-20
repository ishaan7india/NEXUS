use clap::Subcommand;
use nexus_core::NexusCore;
use nexus_os_manager::android::AvdConfigOptions;
use std::path::PathBuf;

#[derive(Subcommand)]
pub enum AndroidCommands {
    /// Run diagnostics for Android SDK, JDK, Emulator, ADB, system images, and WHPX.
    Doctor,
    /// Display detected Android SDK locations, versions, platforms, and system images.
    Sdk,
    /// Manage Android Virtual Devices (AVDs).
    Avd {
        #[command(subcommand)]
        command: AvdSubcommands,
    },
    /// Inspect connected Android emulators and run controlled ADB queries.
    Adb {
        #[command(subcommand)]
        command: AdbSubcommands,
    },
    /// Manage installed Android applications via ADB.
    Apps {
        #[command(subcommand)]
        command: AppsSubcommands,
    },
    /// Install an APK file onto a running Android emulator via ADB.
    Install {
        apk_path: PathBuf,
        #[arg(long)]
        serial: Option<String>,
    },
    /// Push a local file to Android shared storage.
    Push {
        serial: String,
        local: PathBuf,
        remote: String,
    },
    /// Pull a file from Android shared storage to the host.
    Pull {
        serial: String,
        remote: String,
        local: PathBuf,
    },
}

#[derive(Subcommand)]
pub enum AvdSubcommands {
    List,
    Inspect { name: String },
    Create {
        #[arg(long)]
        name: String,
        #[arg(long)]
        image: String,
        #[arg(long)]
        device: Option<String>,
        #[arg(long, default_value_t = 2048)]
        ram_mb: u64,
        #[arg(long, default_value_t = 6)]
        disk_gb: u32,
        #[arg(long)]
        width: Option<u32>,
        #[arg(long)]
        height: Option<u32>,
        #[arg(long)]
        density: Option<u32>,
    },
    Start {
        name: String,
        #[arg(long)]
        ram_mb: Option<u64>,
        #[arg(long)]
        no_window: bool,
        #[arg(long)]
        force_memory: bool,
    },
    Stop {
        name: String,
        #[arg(long)]
        force: bool,
    },
    Delete {
        name: String,
        #[arg(long)]
        yes: bool,
    },
}

#[derive(Subcommand)]
pub enum AdbSubcommands {
    Devices,
    Info { serial: String },
    Logcat {
        serial: String,
        #[arg(long, default_value_t = 120)]
        lines: usize,
        #[arg(long)]
        filter: Option<String>,
        #[arg(long)]
        clear: bool,
    },
}

#[derive(Subcommand)]
pub enum AppsSubcommands {
    List {
        serial: String,
        #[arg(long)]
        all: bool,
    },
    Uninstall {
        serial: String,
        package: String,
    },
    Launch {
        serial: String,
        package: String,
    },
    Stop {
        serial: String,
        package: String,
    },
}

pub fn handle_android(cmd: AndroidCommands, core: &NexusCore, as_json: bool) -> Result<(), String> {
    match cmd {
        AndroidCommands::Doctor => {
            let report = core.android_doctor();
            if as_json {
                print_json(&report)?;
            } else {
                println!("NEXUS Android Doctor — Overall: {}", report.overall_status);
                println!();
                for c in &report.checks {
                    println!("[{:<4}] {} — {}", c.status, c.id, c.summary);
                    println!("       {}", c.detail);
                    if let Some(h) = &c.remediation {
                        println!("       hint: {h}");
                    }
                }
            }
        }
        AndroidCommands::Sdk => {
            let sdk = core.android_sdk_details();
            if as_json {
                print_json(&sdk)?;
            } else {
                println!("Installed:       {}", sdk.installed);
                println!("Ready:           {}", sdk.ready_for_emulator);
                println!("SDK Dir:         {}", sdk.sdk_dir.as_deref().unwrap_or("not detected"));
                println!("Java:            {} ({})", sdk.java_path.as_deref().unwrap_or("missing"), sdk.java_version.as_deref().unwrap_or("-"));
                println!("Emulator:        {} ({})", sdk.emulator_path.as_deref().unwrap_or("missing"), sdk.emulator_version.as_deref().unwrap_or("-"));
                println!("ADB:             {} ({})", sdk.adb_path.as_deref().unwrap_or("missing"), sdk.adb_version.as_deref().unwrap_or("-"));
                println!("sdkmanager:      {}", sdk.sdkmanager_path.as_deref().unwrap_or("missing"));
                println!("avdmanager:      {}", sdk.avdmanager_path.as_deref().unwrap_or("missing"));
                println!("Platforms:       {}", if sdk.installed_platforms.is_empty() { "none".to_string() } else { sdk.installed_platforms.join(", ") });
                println!("System Images:   {}", sdk.installed_system_images.len());
                for img in &sdk.installed_system_images {
                    println!("  - {} (API {}, {}, {})", img.package_id, img.api_level, img.tag, img.abi);
                }
                println!("AVDs:            {}", if sdk.avd_names.is_empty() { "none".to_string() } else { sdk.avd_names.join(", ") });
            }
        }
        AndroidCommands::Avd { command } => match command {
            AvdSubcommands::List => {
                let avds = core.android_avd_list().map_err(|e| e.to_string())?;
                if as_json {
                    print_json(&avds)?;
                } else if avds.is_empty() {
                    println!("No Android Virtual Devices (AVDs) found.");
                } else {
                    println!("{:<20} {:<6} {:<8} {:<8} {:<10} {}", "NAME", "API", "ABI", "RAM(MB)", "STATE", "SERIAL");
                    println!("{}", "-".repeat(72));
                    for a in avds {
                        println!(
                            "{:<20} {:<6} {:<8} {:<8} {:<10} {}",
                            a.info.name,
                            a.info.api_level.as_deref().unwrap_or("?"),
                            a.info.abi.as_deref().unwrap_or("?"),
                            a.info.ram_mb.map(|v| v.to_string()).unwrap_or_else(|| "?".to_string()),
                            a.runtime.state.to_ascii_uppercase(),
                            a.runtime.serial.as_deref().unwrap_or("-")
                        );
                    }
                }
            }
            AvdSubcommands::Inspect { name } => {
                let view = core.android_avd_inspect(&name).map_err(|e| e.to_string())?;
                if as_json {
                    print_json(&view)?;
                } else {
                    println!("AVD '{}' ({})", view.info.name, view.runtime.state.to_ascii_uppercase());
                    println!("  Path:     {}", view.info.path);
                    println!("  API/ABI:  {} / {}", view.info.api_level.as_deref().unwrap_or("?"), view.info.abi.as_deref().unwrap_or("?"));
                    println!("  RAM/Disk: {:?} MB / {}", view.info.ram_mb, view.info.disk_size.as_deref().unwrap_or("?"));
                    println!("  Screen:   {:?}x{:?} @ {:?}dpi", view.info.screen_width, view.info.screen_height, view.info.screen_density);
                    println!("  Serial:   {}", view.runtime.serial.as_deref().unwrap_or("-"));
                    if let Some(m) = &view.host_process_metrics {
                        let children = if m.child_processes.is_empty() {
                            "none".to_string()
                        } else {
                            m.child_processes.join(", ")
                        };
                        println!(
                            "  Host Tree: CPU {:.1}% | Aggregate RSS {} MB (launcher {} MB, {} proc(s): {}) | uptime {}s",
                            m.cpu_percent, m.memory_used_mb, m.launcher_memory_mb, m.process_count, children, m.uptime_seconds
                        );
                    }
                    if let Some(w) = &view.memory_warning {
                        println!("  WARNING:  {w}");
                    }
                }
            }
            AvdSubcommands::Create {
                name,
                image,
                device,
                ram_mb,
                disk_gb,
                width,
                height,
                density,
            } => {
                let created = core
                    .android_avd_create(&AvdConfigOptions {
                        name,
                        system_image_package: image,
                        device_profile: device,
                        ram_mb: Some(ram_mb),
                        disk_gb: Some(disk_gb),
                        screen_width: width,
                        screen_height: height,
                        screen_density: density,
                    })
                    .map_err(|e| e.to_string())?;
                if as_json {
                    print_json(&created)?;
                } else {
                    println!("Created Android AVD '{}' at {}", created.name, created.path);
                }
            }
            AvdSubcommands::Start {
                name,
                ram_mb,
                no_window,
                force_memory,
            } => {
                let rt = core
                    .android_avd_start(&name, ram_mb, no_window, force_memory)
                    .map_err(|e| e.to_string())?;
                if as_json {
                    print_json(&rt)?;
                } else {
                    println!("Started Android AVD '{}' -> {} (pid={:?})", rt.avd_name, rt.state.to_ascii_uppercase(), rt.pid);
                }
            }
            AvdSubcommands::Stop { name, force } => {
                let rt = core
                    .android_avd_stop(&name, force)
                    .map_err(|e| e.to_string())?;
                if as_json {
                    print_json(&rt)?;
                } else {
                    println!("Stopped Android AVD '{}' -> {}", rt.avd_name, rt.state.to_ascii_uppercase());
                }
            }
            AvdSubcommands::Delete { name, yes } => {
                core.android_avd_delete(&name, yes).map_err(|e| e.to_string())?;
                println!("Deleted Android AVD '{name}'.");
            }
        },
        AndroidCommands::Adb { command } => match command {
            AdbSubcommands::Devices => {
                let devs = core.android_adb_devices().map_err(|e| e.to_string())?;
                if as_json {
                    print_json(&devs)?;
                } else if devs.is_empty() {
                    println!("No ADB devices connected.");
                } else {
                    for d in devs {
                        println!("{}  {:<10} model={} emu={}", d.serial, d.state, d.model.as_deref().unwrap_or("-"), d.is_emulator);
                    }
                }
            }
            AdbSubcommands::Info { serial } => {
                let info = core.android_device_info(&serial).map_err(|e| e.to_string())?;
                if as_json {
                    print_json(&info)?;
                } else {
                    println!("Device:       {}", info.serial);
                    println!("Model:        {} ({})", info.model.as_deref().unwrap_or("-"), info.manufacturer.as_deref().unwrap_or("-"));
                    println!("Android/API:  {} (API {})", info.android_version.as_deref().unwrap_or("-"), info.api_level.as_deref().unwrap_or("-"));
                    println!("ABI:          {}", info.abi.as_deref().unwrap_or("-"));
                    println!("Screen:       {} / {}", info.screen_size.as_deref().unwrap_or("-"), info.screen_density.as_deref().unwrap_or("-"));
                    println!("Boot Done:    {}", info.boot_completed);
                    println!("Battery:      {:?}% ({})", info.battery.level, info.battery.powered.as_deref().unwrap_or("-"));
                }
            }
            AdbSubcommands::Logcat {
                serial,
                lines,
                filter,
                clear,
            } => {
                if clear {
                    core.android_clear_logcat(&serial).map_err(|e| e.to_string())?;
                    println!("Cleared logcat on '{serial}'.");
                } else {
                    let out = core
                        .android_logcat(&serial, lines, filter.as_deref())
                        .map_err(|e| e.to_string())?;
                    if as_json {
                        print_json(&out)?;
                    } else {
                        for line in out {
                            println!("{line}");
                        }
                    }
                }
            }
        },
        AndroidCommands::Apps { command } => match command {
            AppsSubcommands::List { serial, all } => {
                let pkgs = core
                    .android_list_packages(&serial, !all)
                    .map_err(|e| e.to_string())?;
                if as_json {
                    print_json(&pkgs)?;
                } else if pkgs.is_empty() {
                    println!("No matching packages found on '{serial}'.");
                } else {
                    for p in pkgs {
                        println!("{p}");
                    }
                }
            }
            AppsSubcommands::Uninstall { serial, package } => {
                let out = core
                    .android_uninstall_package(&serial, &package)
                    .map_err(|e| e.to_string())?;
                println!("{}", out.trim());
            }
            AppsSubcommands::Launch { serial, package } => {
                let out = core
                    .android_launch_app(&serial, &package)
                    .map_err(|e| e.to_string())?;
                println!("{}", out.trim());
            }
            AppsSubcommands::Stop { serial, package } => {
                core.android_force_stop(&serial, &package)
                    .map_err(|e| e.to_string())?;
                println!("Force-stopped '{package}' on '{serial}'.");
            }
        },
        AndroidCommands::Install { apk_path, serial } => {
            let target_serial = match serial {
                Some(s) => s,
                None => {
                    let devs = core.android_adb_devices().map_err(|e| e.to_string())?;
                    devs.into_iter()
                        .find(|d| d.state == "device")
                        .map(|d| d.serial)
                        .ok_or_else(|| "no online ADB device found; start an emulator or pass --serial".to_string())?
                }
            };
            let out = core
                .android_install_apk(&target_serial, &apk_path)
                .map_err(|e| e.to_string())?;
            println!("{}", out.trim());
        }
        AndroidCommands::Push {
            serial,
            local,
            remote,
        } => {
            let out = core
                .android_push_file(&serial, &local, &remote)
                .map_err(|e| e.to_string())?;
            println!("{}", out.trim());
        }
        AndroidCommands::Pull {
            serial,
            remote,
            local,
        } => {
            let out = core
                .android_pull_file(&serial, &remote, &local)
                .map_err(|e| e.to_string())?;
            println!("{}", out.trim());
        }
    }
    Ok(())
}

fn print_json<T: serde::Serialize>(val: &T) -> Result<(), String> {
    let text = serde_json::to_string_pretty(val).map_err(|e| e.to_string())?;
    println!("{text}");
    Ok(())
}
