# Agent Handoff

## Current Milestone
**Milestone 5.3 — NEXUS OS 0.2.0 Foundations** (`IN_PROGRESS` — Stages 0, 1 & 2 complete; **do NOT begin Stage 3 without approval**)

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

## Preserved Verified Runtime State
1. **NEXUS OS 0.1.0 (Genesis, QEMU 11.2.0 / TCG)**: `NEXUS-OS-GENESIS-01` (`vm-e8047fff60`, `vm-e8047fff60.ext4`, golden `images/nexus-os/0.1.0/` untouched, **`STOPPED`**).
2. **Alpine Linux 3.25.1 (QEMU 11.2.0 / TCG)**: `NEXUS-LINUX-01` (`vm-09822b8065`, `vm-09822b8065.qcow2`, intact, **`STOPPED`**).
3. **Android 15 / API 35 (Emulator 37.3.10 / WHPX)**: `NEXUS_Android_35` (intact, **`STOPPED`**).

## Exact Next Task (Do Not Start Automatically)
- Await explicit approval to begin **M5.3 Stage 3 — Incremental Buildroot build (`0.2.0`), side-by-side export to `images/nexus-os/0.2.0/`, separate test VM creation, auth & multi-boot persistence verification**.
