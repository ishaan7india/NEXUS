# NEXUS v1.1.1 — Security & Hardening Audit Report

**Baseline Audited:** `v1.1.0-nexus` (`0e6c769`, branch `master`)  
**Scope:** Static source scan, Tauri capability/CSP review, networking bounds, offline `rootfs.ext4` credential audit, package integrity, and CLI safety guards.  
**Credential Hygiene:** No passwords, password hashes, tokens, or private keys were printed, logged, or committed during this audit.

## Summary Matrix

| Area | Check | Status | Evidence |
|---|---|---|---|
| Source secret scan | `crates/*/src/*.rs`, `apps/studio/src-tauri/src/*.rs`, `operating-systems/nexus-os/src/*/*.c` | **PASS** | `SECURITY_HITS=0` (SHA-crypt literals, PEM keys, `0.0.0.0` `hostfwd`) |
| NEXUS OS `0.4.0` root auth | Offline `debugfs` on `images/nexus-os/0.4.0/rootfs.ext4` | **PASS** | `ROOT_04=VALID_SHA512 len=106` (hash value never displayed) |
| NEXUS OS `0.4.0` `nexus` user | Offline `debugfs` `/etc/shadow` | **PASS** | `NEXUS_04=LOCKED_OK` (no passwordless login) |
| NEXUS OS `0.4.0` SSH | Offline `debugfs` `/etc/init.d` | **PASS** | `SSH_04=DISABLED_OK` (no `dropbear` / `sshd`) |
| NEXUS OS `nexus-pkg` tamper rejection | `test_03.sh` on Buildroot `output/images/rootfs.ext4` (`0.4.0`) | **PASS** | `TAMPER_REJECTED_OK`; `hello-nexus-1.0.0.nxp` & `nexus-sysmon-1.0.0.nxp` verified |
| Key guest binaries | Offline `debugfs stat` on `images/nexus-os/0.4.0/rootfs.ext4` | **PASS** | `nexus-powerd` (`0755`, `13,616 B`), `nexus-shell` (`0755`, `18,816 B`), `nexus-pkg` (`0755`, `8,651 B`) |
| QMP & serial socket binding | `crates/nexus-vm/src/args.rs`, `process.rs`, `nexus_os_ops.rs` | **PASS** | Strictly bound to `127.0.0.1` |
| Port forwarding bounds | `crates/nexus-vm/src/args.rs` (`PortForwardRule`) | **PASS** | `hostfwd={proto}:127.0.0.1:{host_port}-:{guest_port}`; rejects `host_port < 1024` and `guest_port == 0` |
| Shell command invocation | `crates/*/src/*.rs` | **PASS** | Zero `Command::new("cmd"|"powershell"|"sh")` in production crates |
| SQL query parameterization | `crates/*/src/*.rs` | **PASS** | Zero SQL string interpolation; `format!` hits are human-readable activity log strings passed as bound parameters |
| Comma / argument injection | `crates/nexus-vm/src/args.rs` | **PASS** | Rejects commas in disk and serial log paths; unit tests `rejects_comma_in_disk_path` and `binds_port_forwards_strictly_to_loopback_and_rejects_privileged` pass |
| Path traversal & manifest safety | `crates/nexus-storage`, `crates/nexus-os-manager` | **PASS** | `blocks_path_traversal` and `rejects_path_traversal_in_manifest_artifact` pass |
| Destructive CLI guard | `nexus vm delete vm-09822b8065` (without `--yes`) | **PASS** | Refused with `exit 1` (`explicit confirmation required`) |
| Invalid VM ID guard | `nexus vm status vm-does-not-exist` | **PASS** | Refused with `exit 1` (`device 'vm-does-not-exist' not found`) |
| Tauri capability least privilege | `apps/studio/src-tauri/capabilities/default.json` | **PASS** | Grants `core:default` only; no shell or arbitrary fs plugins exposed to WebView2 |
| Tauri CSP | `apps/studio/src-tauri/tauri.conf.json` | **PASS** | `default-src 'self'; img-src 'self' data:; style-src 'self' 'unsafe-inline'; frame-src 'self' http://localhost:* http://127.0.0.1:*` |
| Code signing | Windows EXEs & installers | **NOT TESTED** | Unsigned local builds (no paid EV code-signing certificate) |

## Detailed Observations

1. **No High or Critical Security Findings:** Static scans, capability inspection, offline guest rootfs verification, and runtime CLI refusal tests all passed with zero defects.
2. **Loopback Isolation:** Neither QMP, PL011 serial TCP sockets, nor user-mode `hostfwd` rules bind to `0.0.0.0` or LAN interfaces.
3. **Interactive Serial Password Entry:** NEXUS Studio's Console command input is not a no-echo PTY; users logging into `NEXUS OS 0.2.0+` over serial should continue using a private no-echo TCP terminal client against the VM's localhost `serial_port` (already documented in `docs/INSTALL_GUIDE.md` and `docs/KNOWN_ISSUES.md`).
4. **Unsigned Binaries:** Windows SmartScreen will display an "Unknown publisher" prompt until an Authenticode certificate is acquired. No paid certificates were purchased in accordance with release rules.
