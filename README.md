# NEXUS

Universal Mobile Emulation & Operating System Platform.

NEXUS is a modular desktop platform designed to create, configure, boot, debug, and manage virtual mobile devices across four environments:

- **Android** — Genuine Android Emulator / AVD / ADB integration (Milestone 4).
- **NEXUS OS** — Independent ARM64 Linux-based mobile operating system (Milestone 5).
- **KaiOS** — Feature-phone development simulator / runtime integration (Milestone 6).
- **iOS Simulator** — Windows UI & navigation simulator only; **not** genuine iOS execution (Milestone 6).

## Current Milestone

**Milestone 5.3 — NEXUS OS 0.2.0 (Foundations)** (`TESTED` — Complete! Stages 0–4 verified: persistent logging, `standard` SHA-512 auth, non-root `nexus` user, core services, 5-boot persistence + clean `poweroff` `STOP` event, and full Studio IPC/UI integration)

Previous verified checkpoints: Git tag **`m3-verified`** (`2fcbc9b`), M4 (`4391ed0`), M5.2 (`9110dc0`, `887813b`), M5.3 S1 (`b8c3d33`), M5.3 S2 (`6c72ad9`), M5.3 S3 (`8d2143f`, `e6120ed`).
- **NEXUS OS 0.2.0 (Foundations, standard profile, QEMU 11.2.0 / TCG)**: `NEXUS-OS-FOUNDATIONS-01` (`vm-e8a9640c5a`, `aarch64`, `Linux 6.18.7-nexus`, `sha-crypt-shadow` root auth, locked `nexus` user, SSH disabled, persistent `/var/lib/nexus/log/`, `512 MB`, `2 vCPU`, `256 MB` writable `ext4`).
- **NEXUS OS 0.1.0 (Genesis, QEMU 11.2.0 / TCG)**: **NEXUS OS 0.1.0 (`aarch64`, `Linux 6.18.7-nexus`)** — `NEXUS-OS-GENESIS-01` (`vm-e8047fff60`, preserved untouched).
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
- `crates/nexus-os-manager/` — Android SDK discovery, NEXUS OS manifest discovery/validation (`invalid_releases` reporting, FIPS 180-4 SHA-256), and honest OS environment registry.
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
