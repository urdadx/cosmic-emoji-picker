# popOS! emoji picker

An emoji picker for the COSMIC desktop, built with [libcosmic](https://github.com/pop-os/libcosmic).

![Emoji picker](docs/picker.gif)

Press **Super + .** to open it, type to search, then click an emoji or press **Enter** to insert it into the window you were typing in. It is pasted there with Shift+Insert, so it also stays on the clipboard (and the primary selection) for pasting again. **Esc** closes it.

Run `cosmic-emoji-picker --copy-only` to only copy the emoji, without pasting it.

Search works in English, German, French, Spanish and Portuguese, with or without accents (`grun herz`, `coracao`, `fête`).

The **ツ** tab has kaomoji, text faces such as (´・ω・｀) and m(_ _)m. They show up in search too: try `shrug`, `bow` or `table flip`. The list is in `res/kaomoji.txt`.

It also adds emoji search to the COSMIC launcher: type `emoji <words>` or `:<words>`.

![Launcher search](docs/launcher.gif)

## Getting started

Tested on Pop!_OS 24.04 with COSMIC.

1. Install the build tools and Rust:

   ```bash
   sudo apt install build-essential pkg-config cmake libexpat1-dev libfontconfig-dev libfreetype-dev libxkbcommon-dev libwayland-dev wl-clipboard wtype fonts-noto-color-emoji python3-pil unicode-data
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

2. Clone and build:

   ```bash
   git clone https://github.com/urdadx/cosmic-emoji-picker.git
   cd cosmic-emoji-picker
   cargo build --release
   cargo build --release --manifest-path launcher/Cargo.toml
   ```

3. Install for your user (no sudo):

   ```bash
   ./install.sh
   ```

   This installs the picker to `~/.local/bin`, binds **Super + .**, adds the launcher plugin, and draws colour icons for the launcher results.

## Translations

The non-English search words in `res/i18n/` come from the [Unicode CLDR](https://cldr.unicode.org/) emoji annotations ([Unicode License v3](https://www.unicode.org/license.txt)). To update them, download the `cldr-annotations-full` and `cldr-annotations-derived-full` JSON files and run `res/make-translations.py` (see the script for details).

## License

MIT
