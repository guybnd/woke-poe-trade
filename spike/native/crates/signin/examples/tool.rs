//! The trade site inside a tool with the real browser, on a made-up site on
//! this PC with a made-up login, for both games. No call leaves the PC, nobody
//! signs in, and it keeps to a folder of its own. It puts windows on the screen.
//! `cargo run -p woke-signin --example tool`. Ends with "all good", or says what
//! isn't. The memory lines are for the report.
#[cfg(windows)]
#[path = "../tests/site/mod.rs"]
mod site;

#[cfg(not(windows))]
fn main() { println!("Only on Windows.") }

#[cfg(windows)]
fn main() { on_windows::main() }

#[cfg(windows)]
mod on_windows {
    use super::site::Site;
    use std::cell::{Cell, RefCell};
    use std::io::{BufRead, BufReader};
    use std::path::{Path, PathBuf};
    use std::process::{Command, Stdio};
    use std::rc::Rc;
    use std::sync::Arc;
    use std::sync::mpsc::{Receiver, channel};
    use std::time::{Duration, Instant};
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::Graphics::Gdi::{GetDC, GetPixel, ReleaseDC};
    use windows::Win32::System::Diagnostics::ToolHelp::*;
    use windows::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS_EX};
    use windows::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_TERMINATE, TerminateProcess};
    use windows::Win32::UI::HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetThreadDpiAwarenessContext};
    use woke_pages::signed::{Home, SCRIPTS};
    use woke_pages::sites::{self, Ask, Placed};
    use woke_pages::windows::{Keys, Sites};
    use woke_signin::tool::Opener;
    use woke_signin::{CIPHER, Disk, Ended, Page, Parts, Signin, Status, Times};
    use woke_web::{Browser, Event, Extra, Options, Own, Place, page};

    const GAMES: [(&str, &str); 2] = [("PoE 1", "/trade/search/L/abc"), ("PoE 2", "/trade2/search/poe2/L/abc")];
    const SLOW: Duration = Duration::from_secs(30);
    /// The tool's number in the settings, as the app tells which are open.
    const TOOL: i64 = 12;

    fn wait(what: &str, ok: impl Fn() -> bool) {
        let end = Instant::now() + SLOW;
        while !ok() { assert!(Instant::now() < end, "never: {what}"); std::thread::sleep(Duration::from_millis(50)) }
    }

    // ---- processes ----

    /// The browsers this process started, one for each folder.
    fn browsers_of(parent: u32) -> Vec<u32> { all().into_iter().filter(|p| p.1 == parent && p.2).map(|p| p.0).collect() }
    fn browsers() -> usize { browsers_of(std::process::id()).len() }
    /// Number, parent, and whether it is Edge's engine.
    fn all() -> Vec<(u32, u32, bool)> {
        let mut out = vec![];
        unsafe {
            let shot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0).expect("snapshot");
            let mut e = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
            let mut more = Process32FirstW(shot, &mut e).is_ok();
            while more {
                let end = e.szExeFile.iter().position(|c| *c == 0).unwrap_or(260);
                out.push((e.th32ProcessID, e.th32ParentProcessID, String::from_utf16_lossy(&e.szExeFile[..end]).eq_ignore_ascii_case("msedgewebview2.exe")));
                more = Process32NextW(shot, &mut e).is_ok();
            }
            let _ = CloseHandle(shot);
        }
        out
    }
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
    fn end_process(pid: u32) { unsafe { if let Ok(p) = OpenProcess(PROCESS_TERMINATE, false, pid) { let _ = TerminateProcess(p, 1); let _ = CloseHandle(p); } } }

    // ---- the app in small ----

    thread_local! {
        static SITES: RefCell<Option<Rc<Sites>>> = const { RefCell::new(None) };
        static SEEN: Cell<bool> = const { Cell::new(true) };
    }
    struct Desk { tools: Browser, heard: Receiver<String>, login: Signin, kept: PathBuf, home: String }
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
            Desk { tools, heard, login, kept: kept.into(), home: home.into() }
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
        fn until(&self, part: &str) -> String {
            let end = Instant::now() + SLOW;
            loop {
                let w = self.heard.recv_timeout(end.saturating_duration_since(Instant::now())).unwrap_or_else(|_| panic!("the tool never heard {part:?}"));
                assert!(!w.contains("made-up-login"), "the login reached the tool's page");
                if w.contains(part) { return w }
            }
        }
        fn shows(&self, title: &str) { self.until(&format!("\"title\":\"{title}")); }
        fn deaf(&self) { while self.heard.try_recv().is_ok() {} }
        fn count(&self, id: u64) { self.ask(id, Ask::Run { call: 77, code: SCRIPTS[0].into() }) }
    }
    fn pixel(x: i32, y: i32) -> u32 { unsafe { let dc = GetDC(None); let p = GetPixel(dc, x, y).0; ReleaseDC(None, dc); p } }

    pub fn main() {
        unsafe { SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
        let args: Vec<String> = std::env::args().skip(1).collect();
        if args.first().is_some_and(|a| a == "until-ended") { return until_ended(Path::new(&args[1]), &args[2]) }
        let kept = std::env::temp_dir().join(format!("woke-signin-tool-{}", std::process::id()));
        let (site, other) = (Site::new(), Site::new());
        site.session("made-up-login", Some("Made#0001"));
        // Two hosts, so that a cookie of the one is none of the other's.
        let (home, away) = (format!("http://127.0.0.1:{}", site.1), format!("http://localhost:{}/elsewhere", other.1));
        let at = Instant::now();
        let step = |what: &str| println!("{:>6} ms  {what}", at.elapsed().as_millis());

        old_login(&home, &format!("http://localhost:{}", other.1));
        step("a login an earlier build left in the tools' folder is dropped, and only that");

        // First, what no document settles: does a window of the one browser show inside one of the other's?
        let login = signin(&kept, &home, &site);
        let d = Desk::new(&kept, &home, login.clone());
        std::thread::sleep(Duration::from_secs(3));
        for (n, (game, path)) in GAMES.iter().enumerate() {
            let (id, url) = (n as u64 * 10 + 1, format!("{home}{path}"));
            println!("---- {game} ----");
            assert_eq!(browsers(), 1, "only the tools' own browser with no trade site open");
            measure("before opening");
            // Signed out, then the player signs in while it is open.
            d.open(id, url.clone());
            d.shows("visitor");
            wait("the site's colour on screen", || pixel(100 + 50 + 300, 100 + 50 + 200) == 0x00b4_901e);
            step("the site shows inside the tool's window");
            assert_eq!(login.sign_in(), Ended::Done("Made#0001".into()));
            d.ask(id, Ask::Reload);
            d.shows("in as Made#0001");
            step("signed in elsewhere: its next page is signed in");
            assert_eq!(browsers(), 2, "one browser for the tools, one with the login");
            std::thread::sleep(Duration::from_secs(5));
            measure("open and awake");

            // The three scripts and no other.
            d.count(id);
            assert!(d.until("\"call\":77").contains("\"value\":2"));
            d.ask(id, Ask::Run { call: 78, code: "document.title".into() });
            assert!(d.until("\"call\":78").contains("error"));
            step("counts its results, and runs nothing else");

            // The price check's trade site beside it: the same browser.
            let trade = Browser::open_with(Options { title: "Trade".into(), url: url.clone(), place: Place::At { x: 700, y: 100, w: 500, h: 400 }, data: kept.join("web"), new_windows_here: false, login: None, own: None },
                Extra { gate: Some(Arc::new(login.pass())), fill: None }, |_| ()).expect("a window");
            let loads = site.asked(path).len();
            wait("the price check's own", || site.asked(path).len() > loads);
            assert_eq!(browsers(), 2, "both trade sites share the browser with the login");
            drop(trade);
            step("beside the price check's, in one browser");

            // Away for the game and back: the same page, not loaded again.
            std::thread::sleep(Duration::from_secs(2));
            let loads = site.asked(path).len();
            d.seen(false);
            std::thread::sleep(Duration::from_secs(12));
            measure("open, out of sight and asleep");
            d.seen(true);
            d.deaf();
            d.count(id);
            assert!(d.until("\"call\":77").contains("\"value\":2"));
            wait("its colour again", || pixel(100 + 50 + 300, 100 + 50 + 200) == 0x00b4_901e);
            assert_eq!(site.asked(path).len(), loads, "it was loaded again");
            step("back from sleep as it was");

            // Links out: another site, in a page, in a window of its own and in a frame.
            d.ask(id, Ask::Go(format!("{url}?pop={away}")));
            d.shows("in as");
            std::thread::sleep(Duration::from_secs(2));
            assert!(other.asked("/elsewhere").is_empty(), "a pop-up opened");
            d.ask(id, Ask::Go(format!("{url}?to={away}")));
            d.shows("elsewhere");
            wait("the browser with the login to end", || browsers() == 1);
            d.ask(id, Ask::Go(format!("{away}?again").replace("/elsewhere?again", &format!("/frames?of={url}"))));
            d.shows("frames");
            std::thread::sleep(Duration::from_secs(2));
            let calls = other.asked("");
            assert!(calls.iter().any(|c| c.path.starts_with("/read")) && calls.iter().all(|c| c.cookie.is_none() && !c.path.contains("made-up")), "another site had the login");
            assert!(site.asked(path).last().is_some_and(|c| c.cookie.is_none()), "a frame in another site was signed in");
            step("other sites are in the tools' browser, and never had the login");
            d.ask(id, Ask::Go(url.clone()));
            d.shows("in as Made#0001");
            step("and back on the site it is signed in");

            // The site ends the login.
            site.end("made-up-login");
            d.ask(id, Ask::Reload);
            d.shows("visitor");
            site.session("made-up-login", Some("Made#0001"));
            d.ask(id, Ask::Reload);
            d.shows("in as");
            step("a login the site has ended shows as ended");

            // Signed out with the tool open and the site in it.
            let calls = site.asked("").len();
            login.sign_out().expect("all of it deleted");
            assert!(!kept.join("login.bin").exists() && !kept.join("sign-out-unfinished").exists());
            d.shows("visitor");
            assert!(site.asked("")[calls..].iter().all(|c| c.cookie.is_none()), "the login was still there after the sign-out");
            step("signed out with it open: it came back as a visitor's");

            // Signed in on the site itself: the app is too.
            d.ask(id, Ask::Go(format!("{home}/login")));
            wait("the app to know", || login.status() == Status::In("Made#0001".into()));
            step("signed in on the site itself, and the app knows");

            // The tool closed as a whole, and opened again.
            d.ask(id, Ask::Go(url.clone()));
            d.shows("in as");
            d.tool(id, false);
            wait("its browser to end with the tool", || browsers() == 1);
            std::thread::sleep(Duration::from_secs(3));
            measure("tool closed");
            d.deaf();
            d.tool(id, true);
            d.shows("in as");
            step("closed with its tool, and back on the same address");

            // A live search runs on with the tool closed.
            let read = |secs: u64| for _ in 0..secs { d.count(id); std::thread::sleep(Duration::from_secs(1)) };
            read(2);
            d.tool(id, false);
            read(15);
            assert_eq!(browsers(), 2, "the live search's page went while it was read");
            measure("tool closed, a live search running");
            wait("its browser to end after the search", || browsers() == 1);
            std::thread::sleep(Duration::from_secs(3));
            measure("the live search over");
            step("a live search kept it, and it went soon after");

            // Its browser breaks: a live search goes on; signed out, it ends and says so.
            d.tool(id, true);
            d.shows("in as");
            d.ask(id, Ask::Shut);
            wait("it to go", || browsers() == 1);
            let mine = || browsers_of(std::process::id());
            let kept_one = mine()[0];
            d.open(id + 1, url.clone());
            d.shows("in as");
            d.count(id + 1);
            d.until("\"call\":77");
            std::thread::sleep(Duration::from_secs(1));
            d.deaf();
            for pid in mine().into_iter().filter(|p| *p != kept_one) { end_process(pid) }
            d.shows("in as");
            step("its browser was ended by force, and the live search went on");
            d.count(id + 1);
            d.until("\"call\":77");
            // Read all the while, as the tool does.
            let (l, over) = (login.clone(), Arc::new(std::sync::atomic::AtomicBool::new(false)));
            let done = over.clone();
            let out = std::thread::spawn(move || { let r = l.sign_out(); done.store(true, std::sync::atomic::Ordering::SeqCst); r });
            while !over.load(std::sync::atomic::Ordering::SeqCst) { d.count(id + 1); std::thread::sleep(Duration::from_millis(500)) }
            out.join().expect("no panic").expect("all of it deleted");
            d.until(sites::OVER);
            assert!(!kept.join("web").exists() && browsers() == 1);
            step("signed out during a live search: it is over, and nothing is left");
            d.ask(id + 1, Ask::Shut);

            // Closed while it still loads, and signed out at once.
            assert_eq!(login.sign_in(), Ended::Done("Made#0001".into()));
            for wait_ms in [0, 50, 200, 600] {
                d.open(id + 2, url.clone());
                std::thread::sleep(Duration::from_millis(wait_ms));
                d.ask(id + 2, Ask::Shut);
            }
            login.sign_out().expect("all of it deleted");
            assert!(!kept.join("web").exists() && !kept.join("login.bin").exists());
            wait("only the tools' browser to be left", || browsers() == 1);
            step("closed mid-load, four times: nothing left");
        }

        // The app goes with the site open.
        println!("---- the app's end ----");
        assert_eq!(login.sign_in(), Ended::Done("Made#0001".into()));
        d.open(50, format!("{home}{}", GAMES[0].1));
        d.shows("in as");
        let Desk { tools, login: l, kept: k, home: h, .. } = d;
        drop(tools);
        wait("every browser to end", || browsers() == 0);
        step("the tools' window closed, and both browsers with it");

        // And ended by force: what is left of its browser holds up neither the next start nor a sign-out.
        drop((l, login));
        for sign_out_first in [false, true] {
            let mut child = Command::new(std::env::current_exe().expect("this program")).args(["until-ended"]).arg(&k).arg(&h).stdout(Stdio::piped()).spawn().expect("another run");
            let line = BufReader::new(child.stdout.take().expect("its words")).lines().map_while(Result::ok).find(|l| l.starts_with("ready")).expect("the other run opened it");
            let pids: Vec<u32> = line.split(' ').skip(1).filter_map(|p| p.parse().ok()).collect();
            assert_eq!(pids.len(), 2);
            child.kill().expect("ended by force");
            let _ = child.wait();
            let died = Instant::now();
            let login = signin(&k, &h, &site);
            if sign_out_first {
                let first = login.sign_out();
                step(&format!("signed out right after a crash: {first:?}"));
                // Should its browser have held a file for too long, asking again finishes it.
                if first.is_err() { std::thread::sleep(Duration::from_secs(10)); login.sign_out().expect("deleted at the second try") }
                assert!(!k.join("web").exists() && !k.join("login.bin").exists() && !k.join("sign-out-unfinished").exists());
            } else {
                let d = Desk::new(&k, &h, login.clone());
                d.open(60, format!("{h}{}", GAMES[1].1));
                d.shows("in as");
                step("opened, signed in, right after a crash");
            }
            wait("the crashed run's browsers to end", || !all().iter().any(|p| p.2 && pids.contains(&p.0)));
            step(&format!("the crashed run's browsers were gone after {:.1} s at most", died.elapsed().as_secs_f32()));
            wait("ours to end", || browsers() == 0);
        }
        let _ = std::fs::remove_dir_all(&k);
        println!("all good");
    }

    /// A tools' folder of its own, with a login made in it as an earlier build let
    /// the player do, and another site's.
    fn old_login(home: &str, other: &str) {
        let data = std::env::temp_dir().join(format!("woke-signin-old-tools-{}", std::process::id()));
        let open = |url: String| Browser::open(Options { title: "Old tools".into(), url, place: Place::At { x: 100, y: 100, w: 300, h: 200 }, data: data.clone(), new_windows_here: false, login: None, own: None }, |_| ()).expect("a window");
        let forget = |b: &Browser, of: &str| {
            let (tell, told) = channel();
            let of = Home::of(&[of]);
            b.page(move |_, v| woke_pages::windows::forget(v, of, move |n| { let _ = tell.send(n); }).expect("asked"));
            told.recv_timeout(SLOW).expect("an answer about its cookies")
        };
        // The storage of the page that is there, after this script.
        let storage = |b: &Browser, code: &'static str| {
            let (tell, told) = channel();
            b.page(move |_, v| unsafe { woke_pages::windows::run(1, 1, v, code, Rc::new(move |w| { let _ = tell.send(w); })) }.expect("asked"));
            told.recv_timeout(SLOW).expect("an answer about its storage")
        };
        let there = |b: &Browser, on: &str| {
            let on = on.to_string();
            let end = Instant::now() + SLOW;
            loop {
                let (tell, told) = channel();
                let part = on.clone();
                b.page(move |_, v| { let _ = tell.send(woke_web::address(v).is_ok_and(|u| u.starts_with(&part))); });
                if told.recv_timeout(SLOW) == Ok(true) { return std::thread::sleep(Duration::from_secs(1)) }
                assert!(Instant::now() < end, "never at {on}");
                std::thread::sleep(Duration::from_millis(100));
            }
        };
        let signs_in = |b: &Browser| for of in [home, other] { b.go(&format!("{of}/signed")); there(b, &format!("{of}/signed")) };
        let ended = || wait("its browser to end", || browsers() == 0);
        let b = open("about:blank".into());
        signs_in(&b);
        b.go(&format!("{home}/signed"));
        there(&b, &format!("{home}/signed"));
        assert!(storage(&b, "localStorage.setItem('a','made up');localStorage.length").contains("\"value\":1"));
        drop(b);
        ended();
        // The next start finds it on the disk, and drops it.
        let b = open(format!("{home}/elsewhere"));
        there(&b, home);
        assert!(storage(&b, "localStorage.length").contains("\"value\":1"));
        assert_eq!(forget(&b, home), 1, "the old login wasn't there to start with");
        wait("it to be gone", || forget(&b, home) == 0);
        wait("its storage to be gone", || storage(&b, "localStorage.length").contains("\"value\":0"));
        // Signed out while it runs.
        signs_in(&b);
        assert_eq!(forget(&b, home), 1);
        wait("it to be gone", || forget(&b, home) == 0);
        drop(b);
        ended();
        let b = open("about:blank".into());
        assert_eq!(forget(&b, home), 0, "it came back from the disk");
        assert_eq!(forget(&b, other), 1, "another site's was dropped too");
        drop(b);
        ended();
        let _ = std::fs::remove_dir_all(&data);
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
