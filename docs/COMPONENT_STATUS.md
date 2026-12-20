# Component Status

Status values: `PLANNED` | `IN_PROGRESS` | `IMPLEMENTED` | `TESTED` | `BLOCKED`

| Component | Path | Milestone | Status | Notes |
|---|---|---|---|---|
| `nexus-api` | `crates/nexus-api` | M1 | `TESTED` | Compiles cleanly; consumed by all crates & CLI |
| `nexus-storage` | `crates/nexus-storage` | M1 | `TESTED` | 5/5 unit tests pass; live `subst` (`N:` -> `C:\NEXUS`) verified |
| `nexus-hardware` | `crates/nexus-hardware` | M1 | `TESTED` | 4/4 unit tests pass; live Hyper-V/VBS/WHPX/GPU/RAM detection verified |
| `nexus-vm` | `crates/nexus-vm` | M2 | `TESTED` | 15/15 unit tests pass (discovery, `qemu-img`, args, console, memory safeguard, mock process spawn/boot-marker/stop); 1 conditional QEMU integration test skips until QEMU is installed |
| `nexus-device` | `crates/nexus-device` | M1/M2 | `TESTED` | 3/3 unit tests pass including SQLite v2 `vms` migration preserving v1 `devices` |
| `nexus-os-manager` | `crates/nexus-os-manager` | M1/M4 | `TESTED` | 1/1 unit test pass; live `os list` & Android SDK scan verified |
| `nexus-core` | `crates/nexus-core` | M1/M2 | `TESTED` | 2/2 unit tests pass; full `vm_*` orchestration integrated via `vm_ops.rs` |
| `nexus-cli` | `crates/nexus-cli` | M1/M2 | `TESTED` | Existing M1 commands + `nexus vm list/create/start/stop/status/inspect/logs/console/delete` verified |
| NEXUS Studio (React) | `apps/studio` | M1/M3 | `TESTED` | `tsc -b && vite build` passed (0 errors); IPC pending M3 |
| NEXUS Studio (Tauri) | `apps/studio/src-tauri` | M3 | `PLANNED` | Config scaffolded; excluded from workspace until M3 |
| QEMU Guest Boot (Alpine ARM64) | `crates/nexus-vm` | M2 | `BLOCKED` | Engine implemented & unit-tested; live boot awaiting user approval to install QEMU (`winget install SoftwareFreedomConservancy.QEMU`) and fetch official Alpine ARM64 netboot image |
| Android Backend | `operating-systems/android` | M4 | `PLANNED` | Waiting on Android SDK installation |
| NEXUS OS | `operating-systems/nexus-os` | M5 | `PLANNED` | ARM64 Linux kernel + userspace |
| KaiOS Module | `operating-systems/kaios` | M6 | `PLANNED` | Development simulator / runtime check |
| iOS UI Simulator | `operating-systems/ios-simulator` | M6 | `PLANNED` | Non-native UI & navigation preview |
