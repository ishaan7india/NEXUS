use crate::{CoreError, CreateVmOptions, NexusCore};
use nexus_api::Architecture;
use nexus_device::VmRecord;
use nexus_os_manager::nexus_os::{discover_nexus_os_images, DiscoveredNexusOsImage};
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

    /// Provisions a VM from a checksum-verified NEXUS OS manifest image.
    /// Copies the golden `rootfs.ext4` to a dedicated per-VM writable disk under `images/`.
    pub fn nexus_os_create_vm(&self, opts: &CreateNexusOsVmOptions) -> Result<VmRecord, CoreError> {
        let images = self.nexus_os_images(true);
        if images.is_empty() {
            return Err(CoreError::Config(format!(
                "No NEXUS OS manifest images found under '{}'.",
                self.storage.images_dir().join("nexus-os").display()
            )));
        }

        let selected = match opts.version.as_deref().filter(|s| !s.trim().is_empty()) {
            Some(ver) => images
                .into_iter()
                .find(|i| i.manifest.version == ver.trim())
                .ok_or_else(|| {
                    CoreError::Config(format!("NEXUS OS version '{ver}' not found in images/nexus-os/"))
                })?,
            None => images.into_iter().last().expect("checked non-empty"),
        };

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
        if let Err(e) = std::fs::copy(&selected.rootfs_path, &vm_disk) {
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
