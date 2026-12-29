//! The installer, updates, going back a version and starting with Windows, tried on
//! this PC by itself: `test-installer.exe`, in the folder tools it came with
//! (packaging/one.sh makes it). First the stand-in app's round (`small`, by
//! `try-all`), then the real app's (`real`), both as the locked test build only
//! (crates/made-up). Everything it adds is taken away again, also when it is stopped:
//! a second copy of it waits for that.
//!
//! `test-installer.exe --clean` takes away what a run left that Windows itself cut off.
//!
//! `--first` does only what a release rests on, in under ten minutes, all of it with the real app: setup
//! and the first start, one update, removing it, moving over from a made-up "today's app" with the settings
//! of both games, back by a click without it coming again, and the look before and after. `--rest` does all
//! that `--first` leaves out. Both together are a whole run; each is one of its own, with its own results.
//!
//! `--only-real` leaves the stand-in app's round out, and `--only-move` does only the
//! moving over from a made-up "today's app" (`move`): the other checks are "not run" then.
//!
//! `--first --locked-screen` also runs behind the lock screen, which is refused otherwise: pictures, the
//! overlay and finding the game's window are "not run" then, and so the run doesn't stand for a release by itself.
//!
//! The results are in `out/test/<when>`, in the form of spike/native/tools/test.
#[cfg(not(windows))]
fn main() { eprintln!("Only on Windows") }
#[cfg(windows)]
mod feed;
#[cfg(windows)]
mod moving;
#[cfg(windows)]
mod pc;
#[cfg(windows)]
mod report;
#[cfg(windows)]
fn main() { it::main() }

#[cfg(windows)]
mod it {
    use super::feed::{Server, serve};
    use super::pc::{self, App, StandIn, until};
    use super::report::{self, Got, Part::{self, *}, check, not_run, say, shot, stage};
    use serde_json::{Value, json};
    use std::path::Path;
    use std::process::{Command, Stdio};
    use std::sync::Arc;
    use std::sync::atomic::Ordering::Relaxed;
    use std::time::{Duration, Instant};
    use windows::Win32::System::Registry::HKEY_CURRENT_USER;
    use woke_install::identity::Identity;
    use woke_install::layout::Root;
    use woke_install::pack::{Manifest, OnDisk, Watch, stage as unpack};
    use woke_install::{Version, win};

    const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
    const SMALL: [&str; 4] = ["1.0.0", "1.0.1", "1.0.2", "1.0.3"];
    const OLD: &str = "2.0.0";
    const NEW: &str = "2.0.1";
    /// Longer than the updater waits before it looks again whether it may restart.
    const LOOKS_AGAIN: u64 = 75;

    /// What a whole run checks with the real app. One of these that never came is "not run".
    pub const PLAN: [(Part, u8, &str); 26] = [
        (Installer, 0, "the build is the locked test build"),
        (Installer, 0, "setup installs 2.0.0 and opens it"),
        (Installer, 0, "every folder it uses is the test build's own"),
        (Installer, 1, "it finds the stand-in for PoE 1"),
        (Installer, 2, "it finds the stand-in for PoE 2"),
        (Updates, 0, "2.0.1 is fetched from the feed on this PC, only what changed"),
        (Updates, 1, "no restart while the stand-in for PoE 1 runs"),
        (Updates, 2, "no restart while the stand-in for PoE 2 runs"),
        (Updates, 0, "Restart now opens 2.0.1"),
        (Updates, 0, "files that didn't change are shared by both versions"),
        (Updates, 0, "after a minute it counts as good"),
        (Updates, 1, "the PoE 1 setting that was changed is still there"),
        (Updates, 2, "the PoE 2 setting that was changed is still there"),
        (Previous, 0, "back on 2.0.0 without a connection"),
        (Previous, 0, "2.0.1 doesn't come back by itself"),
        (Previous, 1, "the PoE 1 setting that was changed is still there"),
        (Previous, 2, "the PoE 2 setting that was changed is still there"),
        (Startup, 0, "on: the entry is in Windows' start-up list"),
        (Startup, 0, "what the entry starts opens the app"),
        (Startup, 0, "off: the entry is gone"),
        (Installer, 0, "removed while it runs: no folder, shortcut or entry left"),
        (Installer, 0, "every step with the stand-in app was done"),
        (Installer, 0, "nothing of the test is left on this PC"),
        (Installer, 0, "nothing else changed: settings, sign-in, today's app, both games' filters"),
        (Installer, 1, "a link from its PoE 1 folder to another folder: it doesn't start, and nothing is written there"),
        (Installer, 2, "a link from its PoE 2 folder to another folder: it doesn't start, and nothing is written there"),
    ];
    const LOCKED: usize = 0;
    /// In `--rest` only, by their place in PLAN.
    const REST_ONLY: [usize; 14] = [6, 7, 9, 10, 13, 14, 15, 16, 17, 18, 19, 21, 24, 25];

    #[derive(Clone, Copy, PartialEq, Debug)]
    pub enum Mode { Whole, First, Rest, OnlyReal, OnlyMove }
    static MODE: std::sync::OnceLock<Mode> = std::sync::OnceLock::new();
    pub fn mode() -> Mode { *MODE.get().unwrap_or(&Mode::Whole) }
    /// What this run has to check: what another part has isn't "not run" here.
    pub fn plan() -> impl Iterator<Item = &'static (Part, u8, &'static str)> {
        let m = mode();
        let real = PLAN.iter().enumerate().filter(move |(i, _)| match m { Mode::First => !REST_ONLY.contains(i), _ => true }).map(|(_, p)| p);
        real.chain(super::moving::PLAN.iter().filter(move |p| match m { Mode::First => super::moving::in_first(p.2), Mode::Rest => !super::moving::in_first(p.2), _ => true }))
    }

    fn v(s: &str) -> Version { Version::read(s).unwrap() }
    fn code(s: std::io::Result<std::process::ExitStatus>) -> Option<i32> { s.ok().and_then(|s| s.code()) }

    pub fn main() {
        // Said in our own words instead of a box nobody may be there to close.
        // SAFETY: the first line of `main`: there is no other thread yet.
        unsafe { std::env::set_var("WOKE_NO_BOX", "1") }
        pc::real_dots();
        let args: Vec<String> = std::env::args().skip(1).collect();
        let arg = |n: usize| args.get(n).map(String::as_str).unwrap_or("");
        match arg(0) {
            "--stand-in" => return pc::stand_in(arg(1)),
            "--cleaner-first" => return pc::cleaner_first(arg(1), arg(2)),
            "--cleaner" => return pc::cleaner(arg(1).parse().unwrap_or(0), Path::new(arg(2))),
            "--clean" => {
                if !woke_made_up::TEST { return println!("This isn't the test program for the test build.") }
                if let Some(why) = pc::busy(false) { return println!("Nothing was removed: {why}") }
                let left = pc::clean();
                return if left.is_empty() { println!("Nothing of the test app is left on this PC.") } else { println!("Still there:\n{}", left.join("\n")) };
            }
            "" => {}
            "--first" => { let _ = MODE.set(Mode::First); }
            "--rest" => { let _ = MODE.set(Mode::Rest); }
            "--only-real" => { let _ = MODE.set(Mode::OnlyReal); }
            "--only-move" => { let _ = MODE.set(Mode::OnlyMove); }
            other => return println!("What is {other}? Start it with --first, with --rest, or with nothing after its name for both."),
        }
        let mode = mode();
        let here = std::env::current_exe().unwrap().parent().unwrap().to_path_buf();
        // ---------- May it run at all? ----------
        let refuse = |why: &str| -> ! { println!("REFUSED: {why}\nNothing was installed or changed."); std::process::exit(2) };
        if !woke_made_up::TEST { refuse("this test program wasn't built for the locked test build.") }
        if let Some(app) = pc::inside() { refuse(&format!("this was started inside the app {app}, which has copies of AppData and the registry of its own. Start it from a PowerShell of the Start menu.")) }
        if let Some(why) = pc::busy(true) { refuse(&why) }
        // Setup would add it for good. Wine has none, and gets it.
        if std::env::var_os("WOKE_NO_WINDOW").is_none() && woke_install::runtime::installed().is_none() { refuse("Microsoft's web view (WebView2) isn't on this PC, and setup would add it.") }
        let left = pc::left();
        if !left.is_empty() { refuse(&format!("something of an earlier try is still here:\n  {}\n`test-installer.exe --clean` takes it away.", left.join("\n  "))) }
        woke_made_up::no_links();
        if let Err(e) = std::net::TcpListener::bind("127.0.0.1:8765") { refuse(&format!("the feed's place on this PC (port 8765) is in use: {e}")) }
        report::begin(&here);
        pc::stay_awake();
        // What setup unpacks goes with the rest, also when it is cut off.
        let temp = report::dir().join("temp");
        let _ = std::fs::create_dir_all(&temp);
        // SAFETY: there is no other thread yet.
        for name in ["TEMP", "TMP"] { unsafe { std::env::set_var(name, &temp) } }
        println!("Looking whether these are the locked test builds");
        if let Err(e) = locked(&here) {
            check(PLAN[LOCKED].0, 0, PLAN[LOCKED].2, false, &e);
            let _ = std::fs::remove_dir_all(&temp);
            report::end(Some(&format!("REFUSED before anything was installed: {e}")));
            std::process::exit(2)
        }
        check(PLAN[LOCKED].0, 0, PLAN[LOCKED].2, true, woke_made_up::MARK);

        // From here on something may be left: the second copy sees to it when this one ends early.
        if let Err(e) = pc::keep_together(&report::dir()) { let _ = std::fs::remove_dir_all(&temp); report::end(Some(&format!("REFUSED before anything was installed: {e}"))); std::process::exit(2) }
        pc::watch();
        let before = before_after(&here, "before");
        if let Some(why) = before.as_ref().ok().and_then(|t| t.lines().find(|l| l.starts_with("STOP"))) { pc::over(Some(why)) }

        if matches!(mode, Mode::Whole | Mode::Rest) { small(&here) }
        let feed = serve(here.join("real"));
        if mode != Mode::OnlyMove {
            real(&here, &feed);
            let left = pc::clean();
            if !left.is_empty() { pc::over(Some(&format!("the real app's round left something that can't be removed: {}", left.join(", ")))) }
        }
        super::moving::all(&here, &feed);
        stage("Taking everything away again");
        pc::keep_logs();
        let left = pc::clean();
        let after = before_after(&here, "after");
        // check.ps1 looks for itself: it goes by its own list.
        let seen: Vec<&str> = after.as_ref().map(|t| t.lines().filter(|l| l.starts_with("STOP") || l.starts_with("LEFT")).collect()).unwrap_or_default();
        check(Installer, 0, PLAN[22].2, left.is_empty() && seen.is_empty(), &format!("{} {}", left.join(", "), seen.join(", ")));
        same(&before, &after);
        pc::over(None)
    }

    // ---------- The lock ----------

    fn find(all: &[u8], some: &[u8]) -> bool { !some.is_empty() && all.len() >= some.len() && (0..=all.len() - some.len()).any(|i| all[i] == some[0] && all[i..].starts_with(some)) }
    /// Every setup carries the pack that is looked at, whole; each program in the pack has the mark, and so
    /// has the starter that does setup's work; and all of it is for the test app's own id, folders and feed.
    fn locked(here: &Path) -> Result<(), String> {
        let at = report::dir().join("unpacked");
        let done = (|| { for (folder, versions, own) in [("small", &SMALL[..], "test.json"), ("real", &[OLD, NEW][..], "test.json"), ("move", &super::moving::VERSIONS[..], "move/move.json")] {
            // Only what this run starts.
            if match mode() { Mode::OnlyMove => folder != "move", Mode::First | Mode::OnlyReal => folder == "small", _ => false } { continue }
            for version in versions {
                let dir = here.join(folder).join(version);
                let read = |f: &str| std::fs::read(dir.join(f)).map_err(|e| format!("{}: {e}", dir.join(f).display()));
                let (list, m) = (read("native.json")?, Manifest::at(&dir)?);
                if m.version != v(version) { return Err(format!("{} says it is {}", dir.display(), m.version)) }
                let setup = read(&if folder == "move" { format!("Woke-Native-Test-Setup-{version}.exe") } else { format!("Woke-Native-Test-{version}-setup.exe") })?;
                let into = at.join(version);
                // Checks the bytes of every file against the list.
                unpack(&m, &into, &[], &mut OnDisk(dir.join(&m.pack.name)), &Watch { stop: None, told: None }).map_err(|e| format!("{version}: {e}"))?;
                let starter = std::fs::read(into.join("woke-start.exe")).map_err(|e| format!("{version}: its starter: {e}"))?;
                for (what, bytes) in [(m.exe.as_str(), &std::fs::read(into.join(&m.exe)).map_err(|e| e.to_string())?), ("woke-start.exe", &starter)] {
                    if !find(bytes, woke_made_up::MARK.as_bytes()) { return Err(format!("{version}: {what} isn't the locked test build")) }
                }
                let who = std::fs::read(here.join(own)).map_err(|e| format!("{own}: {e}"))?;
                // Refuses any app but the test one, and any feed but one on this PC.
                Identity::read(&who)?;
                let folder: Vec<u8> = format!(r"\Programs\{}", woke_made_up::NAME).encode_utf16().flat_map(u16::to_le_bytes).collect();
                for (what, bytes) in [("list", &list), ("files", &read(&m.pack.name)?), ("starter", &starter), ("description", &who), ("folder", &folder)] {
                    if !find(&setup, bytes) { return Err(format!("the setup of {version} has another {what} than the one that was looked at")) }
                }
            }
        }
        let today = std::fs::read(here.join(super::moving::TODAY)).map_err(|e| format!("{}: {e}", super::moving::TODAY))?;
        if find(&today, woke_made_up::MARK.as_bytes()) { Ok(()) } else { Err(format!("{} isn't the locked test build", super::moving::TODAY)) } })();
        let _ = std::fs::remove_dir_all(&at);
        done
    }

    // ---------- Before and after ----------

    /// `check.ps1`: every file and entry that must stay as it is. Err: it couldn't run.
    fn before_after(here: &Path, when: &str) -> Result<String, String> {
        stage(&format!("Writing down what is on this PC {when} the test: settings, sign-in, today's app, both games"));
        let logs = report::dir().join("logs");
        std::fs::copy(here.join("check.ps1"), logs.join("check.ps1")).map_err(|e| format!("check.ps1: {e}"))?;
        let (log, bad) = (logs.join(format!("check-{when}.log")), logs.join(format!("check-{when}-errors.log")));
        let mut c = Command::new("powershell.exe");
        // PowerShell 7's own modules, when this was started from there, don't work in Windows' one.
        c.env_remove("PSModulePath").env("TEMP", &logs).env("TMP", &logs);
        c.args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-File"]).arg(logs.join("check.ps1")).arg(when).stderr(std::fs::File::create(&bad).map_err(|e| e.to_string())?);
        let mut text = String::new();
        let ended = pc::run(c, 900, |l| { text += l; text.push('\n') });
        let _ = std::fs::write(&log, &text);
        // Something that couldn't be read is missing from both lists: they would look the same.
        if std::fs::metadata(&bad).is_ok_and(|m| m.len() > 0) { text += "NOT DONE\n" } else { let _ = std::fs::remove_file(&bad); }
        if ended == Some(0) && logs.join(format!("{when}.txt")).is_file() { Ok(text) } else { Err(format!("check.ps1 {when} didn't end well, see logs/check-{when}.log")) }
    }
    fn same(before: &Result<String, String>, after: &Result<String, String>) {
        let name = PLAN[23].2;
        match (before, after) {
            (Err(e), _) | (_, Err(e)) => not_run(Installer, 0, name, e),
            (Ok(b), Ok(a)) => {
                let lines = a.lines().filter(|l| l.contains(" lines in ") || l.starts_with("OTHER PROGRAMS")).collect::<String>();
                if a.lines().any(|l| l == "CHANGED:") { check(Installer, 0, name, false, "see logs/check-after.log") }
                else if a.contains("SAME: ") && !b.contains("NOT DONE") && !a.contains("NOT DONE") { check(Installer, 0, name, true, &lines) }
                else { not_run(Installer, 0, name, "some files couldn't be read, so they couldn't be compared; the others are the same. See logs/check-after.log and check-after-errors.log") }
            }
        }
    }

    // ---------- The stand-in app's round ----------

    fn in_wine() -> bool {
        use windows::Win32::System::LibraryLoader::*;
        unsafe { GetModuleHandleW(windows::core::w!("ntdll.dll")).is_ok_and(|m| GetProcAddress(m, windows::core::s!("wine_get_version")).is_some()) }
    }

    fn small(here: &Path) {
        stage("The updater's own tests");
        let run = |name: &str, args: &[&str], secs: u64, line: &mut dyn FnMut(&str)| -> Option<i32> {
            use std::io::Write;
            let mut log = std::fs::File::create(report::dir().join("logs").join(format!("{name}.log"))).ok()?;
            let dir = here.join("small");
            let mut c = Command::new(dir.join(format!("{name}.exe")));
            c.args(args).current_dir(&dir).stderr(log.try_clone().ok()?);
            pc::run(c, secs, |l| { let _ = writeln!(log, "{l}"); line(l) })
        };
        let mut last = String::new();
        // Wine lets a folder with an open file in it be renamed, and these are about Windows refusing it.
        let held: &[&str] = if in_wine() { &["a_refused_move_leaves_both_where_they_are", "setup_again_over_a_file_in_use"] } else { &[] };
        for t in held { not_run(Updates, 0, &format!("the updater's own test {t}"), "only on real Windows: a folder with an open file in it") }
        let skip: Vec<&str> = held.iter().flat_map(|t| ["--skip", t]).collect();
        let ended = run("updates-test", &skip, 300, &mut |l| if l.starts_with("test result:") { last = l.into() });
        let name = "the updater's own tests";
        if last.is_empty() { not_run(Updates, 0, name, "they gave no result, see logs/updates-test.log") } else { check(Updates, 0, name, ended == Some(0) && last.contains(" 0 failed"), &last) }

        stage("Every step with the small stand-in app (about 5 minutes)");
        let (mut part, mut done) = (Installer, 0);
        let ended = run("try-all", &["."], 1200, &mut |l| {
            if let Some(p) = l.strip_prefix("PART ") { part = Part::named(p).unwrap_or(part) }
            if let Some(w) = l.strip_prefix("PASS ") { done += 1; check(part, 0, &format!("stand-in app: {w}"), true, "") }
            if let Some(w) = l.strip_prefix("FAIL ") { check(part, 0, &format!("stand-in app: {w}"), false, "see logs/try-all.log") }
            if let Some(w) = l.strip_prefix("SKIP ") { not_run(part, 0, &format!("stand-in app: {w}"), w) }
        });
        // A step that failed is a line of its own; this one is about steps that never came.
        let whole = std::fs::read_to_string(report::dir().join("logs/try-all.log")).is_ok_and(|t| t.lines().any(|l| l == "All good" || l.ends_with(" failed")));
        if whole { check(Installer, 0, PLAN[21].2, true, &format!("{done} passed")) } else { check(Installer, 0, PLAN[21].2, false, &format!("it ended early with {ended:?}, see logs/try-all.log")) }
        // The real app starts on a clean PC, whatever that round left.
        let left = pc::clean();
        if !left.is_empty() { pc::over(Some(&format!("the stand-in app's round left something that can't be removed: {}", left.join(", ")))) }
        let _ = std::fs::create_dir_all(report::dir().join("temp"));
    }

    // ---------- The real app's round ----------

    /// Each step ends the round when the next one makes no sense without it; what
    /// is left of the plan is "not run" then.
    fn real(here: &Path, feed: &Arc<Server>) { if let Err(e) = steps(here, feed) { say(&format!("The rest with the real app can't be tried: {e}")) } }

    /// The setting this test changes, one for each game.
    pub const LEVELS: [(u8, u64); 2] = [(1, 71), (2, 79)];
    pub fn level(data: &Path, game: u8) -> Option<u64> {
        let all: Value = serde_json::from_slice(&std::fs::read(data.join("apt-data/config.json")).ok()?).ok()?;
        let w = all["widgets"].as_array()?.iter().find(|w| w["wmType"] == "woke-loot-filter")?;
        let own = if game == 2 { "poe2" } else { "poe1" };
        (if w["fieldsGame"].as_str().unwrap_or("poe1") == own { w } else { &w["byGame"][own] })["fallbackAreaLevel"].as_u64()
    }

    /// The last line in its log on whether an update may go in.
    fn verdict(data: &Path) -> Option<String> {
        let text = String::from_utf8_lossy(&std::fs::read(data.join("native-log.txt")).ok()?).into_owned();
        text.lines().rev().find(|l| l.contains("[Updater]") && l.contains("waiting")).map(String::from)
    }

    fn steps(here: &Path, feed: &Arc<Server>) -> Got {
        let from = here.join("real");
        let who = Identity::read(&std::fs::read(here.join("test.json")).map_err(|e| e.to_string())?)?;
        let folders = woke_made_up::pc().unwrap();
        let (root, data) = (Root(folders.program.clone()), folders.data.clone());
        let app = App::new(&data);
        *feed.newest.lock().unwrap() = OLD.into();
        let entry = |name: &str| win::place::text(HKEY_CURRENT_USER, &format!(r"Software\Microsoft\Windows\CurrentVersion\Uninstall\{}", who.id), name);
        let run_entry = || win::place::text(HKEY_CURRENT_USER, RUN, &who.id);

        // ---------- Setup, with its window ----------
        stage("The real app: setup");
        let t = Instant::now();
        let mut setup = Command::new(from.join(OLD).join(format!("Woke-Native-Test-{OLD}-setup.exe"))).spawn().map_err(|e| format!("setup didn't start: {e}"))?;
        let window = until(20, || pc::window_of(setup.id()).is_some() || setup.try_wait().is_ok_and(|e| e.is_some()));
        std::thread::sleep(Duration::from_millis(700));
        match pc::window_of(setup.id()).filter(|_| window).ok_or("its window was gone too soon".to_string()).and_then(|w| pc::picture_of(w, "setup")) { Ok(f) => shot(Installer, 0, &f, "setup's window"), Err(e) => not_run(Installer, 0, "picture of setup's window", &e) }
        // Its first page waits for a click, and nothing may be in place before that.
        std::thread::sleep(Duration::from_secs(2));
        let waited = setup.try_wait().is_ok_and(|e| e.is_none()) && !root.0.exists();
        if let Some(w) = pc::window_of(setup.id()) { pc::press_ok(w); }
        let ended = until(180, || setup.try_wait().is_ok_and(|e| e.is_some()));
        let good = ended && code(setup.wait()) == Some(0);
        if !ended { let _ = setup.kill(); }
        let took = t.elapsed();
        let up = until(60, || app.up().last().is_some_and(|u| u.0 == OLD));
        let in_place = root.state().current == Some(v(OLD)) && root.is_whole(v(OLD)) && entry("DisplayVersion").as_deref() == Some(OLD) && win::place::links(&who).iter().all(|l| win::place::leads_to(l).is_some());
        check(PLAN[1].0, 0, PLAN[1].2, good && waited && up && in_place, &format!("setup {:.0} s, open after {:.0} s; waited for a click {waited}, ended well {good}, opened {up}, folder, shortcuts and list entry {in_place}", took.as_secs_f32(), t.elapsed().as_secs_f32()));
        if !up { return Err("it didn't open".into()) }
        let own = std::fs::read_to_string(data.join("test-build.txt")).unwrap_or_default();
        let (mine, not) = (own.lines().filter(|l| l.starts_with("own ")).count(), own.lines().filter(|l| l.starts_with("REAL")).count());
        check(PLAN[2].0, 0, PLAN[2].2, mine > 0 && not == 0, &format!("{mine} its own, {not} others, see logs/test-build.txt"));
        if not > 0 || mine == 0 { return Err("the lock".into()) }

        // ---------- Both games ----------
        let mut stand_in: Option<StandIn> = None;
        for (game, to) in LEVELS {
            stage(&format!("A stand-in for PoE {game}, the overlay over it, and a setting changed"));
            // The next one is there before the last one goes, so a game runs all the time.
            let next = StandIn::open(here, game)?;
            drop(stand_in.replace(next));
            let on = stand_in.as_ref().unwrap();
            let plan = &PLAN[2 + game as usize];
            let found = until(30, || app.ask(json!({ "op": "plays" }), 5) == Some(json!(game)));
            // It looks for the window in front, and there is none behind the lock screen.
            if !found && pc::locked() { not_run(plan.0, game, plan.2, pc::BEHIND) } else { check(plan.0, game, plan.2, found, "") }
            match pc::over_the_game(on, &format!("overlay-poe{game}")) { Ok(f) => shot(Installer, game, &f, &format!("the overlay over the stand-in for PoE {game}")), Err(e) => not_run(Installer, game, &format!("picture of the overlay over PoE {game}"), &e) }
            let set = app.ask(json!({ "op": "set", "game": game, "level": to }), 10) == Some(json!(true)) && until(20, || level(&data, game) == Some(to));
            check(Installer, game, &format!("a PoE {game} setting can be changed"), set, &format!("the loot filter's area level is {:?}", level(&data, game)));
        }
        let kept = |part: Part, first: usize| for (game, to) in LEVELS { let is = level(&data, game); check(part, game, PLAN[first + game as usize - 1].2, is == Some(to), &format!("set to {to}, now {is:?}")) };

        // ---------- Update ----------
        stage("An update from the feed on this PC, with the stand-in game open");
        *feed.newest.lock().unwrap() = NEW.into();
        feed.sent.store(0, Relaxed);
        let t = Instant::now();
        app.ask(json!({ "op": "update-check" }), 30);
        let state = || app.ask(json!({ "op": "updater" }), 5).unwrap_or_default();
        let here_now = until(240, || state()["state"] == "update-downloaded");
        let (took, sent, whole) = (t.elapsed().as_secs_f32(), feed.sent.load(Relaxed), std::fs::metadata(from.join(NEW).join(format!("woke-{NEW}.pack"))).map_or(0, |m| m.len()));
        // What differs from the version before, as both lists have it, and a tenth for asking.
        let list = |v: &str| -> Value { std::fs::read(from.join(v).join("native.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default() };
        let (had, new) = (list(OLD), list(NEW));
        let had: std::collections::HashSet<&str> = had["files"].as_array().into_iter().flatten().filter_map(|f| f["sha256"].as_str()).collect();
        let other: u64 = new["files"].as_array().into_iter().flatten().filter(|f| !f["sha256"].as_str().is_some_and(|s| had.contains(s))).filter_map(|f| f["packed"].as_u64()).sum();
        check(PLAN[5].0, 0, PLAN[5].2, here_now && other > 0 && sent < other + other / 10 && sent < whole, &format!("{sent} bytes in {took:.1} s, of which {other} differ from the version before; all of it is {whole}; {}", state()));
        if !here_now { return Err("the update didn't come".into()) }
        let (had, id) = app.up().last().cloned().unwrap();
        for game in if mode() == Mode::First { vec![] } else { vec![2u8, 1] } {
            let plan = &PLAN[5 + game as usize];
            if game == 1 { drop(stand_in.replace(StandIn::open(here, 1)?)); }
            say(&format!("  {LOOKS_AGAIN} seconds with the stand-in for PoE {game} open: it must not restart"));
            let moved = until(LOOKS_AGAIN, || app.up().last().is_some_and(|u| u.1 != id) || !pc::runs(id));
            // Not only that it waits, but that it waits for the game: just after one closes it waits too.
            let sees = verdict(&data).is_some_and(|l| l.contains("is running, waiting for it to close"));
            check(plan.0, game, plan.2, !moved && had == OLD && sees, &format!("the same program after {LOOKS_AGAIN} s: {}; its log: {}", !moved, verdict(&data).unwrap_or_default()));
            if moved { return Err("it restarted by itself".into()) }
        }
        app.ask(json!({ "op": "restart-now" }), 5);
        let new = until(60, || app.up().last().is_some_and(|u| u.0 == NEW));
        check(PLAN[8].0, 0, PLAN[8].2, new && root.state().current == Some(v(NEW)), &format!("{:?}", app.up().last()));
        if !new { return Err("2.0.1 didn't open".into()) }
        kept(Updates, 11);
        if mode() != Mode::First {
        match shared(&root) { Ok((all, files)) => check(PLAN[9].0, 0, PLAN[9].2, all, &files), Err(e) => check(PLAN[9].0, 0, PLAN[9].2, false, &e) }
        say("  A minute's wait: a new version must run that long");
        let good = until(100, || root.state().trying.is_none() && entry("DisplayVersion").as_deref() == Some(NEW));
        check(PLAN[10].0, 0, PLAN[10].2, good && root.state().current == Some(v(NEW)), &format!("Windows' list says {:?}", entry("DisplayVersion")));

        // ---------- Back ----------
        stage("Going back to 2.0.0, with the feed off");
        feed.off.store(true, Relaxed);
        app.ask(json!({ "op": "rollback-start" }), 10);
        let ready = until(60, || root.state().ready.is_some_and(|r| r.back) || app.up().last().is_some_and(|u| u.0 == OLD));
        // The button on the page once it is ready.
        if ready && app.up().last().is_some_and(|u| u.0 == NEW) { app.ask(json!({ "op": "app-restart" }), 5); }
        let old = until(60, || app.up().last().is_some_and(|u| u.0 == OLD));
        check(PLAN[13].0, 0, PLAN[13].2, old && root.state().current == Some(v(OLD)) && root.state().skip == Some(v(NEW)), &format!("{:?}, skips {:?}", app.up().last(), root.state().skip.map(|s| s.to_string())));
        if !old { return Err("it didn't go back".into()) }
        feed.off.store(false, Relaxed);
        let said = app.ask(json!({ "op": "update-check" }), 30).unwrap_or_default();
        let id = app.up().last().unwrap().1;
        let came = until(10, || root.state().ready.is_some() || app.up().last().is_some_and(|u| u.1 != id));
        check(PLAN[14].0, 0, PLAN[14].2, said["skipped"] == NEW && !came, &said.to_string());
        kept(Previous, 15);
        }
        drop(stand_in);

        // ---------- Start with Windows ----------
        if mode() != Mode::First {
        stage("Start with Windows");
        let set = |on: bool| app.ask(json!({ "op": "setup-prefs-set", "args": { "openAtLogin": on } }), 10);
        set(true);
        let on = until(10, || run_entry().is_some());
        let command = run_entry().unwrap_or_default();
        let starter = root.0.join(who.starter());
        check(PLAN[17].0, 0, PLAN[17].2, on && command.trim_matches('"').eq_ignore_ascii_case(&starter.to_string_lossy()) && win::place::starts_with_windows(&who, &root.0), &command);
        if on {
            // What Windows does with it at the next sign-in: this PC isn't signed out for a test.
            let times = app.up().len();
            let closed = win::stop(&who.id).is_some();
            let _ = Command::new(command.trim_matches('"')).current_dir(r"C:\").spawn();
            let opened = until(60, || app.up().len() > times);
            check(PLAN[18].0, 0, PLAN[18].2, closed && opened, &format!("closed {closed}, then {:?}. Signing out and in again wasn't done", app.up().last()));
            if !opened { return Err("it didn't open again".into()) }
        }
        set(false);
        let off = until(10, || run_entry().is_none());
        check(PLAN[19].0, 0, PLAN[19].2, on && off, "");

        // ---------- A link out of its folders ----------
        stage("A link out of the test build's folders");
        let current = root.state().current.ok_or("no version is in use")?;
        let closed = win::stop(&who.id).is_some();
        for (game, folder) in [(1u8, "Path of Exile"), (2, "Path of Exile 2")] {
            let plan = &PLAN[23 + game as usize];
            let to = report::dir().join(format!("elsewhere-{game}"));
            let link = folders.documents.join("My Games").join(folder).join("led");
            let _ = std::fs::create_dir_all(&to);
            // Needs no rights, unlike a link of the other kind.
            let made = Command::new("cmd.exe").args(["/c", "mklink", "/J"]).arg(&link).arg(&to).stdout(Stdio::null()).stderr(Stdio::null()).status().is_ok_and(|s| s.success()) && std::fs::symlink_metadata(&link).is_ok_and(|m| m.file_type().is_symlink());
            if !made || !closed { let _ = std::fs::remove_dir(&link); not_run(plan.0, game, plan.2, if closed { "no such link could be made here" } else { "the app didn't close" }); continue }
            let mut c = Command::new(root.version(current).join("woke-app.exe")).arg("--try-folders").stderr(Stdio::null()).spawn().map_err(|e| e.to_string())?;
            let ended = until(60, || c.try_wait().is_ok_and(|e| e.is_some()));
            if !ended { let _ = c.kill(); }
            let got = code(c.wait());
            let empty = std::fs::read_dir(&to).is_ok_and(|mut d| d.next().is_none());
            // The link alone, never what it leads to.
            let _ = std::fs::remove_dir(&link);
            check(plan.0, game, plan.2, got == Some(woke_made_up::STOPPED) && empty, &format!("it ended with {got:?}, the other folder is empty: {empty}"));
        }
        let times = app.up().len();
        let _ = Command::new(&starter).spawn();
        if !until(60, || app.up().len() > times) { say("It didn't open again after that") }
        }
        let runs = app.up().last().is_some_and(|u| pc::runs(u.1));

        // ---------- Out ----------
        stage("Removing it while it runs");
        pc::keep_logs();
        let links = win::place::links(&who);
        let un = Command::new(root.0.join("Uninstall.exe")).arg("/S").spawn().is_ok();
        let gone = until(60, || !root.0.exists());
        let entries = entry("DisplayName").is_none() && run_entry().is_none();
        let clean = links.iter().all(|l| !l.exists());
        check(PLAN[20].0, 0, PLAN[20].2, runs && un && gone && entries && clean, &format!("it ran {runs}, folder gone {gone}, entries gone {entries}, shortcuts gone {clean}"));
        for (game, to) in LEVELS { let is = level(&data, game); check(Installer, game, &format!("the player's PoE {game} settings stay when it is removed"), is == Some(to), &format!("{is:?}")) }
        Ok(())
    }

    /// Files with the same bytes in both versions are one file on the disk; the program, which changed, isn't.
    fn shared(root: &Root) -> Result<(bool, String), String> {
        let (a, b) = (root.version(v(OLD)), root.version(v(NEW)));
        let (old, new) = (Manifest::at(&a)?, Manifest::at(&b)?);
        let (mut both, mut one, mut size) = (0, vec![], 0);
        for f in &new.files {
            // Programs are always copies: Windows doesn't let go of any name of one that runs.
            if f.size == 0 || f.path.ends_with(".exe") || f.path.ends_with(".dll") || !old.files.iter().any(|o| o.sha256 == f.sha256) { continue }
            if pc::names_of(&b.join(&f.path))? >= 2 { both += 1; size += f.size } else { one.push(f.path.clone()) }
        }
        let own = pc::names_of(&b.join(&new.exe))?;
        Ok((both > 0 && one.is_empty() && own == 1, format!("{both} files shared, {:.1} MB; {} copied {:?}; {} has {own} name", size as f64 / 1e6, one.len(), one.iter().take(5).collect::<Vec<_>>(), new.exe)))
    }
}
