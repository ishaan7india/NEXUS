# NEXUS

Universal Mobile Emulation & Operating System Platform (`v1.1.0-nexus`).

NEXUS is a Windows desktop virtualization and mobile OS engineering platform (Rust, Tauri 2, React 18, TypeScript, Tailwind CSS) supporting:

- **Android** — Genuine Android 15 (API 35, `x86_64`) via Google official Android SDK, Emulator 37.3.10, WHPX, ADB, and APK management.
- **NEXUS OS** — Independently built Buildroot ARM64 Linux mobile operating system:
  - `0.1.0` (Genesis): minimal bootable ARM64 Linux
  - `0.2.0` (Foundations): persistent `/var/lib/nexus/log/`, `$6$` root auth, non-root `nexus`, `nexus-config`, `nexus-health`, `nexus-info`
  - `0.3.0` (Atlas): `.nxp` package manager (`nexus-pkg`), `nexus-svc` service manager, `heartbeat` daemon, `nexus-shell` VirtIO-GPU framebuffer mobile shell
  - `0.4.0` (Beacon): PL061 GPIO `KEY_POWER` + `nexus-powerd` enabling **genuine QMP `system_powerdown` graceful shutdown** + clean `ext4` unmount
- **Alpine Linux (ARM64)** — Genuine verified Alpine Linux 3.25.1 ARM64 QEMU `virt` guest.
- **KaiOS Sim** — Honest built-in feature-phone development simulator (`manifest.webapp` validator). **NOT** genuine KaiOS/Gecko execution.
- **iOS Sim** — Honest built-in Windows responsive UI/navigation simulator. **NOT** genuine iOS execution (Apple hardware/licensing).

## Install & Run

- **Windows Installers (`v1.1.0`):**
  - NSIS (`currentUser`, no admin required): `apps/studio/src-tauri/target/release/bundle/nsis/NEXUS Studio_1.1.0_x64-setup.exe` (`3.58 MiB`)
  - WiX MSI: `apps/studio/src-tauri/target/release/bundle/msi/NEXUS Studio_1.1.0_x64_en-US.msi` (`5.22 MiB`)
- **Release CLI:** `.\target\release\nexus.exe`

See [CHANGELOG.md](CHANGELOG.md), [docs/INSTALL_GUIDE.md](docs/INSTALL_GUIDE.md), [docs/RELEASE_NOTES_v1.1.0.md](docs/RELEASE_NOTES_v1.1.0.md), [docs/COMPONENT_STATUS.md](docs/COMPONENT_STATUS.md), [docs/ROADMAP.md](docs/ROADMAP.md), [docs/KNOWN_ISSUES.md](docs/KNOWN_ISSUES.md), and [docs/AGENT_HANDOFF.md](docs/AGENT_HANDOFF.md).
