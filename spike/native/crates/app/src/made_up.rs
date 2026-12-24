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
        // As the app at play has it, with the folder its settings name.
        let disk = at_play(game, &named(game));
        add(&format!("{name} filters are written to"), disk.filters());
        if let Some(h) = disk.home() { add(&format!("{name} filters, the game's folder"), h) }
        for p in woke_background::log::looks_at(log) { add(&format!("{name} log"), p.into()) }
    }
    all
}

/// The filter folder in the settings, as they came over or were changed since.
fn named(game: Game) -> String {
    let saved: serde_json::Value = std::fs::read(crate::paths::kept().join("apt-data/config.json")).ok().and_then(|t| serde_json::from_slice(&t).ok()).unwrap_or_default();
    let w = saved["widgets"].as_array().and_then(|w| w.iter().find(|w| w["wmType"] == "woke-loot-filter").cloned()).unwrap_or_default();
    crate::overlay::loot_ties::page_of(&w, game == Game::Poe2)["folder"].as_str().unwrap_or("").into()
}
fn at_play(game: Game, named: &str) -> woke_filter_ui::Disk {
    let (own, loot) = if game == Game::Poe2 { (woke_setup::Game::Poe2, woke_loot::tuning::Game::Poe2) } else { (woke_setup::Game::Poe1, woke_loot::tuning::Game::Poe1) };
    woke_filter_ui::Disk::for_game(&crate::paths::kept(), loot, woke_setup::windows::places().documents.join("My Games").join(woke_setup::game::folder(own))).in_folder(Some(named))
}

/// `--try-folders`: takes the settings over, plays both games, and reads and
/// writes what the app does then, with no window and no game. The rest of a
/// start needs a screen that Wine hasn't.
#[cfg(feature = "test-build")]
fn try_folders(text: &mut String) {
    use serde_json::{Value, json};
    let (tell, mut words) = futures::channel::mpsc::unbounded();
    let host = crate::host::Host::new(tell, true, false);
    for (name, game) in [("PoE 1", Game::Poe1), ("PoE 2", Game::Poe2)] {
        host.play(game, None);
        // The game's settings file is read on a thread of its own.
        std::thread::sleep(std::time::Duration::from_secs(1));
        for (op, args) in [("game-files", Value::Null), ("game-binds", Value::Null), ("setup-game-logs", json!({})), ("game-log-tail", Value::Null), ("pob-list", Value::Null), ("setup-prefs", Value::Null), ("path-stat", json!({ "path": r"C:\GitHub\woke\native-data" }))] {
            *text += &format!("{name} {op}: {:?}\n", host.ask(op, &args));
        }
        // What the player's real places look like, by their names alone: nothing may read or write there.
        let own = woke_setup::game::folder(if game == Game::Poe2 { woke_setup::Game::Poe2 } else { woke_setup::Game::Poe1 });
        let user = PathBuf::from(std::env::var_os("USERPROFILE").unwrap_or_else(|| r"C:\Users\Public".into()));
        let games = user.join("Documents").join("My Games").join(own);
        let outside = [games.clone(), PathBuf::from(r"C:\GitHub\woke\native-data\loot"), crate::paths::kept().join("..").join("woke-native-spike")];
        let pc = woke_made_up::pc().unwrap();
        let from_settings = named(game);
        *text += &format!("{name} filter folder in the settings: {from_settings:?}\n");
        for folder in std::iter::once(from_settings).chain(outside.iter().map(|p| p.display().to_string())) {
            // Named in Settings, then in the filter's own settings file.
            let disk = at_play(game, &folder);
            let own_file = disk.dir.join("settings.json");
            let before = std::fs::read(&own_file).ok();
            let _ = std::fs::create_dir_all(&disk.dir).and_then(|_| std::fs::write(&own_file, json!({ "folder": folder }).to_string()));
            let loot = if game == Game::Poe2 { woke_loot::tuning::Game::Poe2 } else { woke_loot::tuning::Game::Poe1 };
            let again = woke_filter_ui::Disk::for_game(&crate::paths::kept(), loot, disk.home().unwrap());
            let _ = match before { Some(b) => std::fs::write(&own_file, b), None => std::fs::remove_file(&own_file) };
            for (which, disk) in [("Settings", disk), ("its own file", again)] {
                let wrote = woke_filter_ui::store::write_filter(&disk, "try-folders.filter", "Show\n", None, woke_filter_ui::before::place(true));
                let ok = pc.has(&disk.filters()) && wrote.is_ok() && disk.filters().join("try-folders.filter").is_file();
                *text += &format!("{} {name} filter with {folder:?} in {which} goes to {}: {wrote:?}\n", if ok { "OK  " } else { "BAD " }, disk.filters().display());
            }
        }
        for to in &outside {
            let wrote = woke_loot::files::write(to, "try-folders.filter", "Show\n");
            *text += &format!("{} {name} written straight to {}: {wrote:?}\n", if wrote.is_err() { "OK  " } else { "BAD " }, to.display());
            for args in [json!({ "dir": to }), json!({ "dir": "", "pobExe": to.join("Path of Building.exe") })] {
                *text += &format!("{name} pob-list with {args}: {}\n", format!("{:?}", host.ask("pob-list", &args)).chars().take(300).collect::<String>());
            }
        }
    }
    host.before_quit();
    while let Ok(w) = words.try_recv() { if let crate::host::Word::Log(l) = w { *text += &format!("log: {l}\n") } }
}

pub fn check(args: &[String]) {
    let Some(pc) = woke_made_up::pc() else { return };
    // For work on the app: they read the files they are given.
    #[cfg(feature = "test-build")]
    if let Some(a) = args.first().filter(|a| matches!(a.as_str(), "bench" | "draw" | "look" | "loot")) { woke_made_up::stop(&format!("it was started with {a}")) }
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
