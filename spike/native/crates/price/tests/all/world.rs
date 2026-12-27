//! The game data, once for all tests, and the items they read.
use flate2::read::GzDecoder;
use serde_json::Value;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use woke_core::{Game, GameData, ParsedItem, parse};
use woke_price::actions::{Edits, Panel, Tiers};
use woke_price::tables::Tables;
use woke_price::trade::search_body;
use woke_price::*;

pub fn root() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..") }
pub fn native() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../..") }
/// An item text of testing/fixtures.
pub fn text(file: &str) -> String { std::fs::read_to_string(root().join("testing/fixtures").join(file)).unwrap().replace('\r', "") }
/// The cases of a file in goldens/price.
pub fn lines(name: &str) -> impl Iterator<Item = Value> + use<> {
    let file = std::fs::File::open(native().join(format!("goldens/price/{name}.ndjson.gz"))).expect("goldens");
    BufReader::new(GzDecoder::new(file)).lines().map(|l| serde_json::from_str(&l.expect("line")).expect("json"))
}
/// 9 and 9.0 are one number.
pub fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(a), Value::Number(b)) => a.as_f64() == b.as_f64(),
        (Value::Array(a), Value::Array(b)) => a.len() == b.len() && a.iter().zip(b).all(|(a, b)| same(a, b)),
        (Value::Object(a), Value::Object(b)) => a.len() == b.len() && a.iter().all(|(k, v)| b.get(k).is_some_and(|w| same(v, w))),
        _ => a == b,
    }
}

pub struct World { pub data: GameData, pub tables: Tables, pub tiers: Tiers }
fn load(game: Game) -> World {
    let public = root().join("renderer/public");
    World { data: GameData::load(&public, game).unwrap(), tables: Tables::load(&public.join("data"), game).unwrap(), tiers: Tiers::load(&public.join("data"), game).unwrap() }
}
pub static ONE: LazyLock<World> = LazyLock::new(|| load(Game::Poe1));
pub static TWO: LazyLock<World> = LazyLock::new(|| load(Game::Poe2));

/// An item's price check as it opens, and the clicks in it.
pub struct Open { pub w: &'static World, pub item: ParsedItem, pub preset: FilterPreset, pub edits: Edits }
impl Open {
    pub fn of(w: &'static World, file: &str) -> Open {
        let item = parse(&w.data, &text(file)).unwrap();
        let made = create_presets(&w.data, &w.tables, &item, &Options::new("Standard")).unwrap();
        let preset = made.presets.into_iter().find(|p| p.id == made.active).unwrap();
        Open { w, item, preset, edits: Edits::default() }
    }
    pub fn panel(&mut self) -> Panel<'_> { Panel::open(&self.w.data, &self.w.tables, Some(&self.w.tiers), &self.item, &mut self.preset, &mut self.edits) }
    pub fn id(&self, at: usize) -> RowId { self.preset.stats[at].head().id }
    pub fn row(&self, at: usize) -> &StatFilter { self.preset.stats[at].head() }
    pub fn min(&self, at: usize) -> Option<f64> { self.row(at).roll.as_ref().and_then(|r| r.min) }
    /// Which rows are ticked.
    pub fn ticked(&self) -> Vec<usize> { (0..self.preset.stats.len()).filter(|&i| !self.row(i).disabled && self.row(i).hidden.is_none()).collect() }
    pub fn query(&self) -> Value { search_body(&self.w.data, &self.preset.filters, &self.preset.stats).unwrap()["query"].take() }
}
