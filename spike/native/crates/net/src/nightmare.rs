//! What a Nightmare Map is worth in each of the five Tier 17 maps it can open,
//! and the Templar Vault each one spawns. The game publishes no rates: every
//! share here is an estimate, as in today's Boss runs, until the player's own
//! numbers there or their kill log say better.
use crate::prices::book::{PriceBook, Query, Row};
use crate::prices::variable::is_variable;
use crate::prices::trust::{graph_gaps, thin_mark};
use serde::{Deserialize, Deserializer};
use serde_json::Value;
use std::collections::HashMap;

pub const MAP: &str = "Nightmare Map";
/// poe.ninja's names, without " Fragment".
pub const FRAGMENTS: [&str; 10] =
    ["Reality", "Awakening", "Decaying", "Blazing", "Devouring", "Cosmic", "Synthesising", "Lonely", "Traumatic", "Reverent"];
pub const PER_KILL: f64 = 2.;
const FAVOURED_SHARE: f64 = 0.8;
const UNIQUE_CHANCE: f64 = 0.05;

struct Map {
    /// Boss runs' name for it.
    id: &'static str,
    name: &'static str,
    short: &'static str,
    favoured: &'static [&'static str],
    unique: &'static str,
    /// Its favoured fragments' uber boss, by which its vault is found.
    boss: &'static str,
}
const MAPS: [Map; 5] = [
    Map { id: "nightmare-abomination", name: "Abomination", short: "Abom", favoured: &["Reality", "Awakening"], unique: "Malachai's Mark", boss: "The Maven" },
    Map { id: "nightmare-citadel", name: "Citadel", short: "Citadel", favoured: &["Cosmic", "Synthesising"], unique: "Manastorm", boss: "The Shaper" },
    Map { id: "nightmare-fortress", name: "Fortress", short: "Fortress", favoured: &["Decaying", "Synthesising"], unique: "Yoke of Suffering", boss: "Uber Elder" },
    Map { id: "nightmare-sanctuary", name: "Sanctuary", short: "Sanct", favoured: &["Traumatic", "Reverent", "Lonely"], unique: "The Dark Seer", boss: "Incarnation of Fear" },
    Map { id: "nightmare-ziggurat", name: "Ziggurat", short: "Zigg", favoured: &["Devouring", "Blazing"], unique: "Wraithlord", boss: "The Eater of Worlds" },
];

// ---- vaults ----

#[derive(Clone, Debug, Deserialize)]
pub struct RewardItem { pub name: String, #[serde(default)] pub variant: Option<String> }
#[derive(Clone, Debug, Deserialize)]
pub struct Reward {
    pub text: String,
    pub kind: String,
    #[serde(default)]
    pub rare: bool,
    #[serde(default)]
    pub items: Vec<RewardItem>,
    #[serde(default)]
    pub qty: Option<f64>,
    /// An item whose picture stands for an unpriced reward.
    #[serde(default)]
    pub icon: Option<String>,
}
#[derive(Clone, Debug, Deserialize)]
pub struct Vault { pub id: String, pub name: String, pub quadrant: String, pub bosses: Vec<String>, pub rewards: Vec<Reward> }
#[derive(Clone, Debug, Default, Deserialize)]
pub struct Vaults { pub vaults: Vec<Vault> }
impl Vaults {
    pub fn read(json: &[u8]) -> Result<Vaults, serde_json::Error> { serde_json::from_slice(json) }
    fn of(&self, map: &Map) -> Option<&Vault> { self.vaults.iter().find(|v| v.bosses.iter().any(|b| b == map.boss)) }
}
impl Vault {
    pub fn short(&self) -> &str { self.name.strip_suffix(" Vault").unwrap_or(&self.name) }
}

type PriceOf<'a> = &'a dyn Fn(&str, Option<&str>) -> Option<f64>;

/// The mean of what poe.ninja prices among its items, times how many.
pub fn reward_price(r: &Reward, price: PriceOf) -> Option<f64> {
    let each: Vec<f64> = r.items.iter().filter_map(|i| price(&i.name, i.variant.as_deref())).collect();
    (!each.is_empty()).then(|| each.iter().sum::<f64>() / each.len() as f64 * r.qty.unwrap_or(1.))
}

/// The expected best of four offers; a rare one is a tenth as likely.
pub fn typical(v: &Vault, price: PriceOf) -> Option<f64> {
    let pool: Vec<(f64, f64)> = v.rewards.iter().map(|r| (reward_price(r, price).unwrap_or(0.), if r.rare { 0.1 } else { 1. })).collect();
    if pool.iter().all(|p| p.0 == 0.) { return None }
    let total: f64 = pool.iter().map(|p| p.1).sum();
    let mut values: Vec<f64> = pool.iter().map(|p| p.0).collect();
    values.sort_by(f64::total_cmp);
    values.dedup();
    let (mut ev, mut before) = (0., 0.);
    for x in values {
        let at_most: f64 = pool.iter().filter(|p| p.0 <= x).map(|p| p.1).sum::<f64>() / total;
        let cdf = at_most.powi(4);
        ev += x * (cdf - before);
        before = cdf;
    }
    Some(ev)
}

// ---- prices by name alone ----

/// Whatever it is listed under: the variant asked for, else its plain row, else its cheapest variant.
pub fn price_of(book: &PriceBook, name: &str, variant: Option<&str>) -> Option<f64> { row_of(book, name, variant).map(|r| r.chaos) }
fn spaces(book: &PriceBook) -> Vec<&'static str> {
    let mut out: Vec<&'static str> = vec![];
    for b in &book.blocks { if !out.contains(&b.ns) { out.push(b.ns) } }
    out
}
fn row_of(book: &PriceBook, name: &str, variant: Option<&str>) -> Option<Row> {
    let spaces = spaces(book);
    let find = |v: Option<&str>| spaces.iter().find_map(|ns| book.find(&Query::new(ns, name, v))).map(|f| f.row);
    if variant.is_some() && let Some(r) = find(variant) { return Some(r) }
    find(None).or_else(|| spaces.iter().flat_map(|ns| book.variants(ns, name)).min_by(|a, b| a.chaos.total_cmp(&b.chaos)))
}
/// Its plain row and its variants.
fn all_rows(book: &PriceBook, name: &str) -> Vec<Row> {
    spaces(book).iter().flat_map(|ns| book.find(&Query::new(ns, name, None)).map(|f| f.row).into_iter().chain(book.variants(ns, name))).collect()
}

// ---- what the player set in Boss runs ----

/// This many logged kills beat the estimates.
const OWN_KILLS: usize = 5;

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct KillDrop { pub name: String, #[serde(default)] pub variant: Option<String>, #[serde(default)] pub qty: f64 }
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Kill { #[serde(default)] pub drops: Vec<KillDrop> }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PriceMode { Unid, Min, Median, Custom }

/// A part of the settings, or nothing where it isn't as it should be.
fn lenient<'de, D: Deserializer<'de>, T: serde::de::DeserializeOwned + Default>(d: D) -> Result<T, D::Error> {
    Ok(serde_json::from_value(Value::deserialize(d)?).unwrap_or_default())
}

/// Boss runs' settings that change what a map is worth, by the map's id there.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct BossRuns {
    /// Fragments a kill.
    #[serde(deserialize_with = "lenient")]
    nightmare_frags: Option<f64>,
    /// Typed chances (0 to 1), by drop. They win over everything.
    #[serde(deserialize_with = "lenient")]
    rates: HashMap<String, HashMap<String, f64>>,
    /// Drops the player added.
    #[serde(deserialize_with = "lenient")]
    extra_drops: HashMap<String, Vec<KillDrop>>,
    #[serde(deserialize_with = "lenient")]
    kills: HashMap<String, Vec<Kill>>,
    /// Switched off or on by hand.
    #[serde(deserialize_with = "lenient")]
    drop_toggles: HashMap<String, HashMap<String, bool>>,
    #[serde(deserialize_with = "lenient")]
    price_modes: HashMap<String, PriceMode>,
    #[serde(deserialize_with = "lenient")]
    custom_prices: HashMap<String, f64>,
    /// A thin market's price counts as nothing.
    #[serde(deserialize_with = "lenient")]
    skip_thin: bool,
}
impl BossRuns {
    /// The window as saved. PoE 1's: PoE 2 has no Nightmare Maps.
    pub fn read(widget: &Value) -> BossRuns { BossRuns::deserialize(widget).unwrap_or_default() }
    fn per_kill(&self) -> f64 { self.nightmare_frags.filter(|n| n.is_finite() && *n > 0.).unwrap_or(PER_KILL) }

    /// What a drop counts for.
    fn price(&self, name: &str, variant: Option<&str>, added: bool, shop: &Shop) -> Option<f64> {
        let custom = self.custom_prices.get(name).copied();
        let mode = self.price_modes.get(name).copied().or((added && is_variable(name, false)).then_some(PriceMode::Unid));
        match mode {
            None => custom.or_else(|| (shop.price)(name, variant).map(|(c, thin)| if thin && self.skip_thin { 0. } else { c })),
            Some(PriceMode::Custom) if custom.is_some() => custom,
            // Nobody has seen its roll: poe.ninja's one price for it would be a guess.
            Some(PriceMode::Unid) => None,
            Some(mode) => {
                let all = (shop.copies)(name);
                let mut each: Vec<f64> = all.iter().filter(|c| !(self.skip_thin && c.1)).map(|c| c.0).collect();
                each.sort_by(f64::total_cmp);
                let half = each.len() / 2;
                match (each.first(), mode) {
                    (None, _) => (self.skip_thin && !all.is_empty()).then_some(0.),
                    (Some(least), PriceMode::Min) => Some(*least),
                    _ => Some(if each.len() % 2 == 1 { each[half] } else { (each[half - 1] + each[half]) / 2. }),
                }
            }
        }
    }
}

/// Where the prices come from, each in chaos and whether its market is thin.
struct Shop<'a> { price: &'a dyn Fn(&str, Option<&str>) -> Option<(f64, bool)>, copies: &'a dyn Fn(&str) -> Vec<(f64, bool)> }

/// One drop of a map: copies a kill, and what they are worth.
struct Drop { name: String, copies: f64, estimate: bool, price: Option<f64>, counts: bool }

/// Every drop of a map: the ten fragments, its unique, then what the player added or logged.
fn drops_of(map: &Map, mine: &BossRuns, shop: &Shop) -> Vec<Drop> {
    let typed = mine.rates.get(map.id);
    let toggles = mine.drop_toggles.get(map.id);
    let kills = mine.kills.get(map.id).map_or(&[][..], |k| k);
    let logged = |name: &str| kills.iter().flat_map(|k| &k.drops).filter(|d| d.name == name).map(|d| d.qty).fold(0., |all, n| all + n) / kills.len() as f64;
    let one = |name: String, variant: Option<&str>, estimate: Option<f64>| {
        let copies = match typed.and_then(|t| t.get(&name)) {
            Some(n) => Some((*n, false)),
            None if kills.len() >= OWN_KILLS => Some((logged(&name), false)),
            // Above one copy today's app rounds what is past the chance.
            None => estimate.map(|n| (if n > 1. { (n * 100.).round() / 100. } else { n }, true)),
        };
        let price = mine.price(&name, variant, estimate.is_none(), shop);
        let counts = toggles.and_then(|t| t.get(&name)).copied().unwrap_or(true);
        Drop { copies: copies.map_or(0., |c| c.0), estimate: copies.is_some_and(|c| c.1), price, counts, name }
    };
    let mut out: Vec<Drop> = FRAGMENTS.iter().map(|f| one(format!("{f} Fragment"), None, Some(copies(map, f, mine.per_kill())))).collect();
    out.push(one(map.unique.into(), None, Some(UNIQUE_CHANCE)));
    let added = mine.extra_drops.get(map.id).into_iter().flatten().chain(kills.iter().flat_map(|k| &k.drops));
    for d in added { if !out.iter().any(|o| o.name == d.name) { out.push(one(d.name.clone(), d.variant.as_deref(), None)) } }
    out
}

// ---- the strip ----

#[derive(Clone, Debug, PartialEq)]
pub struct Column {
    pub name: &'static str,
    pub short: &'static str,
    pub unique: &'static str,
    pub unique_price: Option<f64>,
    /// Copies of it a kill in %, and whether that is an estimate.
    pub unique_share: (String, bool),
    /// An index into `Facts::vaults`.
    pub vault: Option<usize>,
    pub loot: f64,
    /// `None` without a price for the map.
    pub profit: Option<f64>,
}
impl Column {
    pub fn worth(&self) -> f64 { self.profit.unwrap_or(self.loot) }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Fragment { pub short: &'static str, pub price: Option<f64>, pub cells: Vec<Cell> }
/// Copies a kill in %, whether the boss favours it, and whether it is an estimate.
#[derive(Clone, Debug, PartialEq)]
pub struct Cell { pub share: String, pub favoured: bool, pub estimate: bool }
#[derive(Clone, Debug)]
pub struct RewardRow { pub reward: Reward, pub price: Option<f64> }
#[derive(Clone, Debug)]
pub struct VaultBlock { pub id: String, pub name: String, pub short: String, pub quadrant: String, pub maps: Vec<&'static str>, pub typical: Option<f64>, pub rewards: Vec<RewardRow> }
#[derive(Clone, Debug, Default)]
pub struct Facts { pub per_kill: f64, /** Any share is an estimate. */ pub estimated: bool, pub map_price: Option<f64>, pub columns: Vec<Column>, pub fragments: Vec<Fragment>, pub vaults: Vec<VaultBlock> }

/// Copies a kill as a percentage: whole, or one decimal under 1%.
pub fn percent(n: f64) -> String {
    if n >= 0.01 { return format!("{}", (n * 100. + 0.5).floor()) }
    let s = format!("{:.1}", n * 100.);
    s.strip_suffix(".0").map(String::from).unwrap_or(s)
}

fn copies(map: &Map, fragment: &str, per_kill: f64) -> f64 {
    let n = map.favoured.len();
    per_kill * if map.favoured.contains(&fragment) { FAVOURED_SHARE / n as f64 } else { (1. - FAVOURED_SHARE) / (FRAGMENTS.len() - n) as f64 }
}

/// Best map first. Empty until there are prices.
pub fn facts(book: &PriceBook, vaults: &Vaults, mine: &BossRuns) -> Facts {
    if book.is_empty() { return Facts::default() }
    let days = book.feed_days();
    let thin = |r: &Row| thin_mark(graph_gaps(&r.graph, days), None, false).is_some();
    let shop = Shop {
        price: &|name, variant| row_of(book, name, variant).map(|r| (r.chaos, thin(&r))),
        copies: &|name| all_rows(book, name).iter().map(|r| (r.chaos, thin(r))).collect(),
    };
    facts_by(&shop, vaults, mine)
}

fn facts_by(shop: &Shop, table: &Vaults, mine: &BossRuns) -> Facts {
    let price: PriceOf = &|name, variant| (shop.price)(name, variant).map(|p| p.0);
    let map_price = price(MAP, None);
    let mut maps: Vec<(&Map, Vec<Drop>, f64)> = MAPS.iter().map(|m| {
        let drops = drops_of(m, mine, shop);
        let loot = drops.iter().filter(|d| d.counts).map(|d| d.copies * d.price.unwrap_or(0.)).sum();
        (m, drops, loot)
    }).filter(|(_, drops, _)| drops.iter().any(|d| d.copies > 0.)).collect();
    maps.sort_by(|a, b| b.2.total_cmp(&a.2));

    let mut vaults: Vec<VaultBlock> = table.vaults.iter().map(|v| {
        let mut rewards: Vec<RewardRow> = v.rewards.iter().map(|r| RewardRow { reward: r.clone(), price: reward_price(r, price) }).collect();
        rewards.sort_by(|a, b| b.price.unwrap_or(-1.).total_cmp(&a.price.unwrap_or(-1.)));
        VaultBlock {
            id: v.id.clone(), name: v.name.clone(), short: v.short().into(), quadrant: v.quadrant.clone(),
            maps: MAPS.iter().filter(|m| table.of(m).is_some_and(|x| x.id == v.id)).map(|m| m.name).collect(),
            typical: typical(v, price), rewards,
        }
    }).collect();
    // The best map's vault first, then the other maps' in their order, then the rest.
    let rank = |v: &VaultBlock| maps.iter().position(|m| v.maps.contains(&m.0.name)).unwrap_or(99);
    vaults.sort_by(|a, b| rank(a).cmp(&rank(b)).then(b.typical.unwrap_or(-1.).total_cmp(&a.typical.unwrap_or(-1.))));

    let drop = |m: &'_ (&Map, Vec<Drop>, f64), name: &str| m.1.iter().find(|d| d.name == name).map(|d| (percent(d.copies), d.estimate, d.price)).unwrap_or_default();
    let columns = maps.iter().map(|it| { let (m, _, loot) = it; let unique = drop(it, m.unique); Column {
        name: m.name, short: m.short, unique: m.unique, unique_price: unique.2, unique_share: (unique.0, unique.1),
        vault: vaults.iter().position(|v| v.maps.contains(&m.name)), loot: *loot, profit: map_price.map(|p| loot - p),
    } }).collect();
    let mut fragments: Vec<Fragment> = FRAGMENTS.iter().map(|f| {
        let name = format!("{f} Fragment");
        Fragment { short: f, price: price(&name, None), cells: maps.iter().map(|m| { let (share, estimate, _) = drop(m, &name); Cell { share, favoured: m.0.favoured.contains(f), estimate } }).collect() }
    }).collect();
    fragments.sort_by(|a, b| b.price.unwrap_or(-1.).total_cmp(&a.price.unwrap_or(-1.)));
    let estimated = maps.iter().any(|m| m.1.iter().any(|d| d.estimate));
    Facts { per_kill: mine.per_kill(), estimated, map_price, columns, fragments, vaults }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table() -> Vaults { Vaults::read(include_bytes!("../../../../../renderer/public/data/league/vaults.json")).unwrap() }

    /// Every price sure, and no variants.
    fn facts_at(price: &dyn Fn(&str, Option<&str>) -> Option<f64>, mine: &BossRuns) -> Facts {
        facts_by(&Shop { price: &|n, v| price(n, v).map(|c| (c, false)), copies: &|n| price(n, None).map(|c| (c, false)).into_iter().collect() }, &table(), mine)
    }

    #[test]
    fn shares_add_up_to_the_fragments_of_a_kill() {
        for m in &MAPS { assert!((FRAGMENTS.iter().map(|f| copies(m, f, PER_KILL)).sum::<f64>() - PER_KILL).abs() < 1e-9) }
        assert_eq!((percent(0.8), percent(0.05), percent(0.005), percent(0.01)), ("80".into(), "5".into(), "0.5".into(), "1".into()));
    }

    #[test]
    fn best_map_first_and_its_vault_with_it() {
        let f = facts_at(&|name, _| match name { "Decaying Fragment" => Some(100.), "Yoke of Suffering" => Some(200.), MAP => Some(50.), _ => None }, &BossRuns::default());
        let first = &f.columns[0];
        assert_eq!((first.name, first.loot, first.profit), ("Fortress", 90., Some(40.)));
        assert_eq!(f.vaults[first.vault.unwrap()].name, "Zealot's Vault");
        assert_eq!(first.vault, Some(0));
        assert_eq!(f.fragments[0].short, "Decaying");
        assert_eq!(f.fragments[0].cells[0], Cell { share: "80".into(), favoured: true, estimate: true });
        assert!(f.columns.iter().all(|c| c.vault.is_some()));
    }

    /// calc.ts evaluateBoss on Boss runs' own settings.
    #[test]
    fn the_players_own_numbers() {
        let read = |v: Value| BossRuns::read(&v);
        let price = |name: &str, _: Option<&str>| match name { "Decaying Fragment" => Some(100.), "Yoke of Suffering" => Some(200.), "Mirror Shard" => Some(1000.), _ => None };
        let loot = |mine: Value| facts_at(&price, &read(mine)).columns.into_iter().find(|c| c.name == "Fortress").unwrap().loot;
        // 0.8 copies of the fragment and 5% of the unique; twice the fragments.
        assert_eq!((loot(Value::Null), loot(serde_json::json!({ "nightmareFrags": 4 }))), (90., 170.));
        assert_eq!(loot(serde_json::json!({ "nightmareFrags": 0, "kills": "broken" })), 90.);
        // A typed chance, a price of your own, a drop switched off.
        let id = "nightmare-fortress";
        assert_eq!(loot(serde_json::json!({ "rates": { id: { "Yoke of Suffering": 0.5 } } })), 180.);
        assert_eq!(loot(serde_json::json!({ "customPrices": { "Decaying Fragment": 10 } })), 18.);
        assert_eq!(loot(serde_json::json!({ "dropToggles": { id: { "Decaying Fragment": false } } })), 10.);
        // Four kills say too little; five replace the estimates, with what they gave beside the list.
        let kills = |n: usize| serde_json::json!({ "kills": { id: vec![serde_json::json!({ "ts": 1, "drops": [{ "name": "Decaying Fragment", "qty": 3 }, { "name": "Mirror Shard", "qty": 1 }] }); n] } });
        assert_eq!((loot(kills(4)), loot(kills(5))), (90., 1300.));
        let f = facts_at(&price, &read(kills(5)));
        assert_eq!((f.columns[0].name, &f.columns[0].unique_share), ("Fortress", &("0".into(), false)));
        assert_eq!(f.fragments[0].cells[0], Cell { share: "300".into(), favoured: true, estimate: false });
        assert!(f.estimated && f.fragments[0].cells[1].estimate);
        // A thin market counts as nothing when Boss runs skips those.
        let thin = Shop { price: &|n, v| price(n, v).map(|c| (c, n == "Decaying Fragment")), copies: &|_| vec![(10., true), (30., false), (50., false)] };
        let of = |mine: Value| facts_by(&thin, &table(), &read(mine)).columns.into_iter().find(|c| c.name == "Fortress").unwrap().loot;
        assert_eq!((of(Value::Null), of(serde_json::json!({ "skipThin": true }))), (90., 10.));
        let mode = |m: &str, skip: bool| of(serde_json::json!({ "skipThin": skip, "priceModes": { "Yoke of Suffering": m }, "dropToggles": { id: { "Decaying Fragment": false } } }));
        assert_eq!([mode("min", false), mode("median", false), mode("median", true), mode("unid", false)], [0.5, 1.5, 2., 0.]);
    }

    #[test]
    fn no_map_price_no_profit() {
        let f = facts_at(&|_, _| None, &BossRuns::default());
        assert!(f.columns.iter().all(|c| c.profit.is_none() && c.loot == 0.));
        assert!(f.vaults.iter().all(|v| v.typical.is_none()));
    }

    #[test]
    fn typical_is_the_best_of_four() {
        let one = |rare, name: &str| Reward { text: name.into(), kind: "x".into(), rare, items: vec![RewardItem { name: name.into(), variant: None }], qty: None, icon: None };
        let v = Vault { id: "a".into(), name: "A Vault".into(), quadrant: "".into(), bosses: vec![], rewards: vec![one(false, "ten"), one(false, "none")] };
        let t = typical(&v, &|n, _| (n == "ten").then_some(10.)).unwrap();
        assert!((t - 10. * (1. - 0.0625)).abs() < 1e-9);
        assert_eq!(v.short(), "A");
    }

    /// The shares, vaults and typical picks today's app gives (goldens/price/maps-golden.ts).
    #[test]
    fn as_todays_app() {
        use std::io::{BufRead, BufReader};
        let file = std::fs::File::open(concat!(env!("CARGO_MANIFEST_DIR"), "/../../goldens/price/maps-poe1.ndjson.gz")).expect("goldens");
        let today = BufReader::new(flate2::read::GzDecoder::new(file)).lines()
            .map(|l| serde_json::from_str::<serde_json::Value>(&l.unwrap()).unwrap()).find(|g| g["nightmare"].is_array()).expect("a line for it");
        // As in the golden script: one chaos a letter of its name.
        let f = facts_at(&|name, _| Some(name.encode_utf16().count() as f64), &BossRuns::default());
        let maps = today["nightmare"].as_array().unwrap();
        assert_eq!(maps.len(), f.columns.len());
        for m in maps {
            let map = MAPS.iter().find(|x| m[0] == x.name).expect("map");
            let column = f.columns.iter().find(|c| c.name == map.name).unwrap();
            assert_eq!(m[2], f.vaults[column.vault.unwrap()].name.as_str());
            for part in m[1].as_array().unwrap() {
                let share = copies(map, part[0].as_str().unwrap().strip_suffix(" Fragment").unwrap(), PER_KILL);
                assert!((share - part[1].as_f64().unwrap()).abs() < 1e-9, "{} {part}: {share}", map.name);
            }
        }
        for v in today["vaults"].as_array().unwrap() {
            let mine = f.vaults.iter().find(|m| v[0] == m.name.as_str()).expect("vault");
            assert_eq!(v[1], serde_json::json!(mine.maps), "{}", mine.name);
            assert!((mine.typical.unwrap() - v[2].as_f64().unwrap()).abs() < 1e-6, "{}: {:?}, today {}", mine.name, mine.typical, v[2]);
        }
    }
}
