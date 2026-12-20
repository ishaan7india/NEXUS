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
3. **Milestone 3 — NEXUS Studio** (`PLANNED`)
   - Add `apps/studio/src-tauri` to workspace / build Tauri 2 shell
   - Expose `nexus-core` operations over Tauri IPC commands
   - Wire Dashboard, Device Manager, Create Device, Config, Storage, and Settings screens to live data
4. **Milestone 4 — Android Integration** (`PLANNED`)
   - Official Android SDK / Emulator / AVD backend implementing `VirtualizationBackend`
   - ADB workflows: APK install/remove, launch, shell, logcat, file transfer, screenshot, GPS/battery simulation
5. **Milestone 5 — NEXUS OS** (`PLANNED`)
   - Original ARM64 Linux-based mobile OS, boot splash, startup services, custom mobile shell, system apps, app manifest & SDK
6. **Milestone 6 — Additional Platforms** (`PLANNED`)
   - KaiOS development simulator + runtime investigation
   - iOS UI & navigation development simulator (explicitly non-native)
   - Expanded hardware/sensor abstractions
7. **Milestone 7 — Advanced Features** (`PLANNED`)
   - Multi-instance orchestration, VM snapshots, export/import, performance tuning, packaging & installer
