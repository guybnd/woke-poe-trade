//! GitHub links for problem reports, with the player's name taken out. Nothing
//! is sent: the link opens GitHub's own page, filled in. Ported from
//! ipc/issue-report.ts.
use regex::{Regex, RegexBuilder};
use serde_json::{Value, json};
use std::sync::OnceLock;

pub const ISSUES: &str = "https://github.com/guybnd/woke-poe-trade/issues/new";
/// GitHub refuses very long links.
pub const LIMIT: usize = 7500;
const NOTE: &str = "Log copied to clipboard, paste it here.";

#[derive(Clone, Debug, Default)]
pub struct Names { pub home: Option<String>, pub user: Option<String>, /** The game account and characters. */ pub names: Vec<String> }

fn any_case(pattern: &str) -> Regex { RegexBuilder::new(pattern).case_insensitive(true).build().expect("a pattern") }
fn fixed() -> &'static [(Regex, &'static str); 3] {
    static ALL: OnceLock<[(Regex, &'static str); 3]> = OnceLock::new();
    ALL.get_or_init(|| [
        (any_case(r#"([A-Za-z]:[\\/]+Users[\\/]+)[^\\/\s"'<>]+"#), "${1}<user>"),
        (Regex::new(r#"(/(?:home|Users)/)[^/\s"'<>]+"#).expect("a pattern"), "${1}<user>"),
        (any_case(r#"(POESESSID[=:"'\s]+)[0-9a-f]{16,}"#), "${1}<hidden>"),
    ])
}
/// `word` where it isn't part of a longer name.
fn hide_word(text: &str, word: &str, with: &str) -> String {
    let find = any_case(&regex::escape(word));
    let part = |c: char, hash: bool| c == '_' || c.is_alphanumeric() || (hash && c == '#');
    let (mut out, mut done, mut from) = (String::new(), 0, 0);
    while let Some(m) = find.find_at(text, from) {
        if text[..m.start()].chars().next_back().is_some_and(|c| part(c, true)) || text[m.end()..].chars().next().is_some_and(|c| part(c, false)) {
            from = m.start() + text[m.start()..].chars().next().map_or(1, char::len_utf8);
            continue;
        }
        out.push_str(&text[done..m.start()]);
        out.push_str(with);
        (done, from) = (m.end(), m.end());
    }
    out + &text[done..]
}
fn utf16(s: &str) -> usize { s.encode_utf16().count() }
/// `s.slice(0, n)`.
fn cut(s: &str, n: usize) -> String {
    let mut left = n;
    s.chars().take_while(|c| { let fits = c.len_utf16() <= left; left = left.saturating_sub(c.len_utf16()); if !fits { left = 0 } fits }).collect()
}

/// `with_names`: also the game account and characters. Not in what the player
/// typed, whose words stay as they are.
pub fn scrub(text: &str, names: &Names, with_names: bool) -> String {
    let mut out = text.to_string();
    if let Some(home) = names.home.as_deref().map(|h| h.trim_end_matches(['\\', '/'])).filter(|h| utf16(h) > 3) {
        let parts: Vec<String> = Regex::new(r"[\\/]+").expect("a pattern").split(home).map(regex::escape).collect();
        out = any_case(&parts.join(r"[\\/]+")).replace_all(&out, "~").into_owned();
    }
    for (find, with) in fixed() { out = find.replace_all(&out, *with).into_owned() }
    if let Some(user) = names.user.as_deref().filter(|u| utf16(u) >= 3) { out = hide_word(&out, user, "<user>") }
    if with_names {
        // Longest first, so "Name#1234" goes whole before "Name" alone.
        let mut own: Vec<&str> = names.names.iter().map(|n| n.trim()).filter(|n| utf16(n) >= 3).collect();
        own.sort_by_key(|n| std::cmp::Reverse(utf16(n)));
        for n in own { out = hide_word(&out, n, "<name>") }
    }
    out
}

#[derive(Clone, Debug, Default)]
pub struct Draft {
    /// "bug", "idea" or "crash".
    pub kind: &'static str,
    pub title: String,
    pub text: String,
    pub prompt: Option<&'static str>,
    pub hint: Option<&'static str>,
    pub info: Vec<String>,
    pub error: String,
    pub overlay_errors: String,
    pub log: String,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Issue { pub url: String, pub title: String, pub body: String, pub labels: &'static str, /** The whole log, when only its end fits the link. */ pub clipboard: Option<String>, pub log_lines: usize, pub log_lines_shown: usize }
impl Issue {
    pub fn json(&self) -> Value {
        json!({ "url": self.url, "title": self.title, "body": self.body, "labels": self.labels, "clipboard": self.clipboard, "logLines": self.log_lines, "logLinesShown": self.log_lines_shown })
    }
}

fn form(s: &str) -> String {
    let mut out = String::with_capacity(s.len() * 2);
    for b in s.bytes() {
        match b {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'*' | b'-' | b'.' | b'_' => out.push(b as char),
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}
pub fn link(title: &str, body: &str, labels: &str) -> String { format!("{ISSUES}?title={}&body={}&labels={}", form(title), form(body), form(labels)) }

fn block(label: &str, text: &str) -> String {
    let t = text.trim().replace("```", "`\u{200b}``");
    if t.is_empty() { t } else { format!("\n\n<details><summary>{label}</summary>\n\n```\n{t}\n```\n</details>") }
}
fn shorter(s: &str) -> String { cut(s, utf16(s) * 3 / 4) }

pub fn build(draft: &Draft, names: &Names, limit: usize) -> Issue {
    let typed = |t: &str| scrub(t, names, false);
    let labels = match draft.kind { "idea" => "enhancement", "crash" => "crash", _ => "bug" };
    let mut title = cut(&typed(draft.title.trim()), 120);
    if title.is_empty() { title = match draft.kind { "idea" => "Idea", "crash" => "Crash", _ => "Problem report" }.into() }
    let log = scrub(&draft.log, names, true);
    let log: Vec<&str> = if draft.log.is_empty() { vec![] } else { log.trim_end().split('\n').collect() };
    let mut error = cut(&scrub(&draft.error, names, true), 2500);
    let mut overlay = cut(&scrub(&draft.overlay_errors, names, true), 1500);
    let mut text = typed(draft.text.trim());
    let mut info: Vec<String> = draft.info.iter().take(12).map(|l| cut(&typed(l), 300)).collect();

    let (mut shown, mut log_cut, mut text_cut) = (&log[..], false, false);
    loop {
        let mut head = vec![];
        if let Some(p) = draft.prompt { head.push(format!("**{p}**{}", draft.hint.map_or(String::new(), |h| format!("\n<!-- {h} -->\n\n")))) }
        if !text.is_empty() { head.push(format!("{text}{}", if text_cut { "\n\n(cut short: too long for a link)" } else { "" })) }
        if !info.is_empty() { head.push(format!("**Details** (added by the app)\n{}", info.iter().map(|l| format!("- {l}")).collect::<Vec<_>>().join("\n"))) }
        let label = if log_cut { format!("Log (last {} of {} lines)", shown.len(), log.len()) } else { "Log".into() };
        let body = head.join("\n\n") + &block("Error", &error) + &block("Overlay errors", &overlay)
            + &if log_cut { format!("\n\n**{NOTE}**") } else { String::new() } + &block(&label, &shown.join("\n"));
        let url = link(&title, &body, labels);
        let done = |url| Issue { url, title: title.clone(), body: body.clone(), labels, clipboard: log_cut.then(|| log.join("\n")), log_lines: log.len(), log_lines_shown: shown.len() };
        if url.len() <= limit { return done(url) }
        if !shown.is_empty() {
            // The end of a log is where things went wrong.
            log_cut = true;
            shown = if shown.len() > 4 { &shown[shown.len().div_ceil(4)..] } else { &[] };
        } else if utf16(&text) > 200 {
            text_cut = true;
            text = shorter(&text);
        } else if utf16(&error) + utf16(&overlay) > 200 {
            (error, overlay) = (shorter(&error), shorter(&overlay));
        } else if info.pop().is_none() {
            // The link itself, on a whole character.
            let mut end = limit;
            let bytes = url.as_bytes();
            loop {
                if bytes[end - 1] == b'%' { end -= 1 } else if bytes[end - 2] == b'%' { end -= 2 }
                // The next byte carries on this character: step back over it.
                let next = url.get(end..end + 3).filter(|n| n.starts_with('%')).and_then(|n| u8::from_str_radix(&n[1..], 16).ok());
                if !next.is_some_and(|b| b & 0xc0 == 0x80) { break }
                end -= 3;
            }
            return done(url[..end].to_string());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn names() -> Names { Names { home: Some(r"C:\Users\Sam Doe".into()), user: Some("Sam Doe".into()), names: vec!["Hero".into(), "Hero#1234".into(), "Bug".into()] } }

    #[test]
    fn a_players_name_goes() {
        let s = |t: &str| scrub(t, &names(), true);
        assert_eq!(s(r"at c:/users/sam doe\x.js"), r"at ~\x.js");
        assert_eq!(s(r"D:\Users\other\f and /home/me/f"), r"D:\Users\<user>\f and /home/<user>/f");
        assert_eq!(s("Hero#1234 slain; Hero, Heroes, _Hero, hero"), "<name> slain; <name>, Heroes, _Hero, <name>");
        assert_eq!(s("POESESSID=0123456789abcdef0123"), "POESESSID=<hidden>");
        assert_eq!(scrub("Bug for Sam Doe", &names(), false), "Bug for <user>");
    }
    #[test]
    fn a_long_log_goes_to_the_clipboard() {
        let log = (0..400).map(|i| format!("line {i} of Hero")).collect::<Vec<_>>().join("\n");
        let i = build(&Draft { kind: "bug", title: "x".into(), text: "y".into(), log, ..Default::default() }, &names(), LIMIT);
        assert!(i.url.len() <= LIMIT && i.log_lines == 400 && i.log_lines_shown < 400 && i.body.contains(NOTE));
        assert!(i.clipboard.unwrap().ends_with("line 399 of <name>") && i.body.contains(&format!("Log (last {} of 400 lines)", i.log_lines_shown)));
    }
    #[test]
    fn never_past_the_limit_nor_inside_a_character() {
        for limit in 400..420 {
            let i = build(&Draft { kind: "idea", title: "中".repeat(200), text: "文".repeat(9000), error: "é".repeat(4000), ..Default::default() }, &Names::default(), limit);
            assert!(i.url.len() <= limit);
            let q = i.url.split_once('?').unwrap().1;
            let mut bytes = vec![];
            let mut c = q.bytes();
            while let Some(b) = c.next() {
                if b == b'%' { bytes.push(u8::from_str_radix(&format!("{}{}", c.next().unwrap() as char, c.next().unwrap() as char), 16).unwrap()) } else { bytes.push(b) }
            }
            assert!(String::from_utf8(bytes).is_ok(), "{limit}");
        }
    }
}
