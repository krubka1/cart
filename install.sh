#!/usr/bin/env bash
set -euo pipefail

REPO="${REPO:-Abror/cart}"
VERSION="${VERSION:-latest}"

if command -v cargo &>/dev/null; then
    echo "Installing cart via cargo..."
    cargo install cart
    echo "Done! Run 'cart --help' to get started."
    exit 0
fi

# Detect platform
OS="$(uname -s | tr '[:upper:]' '[:lower:]')"
ARCH="$(uname -m)"
case "$ARCH" in
    x86_64)  ARCH="x86_64" ;;
    aarch64) ARCH="aarch64" ;;
    arm64)   ARCH="aarch64" ;;
    *)       echo "Unsupported architecture: $ARCH"; exit 1 ;;
esac

if [ "$VERSION" = "latest" ]; then
    DOWNLOAD_URL="https://github.com/$REPO/releases/latest/download/cart-$OS-$ARCH.tar.gz"
else
    DOWNLOAD_URL="https://github.com/$REPO/releases/download/$VERSION/cart-$OS-$ARCH.tar.gz"
fi

echo "Downloading cart for $OS/$ARCH..."
TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR"' EXIT

if command -v curl &>/dev/null; then
    curl -fsSL "$DOWNLOAD_URL" -o "$TMP_DIR/cart.tar.gz"
elif command -v wget &>/dev/null; then
    wget -q "$DOWNLOAD_URL" -O "$TMP_DIR/cart.tar.gz"
else
    echo "Need curl or wget to download."
    exit 1
fi

tar xzf "$TMP_DIR/cart.tar.gz" -C "$TMP_DIR"
install -m 755 "$TMP_DIR/cart" /usr/local/bin/cart

echo "Done! Run 'cart --help' to get started."
