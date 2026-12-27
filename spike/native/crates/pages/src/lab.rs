//! Today's labyrinth layout picture from its poelab.com page. Ported from
//! main/src/woke/lab-layout.ts.
use crate::web::{Fetch, within};
use regex::Regex;
use std::time::Duration;
use url::Url;
use woke_net::http::Request;

/// Shorter than the page waits for one answer.
const WAIT: Duration = Duration::from_secs(20);

/// An https address on poelab.com. Another port or a name and password in it
/// is refused here, which today's app doesn't do.
fn ours(url: &str) -> Result<Url, String> {
    let url = Url::parse(url).map_err(|_| "Invalid URL")?;
    let host = url.host_str().unwrap_or("");
    let plain = url.port().is_none() && url.username().is_empty() && url.password().is_none();
    if url.scheme() != "https" || !plain || host != "poelab.com" && !host.ends_with(".poelab.com") { return Err("Only poelab.com pages".into()) }
    Ok(url)
}

pub fn picture(fetch: &Fetch, url: &str) -> Result<Option<String>, String> {
    let page = ours(url)?;
    let host = page.host_str().unwrap_or("").to_string();
    let req = Request::get(&host, &page[url::Position::BeforePath..url::Position::AfterQuery]).with("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64)");
    let got = within(fetch, req, WAIT).ok_or(format!("{host} stopped answering. Try again later."))??;
    if !got.ok() { return Err(format!("poelab answered {}", got.status)) }
    Ok(find(&String::from_utf8_lossy(&got.body), &page))
}

/// The picture with id notesImg, or else the first from the labfiles folder.
fn find(html: &str, page: &Url) -> Option<String> {
    let re = |s: &str| Regex::new(s).expect("a pattern");
    let (src, notes) = (re(r#"(?i)\ssrc\s*=\s*["']([^"']+)["']"#), re(r#"(?i)\sid\s*=\s*["']notesImg["']"#));
    let from = |tag: &str| src.captures(tag).map(|c| c[1].to_string());
    let tags: Vec<String> = re(r"(?i)<img\b[^>]*>").find_iter(html).map(|m| m.as_str().into()).collect();
    let pick = tags.iter().find(|t| notes.is_match(t)).and_then(|t| from(t))
        .or_else(|| tags.iter().filter_map(|t| from(t)).find(|s| s.to_ascii_lowercase().contains("labfiles")))?.replace("&amp;", "&");
    page.join(&pick).ok().filter(|u| u.scheme() == "https").map(Into::into)
}

#[cfg(test)]
mod tests {
    use super::*;
    // main/test: the same page, the same answers.
    #[test]
    fn finds_the_picture() {
        let at = |h: &str| find(h, &Url::parse("https://www.poelab.com/abc/def/").unwrap());
        assert_eq!(at(r#"<img src="https://x/a.png"><img class=y id="notesImg" src="https://www.poelab.com/wp-content/labfiles/2026.jpg?a=1&amp;b=2">"#).as_deref(), Some("https://www.poelab.com/wp-content/labfiles/2026.jpg?a=1&b=2"));
        assert_eq!(at("<IMG SRC='/wp-content/LabFiles/x.jpg'>").as_deref(), Some("https://www.poelab.com/wp-content/LabFiles/x.jpg"));
        assert_eq!(at("<img src='//cdn.x/labfiles/x.jpg'>").as_deref(), Some("https://cdn.x/labfiles/x.jpg"));
        assert_eq!(at("<img src='labfiles/x.jpg'>").as_deref(), Some("https://www.poelab.com/abc/def/labfiles/x.jpg"));
        for none in ["<img src='logo.png'>", "", "<img src='http://a/labfiles/x.jpg'>"] { assert_eq!(at(none), None) }
    }
    #[test]
    fn only_their_site() {
        assert_eq!(ours("https://www.poelab.com").unwrap().as_str(), "https://www.poelab.com/");
        assert_eq!(ours("https://POELAB.com/a?b#c").unwrap().as_str(), "https://poelab.com/a?b#c");
        for bad in ["http://www.poelab.com/", "https://poelab.com.evil.example/", "https://evil.example/poelab.com", "https://a@evil.example\\.poelab.com/", "https://evilpoelab.com/", ""] { assert!(ours(bad).is_err(), "{bad}") }
    }
}
