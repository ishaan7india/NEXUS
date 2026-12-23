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
5. **Milestone 5 — NEXUS OS** (`IN_PROGRESS`)
   - **M5.1 — OS Architecture & Feasibility Audit** (`TESTED` — approved: Buildroot `BR2_EXTERNAL`, ARM64 QEMU `virt`, BusyBox init, writable `ext4`, WSL2 Ubuntu 24.04)
   - **M5.2 — Minimal Bootable NEXUS OS** (`TESTED` — Complete)
     - [x] **Build verified**: WSL2 Ubuntu 24.04 LTS (non-root `nexus` user), Buildroot `2026.02.3` (`2026.02.x`, `679b9ead...`), `BR2_EXTERNAL` checkpoint (`9110dc0`), Linux `6.18.7-nexus` `Image` (`13 MB`), `rootfs.ext4` (`256 MB` `NEXUS_ROOT`), `manifest.json`
     - [x] **Image exported**: Copied to `N:\NEXUS\images\nexus-os\0.1.0\` with SHA-256 verified against `manifest.json`
     - [x] **Image discovered**: `nexus-os-manager::nexus_os` validates schema v1, artifact safety, sizes, and pure-Rust FIPS 180-4 SHA-256; `nexus os list` reports `nexus-os` as `IMPLEMENTED` / `ready`
     - [x] **VM created**: `NEXUS-OS-GENESIS-01` (`vm-e8047fff60`) provisioned from verified manifest with dedicated writable `vm-e8047fff60.ext4` copy (golden image immutable)
     - [x] **First boot verified**: Real ARM64 Linux `6.18.7-nexus` boot under QEMU `11.2.0` / TCG, `NEXUS_OS_BOOT_COMPLETE`, `nexus login:`, `root` login, `hostname=nexus`, `/etc/os-release`, rw `ext4` root, and live `nexus-info` execution
     - [x] **Persistent storage verified**: Across 4 boots, `/var/lib/nexus/boot-count` incremented `1` → `2` → `3` → `4`, `/var/lib/nexus/persist-check.txt` (`NEXUS_PERSIST_SENTINEL_OK`) survived clean `poweroff` + restart, `latest_run_slice` prevented stale marker matches, and read-only `e2fsck -fn` passed cleanly
   - **M5.3 — Foundations (`0.2.0`, `TESTED` — Complete)**
     - [x] **Stage 0 — Build Script & Warning Trace**: `scripts/build-nexus-os.sh` (incremental default, automatic `host-libopenssl -j1` guard, root refusal, manifest verify; dry-run tested); confirmed `rdinit=/init` warning is benign upstream Linux `6.18.7/init/main.c` default probe
     - [x] **Stage 1 — Persistent Logging & Storage Layout** *(static + isolated POSIX tested; not yet built/booted)*: separate `board/nexus/qemu-arm64-virt-0.2/rootfs_overlay/` (`0.1.0` untouched), `/etc/nexus/logging.conf`, `/var/lib/nexus/log/` (`boot.log` 64 KiB×5, `boot-history.log` 32 KiB×3, `current-boot.log` 16 KiB), `nexus-log-rotate`, updated `S01`/`S20`/`S99`/`nexus-info`/`fstab`/`inittab`
     - [x] **Stage 2 — Authentication, `nexus` User & Core Services** *(static + isolated POSIX tested; not yet built/booted)*: non-root `nexus` (`1000:1000`, `!` locked, no sudo), fail-closed `$5$`/`$6$` root provisioning in `post-build.sh`, explicit `dev` profile, SSH disabled, `nexus-config`, `nexus-health`, extended `nexus-info`, idempotent `rcK` shutdown, `0_2` & `0_2_dev` defconfigs, schema v1 `post-image.sh`
     - [x] **Stage 3 — Incremental Build, Export (`0.2.0`) & Multi-Boot Validation** (`TESTED` — Complete): built `standard` (`64s`, `sha-crypt-shadow`), exported to `images/nexus-os/0.2.0/` (`0.1.0` untouched), created `NEXUS-OS-FOUNDATIONS-01` (`vm-e8a9640c5a`), verified 5 boots with persistent `/var/lib/nexus/log/` & unique `boot_id`s, negative-auth rejection, interactive `root` login, `nexus-info`, `nexus-health` (`HEALTHY` as `root`, `UNKNOWN` on restricted logs as `nexus`), `nexus-config` persistence/invalid-key rejection, non-root `nexus` (`1000:1000`, write denied), clean in-guest `poweroff` (`STOP` event + clean `e2fsck -fn`), and `47/47` Rust tests + Studio/Tauri builds
     - [x] **Stage 4 — Studio IPC & UI Integration** (`TESTED` — Complete): optional M5.3 manifest fields & `discover_nexus_os_images_detailed` (reports invalid/missing dirs, ignores loose files), `nexus_os_verify_image`, single-release verify on create, 3 Tauri commands (`list_nexus_os_images`, `verify_nexus_os_image`, `create_nexus_os_vm`), updated `OsLibraryPage`, `CreateDevicePage`, `DevicesPage`, `DeviceDetailsPage`, `DashboardPage`, `App.tsx`, stale M3 badges removed, `51/51` Rust tests + Studio build + real `0.2.0` VM provisioning/immutability test PASS
     - [x] **Stage 5 — Regression, Docs & Completion** (`TESTED` — Complete): docs synchronized, M5.3 closed out, golden `0.1.0`/`0.2.0` images and all existing VMs/AVD preserved `STOPPED`
   - **M5.4+ — Package Format, Graphical Mobile Shell & Apps** (`PLANNED`)
6. **Milestone 6 — Additional Platforms** (`PLANNED`)
   - KaiOS development simulator + runtime investigation
   - iOS UI & navigation development simulator (explicitly non-native)
   - Expanded hardware/sensor abstractions
7. **Milestone 7 — Advanced Features** (`PLANNED`)
   - Multi-instance orchestration, VM snapshots, export/import, performance tuning, packaging & installer
