//! Links for the PC's own browser. A start on saved answers (`WOKE_SAVED_WEB`,
//! for tests) calls nobody, so it writes them down instead.
use std::sync::OnceLock;

type Note = Box<dyn Fn(&str) + Send + Sync>;
static NOTE: OnceLock<Note> = OnceLock::new();
/// Where the lines go; until then to the console.
pub fn noted_by(note: impl Fn(&str) + Send + Sync + 'static) { let _ = NOTE.set(Box::new(note)); }

/// This start calls no real site.
pub fn is_saved_start() -> bool { std::env::var_os("WOKE_SAVED_WEB").is_some() }

/// This PC itself, as the app's own page in a tab of the browser.
fn is_here(url: &str) -> bool {
    let low = url.to_ascii_lowercase();
    let Some(rest) = low.strip_prefix("http://").or_else(|| low.strip_prefix("https://")) else { return false };
    let host = rest.split(['/', '?', '#', '\\']).next().unwrap_or_default();
    let name = host.rsplit_once(':').filter(|(_, port)| port.bytes().all(|b| b.is_ascii_digit())).map_or(host, |h| h.0);
    name == "127.0.0.1" || name == "localhost"
}
fn may(url: &str, saved: bool) -> bool { !saved || is_here(url) }
/// Asked before each one. False: it is written down, and that is all.
pub fn may_open(url: &str) -> bool {
    if may(url, is_saved_start()) { return true }
    let line = format!("not opened, this start calls no real site: {url}");
    note(&line);
    false
}
/// A line for the log about a link that was clicked.
pub fn note(line: &str) { match NOTE.get() { Some(note) => note(line), None => eprintln!("{line}") } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_start_on_saved_answers_opens_only_this_pc() {
        let out = ["https://www.pathofexile.com/trade/search/Standard/abc", "https://www.pathofexile.com/trade2/search/poe2/Standard/abc", "https://poe.re/", "https://poe2.re/", "https://www.poewiki.net/wiki/Mirror", "https://www.poe2wiki.net/wiki/Mirror",
            "http://127.0.0.1.evil.example/", "http://127.0.0.1@evil.example/", "http://localhost:1@evil.example/", "https://evil.example/?http://127.0.0.1/", "http://evil.example\\@127.0.0.1/", "steam://run/238960", ""];
        for url in out { assert!(!may(url, true), "{url}"); assert!(may(url, false), "{url}") }
        for url in ["http://127.0.0.1:8080/x", "http://localhost/x", "HTTP://LOCALHOST:1?a"] { assert!(may(url, true), "{url}") }
    }
}
