//! What setup and the uninstaller do once their window is up. Both call the
//! starter for it, so there is one way in and one way out.
use super::{before, place, say, stop, watch};
use crate::identity::Identity;
use crate::layout::{Ready, Root, Trying};
use crate::pack::{Manifest, OnDisk, Watch, stage};
use std::path::Path;

/// `from`: a folder with `install.json`, the release's two files. Run by the
/// starter that came with them. The version in use is left alone until the new one is whole.
/// `updated`: today's updater, or this one's setup by `--updated`, started it.
pub fn install(from: &Path, updated: bool) -> Result<Root, String> {
    let who = Identity::at(from)?;
    let local = super::local()?;
    let root = Root(who.root(&local));
    let m = Manifest::at(from)?;
    let v = m.version;
    // Today's app, opened again while its update waits for it to close, starts the setup once more.
    let _turn = before::turn(&who, 90_000).ok_or("Another setup of it is at work. Try again in a moment.")?;
    if let Some(over) = &who.over {
        before::mend(&who, &local)?;
        // That other one has done it.
        if updated && root.0.join("state.json").exists() && root.state().current == Some(v) && root.is_whole(v) { return Ok(root) }
        if let Some(e) = before::elsewhere(&who, over, &root.0) { return Err(e) }
        if crate::before::Beside::of(&who, &local).has_todays(&who) { return before::over(from, &who, over, &m, updated) }
        if updated && !root.0.join("state.json").exists() { crate::before::may_come(&*crate::fetch::web()?, over, v)? }
    }
    std::fs::create_dir_all(&root.0).map_err(|e| crate::said("Couldn't make", &root.0, e))?;
    let first = !root.0.join("state.json").exists();
    let _held = match root.hold_files()? {
        Some(h) => h,
        // The app is fetching an update: closing it stops that.
        None => { drop(stop(&who.id)); root.hold_files()?.ok_or("An update is being installed. Try again in a moment.")? }
    };
    // The same version again repairs it: its files may be the reason for setup.
    println!("Copying files");
    let into = root.incoming(v);
    let last = std::sync::atomic::AtomicU64::new(0);
    let told = |got: u64, all: u64| {
        let part = got * 10 / all.max(1);
        if last.swap(part, std::sync::atomic::Ordering::Relaxed) != part { println!("Copying files: {}%", part * 10) }
    };
    // Checked file by file before it is shared, so a damaged one isn't.
    let have: Vec<_> = root.state().current.into_iter().chain([v]).map(|c| root.version(c)).collect();
    let done = stage(&m, &into, &have, &mut OnDisk(from.join(&m.pack.name)), &Watch { stop: None, told: Some(&told) }).map_err(|e| e.to_string());
    if let Err(e) = done { let _ = std::fs::remove_dir_all(&into); return Err(e) }
    println!("Closing the running app");
    // Closed until all of it is in place: a click on the shortcut meanwhile opens nothing.
    let _closed = stop(&who.id).ok_or_else(|| format!("{} is still running. Close it and try again.", who.name))?;
    root.settle(&m)?;
    // The one from the pack: its bytes were checked, setup's own copy only by setup itself.
    let from_pack = root.version(v).join(watch::STARTER);
    let own = std::fs::read(&from_pack).map_err(|e| crate::said("Couldn't read", &from_pack, e))?;
    if !std::fs::read(root.0.join(who.starter())).is_ok_and(|b| b == own) { watch::put_starter(&own, &root.0.join(who.starter()))? }
    let _ = std::fs::remove_file(root.0.join(who.starter()).with_extension("old"));
    crate::write_whole(&root.0.join("starter.json"), v.to_string().as_bytes())?;
    crate::write_whole(&root.0.join("install.json"), &std::fs::read(from.join("install.json")).map_err(|e| e.to_string())?)?;
    let out = from.join("Uninstall.exe");
    crate::write_whole(&root.0.join("Uninstall.exe"), &std::fs::read(&out).map_err(|e| crate::said("Couldn't read", &out, e))?)?;
    root.change(|s| {
        // The player chose this one, also when it is older or one they went back from.
        s.ready = (s.current != Some(v)).then_some(Ready { version: v, back: false });
        // One that hasn't got going yet is still watched for that.
        (s.skip, s.trying) = (None, s.trying.filter(|t| t.version == v).map(|_| Trying { version: v, starts: 0 }));
    })?;
    root.choose()?;
    // Setup itself says it's done, and a version put in by hand has nothing to be measured against.
    // But one with an app before it does, when it is the first here (a player of the portable app).
    root.change(|s| { s.note = None; if first && who.over.is_some() { s.trying = Some(Trying { version: v, starts: 0 }) } })?;
    println!("Adding shortcuts");
    place::list(&who, &root.0, v, m.on_disk())?;
    if let Err(e) = place::shortcuts(&who, &root.0, first) { println!("{e}") }
    Ok(root)
}

/// The program goes, the player's own files stay. `from` has `install.json`:
/// the uninstaller brings its own, and this program too, so it works when
/// antivirus or a cleaner took those in the app's folder.
/// `room`: today's setup asks, to put its own app in.
pub fn remove(from: &Path, room: bool) -> Result<(), String> {
    let who = Identity::at(from)?;
    let local = super::local()?;
    let root = &Root(who.root(&local));
    let _turn = before::turn(&who, 90_000).ok_or("A setup of it is at work. Try again in a moment.")?;
    let _closed = stop(&who.id).ok_or_else(|| format!("{} is still running. Close it and try again.", who.name))?;
    // First: without it the app that comes in would fetch this one again.
    if room { before::makes_room(&who)? }
    // One that only waits for Microsoft's installer holds the file, and nothing else.
    end_own(&root.0.join(who.starter()));
    root.clear()?;
    let _ = std::fs::remove_file(root.0.join("starter.json"));
    if room { place::unlist(&who) } else { place::leave(&who, &root.0) }
    before::forget(&who, &local, !room);
    Ok(())
}

fn end_own(exe: &Path) {
    use windows::Win32::System::Threading::*;
    let own = super::known_path(exe);
    for (id, _) in super::running().unwrap_or_default().into_iter().filter(|(id, n)| *id != std::process::id() && exe.file_name().is_some_and(|e| e.to_string_lossy().eq_ignore_ascii_case(n))) {
        unsafe {
            let Ok(p) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_TERMINATE | PROCESS_SYNCHRONIZE, false, id).map(super::Handle) else { continue };
            let (mut buf, mut n) = ([0u16; 1024], 1024);
            if QueryFullProcessImageNameW(p.0, PROCESS_NAME_WIN32, windows::core::PWSTR(buf.as_mut_ptr()), &mut n).is_ok() && super::known_path(Path::new(&String::from_utf16_lossy(&buf[..n as usize]))) == own { let _ = TerminateProcess(p.0, 0); p.wait(5000); }
        }
    }
}

/// In a window of its own at the end of setup or when a page needs it.
pub fn web_view(quiet: bool) -> i32 {
    let done = crate::fetch::web().and_then(|w| {
        // Only a test has another address, and what comes from it must still be Microsoft's.
        match std::env::var("WOKE_WEB_VIEW_FROM") { Ok(from) => crate::runtime::ensure_from(&*w, &from), Err(_) => crate::runtime::ensure(&*w) }
    });
    match done {
        Ok(v) => { println!("Web view {v}"); 0 }
        Err(e) => {
            println!("{e}");
            if !quiet { say("Web pages in the app", &format!("Microsoft's web view (WebView2) isn't on this PC and couldn't be added:\n{e}\n\nThe price check and the loot filter work without it. Other windows need it: get it from\n{}", crate::runtime::PAGE), false); }
            3
        }
    }
}
