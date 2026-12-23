//! The client's cookies, kept here and not by WinHTTP: it can't be handed one,
//! can't forget one, and would send the login on after a redirect.
use crate::job::lock;
use std::fmt;
use std::sync::Mutex;

/// The pathofexile.com login.
pub const SESSION: &str = "POESESSID";
const HOME: &str = "pathofexile.com";

/// The login's value. It prints as dots, so it can't end up in a log.
#[derive(Clone, PartialEq)]
pub struct Secret(String);
impl Secret {
    /// None for what can't be a cookie's value.
    pub fn new(value: impl Into<String>) -> Option<Secret> {
        let value = value.into();
        let plain = |b: u8| b.is_ascii_graphic() && !matches!(b, b';' | b',' | b'"' | b'\\');
        (!value.is_empty() && value.len() <= 4096 && value.bytes().all(plain)).then_some(Secret(value))
    }
    /// The value itself: for the request, and for the encrypted file.
    pub fn expose(&self) -> &str {
        &self.0
    }
}
impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("Secret(...)")
    }
}

struct Cookie {
    name: String,
    value: String,
    domain: String,
    /// Sent to the domain's other hosts too.
    wide: bool,
    path: String,
}

/// Lives as long as the client. An expiry date only counts when it's past: the
/// site's way to take a cookie back.
#[derive(Default)]
pub struct Jar(Mutex<Vec<Cookie>>);

fn within(host: &str, domain: &str) -> bool {
    host == domain || host.strip_suffix(domain).is_some_and(|h| h.ends_with('.'))
}
fn is_login(c: &Cookie) -> bool {
    c.name == SESSION && within(&c.domain, HOME)
}
fn covers(path: &str, own: &str) -> bool {
    path.strip_prefix(own).is_some_and(|rest| own.ends_with('/') || rest.is_empty() || rest.starts_with(['/', '?']))
}

impl Jar {
    /// The Cookie header for a request.
    pub fn header(&self, host: &str, path: &str) -> Option<String> {
        let all = lock(&self.0);
        let mine: Vec<String> =
            all.iter().filter(|c| (c.domain == host || c.wide && within(host, &c.domain)) && covers(path, &c.path)).map(|c| format!("{}={}", c.name, c.value)).collect();
        (!mine.is_empty()).then(|| mine.join("; "))
    }

    /// Keeps what a Set-Cookie header says.
    pub fn take(&self, host: &str, set: &str) {
        let mut parts = set.split(';').map(str::trim);
        let Some((name, value)) = parts.next().and_then(|p| p.split_once('=')) else { return };
        let (name, value) = (name.trim(), value.trim());
        if name.is_empty() || set.bytes().any(|b| b.is_ascii_control()) { return }
        let mut c = Cookie { name: name.into(), value: value.into(), domain: host.into(), wide: false, path: "/".into() };
        let (mut gone, mut age) = (false, None);
        for (key, v) in parts.map(|p| p.split_once('=').unwrap_or((p, ""))) {
            match key.trim().to_ascii_lowercase().as_str() {
                "domain" => {
                    let d = v.trim().trim_start_matches('.').to_ascii_lowercase();
                    // Another site's, or one for every site under "com".
                    if !d.contains('.') || !within(host, &d) { return }
                    (c.domain, c.wide) = (d, true);
                }
                "path" if v.trim().starts_with('/') => c.path = v.trim().into(),
                "max-age" => age = v.trim().parse::<i64>().ok(),
                "expires" => gone = v.split([' ', '-', ',']).any(|w| matches!(w, "1970" | "1980" | "2000" | "70")),
                _ => {}
            }
        }
        if let Some(s) = age { gone = s <= 0 }
        let mut all = lock(&self.0);
        // One login, wherever it was set.
        all.retain(|o| if is_login(&c) { !is_login(o) } else { o.name != c.name || o.domain != c.domain || o.path != c.path });
        if !gone { all.push(c) }
    }

    pub fn session(&self) -> Option<Secret> {
        lock(&self.0).iter().find(|c| is_login(c)).and_then(|c| Secret::new(c.value.as_str()))
    }
    /// None signs out.
    pub fn set_session(&self, s: Option<&Secret>) {
        let mut all = lock(&self.0);
        all.retain(|c| !is_login(c));
        if let Some(s) = s {
            all.push(Cookie { name: SESSION.into(), value: s.0.clone(), domain: HOME.into(), wide: true, path: "/".into() });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const WWW: &str = "www.pathofexile.com";

    #[test]
    fn the_login_goes_to_the_site_only() {
        let jar = Jar::default();
        jar.set_session(Secret::new("made-up").as_ref());
        assert_eq!(jar.header(WWW, "/api/trade/search/x").as_deref(), Some("POESESSID=made-up"));
        for other in ["poe.ninja", "web.poecdn.com", "pathofexile.tw", "evilpathofexile.com", "pathofexile.com.evil.example"] {
            assert_eq!(jar.header(other, "/"), None, "{other}");
        }
        jar.set_session(None);
        assert_eq!(jar.header(WWW, "/"), None);
        assert_eq!(jar.session(), None);
    }

    #[test]
    fn the_site_changes_it_or_takes_it_back() {
        let jar = Jar::default();
        jar.set_session(Secret::new("one").as_ref());
        jar.take(WWW, "POESESSID=two; path=/; domain=.pathofexile.com; secure; HttpOnly");
        assert_eq!(jar.header(WWW, "/").as_deref(), Some("POESESSID=two"));
        jar.take(WWW, "POESESSID=three");
        assert_eq!(jar.header(WWW, "/").as_deref(), Some("POESESSID=three"));
        jar.take(WWW, "POESESSID=x; expires=Thu, 01-Jan-1970 00:00:01 GMT; Max-Age=0");
        assert_eq!(jar.header(WWW, "/"), None);
    }

    #[test]
    fn other_cookies() {
        let jar = Jar::default();
        jar.take(WWW, "a=1; Path=/api; Partitioned");
        jar.take(WWW, "b=2; Domain=com");
        jar.take(WWW, "c=3; Domain=poe.ninja");
        jar.take(WWW, "no value");
        assert_eq!(jar.header(WWW, "/api/leagues?x=1").as_deref(), Some("a=1"));
        assert_eq!(jar.header(WWW, "/apiary"), None);
        assert_eq!(jar.header("ru.pathofexile.com", "/api/x"), None);
    }

    #[test]
    fn a_secret_never_prints() {
        assert_eq!(format!("{:?}", Secret::new("made-up")), "Some(Secret(...))");
        for bad in ["", "a;b", "a\r\nX: y", "a b"] {
            assert!(Secret::new(bad).is_none());
        }
    }
}
