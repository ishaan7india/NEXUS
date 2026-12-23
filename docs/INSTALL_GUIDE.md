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
1. Run **`NEXUS Studio_1.1.0_x64-setup.exe`** (NSIS per-user installer — no admin prompt required) **or** **`NEXUS Studio_1.1.0_x64_en-US.msi`** (WiX MSI).
2. Choose your installation directory (default: `%LOCALAPPDATA%\Programs\NEXUS Studio\`).
3. Launch **NEXUS Studio** from the Start Menu or Desktop shortcut.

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
