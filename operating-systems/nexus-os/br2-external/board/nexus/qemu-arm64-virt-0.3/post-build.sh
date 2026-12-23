#!/bin/sh
# post-build.sh — NEXUS OS 0.3.0 (Atlas) target finalization:
# - Fail-closed root authentication ($5$/$6$ crypt hash required for standard profile)
# - Persistent logging, nexus-config, nexus-health, nexus-info
# - nexus-pkg (.nxp package manager) + 2 built-in verified sample .nxp packages
# - nexus-svc (declarative service manager) + heartbeat daemon
# - nexus-shell (cross-compiled ARM64 VirtIO-GPU framebuffer mobile shell)
#
# Never modifies source overlays or 0.1.0/0.2.0 images. Never prints secrets.

set -eu

TARGET_DIR="${1:-}"
PROFILE="${2:-${NEXUS_BUILD_PROFILE:-standard}}"
NEXUS_OS_SRC="/mnt/c/NEXUS/NEXUS/operating-systems/nexus-os"

if [ -z "${TARGET_DIR}" ] || [ ! -d "${TARGET_DIR}" ]; then
    echo "error: post-build requires an existing TARGET_DIR" >&2
    exit 1
fi

case "${PROFILE}" in
    standard|dev) ;;
    *)
        echo "error: invalid build profile '${PROFILE}' (expected 'standard' or 'dev')" >&2
        exit 2
        ;;
esac

# 1. Validate required NEXUS OS 0.3.0 files.
for req in \
    "${TARGET_DIR}/usr/bin/nexus-log-rotate" \
    "${TARGET_DIR}/usr/bin/nexus-info" \
    "${TARGET_DIR}/usr/bin/nexus-config" \
    "${TARGET_DIR}/usr/bin/nexus-health" \
    "${TARGET_DIR}/usr/bin/nexus-pkg" \
    "${TARGET_DIR}/usr/bin/nexus-svc" \
    "${TARGET_DIR}/usr/bin/nexus-heartbeatd" \
    "${TARGET_DIR}/etc/init.d/S01nexus-boot" \
    "${TARGET_DIR}/etc/init.d/S20nexus-identity" \
    "${TARGET_DIR}/etc/init.d/S50nexus-services" \
    "${TARGET_DIR}/etc/init.d/S99nexus-ready" \
    "${TARGET_DIR}/etc/nexus/logging.conf" \
    "${TARGET_DIR}/etc/nexus/system.conf.default" \
    "${TARGET_DIR}/etc/nexus/services/heartbeat.svc" \
    "${TARGET_DIR}/etc/shadow"
do
    if [ ! -f "${req}" ]; then
        echo "error: required NEXUS OS file missing in target: ${req}" >&2
        exit 1
    fi
done

# 2. Enforce directories & executable bits (DrvFs-safe).
install -d -m 0755 \
    "${TARGET_DIR}/usr/lib" \
    "${TARGET_DIR}/etc" \
    "${TARGET_DIR}/etc/nexus" \
    "${TARGET_DIR}/etc/nexus/services" \
    "${TARGET_DIR}/var/lib/nexus" \
    "${TARGET_DIR}/var/lib/nexus/config" \
    "${TARGET_DIR}/var/lib/nexus/pkg" \
    "${TARGET_DIR}/var/lib/nexus/pkg/installed" \
    "${TARGET_DIR}/var/lib/nexus/pkg/tmp" \
    "${TARGET_DIR}/var/lib/nexus/services" \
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
    "${TARGET_DIR}/etc/init.d/S20nexus-identity" \
    "${TARGET_DIR}/etc/init.d/S50nexus-services" \
    "${TARGET_DIR}/etc/init.d/S99nexus-ready"
do
    chmod 0755 "${script}"
done

chmod 0644 \
    "${TARGET_DIR}/etc/nexus/logging.conf" \
    "${TARGET_DIR}/etc/nexus/system.conf.default" \
    "${TARGET_DIR}/etc/nexus/services/heartbeat.svc"
chmod 0750 "${TARGET_DIR}/home/nexus"

# 3. Cross-compile M5.5 graphical framebuffer shell (nexus-shell) using Buildroot's ARM64 GCC.
SHELL_SRC="${NEXUS_OS_SRC}/src/nexus-shell/nexus_shell.c"
HOST_GCC="${BASE_DIR:-/home/nexus/nexus-build/output}/host/bin/aarch64-linux-gcc"
if [ -f "${SHELL_SRC}" ] && [ -x "${HOST_GCC}" ]; then
    "${HOST_GCC}" -O2 -Wall -Wextra -o "${TARGET_DIR}/usr/bin/nexus-shell" "${SHELL_SRC}"
    chmod 0755 "${TARGET_DIR}/usr/bin/nexus-shell"
    echo "Built nexus-shell (ARM64 VirtIO-GPU framebuffer shell)"
else
    echo "error: nexus-shell source or cross-compiler missing (${SHELL_SRC}, ${HOST_GCC})" >&2
    exit 1
fi

# 4. Build reproducible sample .nxp packages into /usr/share/nexus/packages/.
PKG_BUILDER="${NEXUS_OS_SRC}/scripts/build-nxp.sh"
if [ -f "${PKG_BUILDER}" ]; then
    for pkg_name in hello-nexus nexus-sysmon; do
        pkg_src="${NEXUS_OS_SRC}/packages/${pkg_name}"
        if [ -d "${pkg_src}" ]; then
            stage="$(mktemp -d)"
            cp -a "${pkg_src}" "${stage}/${pkg_name}"
            # Ensure LF & executable bit inside staged package payloads
            find "${stage}/${pkg_name}/files" -type f -exec chmod 0755 {} \;
            bash "${PKG_BUILDER}" "${stage}/${pkg_name}" "${TARGET_DIR}/usr/share/nexus/packages/${pkg_name}-1.0.0.nxp"
            chmod 0644 "${TARGET_DIR}/usr/share/nexus/packages/${pkg_name}-1.0.0.nxp"
            rm -rf "${stage}"
        fi
    done
fi

# 5. Root authentication provisioning (never hardcode or print credentials).
SHADOW_FILE="${TARGET_DIR}/etc/shadow"

read_root_hash() {
    if [ -n "${NEXUS_ROOT_PASSWORD_HASH_FILE:-}" ]; then
        if [ ! -r "${NEXUS_ROOT_PASSWORD_HASH_FILE}" ]; then
            echo "error: NEXUS_ROOT_PASSWORD_HASH_FILE is not readable" >&2
            return 1
        fi
        tr -d '\r\n' < "${NEXUS_ROOT_PASSWORD_HASH_FILE}"
        return 0
    fi
    if [ -n "${NEXUS_ROOT_PASSWORD_HASH:-}" ]; then
        printf '%s' "${NEXUS_ROOT_PASSWORD_HASH}"
        return 0
    fi
    return 1
}

validate_crypt_hash() {
    h="$1"
    case "${h}" in
        '$5$'*|'$6$'*) ;;
        *) return 1 ;;
    esac
    if [ "${#h}" -lt 40 ]; then
        return 1
    fi
    case "${h}" in
        *:*|*[[:space:]]*) return 1 ;;
    esac
    return 0
}

set_root_shadow_field() {
    new_field="$1"
    tmp_shadow="${SHADOW_FILE}.tmp.$$"
    awk -F: -v OFS=: -v pw="${new_field}" '
        $1 == "root" { $2 = pw; found = 1 }
        { print }
        END { if (!found) exit 1 }
    ' "${SHADOW_FILE}" > "${tmp_shadow}"
    chmod 0600 "${tmp_shadow}"
    mv -f "${tmp_shadow}" "${SHADOW_FILE}"
}

if [ "${PROFILE}" = "standard" ]; then
    ROOT_HASH="$(read_root_hash 2>/dev/null || true)"
    if [ -z "${ROOT_HASH}" ]; then
        echo "error: standard profile requires root authentication provisioning via NEXUS_ROOT_PASSWORD_HASH_FILE or NEXUS_ROOT_PASSWORD_HASH." >&2
        exit 1
    fi
    if ! validate_crypt_hash "${ROOT_HASH}"; then
        echo "error: invalid root password hash format (expected \$5\$ or \$6\$)." >&2
        exit 1
    fi
    set_root_shadow_field "${ROOT_HASH}"
    unset ROOT_HASH
    AUTH_MODE="sha-crypt-shadow"
    VERSION_STR="0.3.0 (Atlas)"
    PRETTY_STR="NEXUS OS 0.3.0 (ARM64)"
else
    if [ "${NEXUS_DEV_ALLOW_PASSWORDLESS_ROOT:-0}" = "1" ]; then
        set_root_shadow_field ""
        AUTH_MODE="dev-passwordless"
    else
        ROOT_HASH="$(read_root_hash 2>/dev/null || true)"
        if [ -n "${ROOT_HASH}" ] && validate_crypt_hash "${ROOT_HASH}"; then
            set_root_shadow_field "${ROOT_HASH}"
            unset ROOT_HASH
            AUTH_MODE="sha-crypt-shadow"
        else
            set_root_shadow_field "!"
            AUTH_MODE="root-locked"
        fi
    fi
    VERSION_STR="0.3.0-dev (Atlas)"
    PRETTY_STR="NEXUS OS 0.3.0-dev (ARM64 DEVELOPMENT)"
fi

if [ "${PROFILE}" = "standard" ]; then
    FINAL_FIELD="$(awk -F: '$1 == "root" { print $2; exit }' "${SHADOW_FILE}")"
    case "${FINAL_FIELD}" in
        '$5$'*|'$6$'*) ;;
        *)
            echo "error: standard profile shadow check failed" >&2
            exit 1
            ;;
    esac
fi

# 6. Authoritative NEXUS OS 0.3.0 identity.
cat > "${TARGET_DIR}/usr/lib/os-release" <<EOF
NAME="NEXUS OS"
ID=nexus
VERSION="${VERSION_STR}"
VERSION_ID="0.3.0"
VERSION_CODENAME=atlas
PRETTY_NAME="${PRETTY_STR}"
HOME_URL="https://github.com/nexus-platform"
ANSI_COLOR="0;36"
NEXUS_ARCH="aarch64"
NEXUS_MILESTONE="M5.4/M5.5"
NEXUS_BUILD_PROFILE="${PROFILE}"
NEXUS_ROOT_AUTH="${AUTH_MODE}"
NEXUS_BUILD_SYSTEM="buildroot-2026.02.3"
EOF

ln -sf ../usr/lib/os-release "${TARGET_DIR}/etc/os-release"
echo "NEXUS 0.3.0 post-build complete: profile=${PROFILE} root_auth=${AUTH_MODE}"
