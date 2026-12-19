# Known Issues & Host Constraints

1. **Volatile `subst` Drive Mapping (`N:\ => C:\NEXUS`)**
   - `N:\NEXUS` resolves to `C:\NEXUS\NEXUS` on `C:`. A reboot may clear `N:\` unless a logon mapping is configured. `nexus-storage` detects and reports this transparently.
2. **Low Available Host RAM (~2.3 GB free during initial audit)**
   - Out of ~16.1 GB total RAM, only ~2.3 GB was free during inspection. Avoid running multiple VMs or large simultaneous builds. `nexus-hardware::compute_resource_budget` emits a warning when free RAM falls below VM target + 2 GB headroom.
3. **PowerShell Blocks `npm.ps1`**
   - Default Windows ExecutionPolicy rejects `npm.ps1`. Always use `npm.cmd`.
4. **QEMU Not Yet Installed**
   - Required for Milestone 2 (ARM64 Linux guest boot) and Milestone 5 (NEXUS OS).
5. **Android SDK / ADB / Emulator / JDK Not Yet Installed**
   - Required for Milestone 4.
6. **WMI Reports `VirtualizationFirmwareEnabled = False`**
   - Caused by active Hyper-V/VBS masking guest-level VT-x flags. `HypervisorPlatform` and `VirtualMachinePlatform` are both enabled and `WinHvPlatform.dll` is present, so WHPX is available once QEMU is installed.
7. **VS Build Tools Not Reported by Default `vswhere` Query**
   - `C:\Program Files (x86)\Microsoft Visual Studio\18\BuildTools` is present on disk and Cargo/MSVC linking succeeded cleanly (`find-msvc-tools`).
8. **Rust `cargo build` Initially Takes ~7 Minutes on 16 GB Host**
   - Cold build compiled `windows`, `libsqlite3-sys`, `rusqlite`, and `tokio` with `CARGO_BUILD_JOBS=2` to preserve RAM headroom. Incremental rebuilds complete in seconds.
