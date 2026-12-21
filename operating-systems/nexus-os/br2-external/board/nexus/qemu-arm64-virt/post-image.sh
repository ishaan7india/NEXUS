#!/bin/sh
set -eu

BINARIES_DIR="$1"

export NEXUS_BINARIES_DIR="${BINARIES_DIR}"
export NEXUS_BUILDROOT_DIR="${BASE_DIR:-}"
export NEXUS_KERNEL_VERSION="6.18.7-nexus"
export NEXUS_OS_VERSION="0.1.0"
export NEXUS_OS_CODENAME="genesis"

python3 - <<'PY'
import datetime
import hashlib
import json
import os
from pathlib import Path

bin_dir = Path(os.environ["NEXUS_BINARIES_DIR"])
kernel_path = bin_dir / "Image"
rootfs_path = bin_dir / "rootfs.ext4"

def file_meta(path: Path) -> dict:
    if not path.is_file():
        raise FileNotFoundError(f"Expected build artifact missing: {path}")
    h = hashlib.sha256()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(1024 * 1024), b""):
            h.update(chunk)
    return {
        "file": path.name,
        "size_bytes": path.stat().st_size,
        "sha256": h.hexdigest(),
    }

manifest = {
    "schema_version": 1,
    "os_id": "nexus",
    "os_name": "NEXUS OS",
    "version": os.environ["NEXUS_OS_VERSION"],
    "codename": os.environ["NEXUS_OS_CODENAME"],
    "milestone": "M5.2",
    "architecture": "arm64",
    "machine_type": "virt",
    "cpu_model": "cortex-a57",
    "kernel_version": os.environ["NEXUS_KERNEL_VERSION"],
    "buildroot_version": "2026.02.3",
    "buildroot_branch": "2026.02.x",
    "init_system": "busybox-init",
    "libc": "glibc",
    "rootfs_format": "ext4",
    "rootfs_label": "NEXUS_ROOT",
    "recommended_ram_mb": 512,
    "recommended_vcpus": 2,
    "recommended_cmdline": "root=/dev/vda rootwait rw console=ttyAMA0 earlycon=pl011,0x9000000",
    "boot_markers": [
        "NEXUS_OS_BOOT_COMPLETE",
        "nexus login:",
    ],
    "built_at_utc": datetime.datetime.now(datetime.timezone.utc).isoformat(),
    "artifacts": {
        "kernel": file_meta(kernel_path),
        "rootfs": file_meta(rootfs_path),
    },
}

out_path = bin_dir / "manifest.json"
out_path.write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")
print(f"NEXUS post-image wrote {out_path}")
PY
