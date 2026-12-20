use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::process::Command;

/// Result of scanning the host for QEMU executables and capabilities.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QemuInstallation {
    pub installed: bool,
    pub binary_dir: Option<PathBuf>,
    pub qemu_system_aarch64: Option<PathBuf>,
    pub qemu_system_x86_64: Option<PathBuf>,
    pub qemu_img: Option<PathBuf>,
    pub version: Option<String>,
    pub qemu_img_version: Option<String>,
    pub accelerators: Vec<String>,
    pub aarch64_machines: Vec<String>,
    pub aarch64_cpus: Vec<String>,
    pub display_backends: Vec<String>,
}

pub struct QemuDiscovery;

impl QemuDiscovery {
    pub fn discover(configured_dir: Option<&str>) -> QemuInstallation {
        Self::discover_with_overrides(configured_dir, None, None)
    }

    pub fn discover_with_overrides(
        configured_dir: Option<&str>,
        aarch64_override: Option<&str>,
        qemu_img_override: Option<&str>,
    ) -> QemuInstallation {
        let mut search_dirs: Vec<PathBuf> = Vec::new();
        if let Some(dir) = configured_dir.filter(|s| !s.trim().is_empty()) {
            search_dirs.push(PathBuf::from(dir));
        }

        if let Some(path_var) = std::env::var_os("PATH") {
            for p in std::env::split_paths(&path_var) {
                search_dirs.push(p);
            }
        }

        #[cfg(windows)]
        {
            search_dirs.push(PathBuf::from(r"C:\Program Files\qemu"));
            search_dirs.push(PathBuf::from(r"C:\Program Files (x86)\qemu"));
        }

        let exe = if cfg!(windows) { ".exe" } else { "" };
        let aarch64_name = format!("qemu-system-aarch64{exe}");
        let x86_64_name = format!("qemu-system-x86_64{exe}");
        let img_name = format!("qemu-img{exe}");

        let qemu_system_aarch64 = aarch64_override
            .filter(|s| !s.trim().is_empty())
            .map(PathBuf::from)
            .filter(|p| p.is_file())
            .or_else(|| find_in_dirs(&search_dirs, &aarch64_name));

        let qemu_system_x86_64 = find_in_dirs(&search_dirs, &x86_64_name);

        let qemu_img = qemu_img_override
            .filter(|s| !s.trim().is_empty())
            .map(PathBuf::from)
            .filter(|p| p.is_file())
            .or_else(|| find_in_dirs(&search_dirs, &img_name));

        let installed = qemu_system_aarch64.is_some() || qemu_system_x86_64.is_some();
        let binary_dir = qemu_system_aarch64
            .as_ref()
            .or(qemu_system_x86_64.as_ref())
            .or(qemu_img.as_ref())
            .and_then(|p| p.parent().map(Path::to_path_buf));

        let probe_bin = qemu_system_aarch64.as_ref().or(qemu_system_x86_64.as_ref());
        let (version, accelerators) = if let Some(bin) = probe_bin {
            (probe_first_line(bin, &["--version"]), probe_accel_help(bin))
        } else {
            (None, Vec::new())
        };

        let qemu_img_version = qemu_img
            .as_deref()
            .and_then(|bin| probe_first_line(bin, &["--version"]));

        let (aarch64_machines, aarch64_cpus, display_backends) =
            if let Some(aarch64_bin) = qemu_system_aarch64.as_deref() {
                (
                    probe_list(aarch64_bin, &["-machine", "help"], parse_qemu_machine_help),
                    probe_list(aarch64_bin, &["-cpu", "help"], parse_qemu_cpu_help),
                    probe_list(aarch64_bin, &["-display", "help"], parse_qemu_display_help),
                )
            } else {
                (Vec::new(), Vec::new(), Vec::new())
            };

        QemuInstallation {
            installed,
            binary_dir,
            qemu_system_aarch64,
            qemu_system_x86_64,
            qemu_img,
            version,
            qemu_img_version,
            accelerators,
            aarch64_machines,
            aarch64_cpus,
            display_backends,
        }
    }
}

fn find_in_dirs(dirs: &[PathBuf], filename: &str) -> Option<PathBuf> {
    for dir in dirs {
        let candidate = dir.join(filename);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

fn probe_first_line(bin: &Path, args: &[&str]) -> Option<String> {
    let out = Command::new(bin).args(args).output().ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    text.lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .map(ToString::to_string)
}

fn probe_accel_help(bin: &Path) -> Vec<String> {
    probe_list(bin, &["-accel", "help"], parse_qemu_accel_help)
}

fn probe_list<F>(bin: &Path, args: &[&str], parser: F) -> Vec<String>
where
    F: Fn(&str) -> Vec<String>,
{
    let Ok(out) = Command::new(bin).args(args).output() else {
        return Vec::new();
    };
    if !out.status.success() {
        return Vec::new();
    }
    parser(&String::from_utf8_lossy(&out.stdout))
}

pub fn parse_qemu_accel_help(output: &str) -> Vec<String> {
    output
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.to_ascii_lowercase().starts_with("accelerators"))
        .map(ToString::to_string)
        .collect()
}

pub fn parse_qemu_machine_help(output: &str) -> Vec<String> {
    output
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.to_ascii_lowercase().starts_with("supported machines"))
        .filter_map(|l| l.split_whitespace().next().map(ToString::to_string))
        .collect()
}

pub fn parse_qemu_cpu_help(output: &str) -> Vec<String> {
    output
        .lines()
        .map(str::trim)
        .filter(|l| {
            !l.is_empty()
                && !l.to_ascii_lowercase().starts_with("available cpus")
                && !l.starts_with('-')
        })
        .filter_map(|l| l.split_whitespace().next().map(ToString::to_string))
        .collect()
}

pub fn parse_qemu_display_help(output: &str) -> Vec<String> {
    output
        .lines()
        .map(str::trim)
        .filter(|l| {
            !l.is_empty()
                && !l.to_ascii_lowercase().starts_with("available display")
                && !l.to_ascii_lowercase().starts_with("some display")
        })
        .filter_map(|l| l.split_whitespace().next().map(ToString::to_string))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_qemu_help_outputs() {
        assert_eq!(
            parse_qemu_accel_help("Accelerators supported in QEMU binary:\ntcg\nwhpx\n"),
            vec!["tcg", "whpx"]
        );
        assert_eq!(
            parse_qemu_machine_help(
                "Supported machines are:\nvirt                 QEMU Virtual Machine (alias of virt-9.1)\nnone                 empty machine\n"
            ),
            vec!["virt", "none"]
        );
        assert_eq!(
            parse_qemu_cpu_help("Available CPUs:\n  cortex-a57\n  cortex-a72\n  max\n"),
            vec!["cortex-a57", "cortex-a72", "max"]
        );
        assert_eq!(
            parse_qemu_display_help("Available display backend types:\nnone\nsdl\ngtk\n"),
            vec!["none", "sdl", "gtk"]
        );
    }

    #[test]
    fn discovery_honors_missing_override_safely() {
        let info = QemuDiscovery::discover_with_overrides(
            Some("Z:\\definitely-does-not-exist-nexus-test"),
            Some("Z:\\no-such-qemu.exe"),
            Some("Z:\\no-such-qemu-img.exe"),
        );
        // Should never panic; returns honest Option state.
        let _ = info.installed;
    }
}
