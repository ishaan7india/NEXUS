# Component Status (`v1.1.0-nexus`)

| Component | Path | Milestone | Status | Notes |
|---|---|---|---|---|
| `nexus-api` | `crates/nexus-api` | M1 | `TESTED` | Shared enums, DTOs, reports |
| `nexus-storage` | `crates/nexus-storage` | M1 | `TESTED` | 5/5 unit tests; `subst` resolution, traversal & safe-delete guards |
| `nexus-hardware` | `crates/nexus-hardware` | M1 | `TESTED` | 4/4 unit tests; Hyper-V/VBS/WHPX/GPU/RAM detection |
| `nexus-vm` | `crates/nexus-vm` | M2–v1.1 | `TESTED` | 19/19 unit + 1 `qemu-img` integration; `ShutdownKind`, atomic `runtime.json`, loopback `PortForwardRule`, `virtio-gpu` `gtk`/`sdl`, QCOW2 snapshots |
| `nexus-device` | `crates/nexus-device` | M1–v1.1 | `TESTED` | 3/3 unit tests; SQLite v2–v4 + `set_display_backend` |
| `nexus-os-manager` | `crates/nexus-os-manager` | M1–v1.1 | `TESTED` | 16/16 unit tests; Windows CNG SHA-256, detailed manifest discovery, honest KaiOS/iOS metadata |
| `nexus-core` | `crates/nexus-core` | M1–v1.1 | `TESTED` | 5/5 unit tests; `25s` QMP timeout, `guest_ip` DHCP extraction, `first_run_check`, installed-app workspace resolution, snapshots, export/import, `save_local_settings` |
| `nexus-cli` | `crates/nexus-cli` | M1–v1.1 | `TESTED` | Release `target/release/nexus.exe` built & verified |
| NEXUS Studio (React) | `apps/studio` | M3–v1.1 | `TESTED` | `v1.1.0`; `npm.cmd run build` (`267.38 kB` / `76.63 kB` gzip) + `contracts.mjs` (6/6) PASS |
| NEXUS Studio (Tauri + Installers) | `apps/studio/src-tauri` | M3–v1.1 | `TESTED` | `v1.1.0`; 50 IPC commands; NSIS (`3.58 MiB`) & MSI (`5.22 MiB`) built & NSIS install/reinstall/uninstall verified |
| Alpine Linux 3.25.1 | `images/alpine-arm64` | M2 | `TESTED` | `NEXUS-LINUX-01` (`vm-09822b8065`) intact & `STOPPED` |
| Android 15 (API 35) | `operating-systems/android` | M4 | `TESTED` | `NEXUS_Android_35` WHPX, ADB, APK lifecycle, tree RSS, `android doctor` PASS |
| NEXUS OS `0.1.0` (Genesis) | `images/nexus-os/0.1.0` | M5.2 | `TESTED` | Golden image immutable & verified (`vm-e8047fff60`) |
| NEXUS OS `0.2.0` (Foundations) | `images/nexus-os/0.2.0` | M5.3 | `TESTED` | Golden image immutable & verified (`vm-e8a9640c5a`, 5 boots + clean `poweroff`) |
| NEXUS OS `0.3.0` (Atlas) | `images/nexus-os/0.3.0` | M5.4/M5.5 | `TESTED` | `nexus-pkg`, `nexus-svc`, `heartbeat`, `nexus-shell` (`18 KB`, PPM verified), `vm-c72f79a4f0` |
| NEXUS OS `0.4.0` (Beacon) | `images/nexus-os/0.4.0` | v1.1 P0 | `TESTED` | PL061 GPIO `KEY_POWER` + `nexus-powerd`; **genuine QMP `system_powerdown` (`"graceful": true`, `"shutdown_kind": "graceful"`, `STOP` logged, `e2fsck -fn` clean)** on `vm-d19af0ac10` |
| KaiOS / iOS Simulators | `apps/studio/src/pages/` | M6 | `TESTED` | Built-in honest simulators (NOT genuine KaiOS/iOS OS execution) |
