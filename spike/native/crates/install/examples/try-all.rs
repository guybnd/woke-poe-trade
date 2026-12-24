//! Every step a player's PC goes through, on real Windows or in Wine, with the
//! stand-in app: `try-all <folder with 1.0.0, 1.0.1, 1.0.2, 1.0.3>` (packaging/try.sh
//! makes it). Only ever touches the test app's own id and folders. A `PART` line says
//! which part of the list the steps after it are of: `test-installer` reads them.
#[cfg(not(windows))]
fn main() { eprintln!("Only on Windows") }
#[cfg(windows)]
fn main() { it::main() }

#[cfg(windows)]
#[path = "test-installer/feed.rs"]
mod feed;

#[cfg(windows)]
mod it {
    use super::feed::{Server, serve};
    use std::path::{Path, PathBuf};
    use std::process::{Child, Command};
    use std::sync::Arc;
    use std::sync::atomic::Ordering::Relaxed;
    use std::time::{Duration, Instant};
    use woke_install::layout::{Root, State};
    use woke_install::{Version, identity::Identity, win};
    use windows::Win32::System::Registry::HKEY_CURRENT_USER;

    const ID: &str = "io.github.guybnd.woke-poe-trade.native-test";

    /// A player's own files, named as the app names them. PoE 2's settings are a part of config.json.
    const MINE: [(&str, &str); 7] = [
        ("login.bin", "secret"), ("web/EBWebView/Default/Cookies", "cookies"), ("tools/EBWebView/Default/x", "page"), ("apt-data/config.json", r#"{"widgets":[],"woke":{"gameConfig":"poe1.ini","poe2":{"gameConfig":"poe2.ini"}}}"#),
        ("apt-data/woke-app.json", r#"{"game":"poe2","autoUpdate":true}"#), ("apt-data/docs/sessions.json", "[1]"), ("apt-data/docs/poe2-sessions.json", "[2]"),
    ];

    struct Pc { from: PathBuf, who: Identity, root: Root, data: PathBuf, server: Arc<Server>, bad: u32 }
    fn v(s: &str) -> Version { Version::read(s).unwrap() }
    fn until(secs: u64, f: impl Fn() -> bool) -> bool { let t = Instant::now(); while !f() { if t.elapsed() > Duration::from_secs(secs) { return false } std::thread::sleep(Duration::from_millis(50)) } true }

    impl Pc {
        fn check(&mut self, what: &str, good: bool) { println!("{} {what}", if good { "PASS" } else { self.bad += 1; "FAIL" }); }
        fn state(&self) -> State { self.root.state() }
        fn starter(&self) -> PathBuf { self.root.0.join(self.who.starter()) }
        fn setup(&self, version: &str) -> PathBuf { self.from.join(version).join(format!("Woke-Native-Test-{version}-setup.exe")) }
        fn said(&self) -> String { std::fs::read_to_string(self.data.join("said.txt")).unwrap_or_default() }
        /// What the app does at its next starts.
        fn plan(&self, what: &str) { std::fs::create_dir_all(&self.data).unwrap(); let _ = std::fs::remove_file(self.data.join("said.txt")); std::fs::write(self.data.join("do.txt"), what).unwrap() }
        /// How many seconds the app takes to quit; the real one waits for its browsers.
        fn slow(&self, secs: u32) { let at = self.data.join("slow.txt"); if secs == 0 { let _ = std::fs::remove_file(at); } else { std::fs::write(at, secs.to_string()).unwrap() } }
        /// It is on its way out, slowly: `before` is still the version in use and nothing else was opened.
        /// Then `after` opens, once the old one has let go of everything, and nothing counts as a crash.
        fn waits_for(&self, before: &str, after: &str, word: &str, reports: usize) -> bool {
            let began = until(60, || self.said().contains(word));
            std::thread::sleep(Duration::from_secs(1));
            let said = self.said();
            let still = !said.contains("browsers gone") && !said.contains(&format!("{after} up ")) && self.state().current == Some(v(before)) && self.root.is_whole(v(before));
            let opened = until(40, || self.said().contains(&format!("{after} up ")));
            let said = self.said();
            let order = said.find("browsers gone").zip(said.find(&format!("{after} up "))).is_some_and(|(a, b)| a < b);
            let once = said.matches(" up ").count() == 2 && self.state().trying.is_none_or(|t| t.starts <= 1);
            if !(began && still && opened && order && once) { println!("     began {began}, waited {still}, opened {opened}, in order {order}, once {once}") }
            began && still && opened && order && once && self.reports().len() == reports
        }
        fn open(&self) -> Child { Command::new(self.starter()).spawn().expect("the starter starts") }
        /// Its starter holds this; one that only sees to the web view doesn't.
        fn runs(&self) -> bool { win::is_open(ID) }
        fn close(&self) -> bool { win::stop(ID).is_some() && until(10, || !self.runs()) }
        fn reports(&self) -> Vec<serde_json::Value> {
            let mut all: Vec<PathBuf> = std::fs::read_dir(self.data.join("crash-reports")).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "json")).collect();
            all.sort();
            all.iter().filter_map(|p| serde_json::from_slice(&std::fs::read(p).ok()?).ok()).collect()
        }
        fn entry(&self, name: &str) -> Option<String> { win::place::text(HKEY_CURRENT_USER, &format!(r"Software\Microsoft\Windows\CurrentVersion\Uninstall\{ID}"), name) }
        fn files_stay(&mut self, when: &str) {
            fn walk(at: &Path, top: &Path, all: &mut Vec<(String, Vec<u8>)>) {
                for e in std::fs::read_dir(at).into_iter().flatten().flatten() {
                    let name = e.path().strip_prefix(top).unwrap().to_string_lossy().replace('\\', "/");
                    if e.path().is_dir() { if name != "crash-reports" { walk(&e.path(), top, all) } } else if !["said.txt", "do.txt", "slow.txt"].contains(&&*name) { all.push((name, std::fs::read(e.path()).unwrap_or_default())) }
                }
            }
            let mut all = vec![];
            walk(&self.data, &self.data, &mut all);
            all.sort();
            let mut own: Vec<(String, Vec<u8>)> = MINE.iter().map(|(n, t)| (n.to_string(), t.as_bytes().to_vec())).collect();
            own.sort();
            self.check(&format!("sign-in, browser folder, saved files and both games' settings are byte for byte the same {when}"), all == own);
        }
        fn uninstall(&self) -> bool {
            let un = self.root.0.join("Uninstall.exe");
            // It works from a copy of itself, so its end is seen by the folder.
            un.exists() && Command::new(un).arg("/S").status().is_ok() && until(40, || !self.root.0.exists())
        }
        /// As Task Manager does it.
        fn end_app(&self) { if let Some(id) = self.said().lines().filter_map(|l| l.split(" up ").nth(1)?.split(' ').next()?.parse::<u32>().ok()).next_back() { let _ = Command::new("taskkill").args(["/f", "/pid", &id.to_string()]).output(); } }
        /// One kind of end; the app must be back after it, and a report say this.
        fn crash(&mut self, how: &str, kind: &str, words: &str, dump: bool) {
            let had = self.reports().len();
            self.plan(&format!("{how}\nwait"));
            let mut c = self.open();
            let back = until(30, || self.said().matches(" up ").count() == 2);
            let new = self.reports();
            let r = new.last().cloned().unwrap_or_default();
            let text = format!("{} {}", r["title"].as_str().unwrap_or(""), r["detail"].as_str().unwrap_or(""));
            println!("     {text}");
            self.check(&format!("{how}: one report, \"{words}\""), new.len() == had + 1 && r["kind"] == kind && text.contains(words) && r["game"] == "poe2" && r["log"].as_str().is_some_and(|l| l.contains("[App] up")));
            if dump { let good = std::fs::read(self.data.join(format!("crash-reports/{}.dmp", r["id"].as_str().unwrap_or("")))).is_ok_and(|b| b.starts_with(b"MDMP")); self.check(&format!("{how}: a memory dump beside it"), good) }
            self.check(&format!("{how}: the app is back"), back);
            self.close();
            let _ = c.wait();
        }
    }

    pub fn main() {
        let from = PathBuf::from(std::env::args().nth(1).expect("try-all <folder>"));
        let from = std::fs::canonicalize(&from).map(|p| PathBuf::from(p.to_string_lossy().trim_start_matches(r"\\?\"))).expect("that folder");
        let who = Identity::read(&std::fs::read(from.join("test.json")).unwrap()).unwrap();
        assert_eq!(who.id, ID, "only the test app");
        let local = win::local().unwrap();
        let (root, data) = (Root(who.root(&local)), local.join(&who.data));
        let mut pc = Pc { server: serve(from.clone()), from, who, root, data, bad: 0 };
        println!("{}\nprogram {}\nfiles   {}\n", win::system(), pc.root.0.display(), pc.data.display());
        drop(win::stop(ID));
        pc.uninstall();
        let _ = std::fs::remove_dir_all(&pc.root.0);
        let _ = std::fs::remove_dir_all(&pc.data);
        assert!(!pc.root.0.exists(), "an earlier run is still there");

        // ---------- Setup ----------
        println!("PART installer");
        let code = |s: std::io::Result<std::process::ExitStatus>| s.ok().and_then(|s| s.code());
        let t = Instant::now();
        let got = code(Command::new(pc.setup("1.0.0")).arg("/S").status());
        println!("     setup took {:.1} s", t.elapsed().as_secs_f32());
        pc.check("setup, quiet, ends with 0", got == Some(0));
        let is = pc.state().current == Some(v("1.0.0")) && pc.root.is_whole(v("1.0.0")) && pc.starter().exists() && pc.root.0.join("Uninstall.exe").exists();
        pc.check("1.0.0 is in place", is);
        let links = win::place::links(&pc.who);
        let lead = links.len() == 2 && links.iter().all(|l| win::place::leads_to(l).is_some_and(|t| t.to_string_lossy().eq_ignore_ascii_case(&pc.starter().to_string_lossy())));
        pc.check("shortcuts lead to the starter", lead);
        let listed = pc.entry("DisplayVersion").as_deref() == Some("1.0.0") && pc.entry("QuietUninstallString").is_some_and(|s| s.contains("Uninstall.exe"));
        pc.check("in Windows' list of apps", listed);
        std::thread::sleep(Duration::from_secs(1));
        let quiet = pc.said().is_empty();
        pc.check("a quiet setup doesn't open the app", quiet);

        // ---------- Open, open again, close ----------
        for (name, text) in MINE {
            let at = pc.data.join(name);
            std::fs::create_dir_all(at.parent().unwrap()).unwrap();
            std::fs::write(at, text).unwrap();
        }
        pc.plan("wait");
        let mut c = pc.open();
        let up = until(20, || pc.said().contains("1.0.0 up "));
        pc.check("it opens, with its own folder", up);
        std::thread::sleep(Duration::from_millis(500));
        println!("     the starter keeps {}", memory(c.id()));
        let second = code(Command::new(pc.starter()).status());
        let shown = second == Some(0) && until(10, || pc.said().contains("asked Show")) && pc.said().matches(" up ").count() == 1;
        pc.check("opened twice: the first one shows itself", shown);
        let gone = pc.close() && pc.said().contains("asked Quit") && code(c.wait()) == Some(0);
        pc.check("asked to close, it closes", gone);

        pc.plan("quit-soon\nwait");
        pc.slow(5);
        let mut c = pc.open();
        until(20, || pc.said().contains("quitting"));
        let second = code(Command::new(pc.starter()).status());
        let back = second == Some(0) && until(20, || pc.said().matches(" up ").count() == 2) && pc.said().contains("browsers gone") && pc.runs();
        pc.slow(0);
        pc.check("opened again while it is still quitting: it comes back", back && pc.reports().is_empty());
        pc.close();
        let _ = c.wait();

        // ---------- Crashes ----------
        pc.crash("fault", "native-crash", "0xC0000005 (a memory fault)", true);
        // Wine ends the program itself then, with no word to anyone.
        if in_wine() { println!("SKIP overflow: only on real Windows") } else { pc.crash("overflow", "native-crash", "0xC00000FD (out of stack)", true) }
        pc.crash("panic", "main-error", "a test of panics", false);
        pc.crash("abort", "native-crash", "0xC0000409", false);
        pc.crash("c-abort", "native-crash", "stopped itself", true);
        for (how, words) in [("helper", "0xC0000005"), ("helper-panic", "a helper's panic")] {
            let had = pc.reports().len();
            pc.plan(how);
            let mut c = pc.open();
            let on = until(30, || pc.said().contains("helper ended")) && pc.said().matches(" up ").count() == 1;
            let r = pc.reports();
            pc.check(&format!("{how}: another process of the app crashes: a report, and the app goes on"), on && r.len() == had + 1 && r.last().is_some_and(|r| r["kind"] == "process-gone" && r["detail"].as_str().is_some_and(|d| d.contains(words))));
            pc.close();
            let _ = c.wait();
        }
        let had = pc.reports().len();
        pc.plan("wait");
        let mut c = pc.open();
        until(20, || pc.said().contains(" up "));
        pc.end_app();
        let stays = until(10, || !pc.runs());
        std::thread::sleep(Duration::from_secs(2));
        pc.check("ended in Task Manager: stays closed, no report", stays && !pc.runs() && pc.reports().len() == had);
        let _ = c.wait();
        pc.plan("fail\nwait");
        let ended = code(pc.open().wait());
        pc.check("an end with a plain error: no report, not opened again", ended == Some(1) && pc.reports().len() == had && pc.said().matches(" up ").count() == 1);

        // ---------- Update ----------
        println!("PART updates");
        *pc.server.newest.lock().unwrap() = "1.0.1".into();
        pc.server.sent.store(0, Relaxed);
        pc.plan("update\nwait");
        pc.slow(5);
        let had = pc.reports().len();
        let mut c = pc.open();
        let waited = pc.waits_for("1.0.0", "1.0.1", "restarting", had);
        pc.slow(0);
        pc.check("Restart now with an app that takes 5 seconds to quit: 1.0.1 only opens once it is gone, and it is no crash", waited);
        let new = until(60, || pc.said().contains("1.0.1 up "));
        pc.check("1.0.0 updates itself to 1.0.1", new && pc.state().current == Some(v("1.0.1")) && pc.state().previous == Some(v("1.0.0")));
        let (sent, whole) = (pc.server.sent.load(Relaxed), std::fs::metadata(pc.from.join("1.0.1/woke-1.0.1.pack")).unwrap().len());
        println!("     fetched {sent} of {whole} bytes");
        let less = sent < whole / 2;
        pc.check("only what changed was fetched", less);
        let _ = c.wait();
        let renewed = std::fs::read(pc.starter()).unwrap() == std::fs::read(pc.root.version(v("1.0.1")).join("woke-start.exe")).unwrap() && std::fs::read_to_string(pc.root.0.join("starter.json")).unwrap().trim() == "1.0.1";
        pc.check("the starter of 1.0.1 took over", renewed);
        println!("     a minute's wait: a new version must run that long");
        let kept = until(80, || pc.entry("DisplayVersion").as_deref() == Some("1.0.1")) && pc.state().trying.is_none();
        pc.check("after a minute it counts as good, and Windows' list says 1.0.1", kept);
        pc.close();
        pc.files_stay("by the update");

        // ---------- Back ----------
        println!("PART previous-version");
        pc.server.off.store(true, Relaxed);
        pc.plan("back\nwait");
        pc.slow(5);
        let had = pc.reports().len();
        let mut c = pc.open();
        let waited = pc.waits_for("1.0.1", "1.0.0", "restarting", had);
        pc.slow(0);
        pc.check("going back with an app that takes 5 seconds to quit: 1.0.0 only opens once it is gone, and it is no crash", waited);
        let old = until(30, || pc.said().contains("1.0.0 up "));
        pc.check("back to 1.0.0, with no connection", old && pc.state().skip == Some(v("1.0.1")));
        pc.close();
        let _ = c.wait();
        pc.server.off.store(false, Relaxed);
        pc.plan("begin");
        let mut c = pc.open();
        let skipped = until(20, || pc.said().contains(r#""skipped":"1.0.1""#));
        pc.check("1.0.1 doesn't come back by itself", skipped);
        pc.close();
        let _ = c.wait();
        pc.files_stay("by going back");

        // ---------- A version that can't start ----------
        *pc.server.newest.lock().unwrap() = "1.0.2".into();
        pc.plan("update\nfault\nfault\nfault\nbegin");
        let mut c = pc.open();
        let left = until(90, || pc.said().contains("notify Back on 1.0.0"));
        pc.check("1.0.2 crashes three times at its start: back on 1.0.0 by itself", left && pc.state().skip == Some(v("1.0.2")) && pc.said().matches("1.0.2 up ").count() == 3);
        pc.close();
        let _ = c.wait();
        until(10, || !pc.runs());

        // ---------- Killed in the middle of a download ----------
        println!("PART updates");
        *pc.server.newest.lock().unwrap() = "1.0.3".into();
        pc.server.slow.store(true, Relaxed);
        pc.plan("update\nupdate\nwait");
        let mut c = pc.open();
        let half = pc.root.incoming(v("1.0.3"));
        let began = until(30, || std::fs::read_dir(&half).is_ok_and(|d| d.count() > 2));
        let _ = c.kill();
        pc.end_app();
        let _ = c.wait();
        std::thread::sleep(Duration::from_secs(1));
        let safe = pc.state().current == Some(v("1.0.0")) && pc.root.is_whole(v("1.0.0")) && !half.join("native.json").exists();
        pc.check("killed in the middle of a download: 1.0.0 is as it was", began && safe);
        pc.server.slow.store(false, Relaxed);
        let mut c = pc.open();
        let done = until(60, || pc.said().contains("1.0.3 up "));
        pc.check("the next start goes on with it, and 1.0.3 runs", done && pc.root.is_whole(v("1.0.3")));

        // ---------- Setup over a running app ----------
        println!("PART installer");
        let bytes = std::fs::read(pc.setup("1.0.1")).unwrap();
        let cut = pc.from.join("damaged-setup.exe");
        let mut wrong = bytes.clone();
        // One bit of the pack it carries, in a file the PC doesn't have: those it has are taken from there.
        let _ = std::fs::remove_dir_all(pc.root.version(v("1.0.1")));
        let pack = std::fs::read(pc.from.join("1.0.1/woke-1.0.1.pack")).unwrap();
        let list = woke_install::pack::Manifest::at(&pc.from.join("1.0.1")).unwrap();
        let here: Vec<_> = std::fs::read_dir(pc.root.0.join("versions")).unwrap().flatten().filter_map(|e| woke_install::pack::Manifest::at(&e.path()).ok()).flat_map(|m| m.files).map(|f| f.sha256).collect();
        let new = list.files.iter().filter(|f| !here.contains(&f.sha256)).max_by_key(|f| f.packed).expect("a file of its own");
        println!("     damaged: {}", new.path);
        let n = (new.packed as usize).min(64);
        let some = &pack[new.at as usize..][..n];
        let at = wrong.windows(n).position(|w| w == some).expect("setup carries the pack as it is");
        wrong[at + n / 2] ^= 1;
        std::fs::write(&cut, &wrong).unwrap();
        // Without setup's own check first, so the check of every file is what refuses it.
        let refused = code(Command::new(&cut).args(["/S", "/NCRC"]).status());
        let _ = std::fs::remove_file(&cut);
        pc.check("a damaged setup changes nothing", refused == Some(1) && pc.state().current == Some(v("1.0.3")) && pc.runs());
        std::fs::write(pc.data.join("do.txt"), "wait").unwrap();
        // Longer than the app ever takes, and still not ended by force.
        pc.slow(12);
        let had = pc.reports().len();
        let got = code(Command::new(pc.setup("1.0.1")).args(["/S", "--updated", "--force-run"]).status());
        pc.slow(0);
        let over = until(30, || pc.said().contains("1.0.1 up "));
        pc.check("setup over a running app closes it, puts its own version in and opens it", got == Some(0) && over && pc.said().contains("asked Quit") && pc.state().current == Some(v("1.0.1")));
        let said = pc.said();
        let waited = said.find("browsers gone").zip(said.rfind("1.0.1 up ")).is_some_and(|(a, b)| a < b) && pc.reports().len() == had;
        pc.check("setup waits for an app that takes 12 seconds to quit, and it is no crash", waited);
        let _ = c.wait();
        // Setup opened this one, so its starter is found by name.
        for (id, _) in win::running().unwrap_or_default().iter().filter(|p| p.1.eq_ignore_ascii_case(&pc.who.starter())) { let _ = Command::new("taskkill").args(["/f", "/pid", &id.to_string()]).output(); }
        std::thread::sleep(Duration::from_millis(500));
        let left = pc.said().matches("asked Quit").count();
        std::fs::write(pc.data.join("do.txt"), "wait").unwrap();
        let mut c = pc.open();
        let one = until(20, || pc.said().matches("asked Quit").count() == left + 1 && pc.said().matches("1.0.1 up ").count() == 2);
        pc.check("the starter was ended, the app wasn't: opening it again leaves one app", one);
        pc.close();
        let _ = c.wait();
        pc.plan("restart-soon\nwait");
        let mut c = pc.open();
        until(20, || pc.said().contains(" up "));
        let _ = c.kill();
        let _ = c.wait();
        let again = until(30, || pc.said().matches(" up ").count() == 2) && pc.said().contains("restarting") && pc.runs();
        pc.check("the starter was ended, then the app asks for a restart: it is opened again", again);
        pc.close();

        // Everything taken by a cleaner; the box that says so is still up while setup runs.
        let (all, away) = (pc.root.0.join("versions"), pc.root.0.join("away"));
        std::fs::rename(&all, &away).unwrap();
        let mut boxed = pc.open();
        std::thread::sleep(Duration::from_secs(4));
        let up = boxed.try_wait().is_ok_and(|e| e.is_none()) && !pc.runs();
        let back = code(Command::new(pc.setup("1.0.1")).arg("/S").status()) == Some(0) && pc.root.is_whole(v("1.0.1")) && pc.state().current == Some(v("1.0.1"));
        pc.check("files gone: setup puts them back while the box about it is still open", up && back);
        let _ = boxed.kill();
        let _ = boxed.wait();
        let _ = std::fs::remove_dir_all(&away);
        let mut c = Command::new(pc.setup("1.0.1"));
        std::fs::remove_file(pc.root.version(v("1.0.1")).join("woke-app.exe")).unwrap();
        let fixed = code(c.arg("/S").status()) == Some(0) && pc.root.is_whole(v("1.0.1")) && pc.state().current == Some(v("1.0.1"));
        pc.check("setup again puts a missing file back", fixed);
        pc.files_stay("by setup");

        // ---------- Start with Windows ----------
        println!("PART start-with-windows");
        win::place::start_with_windows(&pc.who, &pc.root.0, true).unwrap();
        let on = win::place::starts_with_windows(&pc.who, &pc.root.0);
        win::place::start_with_windows(&pc.who, &pc.root.0, false).unwrap();
        let off = !win::place::starts_with_windows(&pc.who, &pc.root.0);
        win::place::start_with_windows(&pc.who, &pc.root.0, true).unwrap();
        pc.check("start with Windows, on and off", on && off);

        // ---------- Microsoft's web view ----------
        println!("PART installer");
        let has = woke_install::runtime::installed();
        println!("     web view: {}", has.clone().unwrap_or("missing".into()));
        if has.is_some() {
            let fine = code(Command::new(pc.starter()).args(["--woke-web-view", "--quiet"]).status());
            pc.check("web view there: nothing to do", fine == Some(0));
        } else {
            // Something else than Microsoft's in its place. It would write a file if it ran.
            std::fs::copy(std::env::current_exe().unwrap(), pc.from.join("not-microsofts.exe")).unwrap();
            let out = Command::new(pc.starter()).args(["--woke-web-view", "--quiet"]).env("WOKE_WEB_VIEW_FROM", "http://127.0.0.1:8765/not-microsofts.exe").output().unwrap();
            let _ = std::fs::remove_file(pc.from.join("not-microsofts.exe"));
            let words = String::from_utf8_lossy(&out.stdout).into_owned();
            println!("     {}", words.trim());
            pc.check("web view missing: a program that isn't Microsoft's is refused", out.status.code() == Some(3) && words.contains("isn't signed by Microsoft"));
        }

        // ---------- Out ----------
        pc.plan("wait");
        let mut c = pc.open();
        until(20, || pc.said().contains(" up "));
        let out = pc.uninstall();
        pc.check("removing it, also while it runs", out);
        let _ = c.wait();
        let clean = links.iter().all(|l| !l.exists()) && pc.entry("DisplayName").is_none() && win::place::text(HKEY_CURRENT_USER, r"Software\Microsoft\Windows\CurrentVersion\Run", ID).is_none();
        pc.check("no shortcut, list entry or start with Windows left", clean);
        pc.files_stay("by removing the app");
        let _ = std::fs::remove_dir_all(&pc.data);
        println!("\n{}", if pc.bad == 0 { "All good".into() } else { format!("{} failed", pc.bad) });
        std::process::exit(pc.bad.min(100) as i32);
    }

    fn in_wine() -> bool {
        use windows::Win32::System::LibraryLoader::*;
        unsafe { GetModuleHandleW(windows::core::w!("ntdll.dll")).is_ok_and(|m| GetProcAddress(m, windows::core::s!("wine_get_version")).is_some()) }
    }
    fn memory(id: u32) -> String {
        use windows::Win32::System::{ProcessStatus::*, Threading::*};
        unsafe {
            let Ok(p) = OpenProcess(PROCESS_QUERY_INFORMATION | PROCESS_VM_READ, false, id) else { return "?".into() };
            let mut m = PROCESS_MEMORY_COUNTERS_EX::default();
            let _ = GetProcessMemoryInfo(p, (&raw mut m).cast(), size_of_val(&m) as u32);
            let _ = windows::Win32::Foundation::CloseHandle(p);
            format!("{:.1} MB in memory, {:.1} MB of its own", m.WorkingSetSize as f64 / 1e6, m.PrivateUsage as f64 / 1e6)
        }
    }
}
