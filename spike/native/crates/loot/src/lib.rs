//! The loot filter generator: a config, prices and the game's tables give the
//! filter file's text, byte for byte as today's app writes it.
//!
//! Nothing here draws, talks to Windows or keeps state between calls: the
//! game, the tuning, the prices and the clock are all passed in.

pub use arcstr::ArcStr as Str;
#[doc(hidden)]
pub use arcstr::literal as l;

pub mod doc;
pub mod flask_weights;
pub mod id_mods;
pub mod items;
pub mod js;
pub mod keys;
pub mod own_base;
pub mod pairs;
pub mod ranks;
pub mod tables;
pub mod tables_gen;
pub mod tuning;
pub mod weight_settings;
pub mod weights;

use std::path::Path;
use tuning::{Game, Tuning, TuningId};

/// One game's tables, loaded once and shared by every build.
pub struct GameTables {
    pub game: Game,
    pub items: items::Items,
    pub ranks: ranks::Ranks,
    pub facts: ranks::BaseFacts,
}

impl GameTables {
    /// `renderer`: the app's renderer folder; its data files are read as they are.
    pub fn load(renderer: &Path, game: Game) -> std::io::Result<GameTables> {
        let public = renderer.join("public");
        let src = renderer.join("src/web/woke/loot-filter");
        let (ranks, facts) = ranks::load(&src, game)?;
        Ok(GameTables { game, items: items::Items::load(&public, game)?, ranks, facts })
    }
    pub fn ctx(&self, tuning: TuningId) -> Ctx<'_> {
        Ctx { tables: self, tuning: tuning.get(), tuning_id: tuning }
    }
}

/// What every step of a build reads.
#[derive(Clone, Copy)]
pub struct Ctx<'a> {
    pub tables: &'a GameTables,
    pub tuning: &'static Tuning,
    pub tuning_id: TuningId,
}
impl Ctx<'_> {
    pub fn poe2(&self) -> bool {
        self.tables.game == Game::Poe2
    }
}
impl std::ops::Deref for Ctx<'_> {
    type Target = GameTables;
    fn deref(&self) -> &GameTables {
        self.tables
    }
}
impl GameTables {
    /// The filter's class name for a gear base, None for anything else.
    pub fn gear_class(&self, name: &str) -> Option<Str> {
        self.items.get(items::Ns::Item, name)?.class.clone()
    }
}
