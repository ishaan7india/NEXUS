# Development Environment & Guide

## Verified Host Environment (2026-12-19)

| Component | Status | Details |
|---|---|---|
| OS | FOUND | Microsoft Windows 11 Home Single Language, 10.0.26300 Build 26300, 64-bit |
| CPU | FOUND | 13th Gen Intel(R) Core(TM) i5-1335U (10 cores / 12 logical processors) |
| RAM | FOUND | 16,095 MB total (~2.3 GB free during inspection — conservative VM budgets required) |
| GPU | FOUND | Intel(R) Iris(R) Xe Graphics (driver 32.0.101.6790) |
| BIOS | INFO | Insyde F.14 (2025-04-30) |
| `N:\` Mapping | VERIFIED | `subst` mapping: `N:\ => C:\NEXUS`, so `N:\NEXUS` backs onto `C:\NEXUS\NEXUS` (NTFS fixed disk, 952.5 GB total / 542.4 GB free) |
| Cloud Drives | INFO | `G:`, `H:`, `I:`, `J:` present — avoid storing VM disk images there |
| Hypervisor | ENABLED | `HypervisorPresent: True`, VBS Running, `WinHvPlatform.dll` present, `HypervisorPlatform` Enabled, `VirtualMachinePlatform` Enabled, `Microsoft-Windows-Subsystem-Linux` Disabled |
| Git | FOUND | `2.55.0.windows.3` |
| Rust / Cargo | FOUND | `rustc 1.96.0`, `cargo 1.96.0` (`stable-x86_64-pc-windows-msvc`) |
| VS Build Tools | FOUND | `C:\Program Files (x86)\Microsoft Visual Studio\18\BuildTools` |
| Node.js | FOUND | `v24.15.0` |
| npm | FOUND | `npm.cmd 11.12.1` (note: `npm.ps1` blocked by PowerShell ExecutionPolicy; use `npm.cmd`) |
| WebView2 Runtime | FOUND | `159.0.4402.55` |
| Python | FOUND | `3.14.5` |
| winget | FOUND | `v1.30.320` |
| pnpm / yarn | MISSING | Not required for Milestone 1 (`npm.cmd` works cleanly) |
| QEMU | MISSING | Required for Milestone 2 & NEXUS OS |
| Android SDK / ADB / Emulator | MISSING | Required for Milestone 4 |
| Java (JDK) | MISSING | Needed for Android `sdkmanager` / Gradle tooling in Milestone 4 |

## Installing Missing Dependencies (Manual, When Ready)

- **QEMU (Milestone 2)**: `winget install SoftwareFreedomConservancy.QEMU` (then ensure install directory is added to `PATH` or set `qemu.binary_dir` in `configurations/nexus.local.toml`).
- **Android SDK (Milestone 4)**: Install Android Studio or official Android Command-Line Tools from developer.android.com, then configure `ANDROID_HOME` or `android.sdk_dir` in `configurations/nexus.local.toml`.
- **Do NOT** change BIOS settings, disable VBS/Windows security, or modify PowerShell ExecutionPolicy unnecessarily.

## Building & Testing

```powershell
# Rust workspace
cargo test --workspace
cargo build --bin nexus

# Run CLI
.\target\debug\nexus.exe system info
.\target\debug\nexus.exe doctor

# Studio frontend
Set-Location N:\NEXUS\apps\studio
npm.cmd install
npm.cmd run build
```

## Notes on `N:\` Drive

`N:\` is mapped via `subst` to `C:\NEXUS`. If the machine reboots without re-running `subst`, `N:\` will disappear until remapped. All source code and Git state live safely on physical disk `C:\NEXUS\NEXUS`.
