//! Whose login it is, as the site's account page says, and which answers of
//! the site are a reason to ask it.
use serde_json::Value;
use woke_net::http::{Request, Response};
use woke_net::session::{Account, read_account};

pub const HOST: &str = "www.pathofexile.com";
pub const ACCOUNT_PAGE: &str = "/my-account";

pub fn request() -> Request {
    Request::get(HOST, ACCOUNT_PAGE).with("Accept", "application/json, text/html;q=0.9").stay()
}

/// The address a redirect gives is the site's own sign-in page.
fn leads_to_login(r: &Response) -> bool {
    let to = r.headers.get("location").unwrap_or_default();
    let path = to.strip_prefix("https://").and_then(|rest| rest.strip_prefix(HOST)).unwrap_or(&to);
    path.strip_prefix("/login").is_some_and(|rest| rest.is_empty() || rest.starts_with(['/', '?', '#']))
}
/// The site's own JSON error. Cloudflare refuses with a page or a line of text.
fn is_own_error(r: &Response) -> bool {
    serde_json::from_slice::<Value>(&r.body).is_ok_and(|v| v.get("error").is_some_and(|e| !e.is_null()))
}

/// The account page's answer. Only a plain "you aren't signed in" is `Out`; a
/// wait, an outage, Cloudflare's check or a page we don't know is `Unknown`.
pub fn read(r: &Response) -> Account {
    if r.headers.get("cf-mitigated").is_some() { return Account::Unknown }
    match r.status {
        200 => read_account(200, &String::from_utf8_lossy(&r.body)),
        401 => Account::Out,
        300..=399 if leads_to_login(r) => Account::Out,
        403 if is_own_error(r) => Account::Out,
        _ => Account::Unknown,
    }
}

/// Another call was turned away in a way an ended login would be. So is a
/// private profile's, or another account's stash: it is only a reason to ask.
pub fn is_refusal(r: &Response) -> bool {
    r.headers.get("cf-mitigated").is_none() && (r.status == 401 || (300..400).contains(&r.status) && leads_to_login(r) || r.status == 403 && is_own_error(r))
}

/// Seconds the site wants to be left alone for.
pub fn wait(r: &Response) -> Option<f64> {
    (r.status == 429).then(|| r.headers.get("retry-after").and_then(|s| s.trim().parse::<f64>().ok()).filter(|s| s.is_finite() && *s > 0.).unwrap_or(60.).min(24. * 3600.))
}

#[cfg(test)]
mod tests {
    use super::*;
    use woke_net::http::Headers;

    fn says(status: u16, headers: &[(&str, &str)], body: &str) -> Response {
        Response { status, headers: Headers::new(headers.iter().map(|(k, v)| (*k, *v))), body: body.into() }
    }

    #[test]
    fn only_the_site_ends_a_login() {
        let page = "<title>View Profile - Path of Exile - Made#0001</title>";
        assert_eq!(read(&says(200, &[], page)), Account::In("Made#0001".into()));
        for out in [
            says(302, &[("Location", "/login")], ""),
            says(302, &[("location", "https://www.pathofexile.com/login?returnUrl=x")], ""),
            says(401, &[], ""),
            says(403, &[], r#"{"error":{"code":6,"message":"Forbidden"}}"#),
        ] {
            assert_eq!(read(&out), Account::Out, "{out:?}");
        }
        for unknown in [
            says(429, &[("Retry-After", "60")], r#"{"error":{"code":3}}"#),
            says(403, &[("cf-mitigated", "challenge")], "<!DOCTYPE html>Just a moment..."),
            says(403, &[], "<html>Attention Required! | Cloudflare"),
            says(403, &[], "error code: 1020"),
            says(401, &[("cf-mitigated", "challenge")], ""),
            says(503, &[], "<html>Down for maintenance"),
            says(502, &[], ""),
            says(302, &[("Location", "/maintenance")], ""),
            says(302, &[("Location", "https://evil.example/login")], ""),
            says(302, &[("Location", "/loginx")], ""),
            says(302, &[], ""),
            says(200, &[], "<title>Path of Exile</title>"),
            says(200, &[], ""),
        ] {
            assert_eq!(read(&unknown), Account::Unknown, "{unknown:?}");
        }
    }

    #[test]
    fn reasons_to_ask() {
        for yes in [says(401, &[], ""), says(403, &[], r#"{"error":{"code":6}}"#), says(302, &[("Location", "/login")], "")] { assert!(is_refusal(&yes), "{yes:?}") }
        for no in [says(200, &[], r#"{"error":{"code":6}}"#), says(403, &[], "<html>"), says(403, &[], "error code: 1015"), says(429, &[], "{}"), says(500, &[], ""), says(302, &[("Location", "/x")], "")] {
            assert!(!is_refusal(&no), "{no:?}");
        }
    }

    #[test]
    fn waits() {
        assert_eq!(wait(&says(429, &[("Retry-After", "30")], "")), Some(30.));
        assert_eq!(wait(&says(429, &[("Retry-After", "soon")], "")), Some(60.));
        assert_eq!(wait(&says(503, &[("Retry-After", "30")], "")), None);
    }
}
