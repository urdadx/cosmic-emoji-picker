#!/usr/bin/env bash
# Install the emoji picker for the current user and bind it to Super + .
set -euo pipefail
cd "$(dirname "$0")"

ID=io.github.urdadx.CosmicEmojiPicker
BIN="$HOME/.local/bin/cosmic-emoji-picker"

# Check what the install and the picker need before changing anything.
missing=()
[ -f /usr/share/unicode/emoji/emoji-test.txt ] || missing+=(unicode-data)
[ -f /usr/share/fonts/truetype/noto/NotoColorEmoji.ttf ] || missing+=(fonts-noto-color-emoji)
python3 -c "import PIL" 2>/dev/null || missing+=(python3-pil)
command -v wl-copy >/dev/null || missing+=(wl-clipboard)
command -v wtype >/dev/null || missing+=(wtype)
if [ ${#missing[@]} -gt 0 ]; then
    echo "Missing packages. Install them, then run ./install.sh again:" >&2
    echo "    sudo apt install ${missing[*]}" >&2
    exit 1
fi

# Build first with: cargo build --release (picker) and
# cargo build --release --manifest-path launcher/Cargo.toml (plugin).
# Parts that have not been built are skipped.
if [ -f target/release/cosmic-emoji-picker ]; then
    install -Dm755 target/release/cosmic-emoji-picker "$BIN"
fi
install -Dm644 "res/$ID.desktop" "$HOME/.local/share/applications/$ID.desktop"
sed -i "s|^Exec=.*|Exec=$BIN|" "$HOME/.local/share/applications/$ID.desktop"
install -Dm644 "res/$ID.svg" "$HOME/.local/share/icons/hicolor/scalable/apps/$ID.svg"
# Colour images of every emoji, used as icons by the launcher plugin.
python3 -I res/make-emoji-icons.py "$HOME/.local/share/icons/hicolor/64x64/emotes"
gtk-update-icon-cache -f -t "$HOME/.local/share/icons/hicolor" >/dev/null 2>&1 || true
update-desktop-database "$HOME/.local/share/applications" 2>/dev/null || true

# Super + . opens the picker (overrides the duplicate zoom-in key; Super + = still zooms).
SHORTCUTS="$HOME/.config/cosmic/com.system76.CosmicSettings.Shortcuts/v1/custom"
mkdir -p "$(dirname "$SHORTCUTS")"
printf '{\n    (modifiers: [Super], key: "period"): Spawn("%s"),\n}' "$BIN" > "$SHORTCUTS"

# Launcher plugin: "emoji <words>" or ":<words>" in the Super launcher.
PLUGIN="$HOME/.local/share/pop-launcher/plugins/emoji"
if [ -f launcher/target/release/cosmic-emoji-launcher ]; then
    install -Dm755 launcher/target/release/cosmic-emoji-launcher "$PLUGIN/cosmic-emoji-launcher"
fi
install -Dm644 res/plugin.ron "$PLUGIN/plugin.ron"
pkill -x pop-launcher 2>/dev/null || true  # the launcher restarts it with the new plugin

echo "Installed $BIN (Super + .) and the launcher plugin (type: emoji <words>)"
