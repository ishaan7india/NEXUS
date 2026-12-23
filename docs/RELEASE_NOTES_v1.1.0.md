# NEXUS v1.1.0 — Production Hardening

**Release Tag:** `v1.1.0-nexus` (commit `0e6c769`)
**Platform:** Windows 11 (x86_64)
**Validation Status:** Independently validated (`36967d5`); see [VALIDATION_v1.1.1.md](docs/VALIDATION_v1.1.1.md).

## Overview

NEXUS v1.1.0 hardens the platform from a working engineering release (`v1.0.0-nexus`) into a reliable, installable desktop virtualization and mobile OS development platform. Key additions include genuine ARM64 QMP graceful shutdown via `NEXUS OS 0.4.0 (Beacon)`, crash-safe atomic runtime tracking, loopback-only networking bounds, a read-only First-Run Setup Wizard, portable installed-app workspace discovery, and Windows NSIS/MSI packaging.

## Major Features

- **First-Run Setup Wizard (`SetupWizardPage.tsx`):** Probes host RAM, workspace storage/write permissions, QEMU & `qemu-img`, Windows Hypervisor Platform (WHPX), Android SDK/OpenJDK 17, exported NEXUS OS releases, and WSL2 with actionable remediation commands. Never downloads large dependencies automatically. Re-runnable anytime via **Settings → Setup Diagnostics**.
- **Portable Installed-App Workspace Discovery:** `discover_workspace_root()` resolves workspaces safely outside `Program Files` in strict order: `NEXUS_ROOT` → repository ancestor containing `configurations/nexus.default.toml` → `%LOCALAPPDATA%\NEXUS\workspace.txt` → `N:\NEXUS` → `%LOCALAPPDATA%\NEXUS\workspace`.
- **Frontend Contract Tests:** Added `apps/studio/tests/contracts.mjs` covering IPC contracts, honest simulator labeling, first-run guarantees, and lifecycle/network fields.
- **NEXUS Studio v1.1.0 (`50` Tauri IPC commands):** Full desktop console covering Dashboard, My Devices, Create Device, OS Library, Device Details, Console, Android, Settings, Setup Wizard, and simulators.

## NEXUS OS 0.4.0 (Beacon)

- Enabled `CONFIG_GPIO_PL061=y`, `CONFIG_KEYBOARD_GPIO=y`, and `CONFIG_KEYBOARD_GPIO_POLLED=y` in Linux `6.18.7-nexus`.
- Added zero-dependency C daemon `nexus-powerd` (`S10nexus-powerd`) listening for PL061 GPIO `KEY_POWER` (116) on `/dev/input/event*` and executing `/sbin/poweroff`.
- Verified genuine end-to-end QMP `system_powerdown` (`"graceful": true`, `"shutdown_kind": "graceful"`, `STOP` recorded in `/var/lib/nexus/log/boot-history.log`, offline `e2fsck -fn` clean).
- Preserves standard authentication invariants verified offline on `images/nexus-os/0.4.0/rootfs.ext4`: SHA-512 root password hash (`root` authenticated, hash not committed), non-root `nexus` account locked by default, and SSH (`dropbear`/`sshd`) disabled.
- Golden releases `0.1.0` (Genesis), `0.2.0` (Foundations), `0.3.0` (Atlas — `nexus-pkg`, `nexus-svc`, `heartbeat`, `nexus-shell`), and `0.4.0` (Beacon) remain immutable and SHA-256 verified (`nexus os nexus-os --verify`).

## Android and Linux Virtualization

- **Android 15 (API 35) via Official Tooling:** Integrates Google's Android Emulator (`37.3.10`), ADB (`1.0.41`), OpenJDK `17.0.21.1`, and `x86_64` system images with WHPX hardware acceleration on Windows 11. Preserves `NEXUS_Android_35` (`2048 MB` RAM, `6G` data partition) with host RAM safety warnings.
- **Alpine Linux 3.25.1 (ARM64):** Runs under QEMU `11.2.0` (`virt`, `cortex-a57`, TCG software emulation). Disposable validation verified full boot to `Welcome to Alpine Linux 3.25` / `localhost login:` (`328.9 MB` host RSS) and honest `forced` stop reporting after the `25s` QMP timeout (live ISO lacks a PL061 `KEY_POWER` handler).
- **Important Acceleration Note:** WHPX accelerates `x86_64` Android Emulator guests on Windows 11; it does **not** accelerate ARM64 guests, which use QEMU TCG software emulation.

## iOS and KaiOS Development Simulators

> **Honest Scope Notice:** Both environments are **UI/development simulators only** — they do **not** run genuine Apple iOS or genuine Gecko-based KaiOS operating systems on Windows.

- **iOS Simulator (`IosSimulatorPage.tsx`):** Device frame preview, screen-size profiles, touch/navigation simulation, and localhost web previews (restricted by CSP to `http://localhost:*` and `http://127.0.0.1:*`).
- **KaiOS Simulator (`KaiOsSimulatorPage.tsx`):** Feature-phone profile, keypad navigation, and directional controls for development testing.

## VM Lifecycle and Crash Recovery Improvements

- Added `ShutdownKind` (`graceful`, `forced`, `crashed`, `host_terminated`) persisted in `runtime.json`.
- Increased QMP `system_powerdown` graceful timeout from `10s` to `25s`.
- Atomic `runtime.json` writes (`.tmp` + rename) prevent truncated state on host/app crash.
- Independent fault-injection tests confirmed corrupt JSON, stale PIDs (`999999` → `host_terminated`), and missing `runtime.json` recover cleanly to `stopped` without deleting virtual disks.
- Earlier immutable releases (`0.1.0`–`0.3.0`) and Alpine `3.25.1` live ISO honestly report `"shutdown_kind": "forced"` on QMP timeout rather than misreporting forced termination as graceful.

## Security and Networking Improvements

- **Loopback-Only Binding:** QMP, PL011 serial TCP sockets, and `PortForwardRule` (`hostfwd={proto}:127.0.0.1:{host_port}-:{guest_port}`) bind strictly to `127.0.0.1`. Privileged ports (`host_port < 1024`) and `guest_port == 0` are rejected.
- **Guest DHCP Visibility:** Extracts `guest_ip` strictly from the latest guest `udhcpc` lease (never conflates host internet with guest connectivity).
- **Tauri Least Privilege & CSP:** `capabilities/default.json` grants `core:default` only (no shell or arbitrary filesystem plugins exposed to WebView2). CSP restricts `frame-src` to `'self' http://localhost:* http://127.0.0.1:*`.
- **Input & Injection Guards:** Comma rejection on disk/serial paths, path-traversal checks, parameterized SQL queries, zero `Command::new("cmd"|"powershell"|"sh")` calls in production crates, and confirmation-gated destructive CLI commands.

## Windows Installers

| Artifact | Size (bytes) | SHA-256 | Install Scope |
|---|---:|---|---|
| `NEXUS Studio_1.1.0_x64-setup.exe` | `3,754,547` | `439018008a864f1ebd563729a557f065b1cdde317dded383953e238995d29fd3` | NSIS per-user (`currentUser`, no elevation required) |
| `NEXUS Studio_1.1.0_x64_en-US.msi` | `5,472,256` | `48aab762ac42e2956a940a34aa70ce42c84e65cb03fd24508365bbe598614403` | WiX MSI per-machine (`ALLUSERS=1`, requires Administrator elevation) |
| `nexus-studio-tauri.exe` | `15,562,752` | `5a98a5fd7adde1d1d21955e4c761fc9cc1bd3a95fedafd6d2a26ccb81b257c4e` | Studio desktop executable |
| `nexus.exe` | `6,136,320` | `8886e650f02cab45d5cd37c064d16eb3dfdfb585cf699d67418e8a21f9fafb4c` | CLI executable |

## Validation Results

Independent validation reports are committed under `docs/`:
- [VALIDATION_v1.1.1.md](docs/VALIDATION_v1.1.1.md)
- [INSTALLER_VALIDATION.md](docs/INSTALLER_VALIDATION.md)
- [VM_LIFECYCLE_VALIDATION.md](docs/VM_LIFECYCLE_VALIDATION.md)
- [SECURITY_AUDIT_v1.1.1.md](docs/SECURITY_AUDIT_v1.1.1.md)

| Suite / Check | Result | Notes |
|---|---|---|
| Release & golden image SHA-256 audit | **PASS** (12/12) | Installers, Studio EXE, CLI EXE, NEXUS OS `0.1.0`–`0.4.0` `Image` & `rootfs.ext4` |
| NSIS install / upgrade / uninstall / reopen | **PASS** | User data sentinel preserved; isolated `NEXUS_ROOT` launch verified outside repo |
| MSI payload extraction (`msiexec /a`) | **PASS** | Payload `nexus-studio-tauri.exe` (`15,562,752` bytes) verified |
| MSI non-admin silent install (`msiexec /i /qn`) | **BLOCKED** | Requires Administrator elevation (`ALLUSERS=1`, `exit 1603` / `Error 1925`) |
| NEXUS OS `0.4.0` lifecycle & QMP shutdown | **PASS** | 2× boot, pause/resume, `guest_ip=10.0.2.15`, genuine `graceful` stop (`7.1s`, `176.3 MB` RSS) |
| NEXUS OS `0.3.0` lifecycle & `nexus-pkg` | **PASS** | Honest `forced` stop; `.nxp` install/remove/`TAMPER_REJECTED_OK` verified |
| Alpine Linux `3.25.1` ARM64 lifecycle | **PASS** | Full boot to `localhost login:` (`328.9 MB` RSS); honest `forced` stop (`28s`) |
| Crash & stale-state recovery | **PASS** | Corrupt JSON, stale PID (`999999`), and missing `runtime.json` recovered with disks preserved |
| Android doctor & AVD integrity | **PASS** | `SDK`, OpenJDK `17.0.21.1`, Emulator `37.3.10`, ADB `1.0.41`, `x86_64` image, WHPX, `NEXUS_Android_35` intact |
| Live Android API 35 emulator boot retest | **NOT TESTED** | Not re-booted during v1.1.1 validation (previously verified in M4) |
| Interactive GUI click-through | **NOT TESTED** | Tracked in [GUI_ACCEPTANCE_v1.1.0.md](docs/GUI_ACCEPTANCE_v1.1.0.md) |
| Authenticode code signing | **NOT TESTED** | Unsigned local builds (no paid EV certificate) |
| Automated test suites | **PASS** | `cargo test --workspace` (**53/53**), `nexus-studio-tauri` (**2/2**), `contracts.mjs` (**6/6**) |
| Security & secret scan | **PASS** | `SECURITY_HITS=0`; `0.4.0` `ROOT_04=VALID_SHA512`, `NEXUS_04=LOCKED_OK`, `SSH_04=DISABLED_OK` |

## Known Limitations

- **MSI Elevation Requirement:** The current WiX `.msi` uses `ALLUSERS=1` and requires an elevated Administrator prompt. Use the NSIS installer (`x64-setup.exe`) for standard non-elevated per-user installs.
- **Unsigned Windows Binaries:** Windows SmartScreen may show an "Unknown publisher" warning. Verify checksums against `release/v1.1.0/SHA256SUMS.txt`.
- **No Interactive GUI Click-Through Yet:** All Studio views remain pending manual checklist verification in [GUI_ACCEPTANCE_v1.1.0.md](docs/GUI_ACCEPTANCE_v1.1.0.md).
- **Live Android Boot Not Retested in v1.1.1:** Only `android doctor` and `NEXUS_Android_35` integrity were re-verified during v1.1.1 validation.
- **Manual Serial Password Entry:** Do not enter passwords into Studio's Console command input; connect a private no-echo TCP terminal client to the VM's localhost `serial_port`.
- **PowerShell 5.1 Stdout-Pipe Capture:** `$out = & nexus.exe vm start ...` can block waiting on inherited handles while the detached QEMU process stays running; invoke `nexus.exe vm start` without PowerShell pipeline capture.
- **Host RAM Constraints:** Run one heavyweight guest at a time on 16 GB RAM hosts (~2–4 GB typical free RAM).
- **Volatile `subst` Drive (`N:\ => C:\NEXUS`):** Recreate mapping after reboot or set `NEXUS_ROOT` / `%LOCALAPPDATA%\NEXUS\workspace.txt`.

## Installation Instructions

See [INSTALL_GUIDE.md](docs/INSTALL_GUIDE.md) for complete setup, upgrade, and troubleshooting instructions.

1. **Standard per-user install (no admin prompt):** Run `NEXUS Studio_1.1.0_x64-setup.exe`.
2. **Per-machine / managed install (admin required):** Run `msiexec /i "NEXUS Studio_1.1.0_x64_en-US.msi"` from an elevated prompt.
3. Optional runtimes (not bundled): install QEMU (`winget install SoftwareFreedomConservancy.QEMU`), Android SDK + OpenJDK 17 (`%LOCALAPPDATA%\Android\Sdk`), or WSL2 Ubuntu 24.04 for rebuilding NEXUS OS from source.
4. Launch **NEXUS Studio** and review **Setup Diagnostics** on first run.
