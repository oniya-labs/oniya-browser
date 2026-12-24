#!/usr/bin/env bash
set -euo pipefail

REPO="oniya-labs/oniya-browser"
INSTALL_DIR="${ONIYA_INSTALL_DIR:-$HOME/.local/share/oniya-browser}"
BIN_DIR="${ONIYA_BIN_DIR:-$HOME/.local/bin}"
VERSION="${ONIYA_VERSION:-latest}"

need_cmd() {
  if ! command -v "$1" >/dev/null 2>&1; then
    echo "Error: '$1' is required but not installed." >&2
    exit 1
  fi
}

need_cmd curl
need_cmd tar

OS="$(uname -s)"
ARCH="$(uname -m)"

case "$OS" in
  Linux)  OS_TAG="linux" ;;
  Darwin) OS_TAG="macos" ;;
  *)
    echo "Unsupported OS: $OS (supported: Linux, macOS)" >&2
    exit 1
    ;;
esac

case "$ARCH" in
  x86_64|amd64)  ARCH_TAG="x64" ;;
  aarch64|arm64) ARCH_TAG="arm64" ;;
  *)
    echo "Unsupported architecture: $ARCH (supported: x86_64, arm64)" >&2
    exit 1
    ;;
esac

if [ "$OS_TAG" = "macos" ] && [ "$ARCH_TAG" = "x64" ]; then
  echo "Note: macOS Intel builds are not published; trying macos-arm64 (Rosetta 2)." >&2
  ARCH_TAG="arm64"
fi

ARTIFACT="oniya-browser-${OS_TAG}-${ARCH_TAG}"

if [ "$VERSION" = "latest" ]; then
  BASE_URL="https://github.com/${REPO}/releases/latest/download"
else
  BASE_URL="https://github.com/${REPO}/releases/download/${VERSION}"
fi
URL="${BASE_URL}/${ARTIFACT}.tar.gz"
SUMS_URL="${BASE_URL}/SHA256SUMS"

TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR"' EXIT

echo "Downloading ${ARTIFACT} (${VERSION})..."
curl -fL --progress-bar "$URL" -o "$TMP_DIR/${ARTIFACT}.tar.gz"

if curl -fsSL "$SUMS_URL" -o "$TMP_DIR/SHA256SUMS" 2>/dev/null; then
  EXPECTED="$(grep " ${ARTIFACT}.tar.gz\$" "$TMP_DIR/SHA256SUMS" | awk '{print $1}')"
  if [ -n "$EXPECTED" ]; then
    echo "Verifying SHA-256 checksum..."
    if command -v sha256sum >/dev/null 2>&1; then
      echo "${EXPECTED}  $TMP_DIR/${ARTIFACT}.tar.gz" | sha256sum -c -
    elif command -v shasum >/dev/null 2>&1; then
      echo "${EXPECTED}  $TMP_DIR/${ARTIFACT}.tar.gz" | shasum -a 256 -c -
    else
      echo "Error: sha256sum or shasum is required to verify checksum." >&2
      exit 1
    fi
  fi
fi

echo "Installing to ${INSTALL_DIR}..."
rm -rf "$INSTALL_DIR"
mkdir -p "$INSTALL_DIR" "$BIN_DIR"
tar -xzf "$TMP_DIR/${ARTIFACT}.tar.gz" -C "$TMP_DIR"

SRC_DIR="$TMP_DIR/${ARTIFACT}"
if [ ! -d "$SRC_DIR" ]; then
  SRC_DIR="$TMP_DIR"
fi

cp -a "$SRC_DIR"/. "$INSTALL_DIR"/
chmod +x "$INSTALL_DIR/oniya-browser-rs" 2>/dev/null || true

cat > "$BIN_DIR/oniya-browser" <<EOF
#!/usr/bin/env bash
set -euo pipefail
export LD_LIBRARY_PATH="${INSTALL_DIR}\${LD_LIBRARY_PATH:+:\$LD_LIBRARY_PATH}"
exec "${INSTALL_DIR}/oniya-browser-rs" "\$@"
EOF
chmod +x "$BIN_DIR/oniya-browser"

if [ "$OS_TAG" = "linux" ]; then
  APP_DIR="$HOME/.local/share/applications"
  mkdir -p "$APP_DIR"
  cat > "$APP_DIR/oniya-browser.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=Oniya Browser
Comment=Ephemeral WebGPU-accelerated Chromium browser
Exec=${BIN_DIR}/oniya-browser %U
Terminal=false
Categories=Network;WebBrowser;
EOF
fi

echo ""
echo "Installed Oniya Browser to ${INSTALL_DIR}"
echo "Launcher created at ${BIN_DIR}/oniya-browser"
case ":${PATH}:" in
  *":${BIN_DIR}:"*) ;;
  *)
    echo ""
    echo "Add ${BIN_DIR} to your PATH to run 'oniya-browser' from anywhere:"
    echo "  export PATH=\"${BIN_DIR}:\$PATH\""
    ;;
esac
echo ""
echo "Run: oniya-browser"
