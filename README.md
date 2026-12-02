# popOS! emoji picker

An emoji picker for the COSMIC desktop, built with [libcosmic](https://github.com/pop-os/libcosmic).

![Emoji picker](docs/picker.gif)

Press **Super + .** to open it, type to search, then click an emoji or press **Enter** to copy it. **Esc** closes it.

It also adds emoji search to the COSMIC launcher: type `emoji <words>` or `:<words>`.

![Launcher search](docs/launcher.gif)

## Getting started

Tested on Pop!_OS 24.04 with COSMIC.

1. Install the build tools and Rust:

   ```bash
   sudo apt install build-essential pkg-config cmake libexpat1-dev libfontconfig-dev libfreetype-dev libxkbcommon-dev libwayland-dev wl-clipboard fonts-noto-color-emoji python3-pil
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

2. Clone and build. The first build compiles libcosmic and can take 20–30 minutes.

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

## License

MIT
