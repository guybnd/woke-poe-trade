//! The trade site inside a tool with the real browser, on a made-up site on
//! this PC with a made-up login, for both games. No call leaves the PC, nobody
//! signs in, and it keeps to folders of its own. It puts windows on the screen.
//! `cargo run -p woke-signin --example tool`. Ends with "all good", or with a
//! list of what isn't. The memory lines are for the report. Names after it run
//! only those parts.
#[cfg(windows)]
mod parts;
#[cfg(windows)]
#[path = "../tests/site/mod.rs"]
mod site;

#[cfg(not(windows))]
fn main() { println!("Only on Windows.") }

#[cfg(windows)]
fn main() { on_windows::main() }

#[cfg(windows)]
mod on_windows {
    use super::parts::{Part, SLOW, all, check, comes, end_process, wait};
    use super::site::Site;
    use std::cell::{Cell, RefCell};
    use std::io::{BufRead, BufReader};
    use std::path::{Path, PathBuf};
    use std::process::{Command, Stdio};
    use std::rc::Rc;
    use std::sync::{Arc, Mutex};
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst};
    use std::sync::mpsc::{Receiver, channel};
    use std::time::{Duration, Instant};
    use windows::Win32::Foundation::{CloseHandle, LPARAM, RECT};
    use windows::Win32::Graphics::Gdi::{EnumDisplayMonitors, GetDC, GetPixel, HDC, HMONITOR, ReleaseDC};
    use windows::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS_EX};
    use windows::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};
    use windows::Win32::UI::Input::KeyboardAndMouse::*;
    use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId, SetCursorPos};
    use windows::core::BOOL;
    use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetThreadDpiAwarenessContext};
    use woke_pages::signed::{self, Home, SCRIPTS};
    use woke_pages::sites::{self, Ask, Placed};
    use woke_pages::windows::{Keys, Sites};
    use woke_signin::tool::{Door, Opener};
    use woke_signin::{CIPHER, Disk, Ended, Page, Parts, Signin, Status, Times};
    use woke_web::{Browser, Event, Extra, Options, Own, Place, page};

    const GAMES: [(&str, &str); 2] = [("poe1", "/trade/search/L/abc"), ("poe2", "/trade2/search/poe2/L/abc")];
    /// The tool's number in the settings, as the app tells which are open.
    const TOOL: i64 = 12;

    // ---- processes ----

    /// The browsers this process started, one for each folder.
    fn browsers_of(parent: u32) -> Vec<u32> { all().into_iter().filter(|p| p.1 == parent && p.2).map(|p| p.0).collect() }
    fn browsers() -> usize { browsers_of(std::process::id()).len() }
    /// Of all this process started: private memory and what is in the PC's memory, in MB, and how many processes.
    fn memory() -> (f64, f64, usize) {
        let all = all();
        let (mut want, mut sum, mut there, mut count) = (browsers_of(std::process::id()), 0., 0., 0);
        while let Some(pid) = want.pop() {
            want.extend(all.iter().filter(|p| p.1 == pid && p.0 != pid && p.2).map(|p| p.0));
            let mut m = PROCESS_MEMORY_COUNTERS_EX { cb: size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32, ..Default::default() };
            unsafe { if let Ok(p) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) { let _ = GetProcessMemoryInfo(p, (&raw mut m).cast(), m.cb); let _ = CloseHandle(p); } }
            sum += m.PrivateUsage as f64 / 1048576.;
            there += m.WorkingSetSize as f64 / 1048576.;
            count += 1;
        }
        (sum, there, count)
    }
    fn measure(what: &str) { let (mb, there, n) = memory(); println!("MEMORY  {what:<52} {mb:>6.1} MB, {there:>6.1} MB of it and of shared files in the PC's memory, in {n} processes, {} browsers", browsers()) }

    // ---- the app in small ----

    thread_local! {
        static SITES: RefCell<Option<Rc<Sites>>> = const { RefCell::new(None) };
        static SEEN: Cell<bool> = const { Cell::new(true) };
    }
    /// Out of sight this long it closes, for a part that can't wait five minutes.
    static CLOSES: Mutex<Option<Duration>> = Mutex::new(None);
    static ESCAPES: AtomicUsize = AtomicUsize::new(0);
    /// Its page fell asleep, as the browser said.
    static ASLEEP: AtomicUsize = AtomicUsize::new(0);
    static HELD: AtomicBool = AtomicBool::new(false);
    struct Desk { tools: Browser, heard: Receiver<String> }
    fn signin(kept: &Path, url: &str, site: &Site) -> Signin {
        let disk = Disk::new(kept.into(), CIPHER);
        let open = Page { site: url.into(), data: disk.browser() }.opener();
        Signin::new(Parts { disk, open: Some(open), main: site.wire(), probe: site.wire(), times: Times { fresh: Duration::ZERO, ..Times::default() }, hear: Box::new(|e| println!("  {e:?}")) })
    }
    const WHOLE: [[i32; 4]; 1] = [[0, 0, 1000, 700]];
    impl Desk {
        fn new(kept: &Path, home: &str, login: Signin) -> Desk {
            let (up, is_up) = channel();
            let desk = |_| page::Answer::new(200, "text/html", b"<title>Tools</title><body style='background:#000'><script>chrome.webview.postMessage('here')</script>".to_vec());
            // As the app opens it.
            let tools = Browser::open(Options::tools(kept, [100, 100, 1000, 700], Own { desk: Arc::new(desk), script: "window.made=1".into(), alone: false }), move |e| match e {
                Event::Said(_) => { let _ = up.send(()); }
                Event::Ending => if let Some(s) = SITES.with(|s| s.borrow_mut().take()) { s.clear() },
                Event::Failed(e) => println!("  the tools' window: {e}"),
                _ => {}
            }).expect("a window");
            is_up.recv_timeout(SLOW).expect("the tools' page");
            tools.show(true);
            // As the app's page says it: a window lies over the tools only where these are named.
            tools.mouth().later(|| page::spots(Some(&WHOLE)));
            let (tell, heard) = channel();
            let (site, data, of) = (home.to_string(), kept.join("web"), login.clone());
            tools.mouth().later(move || {
                // Escape is the app's, as there.
                let keys = Keys { ours: Arc::new(|p| (p.key == 0x1b).then(|| { ESCAPES.fetch_add(1, SeqCst); "Escape".into() })), held: Arc::new(|_, on| HELD.store(on, SeqCst)) };
                let signed = Opener { closes: CLOSES.lock().expect("no panic").unwrap_or(signed::CLOSES), stand_in: false, login: of, home: Home::of(&[&site]), site, data, keys: keys.clone(), mouth: page::mouth().expect("a window"), log: Arc::new(|l| { if l.ends_with(": asleep") { ASLEEP.fetch_add(1, SeqCst); } println!("  {l}") }) };
                let all = woke_signin::tool::sites(keys, Box::new(signed), SEEN.get(), move |w| { let _ = tell.send(w); });
                SITES.with(|s| *s.borrow_mut() = Some(all.expect("the page's browser")));
            });
            Desk { tools, heard }
        }
        fn with(&self, f: impl FnOnce(&Rc<Sites>) + Send + 'static) { self.tools.mouth().later(move || if let Some(s) = SITES.with(|s| s.borrow().clone()) { f(&s) }) }
        fn ask(&self, id: u64, ask: Ask) { self.with(move |s| s.hear(sites::Site { id, ask, tool: Some(TOOL) })) }
        fn open(&self, id: u64, url: String) {
            self.with(|s| s.open(&[TOOL]));
            // As the page does: blank first, then its place and its address.
            self.ask(id, Ask::Open("about:blank".into()));
            self.ask(id, Ask::Place(Some(Placed { at: [50, 50, 600, 400], cuts: vec![] })));
            self.ask(id, Ask::Go(url));
        }
        fn seen(&self, on: bool) { self.tools.show(on); self.with(move |s| s.seen(on)) }
        /// The tool is closed as a whole, or open again.
        fn tool(&self, id: u64, open: bool) {
            self.ask(id, Ask::Place(open.then(|| Placed { at: [50, 50, 600, 400], cuts: vec![] })));
            self.with(move |s| s.open(if open { &[TOOL] } else { &[] }));
        }
        /// Words with this in them, and all that came before thrown away.
        fn until(&self, part: &str) -> String { self.hears(part).unwrap_or_else(|| panic!("the tool never heard {part:?}")) }
        fn hears(&self, part: &str) -> Option<String> {
            let end = Instant::now() + SLOW;
            loop {
                let w = self.heard.recv_timeout(end.saturating_duration_since(Instant::now())).ok()?;
                assert!(!w.contains("made-up-login"), "the login reached the tool's page");
                if w.contains(part) { return Some(w) }
            }
        }
        /// Which of them come, in whatever order. One word of several: `a|b`.
        fn hears_all<const N: usize>(&self, parts: [&str; N]) -> [bool; N] {
            let (end, mut had) = (Instant::now() + SLOW, [false; N]);
            while !had.iter().all(|h| *h) && let Ok(w) = self.heard.recv_timeout(end.saturating_duration_since(Instant::now())) {
                assert!(!w.contains("made-up-login"), "the login reached the tool's page");
                for (h, p) in had.iter_mut().zip(parts) { *h |= p.split('|').any(|p| w.contains(p)) }
            }
            had
        }
        fn shows(&self, title: &str) { self.until(&format!("\"title\":\"{title}")); }
        fn sees(&self, title: &str) -> bool { self.hears(&format!("\"title\":\"{title}")).is_some() }
        fn deaf(&self) { while self.heard.try_recv().is_ok() {} }
        fn count(&self, id: u64) { self.ask(id, Ask::Run { call: 77, code: SCRIPTS[0].into() }) }
        /// Until the page that is there has its two results: it may still load.
        fn shown_count(&self, id: u64) {
            let end = Instant::now() + SLOW;
            loop {
                self.count(id);
                if self.until("\"call\":77").contains("\"value\":2") { return }
                assert!(Instant::now() < end, "its results never came");
                std::thread::sleep(Duration::from_millis(300));
            }
        }
        /// As a live search is read.
        fn reads(&self, id: u64, secs: u64) { for _ in 0..secs { self.count(id); std::thread::sleep(Duration::from_secs(1)) } }
    }
    fn pixel(x: i32, y: i32) -> u32 { unsafe { let dc = GetDC(None); let p = GetPixel(dc, x, y).0; ReleaseDC(None, dc); p } }

    // ---- the parts ----

    /// The made-up site and another one, and the app on them.
    struct Bed { site: Site, other: Site, home: String, away: String, login: Signin, kept: PathBuf }
    impl Bed {
        fn new(kept: &Path) -> Bed {
            let (site, other) = (Site::new(), Site::new());
            site.session("made-up-login", Some("Made#0001"));
            site.session("made-up-visitor", None);
            // Two hosts, so that a cookie of the one is none of the other's.
            let (home, away) = (format!("http://127.0.0.1:{}", site.1), format!("http://localhost:{}", other.1));
            Bed { login: signin(kept, &home, &site), site, other, home, away, kept: kept.into() }
        }
        fn desk(&self) -> Desk { Desk::new(&self.kept, &self.home, self.login.clone()) }
        fn signs_in(&self) { assert_eq!(self.login.sign_in(), Ended::Done("Made#0001".into())) }
        /// Signed in, with the site open in a tool.
        fn open(&self, path: &str) -> Desk {
            self.signs_in();
            let d = self.desk();
            d.open(1, format!("{}{path}", self.home));
            d.shows("in as Made#0001");
            d
        }
        fn is_clean(&self) -> bool { super::parts::is_signed_out(&self.kept) }
    }
    const COLOUR: u32 = 0x00b4_901e;
    fn is_at(x: i32, y: i32) -> bool { pixel(x, y) == COLOUR }
    /// Shorter than `comes`: many of these can fail in one part.
    fn soon(ok: impl Fn() -> bool) -> bool {
        let end = Instant::now() + Duration::from_secs(6);
        while !ok() { if Instant::now() > end { return false } std::thread::sleep(Duration::from_millis(50)) }
        true
    }
    /// All of it shows, and nothing beside it; `at`: its corner and size on the screen.
    fn fills([x, y, w, h]: [i32; 4]) -> bool {
        is_at(x + 4, y + h / 2) && is_at(x + w - 4, y + h - 4) && is_at(x + w / 2, y + h / 2) && !is_at(x - 4, y + h / 2) && !is_at(x + w + 4, y + h / 2) && !is_at(x + w / 2, y + h + 4)
    }
    fn send(all: &[INPUT]) -> bool { unsafe { SendInput(all, size_of::<INPUT>() as i32) == all.len() as u32 } }
    fn click(x: i32, y: i32) -> bool {
        let one = |flags| INPUT { r#type: INPUT_MOUSE, Anonymous: INPUT_0 { mi: MOUSEINPUT { dwFlags: flags, ..Default::default() } } };
        unsafe { SetCursorPos(x, y).is_ok() && send(&[one(MOUSEEVENTF_LEFTDOWN), one(MOUSEEVENTF_LEFTUP)]) }
    }
    fn press(key: u16) -> bool {
        let one = |flags| INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: VIRTUAL_KEY(key), dwFlags: flags, ..Default::default() } } };
        send(&[one(KEYBD_EVENT_FLAGS(0)), one(KEYEVENTF_KEYUP)])
    }
    /// A window of this program has the keyboard.
    fn is_front() -> bool {
        let mut pid = 0;
        unsafe { GetWindowThreadProcessId(GetForegroundWindow(), Some(&mut pid)); }
        pid == std::process::id()
    }
    /// The corners and scales of the screens.
    fn screens() -> Vec<(RECT, u32)> {
        unsafe extern "system" fn one(m: HMONITOR, _: HDC, r: *mut RECT, all: LPARAM) -> BOOL {
            let (mut x, mut y) = (96, 96);
            unsafe {
                let _ = GetDpiForMonitor(m, MDT_EFFECTIVE_DPI, &mut x, &mut y);
                (*(all.0 as *mut Vec<(RECT, u32)>)).push((*r, x));
            }
            true.into()
        }
        let mut all = vec![];
        unsafe { let _ = EnumDisplayMonitors(None, None, Some(one), LPARAM(&raw mut all as isize)); }
        all
    }

    /// A window that is only a browser, and says when that has ended.
    struct Plain { b: Browser, closed: Receiver<bool> }
    impl Plain {
        fn new(data: &Path) -> Plain {
            let (tell, closed) = channel();
            let o = Options { title: "Plain".into(), url: "about:blank".into(), place: Place::At { x: 100, y: 100, w: 300, h: 200 }, data: data.into(), new_windows_here: false, login: None, own: None };
            Plain { b: Browser::open(o, move |e| match e { Event::Closed { cleanly } => { let _ = tell.send(cleanly); } Event::Failed(e) => println!("  a plain window: {e}"), _ => {} }).expect("a window"), closed }
        }
        /// Goes there; whether the site got a login cookie with it.
        fn sent(&self, site: &Site, home: &str, path: &str) -> bool {
            let before = site.asked(path).len();
            self.b.go(format!("{home}{path}"));
            wait("a call to the made-up site", || site.asked(path).len() > before);
            site.asked(path)[before..].iter().any(|c| c.cookie.is_some())
        }
        /// Goes there and waits until that page is there, its cookies with it:
        /// another address before that would call it off.
        fn loads(&self, home: &str, path: &str, title: &str) {
            self.b.go(format!("{home}{path}"));
            wait(title, || self.run("document.title").contains(title));
        }
        /// Its made-up login page gives a cookie: in the browser once it is sent.
        fn signs_in(&self, site: &Site, home: &str) {
            self.loads(home, "/signed", "Signed in");
            wait("the made-up login in the browser", || self.sent(site, home, "/trade/x"));
        }
        fn forget(&self, of: &str) -> usize {
            let (tell, told) = channel();
            let of = Home::of(&[of]);
            self.b.page(move |_, v| woke_pages::windows::forget(v, of, move |n| { let _ = tell.send(n); }).expect("asked"));
            told.recv_timeout(SLOW).expect("an answer about its cookies")
        }
        /// The script's answer on the page that is there.
        fn run(&self, code: &'static str) -> String {
            let (tell, told) = channel();
            self.b.page(move |_, v| unsafe { woke_pages::windows::run(1, 1, v, code, Rc::new(move |w| { let _ = tell.send(w); })) }.expect("asked"));
            told.recv_timeout(SLOW).expect("a script's answer")
        }
        /// Waits for its browser to have written everything down.
        fn close(self) {
            self.b.close();
            let cleanly = self.closed.recv_timeout(SLOW).expect("the end of its browser");
            check("the browser ended by itself", cleanly);
        }
    }

    fn starts(kept: &Path) {
        let bed = Bed::new(kept);
        let d = bed.desk();
        check("one browser for the tools", browsers() == 1);
        drop(d);
        check("it ends with its window", comes(|| browsers() == 0));
    }

    /// A tools' folder with a login made in it, as an earlier build let the
    /// player do, and another site's.
    fn old_login(kept: &Path) {
        let bed = Bed::new(kept);
        let (home, away, tools) = (bed.home.as_str(), bed.away.as_str(), kept.join("tools"));
        let b = Plain::new(&tools);
        b.signs_in(&bed.site, home);
        let stored = |b: &Plain, n: &str| comes(|| b.run("localStorage.length").contains(&format!("\"value\":{n}")));
        b.run("localStorage.setItem('a','made up')");
        assert!(stored(&b, "1"), "nothing was stored");
        b.signs_in(&bed.other, away);
        check("both logins are there", b.sent(&bed.site, home, "/trade/x"));
        b.close();
        // The next start finds them on the disk.
        let b = Plain::new(&tools);
        check("both are there after a restart", b.sent(&bed.other, away, "/trade/x") & b.sent(&bed.site, home, "/trade/x"));
        check("the site's storage too", stored(&b, "1"));
        check("one cookie dropped", b.forget(home) == 1);
        check("its storage is gone", stored(&b, "0"));
        check("the site gets no login now", !b.sent(&bed.site, home, "/trade/x"));
        // Signed out while it runs.
        b.signs_in(&bed.site, home);
        check("one more dropped", b.forget(home) == 1);
        check("the site gets none again", !b.sent(&bed.site, home, "/trade/x"));
        b.close();
        let b = Plain::new(&tools);
        check("it isn't back after a restart", !b.sent(&bed.site, home, "/trade/x") && b.forget(home) == 0);
        check("the other site's is still there", b.sent(&bed.other, away, "/trade/x"));
        b.close();
    }

    /// The browser lost the login that the app has, as after a crash.
    fn put_back(kept: &Path, path: &str) {
        let bed = Bed::new(kept);
        bed.signs_in();
        let web = kept.join("web");
        // The page and the site's word on the cookie come in any order: often enough for both.
        for visitor in [false, true, true, true, true] {
            wait("the browsers before it to end", || browsers() == 0);
            let b = Plain::new(&web);
            if !visitor { check("the browser has the login", b.sent(&bed.site, &bed.home, path)) }
            b.forget(&bed.home);
            assert!(!b.sent(&bed.site, &bed.home, path), "it still has it");
            if visitor { b.loads(&bed.home, "/visits", "A visit"); wait("a visitor's cookie", || b.sent(&bed.site, &bed.home, path)) }
            b.close();
            let (before, d) = (bed.site.asked(path).len(), bed.desk());
            d.open(1, format!("{}{path}", bed.home));
            let is_in = d.sees("in as Made#0001");
            check(if visitor { "a visitor's cookie made room for it" } else { "it is back" }, is_in);
            if !visitor { check("with the very first call", bed.site.asked(path).get(before).is_some_and(|c| c.cookie.is_some())) }
            // Beside a price check too.
            d.ask(1, Ask::Shut);
            wait("the tool's browser to end", || browsers() == 1);
            if !visitor {
                let b = Plain::new(&web);
                b.forget(&bed.home);
                b.close();
                let before = bed.site.asked(path).len();
                let _trade = bed.trade(path);
                wait("the price check's own", || bed.site.asked(path).len() > before);
                check("the price check's site has it too", bed.site.asked(path)[before].cookie.is_some());
            }
        }
        check("signed out", bed.login.sign_out() == Ok(()) && bed.is_clean());
        let (before, d) = (bed.site.asked(path).len(), bed.desk());
        d.open(1, format!("{}{path}", bed.home));
        check("a visitor after a sign-out", d.sees("visitor") && bed.site.asked(path)[before..].iter().all(|c| c.cookie.is_none()));
    }
    impl Bed {
        fn trade(&self, path: &str) -> Browser {
            Browser::open_with(Options { title: "Trade".into(), url: format!("{}{path}", self.home), place: Place::At { x: 700, y: 100, w: 500, h: 400 }, data: self.kept.join("web"), new_windows_here: false, login: None, own: None },
                Extra { gate: Some(Arc::new(Door { pass: self.login.pass(), site: self.home.clone() })), fill: None }, |_| ()).expect("a window")
        }
    }

    /// What no document settles: does a window of the one browser show inside one of the other's?
    /// It clicks and presses Escape once, and only on its own window.
    fn one_window(kept: &Path, path: &str) {
        let bed = Bed::new(kept);
        let d = bed.desk();
        d.open(1, format!("{}{path}", bed.home));
        d.shows("visitor");
        let place = |at, cuts| d.ask(1, Ask::Place(Some(Placed { at, cuts })));
        check("the site's colour on screen, in its place in the tool", soon(|| is_at(450, 350)));
        check("all of its place and no more", soon(|| fills([150, 150, 600, 400])));
        d.tools.place(260, 180, 1000, 700);
        check("it follows the tools' window", soon(|| fills([310, 230, 600, 400])));
        d.tools.place(100, 100, 1000, 700);
        place([150, 80, 400, 300], vec![]);
        check("it follows its tool, and its size", soon(|| fills([250, 180, 400, 300])));
        place([50, 50, 600, 400], vec![[200, 150, 100, 100]]);
        check("another tool lies over it", soon(|| !is_at(350, 300) && is_at(250, 300) && is_at(450, 300)));
        check("and all the rest shows", soon(|| fills([150, 150, 600, 400])));
        place([50, 50, 600, 400], vec![]);
        check("and is gone again", soon(|| fills([150, 150, 600, 400])));
        // A native window of the app over it: in front until the tools have the keyboard.
        d.tools.under(vec![[400, 250, 100, 100]]);
        if is_front() { println!("  the tools have the keyboard already") } else { check("a window of the app lies over it", soon(|| !is_at(550, 400) && is_at(250, 300))) }
        // Never a click on someone else's window.
        if soon(|| is_at(250, 300)) && click(250, 300) {
            check("clicked, the app has the keyboard", soon(is_front));
            check("the site has it, as the app is told", soon(|| HELD.load(SeqCst)));
            check("it lies in front now", soon(|| is_at(550, 400)));
            if is_front() {
                press(0x1b);
                check("Escape on it is the app's", soon(|| ESCAPES.load(SeqCst) > 0));
            }
        } else { check("it can be clicked", false) }
        d.tools.under(vec![]);
        d.seen(false);
        check("gone with the tools", soon(|| !is_at(250, 300)));
        check("and doesn't keep the keyboard", soon(|| !is_front()));
        d.seen(true);
        check("back with them", soon(|| fills([150, 150, 600, 400])));
        d.tools.rest(false);
        check("gone when the tools rest", soon(|| !is_at(250, 300)));
        d.tools.show(true);
        d.with(|_| page::spots(Some(&WHOLE)));
        check("back after that", soon(|| fills([150, 150, 600, 400])));
        for (r, dpi) in screens() {
            if (r.left, r.top) == (0, 0) { println!("  this screen: {} by {} at {} %", r.right, r.bottom, dpi * 100 / 96); continue }
            d.tools.place(r.left + 40, r.top + 40, 1000, 700);
            check(&format!("on another screen, at {} %", dpi * 100 / 96), soon(|| fills([r.left + 90, r.top + 90, 600, 400])));
            d.tools.place(100, 100, 1000, 700);
        }
        d.ask(1, Ask::Shut);
        check("gone with its tool", soon(|| !is_at(250, 300)));
    }

    /// A site in a window drawn by the app itself: it shows with nothing of the page on screen.
    fn native_window(kept: &Path, path: &str) {
        let bed = Bed::new(kept);
        let d = bed.desk();
        let id = sites::OURS + 1;
        let own = |at, cuts: Vec<[i32; 4]>, away| d.tools.mouth().later(move || page::own(vec![(at, cuts)], away));
        let ask = |ask| d.with(move |s| s.hear(sites::Site { id, ask, tool: Some(-1) }));
        d.with(|s| { page::spots(Some(&[])); s.open(&[-1]) });
        ask(Ask::Open(format!("{}{path}", bed.home)));
        ask(Ask::Place(Some(Placed { at: [50, 50, 600, 400], cuts: vec![[200, 150, 100, 100]] })));
        own([50, 50, 600, 400], vec![[200, 150, 100, 100]], true);
        d.shows("visitor");
        check("all of its place and no more", soon(|| fills([150, 150, 600, 400])));
        check("a hole for what lies over it", soon(|| !is_at(350, 300) && is_at(250, 300) && is_at(450, 300)));
        // What lies over the page's tools lies under this one's window, or is named with it.
        d.tools.under(vec![[400, 250, 100, 100]]);
        std::thread::sleep(Duration::from_millis(300));
        check("the page's own cuts aren't its", is_at(550, 400));
        ask(Ask::Go(format!("{}/signed", bed.home)));
        let [there, back] = d.hears_all(["\"title\":\"Signed in", "\"back\":true"]);
        check("it goes to another page", there);
        check("it says that Back leads somewhere", back);
        ask(Ask::Back);
        let [there, forward] = d.hears_all(["\"title\":\"visitor|\"title\":\"in as", "\"forward\":true"]);
        check("and goes there", there);
        check("Forward too, now", forward);
        ask(Ask::Run { call: 5, code: signed::LIVE_ROWS.into() });
        check("a live search's rows", d.until("\"call\":5").contains("\"count\":2"));
        if soon(|| is_at(250, 300)) && click(250, 300) {
            check("it says that it has the keyboard", d.hears("\"held\":true").is_some());
            if is_front() { press(0x1b); check("Escape goes to its window", d.hears("\"key\":\"Escape\"").is_some_and(|w| w.contains(&id.to_string()))) }
        } else { check("it can be clicked", false) }
        d.with(|s| s.clear());
        check("told that it is gone", d.hears("\"gone\":true").is_some());
        check("and it is", soon(|| !is_at(250, 300)));
    }

    fn signed_in(kept: &Path, path: &str) {
        let bed = Bed::new(kept);
        let (d, url) = (bed.desk(), format!("{}{path}", bed.home));
        d.open(1, url);
        check("a visitor at first", d.sees("visitor"));
        bed.signs_in();
        d.ask(1, Ask::Reload);
        d.shows("in as Made#0001");
        check("signed in elsewhere: its next page is signed in", true);
        check("one browser for the tools, one with the login", browsers() == 2);
        d.count(1);
        check("counts its results", d.until("\"call\":77").contains("\"value\":2"));
        d.ask(1, Ask::Run { call: 78, code: "document.title".into() });
        check("runs no other script", d.until("\"call\":78").contains("error"));
        let loads = bed.site.asked(path).len();
        let trade = bed.trade(path);
        wait("the price check's own", || bed.site.asked(path).len() > loads);
        check("the price check's site is in the same browser, signed in", browsers() == 2 && bed.site.asked(path)[loads].cookie.is_some());
        drop(trade);
        // Away for the game and back: the same page, not loaded again.
        d.shown_count(1);
        let loads = bed.site.asked(path).len();
        d.seen(false);
        // Longer than it takes to fall asleep.
        std::thread::sleep(Duration::from_secs(12));
        d.seen(true);
        d.shown_count(1);
        check("back from sleep as it was", bed.site.asked(path).len() == loads);
    }

    /// The numbers for the report. Each waits for a quiet moment, not for a change.
    fn memory_of(kept: &Path, path: &str, game: &str) {
        let bed = Bed::new(kept);
        bed.signs_in();
        let quiet = || std::thread::sleep(Duration::from_secs(5));
        let d = bed.desk();
        wait("the sign-in's browser to end", || browsers() == 1);
        quiet();
        let measure = |what: &str| measure(&format!("{game}, {what}"));
        measure("before opening");
        d.open(1, format!("{}{path}", bed.home));
        d.shows("in as");
        quiet();
        measure("open and awake");
        let slept = ASLEEP.load(SeqCst);
        d.seen(false);
        check("out of sight, its page falls asleep", comes(|| ASLEEP.load(SeqCst) > slept));
        std::thread::sleep(Duration::from_secs(7));
        measure("open, out of sight and asleep");
        d.seen(true);
        d.shown_count(1);
        d.tool(1, false);
        check("its browser ended with the tool", comes(|| browsers() == 1));
        quiet();
        measure("tool closed");
        d.tool(1, true);
        d.shows("in as");
        d.shown_count(1);
        d.tool(1, false);
        d.reads(1, 15);
        check("a live search keeps its browser", browsers() == 2);
        measure("tool closed, a live search running");
        check("which ends after the search", comes(|| browsers() == 1));
        quiet();
        measure("the live search over");
    }

    /// Out of sight for long, untouched: its memory comes back, and later the same page, scrolled as it was.
    fn gives_back(kept: &Path, path: &str) {
        *CLOSES.lock().expect("no panic") = Some(Duration::from_secs(12));
        let bed = Bed::new(kept);
        let url = format!("{path}?tall");
        let d = bed.open(&url);
        // The made-up page goes there by itself, but only the first time.
        check("scrolled down", d.sees("in as Made#0001, at 900"));
        let (loads, slept) = (bed.site.asked(&url).len(), ASLEEP.load(SeqCst));
        d.seen(false);
        check("it sleeps first", comes(|| ASLEEP.load(SeqCst) > slept) && browsers() == 2);
        check("untouched, its browser ends", comes(|| browsers() == 1));
        d.deaf();
        d.seen(true);
        check("shown again, scrolled as it was", d.sees("in as Made#0001, at 900"));
        check("by one more load", bed.site.asked(&url).len() == loads + 1);
        // Never a click on someone else's window.
        if !(soon(|| is_at(250, 300)) && click(250, 300)) { return check("it can be clicked", false) }
        check("clicked", soon(|| HELD.load(SeqCst)));
        d.seen(false);
        std::thread::sleep(Duration::from_secs(25));
        check("clicked on before, it stays", browsers() == 2);
        let calls = bed.site.asked(&url).len();
        d.seen(true);
        d.shown_count(1);
        check("and is the same page", bed.site.asked(&url).len() == calls);
        // The last tool closes with the overlay still up.
        d.with(|s| s.open(&[]));
        check("its tool closed, it ends at once", comes(|| browsers() == 1));
    }

    /// The app ends right after a sign-out, while the visitor's page is only just
    /// coming back: none of its browsers may stay.
    fn ends_at_once(kept: &Path, path: &str) {
        for ms in [0, 50, 200, 600, 1500] {
            let of = kept.join(format!("after-{ms}"));
            let mut child = Command::new(std::env::current_exe().expect("this program")).arg("ends-at-once").arg(&of).args([path, &ms.to_string()]).spawn().expect("another run");
            let id = child.id();
            check(&format!("a run that ends {ms} ms after a sign-out"), child.wait().is_ok_and(|c| c.success()));
            let left = || all().iter().filter(|p| p.1 == id && p.2).count();
            let now = left();
            std::thread::sleep(Duration::from_secs(1));
            check(&format!("left none of its browsers ({now} at first)"), left() == 0);
        }
    }
    fn end_at_once(kept: &Path, path: &str, ms: u64) {
        let bed = Bed::new(kept);
        let d = bed.open(path);
        assert_eq!(woke_web::browsers_on(&kept.join("web")).len(), 1, "Windows names the browser that has the folder");
        bed.login.sign_out().expect("signed out");
        std::thread::sleep(Duration::from_millis(ms));
        drop(d);
        println!("  {} had to be ended", woke_web::end_all(Duration::from_secs(4)));
        std::process::exit(0)
    }

    /// Links out: another site, in a page, in a window of its own and in a frame.
    fn elsewhere(kept: &Path, path: &str) {
        let bed = Bed::new(kept);
        let (d, url, away) = (bed.open(path), format!("{}{path}", bed.home), format!("{}/elsewhere", bed.away));
        d.deaf();
        d.ask(1, Ask::Go(format!("{url}?pop={away}")));
        d.shows("in as");
        // A pop-up would come right after; there is nothing to wait for when none does.
        std::thread::sleep(Duration::from_secs(3));
        check("no pop-up opened", bed.other.asked("/elsewhere").is_empty());
        d.ask(1, Ask::Go(format!("{url}?to={away}")));
        check("a link out is followed", d.sees("elsewhere"));
        check("in the browser without the login", comes(|| browsers() == 1));
        wait("that site to look for cookies", || !bed.other.asked("/read").is_empty());
        let before = bed.site.asked(path).len();
        d.ask(1, Ask::Go(format!("{}/frames?of={url}", bed.away)));
        d.shows("frames");
        wait("the frame", || bed.site.asked(path).len() > before);
        let calls = bed.other.asked("");
        check("another site never had the login", calls.iter().all(|c| c.cookie.is_none() && !c.path.contains("made-up")));
        check("nor a frame on it", bed.site.asked(path)[before..].iter().all(|c| c.cookie.is_none()));
        d.ask(1, Ask::Go(url));
        check("back on the site it is signed in", d.sees("in as Made#0001"));
    }

    fn login_ends(kept: &Path, path: &str) {
        let bed = Bed::new(kept);
        let d = bed.open(path);
        bed.site.end("made-up-login");
        d.ask(1, Ask::Reload);
        check("a login the site has ended shows as ended", d.sees("visitor"));
        bed.site.session("made-up-login", Some("Made#0001"));
        d.ask(1, Ask::Reload);
        d.shows("in as");
        d.shown_count(1);
        d.deaf();
        let calls = bed.site.asked(path).len();
        check("signed out with it open", bed.login.sign_out() == Ok(()));
        // The visitor's page may have made the folder anew already.
        check("the login is deleted", !kept.join("login.bin").exists() && !kept.join("sign-out-unfinished").exists());
        let came = d.sees("visitor");
        let since = bed.site.asked(path).split_off(calls);
        let how = match (since.iter().any(|c| c.cookie.is_some()), since.is_empty(), came) {
            (true, ..) => "STILL WITH A LOGIN COOKIE",
            (_, true, _) => "not at all: the site had no call",
            (_, _, false) => "the site had a call, and no visitor's page came of it",
            _ => "as a visitor's",
        };
        println!("  after the sign-out it came back {how}, {} calls", since.len());
        check("it came back as a visitor's", how == "as a visitor's");
        d.ask(1, Ask::Go(format!("{}/login", bed.home)));
        check("signed in on the site itself, and the app knows", comes(|| bed.login.status() == Status::In("Made#0001".into())));
        check("and keeps it", comes(|| kept.join("login.bin").exists()));
    }

    fn tool_closes(kept: &Path, path: &str) {
        let bed = Bed::new(kept);
        let d = bed.open(path);
        d.tool(1, false);
        check("its browser ends with the tool", comes(|| browsers() == 1));
        d.deaf();
        d.tool(1, true);
        check("opened again: signed in, on the same address", d.sees("in as"));
        d.shown_count(1);
        d.tool(1, false);
        d.reads(1, 12);
        check("a live search runs on with the tool closed", browsers() == 2);
        check("and its browser ends soon after it", comes(|| browsers() == 1));
        for wait_ms in [0, 50, 200, 600] {
            d.open(2, format!("{}{path}", bed.home));
            std::thread::sleep(Duration::from_millis(wait_ms));
            d.ask(2, Ask::Shut);
        }
        check("closed mid-load, four times, and signed out", bed.login.sign_out() == Ok(()));
        check("nothing left", comes(|| browsers() == 1) && bed.is_clean());
    }

    /// Its browser breaks: a live search goes on; signed out, it ends and says so.
    fn browser_breaks(kept: &Path, path: &str) {
        let bed = Bed::new(kept);
        bed.signs_in();
        let d = bed.desk();
        wait("the sign-in's browser to end", || browsers() == 1);
        let mine = || browsers_of(std::process::id());
        let tools = mine()[0];
        d.open(1, format!("{}{path}", bed.home));
        d.shows("in as");
        d.shown_count(1);
        d.deaf();
        for pid in mine().into_iter().filter(|p| *p != tools) { end_process(pid) }
        check("its browser was ended by force, and the live search went on", d.sees("in as"));
        d.shown_count(1);
        // With its tool closed, so no visitor's page comes in its place. Read all the while, as the tool does.
        d.tool(1, false);
        let (l, over) = (bed.login.clone(), Arc::new(AtomicBool::new(false)));
        let done = over.clone();
        let out = std::thread::spawn(move || { let r = l.sign_out(); done.store(true, SeqCst); r });
        while !over.load(SeqCst) { d.count(1); std::thread::sleep(Duration::from_millis(500)) }
        check("signed out during a live search", out.join().expect("no panic") == Ok(()));
        d.until(sites::OVER);
        check("it is over and says so, and nothing is left", comes(|| browsers() == 1) && bed.is_clean());
    }

    fn app_closes(kept: &Path) {
        let bed = Bed::new(kept);
        drop(bed.open(GAMES[0].1));
        check("both browsers end with the tools' window", comes(|| browsers() == 0));
    }

    /// Ended by force: what is left of its browser holds up neither the next start nor a sign-out.
    fn app_crashes(kept: &Path, sign_out_first: bool) {
        let bed = Bed::new(kept);
        bed.signs_in();
        wait("the sign-in's browser to end", || browsers() == 0);
        let mut child = Command::new(std::env::current_exe().expect("this program")).args(["until-ended"]).arg(kept).arg(&bed.home).stdout(Stdio::piped()).spawn().expect("another run");
        let line = BufReader::new(child.stdout.take().expect("its words")).lines().map_while(Result::ok).find(|l| l.starts_with("ready"));
        let _ = child.kill();
        let _ = child.wait();
        let died = Instant::now();
        let pids: Vec<u32> = line.expect("the other run opened it").split(' ').skip(1).filter_map(|p| p.parse().ok()).collect();
        check("the other run had both browsers", pids.len() == 2);
        // A new start of the app.
        let bed = Bed { login: signin(kept, &bed.home, &bed.site), ..bed };
        if sign_out_first {
            let first = bed.login.sign_out();
            println!("  signed out right after a crash: {first:?}");
            // Should its browser have held a file for too long, asking again finishes it.
            check("nothing is left, at the second try at the latest", (first.is_ok() || comes(|| bed.login.sign_out().is_ok())) && bed.is_clean());
        } else {
            let d = bed.desk();
            d.open(60, format!("{}{}", bed.home, GAMES[1].1));
            check("opened right after a crash, signed in", d.sees("in as"));
        }
        check("the crashed run's browsers end", comes(|| !all().iter().any(|p| p.2 && pids.contains(&p.0))));
        println!("  after {:.1} s at most", died.elapsed().as_secs_f32());
    }

    pub fn main() {
        unsafe { SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
        let args: Vec<String> = std::env::args().skip(1).collect();
        if args.first().is_some_and(|a| a == "until-ended") { return until_ended(Path::new(&args[1]), &args[2]) }
        if args.first().is_some_and(|a| a == "ends-at-once") { return end_at_once(Path::new(&args[1]), &args[2], args[3].parse().expect("a number")) }
        const FIRST: &str = "starts";
        let part = |name: String, secs, run: Box<dyn Fn(&Path)>| Part { needs: (name != FIRST).then_some(FIRST), name, secs, run };
        let mut parts = vec![part(FIRST.into(), 90, Box::new(starts))];
        type OfGame = fn(&Path, &str);
        for (name, secs, run) in [("one-window", 240, one_window as OfGame), ("native-window", 240, native_window), ("signed-in", 240, signed_in), ("elsewhere", 240, elsewhere), ("login-ends", 240, login_ends), ("tool-closes", 300, tool_closes), ("browser-breaks", 240, browser_breaks), ("put-back", 300, put_back), ("gives-back", 240, gives_back), ("ends-at-once", 240, ends_at_once)] {
            for (game, path) in GAMES { parts.push(part(format!("{name}-{game}"), secs, Box::new(move |k| run(k, path)))) }
        }
        for (game, path) in GAMES { parts.push(part(format!("memory-{game}"), 300, Box::new(move |k| memory_of(k, path, game)))) }
        parts.push(part("old-login".into(), 240, Box::new(old_login)));
        parts.push(part("app-closes".into(), 150, Box::new(app_closes)));
        parts.push(part("app-crashes-start".into(), 240, Box::new(|k| app_crashes(k, false))));
        parts.push(part("app-crashes-sign-out".into(), 300, Box::new(|k| app_crashes(k, true))));
        super::parts::run("signin-tool", parts);
    }

    /// Another run of the app, with the site open until it is ended.
    fn until_ended(kept: &Path, home: &str) {
        let none = Site::new();
        let login = signin(kept, home, &none);
        let d = Desk::new(kept, home, login);
        d.open(1, format!("{home}{}", GAMES[0].1));
        d.shows("in as");
        println!("ready {}", browsers_of(std::process::id()).iter().map(u32::to_string).collect::<Vec<_>>().join(" "));
        std::thread::sleep(Duration::from_secs(120));
    }
}
