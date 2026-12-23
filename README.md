# NEXUS

Universal Mobile Emulation & Operating System Platform.

NEXUS is a desktop virtualization and mobile OS engineering platform written in Rust, Tauri 2, React 18, TypeScript, and Tailwind CSS, supporting four mobile environments with strict technical honesty:

- **Android** — Genuine Android Emulator / AVD / ADB integration (Google official SDK, API 35 `x86_64`, WHPX).
- **NEXUS OS** — Independently built Buildroot ARM64 Linux mobile operating system (`0.1.0` Genesis, `0.2.0` Foundations, `0.3.0` Atlas with `.nxp` packages, `nexus-svc` services, and `nexus-shell` VirtIO-GPU framebuffer shell).
- **Alpine Linux (ARM64)** — Genuine verified Alpine Linux 3.25.1 ARM64 QEMU `virt` guest (`OpenRC`, `qcow2`).
- **KaiOS Sim** — Built-in feature-phone development simulator (`240×320` / `320×426`, D-pad/softkeys/T9, `manifest.webapp` validator). **NOT** genuine KaiOS/Gecko execution.
- **iOS Sim** — Built-in Windows responsive UI & navigation simulator (`iPhone SE` / `15` / `15 Pro Max` / `iPad mini`, safe-area guides, sandboxed web preview). **NOT** genuine iOS execution (Apple hardware/licensing).

## Platform Status — Complete (`v1.0.0-nexus`)

All roadmap milestones **M1 through M7** are implemented and verified:

| Milestone | Scope | Status |
|---|---|---|
| **M1** | Core Rust workspace, storage/subst, hardware/WHPX detection, SQLite, CLI | `TESTED` |
| **M2** | QEMU 11.2.0 ARM64 `virt` engine, Alpine 3.25.1 boot, QCOW2 `qemu-img`, serial | `TESTED` |
| **M3** | NEXUS Studio Tauri 2 + React desktop app (tag `m3-verified`) | `TESTED` |
| **M4** | Android 15 (API 35) Emulator + WHPX + ADB + APK lifecycle + tree RSS | `TESTED` |
| **M5.1** | Buildroot `BR2_EXTERNAL` architecture audit & approval | `TESTED` |
| **M5.2** | NEXUS OS `0.1.0` (Genesis) build, export, 4-boot persistence | `TESTED` |
| **M5.3** | NEXUS OS `0.2.0` (Foundations) auth, logging, core services, Studio IPC/UI (tag `m5.3-verified`) | `TESTED` |
| **M5.4** | NEXUS OS `0.3.0` (Atlas) `.nxp` package manager (`nexus-pkg`), `nexus-svc` service manager, `heartbeat` daemon | `TESTED` |
| **M5.5** | `nexus-shell` ARM64 VirtIO-GPU framebuffer mobile shell (`18 KB`, zero deps) + QEMU `gtk`/`sdl` display wiring | `TESTED` |
| **M6** | Honest built-in KaiOS Development Simulator & iOS UI Simulator | `TESTED` |
| **M7** | Windows CNG SHA-256 (~320× faster), QMP pause/resume/restart, honest `shutdown_graceful`, QCOW2 & raw-copy snapshots, VM bundle export/import, editable `nexus.local.toml` settings, interactive serial console dispatch, release CLI binary | `TESTED` |

## Preserved Runtime Environments

- **NEXUS OS 0.3.0 (Atlas)**: `NEXUS-OS-ATLAS-01` (`vm-c72f79a4f0`, `512 MB`, `2 vCPU`, `ext4` writable copy, `boot_count` 1→2 verified, `heartbeat` running).
- **NEXUS OS 0.2.0 (Foundations)**: `NEXUS-OS-FOUNDATIONS-01` (`vm-e8a9640c5a`, 5 boots + clean `poweroff` `STOP` + clean `e2fsck -fn`).
- **NEXUS OS 0.1.0 (Genesis)**: `NEXUS-OS-GENESIS-01` (`vm-e8047fff60`, 4 boots + persistence verified).
- **Alpine Linux 3.25.1**: `NEXUS-LINUX-01` (`vm-09822b8065`, `qcow2 4.00 GB / 0.19 MB`).
- **Android 15 (API 35)**: `NEXUS_Android_35` (`pixel_6`, `google_apis;x86_64`, WHPX).

## Quickstart & Binaries

```powershell
# Release CLI binary
.\target\release\nexus.exe system info
.\target\release\nexus.exe doctor
.\target\release\nexus.exe os list
.\target\release\nexus.exe os nexus-os --verify
.\target\release\nexus.exe android doctor
.\target\release\nexus.exe vm list

# Launch NEXUS Studio desktop app (debug build)
.\apps\studio\src-tauri\target\debug\nexus-studio-tauri.exe
```

See [docs/COMPONENT_STATUS.md](docs/COMPONENT_STATUS.md), [docs/ROADMAP.md](docs/ROADMAP.md), [docs/KNOWN_ISSUES.md](docs/KNOWN_ISSUES.md), and [docs/AGENT_HANDOFF.md](docs/AGENT_HANDOFF.md) for full details.
