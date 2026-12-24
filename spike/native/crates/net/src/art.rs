//! Item pictures from the game's own picture site, and the Lab's layouts, kept in
//! a folder: each is asked for once.
use crate::http::{Request, Transport};
use std::io::Write;
use std::path::PathBuf;
use std::sync::Arc;
use woke_base::file::{How, whole};

pub const HOST: &str = "web.poecdn.com";
/// Where the day's Lab layouts are: pictures from there, and nothing else of that site.
const LAB: &str = "www.poelab.com";
const PICTURES: [&str; 5] = [".jpg", ".jpeg", ".png", ".webp", ".gif"];

/// The site and the path of a picture we may ask for.
fn allowed(url: &str) -> Option<(&'static str, &str)> {
    let rest = url.strip_prefix("https://")?;
    let on = |host: &str| rest.strip_prefix(host).filter(|p| p.starts_with('/'));
    if let Some(path) = on(HOST) { return Some((HOST, path)) }
    let path = on(LAB)?;
    let file = path.split(['?', '#']).next()?.to_ascii_lowercase();
    (PICTURES.iter().any(|p| file.ends_with(p)) && !path.contains(['\r', '\n', ' '])).then_some((LAB, path))
}

pub struct Pictures { pub dir: PathBuf, pub http: Option<Arc<dyn Transport>> }

impl Pictures {
    /// The file's bytes; `None` for another site, or when it can't be had now.
    /// Waits for the answer, so not for the thread that draws.
    pub fn get(&self, url: &str) -> Option<Vec<u8>> {
        let (host, path) = allowed(url)?;
        let file = self.dir.join(name(path));
        if let Ok(kept) = std::fs::read(&file) { return Some(kept) }
        let answer = self.http.as_ref()?.send(&Request::get(host, path)).ok()?;
        if !answer.ok() || answer.body.is_empty() { return None }
        // A picture that can't be kept is still shown. Renamed into place, so a half-written one is never read.
        let half = file.with_extension(format!("{:?}", std::thread::current().id()).replace(['(', ')'], ""));
        let _ = std::fs::create_dir_all(&self.dir);
        let _ = whole(&file, &How { beside: &half, waits: &[], flush: false }, |f| f.write_all(&answer.body));
        Some(answer.body)
    }
}

/// The path's hash (FNV-1a) and its own file name.
fn name(path: &str) -> String {
    let hash = path.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3));
    let last = path.rsplit('/').next().unwrap_or("").split('?').next().unwrap_or("");
    let last: String = last.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '.').take(60).collect();
    format!("{hash:016x}-{last}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::http::Response;
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct Site(AtomicUsize);
    impl Transport for Site {
        fn send(&self, _: &Request) -> Result<Response, String> {
            self.0.fetch_add(1, Ordering::SeqCst);
            Ok(Response { status: 200, body: b"png".to_vec(), ..Default::default() })
        }
    }

    #[test]
    fn asks_once_and_only_the_picture_site() {
        let dir = std::env::temp_dir().join(format!("woke-art-{}", std::process::id()));
        let site = Arc::new(Site(AtomicUsize::new(0)));
        let p = Pictures { dir: dir.clone(), http: Some(site.clone()) };
        assert_eq!(p.get("https://web.poecdn.com/gen/image/a/../x.png").as_deref(), Some(&b"png"[..]));
        assert!(p.get("https://web.poecdn.com/gen/image/a/../x.png").is_some());
        assert!(p.get("https://web.poecdn.com.evil.example/x.png").is_none());
        assert!(p.get("http://web.poecdn.com/x.png").is_none());
        assert_eq!(site.0.load(Ordering::SeqCst), 1);
        // The Lab's layouts are pictures; the rest of that site isn't ours to load.
        assert!(p.get("https://www.poelab.com/wp-content/labfiles/2026-11-04_uber.jpg").is_some());
        for no in ["https://www.poelab.com/wfbra", "https://www.poelab.com/x.php?a=.jpg", "http://www.poelab.com/x.jpg", "https://www.poelab.com.evil.example/x.jpg", "https://poelab.example/x.jpg"] { assert!(p.get(no).is_none(), "{no}") }
        assert_eq!(site.0.load(Ordering::SeqCst), 2);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
