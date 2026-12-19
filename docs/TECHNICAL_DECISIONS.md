# Technical Decisions

## TD-001: Keep `apps/studio/src-tauri` Excluded From Root Cargo Workspace in M1
- **Context**: Host has 16 GB RAM (~2.3 GB free during inspection). Compiling Tauri 2 / WebView2 bindings on every `cargo test` slows iteration and spikes memory usage.
- **Decision**: Exclude `apps/studio/src-tauri` in root `Cargo.toml` until Milestone 3 IPC wiring begins.
- **Consequence**: Headless core/CLI builds and tests remain fast and lightweight.

## TD-002: Bundled SQLite via `rusqlite`
- **Context**: Windows hosts do not ship a system `sqlite3.dll`.
- **Decision**: Use `rusqlite` with `features = ["bundled"]`.
- **Consequence**: Zero external runtime dependency for device persistence; slightly longer initial compile.

## TD-003: Interpret Masked VT-x Flags Correctly Under Active Hyper-V/VBS
- **Context**: On Windows 11 with VBS/Hyper-V active, `Win32_Processor.VirtualizationFirmwareEnabled` reports `False` even when hardware virtualization is enabled and `HypervisorPlatform` is active.
- **Decision**: Combine `Win32_ComputerSystem.HypervisorPresent`, `WinHvPlatform.dll`, `Win32_DeviceGuard`, and `Win32_OptionalFeature` (`HypervisorPlatform`) rather than relying solely on `VirtualizationFirmwareEnabled`.

## TD-004: Honest Execution Modes & Zero Mock Metrics
- **Context**: Apple licensing restricts genuine iOS execution on Windows; KaiOS runtime availability varies; Studio backend IPC lands in M3.
- **Decision**: Explicitly model `ExecutionMode` (`native_virtualization`, `official_emulator`, `development_simulator`, `ui_simulator`) and `genuine_os_execution: bool`. Do not render fake telemetry in Studio.

## TD-005: Use `npm.cmd` Instead of `npm.ps1` on Windows
- **Context**: PowerShell ExecutionPolicy blocks `npm.ps1` on the development machine.
- **Decision**: Invoke `npm.cmd` in scripts, Tauri config, and docs rather than asking to weaken system ExecutionPolicy.

## TD-006: Safe Process Execution & Storage Guards
- **Context**: Virtualization platforms handle paths, IDs, and disk deletions.
- **Decision**: Always use explicit argument arrays (`std::process::Command::args`), validate path segments against traversal, resolve `subst` mappings before checking disk space, and require explicit confirmation (`--yes`) plus opt-in (`--delete-storage`) before deleting VM directories.
