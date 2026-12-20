# Known Issues & Host Constraints

1. **Volatile `subst` Drive Mapping (`N:\ => C:\NEXUS`)**
   - `N:\NEXUS` resolves to `C:\NEXUS\NEXUS` on `C:`. A reboot may clear `N:\` unless a logon mapping is configured. `nexus-storage` detects and reports this transparently.
2. **Low Available Host RAM (~842 MB–1.25 GB free during M2 verification; ~2.3 GB during M1)**
   - Out of ~16.1 GB total RAM, free memory fluctuates heavily. Keep `CARGO_BUILD_JOBS=2`, close unused desktop apps before starting VMs, and use conservative 512 MB ARM64 VM defaults (`vm_defaults` in `configurations/nexus.default.toml`). `nexus-vm::assess_vm_memory` warns or refuses unsafe allocations.
3. **PowerShell Blocks `npm.ps1`**
   - Default Windows ExecutionPolicy rejects `npm.ps1`. Always use `npm.cmd`.
4. **QEMU Not Yet Installed (Blocks Live Milestone 2 Guest Boot)**
   - `SoftwareFreedomConservancy.QEMU` v11.2.0 is available in `winget` (`winget install SoftwareFreedomConservancy.QEMU`), not installed automatically without user approval.
5. **WHPX Cannot Accelerate ARM64 Guests on x86_64 Windows**
   - Even with HypervisorPlatform enabled, WHPX only accelerates x86_64 guests. ARM64 Linux guests under QEMU `virt` require TCG software emulation (`-accel tcg`), enforced explicitly by `nexus-vm::effective_acceleration`.
5. **Android SDK / ADB / Emulator / JDK Not Yet Installed**
   - Required for Milestone 4.
6. **WMI Reports `VirtualizationFirmwareEnabled = False`**
   - Caused by active Hyper-V/VBS masking guest-level VT-x flags. `HypervisorPlatform` and `VirtualMachinePlatform` are both enabled and `WinHvPlatform.dll` is present, so WHPX is available once QEMU is installed.
7. **VS Build Tools Not Reported by Default `vswhere` Query**
   - `C:\Program Files (x86)\Microsoft Visual Studio\18\BuildTools` is present on disk and Cargo/MSVC linking succeeded cleanly (`find-msvc-tools`).
8. **Rust `cargo build` Initially Takes ~7 Minutes on 16 GB Host**
   - Cold build compiled `windows`, `libsqlite3-sys`, `rusqlite`, and `tokio` with `CARGO_BUILD_JOBS=2` to preserve RAM headroom. Incremental rebuilds complete in seconds.
