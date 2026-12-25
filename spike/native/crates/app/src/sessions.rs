//! What Sessions needs of the rest of the app: the game's own data.
use crate::items;
use std::path::PathBuf;
use std::sync::Arc;
use woke_core::GameData;
use woke_net::prices::book::PriceBook;
use woke_play::areas::Table;
use woke_price::maps::poe2::WaystoneMods;
use woke_sessions::feature::Outside;
use woke_sessions::sales::Sold;
use woke_settings::Game;

/// `root`: where that game's data is.
pub struct Asks { pub root: fn(Game) -> PathBuf }
impl Asks { fn read(&self, file: &str) -> Option<Vec<u8>> { std::fs::read((self.root)(Game::Poe2).join("data/poe2").join(file)).ok() } }
impl Outside for Asks {
    fn data(&self, game: Game) -> Option<Arc<GameData>> { items::of(game, self.root) }
    fn areas(&self) -> Option<Table> { Table::read(&self.read("areas.json")?).ok() }
    fn waystones(&self) -> Option<Arc<WaystoneMods>> { WaystoneMods::read(&self.read("waystone-mods.json")?).ok().map(Arc::new) }
    /// Net worth keeps and prices them.
    fn sold(&self, _: &str, _: &PriceBook) -> Option<Vec<Sold>> { None }
}
