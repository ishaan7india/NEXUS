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
    - Verified in Buildroot `2026.02.3` `package/skeleton-init-sysv/skeleton/var/log -> ../tmp` (`cache`, `spool`, `tmp` also point to `../tmp`; `/var/lib` is the real persistent `ext4` directory). `0.1.0` remains untouched. In `0.2.0` (M5.3), `/var/log` is intentionally kept ephemeral for `syslogd`/`klogd`, while all authoritative NEXUS OS persistent logs live under `/var/lib/nexus/log/` with bounded rotation (`boot.log`: 64 KiB×5, `boot-history.log`: 32 KiB×3, `current-boot.log`: 16 KiB; worst-case ~528 KiB). Runtime persistence across 5 boots and clean `STOP` logging verified in M5.3 Stage 3.
16. **NEXUS OS 0.1.0 Dev Serial Root Password Is Empty (`0.2.0` Addressed in Source)**
    - `0.1.0` (`Genesis`) keeps `BR2_TARGET_GENERIC_ROOT_PASSWD=""` (preserved untouched for M5.2 reproducibility). In `0.2.0` (M5.3), the `standard` profile uses `BR2_TARGET_GENERIC_ROOT_PASSWD="*"` and `post-build.sh` fails closed unless a `$5$`/`$6$` hash is supplied externally via `NEXUS_ROOT_PASSWORD_HASH_FILE` / `NEXUS_ROOT_PASSWORD_HASH`. Passwordless `root` is strictly opt-in (`dev` profile + `NEXUS_DEV_ALLOW_PASSWORDLESS_ROOT=1`). Non-root `nexus` user starts locked (`!`) until provisioned via `passwd nexus`. Runtime negative-auth rejection, interactive `root` login, and non-root `nexus` checks verified in M5.3 Stage 3.
17. **Buildroot `host-libopenssl-3.6.2` Parallel Install Race (`-j4`)**
    - Under `BR2_JLEVEL=4`, `host-libopenssl-3.6.2` hit `providers/libdefault.a: archive has no index` during parallel `make install`. Workaround verified: `make host-libopenssl-dirclean && make BR2_JLEVEL=1 host-libopenssl`, then resume `make`.
18. **Kernel Prints Benign `check access for rdinit=/init failed: -2, ignoring` Warning**
    - Confirmed in M5.3 Stage 0: `vm.json`, `manifest.json`, and Linux `6.18.7` `.config` (`CONFIG_CMDLINE=""`) contain **no** `rdinit=/init`. The warning originates from upstream Linux `6.18.7/init/main.c` (`line 164` default `ramdisk_execute_command = "/init"`, `line 1607` fallback to `prepare_namespace()`) when booting directly onto an `ext4` block root without an initramfs. Harmless; no kernel patch required.
19. **Pure-Rust SHA-256 Verification Speed in Unoptimized Debug Builds**
    - `nexus os nexus-os --verify` and `nexus vm create --from-nexus-os` stream SHA-256 over the `256 MB` `rootfs.ext4` using a dependency-free pure-Rust FIPS 180-4 implementation. Fast in `--release`, but takes ~2–3 minutes per `256 MB` file in unoptimized debug builds (even longer under CPU contention). `nexus_os_create_vm` now verifies only the selected release rather than hashing every installed version, and Studio loads `list_nexus_os_images(false)` (existence + size check) instantly with on-demand SHA-256 verification. Consider a `--release` build or Windows CNG / `sha2` crate if fast debug verification is needed.
20. **QMP `system_powerdown` Falls Back to `quit` on ARM64 `virt` + BusyBox `init`**
    - Observed in M5.3 Stage 3: `nexus vm stop` sends QMP `system_powerdown` and then falls back to `quit` after timeout, leaving the ext4 journal needing recovery (`EXT4-fs (vda): recovery complete` on next boot; zero structural corruption) and skipping `rcK` / `S20nexus-identity stop`. Note that `runtime.json` may still record `shutdown_graceful: true` on the fallback. In-guest `poweroff` was verified in Stage 3 closeout to record `STOP` in `boot-history.log`, set `state=stopping` in `current-boot`, and leave `e2fsck -fn` completely clean (`495/65536 files, 35072/262144 blocks`). ACPI/power-key wiring can be explored in a follow-up.
21. **WSL2 `build-nexus-os.sh` Inherits Windows `PATH` Spaces**
    - When launched directly via `wsl.exe -u nexus` (without `su - nexus`), Windows `PATH` entries such as `/mnt/c/Program Files/...` trip Buildroot's `dependencies.mk` space check. Pass `env PATH=/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin` (or sanitize `PATH` in `build-nexus-os.sh` in a small follow-up).
