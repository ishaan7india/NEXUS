use crate::config::VmError;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::process::Command;

const SUPPORTED_FORMATS: &[&str] = &["qcow2", "raw", "vdi", "vmdk", "vhdx"];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiskInfo {
    pub filename: String,
    pub format: String,
    #[serde(rename = "virtual-size")]
    pub virtual_size_bytes: u64,
    #[serde(rename = "actual-size", default)]
    pub actual_size_bytes: u64,
    #[serde(rename = "backing-filename")]
    pub backing_filename: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotEntry {
    pub name: String,
    pub kind: String,
    pub size_bytes: Option<u64>,
    pub created_at: Option<String>,
}

pub struct QemuImgManager {
    binary: Option<PathBuf>,
}

impl QemuImgManager {
    pub fn new(binary: Option<PathBuf>) -> Self {
        Self { binary }
    }

    pub fn is_available(&self) -> bool {
        self.binary.as_ref().is_some_and(|p| p.is_file())
    }

    pub fn binary_path(&self) -> Option<&Path> {
        self.binary.as_deref()
    }

    fn require_binary(&self) -> Result<&Path, VmError> {
        self.binary
            .as_deref()
            .filter(|p| p.is_file())
            .ok_or(VmError::QemuImgNotInstalled)
    }

    pub fn create_disk(&self, path: &Path, size_gb: u32, format: &str) -> Result<(), VmError> {
        let bin = self.require_binary()?;
        let fmt = validate_disk_format(format)?;
        validate_disk_path(path)?;
        if size_gb == 0 || size_gb > 256 {
            return Err(VmError::Disk(format!(
                "disk size must be between 1 and 256 GB, got {size_gb}"
            )));
        }
        if path.exists() {
            return Err(VmError::Disk(format!(
                "refusing to overwrite existing disk image '{}'",
                path.display()
            )));
        }
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        let size_arg = format!("{size_gb}G");
        let out = Command::new(bin)
            .args(["create", "-f", fmt])
            .arg(path)
            .arg(&size_arg)
            .output()
            .map_err(|e| VmError::Process(format!("failed to execute qemu-img: {e}")))?;

        if !out.status.success() {
            let stderr = String::from_utf8_lossy(&out.stderr);
            return Err(VmError::Disk(format!(
                "qemu-img create failed (exit {:?}): {}",
                out.status.code(),
                stderr.trim()
            )));
        }
        Ok(())
    }

    pub fn inspect_disk(&self, path: &Path) -> Result<DiskInfo, VmError> {
        let bin = self.require_binary()?;
        validate_disk_path(path)?;
        if !path.is_file() {
            return Err(VmError::Disk(format!(
                "disk image '{}' does not exist",
                path.display()
            )));
        }

        let out = Command::new(bin)
            .args(["info", "--output=json"])
            .arg(path)
            .output()
            .map_err(|e| VmError::Process(format!("failed to execute qemu-img info: {e}")))?;

        if !out.status.success() {
            let stderr = String::from_utf8_lossy(&out.stderr);
            return Err(VmError::Disk(format!(
                "qemu-img info failed (exit {:?}): {}",
                out.status.code(),
                stderr.trim()
            )));
        }
        parse_qemu_img_info_json(&String::from_utf8_lossy(&out.stdout))
    }

    pub fn resize_disk(&self, path: &Path, new_size_gb: u32) -> Result<(), VmError> {
        let bin = self.require_binary()?;
        validate_disk_path(path)?;
        if new_size_gb == 0 || new_size_gb > 256 {
            return Err(VmError::Disk(format!(
                "target disk size must be between 1 and 256 GB, got {new_size_gb}"
            )));
        }
        let current = self.inspect_disk(path)?;
        let target_bytes = (new_size_gb as u64) * 1024 * 1024 * 1024;
        if target_bytes < current.virtual_size_bytes {
            return Err(VmError::Disk(
                "refusing to shrink disk image automatically (risk of data loss)".to_string(),
            ));
        }

        let size_arg = format!("{new_size_gb}G");
        let out = Command::new(bin)
            .args(["resize"])
            .arg(path)
            .arg(&size_arg)
            .output()
            .map_err(|e| VmError::Process(format!("failed to execute qemu-img resize: {e}")))?;

        if !out.status.success() {
            let stderr = String::from_utf8_lossy(&out.stderr);
            return Err(VmError::Disk(format!(
                "qemu-img resize failed (exit {:?}): {}",
                out.status.code(),
                stderr.trim()
            )));
        }
        Ok(())
    }

    pub fn convert_disk(
        &self,
        src: &Path,
        dst: &Path,
        target_format: &str,
    ) -> Result<(), VmError> {
        let bin = self.require_binary()?;
        let fmt = validate_disk_format(target_format)?;
        validate_disk_path(src)?;
        validate_disk_path(dst)?;
        if !src.is_file() {
            return Err(VmError::Disk(format!(
                "source disk '{}' does not exist",
                src.display()
            )));
        }
        if dst.exists() {
            return Err(VmError::Disk(format!(
                "refusing to overwrite existing destination disk '{}'",
                dst.display()
            )));
        }
        if let Some(parent) = dst.parent() {
            std::fs::create_dir_all(parent)?;
        }

        let out = Command::new(bin)
            .args(["convert", "-O", fmt])
            .arg(src)
            .arg(dst)
            .output()
            .map_err(|e| VmError::Process(format!("failed to execute qemu-img convert: {e}")))?;

        if !out.status.success() {
            let stderr = String::from_utf8_lossy(&out.stderr);
            return Err(VmError::Disk(format!(
                "qemu-img convert failed (exit {:?}): {}",
                out.status.code(),
                stderr.trim()
            )));
        }
        Ok(())
    }

    pub fn create_snapshot(&self, path: &Path, name: &str) -> Result<(), VmError> {
        let bin = self.require_binary()?;
        let valid_name = validate_snapshot_name(name)?;
        validate_disk_path(path)?;
        let out = Command::new(bin)
            .args(["snapshot", "-c", &valid_name])
            .arg(path)
            .output()
            .map_err(|e| VmError::Process(format!("failed to execute qemu-img snapshot -c: {e}")))?;
        if !out.status.success() {
            let stderr = String::from_utf8_lossy(&out.stderr);
            return Err(VmError::Disk(format!(
                "qemu-img snapshot create failed: {}",
                stderr.trim()
            )));
        }
        Ok(())
    }

    pub fn apply_snapshot(&self, path: &Path, name: &str) -> Result<(), VmError> {
        let bin = self.require_binary()?;
        let valid_name = validate_snapshot_name(name)?;
        validate_disk_path(path)?;
        let out = Command::new(bin)
            .args(["snapshot", "-a", &valid_name])
            .arg(path)
            .output()
            .map_err(|e| VmError::Process(format!("failed to execute qemu-img snapshot -a: {e}")))?;
        if !out.status.success() {
            let stderr = String::from_utf8_lossy(&out.stderr);
            return Err(VmError::Disk(format!(
                "qemu-img snapshot apply failed: {}",
                stderr.trim()
            )));
        }
        Ok(())
    }

    pub fn delete_snapshot(&self, path: &Path, name: &str) -> Result<(), VmError> {
        let bin = self.require_binary()?;
        let valid_name = validate_snapshot_name(name)?;
        validate_disk_path(path)?;
        let out = Command::new(bin)
            .args(["snapshot", "-d", &valid_name])
            .arg(path)
            .output()
            .map_err(|e| VmError::Process(format!("failed to execute qemu-img snapshot -d: {e}")))?;
        if !out.status.success() {
            let stderr = String::from_utf8_lossy(&out.stderr);
            return Err(VmError::Disk(format!(
                "qemu-img snapshot delete failed: {}",
                stderr.trim()
            )));
        }
        Ok(())
    }

    pub fn list_snapshots(&self, path: &Path) -> Result<Vec<SnapshotEntry>, VmError> {
        let bin = self.require_binary()?;
        validate_disk_path(path)?;
        let out = Command::new(bin)
            .args(["snapshot", "-l"])
            .arg(path)
            .output()
            .map_err(|e| VmError::Process(format!("failed to execute qemu-img snapshot -l: {e}")))?;
        if !out.status.success() {
            let stderr = String::from_utf8_lossy(&out.stderr);
            return Err(VmError::Disk(format!(
                "qemu-img snapshot list failed: {}",
                stderr.trim()
            )));
        }
        Ok(parse_qemu_img_snapshot_list(&String::from_utf8_lossy(&out.stdout)))
    }
}

pub fn validate_snapshot_name(name: &str) -> Result<String, VmError> {
    let trimmed = name.trim();
    if trimmed.is_empty() || trimmed.len() > 64 {
        return Err(VmError::Disk(
            "snapshot name must be 1–64 characters".to_string(),
        ));
    }
    if !trimmed
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        return Err(VmError::Disk(
            "snapshot name may only contain letters, digits, '-' and '_'".to_string(),
        ));
    }
    Ok(trimmed.to_string())
}

pub fn parse_qemu_img_snapshot_list(output: &str) -> Vec<SnapshotEntry> {
    let mut entries = Vec::new();
    for line in output.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with("Snapshot list:") || trimmed.starts_with("ID") {
            continue;
        }
        let cols: Vec<&str> = trimmed.split_whitespace().collect();
        if cols.len() >= 5 && cols[0].bytes().all(|b| b.is_ascii_digit()) {
            let name = cols[1].to_string();
            let created_at = Some(format!("{} {}", cols[3], cols[4]));
            entries.push(SnapshotEntry {
                name,
                kind: "qcow2".to_string(),
                size_bytes: None,
                created_at,
            });
        }
    }
    entries
}

pub fn validate_disk_format(format: &str) -> Result<&'static str, VmError> {
    let lower = format.trim().to_ascii_lowercase();
    SUPPORTED_FORMATS
        .iter()
        .copied()
        .find(|f| *f == lower)
        .ok_or_else(|| {
            VmError::Disk(format!(
                "unsupported disk format '{format}'. Expected one of: {}",
                SUPPORTED_FORMATS.join(", ")
            ))
        })
}

pub fn validate_disk_path(path: &Path) -> Result<(), VmError> {
    let s = path.to_string_lossy();
    if s.trim().is_empty() {
        return Err(VmError::Disk("disk path cannot be empty".to_string()));
    }
    if s.contains('\0') {
        return Err(VmError::Disk("disk path contains null byte".to_string()));
    }
    if path.extension().and_then(|e| e.to_str()).is_none() {
        return Err(VmError::Disk(format!(
            "disk path '{}' should include an image extension (e.g. .qcow2)",
            path.display()
        )));
    }
    Ok(())
}

pub fn parse_qemu_img_info_json(json_str: &str) -> Result<DiskInfo, VmError> {
    serde_json::from_str::<DiskInfo>(json_str)
        .map_err(|e| VmError::Disk(format!("failed to parse qemu-img JSON output: {e}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_disk_formats_and_paths() {
        assert_eq!(validate_disk_format("QCOW2").unwrap(), "qcow2");
        assert!(validate_disk_format("iso-invalid").is_err());
        assert!(validate_disk_path(Path::new("N:\\NEXUS\\images\\vm1.qcow2")).is_ok());
        assert!(validate_disk_path(Path::new("")).is_err());
        assert!(validate_disk_path(Path::new("N:\\NEXUS\\images\\noext")).is_err());
    }

    #[test]
    fn parses_qemu_img_info_json() {
        let raw = r#"{
            "virtual-size": 4294967296,
            "filename": "N:\\NEXUS\\images\\alpine.qcow2",
            "format": "qcow2",
            "actual-size": 196608
        }"#;
        let info = parse_qemu_img_info_json(raw).unwrap();
        assert_eq!(info.format, "qcow2");
        assert_eq!(info.virtual_size_bytes, 4_294_967_296);
        assert_eq!(info.actual_size_bytes, 196_608);
    }

    #[test]
    fn reports_missing_qemu_img_honestly() {
        let mgr = QemuImgManager::new(None);
        assert!(!mgr.is_available());
        let err = mgr
            .create_disk(Path::new("disk.qcow2"), 4, "qcow2")
            .unwrap_err();
        assert!(matches!(err, VmError::QemuImgNotInstalled));
    }

    #[test]
    fn validates_and_parses_snapshot_names_and_lists() {
        assert_eq!(validate_snapshot_name("clean-boot_1").unwrap(), "clean-boot_1");
        assert!(validate_snapshot_name("").is_err());
        assert!(validate_snapshot_name("../evil").is_err());
        assert!(validate_snapshot_name("bad;name").is_err());

        let sample = "Snapshot list:\nID        TAG               VM SIZE                DATE       VM CLOCK\n1         baseline          0 B                    2026-12-23 15:00:00   00:00:00.000\n";
        let list = parse_qemu_img_snapshot_list(sample);
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].name, "baseline");
        assert_eq!(list[0].kind, "qcow2");
    }
}
