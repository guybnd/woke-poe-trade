//! The data files only the price check reads.

use serde::Deserialize;
use std::collections::{HashMap, HashSet};
use std::fmt;
use std::path::Path;
use woke_core::Game;

/// Which mods a kind of rare gear is bought for (wanted-mods.json).
#[derive(Debug, Clone, Default, Deserialize)]
pub struct WantedMods {
    pub wanted: Vec<String>,
    pub never: Vec<String>,
    /// Spawn weight share in %, by stat text.
    pub share: HashMap<String, f64>,
}

/// An eldritch tier: altar (0 Exarch, 1 Eater), rank, low, high, item class bits.
pub type ShownRow = (u8, f64, f64, f64, u32);

#[derive(Debug, Default)]
pub struct Tables {
    /// By kind of gear ("Helmet").
    pub wanted: HashMap<String, WantedMods>,
    /// Eldritch implicits by the number in their trade id.
    pub eldritch: HashMap<String, Vec<ShownRow>>,
    /// PoE 2's runes and soul cores that never leave their socket: the trade site doesn't count that socket.
    pub bound_augments: HashSet<String>,
}

/// The names in PoE 2's item-text.json whose own text says so.
fn bound_augments(data: &Path) -> Result<HashSet<String>, TableError> {
    #[derive(Deserialize)]
    struct Texts { stackables: HashMap<String, Text> }
    #[derive(Deserialize)]
    struct Text { help: Option<String> }
    // A few Legacy runes have an older text, two of them the lines of another that stays: the site counts those as staying too (listings of 31 Dec 2026).
    let texts: Texts = read(data, "poe2/item-text.json")?;
    let stays = |t: &Text| t.help.as_ref().is_some_and(|h| h.contains("cannot be retrieved or replaced"));
    let mut names: HashSet<String> = texts.stackables.into_iter().filter(|(name, t)| stays(t) || name.starts_with("Legacy of ")).map(|(name, _)| name).collect();
    // Our text of it still says it can be replaced; the site counts it as bound (listings of 31 Dec 2026).
    names.insert("Astrid's Creativity".into());
    Ok(names)
}

#[derive(Debug)]
pub struct TableError(pub String);
impl fmt::Display for TableError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for TableError {}

impl Tables {
    /// `data` is the app's `data` folder.
    pub fn load(data: &Path, game: Game) -> Result<Tables, TableError> {
        #[derive(Deserialize)]
        struct Wanted {
            poe1: HashMap<String, WantedMods>,
            poe2: HashMap<String, WantedMods>,
        }
        #[derive(Deserialize)]
        struct Implicits {
            shown: HashMap<String, Vec<ShownRow>>,
        }
        let wanted: Wanted = read(data, "wanted-mods.json")?;
        let implicits: Implicits = read(data, "implicit-sources.json")?;
        Ok(Tables {
            wanted: if game == Game::Poe2 { wanted.poe2 } else { wanted.poe1 },
            eldritch: implicits.shown,
            bound_augments: if game == Game::Poe2 { bound_augments(data)? } else { HashSet::new() },
        })
    }
}

pub(crate) fn read<T: for<'de> Deserialize<'de>>(folder: &Path, name: &str) -> Result<T, TableError> {
    let text = std::fs::read_to_string(folder.join(name)).map_err(|e| TableError(format!("{name}: {e}")))?;
    serde_json::from_str(&text).map_err(|e| TableError(format!("{name}: {e}")))
}
