//! Who is signed in to pathofexile.com, as today's stash-reader.ts asks it.
use crate::client::{Client, Inner};
use crate::cookies::Secret;
use crate::http::Request;
use crate::job::Job;
use crate::trade::poe2::INTL_SITE;
use regex::Regex;
use std::sync::LazyLock;

#[derive(Clone, Debug, PartialEq)]
pub enum Account {
    In(String),
    Out,
    /// Busy, down, or a page we don't know: it says nothing about the login.
    Unknown,
}

static TITLE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"<(?i-u:title)>\s*(?i-u:View Profile - Path of Exile - )([^<]+?)\s*</(?i-u:title)>").expect("title"));
static SOCIAL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?i-u:property="og:title")\s+(?i-u:content="View Profile - Path of Exile - )([^"]+)""#).expect("og title"));
static ENTITY: LazyLock<Regex> = LazyLock::new(|| Regex::new("&(amp|lt|gt|quot|#39|#x27);").expect("entity"));

fn profile_name(html: &str) -> Option<String> {
    let raw = TITLE.captures(html).or_else(|| SOCIAL.captures(html))?;
    let name = ENTITY.replace_all(&raw[1], |c: &regex::Captures| match &c[1] {
        "amp" => "&",
        "lt" => "<",
        "gt" => ">",
        "quot" => "\"",
        _ => "'",
    });
    Some(name.trim().to_string()).filter(|n| !n.is_empty())
}

/// The /my-account page. Signed out, it sends you to the login.
pub fn read_account(status: u16, body: &str) -> Account {
    let page = body.trim_start().starts_with('<');
    match status {
        401 | 300..=399 => Account::Out,
        403 if !page => Account::Out,
        200 => profile_name(body).map_or(Account::Unknown, Account::In),
        _ => Account::Unknown,
    }
}

impl Inner {
    fn account(&self) -> Result<Account, String> {
        let req = Request::get(INTL_SITE, "/my-account").with("Accept", "application/json, text/html;q=0.9").stay();
        let answer = self.transport.send(&req)?;
        Ok(read_account(answer.status, &String::from_utf8_lossy(&answer.body)))
    }
}

impl Client {
    pub fn account(&self) -> Job<Account> {
        self.job(|c, _| c.account())
    }
    /// The login every call from now on goes with; None signs out.
    pub fn set_session(&self, s: Option<&Secret>) {
        if let Some(jar) = self.0.transport.jar() { jar.set_session(s) }
    }
    pub fn session(&self) -> Option<Secret> {
        self.0.transport.jar()?.session()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_account_page() {
        let page = |name: &str| format!("<html><head><title>\n View Profile - Path of Exile - {name} </title></head>");
        assert_eq!(read_account(200, &page("Name#1234")), Account::In("Name#1234".into()));
        assert_eq!(read_account(200, &page("A &amp; B&#39;s#1")), Account::In("A & B's#1".into()));
        assert_eq!(read_account(200, r#"<meta property="og:title" content="View Profile - Path of Exile - Me#1">"#), Account::In("Me#1".into()));
        assert_eq!(read_account(200, "<title>Path of Exile</title>"), Account::Unknown);
    }
    #[test]
    fn signed_out_or_only_busy() {
        assert_eq!(read_account(302, ""), Account::Out);
        assert_eq!(read_account(401, ""), Account::Out);
        assert_eq!(read_account(403, "{\"error\":1}"), Account::Out);
        // Cloudflare's page says nothing about the login.
        assert_eq!(read_account(403, " <!DOCTYPE html>"), Account::Unknown);
        assert_eq!(read_account(503, ""), Account::Unknown);
    }
}
