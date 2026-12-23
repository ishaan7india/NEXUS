#!/usr/bin/env bash
# Reproducible host-side .nxp package builder for NEXUS OS 0.3.0 (Atlas).
# Usage: build-nxp.sh <src-dir> <out-file.nxp>
set -euo pipefail

SRC_DIR="${1:-}"
OUT_FILE="${2:-}"
if [[ -z "$SRC_DIR" || -z "$OUT_FILE" || ! -d "$SRC_DIR" ]]; then
  echo "usage: build-nxp.sh <src-dir> <out-file.nxp>" >&2
  exit 2
fi

if [[ ! -f "${SRC_DIR}/nexus-pkg.manifest" || ! -d "${SRC_DIR}/files" ]]; then
  echo "error: src-dir must contain nexus-pkg.manifest and files/" >&2
  exit 1
fi

TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

cp "${SRC_DIR}/nexus-pkg.manifest" "${TMP}/nexus-pkg.manifest"
cp -a "${SRC_DIR}/files" "${TMP}/files"

(
  cd "$TMP"
  find files -type f | LC_ALL=C sort | xargs sha256sum > sha256sums
  tar -czf "$OUT_FILE" nexus-pkg.manifest sha256sums files
)

echo "BUILT_NXP=${OUT_FILE} ($(stat -c %s "$OUT_FILE") bytes)"
