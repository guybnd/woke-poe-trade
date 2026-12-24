//! The service on a made-up site, with a made-up browser window and disk.
#![allow(dead_code)]
use crate::site::{Site, until};
use std::io::{ErrorKind, Result};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;
use woke_net::http::Transport;
use woke_signin::*;

/// As Windows says it, on Linux too: below a file in a folder's place, a path is "not found".
fn said<T>(r: Result<T>) -> Result<T> { r.map_err(|e| if e.kind() == ErrorKind::NotADirectory { ErrorKind::NotFound.into() } else { e }) }
/// With "stuck-<name>" beside it, a thing isn't deleted, and that is called "not found".
fn delete(p: &Path, how: fn(&Path) -> Result<()>) -> Result<()> {
    if p.with_file_name(format!("stuck-{}", p.file_name().unwrap().display())).exists() { return Err(ErrorKind::NotFound.into()) }
    said(how(p))
}
/// As the app's own does: what wasn't there is no error.
fn quietly(r: Result<()>) -> Result<()> { match r { Err(e) if e.kind() != ErrorKind::NotFound => Err(e), _ => Ok(()) } }

pub const FILES: Files = Files {
    write: |p, b| said((woke_signin::FILES.write)(p, b)),
    remove: |p| delete(p, woke_signin::FILES.remove),
    look: |p| said((woke_signin::FILES.look)(p)),
    list: |p| said((woke_signin::FILES.list)(p)),
};

/// Windows' encryption can't run here. This only keeps the value out of plain sight.
fn turned(b: &[u8]) -> Vec<u8> { b.iter().map(|b| b ^ 0x5a).collect() }
pub const STAND_IN: Cipher = Cipher {
    save: |file, secret| {
        let dir = file.parent().unwrap();
        if dir.join("no-save").exists() { return Err(ErrorKind::NotFound.into()) }
        said(std::fs::create_dir_all(dir))?;
        // A slow disk: until the test takes this away.
        if dir.join("slow").exists() { std::fs::write(dir.join("writing"), "")? }
        while dir.join("slow").exists() { std::thread::sleep(Duration::from_millis(1)) }
        said(std::fs::write(file, turned(secret.as_bytes())))
    },
    load: |file| String::from_utf8(turned(&std::fs::read(file).ok()?)).ok(),
    forget: |file| quietly(delete(file, |p| std::fs::remove_file(p))),
    // Tried for a while, as the app's own does.
    has_asides: |dir| dir.with_file_name("web-old-1").exists(),
    clear_asides: |dir| std::fs::remove_dir_all(dir.with_file_name("web-old-1")),
    wipe: |dir, gone| {
        // Something holds a file of it: it goes to its side.
        if dir.with_file_name("held").exists() { return std::fs::rename(dir, dir.with_file_name("web-old-1")).map(|()| Some("web/EBWebView/Cookies: in use".into())) }
        let once = || if dir.join("locked").exists() { Err(std::io::Error::other("in use")) } else { quietly(delete(dir, |p| std::fs::remove_dir_all(p))).and(gone(dir)) };
        (0..50).find_map(|_| once().inspect_err(|_| std::thread::sleep(Duration::from_millis(10))).ok()).map_or_else(once, Ok).map(|()| None)
    },
};

/// The window as the player has it.
#[derive(Default)]
pub struct Shown { pub heard: Mutex<Option<Heard>>, pub opened: AtomicUsize, pub focused: AtomicUsize, pub closed: AtomicUsize }
impl Shown {
    pub fn says(&self, s: Seen) { if let Some(h) = &mut *self.heard.lock().unwrap() { h(s) } }
    pub fn count(&self) -> (usize, usize) { (self.opened.load(SeqCst), self.closed.load(SeqCst)) }
}
struct Fake(Arc<Shown>, usize);
impl Window for Fake {
    fn focus(&self) { self.0.focused.fetch_add(1, SeqCst); }
    fn close(&self) {
        // One closed late leaves the next one's alone.
        if self.0.opened.load(SeqCst) != self.1 { return }
        // It says so later, as a real one does.
        if let Some(mut h) = self.0.heard.lock().unwrap().take() {
            self.0.closed.fetch_add(1, SeqCst);
            std::thread::spawn(move || h(Seen::Closed));
        }
    }
}

pub struct Rig { pub site: Site, pub dir: PathBuf, pub shown: Arc<Shown>, pub events: Arc<Mutex<Vec<Event>>>, /** Run once, inside the next event told. */ pub then: Then, pub login: Signin }
type Then = Arc<Mutex<Option<Box<dyn FnOnce() + Send>>>>;

pub const QUICK: Times = Times {
    again: Duration::from_millis(30), patience: Duration::from_secs(20), fresh: Duration::from_secs(30), gap: Duration::ZERO, offer_gap: Duration::ZERO,
};

/// A new one each time: the background keeps the site's limits by folder, for
/// as long as the app runs.
pub fn folder(name: &str) -> PathBuf {
    // Each its own: what an earlier one left running may still write into its folder.
    static COUNT: AtomicUsize = AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!("woke-signin-{name}-{}-{}", std::process::id(), COUNT.fetch_add(1, SeqCst)));
    // Another process' of this number, which failed.
    let _ = std::fs::remove_file(&dir).or_else(|_| std::fs::remove_dir_all(&dir));
    std::fs::create_dir_all(dir.join("web/EBWebView")).unwrap();
    std::fs::write(dir.join("web/EBWebView/Cookies"), "made-up browser cookies").unwrap();
    dir
}
pub fn keep(dir: &Path, secret: &str) { (STAND_IN.save)(&dir.join("login.bin"), secret).unwrap() }

pub fn start(site: &Site, dir: PathBuf, times: Times) -> Rig { start_on(site, dir, times, site.wire(), site.wire()) }
pub fn start_on(site: &Site, dir: PathBuf, times: Times, main: Arc<dyn Transport>, probe: Arc<dyn Transport>) -> Rig {
    start_with(site, dir, times, |open| start::Web { main, probe, open: Some(open) })
}
pub fn start_with(site: &Site, dir: PathBuf, times: Times, web: impl FnOnce(Open) -> start::Web) -> Rig {
    let (shown, events) = (Arc::new(Shown::default()), Arc::new(Mutex::new(vec![])));
    let then = Then::default();
    let (theirs, to, once) = (shown.clone(), events.clone(), then.clone());
    let open: Open = Box::new(move |mut heard| {
        let n = theirs.opened.fetch_add(1, SeqCst) + 1;
        heard(Seen::Opened(7));
        *theirs.heard.lock().unwrap() = Some(heard);
        Ok(Box::new(Fake(theirs.clone(), n)))
    });
    let start::Web { main, probe, open } = web(open);
    let login = Signin::new(Parts { disk: Disk::on(dir.clone(), STAND_IN, FILES), open, main, probe, times, hear: Box::new(move |e| {
        to.lock().unwrap().push(e);
        let then = once.lock().unwrap().take();
        if let Some(f) = then { f() }
    }) });
    Rig { site: site.clone(), dir, shown, events, then, login }
}
/// Signed in as Made#0001 with the cookie "good", kept from before.
pub fn signed_in(name: &str) -> Rig { signed_in_with(name, QUICK) }
pub fn signed_in_with(name: &str, times: Times) -> Rig {
    let site = Site::new();
    site.session("good", Some("Made#0001"));
    let dir = folder(name);
    keep(&dir, "good");
    let r = start(&site, dir, times);
    assert_eq!(r.login.check(), me());
    r
}
pub fn me() -> Status { Status::In("Made#0001".into()) }

impl Rig {
    pub fn kept(&self) -> Option<String> { (STAND_IN.load)(&self.dir.join("login.bin")) }
    pub fn asks(&self) -> JoinHandle<Ended> {
        let l = self.login.clone();
        std::thread::spawn(move || l.sign_in())
    }
    pub fn window(&self, n: usize) { until("the window", || self.shown.count().0 == n && self.shown.heard.lock().unwrap().is_some()) }
    /// What a call made now carries.
    pub fn carries(&self) -> Option<String> {
        use woke_net::http::Request;
        let _ = self.login.transport().send(&Request::get("www.pathofexile.com", "/carries")).unwrap();
        self.site.asked("/carries").pop().unwrap().cookie
    }
    pub fn again(self) -> Rig {
        let (site, dir) = (self.site.clone(), self.dir.clone());
        std::mem::forget(self);
        start(&site, dir, QUICK)
    }
}
impl Drop for Rig { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.dir); } }
