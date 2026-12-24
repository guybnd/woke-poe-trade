//! A test build's own look at itself (crates/made-up): every folder of the
//! player's that any part of the app would use, asked of that part. One that
//! isn't made up ends the app before its first window. What came out is in
//! `test-build.txt` in its data folder, for the one who tries it out.
use std::path::PathBuf;
use woke_core::Game;

fn everywhere() -> Vec<(String, PathBuf)> {
    use woke_pob::launch::Desk;
    let mut all = vec![("own files".to_string(), crate::paths::kept())];
    let mut add = |what: &str, p: PathBuf| all.push((what.into(), p));
    add("settings of the app you had", woke_setup::windows::todays_folder().unwrap_or_default());
    let at = woke_setup::windows::places();
    add("Documents", at.documents.clone());
    add("your folder", at.home);
    let pob = woke_pob::launch::Windows;
    add("Path of Building, Documents", pob.documents());
    for p in pob.programs() { add("Path of Building, program", p) }
    for f in [&woke_pob::launch::POE1, &woke_pob::launch::POE2] {
        if let Some(p) = woke_pob::launch::find(&pob, f, None) { add("Path of Building", p) }
    }
    for (name, game, log) in [("PoE 1", Game::Poe1, woke_background::Game::Poe1), ("PoE 2", Game::Poe2, woke_background::Game::Poe2)] {
        let own = woke_setup::game::folder(if game == Game::Poe2 { woke_setup::Game::Poe2 } else { woke_setup::Game::Poe1 });
        add(&format!("{name} settings and filters"), at.documents.join("My Games").join(own));
        let disk = crate::loot::disk(game);
        add(&format!("{name} filters are written to"), disk.filters());
        if let Some(h) = disk.home() { add(&format!("{name} filters, the game's folder"), h) }
        for p in woke_background::log::looks_at(log) { add(&format!("{name} log"), p.into()) }
    }
    all
}

/// `--try-folders`: takes the settings over, plays both games, and reads and
/// writes what the app does then, with no window and no game. The rest of a
/// start needs a screen that Wine hasn't.
#[cfg(feature = "test-build")]
fn try_folders(text: &mut String) {
    use serde_json::{Value, json};
    let (tell, mut words) = futures::channel::mpsc::unbounded();
    let host = crate::host::Host::new(tell, true);
    for (name, game) in [("PoE 1", Game::Poe1), ("PoE 2", Game::Poe2)] {
        host.play(game, None);
        // The game's settings file is read on a thread of its own.
        std::thread::sleep(std::time::Duration::from_secs(1));
        for (op, args) in [("game-files", Value::Null), ("game-binds", Value::Null), ("setup-game-logs", json!({})), ("game-log-tail", Value::Null), ("pob-list", Value::Null), ("setup-prefs", Value::Null), ("path-stat", json!({ "path": r"C:\GitHub\woke\native-data" }))] {
            *text += &format!("{name} {op}: {:?}\n", host.ask(op, &args));
        }
        let (at, own) = (woke_setup::windows::places().documents.join("My Games"), woke_setup::game::folder(if game == Game::Poe2 { woke_setup::Game::Poe2 } else { woke_setup::Game::Poe1 }));
        let loot = if game == Game::Poe2 { woke_loot::tuning::Game::Poe2 } else { woke_loot::tuning::Game::Poe1 };
        for (which, disk) in [("own folder", crate::loot::disk(game)), ("the game's folder", woke_filter_ui::Disk::for_game(&crate::paths::kept(), loot, at.join(own)))] {
            let wrote = woke_filter_ui::store::write_filter(&disk, "try-folders.filter", "Show\n", None);
            *text += &format!("{name} filter into the {which}, {}: {wrote:?}\n", disk.filters().display());
        }
    }
    host.before_quit();
    while let Ok(w) = words.try_recv() { if let crate::host::Word::Log(l) = w { *text += &format!("log: {l}\n") } }
}

pub fn check(args: &[String]) {
    let Some(pc) = woke_made_up::pc() else { return };
    let all = everywhere();
    let real: Vec<_> = all.iter().filter(|(_, p)| !pc.has(p)).collect();
    let mut text = format!("{}\nstarted {} with {args:?}\n\n", woke_made_up::MARK, woke_pages::time::iso(woke_pages::time::now_ms()));
    for (what, p) in &all { text += &format!("{}  {what}: {}\n", if pc.has(p) { "own " } else { "REAL" }, p.display()) }
    text += &format!("\n{}\n", if real.is_empty() { "All of them are the test build's own." } else { "NOT all of them are the test build's own: it didn't start." });
    let wrote = std::fs::create_dir_all(&pc.data).and_then(|_| std::fs::write(pc.data.join("test-build.txt"), text));
    #[cfg(feature = "test-build")]
    if let Some((what, p)) = real.first() { woke_made_up::stop(&format!("{what} would be {}", p.display())) }
    if let Err(e) = wrote { eprintln!("test-build.txt: {e}") }
    #[cfg(feature = "test-build")]
    if args.iter().any(|a| a == "--try-folders") {
        let mut text = String::new();
        try_folders(&mut text);
        let _ = std::fs::write(pc.data.join("try-folders.txt"), text);
        std::process::exit(0)
    }
}
