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
7. **Interactive Serial Console Scope**
   - `nexus vm console` still tails `logs/<vm-id>-serial.log` read-only. Direct-kernel writable-disk guests (e.g., NEXUS OS) now expose a localhost TCP serial socket (`serial_port`) usable via `nexus vm serial-exec <vm-id> --cmd "<cmd>"`. Interactive terminal passthrough in Studio is planned for a follow-up.
8. **Alpine Live Mode Requires ISO Media (`--iso`) for Offline Boot**
   - Direct `-kernel vmlinuz-virt -initrd initramfs-virt` without attaching `alpine-virt-3.25.1-aarch64.iso` drops into the initramfs emergency recovery shell (`Mounting boot media: failed`). Attach the verified ISO via `--iso` so Alpine mounts `modloop-virt` and `apks` offline.
9. **Android Emulator 37.3.10 Raises API 35 `google_apis` RAM to 2560 MB**
   - Even when `config.ini` and `-memory` specify `2048 MB`, Emulator 37.3.10 logged `INFO | Increasing RAM size to 2560MB`. Ensure `>= 3.0 GB` free host RAM before booting API 35. (Process-tree RSS aggregation fix landed: live tree RSS now accurately sums `emulator.exe` + `qemu-system-x86_64-headless.exe` + `netsimd.exe` + `crashpad_handler.exe`.)
10. **Host Push/Pull/Shared-Storage Not Yet Runtime-Exercised**
    - `nexus android push` / `pull` and `force-stop` are implemented and unit-tested (validation/parsing), but not yet exercised against a live AVD.
11. **WMI Reports `VirtualizationFirmwareEnabled = False`**
    - Caused by active Hyper-V/VBS masking guest-level VT-x flags. `HypervisorPlatform` and `VirtualMachinePlatform` are both enabled and `WinHvPlatform.dll` is present, so WHPX is available for `x86_64` guests.
12. **VS Build Tools Not Reported by Default `vswhere` Query**
    - `C:\Program Files (x86)\Microsoft Visual Studio\18\BuildTools` is present on disk and Cargo/MSVC linking succeeded cleanly (`find-msvc-tools`).
13. **Rust Cold Build Takes Several Minutes on 16 GB Host**
    - Use `$env:CARGO_BUILD_JOBS=2` to preserve RAM headroom. Root workspace incremental rebuilds take seconds; `apps/studio/src-tauri` cold Tauri 2 build takes ~17–19 minutes (subsequent rebuilds ~20s).
14. **Studio Settings View Is Read-Only in Milestone 3**
    - Displays live paths/limits from `nexus.default.toml` / `nexus.local.toml` and persists only the UI poll interval locally. Editing TOML overrides from the UI can be added in a follow-up.
15. **NEXUS OS 0.1.0 `/var/log` Is Symlinked to `tmpfs` (`/tmp`)**
    - Buildroot's default skeleton sets `/var/log -> ../tmp`, so `/var/log/nexus-boot.log` resets on every reboot. `/var/lib/nexus/` IS on persistent writable `ext4` (verified: `boot-count` 1→4 and `persist-check.txt` survive clean `poweroff` + restart). Fix in M5.3 by moving `LOG_FILE` to `/var/lib/nexus/boot.log` or mounting a persistent `/var/log`.
16. **NEXUS OS 0.1.0 Dev Serial Root Password Is Empty**
    - `BR2_TARGET_GENERIC_ROOT_PASSWD=""` allows passwordless `root` login on `ttyAMA0` for M5.2 bring-up/debugging (noted in `/etc/motd`). Must be hardened before any non-dev or networked release.
17. **Buildroot `host-libopenssl-3.6.2` Parallel Install Race (`-j4`)**
    - Under `BR2_JLEVEL=4`, `host-libopenssl-3.6.2` hit `providers/libdefault.a: archive has no index` during parallel `make install`. Workaround verified: `make host-libopenssl-dirclean && make BR2_JLEVEL=1 host-libopenssl`, then resume `make`.
18. **Kernel Cmdline Still Carries Legacy `rdinit=/init` Ignored Warning**
    - `manifest.json` omits `rdinit=/init`, though the kernel logged `check access for rdinit=/init failed: -2, ignoring` harmlessly (likely built-in/default fallback) before mounting `/dev/vda` and executing `/sbin/init`. Clean up in M5.3 if desired.
19. **Pure-Rust SHA-256 Verification Speed in Unoptimized Debug Builds**
    - `nexus os nexus-os --verify` and `nexus vm create --from-nexus-os` stream SHA-256 over the `256 MB` `rootfs.ext4` using a dependency-free pure-Rust FIPS 180-4 implementation. Fast in `--release`, ~30–45s in unoptimized debug builds.
