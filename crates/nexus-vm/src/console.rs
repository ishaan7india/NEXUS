use crate::config::VmError;
use serde::{Deserialize, Serialize};
use std::io::{BufRead, BufReader};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BootEvidence {
    pub marker: String,
    pub matched_line: String,
}

/// Returns only the serial output emitted after the most recent NEXUS VM start header.
/// Prevents a reboot from falsely matching boot evidence from a previous boot session.
pub fn latest_run_slice(content: &str) -> &str {
    const MARKER: &str = "--- NEXUS VM ";
    let Some(idx) = content.rfind(MARKER) else {
        return content;
    };
    match content[idx..].find('\n') {
        Some(nl) => &content[idx + nl + 1..],
        None => "",
    }
}

/// Scans serial console output for genuine guest boot completion evidence.
/// A spawned QEMU process alone MUST NEVER be reported as BOOTED.
pub fn detect_boot_evidence(content: &str, markers: &[String]) -> Option<BootEvidence> {
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        for marker in markers {
            if !marker.is_empty() && trimmed.contains(marker.as_str()) {
                return Some(BootEvidence {
                    marker: marker.clone(),
                    matched_line: trimmed.chars().take(240).collect(),
                });
            }
        }
    }
    None
}

pub fn read_log_tail(path: &Path, max_lines: usize) -> Result<Vec<String>, VmError> {
    if !path.exists() {
        return Ok(Vec::new());
    }
    let file = std::fs::File::open(path)?;
    let reader = BufReader::new(file);
    let mut all = Vec::new();
    for line in reader.lines() {
        match line {
            Ok(l) => all.push(l),
            Err(_) => all.push("<non-utf8 serial bytes>".to_string()),
        }
    }
    let cap = max_lines.max(1);
    if all.len() > cap {
        Ok(all[all.len() - cap..].to_vec())
    } else {
        Ok(all)
    }
}

pub fn read_log_all_lossy(path: &Path) -> Result<String, VmError> {
    if !path.exists() {
        return Ok(String::new());
    }
    let bytes = std::fs::read(path)?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

pub fn export_log(src: &Path, dst: &Path) -> Result<u64, VmError> {
    if !src.is_file() {
        return Err(VmError::Console(format!(
            "log file '{}' does not exist",
            src.display()
        )));
    }
    if let Some(parent) = dst.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }
    let bytes = std::fs::copy(src, dst)?;
    Ok(bytes)
}

pub fn clear_log(path: &Path, confirmed: bool) -> Result<(), VmError> {
    if !confirmed {
        return Err(VmError::Console(format!(
            "refusing to clear log '{}': explicit confirmation required",
            path.display()
        )));
    }
    if path.exists() {
        std::fs::write(path, b"")?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::default_boot_markers;

    #[test]
    fn detects_alpine_boot_evidence_strictly() {
        let markers = default_boot_markers();
        let early = "[    0.000000] Booting Linux on physical CPU 0x0\n[    0.123] Machine model: linux,dummy-virt\n";
        assert!(detect_boot_evidence(early, &markers).is_none());

        let booted = format!("{early}Welcome to Alpine Linux 3.21\nlocalhost login: ");
        let ev = detect_boot_evidence(&booted, &markers).expect("should detect Alpine boot");
        assert!(ev.matched_line.contains("Welcome to Alpine"));
    }

    #[test]
    fn log_tail_export_and_clear_confirmation() {
        let tmp = tempfile::tempdir().unwrap();
        let log = tmp.path().join("serial.log");
        std::fs::write(&log, "line1\nline2\nline3\nline4\n").unwrap();

        assert_eq!(read_log_tail(&log, 2).unwrap(), vec!["line3", "line4"]);

        let exported = tmp.path().join("out").join("export.log");
        let n = export_log(&log, &exported).unwrap();
        assert!(n > 0);
        assert!(exported.is_file());

        assert!(clear_log(&log, false).is_err());
        assert!(std::fs::read_to_string(&log).unwrap().contains("line1"));

        clear_log(&log, true).unwrap();
        assert_eq!(std::fs::read_to_string(&log).unwrap(), "");
    }

    #[test]
    fn latest_run_slice_prevents_stale_boot_marker_on_reboot() {
        let log = "\n--- NEXUS VM vm-1 START (2026-12-21T16:00:00Z) ---\nNEXUS_OS_BOOT_COMPLETE version=0.1.0 boot_count=1\n\n--- NEXUS VM vm-1 START (2026-12-21T16:05:00Z) ---\n[    0.000000] Booting Linux\n";
        let markers = default_boot_markers();
        assert!(detect_boot_evidence(latest_run_slice(log), &markers).is_none());

        let log_booted = format!("{log}NEXUS_OS_BOOT_COMPLETE version=0.1.0 boot_count=2\n");
        let ev = detect_boot_evidence(latest_run_slice(&log_booted), &markers).unwrap();
        assert!(ev.matched_line.contains("boot_count=2"));
    }
}
