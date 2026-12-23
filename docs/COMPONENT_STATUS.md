# Component Status

Status values: `PLANNED` | `IN_PROGRESS` | `IMPLEMENTED` | `TESTED` | `BLOCKED`

| Component | Path | Milestone | Status | Notes |
|---|---|---|---|---|
| `nexus-api` | `crates/nexus-api` | M1 | `TESTED` | Shared enums, DTOs, reports |
| `nexus-storage` | `crates/nexus-storage` | M1 | `TESTED` | 5/5 unit tests pass; `subst` (`N:` -> `C:\NEXUS`), path-traversal & safe-delete guards |
| `nexus-hardware` | `crates/nexus-hardware` | M1 | `TESTED` | 4/4 unit tests pass; Hyper-V/VBS/WHPX/GPU/RAM detection |
| `nexus-vm` | `crates/nexus-vm` | M2/M5.2/M5.5/M7 | `TESTED` | 18/18 unit + 1 `qemu-img` integration test pass; QMP pause/resume, honest `shutdown_graceful`, `gtk`/`sdl` + `virtio-gpu` display args, QCOW2 snapshots |
| `nexus-device` | `crates/nexus-device` | M1–M7 | `TESTED` | 3/3 unit tests pass; SQLite v2–v4 migrations + `set_display_backend` |
| `nexus-os-manager` | `crates/nexus-os-manager` | M1–M7 | `TESTED` | 16/16 unit tests pass; Windows CNG SHA-256 (`2.1s` for 536 MB), detailed manifest discovery (`invalid_releases`), honest KaiOS/iOS simulator flags |
| `nexus-core` | `crates/nexus-core` | M1–M7 | `TESTED` | 4/4 unit tests pass; pause/resume/restart, raw-copy & QCOW2 snapshots, export/import bundle, validated `save_local_settings`, single-release SHA-256 verify |
| `nexus-cli` | `crates/nexus-cli` | M1–M7 | `TESTED` | Release binary built (`target/release/nexus.exe`); full `vm`, `os`, `android`, `device`, `doctor`, `system` commands |
| NEXUS Studio (React) | `apps/studio` | M3–M7 | `TESTED` | `npm.cmd run build` PASS (`263.23 kB` / `75.60 kB` gzip, `12.85s`); 10 views incl. KaiOS Sim, iOS Sim, interactive console, snapshots, editable settings |
| NEXUS Studio (Tauri) | `apps/studio/src-tauri` | M3–M7 | `TESTED` | `cargo test` PASS (`2/2`, `0` warnings); 48 typed IPC commands registered |
| Alpine Linux 3.25.1 ARM64 | `images/alpine-arm64` | M2 | `TESTED` | `NEXUS-LINUX-01` (`vm-09822b8065`) intact & `STOPPED` (`qcow2 4.00 GB / 0.19 MB`) |
| Android 15 (API 35) | `operating-systems/android` | M4 | `TESTED` | `NEXUS_Android_35` WHPX, ADB, APK lifecycle, process-tree RSS, `android doctor` PASS |
| NEXUS OS 0.1.0 (Genesis) | `operating-systems/nexus-os` | M5.2 | `TESTED` | Golden `rootfs.ext4` immutable & verified; `NEXUS-OS-GENESIS-01` (`vm-e8047fff60`) 4 boots verified |
| NEXUS OS 0.2.0 (Foundations) | `operating-systems/nexus-os` | M5.3 | `TESTED` | Golden `rootfs.ext4` immutable & verified; `NEXUS-OS-FOUNDATIONS-01` (`vm-e8a9640c5a`) 5 boots + clean `poweroff` `STOP` + `e2fsck -fn` clean |
| NEXUS OS 0.3.0 (Atlas) | `operating-systems/nexus-os` | M5.4/M5.5 | `TESTED` | Incremental `19s` build (`sha-crypt-shadow`), `nexus-pkg` + 2 verified `.nxp` packages, `nexus-svc` + `heartbeat`, `nexus-shell` (`18 KB`, PPM pixel-verified), `NEXUS-OS-ATLAS-01` (`vm-c72f79a4f0`) 2-boot persistence + QMP pause/resume/honest-stop + snapshot + export PASS |
| KaiOS Development Simulator | `apps/studio/src/pages/KaiOsSimulatorPage.tsx` | M6 | `TESTED` | Built-in `240×320`/`320×426` keypad/D-pad simulator + `manifest.webapp` validator (NOT genuine KaiOS/Gecko) |
| iOS UI Simulator | `apps/studio/src/pages/IosSimulatorPage.tsx` | M6 | `TESTED` | Built-in responsive iPhone/iPad UI & navigation stack simulator + sandboxed web preview (NOT genuine iOS) |
