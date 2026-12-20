# Agent Handoff

## Current Milestone
**Milestone 2 — First Bootable Virtual Device** (`TESTED` / Complete)

## Verified Environment & Artifacts
- **QEMU**: `11.2.0 (v11.2.0-12142-g6a538989ad)` installed at `C:\Program Files\qemu\` via `winget install --id SoftwareFreedomConservancy.QEMU --exact`. Both `qemu-system-aarch64.exe` and `qemu-img.exe` verified.
- **Alpine Linux**: `3.25.1` (`v3.25`, `aarch64`, released `2026-12-15`) official `alpine-virt-3.25.1-aarch64.iso` (`106,985,472` bytes) downloaded via `scripts/fetch-alpine-arm64.ps1` (`curl.exe`), **SHA-256 verified**: `cf1d3e11b10a910f56c09f5c72209f895ad568cc1bf05518958c3d1675bd4ebd`.
  - Extracted boot files under `N:\NEXUS\images\alpine-arm64\boot\`: `vmlinuz-virt` (`11,076,096 B`), `initramfs-virt` (`10,143,547 B`), `modloop-virt` (`17,428,480 B`). Original verified ISO preserved.
- **Provisioned VM (preserved, not deleted)**: `vm-09822b8065` (`NEXUS-LINUX-01`)
  - Arch/Machine/CPU: `arm64` / `virt` / `cortex-a57`
  - Resources: `2 vCPU`, `512 MB RAM`, `4 GB` QCOW2 (`N:\NEXUS\images\vm-09822b8065.qcow2`, `corrupt: false`, `192 KiB` actual), `tcg` accel, user-mode networking, PL011 serial (`console=ttyAMA0 earlycon=pl011,0x9000000`).
  - Read-only boot media (`--iso`): `N:\NEXUS\images\alpine-arm64\alpine-virt-3.25.1-aarch64.iso`.

## Verified Boot & Lifecycle Evidence
- **Boot #1**: Spawned QEMU `PID 18536` (`RUNNING`), mounted `vdb` (`102 MiB` ISO), installed 28 Alpine packages (`14.2 MiB`), started `OpenRC 0.64.3` on `Linux 7.3.9-0-virt (aarch64)`, verified `modloop`, ran `firstboot`, reached `Welcome to Alpine Linux 3.25`, host process RSS `322 MB`. Stopped gracefully via QMP (`VM stopped (graceful (QMP)).`).
- **Boot #2 (restart verification)**: Spawned QEMU `PID 34280` (`RUNNING` through 75s), flipped to **`BOOTED` at 80s** with `Boot Proof: Welcome to Alpine Linux 3.25`. Serial log tail confirmed:
  - `Welcome to Alpine Linux 3.25`
  - `Kernel 7.3.9-0-virt on aarch64 (/dev/ttyAMA0)`
  - `localhost login:`
  - Stopped gracefully via QMP (`VM stopped (graceful (QMP)).`).
- **Disk integrity after both boots**: `qemu-img info` confirmed `format: qcow2`, `virtual size: 4 GiB`, `disk size: 192 KiB`, `corrupt: false`.

## Code Changes Made After `431d2cd`
- Updated `scripts/fetch-alpine-arm64.ps1` to Alpine `3.25.1` (`v3.25`) `alpine-virt` ISO using fast streaming `curl.exe` + SHA-256 check + Windows `tar` extraction (refuses overwriting existing ISO).
- Added read-only `iso_path` support across `nexus-vm` (`config.rs`, `args.rs`), `nexus-device` (`vms.rs` idempotent SQLite migration v3), `nexus-core` (`vm_ops.rs`), and `nexus-cli` (`vm_cmd.rs` `--iso`).
- Tightened `default_boot_markers()` in `crates/nexus-vm/src/config.rs` to genuine OS init/login banners (`Welcome to Alpine`, `localhost login:`, ` login:`) so recovery shells never trigger false `BOOTED`.
- Fixed duplicate issue numbering in `docs/KNOWN_ISSUES.md`.

## Tests & Build Results
- `cargo test --workspace` (`CARGO_BUILD_JOBS=2`): **31 passed, 0 failed, 0 warnings** (`nexus-core`: 2, `nexus-device`: 3, `nexus-hardware`: 4, `nexus-os-manager`: 1, `nexus-storage`: 5, `nexus-vm`: 15 unit + 1 real `qemu-img` integration test).
- `cargo test -p nexus-vm --test qemu_integration -- --nocapture`: **1 passed** (real `qemu-img` 1G create → info → 2G resize → info in 1.76s).
- `cargo build --bin nexus`: **PASS**.
- CLI regression suite: `nexus doctor` (`WARN`: 5 pass, 1 warn for low host RAM, 0 fail), `nexus os list` (`nexus-os` shows `ready`), `nexus device list`, `nexus vm list`, `nexus vm inspect`, `nexus vm logs`, and `nexus vm console` stream sample all passed.

## Exact Recommended Next Task (Milestone 3 — NEXUS Studio IPC)
1. Add `apps/studio/src-tauri` to the root Cargo build (or build inside `apps/studio/src-tauri` linking `nexus-core` as path dep) with `CARGO_BUILD_JOBS=2`.
2. Expose Tauri 2 IPC commands backed by real `nexus-core` calls (`system_info`, `doctor`, `os_list`, `vm_list`, `vm_create`, `vm_start`, `vm_stop`, `vm_status`, `vm_inspect`, `vm_logs`, `device_*`).
3. Wire Dashboard, Virtual Devices, Create Device, Storage Manager, and Settings screens in `apps/studio` to live backend telemetry (zero fabricated metrics).
4. Optional M2 polish: add interactive serial UART stdin injection (TCP chardev) for typing commands directly into `localhost login:`.
