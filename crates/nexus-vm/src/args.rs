use crate::config::{VmConfig, VmError};
use nexus_api::{AccelerationType, Architecture};

/// Returns the effective acceleration backend and an optional explanation note.
/// Crucially, WHPX cannot accelerate ARM64 guests on an x86_64 Windows host, so TCG is enforced.
pub fn effective_acceleration(
    guest_arch: Architecture,
    requested: AccelerationType,
    host_arch: &str,
) -> (AccelerationType, Option<String>) {
    let host_is_x86 = matches!(host_arch, "x86_64" | "x86");
    let host_is_arm64 = matches!(host_arch, "aarch64" | "arm64");

    if guest_arch == Architecture::Arm64 && host_is_x86 {
        if requested != AccelerationType::Tcg && requested != AccelerationType::None {
            return (
                AccelerationType::Tcg,
                Some(format!(
                    "Host architecture is '{host_arch}'; '{requested}' cannot accelerate ARM64 guests. Falling back to TCG software emulation."
                )),
            );
        }
        return (AccelerationType::Tcg, None);
    }

    if guest_arch == Architecture::X86_64 && host_is_arm64 {
        if requested != AccelerationType::Tcg && requested != AccelerationType::None {
            return (
                AccelerationType::Tcg,
                Some(format!(
                    "Host architecture is '{host_arch}'; '{requested}' cannot accelerate x86_64 guests. Falling back to TCG software emulation."
                )),
            );
        }
        return (AccelerationType::Tcg, None);
    }

    (requested, None)
}

/// Builds a safe, argument-array QEMU command line (no shell string concatenation).
pub fn build_qemu_args(config: &VmConfig) -> Result<Vec<String>, VmError> {
    config.validate()?;
    let (accel, _) = effective_acceleration(config.arch, config.acceleration, &config.host_arch);

    let mut args = Vec::new();

    args.push("-machine".to_string());
    args.push(config.machine_type.clone());

    args.push("-cpu".to_string());
    args.push(config.cpu_model.clone());

    match accel {
        AccelerationType::Whpx => {
            args.extend(["-accel", "whpx,kernel-irqchip=off"].into_iter().map(String::from));
        }
        AccelerationType::Kvm => {
            args.extend(["-accel", "kvm"].into_iter().map(String::from));
        }
        AccelerationType::Hvf => {
            args.extend(["-accel", "hvf"].into_iter().map(String::from));
        }
        _ => {
            args.extend(["-accel", "tcg"].into_iter().map(String::from));
        }
    }

    args.push("-smp".to_string());
    args.push(config.vcpus.to_string());
    args.push("-m".to_string());
    args.push(format!("{}M", config.ram_mb));

    args.push("-display".to_string());
    args.push(config.display_backend.clone());

    if matches!(config.display_backend.as_str(), "gtk" | "sdl") {
        if config.arch == Architecture::Arm64 {
            args.extend(
                [
                    "-device",
                    "virtio-gpu-device",
                    "-device",
                    "virtio-keyboard-device",
                    "-device",
                    "virtio-tablet-device",
                ]
                .into_iter()
                .map(String::from),
            );
        } else {
            args.extend(
                [
                    "-device",
                    "virtio-gpu-pci",
                    "-device",
                    "virtio-keyboard-pci",
                    "-device",
                    "virtio-tablet-pci",
                ]
                .into_iter()
                .map(String::from),
            );
        }
    }

    if let Some(kernel) = &config.kernel_path {
        args.push("-kernel".to_string());
        args.push(kernel.display().to_string());
    }
    if let Some(initrd) = &config.initrd_path {
        args.push("-initrd".to_string());
        args.push(initrd.display().to_string());
    }
    if let Some(cmdline) = config.cmdline.as_deref().filter(|s| !s.trim().is_empty()) {
        args.push("-append".to_string());
        args.push(cmdline.to_string());
    }
    if let Some(disk) = &config.disk_path {
        // QEMU option parsing treats commas as delimiters.
        let disk_str = disk.display().to_string();
        if disk_str.contains(',') {
            return Err(VmError::InvalidConfig(format!(
                "disk path cannot contain commas: '{disk_str}'"
            )));
        }
        let fmt = disk
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_lowercase())
            .map(|e| match e.as_str() {
                "ext4" | "ext2" | "img" => "raw".to_string(),
                other => other.to_string(),
            })
            .filter(|e| matches!(e.as_str(), "qcow2" | "raw" | "vdi" | "vmdk" | "vhdx"))
            .unwrap_or_else(|| "qcow2".to_string());
        args.push("-drive".to_string());
        args.push(format!("file={disk_str},if=virtio,format={fmt}"));
    }
    if let Some(iso) = &config.iso_path {
        let iso_str = iso.display().to_string();
        if iso_str.contains(',') {
            return Err(VmError::InvalidConfig(format!(
                "ISO path cannot contain commas: '{iso_str}'"
            )));
        }
        // Attach read-only virtio block device so ARM64 Alpine initramfs mounts modloop & apks offline.
        args.push("-drive".to_string());
        args.push(format!("file={iso_str},if=virtio,readonly=on,format=raw"));
    }

    if config.enable_user_network {
        let mut netdev = "user,id=net0".to_string();
        for rule in &config.port_forwards {
            let proto = rule.protocol.to_ascii_lowercase();
            if !matches!(proto.as_str(), "tcp" | "udp") {
                return Err(VmError::InvalidConfig(format!(
                    "unsupported port-forward protocol '{}'",
                    rule.protocol
                )));
            }
            if rule.host_port < 1024 || rule.guest_port == 0 {
                return Err(VmError::InvalidConfig(format!(
                    "port forward {}:{} out of safe bounds (host_port must be >= 1024)",
                    rule.host_port, rule.guest_port
                )));
            }
            // Bind strictly to loopback 127.0.0.1 to prevent LAN exposure.
            netdev.push_str(&format!(
                ",hostfwd={proto}:127.0.0.1:{}-:{}",
                rule.host_port, rule.guest_port
            ));
        }
        if config.arch == Architecture::Arm64 {
            args.extend(
                [
                    "-netdev".to_string(),
                    netdev,
                    "-device".to_string(),
                    "virtio-net-device,netdev=net0".to_string(),
                ]
            );
        } else {
            args.extend(
                [
                    "-netdev".to_string(),
                    netdev,
                    "-device".to_string(),
                    "virtio-net-pci,netdev=net0".to_string(),
                ]
            );
        }
    }

    if config.enable_serial_console {
        if let Some(serial_port) = config.serial_port {
            let mut chardev = format!(
                "socket,id=ser0,host=127.0.0.1,port={serial_port},server=on,wait=off"
            );
            if let Some(log_path) = &config.serial_log_path {
                let log_str = log_path.display().to_string();
                if log_str.contains(',') {
                    return Err(VmError::InvalidConfig(format!(
                        "serial log path cannot contain commas: '{log_str}'"
                    )));
                }
                chardev.push_str(&format!(",logfile={log_str},logappend=on"));
            }
            args.push("-chardev".to_string());
            args.push(chardev);
            args.push("-serial".to_string());
            args.push("chardev:ser0".to_string());
        } else {
            args.push("-serial".to_string());
            if let Some(log_path) = &config.serial_log_path {
                let log_str = log_path.display().to_string();
                if log_str.contains(',') {
                    return Err(VmError::InvalidConfig(format!(
                        "serial log path cannot contain commas: '{log_str}'"
                    )));
                }
                args.push(format!("file:{log_str}"));
            } else {
                args.push("stdio".to_string());
            }
        }
    }

    if let Some(port) = config.qmp_port {
        args.push("-qmp".to_string());
        args.push(format!("tcp:127.0.0.1:{port},server=on,wait=off"));
    }

    args.push("-monitor".to_string());
    args.push("none".to_string());

    Ok(args)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn enforces_tcg_for_arm64_on_x86_64_host() {
        let (accel, note) =
            effective_acceleration(Architecture::Arm64, AccelerationType::Whpx, "x86_64");
        assert_eq!(accel, AccelerationType::Tcg);
        assert!(note.unwrap().contains("TCG"));
    }

    #[test]
    fn builds_arm64_args_with_serial_file_and_qmp() {
        let mut cfg = VmConfig::default_arm64();
        cfg.host_arch = "x86_64".to_string();
        cfg.acceleration = AccelerationType::Whpx;
        cfg.kernel_path = Some(PathBuf::from("N:\\NEXUS\\images\\alpine\\vmlinuz-virt"));
        cfg.initrd_path = Some(PathBuf::from("N:\\NEXUS\\images\\alpine\\initramfs-virt"));
        cfg.disk_path = Some(PathBuf::from("N:\\NEXUS\\images\\vm1.qcow2"));
        cfg.serial_log_path = Some(PathBuf::from("N:\\NEXUS\\logs\\vm1-serial.log"));
        cfg.qmp_port = Some(4444);

        let args = build_qemu_args(&cfg).unwrap();
        assert!(args.contains(&"virt".to_string()));
        assert!(args.contains(&"cortex-a57".to_string()));
        assert!(args.contains(&"tcg".to_string()));
        assert!(args.contains(&"512M".to_string()));
        assert!(args.iter().any(|a| a.starts_with("file:N:\\NEXUS\\logs\\vm1-serial.log")));
        assert!(args.contains(&"tcp:127.0.0.1:4444,server=on,wait=off".to_string()));
    }

    #[test]
    fn rejects_comma_in_disk_path() {
        let mut cfg = VmConfig::default_arm64();
        cfg.disk_path = Some(PathBuf::from("bad,disk.qcow2"));
        assert!(build_qemu_args(&cfg).is_err());
    }

    #[test]
    fn maps_ext4_rootfs_to_raw_and_supports_serial_socket() {
        let mut cfg = VmConfig::default_arm64();
        cfg.disk_path = Some(PathBuf::from("N:\\NEXUS\\images\\vm-genesis.ext4"));
        cfg.serial_log_path = Some(PathBuf::from("N:\\NEXUS\\logs\\vm-genesis-serial.log"));
        cfg.serial_port = Some(5555);
        let args = build_qemu_args(&cfg).unwrap();
        assert!(args.iter().any(|a| a.contains("format=raw")));
        assert!(args.contains(&"-chardev".to_string()));
        assert!(args.iter().any(|a| a.contains("port=5555") && a.contains("logappend=on")));
        assert!(args.contains(&"chardev:ser0".to_string()));
    }

    #[test]
    fn binds_port_forwards_strictly_to_loopback_and_rejects_privileged() {
        let mut cfg = VmConfig::default_arm64();
        cfg.port_forwards.push(crate::config::PortForwardRule {
            protocol: "tcp".to_string(),
            host_port: 8080,
            guest_port: 80,
        });
        let args = build_qemu_args(&cfg).unwrap();
        assert!(args.iter().any(|a| a.contains("hostfwd=tcp:127.0.0.1:8080-:80")));

        cfg.port_forwards[0].host_port = 80;
        assert!(build_qemu_args(&cfg).is_err());
    }
}
