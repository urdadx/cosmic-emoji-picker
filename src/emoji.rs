//! Emoji data (read from the system's Unicode emoji list), search, recents
//! and clipboard handling.

use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

const EMOJI_TEST: &str = "/usr/share/unicode/emoji/emoji-test.txt";
const MAX_RECENTS: usize = 40;

#[derive(Debug, Clone)]
pub struct Emoji {
    pub glyph: String,
    pub name: String,
    pub group: String,
    /// Lowercase words from the name and subgroup, used for search.
    words: Vec<String>,
}

/// Load every fully-qualified emoji, leaving out skin-tone variants and the
/// "Component" group (bare skin tones and hair styles).
pub fn load() -> Vec<Emoji> {
    let Ok(text) = fs::read_to_string(EMOJI_TEST) else {
        eprintln!("cosmic-emoji-picker: cannot read {EMOJI_TEST}");
        return Vec::new();
    };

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
        let words = name
            .to_lowercase()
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
        });
    }
    out
}

/// Every query word must be a prefix of some word of the emoji's name or
/// subgroup. Emoji whose name starts with the query come first.
pub fn search(all: &[Emoji], query: &str, limit: usize) -> Vec<usize> {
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
            let lower = e.name.to_lowercase();
            let rank = if lower == query {
                0
            } else if lower.starts_with(query) {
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

/// Icon name for an emoji's pre-drawn colour image, e.g. `cosmic-emoji-1f389`.
/// Must match icon_name() in res/make-emoji-icons.py.
pub fn icon_name(glyph: &str) -> String {
    let codepoints: Vec<String> = glyph.chars().map(|c| format!("{:x}", c as u32)).collect();
    format!("cosmic-emoji-{}", codepoints.join("_"))
}

/// Copy text to the Wayland clipboard. `wl-copy` keeps serving the
/// clipboard in the background after this program exits.
pub fn copy_to_clipboard(text: &str) {
    let child = Command::new("wl-copy")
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
            // wl-copy forks to keep serving; wait for the foreground part.
            let _ = child.wait();
        }
        Err(err) => eprintln!("cosmic-emoji-picker: cannot run wl-copy: {err}"),
    }
}

/// Most recently picked emoji, newest first, kept in
/// ~/.local/state/cosmic-emoji-picker/recent.
pub struct Recents {
    path: Option<PathBuf>,
    items: Vec<String>,
}

impl Recents {
    pub fn load() -> Self {
        let path = std::env::var_os("XDG_STATE_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/state")))
            .map(|dir| dir.join("cosmic-emoji-picker").join("recent"));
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
