# NEXUS

Universal Mobile Emulation & Operating System Platform.

NEXUS is a modular desktop platform designed to create, configure, boot, debug, and manage virtual mobile devices across four environments:

- **Android** — Genuine Android Emulator / AVD / ADB integration (Milestone 4).
- **NEXUS OS** — Independent ARM64 Linux-based mobile operating system (Milestone 5).
- **KaiOS** — Feature-phone development simulator / runtime integration (Milestone 6).
- **iOS Simulator** — Windows UI & navigation simulator only; **not** genuine iOS execution (Milestone 6).

## Current Milestone

**Milestone 5.2 — Minimal Bootable NEXUS OS** (`TESTED` — complete: genuine original ARM64 Linux `6.18.7-nexus` built via Buildroot `2026.02.3`, exported & SHA-256 verified, discovered via `manifest.json`, booted 4 times under QEMU `11.2.0` / TCG, interactive `nexus-info` executed, persistent writable `ext4` verified, clean `poweroff` & `e2fsck -fn` passed)

Previous verified checkpoints: Git tag **`m3-verified`** (`2fcbc9b`), M4 complete (`4391ed0`), M5.2 `BR2_EXTERNAL` checkpoint (`9110dc0`).
- **NEXUS OS Guest (QEMU 11.2.0 / TCG)**: **NEXUS OS 0.1.0 (Genesis, `aarch64`, `Linux 6.18.7-nexus`, glibc, BusyBox init)** — `NEXUS-OS-GENESIS-01` (`vm-e8047fff60`, `512 MB`, `2 vCPU`, `256 MB` writable `ext4` `NEXUS_ROOT`).
- **Alpine Linux Guest (QEMU 11.2.0 / TCG)**: **Alpine Linux 3.25.1 (`aarch64`, `Linux 7.3.9-0-virt`, `OpenRC 0.64.3`)** — `NEXUS-LINUX-01` (`vm-09822b8065`, `512 MB`, `2 vCPU`, `4 GB QCOW2`).
- **Android Guest (Emulator 37.3.10 / WHPX)**: **Android 15 (API 35, `google_apis;x86_64`)** — `NEXUS_Android_35` (`pixel_6`, `1080x2400 @ 420dpi`, `2048 MB` configured, `6 GB` data).

Launch the desktop app:
```powershell
.\apps\studio\src-tauri\target\debug\nexus-studio-tauri.exe
```

## Repository Layout

- `apps/studio/` — Tauri 2 + React + TypeScript + Tailwind CSS desktop application (IPC wired in Milestone 3).
- `crates/nexus-api/` — Shared domain types, enums, and report DTOs.
- `crates/nexus-storage/` — Storage root validation, Windows `subst` mapping resolution, disk space checks, safe deletion guards.
- `crates/nexus-hardware/` — Host hardware, GPU, RAM budget, Windows Hyper-V/VBS/WHPX capability detection, and honest per-OS sensor matrix.
- `crates/nexus-vm/` — `VirtualizationBackend` trait, QEMU discovery, safe argument builder, and initial `QemuBackend`.
- `crates/nexus-device/` — SQLite-backed device metadata & activity log repository (`rusqlite` bundled).
- `crates/nexus-os-manager/` — Android SDK discovery and honest OS environment registry.
- `crates/nexus-core/` — Core orchestrator tying config, storage, hardware, QEMU, devices, and OS discovery together.
- `crates/nexus-cli/` — Executable `nexus` CLI.
- `operating-systems/` — Platform-specific modules (`android`, `kaios`, `ios-simulator`, `nexus-os`).
- `shared/` — Cross-language schemas and protocols.
- `configurations/` — Default TOML configuration (`nexus.default.toml`).
- `docs/` — Architecture, decisions, component status, known issues, and multi-agent handoff.

## Quickstart (CLI)

```powershell
cargo test --workspace
cargo run --bin nexus -- system info
cargo run --bin nexus -- doctor
cargo run --bin nexus -- os list
cargo run --bin nexus -- device create --name "Lab ARM64" --os nexus-os
cargo run --bin nexus -- device list
```

## Multi-Agent Onboarding

Before making changes, read in order:
1. `README.md`
2. `docs/ARCHITECTURE.md`
3. `docs/COMPONENT_STATUS.md`
4. `docs/AGENT_HANDOFF.md`

See `docs/KNOWN_ISSUES.md` for host-specific constraints (including `N:\` `subst` mapping and low free host RAM).
