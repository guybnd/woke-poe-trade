//! What a Nightmare Map is worth in each of the five Tier 17 maps it can open,
//! and the Templar Vault each one spawns. The game publishes no rates: every
//! share here is an estimate, as in today's Boss runs.
use crate::prices::book::{PriceBook, Query, Row};
use serde::Deserialize;

pub const MAP: &str = "Nightmare Map";
/// poe.ninja's names, without " Fragment".
pub const FRAGMENTS: [&str; 10] =
    ["Reality", "Awakening", "Decaying", "Blazing", "Devouring", "Cosmic", "Synthesising", "Lonely", "Traumatic", "Reverent"];
pub const PER_KILL: f64 = 2.;
const FAVOURED_SHARE: f64 = 0.8;
const UNIQUE_CHANCE: f64 = 0.05;

struct Map {
    name: &'static str,
    short: &'static str,
    favoured: &'static [&'static str],
    unique: &'static str,
    /// Its favoured fragments' uber boss, by which its vault is found.
    boss: &'static str,
}
const MAPS: [Map; 5] = [
    Map { name: "Abomination", short: "Abom", favoured: &["Reality", "Awakening"], unique: "Malachai's Mark", boss: "The Maven" },
    Map { name: "Citadel", short: "Citadel", favoured: &["Cosmic", "Synthesising"], unique: "Manastorm", boss: "The Shaper" },
    Map { name: "Fortress", short: "Fortress", favoured: &["Decaying", "Synthesising"], unique: "Yoke of Suffering", boss: "Uber Elder" },
    Map { name: "Sanctuary", short: "Sanct", favoured: &["Traumatic", "Reverent", "Lonely"], unique: "The Dark Seer", boss: "Incarnation of Fear" },
    Map { name: "Ziggurat", short: "Zigg", favoured: &["Devouring", "Blazing"], unique: "Wraithlord", boss: "The Eater of Worlds" },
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
pub fn price_of(book: &PriceBook, name: &str, variant: Option<&str>) -> Option<f64> {
    let mut spaces: Vec<&'static str> = vec![];
    for b in &book.blocks { if !spaces.contains(&b.ns) { spaces.push(b.ns) } }
    let find = |v: Option<&str>| spaces.iter().find_map(|ns| book.find(&Query::new(ns, name, v))).map(|f| f.row.chaos);
    if variant.is_some() && let Some(c) = find(variant) { return Some(c) }
    find(None).or_else(|| {
        let rows: Vec<Row> = spaces.iter().flat_map(|ns| book.variants(ns, name)).collect();
        rows.iter().map(|r| r.chaos).min_by(f64::total_cmp)
    })
}

// ---- the strip ----

#[derive(Clone, Debug, PartialEq)]
pub struct Column {
    pub name: &'static str,
    pub short: &'static str,
    pub unique: &'static str,
    pub unique_price: Option<f64>,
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
pub struct Fragment { pub short: &'static str, pub price: Option<f64>, /// A cell a map: copies a kill in %, and whether the boss favours it.
    pub cells: Vec<(String, bool)> }
#[derive(Clone, Debug)]
pub struct RewardRow { pub reward: Reward, pub price: Option<f64> }
#[derive(Clone, Debug)]
pub struct VaultBlock { pub id: String, pub name: String, pub short: String, pub quadrant: String, pub maps: Vec<&'static str>, pub typical: Option<f64>, pub rewards: Vec<RewardRow> }
#[derive(Clone, Debug, Default)]
pub struct Facts { pub map_price: Option<f64>, pub columns: Vec<Column>, pub fragments: Vec<Fragment>, pub vaults: Vec<VaultBlock> }

/// Copies a kill as a percentage: whole, or one decimal under 1%.
pub fn percent(n: f64) -> String {
    if n >= 0.01 { return format!("{}", (n * 100. + 0.5).floor()) }
    let s = format!("{:.1}", n * 100.);
    s.strip_suffix(".0").map(String::from).unwrap_or(s)
}

fn copies(map: &Map, fragment: &str) -> f64 {
    let n = map.favoured.len();
    PER_KILL * if map.favoured.contains(&fragment) { FAVOURED_SHARE / n as f64 } else { (1. - FAVOURED_SHARE) / (FRAGMENTS.len() - n) as f64 }
}

/// Best map first. Empty until there are prices.
pub fn facts(book: &PriceBook, vaults: &Vaults) -> Facts {
    if book.is_empty() { return Facts::default() }
    facts_by(&|name, variant| price_of(book, name, variant), vaults)
}

fn facts_by(price: PriceOf, table: &Vaults) -> Facts {
    let map_price = price(MAP, None);
    let prices: Vec<Option<f64>> = FRAGMENTS.iter().map(|f| price(&format!("{f} Fragment"), None)).collect();
    let mut maps: Vec<(&Map, Option<f64>, f64)> = MAPS.iter().map(|m| {
        let unique = price(m.unique, None);
        let loot = FRAGMENTS.iter().zip(&prices).map(|(f, p)| copies(m, f) * p.unwrap_or(0.)).sum::<f64>() + UNIQUE_CHANCE * unique.unwrap_or(0.);
        (m, unique, loot)
    }).collect();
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

    let columns = maps.iter().map(|(m, unique_price, loot)| Column {
        name: m.name, short: m.short, unique: m.unique, unique_price: *unique_price,
        vault: vaults.iter().position(|v| v.maps.contains(&m.name)), loot: *loot, profit: map_price.map(|p| loot - p),
    }).collect();
    let mut fragments: Vec<Fragment> = FRAGMENTS.iter().zip(prices).map(|(f, price)| Fragment {
        short: f, price, cells: maps.iter().map(|m| (percent(copies(m.0, f)), m.0.favoured.contains(f))).collect(),
    }).collect();
    fragments.sort_by(|a, b| b.price.unwrap_or(-1.).total_cmp(&a.price.unwrap_or(-1.)));
    Facts { map_price, columns, fragments, vaults }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table() -> Vaults { Vaults::read(include_bytes!("../../../../../renderer/public/data/league/vaults.json")).unwrap() }

    #[test]
    fn shares_add_up_to_the_fragments_of_a_kill() {
        for m in &MAPS { assert!((FRAGMENTS.iter().map(|f| copies(m, f)).sum::<f64>() - PER_KILL).abs() < 1e-9) }
        assert_eq!((percent(0.8), percent(0.05), percent(0.005), percent(0.01)), ("80".into(), "5".into(), "0.5".into(), "1".into()));
    }

    #[test]
    fn best_map_first_and_its_vault_with_it() {
        let f = facts_by(&|name, _| match name { "Decaying Fragment" => Some(100.), "Yoke of Suffering" => Some(200.), MAP => Some(50.), _ => None }, &table());
        let first = &f.columns[0];
        assert_eq!((first.name, first.loot, first.profit), ("Fortress", 90., Some(40.)));
        assert_eq!(f.vaults[first.vault.unwrap()].name, "Zealot's Vault");
        assert_eq!(first.vault, Some(0));
        assert_eq!(f.fragments[0].short, "Decaying");
        assert_eq!(f.fragments[0].cells[0], ("80".into(), true));
        assert!(f.columns.iter().all(|c| c.vault.is_some()));
    }

    #[test]
    fn no_map_price_no_profit() {
        let f = facts_by(&|_, _| None, &table());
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
        let table = table();
        let f = facts_by(&|name, _| Some(name.encode_utf16().count() as f64), &table);
        let maps = today["nightmare"].as_array().unwrap();
        assert_eq!(maps.len(), f.columns.len());
        for m in maps {
            let map = MAPS.iter().find(|x| m[0] == x.name).expect("map");
            let column = f.columns.iter().find(|c| c.name == map.name).unwrap();
            assert_eq!(m[2], f.vaults[column.vault.unwrap()].name.as_str());
            for part in m[1].as_array().unwrap() {
                let share = copies(map, part[0].as_str().unwrap().strip_suffix(" Fragment").unwrap());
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
