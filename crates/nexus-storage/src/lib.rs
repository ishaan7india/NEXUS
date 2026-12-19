use nexus_api::StorageReportDto;
use std::collections::HashMap;
use std::path::{Component, Path, PathBuf};
use std::process::Command;
use sysinfo::Disks;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum StorageError {
    #[error("invalid path '{path}': {reason}")]
    InvalidPath { path: String, reason: String },

    #[error("path traversal blocked: '{candidate}' escapes managed root '{root}'")]
    PathTraversal { candidate: String, root: String },

    #[error("deletion refused for '{path}': explicit confirmation required")]
    DeletionNotConfirmed { path: String },

    #[error("refusing to delete managed root directory '{0}'")]
    RefuseDeleteRoot(String),

    #[error("insufficient disk space on '{mount}': required {required_gb:.1} GB, available {available_gb:.1} GB")]
    InsufficientSpace {
        mount: String,
        required_gb: f64,
        available_gb: f64,
    },

    #[error("filesystem I/O error: {0}")]
    Io(#[from] std::io::Error),
}

#[derive(Debug, Clone)]
pub struct StorageManager {
    workspace_root: PathBuf,
    images_dir: PathBuf,
    vms_dir: PathBuf,
    logs_dir: PathBuf,
}

impl StorageManager {
    pub fn new(
        workspace_root: impl Into<PathBuf>,
        images_dir: impl Into<PathBuf>,
        vms_dir: impl Into<PathBuf>,
        logs_dir: impl Into<PathBuf>,
    ) -> Result<Self, StorageError> {
        let workspace_root = workspace_root.into();
        let images = resolve_relative_or_abs(&workspace_root, &images_dir.into())?;
        let vms = resolve_relative_or_abs(&workspace_root, &vms_dir.into())?;
        let logs = resolve_relative_or_abs(&workspace_root, &logs_dir.into())?;

        Ok(Self {
            workspace_root,
            images_dir: images,
            vms_dir: vms,
            logs_dir: logs,
        })
    }

    pub fn workspace_root(&self) -> &Path {
        &self.workspace_root
    }

    pub fn images_dir(&self) -> &Path {
        &self.images_dir
    }

    pub fn vms_dir(&self) -> &Path {
        &self.vms_dir
    }

    pub fn logs_dir(&self) -> &Path {
        &self.logs_dir
    }

    pub fn ensure_directories(&self) -> Result<(), StorageError> {
        for dir in [&self.images_dir, &self.vms_dir, &self.logs_dir] {
            std::fs::create_dir_all(dir)?;
        }
        Ok(())
    }

    /// Safely resolves a relative child name inside `self.vms_dir`, rejecting traversal.
    pub fn resolve_vm_dir(&self, vm_id: &str) -> Result<PathBuf, StorageError> {
        validate_segment(vm_id)?;
        safe_join(&self.vms_dir, vm_id)
    }

    /// Safely resolves a log file path inside `self.logs_dir`.
    pub fn resolve_vm_log_path(&self, vm_id: &str) -> Result<PathBuf, StorageError> {
        validate_segment(vm_id)?;
        safe_join(&self.logs_dir, &format!("{vm_id}.log"))
    }

    /// Safely deletes a managed VM directory only if explicitly confirmed.
    pub fn safe_delete_vm_dir(&self, target: &Path, confirmed: bool) -> Result<(), StorageError> {
        if !confirmed {
            return Err(StorageError::DeletionNotConfirmed {
                path: target.display().to_string(),
            });
        }
        if !target.exists() {
            return Ok(());
        }
        let canon_root = std::fs::canonicalize(&self.vms_dir)?;
        let canon_target = std::fs::canonicalize(target)?;
        if canon_target == canon_root {
            return Err(StorageError::RefuseDeleteRoot(
                canon_root.display().to_string(),
            ));
        }
        if !canon_target.starts_with(&canon_root) {
            return Err(StorageError::PathTraversal {
                candidate: canon_target.display().to_string(),
                root: canon_root.display().to_string(),
            });
        }
        std::fs::remove_dir_all(canon_target)?;
        Ok(())
    }

    /// Inspects the backing path, subst drive mapping, free capacity, and cloud-sync risk.
    pub fn inspect_workspace_storage(&self) -> StorageReportDto {
        let subst_map = query_windows_subst_map();
        let (resolved, is_subst, subst_drive) =
            resolve_subst_path(&self.workspace_root, &subst_map);

        let (mount_point, total_bytes, available_bytes) = find_disk_metrics(&resolved);
        let (cloud_sync_risk, cloud_sync_reason) = detect_cloud_sync_risk(&resolved);

        StorageReportDto {
            workspace_root: self.workspace_root.display().to_string(),
            resolved_backing_path: resolved.display().to_string(),
            is_subst_mapped: is_subst,
            subst_source_drive: subst_drive,
            mount_point,
            total_bytes,
            available_bytes,
            cloud_sync_risk,
            cloud_sync_reason,
        }
    }

    pub fn ensure_free_space(&self, required_gb: f64) -> Result<(), StorageError> {
        let report = self.inspect_workspace_storage();
        let available_gb = report.available_bytes as f64 / (1024.0 * 1024.0 * 1024.0);
        if report.total_bytes > 0 && available_gb < required_gb {
            return Err(StorageError::InsufficientSpace {
                mount: report.mount_point,
                required_gb,
                available_gb,
            });
        }
        Ok(())
    }
}

pub fn validate_segment(segment: &str) -> Result<(), StorageError> {
    if segment.is_empty() {
        return Err(StorageError::InvalidPath {
            path: segment.to_string(),
            reason: "path segment cannot be empty".to_string(),
        });
    }
    if segment.contains('\0') {
        return Err(StorageError::InvalidPath {
            path: segment.to_string(),
            reason: "contains null byte".to_string(),
        });
    }
    let path = Path::new(segment);
    let mut count = 0usize;
    for comp in path.components() {
        match comp {
            Component::Normal(_) => count += 1,
            _ => {
                return Err(StorageError::InvalidPath {
                    path: segment.to_string(),
                    reason: "must be a single safe filename or identifier".to_string(),
                });
            }
        }
    }
    if count != 1 {
        return Err(StorageError::InvalidPath {
            path: segment.to_string(),
            reason: "must be a single safe path segment".to_string(),
        });
    }
    Ok(())
}

pub fn safe_join(root: &Path, child: &str) -> Result<PathBuf, StorageError> {
    let child_path = Path::new(child);
    if child_path.is_absolute() {
        return Err(StorageError::PathTraversal {
            candidate: child.to_string(),
            root: root.display().to_string(),
        });
    }
    for comp in child_path.components() {
        if matches!(comp, Component::ParentDir | Component::RootDir | Component::Prefix(_)) {
            return Err(StorageError::PathTraversal {
                candidate: child.to_string(),
                root: root.display().to_string(),
            });
        }
    }
    Ok(root.join(child_path))
}

fn resolve_relative_or_abs(base: &Path, target: &Path) -> Result<PathBuf, StorageError> {
    if target.as_os_str().is_empty() {
        return Err(StorageError::InvalidPath {
            path: String::new(),
            reason: "configured path cannot be empty".to_string(),
        });
    }
    if target.is_absolute() {
        Ok(target.to_path_buf())
    } else {
        Ok(base.join(target))
    }
}

/// Queries active Windows `subst` drive mappings safely (no shell invocation).
pub fn query_windows_subst_map() -> HashMap<String, PathBuf> {
    let mut map = HashMap::new();
    #[cfg(windows)]
    {
        if let Ok(output) = Command::new("subst").output() {
            if output.status.success() {
                let stdout = String::from_utf8_lossy(&output.stdout);
                for line in stdout.lines() {
                    if let Some((drive, target)) = parse_subst_line(line) {
                        map.insert(drive, target);
                    }
                }
            }
        }
    }
    map
}

pub fn parse_subst_line(line: &str) -> Option<(String, PathBuf)> {
    // Example: "N:\: => C:\NEXUS"
    let (lhs, rhs) = line.split_once("=>")?;
    let drive = lhs
        .trim()
        .trim_end_matches([':', '\\', '/'])
        .to_ascii_uppercase();
    let drive_letter = drive.chars().next()?;
    if drive.len() != 1 || !drive_letter.is_ascii_alphabetic() {
        return None;
    }
    let target = rhs.trim();
    if target.is_empty() {
        return None;
    }
    Some((format!("{drive_letter}:"), PathBuf::from(target)))
}

pub fn resolve_subst_path(path: &Path, subst_map: &HashMap<String, PathBuf>) -> (PathBuf, bool, Option<String>) {
    let raw = path.to_string_lossy();
    let bytes = raw.as_bytes();
    if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        let drive_key = format!("{}:", (bytes[0] as char).to_ascii_uppercase());
        if let Some(target_base) = subst_map.get(&drive_key) {
            let remainder = raw[2..].trim_start_matches(['\\', '/']);
            let resolved = if remainder.is_empty() {
                target_base.clone()
            } else {
                target_base.join(remainder)
            };
            return (resolved, true, Some(drive_key));
        }
    }
    (path.to_path_buf(), false, None)
}

fn find_disk_metrics(path: &Path) -> (String, u64, u64) {
    let disks = Disks::new_with_refreshed_list();
    let target_norm = path.to_string_lossy().to_ascii_lowercase();
    let mut best_match: Option<(usize, String, u64, u64)> = None;

    for disk in disks.list() {
        let mount = disk.mount_point().to_string_lossy().to_string();
        let mount_norm = mount.to_ascii_lowercase();
        if target_norm.starts_with(&mount_norm) {
            let len = mount_norm.len();
            if best_match.as_ref().map(|m| len > m.0).unwrap_or(true) {
                best_match = Some((len, mount, disk.total_space(), disk.available_space()));
            }
        }
    }

    best_match
        .map(|(_, m, t, a)| (m, t, a))
        .unwrap_or_else(|| ("unknown".to_string(), 0, 0))
}

pub fn detect_cloud_sync_risk(path: &Path) -> (bool, Option<String>) {
    let lower = path.to_string_lossy().to_ascii_lowercase();
    let markers = [
        ("onedrive", "Path appears to be inside OneDrive."),
        ("google drive", "Path appears to be inside Google Drive."),
        ("googledrive", "Path appears to be inside Google Drive."),
        ("dropbox", "Path appears to be inside Dropbox."),
        ("iclouddrive", "Path appears to be inside iCloud Drive."),
        ("icloud", "Path appears to be inside iCloud."),
    ];
    for (marker, reason) in markers {
        if lower.contains(marker) {
            return (true, Some(reason.to_string()));
        }
    }
    (false, None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_windows_subst_line() {
        let parsed = parse_subst_line("N:\\: => C:\\NEXUS").expect("should parse subst line");
        assert_eq!(parsed.0, "N:");
        assert_eq!(parsed.1, PathBuf::from("C:\\NEXUS"));
    }

    #[test]
    fn resolves_subst_mapping_with_subpath() {
        let mut map = HashMap::new();
        map.insert("N:".to_string(), PathBuf::from("C:\\NEXUS"));
        let (resolved, is_subst, drive) = resolve_subst_path(Path::new("N:\\NEXUS"), &map);
        assert!(is_subst);
        assert_eq!(drive.as_deref(), Some("N:"));
        assert_eq!(resolved, PathBuf::from("C:\\NEXUS").join("NEXUS"));
    }

    #[test]
    fn blocks_path_traversal() {
        let tmp = tempfile::tempdir().unwrap();
        let mgr = StorageManager::new(tmp.path(), "images", "vms", "logs").unwrap();
        assert!(mgr.resolve_vm_dir("../escape").is_err());
        assert!(mgr.resolve_vm_dir("a/b").is_err());
        assert!(mgr.resolve_vm_dir("").is_err());
        assert!(mgr.resolve_vm_dir("valid-vm-01").is_ok());
    }

    #[test]
    fn safe_delete_requires_confirmation_and_refuses_root() {
        let tmp = tempfile::tempdir().unwrap();
        let mgr = StorageManager::new(tmp.path(), "images", "vms", "logs").unwrap();
        mgr.ensure_directories().unwrap();
        let vm_dir = mgr.resolve_vm_dir("vm-1").unwrap();
        std::fs::create_dir_all(&vm_dir).unwrap();

        assert!(mgr.safe_delete_vm_dir(&vm_dir, false).is_err());
        assert!(vm_dir.exists());

        assert!(mgr.safe_delete_vm_dir(mgr.vms_dir(), true).is_err());
        assert!(mgr.vms_dir().exists());

        mgr.safe_delete_vm_dir(&vm_dir, true).unwrap();
        assert!(!vm_dir.exists());
    }

    #[test]
    fn detects_cloud_sync_paths() {
        assert!(detect_cloud_sync_risk(Path::new("C:\\Users\\dev\\OneDrive\\NEXUS")).0);
        assert!(!detect_cloud_sync_risk(Path::new("C:\\NEXUS\\NEXUS")).0);
    }
}
