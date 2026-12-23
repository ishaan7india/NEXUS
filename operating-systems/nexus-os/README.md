# NEXUS OS (Milestone 5)

Original ARM64 mobile operating system based on the Linux kernel (`6.18.7-nexus`), `glibc`, and BusyBox init, built out-of-tree via Buildroot `2026.02.3` (`br2-external/`).

## Releases & Status

- **0.1.0 (Genesis — M5.2)**: `TESTED` — preserved untouched under `br2-external/board/nexus/qemu-arm64-virt/`, `configs/nexus_qemu_arm64_virt_defconfig`, and exported `N:\NEXUS\images\nexus-os\0.1.0\`.
- **0.2.0 (Foundations — M5.3)**: `IN_PROGRESS` — Stage 0 (`build-nexus-os.sh`), Stage 1 (persistent `/var/lib/nexus/log/` & bounded rotation), and Stage 2 (auth, `nexus` user, core services, `standard`/`dev` configs) complete and isolated-tested; **not yet built or booted**.

## Authentication & Profiles (`0.2.0`)

- **Non-root user (`nexus`)**: UID/GID `1000`, home `/home/nexus` (`0750`), shell `/bin/sh`, no admin/sudo privileges, password `!` (locked until provisioned by `root` via `passwd nexus`).
- **Administrative account (`root`)**: Kept separate.
- **SSH / Dropbear / OpenSSH**: Disabled by default in both profiles (`# BR2_PACKAGE_DROPBEAR is not set`, `# BR2_PACKAGE_OPENSSH is not set`).
- **Standard profile** (`nexus_qemu_arm64_virt_0_2_defconfig`, default):
  - Placeholder `BR2_TARGET_GENERIC_ROOT_PASSWD="*"` in Git.
  - `post-build.sh` **fails closed** unless a valid `$5$` (SHA-256) or `$6$` (SHA-512) crypt hash is supplied via `NEXUS_ROOT_PASSWORD_HASH_FILE` (preferred) or `NEXUS_ROOT_PASSWORD_HASH`.
  - Rejects empty strings, cleartext passwords, and MD5 (`$1$`). Never echoes credentials.
- **Development profile** (`nexus_qemu_arm64_virt_0_2_dev_defconfig`, explicit `--profile dev` opt-in):
  - Clearly labelled `0.2.0-dev (ARM64 DEVELOPMENT)` in `/etc/os-release`, `/etc/issue`, `/etc/motd`, and `manifest.json` (`build_profile: "dev"`).
  - Keeps `root` locked (`!`) unless `NEXUS_DEV_ALLOW_PASSWORDLESS_ROOT=1` is also explicitly set.

### Provisioning Root Credentials Safely (Without Exposing Secrets)
Generate a SHA-512 hash inside WSL2 into a local file outside Git (e.g., mode `0600`):
```bash
umask 077
# Prompts without echoing the password; never pass secrets on the CLI.
openssl passwd -6 > "$HOME/.config/nexus-os-root.hash"
NEXUS_ROOT_PASSWORD_HASH_FILE="$HOME/.config/nexus-os-root.hash" \
  bash operating-systems/nexus-os/scripts/build-nexus-os.sh --profile standard
```
Never commit `.hash` files or real credentials to Git.

## Core Services (`0.2.0`)

- **`/usr/bin/nexus-config`**: Persistent key-value config under `/var/lib/nexus/config/system.conf` (`0644`, root-writable, non-root readable). Commands: `get`, `set`, `list`, `validate`, `path`. Strict key allowlist, rejects shell metacharacters, **never uses `eval` or shell sourcing**, atomic `.tmp.$$` + `chmod` + `mv`.
- **`/usr/bin/nexus-health`**: Lightweight health reporter (`os`, `kernel`, `uptime`, `memory`, `rootfs`, `storage`, `boot`, `logging`, `config`). Exit codes: `0` `HEALTHY`, `1` `DEGRADED` (`WARN`/`UNKNOWN`), `2` `CRITICAL` (`FAIL`). Unreadable metrics report `UNKNOWN` (never `OK`).
- **`/usr/bin/nexus-info`**: Extends Stage 1 overview with configuration summary and core service availability (never reads `/etc/shadow` or private data).
- **`/usr/bin/nexus-log-rotate`**: Bounded POSIX rotator for `/var/lib/nexus/log/` (`boot.log` 64 KiB×5, `boot-history.log` 32 KiB×3, `current-boot.log` 16 KiB).
- **Graceful shutdown (`S20nexus-identity stop`)**: Uses `/run/nexus-shutdown.lock` for idempotency, records `state=stopping` and a single `STOP` entry in persistent logs, and flushes with `sync` before `/etc/inittab` unmounts read-only.
