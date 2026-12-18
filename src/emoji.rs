//! Emoji data (read from the system's Unicode emoji list, plus kaomoji),
//! search, recents, and inserting the chosen emoji.

use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

/// Unicode's list of emoji. A Flatpak ships its own copy under /app, since it
/// can't see the system's /usr; otherwise it comes from the unicode-data package.
const EMOJI_TEST: &[&str] = &[
    "/app/share/unicode/emoji/emoji-test.txt",
    "/usr/share/unicode/emoji/emoji-test.txt",
];
const MAX_RECENTS: usize = 40;

/// Translated names and keywords from Unicode CLDR, one
/// "<emoji>\t<name>\t<keywords>" line per emoji, so search also works in
/// German, French, Spanish and Portuguese.
/// Regenerate with res/make-translations.py.
const TRANSLATIONS: &[&str] = &[
    include_str!("../res/i18n/de.tsv"),
    include_str!("../res/i18n/fr.tsv"),
    include_str!("../res/i18n/es.tsv"),
    include_str!("../res/i18n/pt.tsv"),
];

/// Group name for the kaomoji, which are listed after the emoji.
pub const KAOMOJI: &str = "Kaomoji";
/// "<kaomoji>\t<name>, <more search words>" lines; `#` starts a comment.
const KAOMOJI_LIST: &str = include_str!("../res/kaomoji.txt");

#[derive(Debug, Clone)]
pub struct Emoji {
    pub glyph: String,
    pub name: String,
    pub group: String,
    /// Lowercase, accent-free words from the name, subgroup and translations,
    /// used for search.
    words: Vec<String>,
    /// Lowercase, accent-free names: English first, then translations.
    names: Vec<String>,
}

impl Emoji {
    /// Kaomoji are text faces such as (^_^), drawn in the normal font.
    pub fn is_kaomoji(&self) -> bool {
        self.group == KAOMOJI
    }
}

/// Load every fully-qualified emoji, leaving out skin-tone variants and the
/// "Component" group (bare skin tones and hair styles), then the kaomoji.
pub fn load() -> Vec<Emoji> {
    let text = EMOJI_TEST
        .iter()
        .find_map(|path| fs::read_to_string(path).ok())
        .unwrap_or_else(|| {
            eprintln!("cosmic-ext-emoji-picker: cannot read {}", EMOJI_TEST.join(" or "));
            String::new()
        });

    let mut group = String::new();
    let mut subgroup = String::new();
    let mut out = Vec::with_capacity(2000);

    for line in text.lines() {
        if let Some(g) = line.strip_prefix("# group: ") {
            group = g.trim().to_string();
            continue;
        }
        if let Some(s) = line.strip_prefix("# subgroup: ") {
            subgroup = s.trim().to_string();
            continue;
        }
        if line.starts_with('#') || !line.contains("; fully-qualified") {
            continue;
        }
        if group == "Component" {
            continue;
        }
        // "1F600 ; fully-qualified # 😀 E1.0 grinning face"
        let Some((_, rest)) = line.split_once('#') else { continue };
        let mut parts = rest.trim().splitn(3, ' ');
        let (Some(glyph), Some(_version), Some(name)) = (parts.next(), parts.next(), parts.next())
        else {
            continue;
        };
        if name.contains("skin tone") {
            continue;
        }
        let name = name.trim().to_string();
        let folded = fold(&name);
        let words = folded
            .split(|c: char| !c.is_alphanumeric())
            .chain(subgroup.split('-'))
            .filter(|w| !w.is_empty())
            .map(str::to_string)
            .collect();
        out.push(Emoji {
            glyph: glyph.to_string(),
            name,
            group: group.clone(),
            words,
            names: vec![folded],
        });
    }
    add_translations(&mut out);
    out.extend(load_kaomoji());
    out
}

fn load_kaomoji() -> impl Iterator<Item = Emoji> {
    KAOMOJI_LIST
        .lines()
        .filter(|line| !line.starts_with('#'))
        .filter_map(|line| line.split_once('\t'))
        .map(|(face, description)| {
            let name = description.split(',').next().unwrap_or(description).trim();
            let folded = fold(name);
            Emoji {
                glyph: face.to_string(),
                name: name.to_string(),
                group: KAOMOJI.to_string(),
                words: fold(description)
                    .split(|c: char| !c.is_alphanumeric())
                    .chain(["kaomoji"])
                    .filter(|w| !w.is_empty())
                    .map(str::to_string)
                    .collect(),
                names: vec![folded],
            }
        })
}

/// Add the translated words for each emoji to its search words.
fn add_translations(all: &mut [Emoji]) {
    // CLDR leaves out the U+FE0F emoji presentation selector.
    let key = |glyph: &str| glyph.replace('\u{FE0F}', "");
    let index: HashMap<String, usize> = all
        .iter()
        .enumerate()
        .map(|(i, e)| (key(&e.glyph), i))
        .collect();
    for line in TRANSLATIONS.iter().flat_map(|t| t.lines()) {
        let mut fields = line.split('\t');
        let (Some(glyph), Some(name), Some(keywords)) = (fields.next(), fields.next(), fields.next())
        else {
            continue;
        };
        let Some(&i) = index.get(glyph) else { continue };
        let emoji = &mut all[i];
        let name = fold(name);
        let text = format!("{name} {}", fold(keywords));
        emoji.names.push(name);
        for word in text.split(|c: char| !c.is_alphanumeric()) {
            if !word.is_empty() && !emoji.words.iter().any(|w| w == word) {
                emoji.words.push(word.to_string());
            }
        }
    }
}

/// Lowercase text and drop accents, so "cafe" finds "café" and "grun" finds
/// "grün".
pub fn fold(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars().flat_map(char::to_lowercase) {
        match c {
            'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' => out.push('a'),
            'ç' => out.push('c'),
            'è' | 'é' | 'ê' | 'ë' => out.push('e'),
            'ì' | 'í' | 'î' | 'ï' => out.push('i'),
            'ñ' => out.push('n'),
            'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' => out.push('o'),
            'ù' | 'ú' | 'û' | 'ü' => out.push('u'),
            'ý' | 'ÿ' => out.push('y'),
            'æ' => out.push_str("ae"),
            'œ' => out.push_str("oe"),
            'ß' => out.push_str("ss"),
            c => out.push(c),
        }
    }
    out
}

/// Every query word must be a prefix of some word of the emoji's name,
/// subgroup or translations. Emoji whose name (in any language) starts
/// with the query come first.
pub fn search(all: &[Emoji], query: &str, limit: usize) -> Vec<usize> {
    let query = fold(query);
    let query = query.as_str();
    let terms: Vec<&str> = query.split_whitespace().collect();
    let mut hits: Vec<(u8, usize)> = all
        .iter()
        .enumerate()
        .filter(|(_, e)| {
            terms
                .iter()
                .all(|t| e.words.iter().any(|w| w.starts_with(t)))
        })
        .map(|(i, e)| {
            let rank = if e.names.iter().any(|n| n == query) {
                0
            } else if e.names.iter().any(|n| n.starts_with(query)) {
                1
            } else {
                2
            };
            (rank, i)
        })
        .collect();
    hits.sort_by_key(|&(rank, i)| (rank, i));
    hits.into_iter().take(limit).map(|(_, i)| i).collect()
}

/// Icon name for an emoji's pre-drawn colour image, e.g. `cosmic-ext-emoji-1f389`.
/// Must match icon_name() in res/make-emoji-icons.py.
pub fn icon_name(glyph: &str) -> String {
    let codepoints: Vec<String> = glyph.chars().map(|c| format!("{:x}", c as u32)).collect();
    format!("cosmic-ext-emoji-{}", codepoints.join("_"))
}

/// Insert text into the window that has focus once the picker or launcher
/// closes. The text is put on the clipboard and the primary selection, then
/// pasted with Shift+Insert. `copy_only` only copies it.
///
/// Typing the text itself (`wtype <text>`) does not work: Chromium-based
/// browsers and Electron apps (WhatsApp Web, Slack, ...) drop every character
/// outside the Basic Multilingual Plane, which is most emoji. Shift+Insert
/// pastes in browsers, GTK, Qt and terminals alike: browsers and GTK paste the
/// clipboard, terminals the primary selection, so both are set.
pub fn insert(text: &str, copy_only: bool) {
    copy_to_clipboard(text, false);
    if !copy_only {
        copy_to_clipboard(text, true);
        paste();
    }
}

/// Press Shift+Insert in the focused window with `wtype` (a Wayland virtual
/// keyboard). `wtype` first waits a moment so the picker window or launcher is
/// gone and focus is back on the window the user was typing in; it keeps
/// running after this program exits.
///
/// The first key `wtype` sends makes the compositor switch to `wtype`'s
/// keymap, and a modifier held across that switch is lost (Shift+Insert would
/// arrive as a bare Insert). So a lone Shift tap goes first to make the switch.
fn paste() {
    let pasted = Command::new("wtype")
        .args(["-s", "150", "-k", "Shift_L", "-M", "shift", "-k", "Insert", "-m", "shift"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
    if let Err(err) = pasted {
        eprintln!("cosmic-ext-emoji-picker: cannot run wtype, only copied: {err}");
    }
}

/// Copy text to the Wayland clipboard, or to the primary selection (what
/// middle-click and Shift+Insert in terminals paste). `wl-copy` keeps serving
/// it in the background after this program exits.
fn copy_to_clipboard(text: &str, primary: bool) {
    let mut cmd = Command::new("wl-copy");
    if primary {
        cmd.arg("--primary");
    }
    let child = cmd
        .arg("--type")
        .arg("text/plain;charset=utf-8")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
    match child {
        Ok(mut child) => {
            if let Some(mut stdin) = child.stdin.take() {
                let _ = stdin.write_all(text.as_bytes());
            }
            // wl-copy forks to keep serving; wait for the foreground part so
            // the text is offered before the paste.
            let _ = child.wait();
        }
        Err(err) => eprintln!("cosmic-ext-emoji-picker: cannot run wl-copy: {err}"),
    }
}

/// Most recently picked emoji, newest first, kept in
/// ~/.local/state/cosmic-ext-emoji-picker/recent.
pub struct Recents {
    path: Option<PathBuf>,
    items: Vec<String>,
}

/// The user's state directory (`$XDG_STATE_HOME`, else ~/.local/state). In a
/// Flatpak this is the app's own ~/.var/app/<id>/.local/state.
pub fn state_home() -> Option<PathBuf> {
    std::env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/state")))
}

impl Recents {
    pub fn load() -> Self {
        let state = state_home();
        let path = state.as_ref().map(|dir| dir.join("cosmic-ext-emoji-picker").join("recent"));
        // Keep the recents saved before the rename (cosmic-emoji-picker).
        if let (Some(dir), Some(path)) = (&state, &path) {
            let old = dir.join("cosmic-emoji-picker");
            if !path.exists() && old.join("recent").exists() {
                let _ = fs::rename(&old, path.parent().unwrap_or(dir));
            }
        }
        let items = path
            .as_ref()
            .and_then(|p| fs::read_to_string(p).ok())
            .map(|s| s.lines().filter(|l| !l.is_empty()).map(str::to_string).collect())
            .unwrap_or_default();
        Recents { path, items }
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn indices(&self, all: &[Emoji]) -> Vec<usize> {
        self.items
            .iter()
            .filter_map(|g| all.iter().position(|e| &e.glyph == g))
            .collect()
    }

    pub fn push(&mut self, glyph: &str) {
        self.items.retain(|g| g != glyph);
        self.items.insert(0, glyph.to_string());
        self.items.truncate(MAX_RECENTS);
        if let Some(path) = &self.path {
            if let Some(dir) = path.parent() {
                let _ = fs::create_dir_all(dir);
            }
            let _ = fs::write(path, self.items.join("\n") + "\n");
        }
    }
}
