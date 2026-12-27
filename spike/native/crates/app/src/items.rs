//! Each game's items and mods for the features, as long as the overlay has them.
use crate::host::lock;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, Weak};
use woke_core::GameData;
use woke_settings::Game;

static DATA: Mutex<[Weak<GameData>; 2]> = Mutex::new([Weak::new(), Weak::new()]);
pub fn are(data: &Arc<GameData>) { lock(&DATA)[usize::from(data.is_poe2())] = Arc::downgrade(data) }
/// Read again for a question when no game runs: the overlay lets go of them then.
pub fn of(game: Game, root: fn(Game) -> PathBuf) -> Option<Arc<GameData>> {
    let had = lock(&DATA)[usize::from(game == Game::Poe2)].upgrade();
    had.or_else(|| {
        let data = Arc::new(GameData::load(&root(game), if game == Game::Poe2 { woke_core::Game::Poe2 } else { woke_core::Game::Poe1 }).ok()?);
        // The next question finds it while a look-up still holds it.
        are(&data);
        Some(data)
    })
}
