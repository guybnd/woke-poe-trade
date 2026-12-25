//! What a Nightmare Map is worth in each of the five Tier 17 maps it can open,
//! and the Templar Vault each one spawns. The game publishes no rates: every
//! share here is an estimate, as in today's Boss runs, until the player's own
//! numbers there or their kill log say better.
use crate::calc::{RateFrom, Row, Worth, weigh};
use crate::prefs::Prefs;
use crate::prices::{Poe1, Prices};
use crate::table::{Boss, Drop, Entry, EstimateSource, Tier};
use serde::Deserialize;
use std::sync::Arc;
use woke_net::prices::book::PriceBook;

pub const MAP: &str = "Nightmare Map";
/// poe.ninja's names, without " Fragment".
pub const FRAGMENTS: [&str; 10] =
    ["Reality", "Awakening", "Decaying", "Blazing", "Devouring", "Cosmic", "Synthesising", "Lonely", "Traumatic", "Reverent"];
pub const PER_KILL: f64 = 2.;
pub const FAVOURED_SHARE: f64 = 0.8;
/// In percent.
const UNIQUE_CHANCE: f64 = 5.;
const RUN_SECONDS: f64 = 240.;
pub const SOURCE: (&str, &str) = ("maxroll 3.30 Nightmare Boss Rush, wiki fragment rule, 5% unique (3.29 guide)", "https://maxroll.gg/poe/currency/tier-17-boss-rushing");

pub(crate) struct Map {
    /// Boss runs' name for it.
    pub id: &'static str,
    pub name: &'static str,
    short: &'static str,
    pub favoured: &'static [&'static str],
    pub unique: &'static str,
    /// Who waits in it: what it's searched by.
    pub bosses: &'static [&'static str],
    /// Its favoured fragments' uber boss, by which its vault is found.
    boss: &'static str,
}
pub(crate) const MAPS: [Map; 5] = [
    Map { id: "nightmare-abomination", name: "Abomination", short: "Abom", favoured: &["Reality", "Awakening"], unique: "Malachai's Mark", bosses: &["Nightmare of the Depraved Trinity", "Nightmare of Maligaro", "Nightmare of Shavronne", "Nightmare of Doedre"], boss: "The Maven" },
    Map { id: "nightmare-citadel", name: "Citadel", short: "Citadel", favoured: &["Cosmic", "Synthesising"], unique: "Manastorm", bosses: &["Nightmare of Uhtred"], boss: "The Shaper" },
    Map { id: "nightmare-fortress", name: "Fortress", short: "Fortress", favoured: &["Decaying", "Synthesising"], unique: "Yoke of Suffering", bosses: &["Nightmare of the Unbreakable"], boss: "Uber Elder" },
    Map { id: "nightmare-sanctuary", name: "Sanctuary", short: "Sanct", favoured: &["Traumatic", "Reverent", "Lonely"], unique: "The Dark Seer", bosses: &["Nightmare of Lycia"], boss: "Incarnation of Fear" },
    Map { id: "nightmare-ziggurat", name: "Ziggurat", short: "Zigg", favoured: &["Devouring", "Blazing"], unique: "Wraithlord", bosses: &["Nightmare of Catarina"], boss: "The Eater of Worlds" },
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
    pub(crate) fn of(&self, map: &Map) -> Option<&Vault> { self.vaults.iter().find(|v| v.bosses.iter().any(|b| b == map.boss)) }
}
impl Vault {
    pub fn short(&self) -> &str { self.name.strip_suffix(" Vault").unwrap_or(&self.name) }
}

/// The mean of what poe.ninja prices among its items, times how many.
pub fn reward_price(r: &Reward, px: &dyn Prices) -> Option<f64> {
    let each: Vec<f64> = r.items.iter().filter_map(|i| px.price(&i.name, i.variant.as_deref())).collect();
    (!each.is_empty()).then(|| each.iter().sum::<f64>() / each.len() as f64 * r.qty.unwrap_or(1.))
}

/// The expected best of four offers; a rare one is a tenth as likely.
pub fn typical(v: &Vault, px: &dyn Prices) -> Option<f64> {
    let pool: Vec<(f64, f64)> = v.rewards.iter().map(|r| (reward_price(r, px).unwrap_or(0.), if r.rare { 0.1 } else { 1. })).collect();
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

// ---- as bosses ----

/// Fragments a kill, as the player set it.
pub fn per_kill(p: &Prefs) -> f64 { p.frags.filter(|n| n.is_finite() && *n > 0.).unwrap_or(PER_KILL) }

/// The five maps as Boss runs has them: the map is the entry.
pub fn bosses(per_kill: f64) -> Vec<Arc<Boss>> {
    MAPS.iter().map(|m| {
        let mut estimates = std::collections::HashMap::new();
        let mut drops: Vec<Drop> = FRAGMENTS.iter().map(|f| {
            let name = format!("{f} Fragment");
            let n = copies(m, f, per_kill);
            estimates.insert(name.clone(), n.min(1.) * 100.);
            // A chance ends at 100%: the copies past one go in the count.
            if n > 1. { Drop { qty: Some((n * 100. + 0.5).floor() / 100.), estimate_qty: true, ..Drop::new(&name) } } else { Drop::new(&name) }
        }).collect();
        estimates.insert(m.unique.into(), UNIQUE_CHANCE);
        drops.push(Drop::new(m.unique));
        Arc::new(Boss {
            id: m.id.into(), name: format!("{} Map", m.name), tier: Tier::Nightmare, entry: vec![Entry { name: MAP.into(), qty: 1. }],
            entry_unknown: false, arena_unknown: false, run_seconds: RUN_SECONDS, drops, source: None, estimates,
            estimate_source: Some(EstimateSource { label: SOURCE.0.into(), url: Some(SOURCE.1.into()) }),
        })
    }).collect()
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

/// Best map first. Empty until there are prices. It reads every price: not for the drawing thread.
pub fn facts(book: &PriceBook, vaults: &Vaults, mine: &Prefs) -> Facts {
    if book.is_empty() { return Facts::default() }
    facts_by(&Poe1::new(book), vaults, mine)
}

fn facts_by(px: &dyn Prices, table: &Vaults, mine: &Prefs) -> Facts {
    let map_price = px.price(MAP, None);
    // What the map itself is worth: it's the one you hold, and every drop counts.
    let mine = &Prefs { own_entry: false, planned_runs: 0., ..mine.clone() };
    let per_kill = per_kill(mine);
    let mut maps: Vec<(&Map, Worth)> = MAPS.iter().zip(bosses(per_kill)).map(|(m, b)| (m, weigh(&b, false, mine, px))).filter(|(_, w)| w.drops.iter().any(|d| given(d) > 0.)).collect();
    maps.sort_by(|a, b| b.1.loot.total_cmp(&a.1.loot));

    let mut vaults: Vec<VaultBlock> = table.vaults.iter().map(|v| {
        let mut rewards: Vec<RewardRow> = v.rewards.iter().map(|r| RewardRow { reward: r.clone(), price: reward_price(r, px) }).collect();
        rewards.sort_by(|a, b| b.price.unwrap_or(-1.).total_cmp(&a.price.unwrap_or(-1.)));
        VaultBlock {
            id: v.id.clone(), name: v.name.clone(), short: v.short().into(), quadrant: v.quadrant.clone(),
            maps: MAPS.iter().filter(|m| table.of(m).is_some_and(|x| x.id == v.id)).map(|m| m.name).collect(),
            typical: typical(v, px), rewards,
        }
    }).collect();
    // The best map's vault first, then the other maps' in their order, then the rest.
    let rank = |v: &VaultBlock| maps.iter().position(|m| v.maps.contains(&m.0.name)).unwrap_or(99);
    vaults.sort_by(|a, b| rank(a).cmp(&rank(b)).then(b.typical.unwrap_or(-1.).total_cmp(&a.typical.unwrap_or(-1.))));

    let drop = |w: &Worth, name: &str| w.drops.iter().find(|d| d.name == name).map(|d| (percent(given(d)), d.rate_from == RateFrom::Estimate, d.price.chaos)).unwrap_or_default();
    let columns = maps.iter().map(|(m, w)| { let unique = drop(w, m.unique); Column {
        name: m.name, short: m.short, unique: m.unique, unique_price: unique.2, unique_share: (unique.0, unique.1),
        vault: vaults.iter().position(|v| v.maps.contains(&m.name)), loot: w.loot, profit: map_price.map(|p| w.loot - p),
    } }).collect();
    let mut fragments: Vec<Fragment> = FRAGMENTS.iter().map(|f| {
        let name = format!("{f} Fragment");
        Fragment { short: f, price: px.price(&name, None), cells: maps.iter().map(|(m, w)| { let (share, estimate, _) = drop(w, &name); Cell { share, favoured: m.favoured.contains(f), estimate } }).collect() }
    }).collect();
    fragments.sort_by(|a, b| b.price.unwrap_or(-1.).total_cmp(&a.price.unwrap_or(-1.)));
    let estimated = maps.iter().any(|m| m.1.estimated > 0);
    Facts { per_kill, estimated, map_price, columns, fragments, vaults }
}
/// Copies a kill.
pub(crate) fn given(d: &Row) -> f64 { d.chance.unwrap_or(0.) * d.qty }

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prices::{Quote, Spread};
    use serde_json::Value;

    fn table() -> Vaults { Vaults::read(include_bytes!("../../../../../renderer/public/data/league/vaults.json")).unwrap() }

    /// Every price sure, and no variants.
    struct At<'a> { price: &'a (dyn Fn(&str) -> Option<f64> + Sync), /** Of a name: thin or not. */ copies: &'a (dyn Fn(&str) -> Vec<(f64, bool)> + Sync), thin: &'a str }
    impl Prices for At<'_> {
        fn price(&self, name: &str, _: Option<&str>) -> Option<f64> { (self.price)(name) }
        fn thin(&self, name: &str, _: Option<&str>) -> Option<u32> { (name == self.thin).then_some(4) }
        fn variants(&self, name: &str, skip_thin: bool) -> Option<Spread> {
            let v: Vec<f64> = (self.copies)(name).iter().filter(|c| !(skip_thin && c.1)).map(|c| c.0).collect();
            Some(Spread { min: *v.first()?, median: (v[(v.len() - 1) / 2] + v[v.len() / 2]) / 2., max: *v.last()?, count: v.len() })
        }
        fn all_thin(&self, _: &str) -> bool { false }
        fn quote(&self, _: &str) -> Option<Quote> { None }
    }
    fn facts_at(price: &(dyn Fn(&str) -> Option<f64> + Sync), mine: &Prefs) -> Facts {
        facts_by(&At { price, copies: &|n| price(n).map(|c| (c, false)).into_iter().collect(), thin: "" }, &table(), mine)
    }

    #[test]
    fn shares_add_up_to_the_fragments_of_a_kill() {
        for m in &MAPS { assert!((FRAGMENTS.iter().map(|f| copies(m, f, PER_KILL)).sum::<f64>() - PER_KILL).abs() < 1e-9) }
        assert_eq!((percent(0.8), percent(0.05), percent(0.005), percent(0.01)), ("80".into(), "5".into(), "0.5".into(), "1".into()));
    }

    #[test]
    fn best_map_first_and_its_vault_with_it() {
        let f = facts_at(&|name| match name { "Decaying Fragment" => Some(100.), "Yoke of Suffering" => Some(200.), MAP => Some(50.), _ => None }, &Prefs::default());
        let first = &f.columns[0];
        assert_eq!((first.name, first.loot, first.profit), ("Fortress", 90., Some(40.)));
        assert_eq!(f.vaults[first.vault.unwrap()].name, "Zealot's Vault");
        assert_eq!(first.vault, Some(0));
        assert_eq!(f.fragments[0].short, "Decaying");
        assert_eq!(f.fragments[0].cells[0], Cell { share: "80".into(), favoured: true, estimate: true });
        assert!(f.columns.iter().all(|c| c.vault.is_some()));
    }

    /// With what the player set in Boss runs.
    #[test]
    fn the_players_own_numbers() {
        let read = |v: Value| Prefs::read(&v, false);
        let price = |name: &str| match name { "Decaying Fragment" => Some(100.), "Yoke of Suffering" => Some(200.), "Mirror Shard" => Some(1000.), _ => None };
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
        let thin = At { price: &price, copies: &|_| vec![(10., true), (30., false), (50., false)], thin: "Decaying Fragment" };
        let of = |mine: Value| facts_by(&thin, &table(), &read(mine)).columns.into_iter().find(|c| c.name == "Fortress").unwrap().loot;
        assert_eq!((of(Value::Null), of(serde_json::json!({ "skipThin": true }))), (90., 10.));
        let mode = |m: &str, skip: bool| of(serde_json::json!({ "skipThin": skip, "priceModes": { "Yoke of Suffering": m }, "dropToggles": { id: { "Decaying Fragment": false } } }));
        assert_eq!([mode("min", false), mode("median", false), mode("median", true), mode("unid", false)], [0.5, 1.5, 2., 0.]);
    }

    #[test]
    fn no_map_price_no_profit() {
        let f = facts_at(&|_| None, &Prefs::default());
        assert!(f.columns.iter().all(|c| c.profit.is_none() && c.loot == 0.));
        assert!(f.vaults.iter().all(|v| v.typical.is_none()));
    }

    #[test]
    fn typical_is_the_best_of_four() {
        let one = |rare, name: &str| Reward { text: name.into(), kind: "x".into(), rare, items: vec![RewardItem { name: name.into(), variant: None }], qty: None, icon: None };
        let v = Vault { id: "a".into(), name: "A Vault".into(), quadrant: "".into(), bosses: vec![], rewards: vec![one(false, "ten"), one(false, "none")] };
        let t = typical(&v, &At { price: &|n| (n == "ten").then_some(10.), copies: &|_| vec![], thin: "" }).unwrap();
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
        let f = facts_at(&|name| Some(name.encode_utf16().count() as f64), &Prefs::default());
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
