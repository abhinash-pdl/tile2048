#!/usr/bin/env bash
set -euo pipefail

# Run this from the root of your tile2048 cargo project (where Cargo.toml lives).

echo "Building release binary..."
cargo build --release

BIN_SRC="target/release/tile2048"
BIN_DST="$HOME/.local/bin/tile2048"
ICON_DST="$HOME/.local/share/icons/hicolor/128x128/apps/tile2048.svg"
DESKTOP_DST="$HOME/.local/share/applications/tile2048.desktop"

mkdir -p "$HOME/.local/bin"
mkdir -p "$(dirname "$ICON_DST")"
mkdir -p "$(dirname "$DESKTOP_DST")"

echo "Installing binary to $BIN_DST"
cp "$BIN_SRC" "$BIN_DST"

echo "Installing icon to $ICON_DST"
cp tile2048-icon.svg "$ICON_DST"

echo "Installing launcher to $DESKTOP_DST"
# substitute the real home directory into the Exec line
sed "s|__HOME__|$HOME|g" tile2048.desktop > "$DESKTOP_DST"

# refresh the desktop database and icon cache so the launcher shows up immediately
if command -v update-desktop-database &> /dev/null; then
    update-desktop-database "$HOME/.local/share/applications"
fi
if command -v gtk-update-icon-cache &> /dev/null; then
    gtk-update-icon-cache "$HOME/.local/share/icons/hicolor" &> /dev/null || true
fi

echo ""
echo "Done. Make sure ~/.local/bin is on your PATH (echo \$PATH | grep -q .local/bin)."
echo "2048 should now appear in your app launcher (rofi/wofi) as 'tile2048'."
echo "You can also run it directly from a terminal with: tile2048"
