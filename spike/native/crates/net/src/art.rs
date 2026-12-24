//! Item pictures from the game's own picture site, kept in a folder: each is
//! asked for once.
use crate::http::{Request, Transport};
use std::io::Write;
use std::path::PathBuf;
use std::sync::Arc;
use woke_base::file::{How, whole};

pub const HOST: &str = "web.poecdn.com";

pub struct Pictures { pub dir: PathBuf, pub http: Option<Arc<dyn Transport>> }

impl Pictures {
    /// The file's bytes; `None` for another site, or when it can't be had now.
    /// Waits for the answer, so not for the thread that draws.
    pub fn get(&self, url: &str) -> Option<Vec<u8>> {
        let path = url.strip_prefix("https://")?.strip_prefix(HOST).filter(|p| p.starts_with('/'))?;
        let file = self.dir.join(name(path));
        if let Ok(kept) = std::fs::read(&file) { return Some(kept) }
        let answer = self.http.as_ref()?.send(&Request::get(HOST, path)).ok()?;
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
        std::fs::remove_dir_all(dir).unwrap();
    }
}
