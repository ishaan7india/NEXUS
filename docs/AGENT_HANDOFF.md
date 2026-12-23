# Agent Handoff

## Current Milestone
**Milestone 5.3 — NEXUS OS 0.2.0 Foundations** (`IN_PROGRESS` — Stage 3 automated build/export/4-boot/auth-rejection/regression checks PASS; **awaiting user interactive `root` login verification and approval before Stage 4**)

Previous verified milestones: M3 tag `m3-verified` (`2fcbc9b`), M4 (`4391ed0`), M5.2 `BR2_EXTERNAL` checkpoint (`9110dc0`), M5.2 integration & boot verification (`887813b`).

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

- **Stage 3 (`IMPLEMENTED` / automated runtime-verified — interactive user password login pending)**:
  - **Standard Build** (`build-nexus-os.sh --profile standard --jlevel 4`, clean Linux `PATH`, no `make clean`): **`64s`**, downloaded `host-libxcrypt 4.5.2`, reused toolchain/glibc/OpenSSL/kernel, log `/home/nexus/nexus-build/logs/build-standard-20261223T140507Z.log`.
  - **Exported `N:\NEXUS\images\nexus-os\0.2.0\`**:
    - `Image`: `13,236,736 B`, SHA-256 `4e5177bfe740f9938d5ef7e5ffcd1a7ec1185eb57b750f436da229c75f1633ba`
    - `rootfs.ext4`: `268,435,456 B`, SHA-256 `4a1573112be9887cfa66d9e5a7874472a31975a9a11717873dfda0352735252d` (re-verified immutable after 4 boots)
    - `manifest.json`: schema v1, `build_profile: "standard"`, `root_auth: "sha-crypt-shadow"`, `non_root_user: "nexus"`, `ssh_enabled: false`.
  - **Rootfs audit (`debugfs`)**: `/etc/shadow` `root` = valid `$6$` SHA-512 hash (len 106, never printed), `nexus` = `!` locked; `passwd`/`group` `1000:1000`; all 7 scripts `0755`; `/var/lib/nexus` `0755`, `/var/lib/nexus/config` `0755`, `/var/lib/nexus/log` `0750`, `/home/nexus` `0750` (`1000:1000`); zero SSH binaries.
  - **Test VM `NEXUS-OS-FOUNDATIONS-01` (`vm-e8a9640c5a`)**: `arm64`/`virt`/`cortex-a57`/`2 vCPU`/`512 MB`/`tcg`, writable `N:\NEXUS\images\vm-e8a9640c5a.ext4`, host QEMU RSS `174 MB`.
  - **4-boot runtime persistence**: `boot_count` `1 → 2 → 3 → 4` with 4 unique `boot_id`s (`7c01f6bc...`, `5be11b1e...`, `7dc881b3...`, `8292dca1...`); `debugfs` verified `boot.log` (`960 B`) & `boot-history.log` (`944 B`) retained all 4 boots, `current-boot.log` (`240 B`) held Boot #4 only, `system.conf` seeded on Boot #1.
  - **Negative auth checks**: wrong `root` pw → `Login incorrect`; locked `nexus` → `login: bad salt`.
  - **Known note**: QMP `system_powerdown` fell back to `quit` on ARM64 `virt` + BusyBox `init` (dirty journal recovered cleanly on next boot; use in-guest `poweroff` for clean `STOP` log & unmount).
  - **Regressions**: `cargo test --workspace` **`47/47`**, `cargo build --bin nexus` **PASS**, Studio `npm.cmd run build` **PASS** (`8.21s`), Tauri `cargo check` **PASS** (`29.21s`).

## Preserved Verified Runtime State
1. **NEXUS OS 0.2.0 (Foundations, QEMU 11.2.0 / TCG)**: `NEXUS-OS-FOUNDATIONS-01` (`vm-e8a9640c5a`, `vm-e8a9640c5a.ext4`, golden `images/nexus-os/0.2.0/` immutable, **`STOPPED`**).
2. **NEXUS OS 0.1.0 (Genesis, QEMU 11.2.0 / TCG)**: `NEXUS-OS-GENESIS-01` (`vm-e8047fff60`, `vm-e8047fff60.ext4`, golden `images/nexus-os/0.1.0/` hash verified untouched, **`STOPPED`**).
3. **Alpine Linux 3.25.1 (QEMU 11.2.0 / TCG)**: `NEXUS-LINUX-01` (`vm-09822b8065`, `vm-09822b8065.qcow2`, intact, **`STOPPED`**).
4. **Android 15 / API 35 (Emulator 37.3.10 / WHPX)**: `NEXUS_Android_35` (intact, **`STOPPED`**).

## Exact Next Task (Do Not Start Automatically)
- Complete user interactive `root` login verification on `vm-e8a9640c5a` (`nexus-info`, `nexus-health`, `nexus-config`, `passwd nexus`, `su - nexus`, `poweroff`), then await explicit approval for **M5.3 Stage 4 — Studio IPC & UI integration**.
