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

/// None in a test build: it has no app before it, and isn't told where a player's is.
pub fn app_data() -> Option<PathBuf> {
    if woke_made_up::TEST { return None }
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
    let moved = before::undo(&b)?;
    let native = b.root.join("state.json").exists();
    if native && place::has_saved(over) && place::listed_at(who).is_none_or(|l| !l.ends_with("Uninstall.exe\"")) { list_again(who, &b.root)? }
    if !native && b.has_todays(who) { place::restore(over)? }
    place::next_sign_in(who, None);
    Ok(moved)
}
fn list_again(who: &Identity, root: &Path) -> Result<(), String> {
    let r = Root(root.into());
    let v = r.state().current.ok_or("There is no version in its folder")?;
    place::list(who, root, v, Manifest::at(&r.version(v))?.on_disk())
}

/// Setup over today's app. Nothing of it is touched until this version is whole beside it,
/// today's app has closed and this version is still given out; on any error it is as it was.
pub fn over(from: &Path, who: &Identity, over: &Over, m: &Manifest, updated: bool) -> Result<Root, String> {
    let local = local()?;
    let b = Beside::of(who, &local);
    let v = m.version;
    if let Some(at) = place::text(windows::Win32::System::Registry::HKEY_CURRENT_USER, &woke_home::key(&format!("Software\\{}", over.entry)), "InstallLocation") && !at.is_empty() && known_path(Path::new(&at)) != known_path(&b.root) {
        return Err(format!("The {} you have is in {at}, and this setup only knows {}.", who.name, b.root.display()));
    }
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
    // It had time to come: once more, now that nothing else is left to wait for.
    if updated && let Err(e) = before::may_come(&*crate::fetch::web()?, over, v) { return end(e) }

    let (files, bytes) = match before::size_of(&b.root) { Ok(s) => s, Err(e) => return end(crate::said("Couldn't read", &b.root, e)) };
    let had = place::entry_text(who, "DisplayVersion").as_deref().and_then(Version::read);
    let r = Record { version: had, at: now_ms(), files, bytes, setup: sum_of(&local.join(&over.cache).join("installer.exe")) };
    let ready = before::write_record(&b.new, &r).and_then(|_| place::save(over));
    if let Err(e) = ready { return end(e) }
    if std::fs::copy(b.new.join(who.starter()), &b.mend).is_ok() { place::next_sign_in(who, Some(&b.mend)); }
    println!("Putting it in place");
    if let Err(e) = before::exchange(&b, &b.before, Some(&b.new)) { place::next_sign_in(who, None); let _ = std::fs::remove_file(&b.mend); return end(e) }
    let root = Root(b.root.clone());
    if let Err(e) = place::list(who, &root.0, v, m.on_disk()) {
        let back = before::exchange(&b, &b.left, Some(&b.before)).and_then(|_| place::restore(over));
        place::next_sign_in(who, None);
        let _ = before::clear(&b.left);
        return Err(match back { Ok(()) => e, Err(b) => format!("{e}\n{b}") });
    }
    place::next_sign_in(who, None);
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
            let _ = std::process::Command::new(root.0.join(who.starter())).arg(watch::AFTER).current_dir(&root.0).spawn();
            say(&who.name, &format!("Couldn't go back to the version before:\n{e}\n\nNothing has changed: this version is still here, and so is everything of the one before. Try again from Settings."), false);
            1
        }
    }
}
fn swap(root: &Root, who: &Identity, over: &Over) -> Result<(Version, PathBuf), String> {
    let local = local()?;
    let b = Beside::of(who, &local);
    if known_path(&b.root) != known_path(&root.0) { return Err("It isn't in its usual folder".into()) }
    let _closed = stop(&who.id).ok_or("The app is still running")?;
    if !gone(&b.root, &who.starter(), Duration::from_secs(5)) { return Err("The app is still running".into()) }
    let way = before::way(root, who, &b).ok_or("The version before isn't on this PC any more")?;
    let v = over.goes_to(before::record(root).unwrap_or_default().version);
    let kept = who.settle_data(&local).0;
    // First of all: were this cut off, it would skip updates it has no need to, and nothing more.
    let skip = Skip::write(&app_data().ok_or("Windows didn't say where your app folder is")?, over)?;
    let own = std::env::current_exe().map_err(|e| e.to_string())?;
    if std::fs::copy(&own, &b.mend).is_ok() { place::next_sign_in(who, Some(&b.mend)); }
    let done = match &way {
        Way::Folder => before::exchange(&b, &b.left, Some(&b.before)).and_then(|_| place::restore(over)).or_else(|e| if b.root.join("state.json").exists() { Err(e) } else {
            // Its files are back, Windows' list isn't: that is no reason to undo it.
            println!("{e}"); Ok(())
        }),
        Way::Setup(at) => by_setup(at, who, over, &b),
    };
    place::next_sign_in(who, None);
    let _ = std::fs::remove_file(&b.mend);
    if let Err(e) = done { skip.take_back(); return Err(e) }
    before::comes_again(&kept);
    for d in [&b.left, &b.before] { let _ = before::clear(d); }
    Ok((v, b.root.join(who.starter())))
}
fn by_setup(at: &Path, who: &Identity, over: &Over, b: &Beside) -> Result<(), String> {
    let links: Vec<PathBuf> = place::links(who).into_iter().filter(|l| !l.exists()).collect();
    before::exchange(b, &b.left, None)?;
    // With no entry it finds nothing to remove first.
    place::unlist(who);
    let exe = b.left.join(at.file_name().unwrap_or_default());
    let end = std::process::Command::new(&exe).args(["--updated", "/S"]).current_dir(std::env::temp_dir()).status().map_err(|e| crate::said("Couldn't start", &exe, e));
    let good = end.and_then(|s| if s.success() && b.has_todays(who) { Ok(()) } else { Err(format!("Its setup stopped with {}", s.code().unwrap_or(-1))) });
    if let Err(e) = good.and_then(|_| before::settled(b)) {
        let _ = gone(&b.root, &who.starter(), Duration::from_secs(1));
        before::undo(b).map_err(|u| format!("{e}\n{u}"))?;
        list_again(who, &b.root)?;
        return Err(e);
    }
    place::forget_saved(over);
    // It makes both again; the player had taken these away.
    for l in links { let _ = std::fs::remove_file(l); }
    Ok(())
}
/// Its own setup was started by hand and asks this app to make room: it is the player's way back too.
pub fn makes_room(who: &Identity, local: &Path) {
    if let (Some(over), Some(data)) = (&who.over, app_data()) { let _ = Skip::write(&data, over); before::comes_again(&who.settle_data(local).0); }
}
/// Nothing of the one before stays either, but its data.
pub fn forget(who: &Identity, local: &Path, all: bool) {
    let Some(over) = &who.over else { return };
    let b = Beside::of(who, local);
    for d in [&b.before, &b.new, &b.left] { let _ = before::clear(d); }
    let _ = std::fs::remove_file(&b.mend);
    place::next_sign_in(who, None);
    place::forget_saved(over);
    if all { let _ = before::clear(&local.join(&over.cache)); place::forget_folder(over); }
}
