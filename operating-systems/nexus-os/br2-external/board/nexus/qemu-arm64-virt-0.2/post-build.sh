#!/bin/sh
# post-build.sh — NEXUS OS 0.2.0 target finalization, permission enforcement,
# and fail-closed root authentication provisioning.
#
# Operates strictly on the supplied TARGET_DIR. Never modifies source overlays
# or exported 0.1.0 images. Never prints passwords or hashes to stdout/logs.

set -eu

TARGET_DIR="${1:-}"
PROFILE="${2:-${NEXUS_BUILD_PROFILE:-standard}}"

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

# 1. Validate required NEXUS OS files are present in TARGET_DIR.
for req in \
    "${TARGET_DIR}/usr/bin/nexus-log-rotate" \
    "${TARGET_DIR}/usr/bin/nexus-info" \
    "${TARGET_DIR}/usr/bin/nexus-config" \
    "${TARGET_DIR}/usr/bin/nexus-health" \
    "${TARGET_DIR}/etc/init.d/S01nexus-boot" \
    "${TARGET_DIR}/etc/init.d/S20nexus-identity" \
    "${TARGET_DIR}/etc/init.d/S99nexus-ready" \
    "${TARGET_DIR}/etc/nexus/logging.conf" \
    "${TARGET_DIR}/etc/nexus/system.conf.default" \
    "${TARGET_DIR}/etc/shadow"
do
    if [ ! -f "${req}" ]; then
        echo "error: required NEXUS OS file missing in target: ${req}" >&2
        exit 1
    fi
done

# 2. Enforce executable bits & safe directory/file permissions (DrvFs-safe).
install -d -m 0755 \
    "${TARGET_DIR}/usr/lib" \
    "${TARGET_DIR}/etc" \
    "${TARGET_DIR}/etc/nexus" \
    "${TARGET_DIR}/var/lib/nexus" \
    "${TARGET_DIR}/var/lib/nexus/config" \
    "${TARGET_DIR}/home/nexus"
install -d -m 0750 "${TARGET_DIR}/var/lib/nexus/log"

for script in \
    "${TARGET_DIR}/usr/bin/nexus-log-rotate" \
    "${TARGET_DIR}/usr/bin/nexus-info" \
    "${TARGET_DIR}/usr/bin/nexus-config" \
    "${TARGET_DIR}/usr/bin/nexus-health" \
    "${TARGET_DIR}/etc/init.d/S01nexus-boot" \
    "${TARGET_DIR}/etc/init.d/S20nexus-identity" \
    "${TARGET_DIR}/etc/init.d/S99nexus-ready"
do
    chmod 0755 "${script}"
done

chmod 0644 "${TARGET_DIR}/etc/nexus/logging.conf"
chmod 0644 "${TARGET_DIR}/etc/nexus/system.conf.default"
chmod 0750 "${TARGET_DIR}/home/nexus"

# 3. Root authentication provisioning (never hardcode or print credentials).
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
    # Accept only SHA-256 ($5$) or SHA-512 ($6$) crypt hashes; reject empty, MD5 ($1$), cleartext, '*', '!'.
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
        echo "error: standard profile requires root authentication provisioning via NEXUS_ROOT_PASSWORD_HASH_FILE (preferred) or NEXUS_ROOT_PASSWORD_HASH (\$5\$/\$6\$ crypt hash). Refusing to build with empty or default root password." >&2
        exit 1
    fi
    if ! validate_crypt_hash "${ROOT_HASH}"; then
        echo "error: invalid root password hash format (expected \$5\$ or \$6\$ crypt hash, min length 40; MD5/cleartext/empty rejected)." >&2
        exit 1
    fi
    set_root_shadow_field "${ROOT_HASH}"
    unset ROOT_HASH
    AUTH_MODE="sha-crypt-shadow"
    VERSION_STR="0.2.0 (Foundations)"
    PRETTY_STR="NEXUS OS 0.2.0 (ARM64)"
else
    # Explicit opt-in dev profile: never default, clearly labelled.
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
    VERSION_STR="0.2.0-dev (Foundations)"
    PRETTY_STR="NEXUS OS 0.2.0-dev (ARM64 DEVELOPMENT)"
fi

# Double-check standard profile never ends up with empty/locked root field.
if [ "${PROFILE}" = "standard" ]; then
    FINAL_FIELD="$(awk -F: '$1 == "root" { print $2; exit }' "${SHADOW_FILE}")"
    case "${FINAL_FIELD}" in
        '$5$'*|'$6$'*) ;;
        *)
            echo "error: standard profile shadow check failed (root must use \$5\$/\$6\$ hash)" >&2
            exit 1
            ;;
    esac
fi

# 4. Write authoritative NEXUS OS 0.2.0 identity (after Buildroot target-finalize).
cat > "${TARGET_DIR}/usr/lib/os-release" <<EOF
NAME="NEXUS OS"
ID=nexus
VERSION="${VERSION_STR}"
VERSION_ID="0.2.0"
VERSION_CODENAME=foundations
PRETTY_NAME="${PRETTY_STR}"
HOME_URL="https://github.com/nexus-platform"
ANSI_COLOR="0;36"
NEXUS_ARCH="aarch64"
NEXUS_MILESTONE="M5.3"
NEXUS_BUILD_PROFILE="${PROFILE}"
NEXUS_ROOT_AUTH="${AUTH_MODE}"
NEXUS_BUILD_SYSTEM="buildroot-2026.02.3"
EOF

ln -sf ../usr/lib/os-release "${TARGET_DIR}/etc/os-release"

# Record clearly labelled banner for dev profile.
if [ "${PROFILE}" = "dev" ]; then
    cat > "${TARGET_DIR}/etc/issue" <<EOF
Welcome to NEXUS OS 0.2.0-dev (ARM64) — DEVELOPMENT PROFILE (${AUTH_MODE})
EOF
    cat > "${TARGET_DIR}/etc/motd" <<EOF
============================================================
  NEXUS OS 0.2.0-dev (Foundations) — DEVELOPMENT PROFILE
  WARNING: Non-release image (root auth: ${AUTH_MODE})
  Commands: nexus-info | nexus-health | nexus-config
============================================================
EOF
fi

echo "NEXUS 0.2.0 post-build complete: profile=${PROFILE} root_auth=${AUTH_MODE}"
