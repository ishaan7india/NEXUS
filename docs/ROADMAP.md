# NEXUS Roadmap

All milestones **M1–M7** are **COMPLETE (`TESTED`)**.

1. **Milestone 1 — Foundation** (`TESTED`)
   - Environment & `N:` backing-path verification, monorepo, Rust workspace, Studio scaffold, docs
2. **Milestone 2 — First Virtual Device** (`TESTED`)
   - QEMU 11.2.0 discovery, `qemu-img` QCOW2 management, ARM64 `virt` TCG engine, Alpine 3.25.1 boot & restart (`vm-09822b8065`)
3. **Milestone 3 — NEXUS Studio** (`TESTED` · tag `m3-verified`)
   - Tauri 2 + React desktop app, 19 core IPC commands, 7 views
4. **Milestone 4 — Android Integration** (`TESTED`)
   - Temurin JDK 17, Android SDK API 35, Emulator 37.3.10 + WHPX, ADB, APK lifecycle, process-tree RSS, `NEXUS_Android_35`
5. **Milestone 5 — NEXUS OS** (`TESTED`)
   - **M5.1**: Architecture & feasibility audit (Buildroot `BR2_EXTERNAL`, ARM64 `virt`, WSL2)
   - **M5.2 (`0.1.0` Genesis)**: Minimal bootable ARM64 Linux, 4-boot persistence (`vm-e8047fff60`)
   - **M5.3 (`0.2.0` Foundations, tag `m5.3-verified`)**: Persistent `/var/lib/nexus/log/`, bounded rotation, `standard`/`dev` profiles, `$6$` root auth, non-root `nexus`, `nexus-config`/`nexus-health`/`nexus-info`, 5-boot + clean `poweroff`, Studio IPC/UI integration
   - **M5.4 (`0.3.0` Atlas — Packages & Services)**: `.nxp` format, `nexus-pkg` (verify/install/list/info/remove/tamper-reject), `hello-nexus-1.0.0.nxp`, `nexus-sysmon-1.0.0.nxp`, `nexus-svc` + `heartbeat` auto-start daemon, 2-boot persistence (`vm-c72f79a4f0`)
   - **M5.5 (`0.3.0` Atlas — Graphical Shell)**: `nexus-shell` (`18 KB` zero-dep ARM64 VirtIO-GPU `/dev/fb0` mobile shell, live `/proc` status, 6 app tiles, evdev keyboard input, `1024×600` PPM pixel-verified) + QEMU `gtk`/`sdl` `virtio-gpu-device` wiring
6. **Milestone 6 — Additional Platforms** (`TESTED`)
   - Built-in honest **KaiOS Development Simulator** (`240×320`/`320×426`, D-pad/softkeys/T9, `manifest.webapp` validator)
   - Built-in honest **iOS UI Simulator** (`iPhone SE` / `15` / `15 Pro Max` / `iPad mini`, safe areas, nav stack, dark/light, landscape, sandboxed web preview)
7. **Milestone 7 — Advanced Features & Release Hardening** (`TESTED`)
   - Windows CNG `bcrypt.dll` SHA-256 (`2.1s` for `536 MB` vs `11m` pure-Rust debug)
   - QMP `pause` / `resume` / `restart` & honest `shutdown_graceful` reporting
   - QCOW2 native & raw-copy `ext4` snapshots (`create`/`list`/`restore`/`delete`)
   - VM configuration bundle export/import (with disk SHA-256)
   - Editable validated `configurations/nexus.local.toml` Settings UI
   - Interactive serial command dispatch in Studio Console page
   - Automatic `PATH` sanitization in `build-nexus-os.sh`
   - Release CLI binary (`target/release/nexus.exe`) & security scan (`0` secrets, `0` `eval`)
