#![cfg(windows)]
//! The only places with a browser engine: a window for signing in to
//! pathofexile.com, one for the trade site beside a price check, and one for
//! the app's own tools that aren't native (`page`). Each is
//! made when asked for, on a thread of its own; closed, its thread and every
//! browser process end.
//!
//! The page is Edge's own engine (WebView2), which Windows has. The person
//! types their details into the site's own page. Nothing here reads a site's page
//! or puts anything in it: no scripts, no messages, no autofill. Only the
//! site's login cookie is asked for, once a page of the site has loaded.
pub mod above;
mod empty;
mod ending;
mod loader;
pub mod body;
pub mod page;
pub mod vault;
mod window;

use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::Duration;
pub use empty::{asides, clear_asides};
pub use ending::{browsers_on, end_all, end_left};
pub use window::{address, is_asleep, is_visible, no_files, read_login};
use webview2_com::Microsoft::Web::WebView2::Win32::{ICoreWebView2, ICoreWebView2Controller};
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::PostMessageW;

#[derive(Clone, Copy, Debug)]
pub enum Place {
    /// In the middle of the screen, with a title bar, over everything; sizes at 100% scale.
    Middle { w: i32, h: i32 },
    /// The same as any program's window: it takes the keyboard, and others can cover it.
    Window { w: i32, h: i32 },
    /// Exactly here, with no frame, in real pixels.
    At { x: i32, y: i32, w: i32, h: i32 },
    /// The same, hidden at first and see-through where the page is.
    Over { x: i32, y: i32, w: i32, h: i32 },
    /// In this window of another thread's, as large as `Browser::size` says. It ends with that one.
    Inside { parent: isize },
}

/// A page of the app's own.
#[derive(Clone)]
pub struct Own { pub desk: page::Desk, /** Runs before the page's own scripts. */ pub script: String, /** The window alone, for other pages: it has none of its own, and a browser runs only while one of those is there ([`page::browser`]). */ pub alone: bool }

/// Whether a window may open on its folder: not while a sign-out has to empty it first.
pub trait Gate: Send + Sync {
    /// Waits for a sign-out under way. False: what it should have deleted is still there.
    fn waits(&self) -> bool;
    /// The same at this moment, asked once the folder is held.
    fn is_open(&self) -> bool;
    /// The app's login, if its browser is to have it. Its own copy can be lost:
    /// Edge writes a new cookie down up to half a minute late, and a crash or a
    /// power cut before that leaves the app signed in and the browser not.
    fn kept(&self) -> Option<Kept> { None }
    /// The browser has this other one. Asks the site, on a thread of its own:
    /// true when it is a visitor's, and `kept` belongs in its place.
    fn is_nobodys(&self, _value: String) -> bool { false }
}
/// A login for one site's browser. Not `Debug`: it must not end up in a log.
pub struct Kept { /** "https://www.pathofexile.com". */ pub site: String, /** Of the cookie, as the site's own has it: ".pathofexile.com". */ pub domain: String, pub name: String, pub value: String }
type Fill = Box<dyn FnOnce(&ICoreWebView2Controller, &ICoreWebView2) -> windows::core::Result<()> + Send>;
/// What only some windows have.
#[derive(Default)]
pub struct Extra {
    pub gate: Option<Arc<dyn Gate>>,
    /// Runs on the window's thread once its page can be had, before the first address.
    pub fill: Option<Fill>,
}

#[derive(Clone)]
pub struct Options {
    pub title: String,
    pub url: String,
    pub place: Place,
    /// The browser's own files. Windows sharing a folder share their logins.
    pub data: PathBuf,
    /// Links that want a new window open in this one (Steam's sign-in); otherwise they do nothing.
    pub new_windows_here: bool,
    /// The site and the name of the cookie to hand over, "https://www.pathofexile.com" and "POESESSID".
    pub login: Option<(String, String)>,
    /// Only the app's own page, at `page::SITE`; links to elsewhere are told as `Link`.
    pub own: Option<Own>,
}

impl Options {
    /// The app's tools over the game, hidden at first. `kept`: the app's own
    /// folder. A browser of its own: the login is only in the other one.
    pub fn tools(kept: &Path, [x, y, w, h]: [i32; 4], own: Own) -> Options {
        Options { title: "Tools".into(), url: format!("{}/index.html", page::SITE), place: Place::Over { x, y, w, h }, data: kept.join("tools"), new_windows_here: false, login: None, own: Some(own) }
    }
    /// A place for other pages, with none of its own: see [`Own::alone`].
    pub fn alone(self) -> Options { Options { url: String::new(), own: self.own.map(|own| Own { script: String::new(), alone: true, ..own }), ..self } }
}

/// `Event::Failed` with this: only its page, which loads again unless it keeps ending.
pub const PAGE_ENDED: &str = "the page ended by itself";
const PAGE_KEEPS_ENDING: &str = "the page keeps ending by itself";
/// How `Event::Failed` ends when a page or the browser broke, rather than didn't start.
pub const BY_ITSELF: &str = "by itself";

/// Not `Debug`: a login must not end up in a log.
pub enum Event {
    /// On screen, still empty.
    Opened { window: isize },
    /// The engine runs, as this process.
    Started { process: u32 },
    /// A page of the site loaded, and this is its login cookie. It may be a
    /// visitor's: only the site can say whose.
    Login(String),
    /// The site's account page opened, which a visitor is sent away from.
    Account,
    /// The app's own page said this.
    Said(String),
    /// This web page is for the player's own browser: a link out of the app's
    /// page, or one without encryption where a login is.
    Link(String),
    /// Pressed with the keyboard on a window for other pages ([`Own::alone`]), and on none of those.
    Escape,
    /// It holds as little as it can from here (`Browser::lean`). On the window's thread.
    Lean,
    /// Its page is about to go: what stands on it goes first. On the window's thread.
    Ending,
    /// It couldn't be made; `Closed` follows.
    Failed(String),
    /// Something for the log; the window goes on.
    Uneasy(String),
    /// The window is gone. False: its browser had to be ended by force.
    Closed { cleanly: bool },
}

enum Cmd { Show(bool), /** What lies in front of it while it hasn't the keyboard. */ Under(Vec<[i32; 4]>), /** And with it. */ UnderAlways(Vec<[i32; 4]>), Unseen(bool, bool), /** Out of sight and out of the way; true puts it to sleep. */ Rest(bool), /** Little memory rather than speed; true clears what it can at once. */ Lean(bool), /** The page's garbage goes now, not when the engine finds the time. */ Tidy, Go(String), Focus, Close, Say(String), Move([i32; 4]), Picture(PathBuf), Do(Box<dyn FnOnce() + Send>), /** Waits until there is a page. */ Page(OnPage), Size(i32, i32) }
type OnPage = Box<dyn FnOnce(&ICoreWebView2Controller, &ICoreWebView2) + Send>;

#[derive(Default)]
struct Line { window: isize, waiting: Vec<Cmd>, answers: Vec<(u64, page::Answer)>, over: bool }

/// The open windows and their folders, the folders being emptied, and whether the app is about to end.
#[derive(Default)]
struct Folders { open: Vec<(PathBuf, Arc<Mutex<Line>>)>, emptied: Vec<PathBuf>, ending: bool }
static FOLDERS: Mutex<Folders> = Mutex::new(Folders { open: vec![], emptied: vec![], ending: false });
static FREED: Condvar = Condvar::new();
fn folders() -> MutexGuard<'static, Folders> { FOLDERS.lock().unwrap_or_else(|e| e.into_inner()) }

/// A window's hold on its folder, for as long as its browser may write there.
struct Hold(Arc<Mutex<Line>>);
impl Hold {
    fn new(data: &Path, line: &Arc<Mutex<Line>>) -> Hold {
        let mut all = FREED.wait_while(folders(), |f| f.emptied.iter().any(|d| d == data)).unwrap_or_else(|e| e.into_inner());
        all.open.push((data.into(), line.clone()));
        Hold(line.clone())
    }
}
fn is_closed(line: &Line) -> bool { line.waiting.iter().any(|c| matches!(c, Cmd::Close)) }
/// The hold on a folder, once its gate is open. A sign-out that starts after
/// that finds the window among those to close. None: it stays shut, or the
/// window was closed meanwhile.
fn enter(data: &Path, line: &Arc<Mutex<Line>>, gate: Option<&dyn Gate>) -> Option<Hold> {
    loop {
        if !gate.is_none_or(|g| g.waits()) { return None }
        let hold = Hold::new(data, line);
        // Either `end_all` found this one, or it is seen here.
        if folders().ending { return None }
        if gate.is_some() && is_closed(&line.lock().unwrap_or_else(|e| e.into_inner())) { return None }
        if gate.is_none_or(|g| g.is_open()) { return Some(hold) }
    }
}
impl Drop for Hold {
    fn drop(&mut self) {
        folders().open.retain(|(_, l)| !Arc::ptr_eq(l, &self.0));
        FREED.notify_all();
    }
}

/// Deletes all a browser kept in this folder: logins, cookies, saved pages.
/// Closes the windows on it first, and one opened meanwhile waits. It takes
/// seconds, so not for a window's thread. `gone` says whether the folder is
/// gone for sure: Windows' own "not found" can mean other things, and a window
/// that waits makes the folder anew. Ok with words: it is gone from its place,
/// and these files that something holds are beside it, for `clear_asides`. An
/// error: some of it may be left, and it says what and who holds it.
pub fn forget(data: &Path, gone: &dyn Fn(&Path) -> std::io::Result<()>) -> std::io::Result<Option<String>> { forget_within(data, gone, empty::PATIENCE) }
fn forget_within(data: &Path, gone: &dyn Fn(&Path) -> std::io::Result<()>, patience: Duration) -> std::io::Result<Option<String>> {
    let lines: Vec<_> = {
        let mut all = FREED.wait_while(folders(), |f| f.emptied.iter().any(|d| d == data)).unwrap_or_else(|e| e.into_inner());
        all.emptied.push(data.into());
        all.open.iter().filter(|(d, _)| d == data).map(|(_, l)| l.clone()).collect()
    };
    for l in &lines {
        // By the browser itself first: then no login is left in it, whatever becomes of its files.
        send(l, Cmd::Page(Box::new(|_, v| window::drop_cookies(v))));
        send(l, Cmd::Close);
    }
    // Longer than a window waits for its browser before it ends it.
    drop(FREED.wait_timeout_while(folders(), Duration::from_secs(20), |f| f.open.iter().any(|(d, _)| d == data)));
    let done = empty::empty(data, gone, patience);
    folders().emptied.retain(|d| d != data);
    FREED.notify_all();
    done
}

/// Whether pages are drawn with the graphics card; they aren't unless told.
/// Before the first window: those that share a folder have to agree.
pub fn use_card(on: bool) { loader::CARD.store(on, std::sync::atomic::Ordering::Relaxed) }

/// Dropping it closes the window.
pub struct Browser { line: Arc<Mutex<Line>> }

/// Says things to the app's own page, from any thread. It keeps no window open.
#[derive(Clone)]
pub struct Mouth { line: Arc<Mutex<Line>> }
impl Mouth {
    pub fn say(&self, words: impl Into<String>) { send(&self.line, Cmd::Say(words.into())) }
    /// Runs it on the window's thread, after what is under way there; not at all once the window is gone.
    pub fn later(&self, what: impl FnOnce() + Send + 'static) { send(&self.line, Cmd::Do(Box::new(what))) }
}

const WM_WAKE: u32 = windows::Win32::UI::WindowsAndMessaging::WM_APP + 1;

fn send(line: &Mutex<Line>, cmd: Cmd) {
    let mut line = line.lock().unwrap_or_else(|e| e.into_inner());
    if line.over { return }
    line.waiting.push(cmd);
    if line.window != 0 { unsafe { let _ = PostMessageW(Some(HWND(line.window as _)), WM_WAKE, WPARAM(0), LPARAM(0)); } }
}

impl Browser {
    /// `heard` runs on the window's thread.
    pub fn open(options: Options, heard: impl FnMut(Event) + Send + 'static) -> std::io::Result<Browser> { Browser::open_with(options, Extra::default(), heard) }
    pub fn open_with(options: Options, extra: Extra, mut heard: impl FnMut(Event) + Send + 'static) -> std::io::Result<Browser> {
        let line = Arc::new(Mutex::new(Line::default()));
        let theirs = line.clone();
        std::thread::Builder::new().name("woke-web".into()).spawn(move || {
            let left = end_left(&options.data);
            if left > 0 { heard(Event::Uneasy(format!("{left} browser processes of an earlier run had stayed behind, ended"))) }
            let Some(_hold) = enter(&options.data, &theirs, extra.gate.as_deref()) else {
                let mut l = theirs.lock().unwrap_or_else(|e| e.into_inner());
                l.over = true;
                // Closed before it opened is no failure.
                let closed = is_closed(&l) || folders().ending;
                l.waiting.clear();
                drop(l);
                if !closed { heard(Event::Failed("the last sign-out isn't finished".into())) }
                return heard(Event::Closed { cleanly: true })
            };
            window::run(options, extra, theirs, Box::new(heard))
        })?;
        Ok(Browser { line })
    }
    fn send(&self, cmd: Cmd) { send(&self.line, cmd) }
    pub fn mouth(&self) -> Mouth { Mouth { line: self.line.clone() } }
    pub fn show(&self, on: bool) { self.send(Cmd::Show(on)) }
    /// Hidden with nothing on it, kept for the next time. `asleep`: Windows stops
    /// its page and takes back what memory it can; showing or telling it something wakes it.
    pub fn rest(&self, asleep: bool) { self.send(Cmd::Rest(asleep)) }
    /// The page works on, and the engine lets go of what it can make again:
    /// pictures, compiled scripts. Showing it ends that. `clear`: at once, and not
    /// only as it goes.
    pub fn lean(&self, clear: bool) { self.send(Cmd::Lean(clear)) }
    /// What the page no longer uses goes, on screen or not: a pause of a few
    /// frames in the page, and nothing has to be loaded again.
    pub fn tidy(&self) { self.send(Cmd::Tidy) }
    pub fn go(&self, url: impl Into<String>) { self.send(Cmd::Go(url.into())) }
    /// To the app's own page.
    pub fn say(&self, words: impl Into<String>) { self.send(Cmd::Say(words.into())) }
    /// The app's own window at this place in it, if one is open: the one of the two
    /// that has the keyboard is in front.
    pub fn under(&self, front: Vec<[i32; 4]>) { self.send(Cmd::Under(front)) }
    pub fn under_always(&self, over: Vec<[i32; 4]>) { self.send(Cmd::UnderAlways(over)) }
    /// Draws without a pixel on screen. `forget`: what it showed is over.
    pub fn unseen(&self, on: bool, forget: bool) { self.send(Cmd::Unseen(on, forget)) }
    pub fn place(&self, x: i32, y: i32, w: i32, h: i32) { self.send(Cmd::Move([x, y, w, h])) }
    /// What the page shows, as a PNG file; for tests.
    pub fn picture(&self, file: PathBuf) { self.send(Cmd::Picture(file)) }
    /// To the front, with the keyboard.
    pub fn focus(&self) { self.send(Cmd::Focus) }
    pub fn close(&self) { self.send(Cmd::Close) }
    /// Runs it with the page, on the window's thread, once there is one.
    pub fn page(&self, what: impl FnOnce(&ICoreWebView2Controller, &ICoreWebView2) + Send + 'static) { self.send(Cmd::Page(Box::new(what))) }
    /// One `Inside` another window: as large as this.
    pub fn size(&self, w: i32, h: i32) { self.send(Cmd::Size(w, h)) }
}
impl Drop for Browser {
    fn drop(&mut self) { self.close() }
}

/// Web pages and the blank one; anything else could start a program.
pub fn is_page(url: &str) -> bool {
    let low = url.to_ascii_lowercase();
    low.is_empty() || low == "about:blank" || low.starts_with("https://") || low.starts_with("http://")
}

/// A link in the app's own page to some website: the player's browser opens it.
fn is_link_out(url: &str) -> bool {
    let low = url.to_ascii_lowercase();
    (low.starts_with("https://") || low.starts_with("http://")) && !low.starts_with(page::SITE)
}

/// An address without encryption: a window that began on an encrypted one doesn't go there.
fn is_open_to_all(url: &str) -> bool { url.get(..7).is_some_and(|s| s.eq_ignore_ascii_case("http://")) }

/// What a page is in the middle of, for one that has to load again with another
/// cookie. Loading again too early would do so with the page before it, or
/// with none: then it waits for the one under way.
struct Loads { /** The browser's number of it; 0 until it says so. */ now: Option<u64>, owed: bool }
impl Loads {
    fn sent(&mut self) { self.now = Some(0) }
    fn starts(&mut self, id: u64) { self.now = Some(id) }
    /// True: now again. One that another replaced is no end.
    fn ends(&mut self, id: u64) -> bool {
        if self.now != Some(id) { return false }
        self.now = None;
        std::mem::take(&mut self.owed)
    }
    /// It has to: true for at once.
    fn owes(&mut self) -> bool {
        self.owed = self.now.is_some();
        !self.owed
    }
}

/// `url` is on `site` ("https://host"), and past its sign-in page.
fn is_signed_in_page(url: &str, site: &str) -> bool {
    url.strip_prefix(site).is_some_and(|rest| rest.is_empty() || rest.starts_with(['/', '?', '#'])) && !url[site.len()..].contains("/login")
}

/// The account page itself. Signed out, the site sends you from it to the sign-in one.
fn is_account_page(url: &str, site: &str) -> bool {
    url.strip_prefix(site).and_then(|rest| rest.strip_prefix("/my-account")).is_some_and(|rest| rest.is_empty() || rest.starts_with(['/', '?', '#']))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    /// Held by a test with a browser: `ending` counts all that this program started.
    pub static BROWSER: Mutex<()> = Mutex::new(());

    #[test]
    fn only_web_pages() {
        for good in ["https://www.pathofexile.com/login", "HTTP://127.0.0.1:80/", "about:blank", ""] { assert!(is_page(good), "{good}") }
        for bad in ["file:///C:/x.html", "steam://run/238960", "javascript:alert(1)", "data:text/html,x", "ms-settings:"] { assert!(!is_page(bad), "{bad}") }
    }
    #[test]
    fn links_that_go_to_the_players_browser() {
        for yes in ["https://poe.ninja/x", "http://my-guide.example/a?b", "HTTP://a.b"] { assert!(is_link_out(yes), "{yes}") }
        for no in ["https://woke.invalid/index.html", "file:///C:/x.html", "steam://run/238960", "ms-settings:", "javascript:alert(1)", "data:text/html,x", "about:blank", ""] { assert!(!is_link_out(no), "{no}") }
    }
    #[test]
    fn no_open_address_where_a_login_is() {
        for yes in ["http://www.pathofexile.com/", "HTTP://pathofexile.com"] { assert!(is_open_to_all(yes), "{yes}") }
        for no in ["https://www.pathofexile.com/", "about:blank", "", "https://x/http://"] { assert!(!is_open_to_all(no), "{no}") }
    }
    #[test]
    fn loaded_again_once_it_is_there() {
        let new = || Loads { now: None, owed: false };
        // There already.
        let mut l = new();
        l.sent(); l.starts(7);
        assert!(!l.ends(7) && l.owes() && !l.ends(7));
        // The cookie came in before the browser said that it goes there, and on its way.
        for early in [true, false] {
            let mut l = new();
            l.sent();
            if early { assert!(!l.owes()) }
            l.starts(7);
            if !early { assert!(!l.owes()) }
            assert!(l.ends(7) && !l.ends(7));
        }
        // Sent on elsewhere meanwhile: that one's end counts.
        let mut l = new();
        l.sent(); l.starts(7);
        assert!(!l.owes());
        l.sent();
        assert!(!l.ends(7));
        l.starts(8);
        assert!(!l.ends(7) && l.ends(8));
    }
    #[test]
    fn the_account_page() {
        let site = "https://www.pathofexile.com";
        for yes in ["https://www.pathofexile.com/my-account", "https://www.pathofexile.com/my-account?x"] { assert!(is_account_page(yes, site), "{yes}") }
        for no in ["https://www.pathofexile.com/", "https://www.pathofexile.com/my-accounts", "https://www.pathofexile.com/login?to=/my-account", "https://evil.example/my-account"] { assert!(!is_account_page(no, site), "{no}") }
    }
    /// No engine runs here: only the folder's part.
    #[test]
    fn a_folder_is_emptied_once_its_windows_are_gone() {
        let data = std::env::temp_dir().join(format!("woke-forget-{}", std::process::id()));
        std::fs::create_dir_all(data.join("EBWebView")).unwrap();
        std::fs::write(data.join("EBWebView/Cookies"), "made up").unwrap();
        let line = Arc::new(Mutex::new(Line::default()));
        let hold = Hold::new(&data, &line);
        let there = data.clone();
        let gone = |p: &Path| if p.exists() { Err(std::io::Error::other("left")) } else { Ok(()) };
        let done = std::thread::spawn(move || forget(&there, &gone));
        // Its cookies go first, then the window.
        while line.lock().unwrap().waiting.len() < 2 { std::thread::yield_now() }
        assert!(matches!(line.lock().unwrap().waiting[..], [Cmd::Page(_), Cmd::Close]));
        assert!(data.exists());
        drop(hold);
        assert_eq!(done.join().unwrap().unwrap(), None);
        assert!(!data.exists());
        forget(&data, &gone).unwrap();
    }
    fn is_gone(p: &Path) -> std::io::Result<()> { if p.exists() { Err(std::io::Error::other("left")) } else { Ok(()) } }
    /// Another run of these tests that has a file open, as a browser's helper that ends late.
    #[test]
    #[ignore = "started by the next one"]
    fn a_holder() {
        use std::os::windows::fs::OpenOptionsExt;
        let file = PathBuf::from(std::env::var_os("HOLD").unwrap());
        // Windows' own default is no sharing; Edge has its cookies open like this.
        let _held = std::fs::OpenOptions::new().read(true).share_mode(3).open(&file).unwrap();
        std::fs::write(file.with_file_name("held"), "").unwrap();
        std::thread::sleep(Duration::from_millis(std::env::var("MS").unwrap().parse().unwrap()));
    }
    #[test]
    fn a_helper_that_ends_late_and_one_that_doesnt() {
        for (ms, late, patience) in [(400, true, 10_000), (15_000, false, 400)] {
            let kept = std::env::temp_dir().join(format!("woke-held-{ms}-{}", std::process::id()));
            let data = kept.join("web");
            std::fs::create_dir_all(data.join("EBWebView")).unwrap();
            for f in ["Cookies", "held-not"] { std::fs::write(data.join("EBWebView").join(f), "made up").unwrap() }
            let mut holder = std::process::Command::new(std::env::current_exe().unwrap()).args(["--ignored", "--exact", "tests::a_holder"]).env("HOLD", data.join("EBWebView/Cookies")).env("MS", ms.to_string()).stdout(std::process::Stdio::null()).spawn().unwrap();
            while !data.join("EBWebView/held").exists() { std::thread::sleep(Duration::from_millis(10)) }
            let out = forget_within(&data, &is_gone, Duration::from_millis(patience));
            println!("{ms}: {out:?}");
            if late { assert_eq!(out.unwrap(), None) } else {
                // Put aside or not, all else is gone and it says which file it is.
                let words = match &out { Ok(w) => w.clone().unwrap(), Err(e) => e.to_string() };
                assert!(words.contains("Cookies") && !words.contains("held-not"), "{words}");
                assert_eq!(data.exists(), out.is_err());
                holder.kill().unwrap();
                holder.wait().unwrap();
                assert_eq!(forget(&data, &is_gone).unwrap(), None);
            }
            assert!(!data.exists() && asides(&data).is_empty());
            let _ = holder.wait();
            std::fs::remove_dir_all(kept).unwrap();
        }
    }
    /// Opens after so many looks; shuts again in between.
    struct Slow { looks: std::sync::atomic::AtomicU32, opens: u32, unfinished: bool }
    impl Gate for Slow {
        fn waits(&self) -> bool { !self.unfinished }
        fn is_open(&self) -> bool { self.looks.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1 >= self.opens }
    }
    #[test]
    fn a_gate_keeps_a_window_off_its_folder() {
        let data = std::env::temp_dir().join(format!("woke-gate-{}", std::process::id()));
        let held = || folders().open.iter().filter(|(d, _)| *d == data).count();
        let line = || Arc::new(Mutex::new(Line::default()));
        let slow = |opens, unfinished| Slow { looks: 0.into(), opens, unfinished };
        // A sign-out that began between the two looks: it lets go and waits again.
        let hold = enter(&data, &line(), Some(&slow(3, false))).expect("open at last");
        assert_eq!(held(), 1);
        drop(hold);
        assert!(enter(&data, &line(), Some(&slow(1, true))).is_none());
        // Closed while it waited: no browser starts for it.
        let shut = line();
        send(&shut, Cmd::Close);
        assert!(enter(&data, &shut, Some(&slow(1, false))).is_none());
        assert_eq!(held(), 0);
    }
    /// In a window of another thread that goes while the browser still starts,
    /// or can't start (Wine has none): it ends by itself, and lets go of its folder.
    #[test]
    fn one_inside_another_ends_with_it() {
        let _one = BROWSER.lock().unwrap_or_else(|e| e.into_inner());
        use windows::Win32::UI::WindowsAndMessaging::*;
        use windows::core::w;
        let kept = std::env::temp_dir().join(format!("woke-inside-{}", std::process::id()));
        let data = kept.join("web");
        let around = unsafe { CreateWindowExW(Default::default(), w!("STATIC"), None, WS_POPUP, 0, 0, 50, 50, None, None, None, None) }.unwrap();
        let (tell, seen) = std::sync::mpsc::channel();
        let o = Options { title: String::new(), url: "about:blank".into(), place: Place::Inside { parent: around.0 as isize }, data: data.clone(), new_windows_here: false, login: None, own: None };
        let _b = Browser::open(o, move |e| { let _ = tell.send(match e { Event::Opened { window } => window, Event::Closed { .. } => -1, _ => 0 }); }).unwrap();
        let mut around = Some(around);
        let until = Instant::now() + Duration::from_secs(40);
        loop {
            // The two windows talk to each other.
            let mut m = MSG::default();
            while unsafe { PeekMessageW(&mut m, None, 0, 0, PM_REMOVE) }.as_bool() { unsafe { DispatchMessageW(&m); } }
            match seen.try_recv() {
                Ok(-1) => break,
                Ok(0) => {}
                Ok(w) => if let Some(a) = around.take() {
                    unsafe { assert_eq!(GetParent(HWND(w as _)).unwrap(), a); DestroyWindow(a).unwrap() }
                },
                Err(_) => std::thread::sleep(Duration::from_millis(5)),
            }
            assert!(Instant::now() < until, "it never ended");
        }
        while folders().open.iter().any(|(d, _)| *d == data) { std::thread::yield_now() }
        // Nothing this program itself holds is in there, or it could never be deleted.
        assert_eq!(forget(&data, &is_gone).unwrap(), None);
        let _ = std::fs::remove_dir_all(&kept);
    }
    #[test]
    fn a_shut_gate_is_a_failure_and_no_browser() {
        let data = std::env::temp_dir().join(format!("woke-shut-{}", std::process::id()));
        let (tell, seen) = std::sync::mpsc::channel();
        let o = Options { title: String::new(), url: String::new(), place: Place::Middle { w: 1, h: 1 }, data: data.clone(), new_windows_here: false, login: None, own: None };
        let gate: Arc<dyn Gate> = Arc::new(Slow { looks: 0.into(), opens: 1, unfinished: true });
        let b = Browser::open_with(o, Extra { gate: Some(gate), fill: None }, move |e| { let _ = tell.send(match e { Event::Failed(_) => "failed", Event::Closed { .. } => "closed", _ => "more" }); }).unwrap();
        assert_eq!(seen.iter().collect::<Vec<_>>(), ["failed", "closed"]);
        b.go("https://www.pathofexile.com/");
        assert!(b.line.lock().unwrap().waiting.is_empty() && !data.exists());
    }
    #[test]
    fn when_to_look_for_the_login() {
        let site = "https://www.pathofexile.com";
        for yes in ["https://www.pathofexile.com", "https://www.pathofexile.com/", "https://www.pathofexile.com/my-account"] { assert!(is_signed_in_page(yes, site), "{yes}") }
        for no in ["https://www.pathofexile.com/login", "https://www.pathofexile.com/login/steam?x", "https://steamcommunity.com/openid", "https://www.pathofexile.com.evil.example/"] {
            assert!(!is_signed_in_page(no, site), "{no}");
        }
    }
}
