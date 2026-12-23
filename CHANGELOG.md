# Changelog

All notable changes to the **NEXUS** platform are documented here.

## [1.1.0] — 2026-12-23 (`v1.1.0-nexus`)

### Added
- **Genuine ARM64 QMP Graceful Shutdown (`NEXUS OS 0.4.0` Beacon)**:
  - Enabled `CONFIG_GPIO_PL061=y`, `CONFIG_KEYBOARD_GPIO=y`, and `CONFIG_KEYBOARD_GPIO_POLLED=y` in Linux `6.18.7-nexus`.
  - Added zero-dependency C daemon `nexus-powerd` (`S10nexus-powerd`) listening for PL061 GPIO `KEY_POWER` (116) on `/dev/input/event*` and executing `/sbin/poweroff` cleanly.
  - Increased QMP `system_powerdown` graceful timeout from `10s` to `25s`.
  - Verified end-to-end on `NEXUS-OS-BEACON-01` (`vm-d19af0ac10`): `"graceful": true`, `"shutdown_kind": "graceful"`, `STOP` written to `/var/lib/nexus/log/boot-history.log`, and `e2fsck -fn` 100% clean.
- **VM Lifecycle Classification & Crash Recovery**:
  - Added `ShutdownKind` enum (`graceful`, `forced`, `crashed`, `host_terminated`) persisted in `runtime.json`.
  - Atomic `runtime.json` writes (`.tmp` + rename) prevent truncated state on host/app crash.
  - Corrupt `runtime.json` recovery logs a warning and preserves VM metadata and virtual disk.
- **Guest Networking & Loopback Port Forwarding**:
  - Added `PortForwardRule` (`tcp`/`udp`, `host_port >= 1024`, bound strictly to `127.0.0.1`).
  - Added `guest_ip` extraction strictly from the latest guest `udhcpc` lease (never conflates host internet with guest connectivity).
- **First-Run Setup Wizard (`SetupWizardPage.tsx`)**:
  - Probes host RAM, storage/write permissions, QEMU, WHPX, Android SDK/JDK, NEXUS OS releases, and WSL2 with actionable remediation commands.
  - Never auto-downloads large dependencies silently.
  - Reachable anytime via **Settings → Setup Diagnostics**.
- **Installed Desktop Portability**:
  - Upgraded `discover_workspace_root()` to support installed Windows executables (`NEXUS_ROOT` → ancestor search → `%LOCALAPPDATA%\NEXUS\workspace.txt` → `N:\NEXUS` → `%LOCALAPPDATA%\NEXUS\workspace`).
- **Windows Desktop Packaging (`tauri.conf.json` v1.1.0)**:
  - Enabled Tauri 2 bundling (`nsis`, `msi`) with `currentUser` install mode, publisher metadata, Start Menu/Desktop shortcuts, and user-data preservation across upgrade/uninstall.
- **Frontend Contract Tests**:
  - Added `apps/studio/tests/contracts.mjs` verifying IPC contract coverage, simulator honesty labels, first-run guarantees, and lifecycle/network fields.

### Fixed
- Tightened Tauri CSP to `frame-src 'self' http://localhost:* http://127.0.0.1:*` for safe local dev previews.
- Updated `nexus-studio-tauri` and `nexus-studio` package versions to `1.1.0`.

## [1.0.0] — 2026-12-23 (`v1.0.0-nexus`)
- Completed M1–M7: Rust core workspace, QEMU ARM64 Alpine 3.25.1, NEXUS Studio Tauri 2 + React, Android 15 API 35 WHPX/ADB/APK, NEXUS OS `0.1.0` (Genesis), `0.2.0` (Foundations), `0.3.0` (Atlas: `nexus-pkg`, `nexus-svc`, `nexus-shell`), honest KaiOS & iOS simulators, Windows CNG SHA-256, QMP pause/resume/restart, QCOW2 & raw-copy snapshots, VM bundle export/import, editable `nexus.local.toml` settings, and release CLI binary.
