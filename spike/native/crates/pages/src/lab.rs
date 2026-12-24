//! Today's labyrinth layout picture from its poelab.com page. Ported from
//! main/src/woke/lab-layout.ts.
use crate::web::{Fetch, within};
use regex::Regex;
use std::time::Duration;
use woke_net::http::Request;

/// Shorter than the page waits for one answer.
const WAIT: Duration = Duration::from_secs(20);

/// An https address on poelab.com as its host and path.
fn ours(url: &str) -> Option<(String, String)> {
    let rest = url.get(..8).filter(|s| s.eq_ignore_ascii_case("https://")).map(|_| &url[8..])?.split('#').next()?;
    let (host, path) = rest.split_at(rest.find(['/', '?']).unwrap_or(rest.len()));
    let host = host.to_ascii_lowercase();
    if host != "poelab.com" && !host.ends_with(".poelab.com") || host.contains(['@', ':', '\\']) { return None }
    Some((host, if path.starts_with('/') { path.into() } else { format!("/{path}") }))
}

pub fn picture(fetch: &Fetch, url: &str) -> Result<Option<String>, String> {
    let (host, path) = ours(url).ok_or("Only poelab.com pages")?;
    let req = Request::get(&host, path.clone()).with("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64)");
    let got = within(fetch, req, WAIT).ok_or(format!("{host} stopped answering. Try again later."))??;
    if !got.ok() { return Err(format!("poelab answered {}", got.status)) }
    Ok(find(&String::from_utf8_lossy(&got.body), &host, &path))
}

/// The picture with id notesImg, or else the first from the labfiles folder.
fn find(html: &str, host: &str, path: &str) -> Option<String> {
    let re = |s: &str| Regex::new(s).expect("a pattern");
    let (src, notes) = (re(r#"(?i)\ssrc\s*=\s*["']([^"']+)["']"#), re(r#"(?i)\sid\s*=\s*["']notesImg["']"#));
    let from = |tag: &str| src.captures(tag).map(|c| c[1].to_string());
    let tags: Vec<String> = re(r"(?i)<img\b[^>]*>").find_iter(html).map(|m| m.as_str().into()).collect();
    let pick = tags.iter().find(|t| notes.is_match(t)).and_then(|t| from(t))
        .or_else(|| tags.iter().filter_map(|t| from(t)).find(|s| s.to_ascii_lowercase().contains("labfiles")))?.replace("&amp;", "&");
    let pick = pick.trim();
    match pick.split_once(':') {
        Some((kind, _)) if !kind.contains(['/', '?', '#']) => kind.eq_ignore_ascii_case("https").then(|| pick.into()),
        _ if pick.starts_with("//") => Some(format!("https:{pick}")),
        _ if pick.starts_with('/') => Some(format!("https://{host}{pick}")),
        _ => {
            let folder = path.split('?').next().unwrap_or("/");
            Some(format!("https://{host}{}{}", &folder[..=folder.rfind('/').unwrap_or(0)], pick.trim_start_matches("./")))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    // main/test: the same page, the same answers.
    #[test]
    fn finds_the_picture() {
        let at = |h: &str| find(h, "www.poelab.com", "/abc/def/");
        assert_eq!(at(r#"<img src="https://x/a.png"><img class=y id="notesImg" src="https://www.poelab.com/wp-content/labfiles/2026.jpg?a=1&amp;b=2">"#).as_deref(), Some("https://www.poelab.com/wp-content/labfiles/2026.jpg?a=1&b=2"));
        assert_eq!(at("<IMG SRC='/wp-content/LabFiles/x.jpg'>").as_deref(), Some("https://www.poelab.com/wp-content/LabFiles/x.jpg"));
        assert_eq!(at("<img src='//cdn.x/labfiles/x.jpg'>").as_deref(), Some("https://cdn.x/labfiles/x.jpg"));
        assert_eq!(at("<img src='labfiles/x.jpg'>").as_deref(), Some("https://www.poelab.com/abc/def/labfiles/x.jpg"));
        for none in ["<img src='logo.png'>", "", "<img src='http://a/labfiles/x.jpg'>"] { assert_eq!(at(none), None) }
    }
    #[test]
    fn only_their_site() {
        assert_eq!(ours("https://www.poelab.com"), Some(("www.poelab.com".into(), "/".into())));
        assert_eq!(ours("https://POELAB.com/a?b#c"), Some(("poelab.com".into(), "/a?b".into())));
        for bad in ["http://www.poelab.com/", "https://poelab.com.evil.example/", "https://evil.example/poelab.com", "https://a@evil.example\\.poelab.com/", "https://evilpoelab.com/", ""] { assert_eq!(ours(bad), None, "{bad}") }
    }
}
