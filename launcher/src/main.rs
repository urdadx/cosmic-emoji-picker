//! pop-launcher plugin: type `emoji <words>` or `:<words>` in the COSMIC
//! launcher to search emoji and kaomoji; activating a result pastes it into the
//! window that had focus (it stays on the clipboard too).
//!
//! pop-launcher talks to plugins with one JSON message per line on
//! stdin/stdout.

use std::io::{self, BufRead, Write};

#[path = "../../src/emoji.rs"]
mod emoji;

use emoji::{Emoji, Recents};
use serde::{Deserialize, Serialize};

const MAX_RESULTS: usize = 24;
const APP_ICON: &str = "io.github.urdadx.CosmicExtEmojiPicker";

#[derive(Deserialize)]
enum Request {
    Activate(u32),
    ActivateContext { id: u32 },
    Complete(u32),
    Context(u32),
    Exit,
    Interrupt,
    Quit(u32),
    Search(String),
}

#[derive(Serialize)]
enum IconSource {
    Name(String),
}

#[derive(Serialize)]
struct SearchResult {
    id: u32,
    name: String,
    description: String,
    icon: Option<IconSource>,
}

#[derive(Serialize)]
enum Response {
    Append(SearchResult),
    Clear,
    Close,
    Finished,
}

fn send(out: &mut impl Write, response: &Response) {
    if let Ok(line) = serde_json::to_string(response) {
        let _ = writeln!(out, "{line}");
        let _ = out.flush();
    }
}

/// Strip the `emoji` / `:` prefix the launcher passes through.
fn query_words(query: &str) -> String {
    let q = query.trim_start();
    let rest = if let Some(r) = q.strip_prefix(':') {
        r
    } else if q.len() >= 5 && q[..5].eq_ignore_ascii_case("emoji") {
        &q[5..]
    } else {
        q
    };
    rest.trim().to_lowercase()
}

fn main() {
    let all: Vec<Emoji> = emoji::load();
    let mut recents = Recents::load();
    // Indices into `all` for the results currently on screen; result id = position.
    let mut shown: Vec<usize> = Vec::new();

    let stdin = io::stdin();
    let mut out = io::stdout().lock();

    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        let Ok(request) = serde_json::from_str::<Request>(&line) else {
            continue;
        };
        match request {
            Request::Search(query) => {
                let words = query_words(&query);
                shown = if words.is_empty() {
                    recents.indices(&all).into_iter().take(MAX_RESULTS).collect()
                } else {
                    emoji::search(&all, &words, MAX_RESULTS)
                };
                for (id, &i) in shown.iter().enumerate() {
                    let e = &all[i];
                    let result = if e.is_kaomoji() {
                        // Kaomoji are plain text, so the launcher can show them.
                        SearchResult {
                            id: id as u32,
                            name: e.glyph.clone(),
                            description: format!("{} · {} · Enter to insert", e.group, e.name),
                            icon: Some(IconSource::Name(APP_ICON.to_string())),
                        }
                    } else {
                        SearchResult {
                            id: id as u32,
                            // The emoji itself is shown as an image icon: the
                            // launcher's text font can't be relied on for emoji.
                            name: e.name.clone(),
                            description: format!("{} · Enter to insert", e.group),
                            icon: Some(IconSource::Name(emoji::icon_name(&e.glyph))),
                        }
                    };
                    send(&mut out, &Response::Append(result));
                }
                send(&mut out, &Response::Finished);
            }
            Request::Activate(id) | Request::ActivateContext { id } => {
                if let Some(&i) = shown.get(id as usize) {
                    let glyph = all[i].glyph.clone();
                    emoji::insert(&glyph, false);
                    recents.push(&glyph);
                }
                send(&mut out, &Response::Close);
            }
            Request::Interrupt => send(&mut out, &Response::Clear),
            Request::Exit => break,
            Request::Complete(_) | Request::Context(_) | Request::Quit(_) => {}
        }
    }
}
