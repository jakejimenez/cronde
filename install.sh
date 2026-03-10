#!/bin/bash
set -euo pipefail

# Cronde installer for macOS
# Usage: curl -fsSL https://raw.githubusercontent.com/jakejimenez/cronde/main/install.sh | bash

REPO="jakejimenez/cronde"
APP_NAME="Cronde"
CLI_NAME="cronde"
PLIST_LABEL="com.cronde.app"

# ─── Colors ───────────────────────────────────────────────────────────────────

RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[0;33m'
BLUE='\033[0;34m'
BOLD='\033[1m'
NC='\033[0m' # No Color

info()  { echo -e "${BLUE}==>${NC} ${BOLD}$1${NC}"; }
ok()    { echo -e "${GREEN}  ✓${NC} $1"; }
warn()  { echo -e "${YELLOW}  ⚠${NC} $1"; }
error() { echo -e "${RED}  ✗${NC} $1" >&2; }
fatal() { error "$1"; exit 1; }

# ─── Platform checks ─────────────────────────────────────────────────────────

[[ "$(uname -s)" == "Darwin" ]] || fatal "This installer only supports macOS."

ARCH="$(uname -m)"
case "$ARCH" in
    arm64)  TARGET="aarch64-apple-darwin" ;;
    x86_64) TARGET="x86_64-apple-darwin" ;;
    *)      fatal "Unsupported architecture: $ARCH" ;;
esac

info "Installing Cronde for macOS ($ARCH)..."

# ─── Fetch latest release ────────────────────────────────────────────────────

info "Fetching latest release..."

RELEASE_JSON="$(curl -fsSL "https://api.github.com/repos/${REPO}/releases/latest" 2>/dev/null)" \
    || fatal "Could not fetch release info from GitHub. Check your internet connection."

VERSION="$(echo "$RELEASE_JSON" | grep '"tag_name"' | head -1 | sed 's/.*"tag_name": *"\([^"]*\)".*/\1/')"
[[ -n "$VERSION" ]] || fatal "Could not determine latest version."
ok "Latest version: $VERSION"

# ─── Download assets ─────────────────────────────────────────────────────────

TMPDIR="$(mktemp -d)"
trap 'rm -rf "$TMPDIR"' EXIT

APP_ARCHIVE="${APP_NAME}-${TARGET}.app.tar.gz"
CLI_ARCHIVE="${CLI_NAME}-cli-${TARGET}.tar.gz"
CHECKSUMS="checksums.sha256"

DOWNLOAD_BASE="https://github.com/${REPO}/releases/download/${VERSION}"

info "Downloading binaries..."

for ASSET in "$APP_ARCHIVE" "$CLI_ARCHIVE" "$CHECKSUMS"; do
    URL="${DOWNLOAD_BASE}/${ASSET}"
    if ! curl -fsSL -o "${TMPDIR}/${ASSET}" "$URL"; then
        fatal "Failed to download ${ASSET} from ${URL}"
    fi
    ok "Downloaded $ASSET"
done

# ─── Verify checksums ────────────────────────────────────────────────────────

info "Verifying checksums..."
cd "$TMPDIR"
# Filter checksums file to only our assets and verify
grep -E "(${APP_ARCHIVE}|${CLI_ARCHIVE})" "$CHECKSUMS" > verify.sha256 2>/dev/null || true

if [[ -s verify.sha256 ]]; then
    if shasum -a 256 -c verify.sha256 >/dev/null 2>&1; then
        ok "Checksums verified."
    else
        fatal "Checksum verification failed! Downloads may be corrupted."
    fi
else
    warn "No checksums found for these assets. Skipping verification."
fi

# ─── Install app ─────────────────────────────────────────────────────────────

info "Installing ${APP_NAME}.app..."

# Determine install location
APP_DEST="/Applications"
if [[ ! -w "$APP_DEST" ]]; then
    APP_DEST="$HOME/Applications"
    mkdir -p "$APP_DEST"
    warn "No write access to /Applications, using $APP_DEST"
fi

# Remove existing installation
if [[ -d "${APP_DEST}/${APP_NAME}.app" ]]; then
    rm -rf "${APP_DEST}/${APP_NAME}.app"
fi

tar -xzf "${APP_ARCHIVE}" -C "$APP_DEST"
ok "Installed ${APP_DEST}/${APP_NAME}.app"

# Remove quarantine attribute
xattr -cr "${APP_DEST}/${APP_NAME}.app" 2>/dev/null || true
ok "Removed quarantine attribute."

# ─── Install CLI ──────────────────────────────────────────────────────────────

info "Installing ${CLI_NAME} CLI..."

CLI_DEST="/usr/local/bin"
NEEDS_PATH_UPDATE=false

if [[ -w "$CLI_DEST" ]]; then
    tar -xzf "${CLI_ARCHIVE}" -C "$CLI_DEST"
    ok "Installed ${CLI_DEST}/${CLI_NAME}"
else
    # Try with sudo
    if sudo -n true 2>/dev/null; then
        sudo tar -xzf "${CLI_ARCHIVE}" -C "$CLI_DEST"
        ok "Installed ${CLI_DEST}/${CLI_NAME} (with sudo)"
    else
        # Fallback to ~/.local/bin
        CLI_DEST="$HOME/.local/bin"
        mkdir -p "$CLI_DEST"
        tar -xzf "${CLI_ARCHIVE}" -C "$CLI_DEST"
        ok "Installed ${CLI_DEST}/${CLI_NAME}"

        # Check if it's on PATH
        if ! echo "$PATH" | tr ':' '\n' | grep -qx "$CLI_DEST"; then
            NEEDS_PATH_UPDATE=true
            SHELL_RC="$HOME/.zshrc"
            if [[ ! -f "$SHELL_RC" ]]; then
                SHELL_RC="$HOME/.bashrc"
            fi
            echo "export PATH=\"${CLI_DEST}:\$PATH\"" >> "$SHELL_RC"
            warn "Added ${CLI_DEST} to PATH in $(basename "$SHELL_RC"). Restart your terminal or run:"
            warn "  export PATH=\"${CLI_DEST}:\$PATH\""
        fi
    fi
fi

chmod +x "${CLI_DEST}/${CLI_NAME}"

# ─── Run cronde setup ────────────────────────────────────────────────────────

info "Running cronde setup..."
echo ""

if "$NEEDS_PATH_UPDATE"; then
    # CLI not yet on PATH in this shell, use full path
    "${CLI_DEST}/${CLI_NAME}" setup
else
    "${CLI_DEST}/${CLI_NAME}" setup
fi

# ─── Launch app ───────────────────────────────────────────────────────────────

echo ""
info "Launching ${APP_NAME}..."
open "${APP_DEST}/${APP_NAME}.app"
ok "${APP_NAME} is running in your menubar."

# ─── Summary ──────────────────────────────────────────────────────────────────

echo ""
echo -e "${GREEN}${BOLD}Installation complete!${NC}"
echo ""
echo "  App:  ${APP_DEST}/${APP_NAME}.app"
echo "  CLI:  ${CLI_DEST}/${CLI_NAME}"
echo "  Ver:  ${VERSION}"
echo ""
echo "Get started:"
echo "  cronde add --name \"My task\" --prompt \"Do something\" --cron \"0 9 * * *\""
echo "  cronde list"
echo "  cronde status"
echo ""
