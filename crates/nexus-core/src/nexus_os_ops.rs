use crate::{CoreError, CreateVmOptions, NexusCore};
use nexus_api::Architecture;
use nexus_device::VmRecord;
use nexus_os_manager::nexus_os::{
    discover_nexus_os_images, discover_nexus_os_images_detailed, load_and_inspect_manifest,
    DiscoveredNexusOsImage, NexusOsDiscoveryReport,
};
use nexus_vm::VmError;
use serde::{Deserialize, Serialize};
use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateNexusOsVmOptions {
    pub name: String,
    pub version: Option<String>,
    pub vcpus: Option<u32>,
    pub ram_mb: Option<u64>,
}

impl NexusCore {
    pub fn nexus_os_images(&self, verify_checksums: bool) -> Vec<DiscoveredNexusOsImage> {
        discover_nexus_os_images(self.storage.images_dir(), verify_checksums)
    }

    pub fn nexus_os_discovery_report(&self, verify_checksums: bool) -> NexusOsDiscoveryReport {
        discover_nexus_os_images_detailed(self.storage.images_dir(), verify_checksums)
    }

    /// Runs full SHA-256 verification against the manifest for a single installed NEXUS OS version.
    pub fn nexus_os_verify_image(&self, version: &str) -> Result<DiscoveredNexusOsImage, CoreError> {
        let trimmed = version.trim();
        if trimmed.is_empty() {
            return Err(CoreError::Config("NEXUS OS version must not be empty.".to_string()));
        }
        let report = self.nexus_os_discovery_report(false);
        let candidate = report
            .images
            .into_iter()
            .find(|i| i.manifest.version == trimmed)
            .ok_or_else(|| {
                CoreError::Config(format!(
                    "NEXUS OS version '{trimmed}' not found under '{}'.",
                    self.storage.images_dir().join("nexus-os").display()
                ))
            })?;
        load_and_inspect_manifest(&candidate.manifest_path, true).map_err(CoreError::Config)
    }

    /// Provisions a VM from a checksum-verified NEXUS OS manifest image.
    /// Verifies SHA-256 on the selected release only, then copies the golden `rootfs.ext4`
    /// to a dedicated per-VM writable disk under `images/`.
    pub fn nexus_os_create_vm(&self, opts: &CreateNexusOsVmOptions) -> Result<VmRecord, CoreError> {
        if opts.name.trim().is_empty() {
            return Err(CoreError::Config("VM name must not be empty.".to_string()));
        }
        let report = self.nexus_os_discovery_report(false);
        if report.images.is_empty() {
            let invalid_note = if report.invalid_releases.is_empty() {
                String::new()
            } else {
                format!(
                    " ({} invalid release folder(s) ignored)",
                    report.invalid_releases.len()
                )
            };
            return Err(CoreError::Config(format!(
                "No valid NEXUS OS manifest images found under '{}'{invalid_note}.",
                self.storage.images_dir().join("nexus-os").display()
            )));
        }

        let candidate = match opts.version.as_deref().filter(|s| !s.trim().is_empty()) {
            Some(ver) => report
                .images
                .into_iter()
                .find(|i| i.manifest.version == ver.trim())
                .ok_or_else(|| {
                    CoreError::Config(format!(
                        "NEXUS OS version '{}' not found in images/nexus-os/.",
                        ver.trim()
                    ))
                })?,
            None => report.images.into_iter().last().expect("checked non-empty"),
        };

        let selected = load_and_inspect_manifest(&candidate.manifest_path, true)
            .map_err(CoreError::Config)?;

        if !selected.verified {
            return Err(CoreError::Config(format!(
                "NEXUS OS {} failed verification: {}",
                selected.manifest.version,
                selected
                    .verification_error
                    .unwrap_or_else(|| "unknown verification error".to_string())
            )));
        }

        let arch: Architecture = selected
            .manifest
            .architecture
            .parse()
            .map_err(|e: String| CoreError::Config(format!("invalid manifest arch: {e}")))?;

        let rootfs_bytes = selected.manifest.artifacts["rootfs"].size_bytes;
        let disk_gb = ((rootfs_bytes as f64) / (1024.0 * 1024.0 * 1024.0)).ceil().max(1.0) as u32;
        self.storage.ensure_free_space(disk_gb as f64)?;

        let rec = self.vm_create(&CreateVmOptions {
            name: opts.name.clone(),
            architecture: arch,
            machine_type: Some(selected.manifest.machine_type.clone()),
            cpu_model: Some(selected.manifest.cpu_model.clone()),
            vcpus: opts.vcpus.or(Some(selected.manifest.recommended_vcpus)),
            ram_mb: opts.ram_mb.or(Some(selected.manifest.recommended_ram_mb)),
            disk_gb: Some(disk_gb),
            disk_path: None,
            iso_path: None,
            create_disk: false,
            kernel_path: Some(selected.kernel_path.clone()),
            initrd_path: None,
            cmdline: Some(selected.manifest.recommended_cmdline.clone()),
            display_backend: Some("none".to_string()),
            enable_user_network: true,
            enable_serial_console: true,
        })?;

        // Copy golden rootfs.ext4 to a dedicated per-VM writable disk so the exported image stays immutable.
        let vm_disk = self.storage.images_dir().join(format!("{}.ext4", rec.id));
        if vm_disk.exists() {
            let _ = self.vms.delete(&rec.id);
            return Err(CoreError::Config(format!(
                "Refusing to overwrite existing VM disk '{}'.",
                vm_disk.display()
            )));
        }
        if let Err(e) = std::fs::copy(&selected.rootfs_path, &vm_disk) {
            let _ = std::fs::remove_file(&vm_disk);
            let _ = self.vms.delete(&rec.id);
            return Err(e.into());
        }
        self.vms
            .set_disk_path(&rec.id, &vm_disk.display().to_string())?;
        let final_rec = self.vms.get(&rec.id)?;
        let vm_dir = self.storage.resolve_vm_dir(&final_rec.id)?;
        let json = serde_json::to_string_pretty(&final_rec)
            .map_err(|e| CoreError::Config(format!("failed to serialize VM config: {e}")))?;
        std::fs::write(vm_dir.join("vm.json"), json)?;

        let _ = self.vms.log_event(
            &final_rec.id,
            "nexus_os.provision",
            &format!(
                "Provisioned NEXUS OS {} ({}) from {} with writable disk {}",
                selected.manifest.version,
                selected.manifest.kernel_version,
                selected.manifest_path.display(),
                vm_disk.display()
            ),
        );
        Ok(final_rec)
    }

    /// Sends a command over a running VM's managed localhost serial TCP socket and returns captured output.
    pub fn vm_serial_send(
        &self,
        id: &str,
        command: &str,
        wait_secs: u64,
    ) -> Result<String, CoreError> {
        let rec = self.vms.get(id)?;
        let status = self.reconcile_vm_record(&rec)?;
        if !status.state.is_active() {
            return Err(VmError::Process(format!("VM '{id}' is not active (state={})", status.state)).into());
        }
        let vm_dir = self.storage.resolve_vm_dir(&rec.id)?;
        let rt = nexus_vm::VmRuntimeState::load(&nexus_vm::QemuBackend::runtime_path(&vm_dir))?
            .ok_or_else(|| VmError::Process(format!("runtime.json missing for VM '{id}'")))?;
        let port = rt.serial_port.ok_or_else(|| {
            VmError::Process(format!("VM '{id}' does not expose an interactive serial socket"))
        })?;

        let addr = format!("127.0.0.1:{port}");
        let mut stream = TcpStream::connect_timeout(
            &addr.parse().map_err(|e| VmError::Process(format!("bad serial addr: {e}")))?,
            Duration::from_secs(3),
        )
        .map_err(|e| VmError::Process(format!("failed to connect serial socket at {addr}: {e}")))?;
        let _ = stream.set_read_timeout(Some(Duration::from_millis(400)));
        let _ = stream.set_write_timeout(Some(Duration::from_secs(2)));

        let payload = format!("{command}\r\n");
        stream.write_all(payload.as_bytes())?;
        stream.flush()?;

        let deadline = Instant::now() + Duration::from_secs(wait_secs.clamp(1, 30));
        let mut out = Vec::new();
        let mut buf = [0u8; 4096];
        while Instant::now() < deadline {
            match stream.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => out.extend_from_slice(&buf[..n]),
                Err(ref e)
                    if e.kind() == std::io::ErrorKind::WouldBlock
                        || e.kind() == std::io::ErrorKind::TimedOut =>
                {
                    if !out.is_empty() {
                        // Give slow TCG guest a tiny extra grace window if still producing text.
                        std::thread::sleep(Duration::from_millis(200));
                    }
                }
                Err(e) => return Err(VmError::Io(e).into()),
            }
        }
        Ok(String::from_utf8_lossy(&out).into_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nexus_os_manager::nexus_os::sha256_file;
    use std::path::Path;

    fn write_test_release(images_dir: &Path, version: &str, kernel: &[u8], rootfs: &[u8]) -> std::path::PathBuf {
        let rel_dir = images_dir.join("nexus-os").join(version);
        std::fs::create_dir_all(&rel_dir).unwrap();
        let kpath = rel_dir.join("Image");
        let rpath = rel_dir.join("rootfs.ext4");
        std::fs::write(&kpath, kernel).unwrap();
        std::fs::write(&rpath, rootfs).unwrap();
        let manifest = serde_json::json!({
            "schema_version": 1,
            "os_id": "nexus",
            "os_name": "NEXUS OS",
            "version": version,
            "codename": "foundations",
            "milestone": "M5.3",
            "build_profile": "standard",
            "root_auth": "sha-crypt-shadow",
            "non_root_user": "nexus",
            "ssh_enabled": false,
            "architecture": "arm64",
            "machine_type": "virt",
            "cpu_model": "cortex-a57",
            "kernel_version": "6.18.7-nexus",
            "buildroot_version": "2026.02.3",
            "buildroot_branch": "2026.02.x",
            "init_system": "busybox-init",
            "libc": "glibc",
            "rootfs_format": "ext4",
            "rootfs_label": "NEXUS_ROOT",
            "persistent_log_dir": "/var/lib/nexus/log",
            "services": ["nexus-config", "nexus-health", "nexus-info", "nexus-log-rotate"],
            "recommended_ram_mb": 512,
            "recommended_vcpus": 2,
            "recommended_cmdline": "root=/dev/vda rootwait rw console=ttyAMA0",
            "boot_markers": ["NEXUS_OS_BOOT_COMPLETE", "nexus login:"],
            "built_at_utc": "2026-12-23T14:06:10Z",
            "artifacts": {
                "kernel": { "file": "Image", "size_bytes": kernel.len(), "sha256": sha256_file(&kpath).unwrap() },
                "rootfs": { "file": "rootfs.ext4", "size_bytes": rootfs.len(), "sha256": sha256_file(&rpath).unwrap() }
            }
        });
        std::fs::write(rel_dir.join("manifest.json"), manifest.to_string()).unwrap();
        rpath
    }

    #[test]
    fn nexus_os_create_vm_verifies_checksum_and_preserves_golden_rootfs() {
        let tmp = tempfile::tempdir().unwrap();
        let core = NexusCore::open_at(tmp.path().to_path_buf()).unwrap();
        let golden_rootfs = write_test_release(core.storage.images_dir(), "0.2.0", b"kernel-data", b"golden-ext4-data");
        let golden_hash_before = sha256_file(&golden_rootfs).unwrap();

        let bad_dir = core.storage.images_dir().join("nexus-os").join("broken");
        std::fs::create_dir_all(&bad_dir).unwrap();

        let report = core.nexus_os_discovery_report(false);
        assert_eq!(report.images.len(), 1);
        assert_eq!(report.invalid_releases.len(), 1);

        let verified = core.nexus_os_verify_image("0.2.0").unwrap();
        assert!(verified.verified);
        assert!(verified.checksums_checked);
        assert!(core.nexus_os_verify_image("9.9.9").is_err());

        let vm = core
            .nexus_os_create_vm(&CreateNexusOsVmOptions {
                name: "Stage4 Test VM".to_string(),
                version: Some("0.2.0".to_string()),
                vcpus: None,
                ram_mb: None,
            })
            .unwrap();

        let vm_disk = std::path::PathBuf::from(vm.disk_path.as_deref().unwrap());
        assert!(vm_disk.is_file());
        assert_ne!(vm_disk, golden_rootfs);

        // Mutating the VM disk copy must not alter the golden image.
        std::fs::write(&vm_disk, b"mutated-vm-ext4-data").unwrap();
        assert_eq!(sha256_file(&golden_rootfs).unwrap(), golden_hash_before);

        // Tampering with golden image must cause verification & VM creation to fail.
        std::fs::write(&golden_rootfs, b"tampered-ext4-da").unwrap();
        let tampered = core.nexus_os_verify_image("0.2.0").unwrap();
        assert!(!tampered.verified);
        assert!(core
            .nexus_os_create_vm(&CreateNexusOsVmOptions {
                name: "Should Fail".to_string(),
                version: Some("0.2.0".to_string()),
                vcpus: None,
                ram_mb: None,
            })
            .is_err());
    }
}
