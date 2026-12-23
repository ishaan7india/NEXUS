# NEXUS v1.1.1 — VM Lifecycle & Crash Recovery Validation

**Baseline Validated:** `v1.1.0-nexus` (`0e6c769`, branch `master`)  
**Engine:** QEMU `11.2.0` (`qemu-system-aarch64.exe`, TCG software emulation on x86_64 Windows 11)  
**Test Isolation:** All destructive lifecycle and crash-recovery checks ran strictly on disposable VMs deleted afterward (`--yes --delete-disk`). All 5 preserved VMs and `NEXUS_Android_35` remained untouched and `STOPPED`.

## Lifecycle Test Matrix

| Guest Profile | Disposable Test ID | Boot Verified | Host RSS | QMP Pause/Resume | Stop Result | `shutdown_kind` | Cleanup | Status |
|---|---|---|---|---|---|---|---|---|
| NEXUS OS `0.4.0` (Beacon) | `QA-BEACON-DISP` (`vm-d007dbf549`) | 2× (`boot_count=1`, `boot_count=2`; `guest_ip=10.0.2.15`) | `176.3 MB` | `paused` → `booted` | `graceful=True` (`7.1s`) | `graceful` | Deleted (`--yes --delete-disk`) | **PASS** |
| NEXUS OS `0.3.0` (Atlas) | `QA-ATLAS-DISP` (`vm-d7c67bd2d4`) | 1× (`boot_count=1`) | — | — | `graceful=False` | `forced` (predates `nexus-powerd`) | Deleted (`--yes --delete-disk`) | **PASS** |
| Alpine Linux `3.25.1` (ARM64) | `QA-ALPINE-DISP` (`vm-2e3bda54d8`) | 1× (`Welcome to Alpine Linux 3.25` / `localhost login:`) | `328.9 MB` | — | `graceful=False` (`28s` w/ `25s` QMP timeout) | `forced` (live ISO lacks `KEY_POWER` handler) | Deleted (`--yes --delete-disk`) | **PASS** |
| Preserved `NEXUS-OS-BEACON-01` | `vm-d19af0ac10` | Prior v1.1.0 2× graceful + `e2fsck -fn` clean (`510/65536 files`) | — | — | Preserved `STOPPED` | — | Preserved | **PASS** |
| Android 15 (API 35) AVD | `NEXUS_Android_35` | `android doctor` + `avd list/inspect` PASS; live API 35 re-boot skipped (free RAM fluctuated `2.3–4.4 GB`) | — | — | Preserved `STOPPED` | — | Preserved | **NOT TESTED** (live re-boot in v1.1.1; verified in M4) |

## Crash & Stale-State Recovery (`vm-d007dbf549` before deletion)

| Fault Scenario | Injected State | Observed Recovery | Disk Preserved | Status |
|---|---|---|---|---|
| Corrupt `runtime.json` | Truncated JSON (`{truncated-corrupt`) | Logged `WARN`, recovered `state=stopped` | `True` | **PASS** |
| Stale PID | `pid: 999999`, `state: running` | Reconciled `state=stopped`, `shutdown_kind=host_terminated` | `True` | **PASS** |
| Missing `runtime.json` | File deleted | Recovered `state=stopped` | `True` | **PASS** |

## Alpine `3.25.1` Exact Evidence (`vm-2e3bda54d8`)

- **ISO SHA-256:** `cf1d3e11b10a910f56c09f5c72209f895ad568cc1bf05518958c3d1675bd4ebd` (matches `alpine-virt-3.25.1-aarch64.iso.sha256`)
- **Guest Kernel:** `Linux 7.3.9-0-virt on aarch64 (/dev/ttyAMA0)`
- **Observed `runtime.json` after stop:**
  - `started_at`: `2026-12-23T18:52:15.574724400Z`
  - `boot_detected_at`: `2026-12-23T18:55:19.332783800Z`
  - `stopped_at`: `2026-12-23T18:55:44.950263200Z`
  - `boot_evidence`: `"Welcome to Alpine Linux 3.25"`
  - `shutdown_graceful`: `false`
  - `shutdown_kind`: `"forced"`

## Observations

1. **Honest Shutdown Reporting:** Only guests with a real PL061 GPIO `KEY_POWER` listener (`NEXUS OS 0.4.0` Beacon via `nexus-powerd`) report `shutdown_kind: "graceful"`. Guests without it (`0.3.0` Atlas and Alpine `3.25.1` live ISO) wait out the `25s` QMP timeout and honestly report `shutdown_kind: "forced"`.
2. **PowerShell 5.1 Stdout-Pipe Capture Caveat:** Capturing stdout via `$out = & nexus.exe vm start ...` in PowerShell 5.1 can block waiting on inherited handles while the detached QEMU child remains alive (observed in both `task-1747` and `task-1820`). Running `nexus.exe vm start` without PowerShell pipeline capture returns promptly after launch; this is a CLI/PowerShell handle-inheritance nuance rather than a VM boot defect.
3. **Interactive Graphical QEMU Window:** `nexus-shell` framebuffer rendering (`1024×600` PPM) was verified in `v1.0.0-nexus`; interactive `gtk`/`sdl` window click-through remains `NOT TESTED` in this headless session.
