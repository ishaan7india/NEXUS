# NEXUS v1.1.1 — Installer & Independence Validation Report

**Baseline Validated:** `v1.1.0-nexus` (`0e6c769`, branch `master`)  
**Host:** Windows 11 Home Single Language `10.0.26300` (x86_64, non-elevated session)  
**Validation Type:** Independent release QA (no source changes, no installer rebuild)

## Summary Matrix

| Check | Target | Status | Evidence |
|---|---|---|---|
| NSIS SHA-256 verification | `NEXUS Studio_1.1.0_x64-setup.exe` | **PASS** | `3,754,547 B`, matches `SHA256SUMS.txt` and `release-manifest.json` |
| NSIS fresh silent install | `%TEMP%\nexus-qa-nsis2` | **PASS** | `exit 0`; `nexus-studio-tauri.exe` (`15,562,752 B`), `uninstall.exe` (`81,024 B`) |
| NSIS HKCU Uninstall registry | `HKCU\...\Uninstall` | **PASS** | Entry registered: `NEXUS Studio`, version `1.1.0` |
| NSIS upgrade / reinstall (data preserved) | Existing install + user sentinel | **PASS** | `exit 0`; user sentinel file preserved (`SENTINEL=True`) |
| NSIS clean uninstall (data preserved) | Installed binary + registry | **PASS** | `exit 0`; `EXE_EXISTS=False`, `REG_LEFT=False`, `SENTINEL=True` |
| NSIS reinstall after uninstall | Clean target dir | **PASS** | `exit 0`; `EXE_EXISTS=True` |
| Installed launch outside repo (isolated `NEXUS_ROOT`) | `%TEMP%\nexus-qa-isolated-ws` | **PASS** | `PID=16276`, `RSS=39.8 MB`, title `NEXUS Studio`; created `images,logs,virtual-machines` |
| Installed close & reopen | Same isolated workspace | **PASS** | Reopened cleanly (`PID=30068`) |
| Direct release binary launch (`$env:TEMP` cwd) | `nexus-studio-tauri.exe` | **PASS** | `PID=5192`, `RSS=39.6 MB`, WebView2 `123.4 MB` + `subst.exe` `2.7 MB` (total idle ≈ `165.7 MB`) |
| MSI SHA-256 verification | `NEXUS Studio_1.1.0_x64_en-US.msi` | **PASS** | `5,472,256 B`, matches `SHA256SUMS.txt` and `release-manifest.json` |
| MSI payload extraction (`msiexec /a`) | Extracted temp dir | **PASS** | `exit 0`; `PFiles\NEXUS Studio\nexus-studio-tauri.exe` (`15,562,752 B`) |
| MSI non-admin silent install (`msiexec /i /qn`) | Current user session | **BLOCKED** | `exit 1603`, `Error 1925`: requires Administrator privileges (`ALLUSERS=1`) |
| MSI elevated install / upgrade / uninstall | Machine-wide (`Program Files`) | **NOT TESTED** | Non-elevated validation session |
| Interactive Setup Wizard & 8-screen GUI click-through | WebView2 UI | **NOT TESTED** | Headless automation; UI contract-tested via `contracts.mjs` (`6/6`) |
| Authenticode code signing | Both installers & EXEs | **NOT TESTED** | Unsigned local builds (no paid EV code-signing certificate) |

## Exact Artifact Checksums

| Artifact | Size (bytes) | Independent SHA-256 | Match |
|---|---:|---|---|
| `apps/studio/src-tauri/target/release/bundle/nsis/NEXUS Studio_1.1.0_x64-setup.exe` | `3,754,547` | `439018008a864f1ebd563729a557f065b1cdde317dded383953e238995d29fd3` | **PASS** |
| `apps/studio/src-tauri/target/release/bundle/msi/NEXUS Studio_1.1.0_x64_en-US.msi` | `5,472,256` | `48aab762ac42e2956a940a34aa70ce42c84e65cb03fd24508365bbe598614403` | **PASS** |
| `apps/studio/src-tauri/target/release/nexus-studio-tauri.exe` | `15,562,752` | `5a98a5fd7adde1d1d21955e4c761fc9cc1bd3a95fedafd6d2a26ccb81b257c4e` | **PASS** |

## `discover_workspace_root()` Verification

Inspected directly in `crates/nexus-core/src/lib.rs` (lines 935–988). Actual resolution order matches `docs/INSTALL_GUIDE.md`:

1. `NEXUS_ROOT` environment variable (if directory exists).
2. Ancestors of `current_dir()` and `current_exe().parent()` containing `configurations/nexus.default.toml`.
3. `%LOCALAPPDATA%\NEXUS\workspace.txt` pointer file (if directory exists).
4. `N:\NEXUS` (if `configurations/nexus.default.toml` exists).
5. `%LOCALAPPDATA%\NEXUS\workspace` (auto-created per-user fallback).

No runtime dependency on Antigravity, a dev terminal, or Vite (`localhost:1420`) exists.

## Findings & Documentation Discrepancies

1. **WiX MSI `ALLUSERS=1` vs NSIS `currentUser`:** `apps/studio/src-tauri/tauri.conf.json` configures `windows.nsis.installMode = "currentUser"`, which installs cleanly without elevation. There is no WiX per-user override, so the `.msi` defaults to per-machine (`ALLUSERS=1`) and fails non-admin silent installs with `1603` / `Error 1925`. `docs/INSTALL_GUIDE.md` should clarify that the MSI requires Administrator elevation.
2. **Transient first-launch timing observation:** In an initial single-shot launch immediately after NSIS install (`task-1733`), the spawned process exited `0` before the window check. Reproducible clean retries (`task-1742`) launched and reopened reliably (`PID=16276`, `PID=30068`).
3. **No in-UI workspace picker:** Installed users who wish to override the auto-detected workspace must set `NEXUS_ROOT` or write `%LOCALAPPDATA%\NEXUS\workspace.txt` manually.
