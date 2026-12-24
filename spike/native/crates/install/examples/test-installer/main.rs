//! The installer, updates, going back a version and starting with Windows, tried on
//! this PC by itself: `test-installer.exe`, in the folder tools it came with
//! (packaging/one.sh makes it). First the stand-in app's round (`small`, by
//! `try-all`), then the real app's (`real`), both as the locked test build only
//! (crates/made-up). Everything it adds is taken away again, also when it is stopped:
//! a second copy of it waits for that.
//!
//! `test-installer.exe --clean` takes away what a run left that Windows itself cut off.
//!
//! The results are in `out/test/<when>`, in the form of spike/native/tools/test.
#[cfg(not(windows))]
fn main() { eprintln!("Only on Windows") }
#[cfg(windows)]
mod feed;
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
    const OLD: &str = "1.0.10";
    const NEW: &str = "1.0.11";
    /// Longer than the updater waits before it looks again whether it may restart.
    const LOOKS_AGAIN: u64 = 75;

    /// What a whole run checks with the real app. One of these that never came is "not run".
    pub const PLAN: [(Part, u8, &str); 24] = [
        (Installer, 0, "the build is the locked test build"),
        (Installer, 0, "setup installs 1.0.10 and opens it"),
        (Installer, 0, "every folder it uses is the test build's own"),
        (Installer, 1, "it finds the stand-in for PoE 1"),
        (Installer, 2, "it finds the stand-in for PoE 2"),
        (Updates, 0, "1.0.11 is fetched from the feed on this PC, only what changed"),
        (Updates, 1, "no restart while the stand-in for PoE 1 runs"),
        (Updates, 2, "no restart while the stand-in for PoE 2 runs"),
        (Updates, 0, "Restart now opens 1.0.11"),
        (Updates, 0, "files that didn't change are shared by both versions"),
        (Updates, 0, "after a minute it counts as good"),
        (Updates, 1, "the PoE 1 setting that was changed is still there"),
        (Updates, 2, "the PoE 2 setting that was changed is still there"),
        (Previous, 0, "back on 1.0.10 without a connection"),
        (Previous, 0, "1.0.11 doesn't come back by itself"),
        (Previous, 1, "the PoE 1 setting that was changed is still there"),
        (Previous, 2, "the PoE 2 setting that was changed is still there"),
        (Startup, 0, "on: the entry is in Windows' start-up list"),
        (Startup, 0, "what the entry starts opens the app"),
        (Startup, 0, "off: the entry is gone"),
        (Installer, 0, "removed while it runs: no folder, shortcut or entry left"),
        (Installer, 0, "every step with the stand-in app was done"),
        (Installer, 0, "nothing of the test is left on this PC"),
        (Installer, 0, "nothing else changed: settings, sign-in, today's app, both games' filters"),
    ];
    const LOCKED: usize = 0;

    fn v(s: &str) -> Version { Version::read(s).unwrap() }
    fn code(s: std::io::Result<std::process::ExitStatus>) -> Option<i32> { s.ok().and_then(|s| s.code()) }

    pub fn main() {
        // Said in our own words instead of a box nobody may be there to close.
        // SAFETY: the first line of `main`: there is no other thread yet.
        unsafe { std::env::set_var("WOKE_NO_BOX", "1") }
        let args: Vec<String> = std::env::args().skip(1).collect();
        let arg = |n: usize| args.get(n).map(String::as_str).unwrap_or("");
        match arg(0) {
            "--stand-in" => return pc::stand_in(arg(1)),
            "--cleaner" => return pc::cleaner(arg(1).parse().unwrap_or(0), Path::new(arg(2))),
            "--clean" => {
                if !woke_made_up::TEST { return println!("This isn't the test program for the test build.") }
                if let Some(why) = pc::busy(false) { return println!("Nothing was removed: {why}") }
                let left = pc::clean();
                return if left.is_empty() { println!("Nothing of the test app is left on this PC.") } else { println!("Still there:\n{}", left.join("\n")) };
            }
            "" => {}
            other => return println!("What is {other}? Start it without anything after its name."),
        }
        let here = std::env::current_exe().unwrap().parent().unwrap().to_path_buf();
        // ---------- May it run at all? ----------
        let refuse = |why: &str| -> ! { println!("REFUSED: {why}\nNothing was installed or changed."); std::process::exit(2) };
        if !woke_made_up::TEST { refuse("this test program wasn't built for the locked test build.") }
        if let Some(why) = pc::busy(true) { refuse(&why) }
        let left = pc::left();
        if !left.is_empty() { refuse(&format!("something of an earlier try is still here:\n  {}\n`test-installer.exe --clean` takes it away.", left.join("\n  "))) }
        woke_made_up::no_links();
        if let Err(e) = std::net::TcpListener::bind("127.0.0.1:8765") { refuse(&format!("the feed's place on this PC (port 8765) is in use: {e}")) }
        report::begin(&here);
        println!("Looking whether these are the locked test builds");
        if let Err(e) = locked(&here) {
            check(PLAN[LOCKED].0, 0, PLAN[LOCKED].2, false, &e);
            report::end(Some(&format!("REFUSED before anything was installed: {e}")));
            std::process::exit(2)
        }
        check(PLAN[LOCKED].0, 0, PLAN[LOCKED].2, true, woke_made_up::MARK);

        // From here on something may be left: the second copy sees to it when this one ends early.
        if let Err(e) = pc::keep_together(&report::dir()) { report::end(Some(&format!("REFUSED before anything was installed: {e}"))); std::process::exit(2) }
        pc::watch();
        let before = before_after(&here, "before");
        if let Some(why) = before.as_ref().ok().and_then(|t| t.lines().find(|l| l.starts_with("STOP"))) { pc::over(Some(why)) }

        small(&here);
        real(&here);
        stage("Taking everything away again");
        pc::keep_logs();
        let left = pc::clean();
        check(Installer, 0, PLAN[22].2, left.is_empty(), &left.join(", "));
        same(&here, &before);
        pc::over(None)
    }

    // ---------- The lock ----------

    fn find(all: &[u8], some: &[u8]) -> bool { !some.is_empty() && all.len() >= some.len() && (0..=all.len() - some.len()).any(|i| all[i] == some[0] && all[i..].starts_with(some)) }
    /// Every setup carries the pack that is looked at, whole; each program in the pack has the mark, and so
    /// has the starter that does setup's work; and all of it is for the test app's own id, folders and feed.
    fn locked(here: &Path) -> Result<(), String> {
        let at = report::dir().join("unpacked");
        let done = (|| { for (folder, versions) in [("small", &SMALL[..]), ("real", &[OLD, NEW][..])] {
            for version in versions {
                let dir = here.join(folder).join(version);
                let read = |f: &str| std::fs::read(dir.join(f)).map_err(|e| format!("{}: {e}", dir.join(f).display()));
                let (list, m) = (read("native.json")?, Manifest::at(&dir)?);
                if m.version != v(version) { return Err(format!("{} says it is {}", dir.display(), m.version)) }
                let setup = read(&format!("Woke-Native-Test-{version}-setup.exe"))?;
                let into = at.join(version);
                // Checks the bytes of every file against the list.
                unpack(&m, &into, &[], &mut OnDisk(dir.join(&m.pack.name)), &Watch { stop: None, told: None }).map_err(|e| format!("{version}: {e}"))?;
                let starter = std::fs::read(into.join("woke-start.exe")).map_err(|e| format!("{version}: its starter: {e}"))?;
                for (what, bytes) in [(m.exe.as_str(), &std::fs::read(into.join(&m.exe)).map_err(|e| e.to_string())?), ("woke-start.exe", &starter)] {
                    if !find(bytes, woke_made_up::MARK.as_bytes()) { return Err(format!("{version}: {what} isn't the locked test build")) }
                }
                let who = std::fs::read(here.join("test.json")).map_err(|e| format!("test.json: {e}"))?;
                // Refuses any app but the test one, and any feed but one on this PC.
                Identity::read(&who)?;
                let folder: Vec<u8> = format!(r"\Programs\{}", woke_made_up::NAME).encode_utf16().flat_map(u16::to_le_bytes).collect();
                for (what, bytes) in [("list", &list), ("files", &read(&m.pack.name)?), ("starter", &starter), ("description", &who), ("folder", &folder)] {
                    if !find(&setup, bytes) { return Err(format!("the setup of {version} has another {what} than the one that was looked at")) }
                }
            }
        } Ok(()) })();
        let _ = std::fs::remove_dir_all(&at);
        done
    }

    // ---------- Before and after ----------

    /// `check.ps1`: every file and entry that must stay as it is. Err: it couldn't run.
    fn before_after(here: &Path, when: &str) -> Result<String, String> {
        stage(&format!("Writing down what is on this PC {when} the test: settings, sign-in, today's app, both games"));
        let logs = report::dir().join("logs");
        std::fs::copy(here.join("check.ps1"), logs.join("check.ps1")).map_err(|e| format!("check.ps1: {e}"))?;
        let out = Command::new("powershell.exe").args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-File"]).arg(logs.join("check.ps1")).arg(when).stdin(Stdio::null()).output().map_err(|e| format!("PowerShell didn't start: {e}"))?;
        let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
        let _ = std::fs::write(logs.join(format!("check-{when}.log")), &text);
        if out.status.success() && logs.join(format!("{when}.txt")).is_file() { Ok(text) } else { Err(format!("check.ps1 {when} didn't end well, see logs/check-{when}.log")) }
    }
    fn same(here: &Path, before: &Result<String, String>) {
        let name = PLAN[23].2;
        let after = before_after(here, "after");
        match (before, &after) {
            (Err(e), _) | (_, Err(e)) => not_run(Installer, 0, name, e),
            (Ok(b), Ok(a)) => {
                let lines = a.lines().filter(|l| l.contains(" lines in ")).collect::<String>();
                if a.contains("CHANGED:") { check(Installer, 0, name, false, "see logs/check-after.log") }
                else if a.contains("SAME: nothing outside the test app changed") && !b.contains("NOT DONE") { check(Installer, 0, name, true, &lines) }
                else { not_run(Installer, 0, name, "some files were in use, so they couldn't be compared; the others are the same. See logs/check-after.log") }
            }
        }
    }

    // ---------- The stand-in app's round ----------

    fn small(here: &Path) {
        stage("The updater's own tests");
        let run = |name: &str, args: &[&str], line: &mut dyn FnMut(&str)| -> Option<i32> {
            use std::io::{BufRead, Write};
            let mut log = std::fs::File::create(report::dir().join("logs").join(format!("{name}.log"))).ok()?;
            let err = log.try_clone().ok()?;
            let dir = here.join("small");
            let mut c = Command::new(dir.join(format!("{name}.exe"))).args(args).current_dir(&dir).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(err).spawn().map_err(|e| say(&format!("{name}: {e}"))).ok()?;
            for l in std::io::BufReader::new(c.stdout.take()?).split(b'\n').map_while(Result::ok) {
                let l = String::from_utf8_lossy(&l).trim_end().to_string();
                let _ = writeln!(log, "{l}");
                line(&l);
            }
            code(c.wait())
        };
        let mut last = String::new();
        let ended = run("updates-test", &[], &mut |l| if l.starts_with("test result:") { last = l.into() });
        let name = "the updater's own tests";
        if last.is_empty() { not_run(Updates, 0, name, "they gave no result, see logs/updates-test.log") } else { check(Updates, 0, name, ended == Some(0) && last.contains(" 0 failed"), &last) }

        stage("Every step with the small stand-in app (about 5 minutes)");
        let (mut part, mut done) = (Installer, 0);
        let ended = run("try-all", &["."], &mut |l| {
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
    }

    // ---------- The real app's round ----------

    /// Each step ends the round when the next one makes no sense without it; what
    /// is left of the plan is "not run" then.
    fn real(here: &Path) { if let Err(e) = steps(here) { say(&format!("The rest with the real app can't be tried: {e}")) } }

    /// The setting this test changes, one for each game.
    const LEVELS: [(u8, u64); 2] = [(1, 71), (2, 79)];
    fn level(data: &Path, game: u8) -> Option<u64> {
        let all: Value = serde_json::from_slice(&std::fs::read(data.join("apt-data/config.json")).ok()?).ok()?;
        let w = all["widgets"].as_array()?.iter().find(|w| w["wmType"] == "woke-loot-filter")?;
        let own = if game == 2 { "poe2" } else { "poe1" };
        (if w["fieldsGame"].as_str().unwrap_or("poe1") == own { w } else { &w["byGame"][own] })["fallbackAreaLevel"].as_u64()
    }

    fn steps(here: &Path) -> Got {
        let from = here.join("real");
        let who = Identity::read(&std::fs::read(here.join("test.json")).map_err(|e| e.to_string())?)?;
        let folders = woke_made_up::pc().unwrap();
        let (root, data) = (Root(folders.program.clone()), folders.data.clone());
        let app = App::new(&data);
        let feed: Arc<Server> = serve(from.clone());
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
        let ended = until(180, || setup.try_wait().is_ok_and(|e| e.is_some()));
        let good = ended && code(setup.wait()) == Some(0);
        if !ended { let _ = setup.kill(); }
        let took = t.elapsed();
        let up = until(60, || app.up().last().is_some_and(|u| u.0 == OLD));
        let in_place = root.state().current == Some(v(OLD)) && root.is_whole(v(OLD)) && entry("DisplayVersion").as_deref() == Some(OLD) && win::place::links(&who).iter().all(|l| win::place::leads_to(l).is_some());
        check(PLAN[1].0, 0, PLAN[1].2, good && up && in_place, &format!("setup {:.0} s, open after {:.0} s; ended well {good}, opened {up}, folder, shortcuts and list entry {in_place}", took.as_secs_f32(), t.elapsed().as_secs_f32()));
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
            check(plan.0, game, plan.2, found, "");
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
        check(PLAN[5].0, 0, PLAN[5].2, here_now && sent < whole / 2, &format!("{sent} of {whole} bytes in {took:.1} s; {}", state()));
        if !here_now { return Err("the update didn't come".into()) }
        let (had, id) = app.up().last().cloned().unwrap();
        for game in [2u8, 1] {
            let plan = &PLAN[5 + game as usize];
            if game == 1 { drop(stand_in.replace(StandIn::open(here, 1)?)); }
            say(&format!("  {LOOKS_AGAIN} seconds with the stand-in for PoE {game} open: it must not restart"));
            let moved = until(LOOKS_AGAIN, || app.up().last().is_some_and(|u| u.1 != id) || !pc::runs(id));
            check(plan.0, game, plan.2, !moved && had == OLD, &format!("the same program after {LOOKS_AGAIN} s: {}; {}", !moved, state()));
            if moved { return Err("it restarted by itself".into()) }
        }
        app.ask(json!({ "op": "restart-now" }), 5);
        let new = until(60, || app.up().last().is_some_and(|u| u.0 == NEW));
        check(PLAN[8].0, 0, PLAN[8].2, new && root.state().current == Some(v(NEW)), &format!("{:?}", app.up().last()));
        if !new { return Err("1.0.11 didn't open".into()) }
        match shared(&root) { Ok((all, files)) => check(PLAN[9].0, 0, PLAN[9].2, all, &files), Err(e) => check(PLAN[9].0, 0, PLAN[9].2, false, &e) }
        say("  A minute's wait: a new version must run that long");
        let good = until(100, || root.state().trying.is_none() && entry("DisplayVersion").as_deref() == Some(NEW));
        check(PLAN[10].0, 0, PLAN[10].2, good && root.state().current == Some(v(NEW)), &format!("Windows' list says {:?}", entry("DisplayVersion")));
        kept(Updates, 11);

        // ---------- Back ----------
        stage("Going back to 1.0.10, with the feed off");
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
        drop(stand_in);

        // ---------- Start with Windows ----------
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

        // ---------- Out ----------
        stage("Removing it while it runs");
        pc::keep_logs();
        let links = win::place::links(&who);
        let un = Command::new(root.0.join("Uninstall.exe")).arg("/S").status().is_ok();
        let gone = until(60, || !root.0.exists());
        let entries = entry("DisplayName").is_none() && run_entry().is_none();
        let clean = links.iter().all(|l| !l.exists());
        check(PLAN[20].0, 0, PLAN[20].2, un && gone && entries && clean, &format!("folder gone {gone}, entries gone {entries}, shortcuts gone {clean}"));
        for (game, to) in LEVELS { let is = level(&data, game); check(Installer, game, &format!("the player's PoE {game} settings stay when it is removed"), is == Some(to), &format!("{is:?}")) }
        Ok(())
    }

    /// Files with the same bytes in both versions are one file on the disk; the program, which changed, isn't.
    fn shared(root: &Root) -> Result<(bool, String), String> {
        let (a, b) = (root.version(v(OLD)), root.version(v(NEW)));
        let (old, new) = (Manifest::at(&a)?, Manifest::at(&b)?);
        let (mut both, mut one) = (0, vec![]);
        for f in &new.files {
            if f.size == 0 || !old.files.iter().any(|o| o.sha256 == f.sha256) { continue }
            if pc::names_of(&b.join(&f.path))? >= 2 { both += 1 } else { one.push(f.path.clone()) }
        }
        let own = pc::names_of(&b.join(&new.exe))?;
        Ok((both > 0 && one.is_empty() && own == 1, format!("{both} files shared, {} not; {} has {own} name", one.len(), new.exe)))
    }
}
