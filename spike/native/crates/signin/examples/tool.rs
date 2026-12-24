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
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
    use std::sync::mpsc::{Receiver, channel};
    use std::time::{Duration, Instant};
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::Graphics::Gdi::{GetDC, GetPixel, ReleaseDC};
    use windows::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS_EX};
    use windows::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};
    use windows::Win32::UI::HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetThreadDpiAwarenessContext};
    use woke_pages::signed::{Home, SCRIPTS};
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
    /// Of all this process started: private memory in MB, and how many processes.
    fn memory() -> (f64, usize) {
        let all = all();
        let (mut want, mut sum, mut count) = (browsers_of(std::process::id()), 0., 0);
        while let Some(pid) = want.pop() {
            want.extend(all.iter().filter(|p| p.1 == pid && p.0 != pid && p.2).map(|p| p.0));
            let mut m = PROCESS_MEMORY_COUNTERS_EX { cb: size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32, ..Default::default() };
            unsafe { if let Ok(p) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) { let _ = GetProcessMemoryInfo(p, (&raw mut m).cast(), m.cb); let _ = CloseHandle(p); } }
            sum += m.PrivateUsage as f64 / 1048576.;
            count += 1;
        }
        (sum, count)
    }
    fn measure(what: &str) { let (mb, n) = memory(); println!("MEMORY  {what:<52} {mb:>6.1} MB in {n} processes, {} browsers", browsers()) }

    // ---- the app in small ----

    thread_local! {
        static SITES: RefCell<Option<Rc<Sites>>> = const { RefCell::new(None) };
        static SEEN: Cell<bool> = const { Cell::new(true) };
    }
    struct Desk { tools: Browser, heard: Receiver<String> }
    fn signin(kept: &Path, url: &str, site: &Site) -> Signin {
        let disk = Disk::new(kept.into(), CIPHER);
        let open = Page { site: url.into(), data: disk.browser() }.opener();
        Signin::new(Parts { disk, open, main: site.wire(), probe: site.wire(), times: Times { fresh: Duration::ZERO, ..Times::default() }, hear: Box::new(|e| println!("  {e:?}")) })
    }
    impl Desk {
        fn new(kept: &Path, home: &str, login: Signin) -> Desk {
            let (up, is_up) = channel();
            let desk = |_| page::Answer::new(200, "text/html", b"<title>Tools</title><body style='background:#000'><script>chrome.webview.postMessage('here')</script>".to_vec());
            let tools = Browser::open(Options {
                title: "Tools".into(), url: format!("{}/index.html", page::SITE), place: Place::Over { x: 100, y: 100, w: 1000, h: 700 }, data: kept.join("tools"),
                new_windows_here: false, login: None, own: Some(Own { desk: Arc::new(desk), script: String::new() }),
            }, move |e| match e {
                Event::Said(_) => { let _ = up.send(()); }
                Event::Ending => if let Some(s) = SITES.with(|s| s.borrow_mut().take()) { s.clear() },
                Event::Failed(e) => println!("  the tools' window: {e}"),
                _ => {}
            }).expect("a window");
            is_up.recv_timeout(SLOW).expect("the tools' page");
            tools.show(true);
            let (tell, heard) = channel();
            let (site, data, of) = (home.to_string(), kept.join("web"), login.clone());
            tools.mouth().later(move || {
                let (env, window) = page::stage().expect("the page's browser");
                let keys = Keys { ours: Arc::new(|_| None), held: Arc::new(|_| ()) };
                let signed = Opener { login: of, home: Home::of(&[&site]), site, data, keys: keys.clone(), mouth: page::mouth().expect("a window"), log: Arc::new(|l| println!("  {l}")) };
                let all = Sites::new(env, window, keys, Box::new(signed), SEEN.get(), move |w| { let _ = tell.send(w); });
                SITES.with(|s| *s.borrow_mut() = Some(all));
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
        fn is_clean(&self) -> bool { !["login.bin", "web", "sign-out-unfinished"].iter().any(|f| self.kept.join(f).exists()) }
    }
    const COLOUR: u32 = 0x00b4_901e;
    fn is_on_screen() -> bool { pixel(100 + 50 + 300, 100 + 50 + 200) == COLOUR }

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
        /// Its made-up login page gives a cookie: in the browser once it is sent.
        fn signs_in(&self, site: &Site, home: &str) {
            self.b.go(format!("{home}/signed"));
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
        for visitor in [false, true] {
            wait("the browsers before it to end", || browsers() == 0);
            let b = Plain::new(&web);
            if !visitor { check("the browser has the login", b.sent(&bed.site, &bed.home, path)) }
            b.forget(&bed.home);
            assert!(!b.sent(&bed.site, &bed.home, path), "it still has it");
            if visitor { b.sent(&bed.site, &bed.home, "/visits"); wait("a visitor's cookie", || b.sent(&bed.site, &bed.home, path)) }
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
    fn one_window(kept: &Path, path: &str) {
        let bed = Bed::new(kept);
        let d = bed.desk();
        d.open(1, format!("{}{path}", bed.home));
        d.shows("visitor");
        check("the site's colour on screen, inside the tools' window", comes(is_on_screen));
        d.seen(false);
        check("gone with the tools", comes(|| !is_on_screen()));
        d.seen(true);
        check("and back with them", comes(is_on_screen));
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
        d.seen(false);
        std::thread::sleep(Duration::from_secs(12));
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
        let calls = bed.site.asked(path).len();
        check("signed out with it open", bed.login.sign_out() == Ok(()));
        // The visitor's page may have made the folder anew already.
        check("the login is deleted", !kept.join("login.bin").exists() && !kept.join("sign-out-unfinished").exists());
        check("it came back as a visitor's", d.sees("visitor") && bed.site.asked(path)[calls..].iter().all(|c| c.cookie.is_none()));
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
        // Read all the while, as the tool does.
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
        const FIRST: &str = "starts";
        let part = |name: String, secs, run: Box<dyn Fn(&Path)>| Part { needs: (name != FIRST).then_some(FIRST), name, secs, run };
        let mut parts = vec![part(FIRST.into(), 90, Box::new(starts))];
        type OfGame = fn(&Path, &str);
        for (name, secs, run) in [("one-window", 150, one_window as OfGame), ("signed-in", 240, signed_in), ("elsewhere", 240, elsewhere), ("login-ends", 240, login_ends), ("tool-closes", 300, tool_closes), ("browser-breaks", 240, browser_breaks), ("put-back", 300, put_back)] {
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
