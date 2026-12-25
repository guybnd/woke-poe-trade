//! "Check for updates" and going back a version. The native app can't install
//! an update by itself yet: it asks GitHub for the latest release and links to
//! it, as today's portable copy does. Ported from main/src/woke/update-check.ts.
use crate::web::{Fetch, within};
use serde_json::{Value, json};
use std::time::Duration;
use woke_net::http::{Request, Response};

const RELEASES: &str = "https://github.com/guybnd/woke-poe-trade/releases";
const WAIT: Duration = Duration::from_secs(15);

fn version(v: &str) -> Option<[f64; 3]> {
    let v = v.trim();
    let parts: Vec<f64> = v.strip_prefix('v').unwrap_or(v).split('.').map(|p| p.parse().ok().filter(|_| p.bytes().all(|b| b.is_ascii_digit()))).collect::<Option<_>>()?;
    parts.try_into().ok()
}
fn failed(current: &str, message: impl Into<String>) -> Value { json!({ "kind": "error", "current": current, "message": message.into() }) }

/// GitHub's answer for the latest release, against the running version.
fn read(reply: &Response, current: &str) -> Value {
    match reply.status {
        403 | 429 => return failed(current, "GitHub is limiting checks right now. Try again in an hour."),
        404 => return failed(current, "No release found on GitHub."),
        s if !(200..300).contains(&s) => return failed(current, format!("GitHub answered {s}. Try again later.")),
        _ => {}
    }
    let Ok(body) = serde_json::from_slice::<Value>(&reply.body) else { return failed(current, "GitHub's answer couldn't be read. Try again later.") };
    let tag = body["tag_name"].as_str().unwrap_or("").trim();
    let tag = tag.strip_prefix('v').unwrap_or(tag);
    let Some(latest) = version(tag) else { return failed(current, "GitHub's latest release has no version.") };
    // A development copy's version may not read: anything published is newer.
    if version(current).is_some_and(|c| latest <= c) { return json!({ "kind": "up-to-date", "current": current }) }
    let page = body["html_url"].as_str().filter(|u| u.starts_with(&format!("{RELEASES}/tag/"))).map_or_else(|| format!("{RELEASES}/tag/v{tag}"), Into::into);
    json!({ "kind": "available", "current": current, "version": tag, "url": page })
}

pub fn check(fetch: &Fetch, current: &str) -> Value {
    let req = Request::get("api.github.com", "/repos/guybnd/woke-poe-trade/releases/latest").with("User-Agent", "woke-poe-trade (update check)").with("Accept", "application/vnd.github+json");
    match within(fetch, req, WAIT) {
        Some(Ok(reply)) => read(&reply, current),
        _ => failed(current, "Couldn't reach GitHub. Check the connection and try again."),
    }
}
/// The updater's state for the page: nothing it does by itself.
pub fn state() -> Value { json!({ "state": "initial" }) }
/// Going back isn't offered: the page then shows no row for it.
pub fn rollback(current: &str) -> Value {
    json!({ "offered": false, "current": current, "previous": null, "today": null, "leaves": false, "phase": "idle", "target": null, "progress": null, "error": null, "skip": null })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn reply(status: u16, body: Value) -> Response { Response { status, body: body.to_string().into_bytes(), ..Default::default() } }
    #[test]
    fn reads_githubs_answer() {
        let at = |tag: &str, cur: &str| read(&reply(200, json!({ "tag_name": tag, "html_url": "https://evil.example/" })), cur);
        assert_eq!(at("v1.330.48", "1.330.47"), json!({ "kind": "available", "current": "1.330.47", "version": "1.330.48", "url": format!("{RELEASES}/tag/v1.330.48") }));
        for cur in ["1.330.48", "1.331.0"] { assert_eq!(at("v1.330.48", cur)["kind"], "up-to-date") }
        assert_eq!(at("1.330.9", "1.330.10")["kind"], "up-to-date");
        assert_eq!(at("v1.330.48", "dev")["kind"], "available");
        assert_eq!(at("latest", "1.0.0")["message"], "GitHub's latest release has no version.");
        assert_eq!(read(&reply(500, json!({})), "1.0.0")["message"], "GitHub answered 500. Try again later.");
        assert_eq!(read(&reply(403, json!({})), "1.0.0")["kind"], "error");
        assert_eq!(read(&Response { status: 200, body: b"<html>".to_vec(), ..Default::default() }, "1.0.0")["kind"], "error");
    }
}
