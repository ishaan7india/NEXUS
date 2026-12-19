# NEXUS Architecture

## High-Level Separation

NEXUS is structured into three independent, loosely coupled systems:

1. **NEXUS Studio (`apps/studio`)** — Desktop UI built with Tauri 2, React, TypeScript, and Tailwind CSS. Calls `nexus-core` over Tauri IPC (scheduled for Milestone 3). Contains zero virtualization logic.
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

## Security & Safety Boundaries

- No shell string interpolation (`Command::new` with explicit argument arrays only).
- Path traversal protection in `nexus-storage::safe_join` and `validate_segment`.
- `nexus-storage::StorageManager::safe_delete_vm_dir` requires explicit confirmation and refuses deleting managed root directories or paths outside `virtual-machines/`.
- SQLite metadata deletion preserves disk storage by default unless `--delete-storage` is explicitly passed.
- Honest execution modes distinguish genuine virtualization (`native_virtualization`, `official_emulator`) from simulators (`development_simulator`, `ui_simulator`).
