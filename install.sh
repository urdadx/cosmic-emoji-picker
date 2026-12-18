#!/usr/bin/env bash
# Install the emoji picker for the current user and bind it to Super + .
set -euo pipefail
cd "$(dirname "$0")"

ID=io.github.urdadx.CosmicExtEmojiPicker
BIN="$HOME/.local/bin/cosmic-ext-emoji-picker"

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

for built in target/release/cosmic-ext-emoji-picker launcher/target/release/cosmic-ext-emoji-launcher; do
    if [ ! -f "$built" ]; then
        echo "$built is missing. Build first with:" >&2
        echo "    cargo build --release" >&2
        echo "    cargo build --release --manifest-path launcher/Cargo.toml" >&2
        exit 1
    fi
done

install -Dm755 target/release/cosmic-ext-emoji-picker "$BIN"
install -Dm644 "res/$ID.desktop" "$HOME/.local/share/applications/$ID.desktop"
sed -i "s|^Exec=.*|Exec=$BIN|" "$HOME/.local/share/applications/$ID.desktop"
install -Dm644 "res/$ID.svg" "$HOME/.local/share/icons/hicolor/scalable/apps/$ID.svg"
# Colour images of every emoji, used as icons by the launcher plugin.
python3 -I res/make-emoji-icons.py "$HOME/.local/share/icons/hicolor/64x64/emotes"

# Super + . opens the picker (overrides the duplicate zoom-in key; Super + = still zooms).
# Added to your custom shortcuts; the ones already there are kept.
"$BIN" --bind-shortcut || echo "Shortcut not set; bind $BIN in Settings > Keyboard > Keyboard shortcuts." >&2

# Launcher plugin: "emoji <words>" or ":<words>" in the Super launcher.
PLUGIN="$HOME/.local/share/pop-launcher/plugins/emoji"
install -Dm755 launcher/target/release/cosmic-ext-emoji-launcher "$PLUGIN/cosmic-ext-emoji-launcher"
install -Dm644 res/plugin.ron "$PLUGIN/plugin.ron"

# Remove what versions before the rename (cosmic-emoji-picker) installed.
# --bind-shortcut moved the old shortcut; recent emoji move on the first run.
OLD_ID=io.github.urdadx.CosmicEmojiPicker
rm -f "$HOME/.local/bin/cosmic-emoji-picker" \
    "$HOME/.local/share/applications/$OLD_ID.desktop" \
    "$HOME/.local/share/icons/hicolor/scalable/apps/$OLD_ID.svg" \
    "$PLUGIN/cosmic-emoji-launcher"
find "$HOME/.local/share/icons/hicolor/64x64/emotes" -maxdepth 1 -name 'cosmic-emoji-*.png' -delete
gtk-update-icon-cache -f -t "$HOME/.local/share/icons/hicolor" >/dev/null 2>&1 || true
update-desktop-database "$HOME/.local/share/applications" 2>/dev/null || true
pkill -x pop-launcher 2>/dev/null || true  # the launcher restarts it with the new plugin

echo "Installed $BIN and the launcher plugin (type: emoji <words>)"
