# Agent Handoff

## Current Status
**NEXUS Platform `v1.0.0-nexus` — COMPLETE (`TESTED`).**

All roadmap milestones **M1 through M7** have been implemented, tested, verified, documented, and tagged cleanly.

## Preserved Guest Environments (All `STOPPED`)
1. **NEXUS OS 0.3.0 (Atlas, standard)**: `NEXUS-OS-ATLAS-01` (`vm-c72f79a4f0`, `ext4`, `boot_count=2`, `heartbeat` daemon, `nexus-pkg` + 2 verified `.nxp` packages, `nexus-shell` VirtIO-GPU framebuffer shell).
2. **NEXUS OS 0.2.0 (Foundations, standard)**: `NEXUS-OS-FOUNDATIONS-01` (`vm-e8a9640c5a`, `ext4`, 5 boots + clean `poweroff` `STOP` + clean `e2fsck -fn`).
3. **NEXUS OS 0.1.0 (Genesis)**: `NEXUS-OS-GENESIS-01` (`vm-e8047fff60`, `ext4`, 4 boots verified).
4. **Alpine Linux 3.25.1 (ARM64)**: `NEXUS-LINUX-01` (`vm-09822b8065`, `qcow2 4.00 GB / 0.19 MB`).
5. **Android 15 (API 35, WHPX)**: `NEXUS_Android_35` (`google_apis;x86_64`, `pixel_6`).

## Golden Images (Immutable, SHA-256 Verified)
- `N:\NEXUS\images\nexus-os\0.1.0\` (`genesis`)
- `N:\NEXUS\images\nexus-os\0.2.0\` (`foundations`)
- `N:\NEXUS\images\nexus-os\0.3.0\` (`atlas`)

## Verification Summary
- Root Rust workspace tests: `51/51` PASS (incl. Windows CNG SHA-256 cross-check, snapshots, export/import, display backend, settings validation, real `qemu-img`).
- Tauri backend tests: `2/2` PASS (`0` warnings, 48 registered commands).
- Studio frontend production build: `tsc -b && vite build` PASS (`263.23 kB` / `75.60 kB` gzip).
- Security scan: `0` hardcoded secrets/hashes, `0` `eval` invocations.
- Release CLI binary: `N:\NEXUS\target\release\nexus.exe`.
- `nexus-shell` framebuffer rendering: `1024×600` Netpbm PPM pixel-verified (`12` distinct RGB colors, `0` compiler warnings).
- `nexus-pkg` verification: `verify`, `install`, `list`, `info`, execute, `remove`, and tamper-rejection all PASS.

## Optional Future Work
- Tauri NSIS/MSI desktop installer packaging (`npm run tauri build`) when distribution outside the workspace is desired.
- Interactive PTY passthrough widget embedded directly in Studio (today uses command dispatch + external no-echo client for passwords).
- ACPI power-key handling in ARM64 guest kernel so QMP `system_powerdown` triggers `rcK` cleanly.
