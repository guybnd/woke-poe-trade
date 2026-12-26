//! Moving over from today's app and back, with a made-up one (examples/fake-today.rs) that has
//! names, folders and entries of its own (packaging/move.json). First with the small stand-in for
//! this app, which can crash and hang, then with the real one.
use crate::feed::Server;
use crate::it::{LEVELS, Mode, level, mode};
use crate::pc::{self, App, until};
use crate::report::{self, Got, Part::{self, Moving}, check, not_run, say, shot, stage};
use serde_json::json;
use sha2::Digest;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::Ordering::Relaxed;
use std::time::Duration;
use windows::Win32::System::Registry::*;
use windows::core::{HSTRING, PWSTR};
use woke_install::before::Beside;
use woke_install::identity::Identity;
use woke_install::win;

/// The stand-in for this app twice, and the real one.
pub const VERSIONS: [&str; 3] = ["2.0.0", "2.0.1", "2.0.2"];
pub const TODAY: &str = "move/fake-today.exe";
const LIST: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall";
const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const ONCE: &str = r"Software\Microsoft\Windows\CurrentVersion\RunOnce";

const STOPPED: &str = "stopped after it was downloaded: today's app stays as it was and opens again";
const SILENT: &str = "no answer whether it may come: today's app stays as it was and opens again";
const HELD: &str = "another program holds a file: today's app is put back whole and opens again";
const COMES: &str = "the update takes the place of today's app and opens, with nothing to click";
const DATA: &str = "today's data is byte for byte as it was";
const ENTRY: &str = "one entry in the list of apps, with the new version";
const START: &str = "start with Windows is as it was, and what it starts opens the new app";
const CLICK: &str = "back by a click: today's app byte for byte, its entries as they were, and it opens";
const NOTE: &str = "back: of today's data only woke-rollback.json was written, and the box says how to undo it";
const STAYS: &str = "after going back neither that version nor a later one comes by itself";
const UNDONE: &str = "after Undo it comes again";
const CRASH: &str = "it crashes at each start: back by itself, today's app whole";
const ASKS: &str = "it hangs: it asks, and without an answer it goes back by itself, today's app whole";
const SETUP: &str = "the kept copy is damaged: back by today's own setup, which looks for programs with PowerShell";
const NOTED: &str = "setup is cut off halfway: the repair is noted for the next sign-in";
const MENDED: &str = "what Windows would start then puts today's app back whole, and the note is gone";
const REAL: &str = "the real app takes the place of today's and opens";
const CAME: &str = "the settings came along";
const REAL_BACK: &str = "the real app goes back by the call its Settings row makes";
const REAL_STAYS: &str = "the real app doesn't come again by itself after that";
pub const PLAN: [(Part, u8, &str); 21] = [
    (Moving, 0, STOPPED), (Moving, 0, SILENT), (Moving, 0, HELD), (Moving, 0, COMES), (Moving, 0, DATA), (Moving, 0, ENTRY), (Moving, 0, START), (Moving, 0, CLICK), (Moving, 0, NOTE), (Moving, 0, STAYS),
    (Moving, 0, UNDONE), (Moving, 0, CRASH), (Moving, 0, ASKS), (Moving, 0, SETUP), (Moving, 0, NOTED), (Moving, 0, MENDED), (Moving, 0, REAL), (Moving, 1, CAME), (Moving, 2, CAME), (Moving, 0, REAL_BACK), (Moving, 0, REAL_STAYS),
];

/// What a release rests on (`--first`): the real app comes with both games' settings, goes back by a click, and stays away.
pub fn in_first(name: &str) -> bool { [REAL, CAME, REAL_BACK, REAL_STAYS].contains(&name) }

// ---------- What is there ----------

/// Every file below a folder, with its bytes' sum. One that can't be read is never the same as another.
fn files(top: &Path, but: &[&str]) -> Vec<String> {
    fn walk(at: &Path, top: &Path, but: &[&str], all: &mut Vec<String>) {
        let Ok(dir) = std::fs::read_dir(at) else { return all.push(format!("{} can't be read {:?}", at.display(), std::time::Instant::now())) };
        for e in dir {
            let Ok(e) = e else { all.push(format!("something in {} can't be read {:?}", at.display(), std::time::Instant::now())); continue };
            let p = e.path();
            if p.is_dir() { walk(&p, top, but, all); continue }
            let name = p.strip_prefix(top).unwrap().display().to_string();
            if but.iter().any(|b| name.ends_with(b)) { continue }
            all.push(match std::fs::read(&p) { Ok(b) => format!("{name} {:x?}", &sha2::Sha256::digest(b)[..]), Err(e) => format!("{name} {e} {:?}", std::time::Instant::now()) });
        }
    }
    let mut all = vec![];
    walk(top, top, but, &mut all);
    all.sort();
    all
}
fn names(key: &str) -> Vec<String> {
    let mut all = vec![];
    // SAFETY: the buffer is as long as it says; the key is closed again.
    unsafe {
        let mut h = HKEY::default();
        if RegOpenKeyExW(HKEY_CURRENT_USER, &HSTRING::from(key), None, KEY_READ, &mut h).is_err() { return all }
        for i in 0.. {
            let (mut b, mut n) = ([0u16; 256], 256);
            if RegEnumKeyExW(h, i, Some(PWSTR(b.as_mut_ptr())), &mut n, None, None, None, None).is_err() { break }
            all.push(String::from_utf16_lossy(&b[..n as usize]));
        }
        let _ = RegCloseKey(h);
    }
    all
}
fn values(key: &str) -> Vec<String> {
    let mut all = vec![];
    // SAFETY: both buffers are as long as they say; the key is closed again.
    unsafe {
        let mut h = HKEY::default();
        if RegOpenKeyExW(HKEY_CURRENT_USER, &HSTRING::from(key), None, KEY_READ, &mut h).is_err() { return all }
        for i in 0.. {
            let (mut b, mut n, mut kind, mut d, mut m) = ([0u16; 256], 256, 0u32, vec![0u8; 8192], 8192);
            if RegEnumValueW(h, i, Some(PWSTR(b.as_mut_ptr())), &mut n, None, Some(&mut kind), Some(d.as_mut_ptr()), Some(&mut m)).is_err() { break }
            let text = if kind == REG_SZ.0 { String::from_utf16_lossy(&d[..m as usize].chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect::<Vec<_>>()).trim_end_matches('\0').to_string() } else { format!("{:?}", &d[..m as usize]) };
            all.push(format!("{key}, {} = {text}", String::from_utf16_lossy(&b[..n as usize])));
        }
        let _ = RegCloseKey(h);
    }
    all.sort();
    all
}

struct Pc<'a> { here: &'a Path, feed: &'a Server, who: Identity, root: PathBuf, data: PathBuf, beside: Beside }
/// The PC as it was with today's app.
struct Was { files: Vec<String>, data: Vec<String>, entries: Vec<String> }

impl Pc<'_> {
    fn pc(&self) -> &'static woke_made_up::Pc { woke_made_up::pc().unwrap() }
    fn todays_data(&self) -> PathBuf { self.pc().roaming.join("woke-poe-trade") }
    fn skip(&self) -> PathBuf { self.todays_data().join("apt-data").join("woke-rollback.json") }
    fn entries(&self) -> Vec<String> {
        let id = &self.who.id;
        let mut all = values(&format!(r"{LIST}\{}", woke_made_up::TODAY));
        for key in [format!(r"Software\{}", woke_made_up::TODAY), format!(r"Software\{}\WokeBefore", woke_made_up::TODAY)] { all.extend(values(&key)) }
        for key in [RUN, ONCE] { all.extend(win::place::text(HKEY_CURRENT_USER, key, id).map(|v| format!("{key}, {id} = {v}"))) }
        for l in win::place::links(&self.who) { all.push(format!("{} leads to {:?}", l.display(), win::place::leads_to(&l))) }
        all
    }
    fn was(&self) -> Was { Was { files: files(&self.root, &[]), data: files(&self.todays_data(), &["woke-rollback.json"]), entries: self.entries() } }
    /// What isn't as it was. Nothing: all of it is.
    fn other(&self, was: &Was) -> Vec<String> {
        let now = self.was();
        let mut all = vec![];
        for (a, b) in [(&was.files, &now.files), (&was.data, &now.data), (&was.entries, &now.entries)] {
            all.extend(a.iter().filter(|x| !b.contains(x)).map(|x| format!("gone or other: {x}")));
            all.extend(b.iter().filter(|x| !a.contains(x)).map(|x| format!("new: {x}")));
        }
        for d in self.pc().beside.iter().chain(&self.pc().moving) { if d.exists() { all.push(format!("left: {}", d.display())) } }
        all
    }
    /// Files may still be on their way for a moment.
    fn as_it_was(&self, was: &Was, secs: u64) -> (bool, String) {
        let mut other = vec![];
        let good = until(secs, || { other = self.other(was); other.is_empty() });
        (good, other.into_iter().take(6).collect::<Vec<_>>().join("; "))
    }

    fn today_said(&self) -> String { std::fs::read_to_string(self.pc().root.join("today-said.txt")).unwrap_or_default() }
    fn today_ups(&self) -> usize { self.today_said().lines().filter(|l| l.starts_with("up ")).count() }
    fn today_do(&self, what: &str) {
        // Whole at once: it is read the moment it is there.
        let half = self.pc().root.join("today-do.half");
        let _ = std::fs::write(&half, what).and_then(|_| std::fs::rename(&half, self.pc().root.join("today-do.txt")));
    }
    fn said(&self) -> String { std::fs::read_to_string(self.data.join("said.txt")).unwrap_or_default() }
    fn ups(&self, v: &str) -> usize { self.said().lines().filter(|l| l.starts_with(&format!("{v} up "))).count() }
    /// What the stand-in for this app does at its next starts.
    fn plan(&self, what: &str) { let _ = std::fs::create_dir_all(&self.data).and_then(|_| std::fs::write(self.data.join("do.txt"), what)); }
    fn gives(&self, v: &str, share: u32) { *self.feed.moves.lock().unwrap() = (v.into(), share); }
    fn native_in(&self) -> bool { self.root.join("state.json").exists() && !self.root.join("resources").exists() && !self.beside.moving.exists() }
    fn todays_in(&self) -> bool { self.beside.has_todays(&self.who) && !self.beside.moving.exists() }

    /// A clean PC with today's app on it, running.
    fn fresh(&self, slow: Option<u32>) -> Result<Was, String> {
        self.feed.off.store(false, Relaxed);
        let left = pc::clean();
        if !left.is_empty() { return Err(format!("this can't be removed: {}", left.join(", "))) }
        let _ = std::fs::create_dir_all(report::dir().join("temp"));
        let mut c = Command::new(self.here.join(TODAY));
        c.args(["--install", "--first"]).env_remove("WOKE_SLOW");
        // How long a start may take before it asks: only for the one that hangs.
        if let Some(s) = slow { c.env("WOKE_SLOW", s.to_string()); }
        pc::wait_if_over();
        let ended = c.status().map_err(|e| format!("the made-up today's app didn't start: {e}"))?;
        if !ended.success() || !until(30, || self.today_ups() == 1) { return Err(format!("the made-up today's app didn't open ({ended})")) }
        Ok(self.was())
    }
    /// Today's app finds the update and has it.
    fn found(&self) -> Result<(), String> {
        let n = self.today_said().matches("checked: ").count();
        self.today_do("check");
        if !until(60, || self.today_said().matches("checked: ").count() > n) { return Err("today's app didn't look".into()) }
        match self.today_said().lines().rev().find(|l| l.starts_with("checked: ")) { Some(l) if l.contains("Ok(") => Ok(()), l => Err(format!("today's app: {l:?}")) }
    }
    /// Waits for a box, keeps a picture of it, and presses one of its buttons. Its words.
    fn answer(&self, words: &str, button: Option<&str>, picture: &str, secs: u64) -> Option<String> {
        let mut got = None;
        until(secs, || { got = pc::box_with(words); got.is_some() });
        let (h, text) = got?;
        std::thread::sleep(Duration::from_millis(500));
        match pc::picture_of(h, picture) { Ok(f) => shot(Moving, 0, &f, &format!("the box: {}", text.replace(['\r', '\n'], " "))), Err(e) => not_run(Moving, 0, &format!("picture of the box, {picture}"), &e) }
        if let Some(b) = button { if !pc::press(h, b) { say(&format!("the box has no button {b}")) } until(10, || pc::box_with(words).is_none()); }
        Some(text)
    }
    /// Today's app has it and installs it by itself; the new one does `plan`.
    fn over(&self, v: &str, plan: &str) -> Got {
        self.gives(v, 100);
        self.plan(plan);
        self.found()?;
        self.today_do("by-itself");
        if until(120, || self.native_in()) { Ok(()) } else { Err(format!("{v} didn't take its place")) }
    }
    /// Setup may not go on: its box, and then all is as before.
    fn refused(&self, name: &str, was: &Was, words: &str, picture: &str, held: Option<std::fs::File>) {
        let ups = self.today_ups();
        self.today_do("restart-now");
        let text = self.answer(words, Some("OK"), picture, 120);
        // It said so while the file was held. Only now can the file be compared too.
        drop(held);
        let opened = until(40, || self.today_ups() > ups);
        let (same, other) = self.as_it_was(was, 10);
        check(Moving, 0, name, text.is_some() && opened && same, &format!("said {text:?}, opened {opened} {other}"));
    }
    fn back_box(&self, picture: &str, secs: u64) -> (bool, String) {
        let over = self.who.over.as_ref().expect("the made-up today's app");
        let t = self.answer(&format!("back on {}", over.newest), Some("OK"), picture, secs).unwrap_or_default();
        (t.contains(&format!("Undo beside \"Skipping {}\"", over.skip)), t.replace(['\r', '\n'], " "))
    }
}

pub fn all(here: &Path, feed: &Server) {
    let who = match std::fs::read(here.join("move/move.json")).map_err(|e| e.to_string()).and_then(|b| Identity::read(&b)) { Ok(w) => w, Err(e) => return say(&format!("Moving over can't be tried: {e}")) };
    let own = woke_made_up::pc().unwrap();
    let p = Pc { here, feed, root: own.program.clone(), data: own.data.clone(), beside: Beside::of(&who, own.data.parent().unwrap()), who };
    // Each stands on its own: one that can't go on doesn't stop the others.
    for (what, step, first) in [("Moving over: when it may not", refusals as fn(&Pc) -> Got, false), ("Moving over, and back by a click", there_and_back, false), ("Moving over to one that crashes", crashes, false), ("Moving over to one that hangs", hangs, false), ("Back when the kept copy is damaged", by_setup, false), ("Moving over, cut off halfway", cut_off, false), ("Moving over to the real app, and back", real, true)] {
        if match mode() { Mode::First => !first, Mode::Rest => first, _ => false } { continue }
        stage(what);
        if let Err(e) = step(&p) { say(&format!("The rest of this can't be tried: {e}")) }
        pc::keep_logs();
        let _ = std::fs::write(report::dir().join("logs").join(format!("moving-{}.txt", what.to_lowercase().replace([' ', ',', ':'], "-"))), format!("{}\n\n{}", p.today_said(), p.said()));
    }
}

fn refusals(p: &Pc) -> Got {
    let was = p.fresh(None)?;
    p.gives(VERSIONS[0], 100);
    p.plan("wait");
    p.found()?;
    p.gives(VERSIONS[0], 0);
    p.refused(STOPPED, &was, "being given out", "setup-stopped", None);
    p.gives(VERSIONS[0], 100);
    p.found()?;
    p.feed.off.store(true, Relaxed);
    p.refused(SILENT, &was, "Couldn't ask", "setup-no-answer", None);
    p.feed.off.store(false, Relaxed);
    p.found()?;
    let held = hold(&p.root.join("vulkan-1.dll"))?;
    p.refused(HELD, &was, "Something still uses", "setup-held", Some(held));
    Ok(())
}
/// As antivirus does while it looks at a file: nobody else may move it.
fn hold(at: &Path) -> Result<std::fs::File, String> {
    use std::os::windows::fs::OpenOptionsExt;
    std::fs::File::options().read(true).share_mode(0).open(at).map_err(|e| format!("{}: {e}", at.display()))
}

fn there_and_back(p: &Pc) -> Got {
    let was = p.fresh(None)?;
    let runs = |e: &[String]| e.iter().find(|l| l.starts_with(RUN)).cloned();
    p.over(VERSIONS[0], "wait\nwait\ntoday")?;
    let up = until(60, || p.ups(VERSIONS[0]) == 1);
    check(Moving, 0, COMES, up, &p.said());
    if !up { return Err("it didn't open".into()) }
    let same = files(&p.todays_data(), &[]) == was.data;
    check(Moving, 0, DATA, same && !was.data.is_empty(), &format!("{} files", was.data.len()));
    let listed: Vec<String> = names(LIST).iter().filter_map(|k| { let t = |n: &str| win::place::text(HKEY_CURRENT_USER, &format!(r"{LIST}\{k}"), n); t("DisplayName").filter(|n| n.contains(&p.who.name)).map(|n| format!("{k}: {n} {}", t("DisplayVersion").unwrap_or_default())) }).collect();
    check(Moving, 0, ENTRY, listed == [format!("{}: {} {}", woke_made_up::TODAY, p.who.name, VERSIONS[0])], &listed.join(", "));
    let command = win::place::text(HKEY_CURRENT_USER, RUN, &p.who.id).unwrap_or_default();
    let closed = win::stop(&p.who.id).is_some();
    let _ = Command::new(command.trim_matches('"')).current_dir(r"C:\").spawn();
    let opened = until(60, || p.ups(VERSIONS[0]) == 2);
    check(Moving, 0, START, runs(&was.entries).is_some() && runs(&p.entries()) == runs(&was.entries) && closed && opened, &format!("{command}, opened {opened}. Signing out and in again wasn't done"));

    // Its third start goes back, by the call of the click in Settings.
    if win::stop(&p.who.id).is_none() { return Err("it didn't close".into()) }
    let ups = p.today_ups();
    let _ = Command::new(p.root.join(p.who.starter())).spawn();
    let (told, text) = p.back_box("back-by-a-click", 240);
    let opened = until(60, || p.today_ups() > ups);
    let (same, other) = p.as_it_was(&was, 20);
    check(Moving, 0, CLICK, p.todays_in() && opened && same, &format!("opened {opened} {other}"));
    let skip = std::fs::read_to_string(p.skip()).unwrap_or_default();
    check(Moving, 0, NOTE, told && skip.contains("99.0.0") && files(&p.todays_data(), &["woke-rollback.json"]) == was.data, &format!("{} {text}", skip.replace('\n', " ")));

    let mut tries = vec![];
    for v in &VERSIONS[..2] { p.gives(v, 100); tries.push(p.found().err().unwrap_or("it came".into())) }
    check(Moving, 0, STAYS, tries.iter().zip(VERSIONS).all(|(t, v)| t.contains(&format!("{v} is skipped"))) && p.todays_in(), &format!("the made-up app reads the file as today's does: {}", tries.join(", ")));
    // What Undo in today's Settings does.
    let _ = std::fs::write(p.skip(), "{}");
    let again = p.over(VERSIONS[1], "wait");
    let up = until(60, || p.ups(VERSIONS[1]) == 1);
    check(Moving, 0, UNDONE, again.is_ok() && up, &format!("{again:?}"));
    Ok(())
}

fn whole_again(p: &Pc, was: &Was, name: &str, picture: &str, more: bool, saw: &str) {
    let ups = p.today_ups();
    let (told, text) = p.back_box(picture, 240);
    // It opened before the box came, or does now.
    let opened = until(60, || p.today_ups() >= ups.max(2));
    let (same, other) = p.as_it_was(was, 20);
    check(Moving, 0, name, told && p.todays_in() && opened && same && more, &format!("{saw} opened {opened}, {text} {other}"));
}
fn crashes(p: &Pc) -> Got {
    let was = p.fresh(None)?;
    p.gives(VERSIONS[0], 100);
    p.plan("fault");
    p.found()?;
    p.today_do("by-itself");
    let three = until(120, || p.ups(VERSIONS[0]) >= 3);
    whole_again(p, &was, CRASH, "back-after-crashes", three, &format!("{} starts,", p.ups(VERSIONS[0])));
    Ok(())
}
fn hangs(p: &Pc) -> Got {
    let was = p.fresh(Some(20))?;
    p.over(VERSIONS[0], "hang")?;
    let asked = p.answer("taking long to start", None, "asks-when-it-hangs", 90).is_some();
    whole_again(p, &was, ASKS, "back-after-a-hang", asked, &format!("asked {asked}, after 20 s here and 90 s for a player,"));
    Ok(())
}
fn by_setup(p: &Pc) -> Got {
    let was = p.fresh(None)?;
    // Today's app runs: the same question has to find it.
    p.today_do("ask");
    let line = || p.today_said().lines().find(|l| l.starts_with("asked: ")).map(String::from);
    until(60, || line().is_some());
    let control = line().unwrap_or_default();
    p.over(VERSIONS[0], "wait\ntoday")?;
    if !until(60, || p.ups(VERSIONS[0]) == 1) || win::stop(&p.who.id).is_none() { return Err("it didn't open or close".into()) }
    std::fs::remove_file(p.beside.before.join("ffmpeg.dll")).map_err(|e| e.to_string())?;
    let _ = Command::new(p.root.join(p.who.starter())).spawn();
    let ran = || p.today_said().lines().filter(|l| l.starts_with("setup")).skip(2).map(String::from).collect::<Vec<_>>();
    let done = until(120, || ran().iter().any(|l| l.contains("Ok(")));
    let some = |l: &str| l.split("counted Some(").nth(1).and_then(|n| n.split(')').next()?.parse::<u32>().ok()).is_some_and(|n| (1..99).contains(&n));
    let asked = some(&control) && ran().iter().any(|l| l.contains("Some(1), counted Some(0)"));
    whole_again(p, &was, SETUP, "back-by-setup", done && (asked || std::env::var_os("WOKE_NO_WINDOW").is_some()), &format!("while it runs {control}; {}", ran().join(", ")));
    Ok(())
}
fn cut_off(p: &Pc) -> Got {
    let was = p.fresh(None)?;
    p.gives(VERSIONS[0], 100);
    p.plan("wait");
    p.found()?;
    // Setup tries a file that is held for three seconds: long enough to end it with half of the files moved.
    let held = hold(&p.root.join("vulkan-1.dll"))?;
    p.today_do("by-itself");
    let half = || p.beside.moving.exists() && p.beside.before.join("ffmpeg.dll").exists() && p.root.join("vulkan-1.dll").exists();
    let mut there = false;
    for _ in 0..12_000 { if half() { there = true; break } std::thread::sleep(Duration::from_millis(10)) }
    let n = pc::end_started();
    std::thread::sleep(Duration::from_secs(1));
    drop(held);
    let command = win::place::text(HKEY_CURRENT_USER, ONCE, &p.who.id).unwrap_or_default();
    let wants = format!("\"{}\" --woke-mend", p.beside.mend.display());
    check(Moving, 0, NOTED, there && half() && !p.todays_in() && command == wants && p.beside.mend.is_file(), &format!("half moved {there}, {n} programs ended, RunOnce: {command}"));
    if command != wants { return Err("the repair isn't noted".into()) }
    // Signing out would end the test: what Windows does with the note is done here.
    let _ = win::place::next_sign_in(&p.who, None);
    let code = Command::new(&p.beside.mend).arg("--woke-mend").current_dir(r"C:\").status().ok().and_then(|s| s.code());
    let (same, other) = p.as_it_was(&was, 10);
    let ups = p.today_ups();
    let _ = Command::new(p.root.join(p.who.starter())).spawn();
    let opened = until(30, || p.today_ups() > ups);
    check(Moving, 0, MENDED, code == Some(0) && same && opened, &format!("ended with {code:?}, today's app opens {opened} {other}. Signing out and in again wasn't done: whether Windows starts the note is not proven"));
    Ok(())
}

fn with_levels(bytes: &[u8]) -> Option<Vec<u8>> {
    let mut all: serde_json::Value = serde_json::from_slice(bytes).ok()?;
    let w = all["widgets"].as_array_mut()?.iter_mut().find(|w| w["wmType"] == "woke-loot-filter")?;
    let first = w["fieldsGame"].as_str().unwrap_or("poe1").to_string();
    for (game, level) in LEVELS {
        let own = if game == 2 { "poe2" } else { "poe1" };
        if first == own { w["fallbackAreaLevel"] = level.into() } else { w["byGame"][own]["fallbackAreaLevel"] = level.into() }
    }
    serde_json::to_vec(&all).ok()
}
fn real(p: &Pc) -> Got {
    p.fresh(None)?;
    // A level of its own for each game: neither is what the app has without any settings.
    let at = p.todays_data().join("apt-data/config.json");
    let with = std::fs::read(&at).ok().and_then(|b| with_levels(&b)).ok_or("the made-up settings can't be read")?;
    std::fs::write(&at, with).map_err(|e| e.to_string())?;
    let was = p.was();
    let v = VERSIONS[2];
    let _ = std::fs::remove_dir_all(&p.data);
    p.gives(v, 100);
    p.found()?;
    p.today_do("by-itself");
    let app = App::new(&p.data);
    let up = until(180, || p.native_in() && app.up().last().is_some_and(|u| u.0 == v));
    check(Moving, 0, REAL, up, &format!("{:?}", app.up()));
    if !up { return Err("it didn't open".into()) }
    for game in [1, 2] {
        let has = level(&p.todays_data(), game);
        let came = until(60, || has == Some(LEVELS[game as usize - 1].1) && level(&p.data, game) == has);
        check(Moving, game, CAME, came, &format!("the loot filter's area level was {has:?}, now {:?}", level(&p.data, game)));
    }
    let ups = p.today_ups();
    let said = app.ask(json!({ "op": "rollback-today" }), 20);
    // It goes once no game was seen for three minutes, and looks once a minute.
    let (told, text) = p.back_box("the-real-app-back", 480);
    let opened = until(60, || p.today_ups() > ups);
    let (same, other) = p.as_it_was(&was, 20);
    check(Moving, 0, REAL_BACK, told && opened && same, &format!("{said:?} opened {opened}, {text} {other}"));
    let skip = std::fs::read_to_string(p.skip()).unwrap_or_default();
    let again = p.found().err().unwrap_or("it came".into());
    check(Moving, 0, REAL_STAYS, skip.contains("99.0.0") && again.contains(&format!("{v} is skipped")) && p.todays_in(), &format!("{} {again}", skip.replace('\n', " ")));
    Ok(())
}
