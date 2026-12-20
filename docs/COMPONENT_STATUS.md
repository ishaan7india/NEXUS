# Component Status

Status values: `PLANNED` | `IN_PROGRESS` | `IMPLEMENTED` | `TESTED` | `BLOCKED`

| Component | Path | Milestone | Status | Notes |
|---|---|---|---|---|
| `nexus-api` | `crates/nexus-api` | M1 | `TESTED` | Compiles cleanly; consumed by all crates & CLI |
| `nexus-storage` | `crates/nexus-storage` | M1 | `TESTED` | 5/5 unit tests pass; live `subst` (`N:` -> `C:\NEXUS`) verified |
| `nexus-hardware` | `crates/nexus-hardware` | M1 | `TESTED` | 4/4 unit tests pass; live Hyper-V/VBS/WHPX/GPU/RAM detection verified |
| `nexus-vm` | `crates/nexus-vm` | M2 | `TESTED` | 15/15 unit tests + 1/1 real `qemu-img` integration test pass (create/info/resize) |
| `nexus-device` | `crates/nexus-device` | M1/M2 | `TESTED` | 3/3 unit tests pass; SQLite v2 `vms` + v3 `iso_path` migrations verified on live `nexus.db` |
| `nexus-os-manager` | `crates/nexus-os-manager` | M1/M4 | `TESTED` | 10/10 unit tests pass (Android SDK/AVD/Emulator/ADB parsers, validators, discovery + OS catalog) |
| `nexus-core` | `crates/nexus-core` | M1–M4 | `TESTED` | 2/2 unit tests pass; added `android_ops.rs` with cross-runtime 1-guest safeguard |
| `nexus-cli` | `crates/nexus-cli` | M1–M4 | `TESTED` | M1/M2 commands + `nexus android doctor|sdk|avd|adb|apps|install|push|pull` verified |
| NEXUS Studio (React) | `apps/studio` | M3/M4 | `TESTED` | Added `AndroidPage` (SDK setup, AVDs, Logcat, Apps) + Dashboard/Devices badges; `tsc -b && vite build` PASS |
| NEXUS Studio (Tauri) | `apps/studio/src-tauri` | M3/M4 | `TESTED` | M3 tagged `m3-verified`; added 15 Android IPC commands; `cargo test` + `cargo build` PASS (0 warnings) |
| QEMU Guest Boot (Alpine ARM64) | `crates/nexus-vm` | M2 | `TESTED` | `NEXUS-LINUX-01` (`vm-09822b8065`) intact & regression-checked (`qcow2 4.00 GB / 0.19 MB`) |
| Android Runtime (Boot + ADB) | `operating-systems/android` | M4 | `TESTED` | Real Android 15 (API 35, `google_apis;x86_64`) booted in 130s via WHPX (`emulator-5554`), `sys.boot_completed=1`, props/screen/241 pkgs/logcat verified, graceful stop OK; APK install/launch pending test APK |
| NEXUS OS | `operating-systems/nexus-os` | M5 | `PLANNED` | ARM64 Linux kernel + userspace |
| KaiOS Module | `operating-systems/kaios` | M6 | `PLANNED` | Development simulator / runtime check |
| iOS UI Simulator | `operating-systems/ios-simulator` | M6 | `PLANNED` | Non-native UI & navigation preview |
