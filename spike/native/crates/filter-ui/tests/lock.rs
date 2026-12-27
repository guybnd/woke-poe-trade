//! A filter folder named in the settings, in a test build and in a usual one:
//! `cargo test -p woke-filter-ui --test lock`, and again with `--features woke-made-up/on`.
use std::path::PathBuf;
use woke_filter_ui::Disk;
use woke_filter_ui::store::write_filter;
use woke_loot::tuning::Game;

#[test]
fn a_folder_named_in_the_settings() {
    woke_made_up::begin();
    let real: PathBuf = std::env::temp_dir().join(format!("woke-real-{}", std::process::id()));
    let place = || woke_filter_ui::before::place(true);
    for (game, own, dir) in [(Game::Poe1, "Path of Exile", "poe1"), (Game::Poe2, "Path of Exile 2", "poe2")] {
        let theirs = real.join("Documents/My Games").join(own);
        std::fs::create_dir_all(&theirs).unwrap();
        std::fs::write(theirs.join("mine.filter"), "Show # mine").unwrap();
        // A test build's own; for a usual one any other folder.
        let (kept, home) = woke_made_up::pc().map_or((real.join("kept"), real.join("game").join(own)), |pc| (pc.data.clone(), pc.documents.join("My Games").join(own)));
        std::fs::create_dir_all(&home).unwrap();
        std::fs::create_dir_all(kept.join("loot").join(dir)).unwrap();
        let named = theirs.to_str().unwrap();
        std::fs::write(kept.join("loot").join(dir).join("settings.json"), serde_json::json!({ "folder": named }).to_string()).unwrap();
        let disk = Disk::for_game(&kept, game, home.clone());
        for disk in [disk.clone(), disk.in_folder(Some(named))] {
            let wrote = write_filter(&disk, "mine.filter", "Show # ours", None, place());
            assert!(wrote.is_ok(), "{wrote:?}");
            if woke_made_up::TEST {
                assert_eq!(disk.filters(), home);
                assert_eq!(std::fs::read_to_string(theirs.join("mine.filter")).unwrap(), "Show # mine");
                assert_eq!(std::fs::read_dir(&theirs).unwrap().count(), 1);
                assert!(woke_loot::files::write(&theirs, "mine.filter", "Show # ours").is_err());
            } else {
                assert_eq!(disk.filters(), theirs);
                assert_eq!(std::fs::read_to_string(theirs.join("mine.filter")).unwrap(), "Show # ours");
            }
        }
        // The game's own folder, made a link to the real one while the app runs.
        #[cfg(unix)]
        if woke_made_up::TEST {
            std::fs::remove_dir_all(&home).unwrap();
            std::os::unix::fs::symlink(&theirs, &home).unwrap();
            assert!(woke_loot::files::write(&home, "mine.filter", "Show # ours").is_err());
            assert_eq!(std::fs::read_to_string(theirs.join("mine.filter")).unwrap(), "Show # mine");
        }
    }
    std::fs::remove_dir_all(real).unwrap();
    if let Some(pc) = woke_made_up::pc() { std::fs::remove_dir_all(pc.root.parent().unwrap()).unwrap() }
}
