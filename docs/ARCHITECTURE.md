# NEXUS Architecture

## High-Level Separation

NEXUS is structured into three independent, loosely coupled systems:

1. **NEXUS Studio (`apps/studio`)** — Desktop UI built with Tauri 2 (`2.13.1`), React 18, TypeScript, and Tailwind CSS. Calls `nexus-core` over 19 typed Tauri IPC commands (`apps/studio/src-tauri/src/commands.rs`) wrapped in `spawn_blocking` so long operations never freeze the UI. Contains zero virtualization logic and zero mock metrics.
2. **NEXUS Core (`crates/*`)** — Systems backend in Rust (Tokio, Serde, SQLite via `rusqlite`, `sysinfo`, safe process execution). Owns hardware detection, storage safety, VM lifecycle, device persistence, and OS discovery.
3. **NEXUS OS (`operating-systems/nexus-os`)** — Independent ARM64 Linux-based mobile OS (Milestone 5). Runs inside QEMU as a guest, decoupled from both Studio and Core.

## Crate Dependency Graph

```text
nexus-cli
  └── nexus-core
        ├── nexus-api
        ├── nexus-storage      ──► nexus-api
        ├── nexus-hardware     ──► nexus-api
        ├── nexus-vm           ──► nexus-api
        ├── nexus-device       ──► nexus-api
        └── nexus-os-manager   ──► nexus-api
```

All leaf crates depend only on `nexus-api`, keeping compilation modular and preventing circular dependencies.

## Virtualization Backend Abstraction

`nexus-vm::VirtualizationBackend` defines the common async interface implemented by QEMU and (in Milestone 4) the official Android Emulator backend:

- `detect_capabilities()`
- `create_vm()` / `configure_vm()` / `delete_vm()`
- `start_vm()` / `stop_vm()` / `pause_vm()` / `resume_vm()`
- `get_vm_status()` / `get_vm_metrics()`
- `create_snapshot()` / `restore_snapshot()`

### Milestone 2 QEMU Engine (`crates/nexus-vm`)

- `discovery.rs` — Multi-source QEMU & `qemu-img` discovery (`binary_dir` / explicit overrides / `PATH` / standard Windows folders) probing `--version`, `-accel help`, `-machine help`, `-cpu help`, and `-display help`.
- `config.rs` — Strict lifecycle states (`CREATED`, `STARTING`, `RUNNING`, `BOOTED`, `PAUSED`, `STOPPING`, `STOPPED`, `FAILED`) with validated transitions and `assess_vm_memory()` host RAM safeguards (default 512 MB, max 1024 MB, 2 vCPU). `BOOTED` is only set when genuine guest serial output matches boot markers.
- `disk.rs` — Safe `qemu-img` wrapper (`create`, `info --output=json`, non-shrinking `resize`, `convert`).
- `args.rs` — Argument-array QEMU command builder (no shell concatenation) with `effective_acceleration()` enforcing TCG for ARM64 guests on x86_64 Windows hosts (WHPX is x86_64-only).
- `console.rs` — Serial log tailing, export, confirmed-only clear, and boot evidence detection (`Welcome to Alpine`, `localhost login:`, etc.).
- `process.rs` — Detached child-process supervision (`runtime.json` persisted per VM), live OS PID liveness checks, host-side process CPU/RSS metrics (`sysinfo`), and graceful QMP TCP shutdown (`system_powerdown` → `quit` → forced kill fallback).

### Persistence (SQLite Migrations v2, v3 & v4)

`crates/nexus-device/src/vms.rs` adds migration version `2` (`vms` table), idempotent migration version `3` (`iso_path` column for read-only `virtio-blk` offline boot media), and idempotent migration version `4` (`runtime_type TEXT NOT NULL DEFAULT 'qemu'`) to `virtual-machines/nexus.db` while preserving existing `devices` and `vms` records. Android AVDs remain authoritative in `~/.android/avd` rather than being duplicated in SQLite.

### Android Integration Layer (`crates/nexus-os-manager/src/android/`)

- `sdk.rs` — Official Android SDK & JDK discovery (`ANDROID_HOME`, `ANDROID_SDK_ROOT`, `%LOCALAPPDATA%\Android\Sdk`, `C:\Android\Sdk`, `N:\NEXUS\sdk\android`, `PATH`), `source.properties` version parsing, `system-images/` scanning, and `AndroidDoctorReport` with WHPX readiness.
- `avd.rs` — AVD discovery & `config.ini` parsing/updating, validated `avdmanager` creation (prevents overwrite) and confirmed-only deletion.
- `emulator.rs` — Detached Android Emulator launch (`-avd`, `-memory`, `-gpu auto`, `-no-boot-anim`), duplicate launch prevention, PID tracking, `sys.boot_completed` boot verification, `adb emu kill` graceful shutdown with forced fallback, and host-only process metrics.
- `adb.rs` — Typed, validated ADB wrapper (`devices -l`, `getprop`, `wm size/density`, `dumpsys battery`, `pm list packages`, `install -r`, `uninstall`, `monkey` launch, `am force-stop`, filtered/clear `logcat`, `push`/`pull`, `ls /sdcard`). Zero arbitrary unrestricted shell execution.
- **Cross-runtime safeguard**: `nexus-core` prevents starting QEMU VMs and Android Emulators simultaneously by default on 16 GB RAM hosts (`--force-memory` overrides).

### Serial Log Behavior

QEMU `-serial file:<path>` writes directly to `logs/<vm-id>-serial.log` and truncates on each fresh VM start, preventing stale boot markers from a prior run from falsely triggering `BOOTED` on restart. `nexus vm console` provides a read-only live stream; interactive UART stdin injection is planned for a later enhancement.

## Security & Safety Boundaries

- No shell string interpolation (`Command::new` with explicit argument arrays only).
- Path traversal protection in `nexus-storage::safe_join` and `validate_segment`.
- `nexus-storage::StorageManager::safe_delete_vm_dir` requires explicit confirmation and refuses deleting managed root directories or paths outside `virtual-machines/`.
- SQLite metadata deletion preserves disk storage by default unless `--delete-storage` is explicitly passed.
- Honest execution modes distinguish genuine virtualization (`native_virtualization`, `official_emulator`) from simulators (`development_simulator`, `ui_simulator`).
