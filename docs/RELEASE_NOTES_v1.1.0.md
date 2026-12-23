# NEXUS v1.1.0 Release Notes

**Release Tag:** `v1.1.0-nexus`  
**Highlights:** Genuine ARM64 QMP graceful shutdown, production Windows installers, first-run setup diagnostics, crash-safe atomic runtime metadata, guest DHCP networking visibility, and loopback-only port forwarding.

## Key Improvements
1. **Genuine QMP Graceful Shutdown (`NEXUS OS 0.4.0` Beacon):** Enabled PL061 GPIO `KEY_POWER` drivers in Linux `6.18.7-nexus` plus `nexus-powerd` (`S10nexus-powerd`). `nexus vm stop` now triggers genuine SysV `rcK`, persistent `STOP` logging, clean `ext4` unmount, and `"shutdown_kind": "graceful"`.
2. **Crash & Lifecycle Reliability:** Added `ShutdownKind` (`graceful`, `forced`, `crashed`, `host_terminated`), atomic `runtime.json` writes (`.tmp` + rename), and corrupt runtime recovery without deleting user VM data.
3. **First-Run Setup Wizard:** Live read-only checks for RAM, storage permissions, QEMU, WHPX, Android SDK/JDK, NEXUS OS images, and WSL2, with exact remediation commands and zero silent downloads.
4. **Windows Installers:** Tauri 2 bundling configured (`version: 1.1.0`, `nsis` + `msi`, `currentUser` install mode, publisher metadata, clean upgrade/uninstall preserving user data).
5. **Networking & Security Hardening:** Loopback-only (`127.0.0.1`) port forwarding (`host_port >= 1024`), guest DHCP IP extraction from latest run log, tightened CSP (`frame-src 'self' http://localhost:* http://127.0.0.1:*`), and installed-app safe workspace resolution.

## Preserved Assets
All golden NEXUS OS releases (`0.1.0`, `0.2.0`, `0.3.0`, `0.4.0`), `NEXUS-LINUX-01` (Alpine 3.25.1), and `NEXUS_Android_35` (Android 15 API 35) remain intact and untouched.
