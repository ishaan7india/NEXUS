# NEXUS v1.1.1 — Independent Release Validation Summary

**Validated Release:** `v1.1.0-nexus` (`0e6c769`, branch `master`)  
**Repository:** `N:\NEXUS` (`subst` → `C:\NEXUS`, Git root `C:/NEXUS/NEXUS`)  
**Decision:** **`v1.1.0-nexus` PASSED independent validation with documented non-blocking limitations.** No runtime defect required a code change, so no `v1.1.1-nexus` patch tag was created; `v1.1.0-nexus` remains the active release tag.

## Related Reports
- [INSTALLER_VALIDATION.md](file:///N:/NEXUS/docs/INSTALLER_VALIDATION.md) — NSIS/MSI verification, installed-app independence, `discover_workspace_root()` audit
- [VM_LIFECYCLE_VALIDATION.md](file:///N:/NEXUS/docs/VM_LIFECYCLE_VALIDATION.md) — `0.4.0`, `0.3.0`, Alpine `3.25.1`, and crash-recovery results
- [SECURITY_AUDIT_v1.1.1.md](file:///N:/NEXUS/docs/SECURITY_AUDIT_v1.1.1.md) — secret scan, offline `0.4.0` shadow/SSH audit, Tauri capabilities, CSP, network bounds

## 16-Item Consolidated Validation Matrix

| # | Area | Status | Key Evidence |
|---|---|---|---|
| 1 | Repo, branch & tag integrity | **PASS** | `N:\ => C:\NEXUS`, `C:/NEXUS/NEXUS`, `master`, `0e6c769` = exact match `v1.1.0-nexus`, clean tree at start; all prior tags preserved |
| 2 | Independent SHA-256 release audit (12 files) | **PASS** | 12/12 files re-hashed with `Get-FileHash -Algorithm SHA256` — all match (installers, Studio EXE, CLI EXE, NEXUS OS `0.1.0`–`0.4.0` `Image` & `rootfs.ext4`) |
| 3 | `release-manifest.json` completeness | **PASS** (minor note) | All hashes match; minor omission: `cli_binary.size_bytes` (`6,136,320`) is absent |
| 4 | NSIS installer lifecycle | **PASS** | Silent install, HKCU registry, upgrade/reinstall (sentinel preserved), uninstall (sentinel preserved), reinstall after uninstall all `exit 0` |
| 5 | MSI installer lifecycle | **BLOCKED** | Non-admin `msiexec /i /qn` fails `exit 1603` / `Error 1925` (`ALLUSERS=1` requires elevation). `msiexec /a` payload extraction **PASS** (`15,562,752 B` EXE) |
| 6 | Installed-app independence (`NEXUS_ROOT` isolation) | **PASS** | Launched outside repo with no Vite/terminal (`PID=16276`, `RSS=39.8 MB`), created isolated workspace dirs, reopened (`PID=30068`). Direct launch `RSS=39.6 MB` (+ WebView2 `123.4 MB`) |
| 7 | First-run diagnostics & Studio UI | **NOT TESTED** (GUI) | Backend `first_run_check` unit-tested & `contracts.mjs` (`6/6`) **PASS**; interactive GUI click-through on Setup Wizard & 8 screens not executed headlessly |
| 8 | NEXUS OS `0.4.0` (Beacon) lifecycle & QMP shutdown | **PASS** | Disposable `QA-BEACON-DISP`: 2× boot, `RSS=176.3 MB`, pause/resume, `guest_ip=10.0.2.15`, genuine QMP `graceful=True` (`7.1s`, `shutdown_kind=graceful`) |
| 9 | NEXUS OS `0.3.0` (Atlas) lifecycle & `nexus-pkg` | **PASS** | Disposable `QA-ATLAS-DISP`: honest `graceful=False` (`forced`); `test_03.sh` verified `.nxp` install/remove/`TAMPER_REJECTED_OK` |
| 10 | Alpine Linux `3.25.1` ARM64 lifecycle & ISO hash | **PASS** | ISO SHA-256 matched; disposable `QA-ALPINE-DISP` booted to `Welcome to Alpine Linux 3.25` / `localhost login:` (`RSS=328.9 MB`), honest `forced` stop (`28s`) |
| 11 | Crash & stale-state recovery | **PASS** | Corrupt JSON → `stopped`; stale PID `999999` → `host_terminated`; missing `runtime.json` → `stopped`; disk preserved in all 3 cases |
| 12 | Android SDK, WHPX & AVD regression | **PASS** (doctor/AVD) / **NOT TESTED** (live boot) | `android doctor` **PASS** (SDK, JDK 17, Emulator `37.3.10`, ADB `1.0.41`, x86_64 image, WHPX); `NEXUS_Android_35` intact `STOPPED` with honest RAM warning; live API 35 re-boot skipped |
| 13 | CLI/IPC guards & `nexus os nexus-os --verify` | **PASS** | Bad VM ID → `exit 1`; unconfirmed delete → `exit 1`; `nexus-os --verify` 4/4 verified (`checksums_checked=true`); `50` Tauri IPC commands registered |
| 14 | Security, offline shadow & SSH audit | **PASS** | `SECURITY_HITS=0`; `ROOT_04=VALID_SHA512`, `NEXUS_04=LOCKED_OK`, `SSH_04=DISABLED_OK`; least-privilege `core:default`, loopback-only `127.0.0.1` |
| 15 | Full automated regression suites | **PASS** | `cargo test --workspace`: **53/53** (`exit 0`, 0 warnings); `nexus-studio-tauri` `cargo test`: **2/2** (`exit 0`); `contracts.mjs`: **6/6** (`exit 0`) |
| 16 | Existing asset preservation & code signing | **PASS** (assets) / **NOT TESTED** (signing) | All 5 VMs (`vm-09822b8065`, `vm-e8047fff60`, `vm-e8a9640c5a`, `vm-c72f79a4f0`, `vm-d19af0ac10`), `NEXUS_Android_35`, and golden images `0.1.0`–`0.4.0` intact; binaries unsigned (no paid EV cert) |

## Verified Release Checksums (12/12 Match)

| Artifact | Size (bytes) | SHA-256 |
|---|---:|---|
| `apps/studio/src-tauri/target/release/bundle/nsis/NEXUS Studio_1.1.0_x64-setup.exe` | `3,754,547` | `439018008a864f1ebd563729a557f065b1cdde317dded383953e238995d29fd3` |
| `apps/studio/src-tauri/target/release/bundle/msi/NEXUS Studio_1.1.0_x64_en-US.msi` | `5,472,256` | `48aab762ac42e2956a940a34aa70ce42c84e65cb03fd24508365bbe598614403` |
| `apps/studio/src-tauri/target/release/nexus-studio-tauri.exe` | `15,562,752` | `5a98a5fd7adde1d1d21955e4c761fc9cc1bd3a95fedafd6d2a26ccb81b257c4e` |
| `target/release/nexus.exe` | `6,136,320` | `8886e650f02cab45d5cd37c064d16eb3dfdfb585cf699d67418e8a21f9fafb4c` |
| `images/nexus-os/0.1.0/Image` | `13,236,736` | `4e5177bfe740f9938d5ef7e5ffcd1a7ec1185eb57b750f436da229c75f1633ba` |
| `images/nexus-os/0.1.0/rootfs.ext4` | `268,435,456` | `e412723e4d5b09bf7f28cbb8dfcee92bb7a1fcfbab2a3b3f76424a0461a8db61` |
| `images/nexus-os/0.2.0/Image` | `13,236,736` | `4e5177bfe740f9938d5ef7e5ffcd1a7ec1185eb57b750f436da229c75f1633ba` |
| `images/nexus-os/0.2.0/rootfs.ext4` | `268,435,456` | `4a1573112be9887cfa66d9e5a7874472a31975a9a11717873dfda0352735252d` |
| `images/nexus-os/0.3.0/Image` | `13,236,736` | `4e5177bfe740f9938d5ef7e5ffcd1a7ec1185eb57b750f436da229c75f1633ba` |
| `images/nexus-os/0.3.0/rootfs.ext4` | `268,435,456` | `08baccca53a41f1986685a5e4f9a1cff677195bd1dc53e2e76f80b5099e735f5` |
| `images/nexus-os/0.4.0/Image` | `13,238,784` | `1871acbd9ec68af9faa979c379877cb15392f34c0d6a148c400034752780b056` |
| `images/nexus-os/0.4.0/rootfs.ext4` | `268,435,456` | `74271cc7186b94c14d6b5ef5c61cc7b4c7f3a239199bb25e1ea211da8bd3a94c` |

## Follow-Up Backlog (Non-Blocking)
1. Clarify in `docs/INSTALL_GUIDE.md` that `.msi` requires Administrator elevation (`ALLUSERS=1`), while NSIS `x64-setup.exe` is `currentUser`.
2. Add `cli_binary.size_bytes` (`6136320`) in the next release manifest.
3. Optional: add an in-UI workspace folder picker in Settings (to write `%LOCALAPPDATA%\NEXUS\workspace.txt`).
4. Optional: detach stdout/stderr pipe handles cleanly when spawning QEMU under PowerShell 5.1 pipeline capture (`$out = & nexus.exe vm start ...`).
5. Optional: run an elevated MSI install/upgrade/uninstall check and an interactive GUI click-through on a human desktop session.
