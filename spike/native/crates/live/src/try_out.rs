//! Whether new data does what the app's own does, before anything uses it. The
//! hashes only say the files came through as they were published; these say this
//! app can read them.
use serde_json::Value;
use std::collections::HashSet;
use std::fs;
use std::path::Path;
use woke_core::data::StatOrGroup;
use woke_core::{BaseType, Game, GameData, Namespace, parse};
use woke_net::related::tips::Tips;
use woke_pages::live_data::{POE2, SHARED};
use woke_price::actions::Tiers;
use woke_price::filters::{Options, create_presets};
use woke_price::tables::Tables;

/// The item each game's first unseen check draws.
pub const SAMPLES: [&str; 2] = [include_str!("../../app/src/warm-poe1.txt"), include_str!("../../app/src/warm-poe2.txt")];

type Tried = Result<(), String>;

/// Most of what the app's own data has is still there.
fn most(what: &str, own: &HashSet<String>, new: &HashSet<String>) -> Tried {
    let kept = own.iter().filter(|n| new.contains(*n)).count();
    if new.is_empty() || kept * 2 < own.len() { return Err(format!("only {kept} of {} {what} are left", own.len())) }
    Ok(())
}
/// What reads as the app reads it, and what is there but doesn't.
#[derive(Default)]
struct Names { good: HashSet<String>, bad: HashSet<String> }
impl Names {
    fn put(&mut self, name: String, good: bool) { if good { self.good.insert(name) } else { self.bad.insert(name) }; }
    /// A line this app can't read is an item it doesn't know. One it could read before is a loss.
    fn check(&self, what: &str, own: &Names) -> Tried {
        most(what, &own.good, &self.good)?;
        if let Some(lost) = own.good.iter().find(|n| self.bad.contains(*n)) { return Err(format!("{lost} no longer reads")) }
        if self.bad.len() * 100 > self.good.len() { return Err(format!("{} {what} don't read", self.bad.len())) }
        Ok(())
    }
}
fn lines(root: &Path, game: Game, file: &str) -> Result<String, String> {
    let file = root.join(if game == Game::Poe2 { "data/poe2/en" } else { "data/en" }).join(file);
    fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))
}
fn items(root: &Path, game: Game) -> Result<Names, String> {
    let mut out = Names::default();
    for line in lines(root, game, "items.ndjson")?.lines() {
        let read = serde_json::from_str::<BaseType>(line);
        let name = match &read {
            Ok(i) => format!("{}::{}", i.namespace.as_str(), i.ref_name),
            Err(_) => { let v: Value = serde_json::from_str(line).map_err(|e| format!("items: {e}"))?; format!("{}::{}", v["namespace"].as_str().unwrap_or(""), v["refName"].as_str().unwrap_or("")) }
        };
        out.put(name, read.is_ok());
    }
    Ok(out)
}
fn stats(root: &Path, game: Game, data: &GameData) -> Result<Names, String> {
    let mut out = Names::default();
    for line in lines(root, game, "stats.ndjson")?.lines() {
        let v: Value = serde_json::from_str(line).map_err(|e| format!("stats: {e}"))?;
        let all = match v["stats"].as_array() { Some(group) => group.iter().collect(), None => vec![&v] };
        for ref_ in all.iter().filter_map(|s| s["ref"].as_str()) { out.put(ref_.into(), data.stat_by_ref(ref_).is_some()) }
    }
    Ok(out)
}
/// Every pseudo stat ("+#% total Elemental Resistance"): the code asks for these by name.
fn pseudo(data: &GameData, refs: &HashSet<String>) -> HashSet<String> {
    refs.iter().filter(|r| match data.stat_by_ref(r) {
        Some(StatOrGroup::Stat(s)) => s.trade.ids.has("pseudo"),
        Some(StatOrGroup::Group(g)) => g.stats.iter().any(|s| s.trade.ids.has("pseudo")),
        None => false,
    }).cloned().collect()
}

/// `root` in place of the app's own data, `own`.
pub fn try_out(root: &Path, own: &Path, game: Game) -> Tried {
    let poe2 = game == Game::Poe2;
    let (was, now) = (GameData::load(own, game).map_err(|e| format!("the app's own data: {e}"))?, GameData::load(root, game).map_err(|e| e.to_string())?);
    // Items and stats, as today's app checks them, and that none is lost.
    let has = |name: &str| now.items_by_ref(Namespace::Item, name).is_some_and(|i| !i.is_empty());
    match (poe2, has("Map"), has("Divine Orb")) {
        (true, true, _) => return Err("this is PoE 1 data".into()),
        (true, _, false) => return Err("no Divine Orb".into()),
        (false, false, _) => return Err("no Map".into()),
        _ => {}
    }
    items(root, game)?.check("items", &items(own, game)?)?;
    let (new, old) = (stats(root, game, &now)?, stats(own, game, &was)?);
    new.check("stats", &old)?;
    // PoE 2 has none.
    let asked = pseudo(&now, &new.good);
    if let Some(lost) = pseudo(&was, &old.good).iter().find(|r| !asked.contains(*r)) { return Err(format!("no stat {lost}")) }

    // The rest: JSON of the same shape.
    for name in if poe2 { POE2 } else { SHARED } {
        let read = |root: &Path| fs::read(root.join("data").join(name)).ok().and_then(|b| serde_json::from_slice::<Value>(&b).ok());
        // Not in this app: nothing reads it.
        let Some(old) = read(own) else { continue };
        let new = read(root).ok_or_else(|| format!("{name} doesn't read"))?;
        let same = match (&old, &new) {
            (Value::Object(o), Value::Object(n)) => o.keys().filter(|k| n.contains_key(*k)).count() * 2 >= o.len(),
            (Value::Array(o), Value::Array(n)) => o.is_empty() || !n.is_empty(),
            _ => false,
        };
        if !same { return Err(format!("{name} is something else")) }
    }

    // And everything that reads them, as it does over the game.
    let data = root.join("data");
    let tables = Tables::load(&data, game).map_err(|e| e.to_string())?;
    Tiers::load(&data, game).map_err(|e| e.to_string())?;
    let kind = if poe2 { woke_loot::tuning::Game::Poe2 } else { woke_loot::tuning::Game::Poe1 };
    let filter = |root: &Path| woke_loot::GameTables::load(root.parent().unwrap_or(root), kind);
    // A copy of the app without the loot filter's own tables can't lose them.
    if let Ok(old) = filter(own) {
        let new = filter(root).map_err(|e| format!("loot filter: {e}"))?;
        if new.rows.len() * 2 < old.rows.len() || old.names.is_some() != new.names.is_some() { return Err("the loot filter's lists are short".into()) }
    }
    if !poe2 { woke_loot::dust::Table::load(root).map_err(|e| format!("dust: {e}"))?; }
    let (old, new) = (Tips::load(own, &was), Tips::load(root, &now));
    let short = |old: usize, new: usize| new * 2 < old;
    if short(old.uniques.len(), new.uniques.len()) || short(old.poe2.len(), new.poe2.len()) || short(old.items.len(), new.items.len()) || short(old.tiers.len(), new.tiers.len()) || short(old.vestigial.len(), new.vestigial.len()) || short(old.vaults.len(), new.vaults.len()) || old.drops.is_some() != new.drops.is_some() {
        return Err("item texts don't read".into())
    }
    if poe2 && woke_net::prices::poe2::read_groups(&data).is_empty() { return Err("no exchange groups".into()) }

    // A real item, all the way to its search.
    let rows = |data: &GameData, tables: &Tables| -> Result<usize, String> {
        let item = parse(data, &SAMPLES[usize::from(poe2)].replace('\r', "")).map_err(|e| format!("an item doesn't read: {}", e.as_str()))?;
        let made = create_presets(data, tables, &item, &Options::new("Standard")).map_err(|e| format!("a price check fails: {e}"))?;
        Ok(made.presets.iter().map(|p| p.stats.len()).sum())
    };
    let own_tables = Tables::load(&own.join("data"), game).map_err(|e| e.to_string())?;
    // One the app's own data doesn't know can't be lost.
    if let Ok(least) = rows(&was, &own_tables) && rows(&now, &tables)? < least { return Err("an item's mods don't read".into()) }
    Ok(())
}
