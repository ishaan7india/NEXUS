# Component Status

Status values: `PLANNED` | `IN_PROGRESS` | `IMPLEMENTED` | `TESTED` | `BLOCKED`

| Component | Path | Milestone | Status | Notes |
|---|---|---|---|---|
| `nexus-api` | `crates/nexus-api` | M1 | `TESTED` | Compiles cleanly; consumed by all crates & CLI |
| `nexus-storage` | `crates/nexus-storage` | M1 | `TESTED` | 5/5 unit tests pass; live `subst` (`N:` -> `C:\NEXUS`) verified |
| `nexus-hardware` | `crates/nexus-hardware` | M1 | `TESTED` | 4/4 unit tests pass; live Hyper-V/VBS/WHPX/GPU/RAM detection verified |
| `nexus-vm` | `crates/nexus-vm` | M1/M2 | `TESTED` | 3/3 unit tests pass; QEMU discovery honestly reports missing binary |
| `nexus-device` | `crates/nexus-device` | M1 | `TESTED` | 2/2 unit tests pass; live SQLite CRUD & activity log verified via CLI |
| `nexus-os-manager` | `crates/nexus-os-manager` | M1/M4 | `TESTED` | 1/1 unit test pass; live `os list` & Android SDK scan verified |
| `nexus-core` | `crates/nexus-core` | M1 | `TESTED` | 1/1 unit test pass; powers full CLI diagnostics & device ops |
| `nexus-cli` | `crates/nexus-cli` | M1 | `TESTED` | `system info`, `doctor`, `os list`, `device create/list/configure/delete/start`, `logs` verified |
| NEXUS Studio (React) | `apps/studio` | M1/M3 | `TESTED` | `tsc -b && vite build` passed (0 errors); IPC pending M3 |
| NEXUS Studio (Tauri) | `apps/studio/src-tauri` | M3 | `PLANNED` | Config scaffolded; excluded from workspace until M3 |
| QEMU Guest Boot | `crates/nexus-vm` | M2 | `BLOCKED` | Waiting on QEMU installation on host |
| Android Backend | `operating-systems/android` | M4 | `PLANNED` | Waiting on Android SDK installation |
| NEXUS OS | `operating-systems/nexus-os` | M5 | `PLANNED` | ARM64 Linux kernel + userspace |
| KaiOS Module | `operating-systems/kaios` | M6 | `PLANNED` | Development simulator / runtime check |
| iOS UI Simulator | `operating-systems/ios-simulator` | M6 | `PLANNED` | Non-native UI & navigation preview |
