# Component Status

Status values: `PLANNED` | `IN_PROGRESS` | `IMPLEMENTED` | `TESTED` | `BLOCKED`

| Component | Path | Milestone | Status | Notes |
|---|---|---|---|---|
| `nexus-api` | `crates/nexus-api` | M1 | `TESTED` | Compiles cleanly; consumed by all crates & CLI |
| `nexus-storage` | `crates/nexus-storage` | M1 | `TESTED` | 5/5 unit tests pass; live `subst` (`N:` -> `C:\NEXUS`) verified |
| `nexus-hardware` | `crates/nexus-hardware` | M1 | `TESTED` | 4/4 unit tests pass; live Hyper-V/VBS/WHPX/GPU/RAM detection verified |
| `nexus-vm` | `crates/nexus-vm` | M2 | `TESTED` | 15/15 unit tests + 1/1 real `qemu-img` integration test pass (create/info/resize) |
| `nexus-device` | `crates/nexus-device` | M1/M2 | `TESTED` | 3/3 unit tests pass; SQLite v2 `vms` + v3 `iso_path` migrations verified on live `nexus.db` |
| `nexus-os-manager` | `crates/nexus-os-manager` | M1/M4 | `TESTED` | 1/1 unit test pass; live `os list` reports `nexus-os` as `ready` locally |
| `nexus-core` | `crates/nexus-core` | M1–M3 | `TESTED` | 2/2 unit tests pass; added `recent_activity`, `alpine_image_info`, `storage_summary`, `settings_snapshot` |
| `nexus-cli` | `crates/nexus-cli` | M1/M2 | `TESTED` | All M1/M2 commands verified cleanly after M3 core additions |
| NEXUS Studio (React) | `apps/studio` | M3 | `TESTED` | 7 live IPC pages (Dashboard, My Devices, Create Device wizard, OS Library, Device Details, Console, Settings); `tsc -b && vite build` passed (0 errors) |
| NEXUS Studio (Tauri) | `apps/studio/src-tauri` | M3 | `TESTED` | Tauri 2.13.1 desktop binary builds with 0 warnings, IPC unit test passes, native window launches (`PID`, `Title='NEXUS Studio'`, `43 MB` RSS); manual GUI click-through on `NEXUS-LINUX-01` pending |
| QEMU Guest Boot (Alpine ARM64) | `crates/nexus-vm` | M2 | `TESTED` | Real Alpine Linux 3.25.1 (`Linux 7.3.9-0-virt`, `OpenRC 0.64.3`, `localhost login:`) booted twice under QEMU 11.2.0 (`tcg`, 512 MB, 2 vCPU, 4 GB QCOW2) with graceful QMP shutdown |
| Android Backend | `operating-systems/android` | M4 | `PLANNED` | Waiting on Android SDK installation |
| NEXUS OS | `operating-systems/nexus-os` | M5 | `PLANNED` | ARM64 Linux kernel + userspace |
| KaiOS Module | `operating-systems/kaios` | M6 | `PLANNED` | Development simulator / runtime check |
| iOS UI Simulator | `operating-systems/ios-simulator` | M6 | `PLANNED` | Non-native UI & navigation preview |
