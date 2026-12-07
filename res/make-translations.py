#!/usr/bin/env python3
"""Build the search keyword lists in res/i18n/ from Unicode CLDR.

Each output line is "<emoji>\t<name>\t<keywords>": the emoji's translated
name and keywords, in lowercase. The picker and launcher embed these files and
match search words against them as well as the English names.

Usage: make-translations.py <cldr dir> <output dir>

<cldr dir> holds, for each language, the two JSON files from the
cldr-annotations-full and cldr-annotations-derived-full npm packages:
    <lang>-annotations.json         annotations/<lang>/annotations.json
    <lang>-annotationsDerived.json  annotationsDerived/<lang>/annotations.json
for example from https://cdn.jsdelivr.net/npm/cldr-annotations-full@48.0.0/
"""
import json
import os
import re
import sys

LANGUAGES = ["de", "fr", "es", "pt"]
SKIN_TONES = {chr(c) for c in range(0x1F3FB, 0x1F400)}


def entries(path, section):
    with open(path, encoding="utf-8") as f:
        return json.load(f)[section]["annotations"]


def main():
    src, out = sys.argv[1], sys.argv[2]
    os.makedirs(out, exist_ok=True)
    for lang in LANGUAGES:
        names = {}
        merged = {}
        for name, section in (
            (f"{lang}-annotations.json", "annotations"),
            (f"{lang}-annotationsDerived.json", "annotationsDerived"),
        ):
            for glyph, data in entries(os.path.join(src, name), section).items():
                # Skin-tone variants are not listed in the picker.
                if SKIN_TONES & set(glyph):
                    continue
                tts = " ".join(data.get("tts", [])).lower()
                names.setdefault(glyph, tts)
                words = merged.setdefault(glyph, [])
                for w in re.split(r"\W+", " ".join(data.get("default", [])).lower()):
                    if w and w not in words:
                        words.append(w)
        with open(os.path.join(out, f"{lang}.tsv"), "w", encoding="utf-8") as f:
            for glyph in sorted(merged):
                f.write(f"{glyph}\t{names[glyph]}\t{' '.join(merged[glyph])}\n")


if __name__ == "__main__":
    main()
