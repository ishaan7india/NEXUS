#!/usr/bin/env bash
# Reproducible incremental Buildroot wrapper for NEXUS OS (ARM64 QEMU virt).
#
# Key guarantees:
# - Incremental by default (never runs `make clean` unless `--clean` is passed).
# - Automatically pre-builds `host-libopenssl` with BR2_JLEVEL=1 when unstamped
#   to avoid the OpenSSL 3.6.2 parallel-install race (`archive has no index`).
# - Refuses to build as root unless `--allow-root` is explicitly supplied.
# - Verifies output `manifest.json` sizes and SHA-256 checksums after build.
# - Never modifies `N:\NEXUS\images\nexus-os\` (export is a separate explicit step).

set -euo pipefail

# Sanitize PATH so Windows interop entries containing spaces (e.g. "Program Files")
# never trip Buildroot's dependencies.mk check (fixes Known Issue #21).
export PATH="/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin"

BUILDROOT_DIR="${NEXUS_BUILDROOT_DIR:-${HOME}/nexus-build/buildroot}"
OUTPUT_DIR="${NEXUS_OUTPUT_DIR:-${HOME}/nexus-build/output}"
LOG_DIR="${NEXUS_LOG_DIR:-${HOME}/nexus-build/logs}"
BR2_EXTERNAL_PATH="${NEXUS_BR2_EXTERNAL:-/mnt/c/NEXUS/NEXUS/operating-systems/nexus-os/br2-external}"
PROFILE="standard"
DEFCONFIG=""
JLEVEL="${NEXUS_JLEVEL:-4}"
DRY_RUN=0
VERIFY_ONLY=0
DO_CLEAN=0
SKIP_DEFCONFIG=0
ALLOW_ROOT=0

usage() {
  cat <<'EOF'
Usage: build-nexus-os.sh [options]

Options:
  --profile standard|dev   Build profile (default: standard; authenticated config)
  --defconfig NAME         Override Buildroot defconfig name
  --jlevel N               Parallel make jobs (default: 4)
  --skip-defconfig         Skip reloading defconfig before incremental make
  --verify-only            Verify existing output/images/manifest.json checksums only
  --dry-run                Validate inputs and print planned commands without building
  --clean                  Explicitly run `make clean` before building (NOT default)
  --allow-root             Allow running as uid 0 (not recommended)
  -h, --help               Show this help
EOF
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --profile)
      PROFILE="${2:-}"
      shift 2
      ;;
    --defconfig)
      DEFCONFIG="${2:-}"
      shift 2
      ;;
    --jlevel)
      JLEVEL="${2:-}"
      shift 2
      ;;
    --skip-defconfig)
      SKIP_DEFCONFIG=1
      shift
      ;;
    --verify-only)
      VERIFY_ONLY=1
      shift
      ;;
    --dry-run)
      DRY_RUN=1
      shift
      ;;
    --clean)
      DO_CLEAN=1
      shift
      ;;
    --allow-root)
      ALLOW_ROOT=1
      shift
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    *)
      echo "error: unknown option '$1'" >&2
      usage >&2
      exit 2
      ;;
  esac
done

case "$PROFILE" in
  standard)
    DEFAULT_DEFCONFIG="nexus_qemu_arm64_virt_0_2_defconfig"
    ;;
  dev)
    DEFAULT_DEFCONFIG="nexus_qemu_arm64_virt_0_2_dev_defconfig"
    ;;
  *)
    echo "error: invalid --profile '$PROFILE' (expected 'standard' or 'dev')" >&2
    exit 2
    ;;
esac

export NEXUS_BUILD_PROFILE="$PROFILE"

if [[ -z "$DEFCONFIG" ]]; then
  DEFCONFIG="$DEFAULT_DEFCONFIG"
fi

if ! [[ "$JLEVEL" =~ ^[1-9][0-9]*$ ]]; then
  echo "error: invalid --jlevel '$JLEVEL' (must be a positive integer)" >&2
  exit 2
fi

if [[ "$EUID" -eq 0 && "$ALLOW_ROOT" -ne 1 ]]; then
  echo "error: refusing to run Buildroot as root (use non-root 'nexus' user or --allow-root)" >&2
  exit 1
fi

verify_manifest() {
  local img_dir="${OUTPUT_DIR}/images"
  python3 - "$img_dir" <<'PY'
import hashlib, json, sys
from pathlib import Path

img_dir = Path(sys.argv[1])
manifest_path = img_dir / "manifest.json"
if not manifest_path.is_file():
    raise FileNotFoundError(f"manifest missing: {manifest_path}")

manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
if manifest.get("schema_version") != 1:
    raise ValueError(f"unexpected schema_version: {manifest.get('schema_version')}")

for key in ("kernel", "rootfs"):
    info = manifest["artifacts"][key]
    p = img_dir / info["file"]
    if not p.is_file():
        raise FileNotFoundError(f"artifact missing: {p}")
    size = p.stat().st_size
    h = hashlib.sha256()
    with p.open("rb") as f:
        for chunk in iter(lambda: f.read(1024 * 1024), b""):
            h.update(chunk)
    digest = h.hexdigest()
    ok = (size == info["size_bytes"] and digest == info["sha256"])
    print(f"VERIFY {key}: file={info['file']} size={size} size_ok={size == info['size_bytes']} sha256_ok={digest == info['sha256']} sha256={digest}")
    if not ok:
        raise ValueError(f"verification failed for {key}")

print(f"MANIFEST_OK: {manifest.get('os_name')} {manifest.get('version')} ({manifest.get('codename')})")
PY
}

if [[ "$VERIFY_ONLY" -eq 1 ]]; then
  verify_manifest
  exit 0
fi

# Preflight path checks
for req_dir in "$BUILDROOT_DIR" "$BR2_EXTERNAL_PATH"; do
  if [[ ! -d "$req_dir" ]]; then
    echo "error: required directory not found: $req_dir" >&2
    exit 1
  fi
done

DEFCONFIG_PATH="${BR2_EXTERNAL_PATH}/configs/${DEFCONFIG}"
if [[ ! -f "$DEFCONFIG_PATH" ]]; then
  echo "error: defconfig not found: $DEFCONFIG_PATH" >&2
  exit 1
fi

BR_VERSION="$(grep -m1 '^export BR2_VERSION ' "${BUILDROOT_DIR}/Makefile" | awk -F':=' '{print $2}' | xargs || true)"
BR_BRANCH="$(git -C "$BUILDROOT_DIR" branch --show-current 2>/dev/null || echo unknown)"
BR_COMMIT="$(git -C "$BUILDROOT_DIR" rev-parse --short HEAD 2>/dev/null || echo unknown)"

# Detect whether host-libopenssl is already installed (stamp exists).
OPENSSL_STAMP_FOUND=0
shopt -s nullglob
openssl_stamps=("${OUTPUT_DIR}"/build/host-libopenssl-*/.stamp_host_installed)
shopt -u nullglob
if [[ ${#openssl_stamps[@]} -gt 0 ]]; then
  OPENSSL_STAMP_FOUND=1
fi

echo "=== NEXUS OS Build Plan ==="
echo "User:          $(id -un) (uid=${EUID})"
echo "Profile:       ${PROFILE}"
echo "Defconfig:     ${DEFCONFIG}"
echo "Buildroot:     ${BR_VERSION} (branch=${BR_BRANCH}, commit=${BR_COMMIT})"
echo "BR2_EXTERNAL:  ${BR2_EXTERNAL_PATH}"
echo "Output Dir:    ${OUTPUT_DIR}"
echo "Parallel Jobs: ${JLEVEL}"
echo "Clean Build:   $([[ "$DO_CLEAN" -eq 1 ]] && echo yes || echo no)"
echo "Skip Defcfg:   $([[ "$SKIP_DEFCONFIG" -eq 1 ]] && echo yes || echo no)"
echo "OpenSSL Stamp: $([[ "$OPENSSL_STAMP_FOUND" -eq 1 && "$DO_CLEAN" -eq 0 ]] && echo 'present (skip -j1 pre-build)' || echo 'absent/clean (will pre-build host-libopenssl with BR2_JLEVEL=1)')"
if [[ "$PROFILE" == "standard" ]]; then
  if [[ -n "${NEXUS_ROOT_PASSWORD_HASH_FILE:-}" || -n "${NEXUS_ROOT_PASSWORD_HASH:-}" ]]; then
    echo "Root Auth:     provisioned (external hash supplied; value not printed)"
  else
    echo "Root Auth:     MISSING (post-build will fail closed unless NEXUS_ROOT_PASSWORD_HASH_FILE or NEXUS_ROOT_PASSWORD_HASH is set)"
  fi
else
  echo "Root Auth:     dev profile (passwordless only if NEXUS_DEV_ALLOW_PASSWORDLESS_ROOT=1)"
fi

MAKE_BASE=(make -C "$BUILDROOT_DIR" "O=${OUTPUT_DIR}" "BR2_EXTERNAL=${BR2_EXTERNAL_PATH}")

if [[ "$DRY_RUN" -eq 1 ]]; then
  echo "=== DRY RUN — Planned Commands ==="
  if [[ "$DO_CLEAN" -eq 1 ]]; then
    echo "${MAKE_BASE[*]} clean"
  fi
  if [[ "$SKIP_DEFCONFIG" -ne 1 ]]; then
    echo "${MAKE_BASE[*]} ${DEFCONFIG}"
  fi
  if [[ "$OPENSSL_STAMP_FOUND" -eq 0 || "$DO_CLEAN" -eq 1 ]]; then
    echo "${MAKE_BASE[*]} BR2_JLEVEL=1 host-libopenssl"
  fi
  echo "${MAKE_BASE[*]} BR2_JLEVEL=${JLEVEL}"
  echo "verify_manifest ${OUTPUT_DIR}/images/manifest.json"
  exit 0
fi

mkdir -p "$OUTPUT_DIR" "$LOG_DIR"
STAMP_TS="$(date -u +%Y%m%dT%H%M%SZ)"
LOG_FILE="${LOG_DIR}/build-${PROFILE}-${STAMP_TS}.log"
START_EPOCH="$(date +%s)"

echo "BUILD_START_UTC=$(date -u +%Y-%m-%dT%H:%M:%SZ)" | tee "$LOG_FILE"

if [[ "$DO_CLEAN" -eq 1 ]]; then
  echo ">>> Running explicit make clean..." | tee -a "$LOG_FILE"
  "${MAKE_BASE[@]}" clean 2>&1 | tee -a "$LOG_FILE"
  OPENSSL_STAMP_FOUND=0
fi

if [[ "$SKIP_DEFCONFIG" -ne 1 ]]; then
  echo ">>> Applying defconfig ${DEFCONFIG}..." | tee -a "$LOG_FILE"
  "${MAKE_BASE[@]}" "$DEFCONFIG" 2>&1 | tee -a "$LOG_FILE"
fi

# Guard against OpenSSL 3.6.2 parallel install race (`providers/libdefault.a: archive has no index`).
if [[ "$OPENSSL_STAMP_FOUND" -eq 0 ]]; then
  echo ">>> Pre-building host-libopenssl with BR2_JLEVEL=1 (parallel-race guard)..." | tee -a "$LOG_FILE"
  "${MAKE_BASE[@]}" host-libopenssl-dirclean 2>&1 | tee -a "$LOG_FILE" || true
  "${MAKE_BASE[@]}" BR2_JLEVEL=1 host-libopenssl 2>&1 | tee -a "$LOG_FILE"
fi

echo ">>> Running Buildroot build (BR2_JLEVEL=${JLEVEL})..." | tee -a "$LOG_FILE"
"${MAKE_BASE[@]}" "BR2_JLEVEL=${JLEVEL}" 2>&1 | tee -a "$LOG_FILE"

END_EPOCH="$(date +%s)"
echo "BUILD_END_UTC=$(date -u +%Y-%m-%dT%H:%M:%SZ)" | tee -a "$LOG_FILE"
echo "BUILD_DURATION_SECONDS=$((END_EPOCH - START_EPOCH))" | tee -a "$LOG_FILE"

echo ">>> Verifying output manifest and SHA-256 checksums..." | tee -a "$LOG_FILE"
verify_manifest 2>&1 | tee -a "$LOG_FILE"
echo "LOG_FILE=${LOG_FILE}"
