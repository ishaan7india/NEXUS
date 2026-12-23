#!/bin/sh
# post-build.sh — NEXUS OS 0.4.0 (Beacon) target finalization:
# - Adds nexus-powerd (GPIO KEY_POWER listener -> clean QMP system_powerdown!)
# - Preserves fail-closed $5$/$6$ root auth, persistent logging, nexus-config/health/info,
#   nexus-pkg + sample .nxp packages, nexus-svc + heartbeat, nexus-shell (VirtIO-GPU).

set -eu

TARGET_DIR="${1:-}"
PROFILE="${2:-${NEXUS_BUILD_PROFILE:-standard}}"
NEXUS_OS_SRC="/mnt/c/NEXUS/NEXUS/operating-systems/nexus-os"

if [ -z "${TARGET_DIR}" ] || [ ! -d "${TARGET_DIR}" ]; then
    echo "error: post-build requires an existing TARGET_DIR" >&2
    exit 1
fi

# 1. Enforce directories & executable bits.
install -d -m 0755 \
    "${TARGET_DIR}/usr/lib" \
    "${TARGET_DIR}/etc" \
    "${TARGET_DIR}/etc/nexus" \
    "${TARGET_DIR}/etc/nexus/services" \
    "${TARGET_DIR}/var/lib/nexus" \
    "${TARGET_DIR}/var/lib/nexus/config" \
    "${TARGET_DIR}/var/lib/nexus/pkg/installed" \
    "${TARGET_DIR}/var/lib/nexus/pkg/tmp" \
    "${TARGET_DIR}/var/lib/nexus/services/enabled" \
    "${TARGET_DIR}/usr/share/nexus/packages" \
    "${TARGET_DIR}/home/nexus"
install -d -m 0750 "${TARGET_DIR}/var/lib/nexus/log"

for script in \
    "${TARGET_DIR}/usr/bin/nexus-log-rotate" \
    "${TARGET_DIR}/usr/bin/nexus-info" \
    "${TARGET_DIR}/usr/bin/nexus-config" \
    "${TARGET_DIR}/usr/bin/nexus-health" \
    "${TARGET_DIR}/usr/bin/nexus-pkg" \
    "${TARGET_DIR}/usr/bin/nexus-svc" \
    "${TARGET_DIR}/usr/bin/nexus-heartbeatd" \
    "${TARGET_DIR}/etc/init.d/S01nexus-boot" \
    "${TARGET_DIR}/etc/init.d/S10nexus-powerd" \
    "${TARGET_DIR}/etc/init.d/S20nexus-identity" \
    "${TARGET_DIR}/etc/init.d/S50nexus-services" \
    "${TARGET_DIR}/etc/init.d/S99nexus-ready"
do
    if [ ! -f "${script}" ]; then
        echo "error: required script missing in target: ${script}" >&2
        exit 1
    fi
    chmod 0755 "${script}"
done

chmod 0644 \
    "${TARGET_DIR}/etc/nexus/logging.conf" \
    "${TARGET_DIR}/etc/nexus/system.conf.default" \
    "${TARGET_DIR}/etc/nexus/services/heartbeat.svc"
chmod 0750 "${TARGET_DIR}/home/nexus"

# 2. Cross-compile nexus-shell (VirtIO-GPU) and nexus-powerd (GPIO KEY_POWER).
HOST_GCC="${BASE_DIR:-/home/nexus/nexus-build/output}/host/bin/aarch64-linux-gcc"
"${HOST_GCC}" -O2 -Wall -Wextra -o "${TARGET_DIR}/usr/bin/nexus-shell" "${NEXUS_OS_SRC}/src/nexus-shell/nexus_shell.c"
chmod 0755 "${TARGET_DIR}/usr/bin/nexus-shell"
"${HOST_GCC}" -O2 -Wall -Wextra -o "${TARGET_DIR}/usr/bin/nexus-powerd" "${NEXUS_OS_SRC}/src/nexus-powerd/nexus_powerd.c"
chmod 0755 "${TARGET_DIR}/usr/bin/nexus-powerd"
echo "Built nexus-shell and nexus-powerd (ARM64)"

# 3. Build sample .nxp packages into /usr/share/nexus/packages/.
PKG_BUILDER="${NEXUS_OS_SRC}/scripts/build-nxp.sh"
for pkg_name in hello-nexus nexus-sysmon; do
    pkg_src="${NEXUS_OS_SRC}/packages/${pkg_name}"
    if [ -d "${pkg_src}" ]; then
        stage="$(mktemp -d)"
        cp -a "${pkg_src}" "${stage}/${pkg_name}"
        find "${stage}/${pkg_name}/files" -type f -exec chmod 0755 {} \;
        bash "${PKG_BUILDER}" "${stage}/${pkg_name}" "${TARGET_DIR}/usr/share/nexus/packages/${pkg_name}-1.0.0.nxp"
        chmod 0644 "${TARGET_DIR}/usr/share/nexus/packages/${pkg_name}-1.0.0.nxp"
        rm -rf "${stage}"
    fi
done

# 4. Fail-closed root authentication provisioning (never logs or prints hashes).
SHADOW_FILE="${TARGET_DIR}/etc/shadow"
ROOT_HASH=""
if [ -n "${NEXUS_ROOT_PASSWORD_HASH_FILE:-}" ] && [ -r "${NEXUS_ROOT_PASSWORD_HASH_FILE}" ]; then
    ROOT_HASH="$(tr -d '\r\n' < "${NEXUS_ROOT_PASSWORD_HASH_FILE}")"
elif [ -n "${NEXUS_ROOT_PASSWORD_HASH:-}" ]; then
    ROOT_HASH="${NEXUS_ROOT_PASSWORD_HASH}"
fi

if [ "${PROFILE}" = "standard" ]; then
    case "${ROOT_HASH}" in
        '$5$'*|'$6$'*) ;;
        *)
            echo "error: standard profile requires valid \$5\$/\$6\$ root password hash" >&2
            exit 1
            ;;
    esac
    if [ "${#ROOT_HASH}" -lt 40 ]; then
        echo "error: root password hash too short" >&2
        exit 1
    fi
    tmp_shadow="${SHADOW_FILE}.tmp.$$"
    awk -F: -v OFS=: -v pw="${ROOT_HASH}" '$1=="root"{$2=pw;found=1}{print} END{if(!found) exit 1}' "${SHADOW_FILE}" > "${tmp_shadow}"
    chmod 0600 "${tmp_shadow}"
    mv -f "${tmp_shadow}" "${SHADOW_FILE}"
    unset ROOT_HASH
    AUTH_MODE="sha-crypt-shadow"
    VERSION_STR="0.4.0 (Beacon)"
    PRETTY_STR="NEXUS OS 0.4.0 (ARM64)"
else
    AUTH_MODE="root-locked"
    VERSION_STR="0.4.0-dev (Beacon)"
    PRETTY_STR="NEXUS OS 0.4.0-dev (ARM64 DEVELOPMENT)"
fi

# 5. Authoritative NEXUS OS 0.4.0 identity.
cat > "${TARGET_DIR}/usr/lib/os-release" <<EOF
NAME="NEXUS OS"
ID=nexus
VERSION="${VERSION_STR}"
VERSION_ID="0.4.0"
VERSION_CODENAME=beacon
PRETTY_NAME="${PRETTY_STR}"
HOME_URL="https://github.com/nexus-platform"
ANSI_COLOR="0;36"
NEXUS_ARCH="aarch64"
NEXUS_MILESTONE="v1.1"
NEXUS_BUILD_PROFILE="${PROFILE}"
NEXUS_ROOT_AUTH="${AUTH_MODE}"
NEXUS_BUILD_SYSTEM="buildroot-2026.02.3"
EOF
ln -sf ../usr/lib/os-release "${TARGET_DIR}/etc/os-release"
echo "NEXUS 0.4.0 post-build complete: profile=${PROFILE} root_auth=${AUTH_MODE}"
