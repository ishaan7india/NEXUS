# Agent Handoff

## Current Milestone
**Milestone 5.3 — NEXUS OS 0.2.0 Foundations** (`TESTED` — **COMPLETE!** All Stages 0–4 verified and committed)

Previous verified milestones: M3 tag `m3-verified` (`2fcbc9b`), M4 (`4391ed0`), M5.2 `BR2_EXTERNAL` checkpoint (`9110dc0`), M5.2 integration & boot verification (`887813b`), M5.3 S1 (`b8c3d33`), M5.3 S2 (`6c72ad9`), M5.3 S3 (`8d2143f`, `e6120ed`).

## M5.3 Progress
- **Stage 0 (`TESTED` — untracked script preserved)**: `operating-systems/nexus-os/scripts/build-nexus-os.sh` (incremental default, automatic `host-libopenssl -j1` race guard, root refusal, manifest SHA-256 verification). Dry-run + `--verify-only` + root-refusal checks passed. Confirmed `rdinit=/init` warning is upstream Linux `6.18.7/init/main.c:164,1607`.
- **Stage 1 (`IMPLEMENTED` / host-isolated POSIX tested — NOT built or booted yet)**:
  - Separate `0.2.0` overlay at `operating-systems/nexus-os/br2-external/board/nexus/qemu-arm64-virt-0.2/rootfs_overlay/` (`0.1.0` `qemu-arm64-virt/` untouched).
  - Decision on `/var/log`: keep Buildroot `skeleton-init-sysv` `/var/log -> ../tmp` untouched for `syslogd`/`klogd`; store canonical persistent logs under `/var/lib/nexus/log/` on writable `ext4`.
  - Files: `etc/nexus/logging.conf`, `etc/fstab`, `etc/inittab`, `etc/init.d/{S01nexus-boot,S20nexus-identity,S99nexus-ready}`, `usr/bin/{nexus-log-rotate,nexus-info}`.
  - Bounds: `boot.log` 64 KiB×5, `boot-history.log` 32 KiB×3, `current-boot.log` 16 KiB (max ~528 KiB total).
  - Verified in WSL2 isolated `/tmp` via POSIX `sh`: LF check (8/8), `sh -n` (5/5), permissions (`0755`/`0750`/`0640`), 3-boot cycle history/current separation, `started_at`/`ready_at`/`state=ready` snapshot, stale `.tmp` cleanup, unrelated file preservation, bounded rotation (`.1`–`.3`, stale `.4`/`.5` removed), corrupt `boot-count` recovery, read-only dir graceful degradation (`NEXUS_OS_PERSISTENCE_READONLY`), `nexus-info`, `S01nexus-boot`.
  - No Buildroot build, VM boot, or image export was performed.

- **Stage 2 (`IMPLEMENTED` / isolated POSIX tested — NOT built or booted yet)**:
  - Auth & user model: `users_table.txt` creates non-root `nexus` (`1000:1000`, `/home/nexus`, `/bin/sh`, password `!`, no admin groups). SSH/Dropbear/OpenSSH disabled in both `0.2.0` defconfigs.
  - Standard vs Dev profiles: `configs/nexus_qemu_arm64_virt_0_2_defconfig` (`standard`, fails closed without valid `$5$`/`$6$` root hash via `NEXUS_ROOT_PASSWORD_HASH_FILE` / `NEXUS_ROOT_PASSWORD_HASH`) and `configs/nexus_qemu_arm64_virt_0_2_dev_defconfig` (`dev`, clearly labelled, root locked `!` unless `NEXUS_DEV_ALLOW_PASSWORDLESS_ROOT=1`). Zero secrets/hashes in Git.
  - Core services: `usr/bin/nexus-config` (allowlisted KV under `/var/lib/nexus/config/system.conf`, no `eval`/sourcing, atomic updates, `0644`), `usr/bin/nexus-health` (exit `0`/`1`/`2`, reports `UNKNOWN` for unreadable metrics), extended `usr/bin/nexus-info` (config summary + service presence), idempotent shutdown lock (`/run/nexus-shutdown.lock`, `state=stopping`).
  - `board/nexus/qemu-arm64-virt-0.2/post-build.sh` enforces `0755` on all 7 scripts & fails closed on missing files/auth; `post-image.sh` extends schema v1 manifest with `build_profile`, `root_auth`, `non_root_user`, `ssh_enabled`, `persistent_log_dir`, `services`.
  - Updated untracked Stage 0 wrapper `scripts/build-nexus-os.sh` minimally to target `0_2` / `0_2_dev` defconfigs and report root-auth readiness (dry-run verified).
  - Verified via 10 isolated test suites in WSL2 `/tmp/nexus-stage2-test.*` (`ALL_STAGE2_TESTS_PASS`; zero Buildroot builds or VM boots).

- **Stage 3 (`TESTED` — Complete)**:
  - **Standard Build** (`build-nexus-os.sh --profile standard --jlevel 4`, clean Linux `PATH`, no `make clean`): **`64s`**, downloaded `host-libxcrypt 4.5.2`, reused toolchain/glibc/OpenSSL/kernel, log `/home/nexus/nexus-build/logs/build-standard-20261223T140507Z.log`.
  - **Exported `N:\NEXUS\images\nexus-os\0.2.0\`**:
    - `Image`: `13,236,736 B`, SHA-256 `4e5177bfe740f9938d5ef7e5ffcd1a7ec1185eb57b750f436da229c75f1633ba`
    - `rootfs.ext4`: `268,435,456 B`, SHA-256 `4a1573112be9887cfa66d9e5a7874472a31975a9a11717873dfda0352735252d` (re-verified immutable after 4 boots)
    - `manifest.json`: schema v1, `build_profile: "standard"`, `root_auth: "sha-crypt-shadow"`, `non_root_user: "nexus"`, `ssh_enabled: false`.
  - **Rootfs audit (`debugfs`)**: `/etc/shadow` `root` = valid `$6$` SHA-512 hash (len 106, never printed), `nexus` = `!` locked; `passwd`/`group` `1000:1000`; all 7 scripts `0755`; `/var/lib/nexus` `0755`, `/var/lib/nexus/config` `0755`, `/var/lib/nexus/log` `0750`, `/home/nexus` `0750` (`1000:1000`); zero SSH binaries.
  - **Test VM `NEXUS-OS-FOUNDATIONS-01` (`vm-e8a9640c5a`)**: `arm64`/`virt`/`cortex-a57`/`2 vCPU`/`512 MB`/`tcg`, writable `N:\NEXUS\images\vm-e8a9640c5a.ext4`, host QEMU RSS `174 MB`.
  - **5-boot runtime persistence & clean `poweroff` verification**: `boot_count` `1 → 2 → 3 → 4 → 5` with 5 unique `boot_id`s (`7c01f6bc...`, `5be11b1e...`, `7dc881b3...`, `8292dca1...`, `45e9798e...`); `debugfs` verified `boot-history.log` retained all 5 boots plus `2026-12-23T14:35:06Z STOP boot_count=5 boot_id=45e9798e-8b27-4dc7-9706-78eb0f88db3c`, `/var/lib/nexus/boot-count` = `5`, `/var/lib/nexus/current-boot` = `state=stopping`, `system.conf` persisted cleanly, and offline `e2fsck -fn` passed completely clean (`495/65536 files, 35072/262144 blocks`, zero journal recovery warnings).
  - **Auth & service verification**: wrong `root` pw → `Login incorrect`; locked `nexus` → `login: bad salt`; interactive `root` login, `nexus-info`, `nexus-health` (`HEALTHY` as `root`, `UNKNOWN` on restricted logs as `nexus`), `nexus-config` validation/persistence/invalid-key rejection, and dedicated non-root `nexus` (`1000:1000`, config write denied) all verified.
  - **Known note**: QMP `system_powerdown` fell back to `quit` on ARM64 `virt` + BusyBox `init` (Issue #20; `runtime.json` may record `shutdown_graceful: true` on fallback). Use in-guest `poweroff` for clean `STOP` log & unmount.
  - **Regressions**: `cargo test --workspace` **`47/47`**, `cargo build --bin nexus` **PASS**, Studio `npm.cmd run build` **PASS** (`8.21s`), Tauri `cargo check` **PASS** (`29.21s`).

- **Stage 4 (`TESTED` — Complete)**:
  - **Backend (`nexus-os-manager`, `nexus-core`)**: optional M5.3 manifest fields (`build_profile`, `root_auth`, `non_root_user`, `ssh_enabled`, `persistent_log_dir`, `services`), `InvalidNexusOsRelease` + `NexusOsDiscoveryReport` + `discover_nexus_os_images_detailed` (reports missing/corrupt `manifest.json`, ignores loose files), `nexus_os_verify_image`, and single-release SHA-256 verification + overwrite guard in `nexus_os_create_vm`.
  - **Tauri IPC (`apps/studio/src-tauri`)**: added `list_nexus_os_images`, `verify_nexus_os_image`, and `create_nexus_os_vm` commands in `commands.rs` + registered in `main.rs`.
  - **Studio UI (`apps/studio/src`)**: updated `types.ts`, `api.ts` (added `detectVmOsLabel`, `isNexusOsVm`), `OsLibraryPage.tsx` (NEXUS OS Releases panel with SHA-256 verify + Create VM + invalid dir banner, stale M3 badges removed), `CreateDevicePage.tsx` (NEXUS OS version selector + Alpine + honest Android tab link + immutable ext4 note), `DevicesPage.tsx`, `DeviceDetailsPage.tsx` (`serial_port` + disk isolation row), `DashboardPage.tsx`, and `App.tsx` (dynamic QEMU version).
  - **Validation**: `cargo test --workspace` **`49/49`**, Tauri `cargo test` **`2/2`** (`51/51` total, `0` warnings), `cargo build --bin nexus` **PASS**, Studio `npm.cmd run build` **PASS** (`231.47 kB` / `68.39 kB` gzip), `nexus os list` + `nexus os nexus-os --verify` (`0.1.0` & `0.2.0` `verified=true`) + `nexus android doctor` (`PASS`), and real end-to-end `nexus vm create --from-nexus-os 0.2.0` (`vm-67114f2f2d`, unique `256 MB` copy matching golden hash, inspected, cleanly deleted).
  - **Known note**: Pre-existing `cargo fmt --check` wrapping diffs remain untouched across M1–M4 files; debug pure-Rust SHA-256 over `256 MB` takes ~2–3 min (Issue #19).

## Preserved Verified Runtime State
1. **NEXUS OS 0.2.0 (Foundations, QEMU 11.2.0 / TCG)**: `NEXUS-OS-FOUNDATIONS-01` (`vm-e8a9640c5a`, `vm-e8a9640c5a.ext4`, golden `images/nexus-os/0.2.0/` immutable, **`STOPPED`**).
2. **NEXUS OS 0.1.0 (Genesis, QEMU 11.2.0 / TCG)**: `NEXUS-OS-GENESIS-01` (`vm-e8047fff60`, `vm-e8047fff60.ext4`, golden `images/nexus-os/0.1.0/` hash verified untouched, **`STOPPED`**).
3. **Alpine Linux 3.25.1 (QEMU 11.2.0 / TCG)**: `NEXUS-LINUX-01` (`vm-09822b8065`, `vm-09822b8065.qcow2`, intact, **`STOPPED`**).
4. **Android 15 / API 35 (Emulator 37.3.10 / WHPX)**: `NEXUS_Android_35` (intact, **`STOPPED`**).

## Exact Next Task
- **M5.4 — Package Format & Service Management (`.nxp` packages)** or **M5.5 — Graphical Mobile Shell Prototype (VirtIO-GPU + Wayland)** — await user selection before starting.
