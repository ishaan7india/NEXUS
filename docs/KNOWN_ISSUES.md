# Known Issues & Host Constraints (`v1.1.0-nexus`)

1. **Volatile `subst` Drive Mapping (`N:\ => C:\NEXUS`)** — Detected and reported transparently; installed app falls back safely to `%LOCALAPPDATA%\NEXUS\workspace` when `N:\` is absent.
2. **Host RAM Fluctuation (~900 MB–4 GB free of 16.1 GB)** — Use `CARGO_BUILD_JOBS=2` and run one heavy guest at a time.
3. **PowerShell Blocks `npm.ps1`** — Always invoke `npm.cmd` / `npx.cmd`.
4. **WHPX Cannot Accelerate ARM64 Guests on x86_64 Windows** — ARM64 uses QEMU TCG software emulation; x86_64 Android uses WHPX.
5. **QMP Graceful Shutdown on Earlier `0.1.0`–`0.3.0` Images** — Fixed in **`NEXUS OS 0.4.0` (Beacon)** via PL061 GPIO `KEY_POWER` + `nexus-powerd`. Earlier immutable images (`0.1.0`–`0.3.0`) honestly report `"shutdown_kind": "forced"` on QMP timeout unless shut down via in-guest `poweroff`.
6. **Parent Job Objects on Windows May Terminate Detached Child VMs** — Automated shell runners reap child processes unless held alive; interactive PowerShell keeps QEMU running cleanly.
7. **Interactive Serial Password Entry** — Never enter passwords into Studio's Console command input; use a private no-echo TCP terminal client connected to the VM's localhost `serial_port`.
8. **iOS & KaiOS Are Honest Simulators Only** — Not genuine Apple iOS or Gecko KaiOS system execution.
9. **Interactive QEMU Window Display Verification** — `nexus-shell` was pixel-verified via `1024×600` Netpbm PPM (`12` distinct colors) and QEMU `virtio-gpu` `gtk`/`sdl` flags are unit-tested; interactive desktop window click-through remains manual in headless runs.
10. **External Sites in iOS Web Preview Under Tauri CSP** — Tauri CSP intentionally limits `frame-src` to `'self' http://localhost:* http://127.0.0.1:*` for security (local dev servers render directly).
11. **Windows Code Signing** — Installers are unsigned local builds (no paid EV code-signing certificate).
