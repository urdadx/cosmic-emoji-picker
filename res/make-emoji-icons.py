#!/usr/bin/env python3
"""Draw every emoji the picker offers as a 64 px colour icon.

The COSMIC launcher draws result text with its own font fallback, which can
pick a black-and-white font for some emoji. Icons are images, so the launcher
plugin shows each emoji as an icon named cosmic-ext-emoji-<codepoints> instead.

Usage: make-emoji-icons.py <output dir>
"""
import os
import sys

from PIL import Image, ImageDraw, ImageFont

EMOJI_TEST = "/usr/share/unicode/emoji/emoji-test.txt"
FONT = "/usr/share/fonts/truetype/noto/NotoColorEmoji.ttf"
SIZE = 64


def icon_name(glyph: str) -> str:
    # Must match icon_name() in src/emoji.rs.
    return "cosmic-ext-emoji-" + "_".join(f"{ord(c):x}" for c in glyph)


def emoji_list():
    group = ""
    with open(EMOJI_TEST, encoding="utf-8") as f:
        for line in f:
            if line.startswith("# group: "):
                group = line[len("# group: "):].strip()
                continue
            if line.startswith("#") or "; fully-qualified" not in line or group == "Component":
                continue
            rest = line.split("#", 1)[1].strip()
            glyph, _version, name = rest.split(" ", 2)
            if "skin tone" in name:
                continue
            yield glyph


def main():
    out = sys.argv[1]
    os.makedirs(out, exist_ok=True)
    # Noto Color Emoji is a bitmap font with one size: 109 px.
    font = ImageFont.truetype(FONT, 109)
    made = 0
    for glyph in emoji_list():
        path = os.path.join(out, icon_name(glyph) + ".png")
        if os.path.exists(path):
            continue
        canvas = Image.new("RGBA", (160, 160), (0, 0, 0, 0))
        ImageDraw.Draw(canvas).text((8, 8), glyph, font=font, embedded_color=True)
        box = canvas.getbbox()
        if not box:
            continue
        img = canvas.crop(box)
        # Fit into a square, centred, then scale down.
        side = max(img.size)
        square = Image.new("RGBA", (side, side), (0, 0, 0, 0))
        square.paste(img, ((side - img.width) // 2, (side - img.height) // 2))
        square.resize((SIZE, SIZE), Image.LANCZOS).save(path, optimize=True)
        made += 1
    print(f"made {made} emoji icons in {out}")


if __name__ == "__main__":
    main()
