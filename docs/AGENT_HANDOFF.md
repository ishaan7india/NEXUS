# Agent Handoff (`v1.1.0-nexus`)

## Current Release Status
**NEXUS `v1.1.0-nexus` — Production Hardened & Packaged (`TESTED`).**

## Preserved Guest Environments (All `STOPPED`)
- **NEXUS OS `0.4.0` (Beacon)**: `NEXUS-OS-BEACON-01` (`vm-d19af0ac10`, 2 boots, **genuine QMP `system_powerdown` graceful shutdown**, `STOP` logged, `e2fsck -fn` clean)
- **NEXUS OS `0.3.0` (Atlas)**: `NEXUS-OS-ATLAS-01` (`vm-c72f79a4f0`, `.nxp` packages, `nexus-svc`, `heartbeat`, `nexus-shell`)
- **NEXUS OS `0.2.0` (Foundations)**: `NEXUS-OS-FOUNDATIONS-01` (`vm-e8a9640c5a`, 5 boots + clean `poweroff`)
- **NEXUS OS `0.1.0` (Genesis)**: `NEXUS-OS-GENESIS-01` (`vm-e8047fff60`, 4 boots verified)
- **Alpine Linux `3.25.1`**: `NEXUS-LINUX-01` (`vm-09822b8065`, `qcow2 4.00 GB / 0.19 MB`)
- **Android 15 (API 35)**: `NEXUS_Android_35` (`google_apis;x86_64`, `pixel_6`, WHPX)

## Release Artifacts
- NSIS Installer: `apps/studio/src-tauri/target/release/bundle/nsis/NEXUS Studio_1.1.0_x64-setup.exe` (`3.58 MiB`)
- MSI Installer: `apps/studio/src-tauri/target/release/bundle/msi/NEXUS Studio_1.1.0_x64_en-US.msi` (`5.22 MiB`)
- Studio Release Binary: `apps/studio/src-tauri/target/release/nexus-studio-tauri.exe` (`14.84 MiB`)
- Release CLI Binary: `target/release/nexus.exe`
- Manifest & Checksums: `release/v1.1.0/release-manifest.json`, `release/v1.1.0/SHA256SUMS.txt`
