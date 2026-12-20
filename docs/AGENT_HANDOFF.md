# Agent Handoff

## Current Milestone
**Milestone 4 — Android Integration** (`TESTED` / **Complete** — ready for Milestone 5 when authorized)

## Runtime-Verified Dual-OS Platform
1. **Linux (QEMU 11.2.0 / TCG)**: `NEXUS-LINUX-01` (`vm-09822b8065`, Alpine Linux 3.25.1 `aarch64`, `Linux 7.3.9-0-virt`, `512 MB`, `2 vCPU`, `4 GB QCOW2`, **intact / `STOPPED`**).
2. **Android (Emulator 37.3.10 / WHPX)**: `NEXUS_Android_35` (`pixel_6`, Android 15 / API 35, `system-images;android-35;google_apis;x86_64`, `1080x2400 @ 420dpi`, `2048 MB` configured, `6 GB` data, **intact / `STOPPED`**).

## Final M4 Validation Evidence
- **Official FOSS Test APK**: Fossify Calculator `v1.4.0` (`calculator-10-foss-release.apk`, `7,047,681 B`, **GPL-3.0**, official GitHub release `FossifyOrg/Calculator`, **SHA-256 verified**: `7c5443c22d6d62c67dfe80df33ea9161ff0fa440f92590bcb45d7008b57613ed`, stored in gitignored `build/test-apks/`).
- **Warm WHPX boot**: `STARTING` → `RUNNING` (`5s`) → **`BOOTED` (`10s`, `emulator-5554`)**.
- **Process-tree memory monitoring fix** (`crates/nexus-os-manager/src/android/emulator.rs`):
  - Pure BFS `aggregate_process_tree()` sums RSS & CPU across launcher + all descendants with cycle protection.
  - Live reading during `NEXUS_Android_35` boot: **`Aggregate RSS 1439 MB (launcher 13 MB, 4 proc(s): crashpad_handler.exe, netsimd.exe, qemu-system-x86_64-headless.exe)`** (previously under-reported as `13 MB`).
  - Existing memory safety thresholds were NOT modified.
- **APK lifecycle via NEXUS**:
  - `nexus android install` → `Performing Streamed Install` / `Success`.
  - `nexus android apps list emulator-5554` → `[ "org.fossify.math" ]`.
  - `nexus android apps launch emulator-5554 org.fossify.math` → `Events injected: 1`; ADB confirmed `pidof` `2403` and `ACTIVITY org.fossify.math/.activities.MainActivity ... pid=2403`.
  - `nexus android apps uninstall emulator-5554 org.fossify.math` → `Success`; confirmed removed (`No matching packages found on 'emulator-5554'.`).
- **Graceful stop**: `nexus android avd stop NEXUS_Android_35` → `STOPPED`, zero leftover `emulator`/`qemu-system-x86_64`/`netsimd` processes.

## Test & Build Matrix
- `cargo test --workspace` (`CARGO_BUILD_JOBS=2`): **42 passed, 0 failed, 0 warnings** (includes 2 new BFS process-tree tests + real `qemu-img` integration test).
- `apps/studio`: `npm.cmd run build` (`tsc -b && vite build`): **PASS** (`219.71 kB` / `65.49 kB` gzip).
- `apps/studio/src-tauri`: `cargo test` (**PASS**) + `cargo build` (**PASS, 0 warnings**).
- CLI regression checks: `vm list`, `vm inspect vm-09822b8065`, `android avd list`, `android avd inspect NEXUS_Android_35`, `os list`: **PASS**.

## Exact Next Task (Do Not Start Automatically)
- Await authorization to begin **Milestone 5 — NEXUS OS** (independent ARM64 Linux-based mobile OS, startup services, custom mobile shell, app manifest & SDK).
