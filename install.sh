#!/usr/bin/env sh
set -eu

REPO="k-wrk/aqo"
INSTALL_DIR="${AQO_INSTALL_DIR:-$HOME/.local/bin}"

OS="$(uname -s)"
ARCH="$(uname -m)"

case "${OS}-${ARCH}" in
  Darwin-arm64)  ASSET="aqo-macos-arm64.tar.gz" ;;
  Linux-x86_64)  ASSET="aqo-linux-x86_64.tar.gz" ;;
  *)
    echo "Pre-built binary not available for ${OS}-${ARCH}. Build from source: cargo build --release"
    exit 1
    ;;
esac

URL="https://github.com/${REPO}/releases/latest/download/${ASSET}"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

echo "Downloading ${URL}..."
curl -fsSL "$URL" -o "${TMP}/${ASSET}"
tar -xzf "${TMP}/${ASSET}" -C "$TMP"

mkdir -p "$INSTALL_DIR"
mv "${TMP}/aqo" "${INSTALL_DIR}/aqo"
chmod +x "${INSTALL_DIR}/aqo"

echo "Installed aqo to ${INSTALL_DIR}/aqo"
echo "Make sure ${INSTALL_DIR} is in your PATH."
