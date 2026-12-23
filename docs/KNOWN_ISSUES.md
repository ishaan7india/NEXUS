# Known Issues & Host Constraints

1. **Volatile `subst` Drive Mapping (`N:\ => C:\NEXUS`)** — Logon mapping configured; `nexus-storage` detects and reports `subst` transparently.
2. **Host RAM Fluctuation (~3–4 GB free of 16.1 GB)** — Use `CARGO_BUILD_JOBS=2` and run one heavy guest at a time (`nexus-vm` enforces memory safeguards).
3. **PowerShell Blocks `npm.ps1`** — Always invoke `npm.cmd`.
4. **WHPX Cannot Accelerate ARM64 Guests on x86_64 Windows** — ARM64 guests use QEMU TCG software emulation; x86_64 Android uses WHPX.
5. **Parent Job Objects on Windows May Terminate Detached Child VMs** — Automated subshell runners may reap children on exit unless held alive; normal interactive PowerShell terminals keep QEMU running.
6. **QMP `system_powerdown` Falls Back to `quit` on ARM64 `virt` + BusyBox `init`** — `runtime.json` now **honestly** records `"shutdown_graceful": false` on fallback. Use in-guest `poweroff` for clean `STOP` records and clean `ext4` unmount.
7. **Alpine Live Mode Requires ISO Media (`--iso`)** — Attach `alpine-virt-3.25.1-aarch64.iso` for offline `modloop-virt`/`apks` mount.
8. **Android Emulator 37.3.10 Raises API 35 RAM to 2560 MB** — Ensure `>= 3.0 GB` free host RAM before booting API 35. Process-tree RSS aggregates all 4 emulator child processes.
9. **Interactive Serial Password Entry** — Never type passwords into Studio's Console command input (guest PTY echoes non-password commands and QEMU appends serial output to `logs/<vm-id>-serial.log`). Use a private no-echo terminal client connected to the VM's localhost `serial_port` for password entry.
10. **iOS & KaiOS Are Simulators Only** — iOS cannot run natively on Windows due to Apple hardware/software licensing; KaiOS uses a built-in feature-phone development simulator rather than a bundled Gecko system image. Both are explicitly labeled in CLI and Studio UI.
11. **Pre-existing `cargo fmt --check` Wrapping Diffs** — Older M1–M4 lines have formatting-only wrapping diffs left untouched to preserve clean commit history.
12. **Resolved Issues**:
    - *SHA-256 debug speed (old #19)*: Resolved via Windows CNG `bcrypt.dll` (`2.1s` for `536 MB` vs ~11m pure-Rust debug).
    - *WSL2 `PATH` spaces (old #21)*: Resolved directly in `operating-systems/nexus-os/scripts/build-nexus-os.sh`.
    - *`shutdown_graceful` accuracy (old #20)*: `stop_runtime_process` now returns `false` on QMP `quit` fallback.
    - *NEXUS OS 0.1.0 `/var/log` & empty root password (old #15, #16)*: Resolved in `0.2.0` & `0.3.0` (`0.1.0` preserved immutable for M5.2 reproducibility).
