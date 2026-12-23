# Component Status

Status values: `PLANNED` | `IN_PROGRESS` | `IMPLEMENTED` | `TESTED` | `BLOCKED`

| Component | Path | Milestone | Status | Notes |
|---|---|---|---|---|
| `nexus-api` | `crates/nexus-api` | M1 | `TESTED` | Compiles cleanly; consumed by all crates & CLI |
| `nexus-storage` | `crates/nexus-storage` | M1 | `TESTED` | 5/5 unit tests pass; live `subst` (`N:` -> `C:\NEXUS`) verified |
| `nexus-hardware` | `crates/nexus-hardware` | M1 | `TESTED` | 4/4 unit tests pass; live Hyper-V/VBS/WHPX/GPU/RAM detection verified |
| `nexus-vm` | `crates/nexus-vm` | M2/M5.2 | `TESTED` | 17/17 unit tests pass; added `ext4`→`raw`, `serial_port` socket chardev, `NEXUS_OS_BOOT_COMPLETE` markers, and `latest_run_slice` reboot-safe boot detection |
| `nexus-device` | `crates/nexus-device` | M1/M2/M4 | `TESTED` | 3/3 unit tests pass; SQLite v2 `vms` + v3 `iso_path` + v4 `runtime_type` migrations verified on live `nexus.db` |
| `nexus-os-manager` | `crates/nexus-os-manager` | M1/M4/M5.2 | `TESTED` | 15/15 unit tests pass (incl. `nexus_os.rs` manifest schema, pure-Rust FIPS 180-4 SHA-256, tamper & path-traversal tests) |
| `nexus-core` | `crates/nexus-core` | M1–M5.2 | `TESTED` | 2/2 unit tests pass; added `nexus_os_ops.rs` (manifest discovery, golden-immutable per-VM `ext4` copy, localhost `vm_serial_send`) |
| `nexus-cli` | `crates/nexus-cli` | M1–M5.2 | `TESTED` | Added `nexus os nexus-os --verify`, `nexus vm create --from-nexus-os`, `nexus vm serial-exec`; M1–M4 commands intact |
| NEXUS Studio (React) | `apps/studio` | M3/M4 | `TESTED` | `npm.cmd run build` (`tsc -b && vite build`) PASS (`219.71 kB` / `65.49 kB` gzip, `30.34s`) |
| NEXUS Studio (Tauri) | `apps/studio/src-tauri` | M3/M4 | `TESTED` | `cargo check` PASS (`0` warnings, `14m 23s`) against updated workspace crates |
| QEMU Guest Boot (Alpine ARM64) | `crates/nexus-vm` | M2 | `TESTED` | `NEXUS-LINUX-01` (`vm-09822b8065`) intact & `STOPPED` (`qcow2 4.00 GB / 0.19 MB`) |
| Android Runtime (Boot + ADB + APK) | `operating-systems/android` | M4 | `TESTED` | Android 15 (API 35, `google_apis;x86_64`) WHPX boot, ADB, `org.fossify.math` install/launch/uninstall, aggregate tree RSS (`1,439 MB` / 4 procs), graceful stop all runtime-verified; `NEXUS_Android_35` `STOPPED` |
| NEXUS OS 0.1.0 (Genesis) | `operating-systems/nexus-os` | M5.2 | `TESTED` | Buildroot `2026.02.3` ARM64 build verified, exported & SHA-256 verified, discovered via `manifest.json`, VM `NEXUS-OS-GENESIS-01` (`vm-e8047fff60`) created, 4 real QEMU boots verified (`NEXUS_OS_BOOT_COMPLETE`, `nexus-info`, rw ext4), persistent `/var/lib/nexus` (`boot-count` 1→4 + `persist-check.txt`) & clean `e2fsck -fn` verified (preserved untouched) |
| NEXUS OS 0.2.0 (Foundations) | `operating-systems/nexus-os` | M5.3 | `TESTED` | Stage 3 `standard` build (`64s`), export (`images/nexus-os/0.2.0/`), SHA-256, `shadow` (`$6$`/`!`), perms, 5-boot persistent `/var/lib/nexus/log/`, negative & positive interactive `root` login, `nexus-info`, `nexus-health` (`HEALTHY` as `root`, `UNKNOWN` on restricted logs as `nexus`), `nexus-config` validation/persistence, non-root `nexus` (`1000:1000`, write denied), clean in-guest `poweroff` (`STOP` event + clean `e2fsck -fn`), and `47/47` regressions PASS on `vm-e8a9640c5a`; Stage 4 Studio integration next |
| KaiOS Module | `operating-systems/kaios` | M6 | `PLANNED` | Development simulator / runtime check |
| iOS UI Simulator | `operating-systems/ios-simulator` | M6 | `PLANNED` | Non-native UI & navigation preview |
