# Known Issues & Host Constraints

1. **Volatile `subst` Drive Mapping (`N:\ => C:\NEXUS`)**
   - `N:\NEXUS` resolves to `C:\NEXUS\NEXUS` on `C:`. A reboot may clear `N:\` unless a logon mapping is configured. `nexus-storage` detects and reports this transparently.
2. **Low Available Host RAM (~842 MB–3.4 GB free across M1/M2 checks)**
   - Out of ~16.1 GB total RAM, free memory fluctuates heavily. Keep `CARGO_BUILD_JOBS=2`, close unused desktop apps before starting VMs, and use conservative 512 MB ARM64 VM defaults (`vm_defaults` in `configurations/nexus.default.toml`). `nexus-vm::assess_vm_memory` warns or refuses unsafe allocations.
3. **PowerShell Blocks `npm.ps1`**
   - Default Windows ExecutionPolicy rejects `npm.ps1`. Always use `npm.cmd`.
4. **WHPX Cannot Accelerate ARM64 Guests on x86_64 Windows**
   - Even with HypervisorPlatform enabled, WHPX only accelerates x86_64 guests. ARM64 Linux guests under QEMU `virt` require TCG software emulation (`-accel tcg`), enforced explicitly by `nexus-vm::effective_acceleration`.
5. **TCG Emulation Boot Latency (~80–110s to Login Prompt)**
   - Under software CPU emulation (`tcg`), Alpine Linux 3.25.1 (`2 vCPU`, `512 MB`) takes ~10–12s to reach `/init`, ~42s to mount boot media, ~53s to extract 28 packages to RAM, and ~80–110s to reach `Welcome to Alpine Linux 3.25` / `localhost login:`.
6. **Parent Job Objects on Windows May Terminate Detached Child VMs**
   - Some automated shells (such as subshell runners) wrap child processes in a Windows Job Object that kills grandchildren on shell exit unless `CREATE_BREAKAWAY_FROM_JOB` is allowed. Normal interactive PowerShell terminals keep the QEMU process running across separate `nexus vm` invocations.
7. **Read-Only Serial Console Stream (`nexus vm console`)**
   - Currently tails `logs/<vm-id>-serial.log` read-only. Interactive UART stdin injection (e.g., via named pipe / TCP chardev) is planned for a follow-up enhancement.
8. **Alpine Live Mode Requires ISO Media (`--iso`) for Offline Boot**
   - Direct `-kernel vmlinuz-virt -initrd initramfs-virt` without attaching `alpine-virt-3.25.1-aarch64.iso` drops into the initramfs emergency recovery shell (`Mounting boot media: failed`). Attach the verified ISO via `--iso` so Alpine mounts `modloop-virt` and `apks` offline.
9. **Android Emulator Host RSS Under-Reported (`emulator.exe` Wrapper Process)**
   - On Windows, `emulator.exe` is a thin launcher (~`13 MB` RSS) that spawns the actual `qemu-system-x86_64.exe` guest process. `query_emulator_host_metrics()` currently inspects the launcher PID, not the child process tree.
10. **Android Emulator 37.3.10 Raises API 35 `google_apis` RAM to 2560 MB**
    - Even when `config.ini` and `-memory` specify `2048 MB`, Emulator 37.3.10 logged `INFO | Increasing RAM size to 2560MB`. Ensure `>= 3.0 GB` free host RAM before booting API 35.
11. **APK Install/Launch Not Yet Runtime-Verified**
    - `nexus android install` / `apps launch` / `uninstall` are implemented and unit-tested (validation/parsing), but no test APK was installed during initial M4 boot verification.
10. **WMI Reports `VirtualizationFirmwareEnabled = False`**
    - Caused by active Hyper-V/VBS masking guest-level VT-x flags. `HypervisorPlatform` and `VirtualMachinePlatform` are both enabled and `WinHvPlatform.dll` is present, so WHPX is available for `x86_64` guests.
11. **VS Build Tools Not Reported by Default `vswhere` Query**
    - `C:\Program Files (x86)\Microsoft Visual Studio\18\BuildTools` is present on disk and Cargo/MSVC linking succeeded cleanly (`find-msvc-tools`).
12. **Rust Cold Build Takes Several Minutes on 16 GB Host**
    - Use `$env:CARGO_BUILD_JOBS=2` to preserve RAM headroom. Root workspace incremental rebuilds take seconds; `apps/studio/src-tauri` cold Tauri 2 build takes ~17–19 minutes (subsequent rebuilds ~20s).
13. **Studio Settings View Is Read-Only in Milestone 3**
    - Displays live paths/limits from `nexus.default.toml` / `nexus.local.toml` and persists only the UI poll interval locally. Editing TOML overrides from the UI can be added in a follow-up.
