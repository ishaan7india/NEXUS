# NEXUS v1.1.0 — Manual GUI Acceptance Checklist

**Target Release:** `v1.1.0-nexus` (`0e6c769`)  
**Overall Status:** **PENDING MANUAL VERIFICATION**  
> All items below require interactive desktop click-through in **NEXUS Studio** (`nexus-studio-tauri.exe`). Automated backend tests (`cargo test --workspace` 53/53, `nexus-studio-tauri` 2/2) and frontend contract tests (`apps/studio/tests/contracts.mjs` 6/6) have passed, and the installed app launches outside the repository — but none of the interactive GUI items below are marked passed until verified by a human operator.

**Test Environment (record before starting):**
- Date / Tester: `___________________`
- Install source: `[ ] NSIS currentUser`  `[ ] Elevated MSI (ALLUSERS=1)`  `[ ] Direct release EXE`
- Windows version / Free host RAM: `___________________`
- Workspace path (`NEXUS_ROOT` / auto-detected): `___________________`

---

## 1. First-Run Wizard (`SetupWizardPage.tsx`)
- [ ] **PENDING** — Wizard appears automatically on a fresh workspace (before completing first run).
- [ ] **PENDING** — Clearly states that **no dependencies are downloaded automatically**.
- [ ] **PENDING** — Clicking **Continue to NEXUS Studio** advances to the main shell and does not re-open the wizard on next launch.
- [ ] **PENDING** — Close and reopen NEXUS Studio: first-run completion state persists.

## 2. Host Diagnostics
- [ ] **PENDING** — Host CPU, total/free RAM, and storage metrics render realistic non-empty values.
- [ ] **PENDING** — QEMU & `qemu-img` status accurately reflects installed availability (`PASS` or exact remediation command).
- [ ] **PENDING** — WHPX status accurately explains x86_64 Android acceleration vs ARM64 TCG emulation.
- [ ] **PENDING** — Android SDK, Emulator, ADB, and OpenJDK 17 detection matches `nexus android doctor`.
- [ ] **PENDING** — NEXUS OS exported releases (`0.1.0`–`0.4.0`) and WSL2 status report accurately.
- [ ] **PENDING** — Re-running diagnostics from **Settings → Setup Diagnostics** refreshes values cleanly without freezing.

## 3. Dashboard (`DashboardPage.tsx`)
- [ ] **PENDING** — All summary cards populate from live backend data (host RAM, CPU, storage, device/VM counts, running VMs).
- [ ] **PENDING** — No placeholder or fabricated runtime metrics appear.
- [ ] **PENDING** — Navigation links/cards route to the corresponding sections without console errors.

## 4. My Devices (`DevicesPage.tsx`)
- [ ] **PENDING** — All 5 preserved VMs (`NEXUS-OS-BEACON-01`, `NEXUS-OS-ATLAS-01`, `NEXUS-OS-FOUNDATIONS-01`, `NEXUS-OS-GENESIS-01`, `NEXUS-LINUX-01`) appear with accurate arch, RAM, vCPU, and `STOPPED` state.
- [ ] **PENDING** — Action buttons (Start, Stop, Inspect, Console, Delete) respond cleanly; Delete requires explicit confirmation.
- [ ] **PENDING** — **Do not delete preserved VMs** during acceptance testing; use a disposable VM for destructive tests.

## 5. Create Device (`CreateDevicePage.tsx`)
- [ ] **PENDING** — Step-by-step guided workflow progresses cleanly across OS, architecture, hardware, storage, and review steps.
- [ ] **PENDING** — Only genuinely bootable OS options are presented as bootable; simulators are clearly labeled as simulators.
- [ ] **PENDING** — Creating a disposable `NEXUS OS 0.4.0 (Beacon)` VM provisions an isolated writable disk copy without modifying golden `images/nexus-os/0.4.0/rootfs.ext4`.
- [ ] **PENDING** — Invalid inputs (empty name, unsafe RAM allocation) display clear inline error messages.

## 6. OS Library (`OsLibraryPage.tsx`)
- [ ] **PENDING** — Displays NEXUS OS `0.1.0` (Genesis), `0.2.0` (Foundations), `0.3.0` (Atlas), and `0.4.0` (Beacon) with accurate metadata and checksum verification actions.
- [ ] **PENDING** — Alpine Linux `3.25.1` (ARM64) and Android 15 (API 35) show accurate availability status.
- [ ] **PENDING** — iOS and KaiOS entries explicitly display **Simulator Only** labels (never genuine OS execution).
- [ ] **PENDING** — Verify button confirms SHA-256 integrity and surfaces accurate results.

## 7. Device Details (`DeviceDetailsPage.tsx`)
- [ ] **PENDING** — Displays VM identity, OS, CPU/RAM/disk configuration, lifecycle state, `shutdown_kind`, and `guest_ip` (when leased via `udhcpc`).
- [ ] **PENDING** — Snapshot list/create/restore controls work on a disposable VM (skip modifying preserved golden VMs).
- [ ] **PENDING** — Export/import bundle controls work or surface clear errors for invalid paths.

## 8. Console (`ConsolePage.tsx`)
- [ ] **PENDING** — Displays live/recent serial log output from a running or stopped VM.
- [ ] **PENDING** — Clear log action requires explicit confirmation.
- [ ] **PENDING** — Security notice reminds users **not** to enter passwords into Studio's Console command input (use a private no-echo TCP terminal client against localhost `serial_port`).

## 9. Settings (`SettingsPage.tsx`)
- [ ] **PENDING** — Loads current configuration values (`nexus.local.toml` / defaults) accurately.
- [ ] **PENDING** — Saving a harmless setting persists across closing and reopening NEXUS Studio.
- [ ] **PENDING** — **Setup Diagnostics** button re-opens First-Run Diagnostics cleanly.

## 10. Android Diagnostics (`AndroidPage.tsx`)
- [ ] **PENDING** — Displays `NEXUS_Android_35` (`API 35`, `x86_64`, `2048 MB`, `STOPPED`).
- [ ] **PENDING** — Displays host RAM safety warning when free host RAM is tight for the 2048 MB AVD + overhead.
- [ ] **PENDING** — Android doctor checks match CLI output (`nexus android doctor`).
- [ ] **PENDING** — *(Optional if ≥3 GB host RAM free)* Live start/boot/ADB/stop cycle of `NEXUS_Android_35` succeeds cleanly.

## 11. VM Start, Pause, Resume & Stop Controls *(Use Disposable `0.4.0` VM Only)*
- [ ] **PENDING** — **Start:** Transitions cleanly to running and then `booted` after serial boot marker detection.
- [ ] **PENDING** — **Pause:** QMP pause updates displayed state to `paused`.
- [ ] **PENDING** — **Resume:** QMP resume returns displayed state to `booted`.
- [ ] **PENDING** — **Stop (`0.4.0` Beacon):** Triggers genuine QMP `system_powerdown`, writes `STOP` to boot history, and displays `"graceful"` shutdown kind.
- [ ] **PENDING** — **Stop (`0.3.0` / Alpine live ISO):** Falls back honestly after `25s` timeout and displays `"forced"` shutdown kind.
- [ ] **PENDING** — **Delete disposable VM:** Confirmed deletion removes both VM entry and disposable disk cleanly.

## 12. Error States & Recovery Messages
- [ ] **PENDING** — Launching a VM when free host RAM is insufficient displays an accurate warning or refusal without silently increasing/lowering RAM.
- [ ] **PENDING** — Attempting destructive actions without confirmation is blocked cleanly.
- [ ] **PENDING** — Corrupt/missing `runtime.json` on a disposable VM recovers to `stopped` without deleting the virtual disk or crashing the UI.
- [ ] **PENDING** — UI displays structured backend error messages (no raw blank screen or silent failure).

## 13. Simulator Honesty Check *(Quick Sanity)*
- [ ] **PENDING** — `IosSimulatorPage.tsx` clearly states it is a UI development simulator, **not** genuine Apple iOS.
- [ ] **PENDING** — `KaiOsSimulatorPage.tsx` clearly states it is a feature-phone development simulator, **not** genuine Gecko KaiOS.
- [ ] **PENDING** — Localhost preview iframe respects CSP (`http://localhost:*` / `http://127.0.0.1:*`).
