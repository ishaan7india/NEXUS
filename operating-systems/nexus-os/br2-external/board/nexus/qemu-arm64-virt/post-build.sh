#!/bin/sh
set -eu

TARGET_DIR="$1"

# Authoritative NEXUS OS identity (must run in post-build because Buildroot
# overwrites usr/lib/os-release during target-finalize before post-build).
install -d -m 0755 "${TARGET_DIR}/usr/lib" "${TARGET_DIR}/etc" \
    "${TARGET_DIR}/var/lib/nexus" "${TARGET_DIR}/var/log"

cat > "${TARGET_DIR}/usr/lib/os-release" <<'EOF'
NAME="NEXUS OS"
ID=nexus
VERSION="0.1.0 (Genesis)"
VERSION_ID="0.1.0"
VERSION_CODENAME=genesis
PRETTY_NAME="NEXUS OS 0.1.0 (ARM64)"
HOME_URL="https://github.com/nexus-platform"
ANSI_COLOR="0;36"
NEXUS_ARCH="aarch64"
NEXUS_MILESTONE="M5.2"
NEXUS_BUILD_SYSTEM="buildroot-2026.02.3"
EOF

ln -sf ../usr/lib/os-release "${TARGET_DIR}/etc/os-release"

# Guarantee executable bits inside rootfs.ext4 even when sourced from Windows DrvFs.
for script in \
    "${TARGET_DIR}/etc/init.d/S01nexus-boot" \
    "${TARGET_DIR}/etc/init.d/S20nexus-identity" \
    "${TARGET_DIR}/etc/init.d/S99nexus-ready" \
    "${TARGET_DIR}/usr/bin/nexus-info"
do
    if [ -f "${script}" ]; then
        chmod 0755 "${script}"
    fi
done

echo "NEXUS post-build complete: os-release and executable permissions applied."
