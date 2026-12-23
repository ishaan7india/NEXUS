#!/bin/sh
# post-image.sh — Generate verified schema v1 manifest.json for NEXUS OS 0.4.0 (Beacon).
set -eu

BINARIES_DIR="${1:-}"
PROFILE="${2:-${NEXUS_BUILD_PROFILE:-standard}}"
export NEXUS_BINARIES_DIR="${BINARIES_DIR}"
export NEXUS_BUILD_PROFILE="${PROFILE}"

python3 - <<'PY'
import datetime, hashlib, json, os
from pathlib import Path

bin_dir = Path(os.environ["NEXUS_BINARIES_DIR"])
profile = os.environ["NEXUS_BUILD_PROFILE"]

def file_meta(path: Path) -> dict:
    h = hashlib.sha256()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(1024 * 1024), b""):
            h.update(chunk)
    return {"file": path.name, "size_bytes": path.stat().st_size, "sha256": h.hexdigest()}

root_auth = "unknown"
target_os_release = bin_dir.parent / "target" / "usr" / "lib" / "os-release"
if target_os_release.is_file():
    for line in target_os_release.read_text(encoding="utf-8", errors="ignore").splitlines():
        if line.startswith("NEXUS_ROOT_AUTH="):
            root_auth = line.split("=", 1)[1].strip().strip('"')
            break

manifest = {
    "schema_version": 1,
    "os_id": "nexus",
    "os_name": "NEXUS OS",
    "version": "0.4.0",
    "codename": "beacon",
    "milestone": "v1.1",
    "build_profile": profile,
    "root_auth": root_auth,
    "non_root_user": "nexus",
    "ssh_enabled": False,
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
    "services": [
        "nexus-config",
        "nexus-health",
        "nexus-info",
        "nexus-log-rotate",
        "nexus-pkg",
        "nexus-svc",
        "nexus-shell",
        "nexus-powerd",
        "heartbeat",
    ],
    "recommended_ram_mb": 512,
    "recommended_vcpus": 2,
    "recommended_cmdline": "root=/dev/vda rootwait rw console=ttyAMA0 earlycon=pl011,0x9000000",
    "boot_markers": ["NEXUS_OS_BOOT_COMPLETE", "nexus login:"],
    "built_at_utc": datetime.datetime.now(datetime.timezone.utc).isoformat(),
    "artifacts": {
        "kernel": file_meta(bin_dir / "Image"),
        "rootfs": file_meta(bin_dir / "rootfs.ext4"),
    },
}
out_path = bin_dir / "manifest.json"
out_path.write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")
print(f"NEXUS 0.4.0 post-image wrote {out_path} (profile={profile}, root_auth={root_auth})")
PY
