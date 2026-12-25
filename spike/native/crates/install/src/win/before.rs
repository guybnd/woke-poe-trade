//! Taking the place of today's app, and giving it back (crate::before has the rules).
use super::{known_path, local, place, say, stop, watch};
use crate::before::{self, Beside, Over, Record, Skip, Way};
use crate::identity::Identity;
use crate::layout::{Ready, Root, Trying};
use crate::pack::{Manifest, OnDisk, Watch, stage, sum_of};
use crate::{Version, now_ms};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::Shell::FOLDERID_RoamingAppData;
use windows::core::{HSTRING, PWSTR};

/// A test build has the made-up PC's, and isn't told where a player's is.
pub fn app_data() -> Option<PathBuf> {
    if let Some(pc) = woke_made_up::pc() { return Some(pc.roaming.clone()) }
    super::known(&FOLDERID_RoamingAppData)
}

/// Programs that run from a folder. One whose place Windows doesn't tell counts by its name.
fn inside(dir: &Path, exe: &str) -> Vec<u32> {
    let top = known_path(dir) + "\\";
    super::running().unwrap_or_default().into_iter().filter(|(id, name)| *id != std::process::id() && unsafe {
        let path = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, *id).ok().map(super::Handle).and_then(|p| {
            let (mut buf, mut n) = ([0u16; 1024], 1024);
            QueryFullProcessImageNameW(p.0, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut n).ok()?;
            Some(PathBuf::from(String::from_utf16_lossy(&buf[..n as usize])))
        });
        match path { Some(p) => known_path(&p).starts_with(&top), None => name.eq_ignore_ascii_case(exe) }
    }).map(|p| p.0).collect()
}
/// Waits for today's app to go: it saves on its way out. One that stays is ended, as its own setup does.
fn gone(dir: &Path, exe: &str, wait: Duration) -> bool {
    let until = |t: Duration| { let end = Instant::now() + t; loop { if inside(dir, exe).is_empty() { return true } if Instant::now() >= end { return false } std::thread::sleep(Duration::from_millis(200)); } };
    if until(wait) { return true }
    for id in inside(dir, exe) { unsafe { if let Ok(p) = OpenProcess(PROCESS_TERMINATE, false, id).map(super::Handle) { let _ = TerminateProcess(p.0, 1); } } }
    until(Duration::from_secs(8))
}
fn free(dir: &Path) -> Option<u64> { let mut n = 0u64; unsafe { GetDiskFreeSpaceExW(&HSTRING::from(dir.as_os_str()), Some(&mut n), None, None) }.ok()?; Some(n) }

/// After a power cut in the middle: every file is put back, and Windows' list says what is there.
/// Also run by Windows itself at the next sign-in (`place::next_sign_in`).
pub fn mend(who: &Identity, local: &Path) -> Result<bool, String> {
    let Some(over) = &who.over else { return Ok(false) };
    let b = Beside::of(who, local);
    // Started with Windows, or by a click: half an app, and it holds its files.
    if b.moving.exists() { gone(&b.root, &who.starter(), Duration::from_secs(1)); }
    let moved = before::undo(&b)?;
    let native = b.root.join("state.json").exists();
    if native && place::listed_at(who).is_none_or(|l| !l.ends_with("Uninstall.exe\"")) { list_again(who, &b.root)? }
    if !native && b.has_todays(who) {
        place::restore(over)?;
        // Nobody else tidies up while it is in use.
        for d in [&b.new, &b.left] { let _ = before::clear(d); }
    }
    let _ = place::next_sign_in(who, None);
    Ok(moved)
}
fn list_again(who: &Identity, root: &Path) -> Result<(), String> {
    let r = Root(root.into());
    let v = r.state().current.ok_or("There is no version in its folder")?;
    place::list(who, root, v, Manifest::at(&r.version(v))?.on_disk())
}

/// One setup, repair or way back at a time: held until all of it is done.
pub fn turn(who: &Identity, ms: u32) -> Option<super::Turn> { super::Turn::take(&super::name(&who.id, "-moving").to_string(), ms) }
/// Files of a move that didn't end are still where they shouldn't be.
fn is_half(who: &Identity) -> bool { local().is_ok_and(|l| Beside::of(who, &l).moving.exists()) }
/// For the end of what went wrong: how it is now.
pub fn how_it_is(from: &Path) -> &'static str {
    if Identity::at(from).is_ok_and(|w| w.over.is_some() && is_half(&w)) { HALF } else { "Nothing that was there before has changed." }
}
const HALF: &str = "Another program still holds some files of the version you had, so they couldn't be put back yet. Restart this PC: that puts them back by itself.";
/// A move that failed and couldn't be undone at once: whoever holds the file may let go of it soon.
/// Until it is undone, what is needed for that at the next sign-in stays.
fn undone(who: &Identity, b: &Beside) -> bool {
    let end = Instant::now() + Duration::from_secs(60);
    while b.moving.exists() && before::undo(b).is_err() {
        if Instant::now() >= end { return false }
        std::thread::sleep(Duration::from_secs(2));
    }
    let _ = place::next_sign_in(who, None);
    let _ = std::fs::remove_file(&b.mend);
    true
}
/// Before anything moves: should this PC go off in the middle, the next sign-in puts it right.
fn net(who: &Identity, b: &Beside, starter: &Path) -> Result<(), String> {
    std::fs::copy(starter, &b.mend).map_err(|e| crate::said("Couldn't write", &b.mend, e))?;
    place::next_sign_in(who, Some(&b.mend)).inspect_err(|_| { let _ = std::fs::remove_file(&b.mend); })
}
/// Today's app was put somewhere else: this one only knows the usual folder.
pub fn elsewhere(who: &Identity, over: &Over, root: &Path) -> Option<String> {
    let at = place::text(windows::Win32::System::Registry::HKEY_CURRENT_USER, &woke_home::key(&format!("Software\\{}", over.entry)), "InstallLocation").filter(|a| !a.is_empty())?;
    // Written down by one that is gone since.
    (known_path(Path::new(&at)) != known_path(root) && Path::new(&at).join(who.starter()).exists()).then(|| format!("The {} you have is in {at}, and this setup only knows {}. Remove that one first: your settings stay.", who.name, root.display()))
}

/// Setup over today's app. Nothing of it is touched until this version is whole beside it,
/// today's app has closed and this version is still given out; on any error it is as it was.
pub fn over(from: &Path, who: &Identity, over: &Over, m: &Manifest, updated: bool) -> Result<Root, String> {
    let local = local()?;
    let b = Beside::of(who, &local);
    let v = m.version;
    if updated { before::may_come(&*crate::fetch::web()?, over, v)? }
    // All of it and as much again as today's app may write meanwhile.
    let need = m.on_disk() + m.on_disk() / 10 + (100 << 20);
    if let Some(have) = free(&local) && have < need { return Err(format!("The disk is too full: this needs {} MB, and {} MB are free.", need >> 20, have >> 20)) }

    println!("Copying files");
    before::clear(&b.new)?;
    let new = Root(b.new.clone());
    let done = fill(from, who, m, &new);
    if let Err(e) = done { let _ = before::clear(&b.new); return Err(e) }
    println!("Closing the running app");
    let end = |e: String| { let _ = before::clear(&b.new); Err(e) };
    // Held to the end: a click on the shortcut meanwhile opens nothing of this one.
    let Some(_closed) = stop(&who.id) else { return end(format!("{} is still running. Close it and try again.", who.name)) };
    if !gone(&b.root, &who.starter(), Duration::from_secs(if updated { 25 } else { 5 })) { return end(format!("{} is still running. Close it and try again.", who.name)) }
    let setup = sum_of(&local.join(&over.cache).join("installer.exe"));
    // It had time to come: once more, now that nothing else is left to wait for.
    if updated && let Err(e) = before::may_come(&*crate::fetch::web()?, over, v) { return end(e) }

    let (files, bytes) = match before::size_of(&b.root) { Ok(s) => s, Err(e) => return end(crate::said("Couldn't read", &b.root, e)) };
    let had = place::entry_text(who, "DisplayVersion").as_deref().and_then(Version::read);
    let r = Record { version: had, at: now_ms(), files, bytes, setup };
    let ready = before::write_record(&b.new, &r).and_then(|_| place::save(over));
    if let Err(e) = ready { return end(e) }
    // Who was here before has gone on in today's app since: that is the newer of the two.
    if let Err(e) = before::comes_again(&who.settle_data(&local).0) { return end(e) }
    if !new.is_whole(v) { return end("The new version isn't whole".into()) }
    // The question took a moment, and today's app may have been opened again.
    if !gone(&b.root, &who.starter(), Duration::from_secs(2)) { return end(format!("{} is still running. Close it and try again.", who.name)) }
    if let Err(e) = net(who, &b, &b.new.join(who.starter())) { return end(e) }
    println!("Putting it in place");
    if let Err(e) = before::exchange(&b, &b.before, Some(&b.new)) { return if undone(who, &b) { place::forget_saved(over); end(e) } else { Err(e) } }
    let root = Root(b.root.clone());
    if let Err(e) = place::list(who, &root.0, v, m.on_disk()) {
        let back = before::exchange(&b, &b.left, Some(&b.before)).and_then(|_| place::restore(over));
        if undone(who, &b) { let _ = before::clear(&b.left); }
        return Err(match back { Ok(()) => e, Err(b) => format!("{e}\n{b}") });
    }
    let _ = place::next_sign_in(who, None);
    let _ = std::fs::remove_file(&b.mend);
    if let Err(e) = place::shortcuts(who, &root.0, false) { println!("{e}") }
    Ok(root)
}
fn fill(from: &Path, who: &Identity, m: &Manifest, new: &Root) -> Result<(), String> {
    let v = m.version;
    let into = new.incoming(v);
    stage(m, &into, &[], &mut OnDisk(from.join(&m.pack.name)), &Watch::default()).map_err(|e| e.to_string())?;
    new.settle(m)?;
    let own = new.version(v).join(watch::STARTER);
    let bytes = std::fs::read(&own).map_err(|e| crate::said("Couldn't read", &own, e))?;
    crate::write_whole(&new.0.join(who.starter()), &bytes)?;
    crate::write_whole(&new.0.join("starter.json"), v.to_string().as_bytes())?;
    for f in ["install.json", "Uninstall.exe"] { let at = from.join(f); crate::write_whole(&new.0.join(f), &std::fs::read(&at).map_err(|e| crate::said("Couldn't read", &at, e))?)? }
    new.change(|s| s.ready = Some(Ready { version: v, back: false }))?;
    new.choose()?;
    // Setup itself says it's done. The app before it is there to go back to, so its first starts count.
    new.change(|s| (s.note, s.trying) = (None, Some(Trying { version: v, starts: 0 })))?;
    if !new.is_whole(v) { return Err("The new version isn't whole".into()) }
    // Its locks are let go: a file that is open can't move.
    for f in ["state.lock", "files.lock"] { let _ = std::fs::remove_file(new.0.join(f)); }
    Ok(())
}

// ---------- Back ----------

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Why { Asked, /** It ended badly each time it was opened. */ Stuck, /** It never came up. */ Hangs }
impl Why {
    fn word(self) -> &'static str { match self { Why::Asked => "asked", Why::Stuck => "stuck", Why::Hangs => "hangs" } }
    fn of(s: &str) -> Why { match s { "stuck" => Why::Stuck, "hangs" => Why::Hangs, _ => Why::Asked } }
}
pub const BACK: &str = "--woke-back";

/// Hands over to a copy of the starter in Windows' own folder for that: no program can move its own folder's files.
pub fn go(root: &Root, who: &Identity, why: Why) -> Result<(), String> {
    let web = crate::fetch::web()?;
    before::prepare(root, who, &local()?, &*web, &Default::default(), &|_, _| {}).map_err(|e| e.to_string())?;
    // Those of earlier times; one still in use stays.
    for e in std::fs::read_dir(std::env::temp_dir()).into_iter().flatten().flatten().filter(|e| e.file_name().to_string_lossy().starts_with("woke-back-")) { let _ = std::fs::remove_dir_all(e.path()); }
    let dir = std::env::temp_dir().join(format!("woke-back-{}-{}", std::process::id(), now_ms()));
    std::fs::create_dir(&dir).map_err(|e| crate::said("Couldn't make", &dir, e))?;
    let exe = dir.join(watch::STARTER);
    let own = std::env::current_exe().map_err(|e| e.to_string())?;
    std::fs::copy(&own, &exe).map_err(|e| crate::said("Couldn't copy", &own, e))?;
    std::process::Command::new(&exe).arg(BACK).arg(&root.0).arg(why.word()).current_dir(&dir).spawn().map_err(|e| crate::said("Couldn't start", &exe, e))?;
    Ok(())
}
/// In that copy.
pub fn back(root: &Root, why: &str) -> i32 {
    let why = Why::of(why);
    let who = match Identity::at(&root.0) { Ok(w) => w, Err(_) => return 2 };
    let Some(over) = who.over.clone() else { return 2 };
    match swap(root, &who, &over) {
        Ok((v, exe)) => {
            let _ = std::process::Command::new(&exe).current_dir(&root.0).spawn();
            let first = match why {
                Why::Asked => format!("You're back on {v}, as you left it."),
                Why::Stuck => format!("The new version didn't start on this PC, so you're back on {v}, as you left it."),
                Why::Hangs => format!("The new version didn't come up on this PC, so you're back on {v}, as you left it."),
            };
            say(&who.name, &format!("{first}\n\nUpdates are skipped until you turn them on again: Settings \u{203a} Install & updates, then Undo beside \"Skipping {}\".\n\nWhat you changed or recorded in the new version stays with that version.", over.skip), false);
            0
        }
        Err(e) => {
            let _ = root.change(|s| (s.leave, s.trying) = (false, None));
            let half = is_half(&who);
            if !half { let _ = std::process::Command::new(root.0.join(who.starter())).arg(watch::AFTER).current_dir(&root.0).spawn(); }
            let now = if half { "Another program still holds some files of this app, so they couldn't be put back yet. Restart this PC: that puts them back by itself." } else { "Nothing has changed: this version is still here, and so is everything of the one before. Try again from Settings." };
            say(&who.name, &format!("Couldn't go back to the version before:\n{e}\n\n{now}"), false);
            1
        }
    }
}
fn swap(root: &Root, who: &Identity, over: &Over) -> Result<(Version, PathBuf), String> {
    let local = local()?;
    let b = Beside::of(who, &local);
    if known_path(&b.root) != known_path(&root.0) { return Err("It isn't in its usual folder".into()) }
    let _turn = turn(who, 90_000).ok_or("A setup of it is at work")?;
    let _closed = stop(&who.id).ok_or("The app is still running")?;
    if !gone(&b.root, &who.starter(), Duration::from_secs(5)) { return Err("The app is still running".into()) }
    let way = before::way(root, who, &b).ok_or("The version before isn't on this PC any more")?;
    let v = over.goes_to(before::record(root).unwrap_or_default().version);
    // First of all: were this cut off, it would skip updates it has no need to, and nothing more.
    let skip = Skip::write(&app_data().ok_or("Windows didn't say where your app folder is")?, over)?;
    let own = std::env::current_exe().map_err(|e| e.to_string())?;
    if let Err(e) = net(who, &b, &own) { skip.take_back(); return Err(e) }
    let done = match &way {
        Way::Folder => before::exchange(&b, &b.left, Some(&b.before)).and_then(|_| place::restore(over)).or_else(|e| if b.root.join("state.json").exists() { Err(e) } else {
            // Its files are back, Windows' list isn't: that is no reason to undo it.
            println!("{e}"); Ok(())
        }),
        Way::Setup(at) => by_setup(at, own.parent().ok_or("It isn't in its usual folder")?, who, over, &b),
    };
    let ended = undone(who, &b);
    if let Err(e) = done { if ended { skip.take_back() } return Err(e) }
    for d in [&b.left, &b.before] { let _ = before::clear(d); }
    Ok((v, b.root.join(who.starter())))
}
/// `dir`: this copy's own. Today's setup ends every program below a path that begins with the
/// app's folder, itself too: `<folder>-left` is one.
fn by_setup(at: &Path, dir: &Path, who: &Identity, over: &Over, b: &Beside) -> Result<(), String> {
    let exe = dir.join(at.file_name().unwrap_or_default());
    std::fs::copy(at, &exe).map_err(|e| crate::said("Couldn't copy", at, e))?;
    let links: Vec<PathBuf> = place::links(who).into_iter().filter(|l| !l.exists()).collect();
    before::exchange(b, &b.left, None)?;
    // With no entry it finds nothing to remove first.
    place::unlist(who);
    let end = std::process::Command::new(&exe).args(["--updated", "/S"]).current_dir(std::env::temp_dir()).status().map_err(|e| crate::said("Couldn't start", &exe, e));
    let _ = std::fs::remove_file(&exe);
    let good = end.and_then(|s| if s.success() && b.has_todays(who) { Ok(()) } else { Err(format!("Its setup stopped with {}", s.code().unwrap_or(-1))) });
    if let Err(e) = good.and_then(|_| before::settled(b)) {
        let _ = gone(&b.root, &who.starter(), Duration::from_secs(1));
        if !undone(who, b) { return Err(e) }
        list_again(who, &b.root)?;
        return Err(e);
    }
    place::forget_saved(over);
    // It makes both again; the player had taken these away.
    for l in links { let _ = std::fs::remove_file(l); }
    Ok(())
}
/// Its own setup was started by hand and asks this app to make room: it is the player's way back too.
pub fn makes_room(who: &Identity) -> Result<(), String> {
    if let (Some(over), Some(data)) = (&who.over, app_data()) { Skip::write(&data, over)?; }
    Ok(())
}
/// Nothing of the one before stays either, but its data.
pub fn forget(who: &Identity, local: &Path, all: bool) {
    let Some(over) = &who.over else { return };
    let b = Beside::of(who, local);
    for d in [&b.before, &b.new, &b.left] { let _ = before::clear(d); }
    let _ = std::fs::remove_file(&b.mend);
    let _ = place::next_sign_in(who, None);
    place::forget_saved(over);
    if all { let _ = before::clear(&local.join(&over.cache)); place::forget_folder(over); }
}
