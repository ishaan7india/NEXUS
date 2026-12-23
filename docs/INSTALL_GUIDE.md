# NEXUS v1.1 Installation, First-Run & Upgrade Guide

## Requirements
- **OS:** Windows 11 (x86_64)
- **RAM:** 8 GB minimum; 16 GB recommended (one heavy guest active at a time)
- **Optional Runtimes (detected automatically, NOT bundled in installer):**
  - **QEMU for Windows** (required for Alpine Linux & NEXUS OS):
    ```powershell
    winget install SoftwareFreedomConservancy.QEMU
    ```
  - **Android SDK + Temurin JDK 17** (required for Android 15 AVDs, installed to `%LOCALAPPDATA%\Android\Sdk`)
  - **WSL2 Ubuntu 24.04** (only required if rebuilding NEXUS OS from source via Buildroot)

## Installing NEXUS Studio

Two Windows x86_64 installers are produced for `v1.1.0`. Both package the exact same `nexus-studio-tauri.exe` binary (`15,562,752` bytes) and differ in Windows install scope:

### Option A — NSIS Installer (Recommended for Standard Users)
- **File:** `NEXUS Studio_1.1.0_x64-setup.exe` (`3,754,547` bytes)
- **Install mode:** Per-user (`installMode: "currentUser"`).
- **Elevation:** **No Administrator prompt required.**
- **Default scope:** Installs under the current user's profile (`%LOCALAPPDATA%\NEXUS Studio\` by default; customizable during setup) and registers under `HKCU\...\Uninstall`.
- **Silent install example:**
  ```powershell
  .\NEXUS` Studio_1.1.0_x64-setup.exe /S
  ```

### Option B — WiX MSI Installer (Per-Machine / Managed Deployments)
- **File:** `NEXUS Studio_1.1.0_x64_en-US.msi` (`5,472,256` bytes)
- **Install mode:** Per-machine (`ALLUSERS=1` default from Tauri 2's WiX template).
- **Elevation:** **Administrator elevation is required.** This is expected behavior for the current WiX configuration — the MSI is not broken, but running it silently from a non-elevated shell fails with Windows Installer exit code `1603` (`Error 1925: You do not have sufficient privileges to complete this installation for all users of the machine`).
- **Interactive or elevated install:** Right-click / run from an elevated Administrator PowerShell or Command Prompt:
  ```powershell
  msiexec /i "NEXUS Studio_1.1.0_x64_en-US.msi" /qn
  ```
- **Payload extraction (non-elevated inspection only):**
  ```powershell
  msiexec /a "NEXUS Studio_1.1.0_x64_en-US.msi" /qn TARGETDIR="C:\path\to\extract"
  ```

### Code Signing Notice
Both installers and executables are **unsigned local builds** (no paid EV Authenticode certificate). Windows SmartScreen may show an "Unknown publisher" warning during interactive installation. Verify the SHA-256 checksums in `release/v1.1.0/SHA256SUMS.txt` before running.

After installation, launch **NEXUS Studio** from the Start Menu or Desktop shortcut.

## First-Run Setup
On first launch, **Setup Diagnostics** inspects:
- Host memory & writable workspace storage
- QEMU & `qemu-img`
- Windows Hypervisor Platform (WHPX)
- Android SDK, Emulator & ADB
- Exported NEXUS OS manifest releases
- WSL2 availability

Click **Continue to NEXUS Studio** when ready. Re-run anytime via **Settings → Setup Diagnostics**.

## Workspace Resolution (Installed App)
Installed builds resolve workspace data safely outside `Program Files`:
1. `NEXUS_ROOT` environment variable (if set)
2. Repository ancestor containing `configurations/nexus.default.toml`
3. `%LOCALAPPDATA%\NEXUS\workspace.txt` pointer file (if created)
4. `N:\NEXUS` (if present and initialized)
5. `%LOCALAPPDATA%\NEXUS\workspace` (auto-created per-user fallback)

## Upgrading & Uninstalling
- **Upgrade:** Run the newer NSIS/MSI installer directly. All VMs, disks, golden OS images, and `nexus.db` live outside the application install directory and are **preserved untouched**.
- **Uninstall:** Remove **NEXUS Studio** from Windows *Installed Apps* (or run `uninstall.exe`). User data, virtual disks, and OS images are **not** deleted automatically.

## Troubleshooting
- **`subst` drive missing after reboot (`N:`):** Recreate `subst N: C:\NEXUS` or configure `NEXUS_ROOT`.
- **Low host RAM warning:** Close unused apps before launching Android (needs ~3 GB free) or ARM64 Linux (512 MB default).
- **QMP graceful shutdown:** Supported natively on **NEXUS OS 0.4.0 (Beacon)** via `nexus-powerd` (PL061 GPIO `KEY_POWER`). Earlier `0.1.0`–`0.3.0` images fall back honestly to `forced` unless shut down via in-guest `poweroff`.
- **Interactive password login over serial:** Never enter passwords into Studio's Console command input. Connect a private no-echo TCP terminal client to the VM's localhost `serial_port`.
