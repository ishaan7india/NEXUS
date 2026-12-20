# NEXUS Roadmap

1. **Milestone 1 — Foundation** (`TESTED`)
   - Environment & `N:` backing-path verification
   - Monorepo + Git initialization
   - Rust workspace (`nexus-api`, `nexus-storage`, `nexus-hardware`, `nexus-vm`, `nexus-device`, `nexus-os-manager`, `nexus-core`, `nexus-cli`)
   - React + TypeScript + Tailwind + Tauri 2 Studio scaffold
   - Core documentation & multi-agent handoff files
2. **Milestone 2 — First Virtual Device** (`TESTED`)
   - [x] Robust QEMU & `qemu-img` discovery (`discovery.rs`)
   - [x] `qemu-img` QCOW2 disk create/inspect/resize/convert (`disk.rs`)
   - [x] ARM64 `virt` config, memory safeguards (512 MB default / 1024 MB max), read-only ISO `virtio-blk` media (`iso_path`), and TCG enforcement (`config.rs`, `args.rs`)
   - [x] Process supervision, QMP graceful shutdown, distinct `BOOTED` state, and serial console (`process.rs`, `console.rs`)
   - [x] SQLite v2 `vms` + v3 `iso_path` migrations, `nexus-core` `vm_*` orchestration, and `nexus vm` CLI commands
   - [x] Reproducible official Alpine 3.25.1 ARM64 download/SHA-256 script (`scripts/fetch-alpine-arm64.ps1`)
   - [x] QEMU 11.2.0 installed & verified (`winget install SoftwareFreedomConservancy.QEMU`)
   - [x] Verified real Alpine Linux 3.25.1 ARM64 guest boot, userspace login prompt, graceful QMP shutdown, and restart (`vm-09822b8065` / `NEXUS-LINUX-01`)
3. **Milestone 3 — NEXUS Studio** (`TESTED` · tag `m3-verified`)
   - [x] Tauri 2.13.1 IPC backend (`apps/studio/src-tauri`) linking `nexus-core` with 19 typed commands via `spawn_blocking`
   - [x] Least-privilege capability (`capabilities/default.json`) and generated app icons
   - [x] Typed frontend API client (`src/lib/api.ts`, `src/lib/types.ts`) and dark design system (`src/components/Ui.tsx`)
   - [x] 7 live pages: Dashboard, My Devices, 6-step Create Device wizard, Operating Systems, Device Details, read-only Console, Settings
   - [x] Verified and tagged `m3-verified` (`2fcbc9b`)
4. **Milestone 4 — Android Integration** (`TESTED` — Complete)
   - [x] Official Android SDK & JDK discovery, AVD manager, Emulator supervisor, typed ADB wrapper (`crates/nexus-os-manager/src/android/`)
   - [x] SQLite migration v4 (`runtime_type`), `nexus-core/src/android_ops.rs` (1-active-guest safeguard), `nexus android` CLI
   - [x] 15 Android Tauri IPC commands + Studio `AndroidPage`, Dashboard status, `QEMU` runtime badge
   - [x] Eclipse Temurin JDK 17 (`17.0.21.1`) + Android SDK API 35 (`emulator 37.3.10`, `adb 1.0.41`, `google_apis;x86_64`) installed & WHPX verified
   - [x] Runtime verification: created `NEXUS_Android_35`, booted under WHPX (`sys.boot_completed=1`), verified ADB (`emulator-5554`), Android 15 / API 35 / `1080x2400 @ 420dpi`, 241 packages, logcat, and graceful stop
   - [x] APK validation: installed, verified, launched (`MainActivity` PID verified), and uninstalled official Fossify Calculator v1.4.0 (`org.fossify.math`, GPL-3.0, SHA-256 verified)
   - [x] Process-tree RSS fix: aggregates `emulator.exe` + `qemu-system-x86_64-headless.exe` + `netsimd.exe` + `crashpad_handler.exe` (`1,439 MB` live)
5. **Milestone 5 — NEXUS OS** (`PLANNED`)
   - Original ARM64 Linux-based mobile OS, boot splash, startup services, custom mobile shell, system apps, app manifest & SDK
6. **Milestone 6 — Additional Platforms** (`PLANNED`)
   - KaiOS development simulator + runtime investigation
   - iOS UI & navigation development simulator (explicitly non-native)
   - Expanded hardware/sensor abstractions
7. **Milestone 7 — Advanced Features** (`PLANNED`)
   - Multi-instance orchestration, VM snapshots, export/import, performance tuning, packaging & installer
