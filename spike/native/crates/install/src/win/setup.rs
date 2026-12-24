//! What setup and the uninstaller do once their window is up. Both call the
//! starter for it, so there is one way in and one way out.
use super::{place, say, stop, watch};
use crate::identity::Identity;
use crate::layout::{Ready, Root};
use crate::pack::{Manifest, OnDisk, Watch, stage};
use std::path::Path;

/// `from`: a folder with `install.json`, the release's two files. Run by the
/// starter that came with them. The version in use is left alone until the new one is whole.
pub fn install(from: &Path) -> Result<Root, String> {
    let who = Identity::at(from)?;
    let local = super::local()?;
    let root = Root(who.root(&local));
    let m = Manifest::at(from)?;
    let v = m.version;
    std::fs::create_dir_all(&root.0).map_err(|e| crate::said("Couldn't make", &root.0, e))?;
    let first = !root.0.join("state.json").exists();
    {
        let _held = match root.hold_files()? {
            Some(h) => h,
            // The app is fetching an update: closing it stops that.
            None => { stop(&who.id); root.hold_files()?.ok_or("An update is being installed. Try again in a moment.")? }
        };
        // The same version again repairs it: its files may be the reason for setup.
        println!("Copying files");
        let into = root.incoming(v);
        let last = std::sync::atomic::AtomicU64::new(0);
        let told = |got: u64, all: u64| {
            let part = got * 10 / all.max(1);
            if last.swap(part, std::sync::atomic::Ordering::Relaxed) != part { println!("Copying files: {}%", part * 10) }
        };
        let done = stage(&m, &into, None, &mut OnDisk(from.join(&m.pack.name)), &Watch { stop: None, told: Some(&told) }).map_err(|e| e.to_string());
        if let Err(e) = done { let _ = std::fs::remove_dir_all(&into); return Err(e) }
        println!("Closing the running app");
        if !stop(&who.id) && root.state().current == Some(v) { return Err(format!("{} is still running. Close it and try again.", who.name)) }
        root.settle(&m)?;
    }
    let own = std::fs::read(std::env::current_exe().map_err(|e| e.to_string())?).map_err(|e| format!("Couldn't read setup's own starter: {e}"))?;
    if !std::fs::read(root.0.join(who.starter())).is_ok_and(|b| b == own) { watch::put_starter(&own, &root.0.join(who.starter()))? }
    crate::write_whole(&root.0.join("starter.json"), v.to_string().as_bytes())?;
    crate::write_whole(&root.0.join("install.json"), &std::fs::read(from.join("install.json")).map_err(|e| e.to_string())?)?;
    root.change(|s| {
        // The player chose this one, also when it is older or one they went back from.
        s.ready = (s.current != Some(v)).then_some(Ready { version: v, back: false });
        (s.skip, s.trying) = (None, None);
    })?;
    root.choose()?;
    // Setup itself says it's done, and a version put in by hand has nothing to be measured against.
    root.change(|s| s.note = None)?;
    println!("Adding shortcuts");
    place::list(&who, &root.0, v, m.bytes())?;
    if let Err(e) = place::shortcuts(&who, &root.0, first) { println!("{e}") }
    Ok(root)
}

/// The program goes, the player's own files stay.
pub fn remove(root: &Root) -> Result<(), String> {
    let who = Identity::at(&root.0)?;
    if !stop(&who.id) { return Err(format!("{} is still running. Close it and try again.", who.name)) }
    root.clear()?;
    let _ = std::fs::remove_file(root.0.join("starter.json"));
    place::leave(&who, &root.0);
    Ok(())
}

/// In a window of its own at the end of setup or when a page needs it.
pub fn web_view(root: &Root, quiet: bool) -> i32 {
    let done = crate::fetch::web().and_then(|w| {
        // Only a test has another address, and what comes from it must still be Microsoft's.
        match std::env::var("WOKE_WEB_VIEW_FROM") { Ok(from) => crate::runtime::ensure_from(&*w, &from, &root.0.join("incoming")), Err(_) => crate::runtime::ensure(&*w, &root.0.join("incoming")) }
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
