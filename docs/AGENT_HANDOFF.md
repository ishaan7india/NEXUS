# Agent Handoff

## Current Milestone
**Milestone 2 — First Bootable Virtual Device** (`IN_PROGRESS` — engine implemented & tested; live guest boot **BLOCKED** pending user approval to install QEMU and download Alpine Linux ARM64 netboot image)

## Completed Work (Milestone 2 Engine)
- Modularized `crates/nexus-vm` into `config.rs`, `discovery.rs`, `disk.rs`, `args.rs`, `console.rs`, `process.rs`, and `lib.rs` (preserving `VirtualizationBackend` compatibility).
- Implemented `QemuDiscovery::discover_with_overrides` probing `--version`, `-accel help`, `-machine help`, `-cpu help`, and `-display help` for both `qemu-system-aarch64` and `qemu-img`.
- Fixed ARM64 acceleration bug: `effective_acceleration()` enforces `tcg` for ARM64 guests on x86_64 Windows hosts with an explicit note (WHPX is x86_64-only).
- Implemented `assess_vm_memory()` safeguards tuned for 16 GB hosts (default 512 MB RAM, max 1024 MB, 2 vCPU, overhead estimation `max(128, ram/4)`).
- Implemented `QemuImgManager` wrapping `qemu-img` safely (`create`, `info --output=json`, non-shrinking `resize`, `convert`).
- Implemented detached child-process supervision (`runtime.json`), live PID liveness & host-only process metrics (`sysinfo`), QMP TCP graceful shutdown (`system_powerdown` → `quit` → forced kill fallback), and strict serial boot marker detection (`BOOTED` only when real guest output matches).
- Added SQLite migration v2 (`vms` table) in `crates/nexus-device/src/vms.rs`, preserving existing v1 `devices` records.
- Added `NexusCore` VM orchestration in `crates/nexus-core/src/vm_ops.rs` and updated `doctor()` with `virt.qemu_img`.
- Added `nexus vm list|create|start|stop|status|inspect|logs|console|delete` in `crates/nexus-cli/src/vm_cmd.rs`.
- Added `scripts/fetch-alpine-arm64.ps1` (official `dl-cdn.alpinelinux.org` netboot + SHA-256 verification; NOT auto-executed).
- Added conditional real-QEMU integration test in `crates/nexus-vm/tests/qemu_integration.rs`.

## Tests & Verification Executed
- `cargo test --workspace` (`CARGO_BUILD_JOBS=2`): **30 unit tests + 1 conditional integration test passed, 0 failed, 0 warnings** (`nexus-core`: 2, `nexus-device`: 3, `nexus-hardware`: 4, `nexus-os-manager`: 1, `nexus-storage`: 5, `nexus-vm`: 15 + 1 integration test which printed `SKIP: qemu-img not installed`).
- `cargo build --bin nexus`: succeeded (`target/debug/nexus.exe`).
- CLI smoke tests verified:
  - `nexus doctor` (`WARN`: 3 pass, 3 warn, 0 fail — honestly reports `virt.qemu` & `virt.qemu_img` missing and `host.memory` low at 1250 MB free).
  - `nexus vm create/list/status/inspect/logs/start/delete` (default 512 MB/2 vCPU/`virt`/`tcg`, honest memory check, `vm start` exit code 1 when QEMU missing, `vm delete` refused without `--yes`, succeeded with `--yes`).
  - M1 regression checks: `nexus os list`, `nexus device list` pass.

## Blocker / Exact Next Task
1. Obtain user approval to run:
   - `winget install SoftwareFreedomConservancy.QEMU` (v11.2.0 available)
   - `N:\NEXUS\scripts\fetch-alpine-arm64.ps1` (official Alpine Linux ARM64 netboot tarball + SHA-256 check)
2. Free enough host RAM (close unused apps so >=1 GB is free for a 512 MB ARM64 VM + overhead).
3. Run:
   - `.\target\debug\nexus.exe doctor` (verify `virt.qemu` and `virt.qemu_img` report `PASS`)
   - `cargo test -p nexus-vm --test qemu_integration -- --nocapture` (verify real `qemu-img` create/info/resize)
   - `nexus vm create --name "NEXUS ARM64" --arch arm64 --ram-mb 512 --vcpus 2 --create-disk --kernel "N:\NEXUS\images\alpine-arm64\boot\vmlinuz-virt" --initrd "N:\NEXUS\images\alpine-arm64\boot\initramfs-virt" --cmdline "console=ttyAMA0 earlycon=pl011,0x9000000 ip=dhcp modules=loop,squashfs,sd-mod,usb-storage"`
   - `nexus vm start <vm-id>`, wait for TCG boot, inspect `nexus vm status <vm-id>` (`BOOTED`) and `nexus vm logs <vm-id>`, then `nexus vm stop <vm-id>`.
4. Update docs to mark Milestone 2 `TESTED` once real guest boot log evidence is captured.
