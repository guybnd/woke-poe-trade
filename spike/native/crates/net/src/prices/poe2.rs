//! poe.ninja's PoE 2 prices. Each category is its own answer, priced in the
//! unit it names (divines so far). They become the text PoE 1's reader already
//! searches, in Chaos Orbs, with a 7-day line from our own daily record.

use super::book::{OLD_NAMES, Row, is_runic_base};
use crate::js;
use crate::trade::leagues::{DAY_MS, poe2_league_start};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;

/// First and in this order: a name priced in two categories is found in the first.
const EXCHANGE_TYPES: [&str; 14] = [
    "Currency", "Fragments", "Runes", "Essences", "SoulCores", "Abyss", "UncutGems", "Delirium", "Breach", "Ritual", "Expedition", "LineageSupportGems", "Idols",
    "Verisium",
];

/// poe.ninja's unique categories and the type their rows are filed under.
const ITEM_TYPES: [(&str, &str); 8] = [
    ("UniqueWeapons", "UniqueWeapon"),
    ("UniqueArmours", "UniqueArmour"),
    ("UniqueAccessories", "UniqueAccessory"),
    ("UniqueFlasks", "UniqueFlask"),
    ("UniqueJewels", "UniqueJewel"),
    ("UniqueCharms", "UniqueCharm"),
    ("UniqueTablets", "UniqueTablet"),
    ("UniqueSanctumRelics", "UniqueSanctumRelic"),
];

/// Priced on the exchange: not one of the uniques, whichever name they go by.
pub fn is_exchange_type(kind: &str) -> bool {
    !kind.is_empty() && !ITEM_TYPES.iter().any(|(ninja, t)| kind == *ninja || kind == *t)
}

/// One category to download.
#[derive(Clone, Debug, PartialEq)]
pub struct Source {
    pub kind: String,
    pub exchange: bool,
    /// On poe.ninja.
    pub path: String,
}

/// Every category: the known ones, then each bulk exchange group of the trade
/// site (their ids are poe.ninja's type names), then the uniques.
pub fn sources(league: &str, groups: &[String]) -> Vec<Source> {
    let mut types: Vec<&str> = EXCHANGE_TYPES.to_vec();
    for g in groups {
        if !g.is_empty() && g.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') && !types.contains(&g.as_str()) {
            types.push(g);
        }
    }
    let league = js::encode_uri_component(league);
    let exchange = types.into_iter().map(|t| Source {
        kind: t.into(),
        exchange: true,
        path: format!("/poe2/api/economy/exchange/current/overview?league={league}&type={t}"),
    });
    let items = ITEM_TYPES.iter().map(|(ninja, t)| Source {
        kind: t.to_string(),
        exchange: false,
        path: format!("/poe2/api/economy/stash/current/item/overview?league={league}&type={ninja}"),
    });
    exchange.chain(items).collect()
}

/// The group ids in the data folder's poe2/exchange-groups.json.
pub fn read_groups(data_dir: &Path) -> Vec<String> {
    let read = || serde_json::from_slice::<Value>(&std::fs::read(data_dir.join("poe2/exchange-groups.json")).ok()?).ok();
    let Some(v) = read() else { return vec![] };
    v.get("groups").and_then(Value::as_array).into_iter().flatten().filter_map(|g| Some(g.get("id")?.as_str()?.to_string())).collect()
}

/// How many of `orb` one unit of the answer is worth.
pub(super) fn per_primary(core: &Value, orb: &str) -> Option<f64> {
    let primary = core.get("primary")?.as_str().filter(|p| !p.is_empty())?;
    if primary == orb { Some(1.0) } else { core.get("rates")?.get(orb)?.as_f64().filter(|r| *r > 0.0) }
}

/// What one `orb` is worth in `other`, by the answer's own rates.
pub fn worth_in(core: &Value, orb: &str, other: &str) -> Option<f64> {
    Some(per_primary(core, other)? / per_primary(core, orb)?)
}

fn positive(v: Option<&Value>) -> Option<f64> {
    v?.as_f64().filter(|n| *n > 0.0)
}
fn text<'a>(v: &'a Value, key: &str) -> Option<&'a str> {
    v.get(key)?.as_str().filter(|s| !s.is_empty())
}
fn list<'a>(v: &'a Value, key: &str) -> impl Iterator<Item = &'a Value> {
    v.get(key).and_then(Value::as_array).into_iter().flatten()
}
fn row(name: &str, chaos: f64) -> Row {
    Row { name: name.into(), chaos: js::precision(chaos, 6), ..Default::default() }
}

/// An exchange category's rows (currency, runes, uncut gems…).
pub fn exchange_rows(kind: &str, reply: &Value) -> Option<Vec<Row>> {
    let core = reply.get("core")?;
    let per_unit = per_primary(core, "chaos")?;
    let div_per_unit = core.get("primary").and_then(Value::as_str).and_then(|p| worth_in(core, p, "divine"));
    let names: HashMap<&str, &str> = list(reply, "items").filter_map(|i| Some((i.get("id")?.as_str()?, text(i, "name")?))).collect();
    let listed: HashSet<&str> = names.values().copied().collect();
    let mut rows = vec![];
    for line in list(reply, "lines") {
        let Some(&was) = line.get("id").and_then(Value::as_str).and_then(|id| names.get(id)) else { continue };
        let name = OLD_NAMES.iter().find(|(_, old)| *old == was).map_or(was, |(now, _)| now);
        let Some(value) = positive(line.get("primaryValue")) else { continue };
        // poe.ninja lists the new name too: keep that row, not the old one.
        if name != was && listed.contains(name) {
            continue;
        }
        let vol = line.get("volumePrimaryValue").and_then(Value::as_f64).filter(|v| *v >= 0.0);
        let vol = vol.zip(div_per_unit).map(|(v, d)| js::precision(v * d, 4));
        rows.push(Row { vol, ..row(name, value * per_unit) });
    }
    // The two orbs prices are read in get a row from the answer's own rates.
    for (orb, name) in [("divine", "Divine Orb"), ("exalted", "Exalted Orb")] {
        if kind == "Currency"
            && !rows.iter().any(|r| r.name == name)
            && let Some(chaos) = worth_in(core, orb, "chaos")
        {
            rows.push(row(name, chaos));
        }
    }
    (!rows.is_empty()).then_some(rows)
}

/// A unique priced from fewer listings than this is left out.
const MIN_LISTINGS: f64 = 3.0;

/// A unique category's rows, each with its base as the variant. Runic copies
/// go last: a lookup by name alone takes the first row.
pub fn item_rows(kind: &str, reply: &Value) -> Option<Vec<Row>> {
    let per_unit = per_primary(reply.get("core")?, "chaos")?;
    let (mut rows, mut runic): (Vec<Row>, Vec<Row>) = (vec![], vec![]);
    let mut seen = HashSet::new();
    for line in list(reply, "lines") {
        let (Some(name), None, Some(value)) = (text(line, "name"), text(line, "variant"), positive(line.get("primaryValue"))) else { continue };
        let count = line.get("listingCount").and_then(Value::as_f64);
        if count.is_some_and(|n| n < MIN_LISTINGS) {
            continue;
        }
        let variant = match kind {
            "UniqueFlask" => None,
            "UniqueSanctumRelic" => Some("Relic"),
            _ => text(line, "baseType"),
        };
        if !seen.insert((name, variant)) {
            continue;
        }
        let made = Row { variant: variant.map(String::from), list: count, ..row(name, value * per_unit) };
        if variant.is_some_and(is_runic_base) { runic.push(made) } else { rows.push(made) }
    }
    rows.append(&mut runic);
    (!rows.is_empty()).then_some(rows)
}

/// One category of a download.
#[derive(Clone, Debug, PartialEq)]
pub struct Category {
    pub kind: String,
    pub rows: Vec<Row>,
    /// Answered this time; otherwise its last good prices.
    pub fresh: bool,
}

/// The Divine and Exalted Orb from any answer's rates, when no Currency rows
/// came: without a divine rate every listing in divines would go unpriced.
/// `cores`: each answer's rates, exchange ones first.
fn orbs_from_rates(kept: &[Category], cores: &[&Value]) -> Option<Category> {
    if kept.iter().any(|c| c.kind == "Currency" && c.rows.iter().any(|r| r.name == "Divine Orb")) {
        return None;
    }
    cores.iter().find_map(|core| {
        let mut rows = vec![row("Divine Orb", worth_in(core, "divine", "chaos")?)];
        rows.extend(worth_in(core, "exalted", "chaos").map(|c| row("Exalted Orb", c)));
        Some(Category { kind: "Currency".into(), rows, fresh: kept.iter().any(|c| c.fresh) })
    })
}

/// A category as PoE 1's text: lookups search for `{"name":…,"variant":…,"chaos":`,
/// so the order of the keys matters. `est` marks a block of stand-ins.
pub fn dense_block(kind: &str, rows: &[Row], graph: impl Fn(&Row) -> Vec<Option<f64>>, est: bool) -> String {
    let quote = |s: &str| Value::from(s).to_string();
    let lines: Vec<String> = rows
        .iter()
        .map(|r| {
            let graph: Vec<String> = graph(r).iter().map(|v| v.map_or("null".into(), js::num)).collect();
            let mut s = format!("{{\"name\":{}", quote(&r.name));
            if let Some(v) = &r.variant {
                s += &format!(",\"variant\":{}", quote(v));
            }
            s += &format!(",\"chaos\":{},\"graph\":[{}]", js::num(r.chaos), graph.join(","));
            if let Some(v) = r.vol {
                s += &format!(",\"vol\":{}", js::num(v));
            }
            if let Some(v) = r.list {
                s += &format!(",\"list\":{}", js::num(v));
            }
            if let Some(v) = &r.est {
                s += &format!(",\"est\":{}", quote(v));
            }
            s + "}"
        })
        .collect();
    format!("{{\"type\":\"{kind}\",{}\"lines\":[{}]}}", if est { "\"est\":1," } else { "" }, lines.join(","))
}

/// The download as one text. `answers`: each source's answer, None where it
/// failed; `last_good` keeps every category's last rows for the next failure.
pub fn overviews(
    league: &str,
    answers: &[(Source, Option<Value>)],
    last_good: &mut HashMap<String, Vec<Row>>,
    days: &mut PriceDays,
    day1: Option<&Day1Table>,
    now: f64,
) -> Result<String, String> {
    let mut kept = vec![];
    for (source, reply) in answers {
        let key = format!("{league}|{}", source.kind);
        let rows = reply.as_ref().and_then(|r| if source.exchange { exchange_rows(&source.kind, r) } else { item_rows(&source.kind, r) });
        let fresh = rows.is_some();
        if let Some(rows) = rows {
            last_good.insert(key.clone(), rows);
        }
        if let Some(rows) = last_good.get(&key) {
            kept.push(Category { kind: source.kind.clone(), rows: rows.clone(), fresh });
        }
    }
    // The sources list exchange categories before the uniques.
    let cores: Vec<&Value> = answers.iter().filter_map(|(_, r)| r.as_ref()?.get("core")).collect();
    kept.extend(orbs_from_rates(&kept, &cores));
    let day1 = day1.filter(|t| t.applies(league, now));
    if kept.is_empty() && day1.is_none() {
        return Err("No PoE 2 prices in the reply".into());
    }
    let mut today: BTreeMap<String, f64> = BTreeMap::new();
    for c in kept.iter().filter(|c| c.fresh) {
        for r in &c.rows {
            today.entry(row_key(&c.kind, r)).or_insert(r.chaos);
        }
    }
    days.record(now, &today);
    let mut blocks: Vec<String> = kept.iter().map(|c| dense_block(&c.kind, &c.rows, |r| days.graph(&row_key(&c.kind, r), r.chaos, now), false)).collect();
    if let Some(t) = day1 {
        blocks.extend(stand_ins(t, &kept));
    }
    let live = if kept.iter().any(|c| c.fresh) { "" } else { "\"live\":false," };
    Ok(format!("{{{live}\"overviews\":[{}]}}", blocks.join(",")))
}

/// What each item was worth over the last league's first days, or the
/// reference filter's tier estimate: the data folder's poe2/day1-prices.json.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Day1Table {
    pub league: String,
    /// Chaos per divine over the last league's first days.
    pub divine_chaos: f64,
    /// Type, name, variant, divines, and 1 for a tier estimate.
    pub items: Vec<(String, String, String, f64, u8)>,
}

impl Day1Table {
    pub fn read(data_dir: &Path) -> Option<Self> {
        serde_json::from_slice(&std::fs::read(data_dir.join("poe2/day1-prices.json")).ok()?).ok()
    }
    /// It stands in for a new league's first week, from a day before it opens.
    pub fn applies(&self, league: &str, now: f64) -> bool {
        poe2_league_start(league).is_some_and(|start| {
            league.strip_prefix("HC ").unwrap_or(league) != self.league && now >= start - DAY_MS && now < start + 7.0 * DAY_MS
        })
    }
}

/// Stand-ins for what poe.ninja doesn't price yet, as blocks of their own. A
/// unique it prices on any base gets none on another, unless only a runic
/// copy is priced.
fn stand_ins(table: &Day1Table, live: &[Category]) -> Vec<String> {
    let mut listed: HashSet<&str> = HashSet::new();
    let mut priced: HashSet<(&str, &str)> = HashSet::new();
    let mut divine = table.divine_chaos;
    for c in live {
        for r in &c.rows {
            let variant = r.variant.as_deref().unwrap_or("");
            priced.insert((&r.name, variant));
            if c.kind.starts_with("Unique") && !is_runic_base(variant) {
                listed.insert(&r.name);
            }
            if c.kind == "Currency" && r.name == "Divine Orb" {
                divine = r.chaos;
            }
        }
    }
    let mut by_type: Vec<(&str, Vec<Row>)> = vec![];
    for (kind, name, variant, divines, tier) in &table.items {
        let chaos = divines * divine;
        if chaos.is_nan() || chaos <= 0.0 || listed.contains(name.as_str()) || priced.contains(&(name.as_str(), variant.as_str())) {
            continue;
        }
        let made = Row {
            variant: (!variant.is_empty()).then(|| variant.clone()),
            est: Some(if *tier != 0 { "tier" } else { "day1" }.into()),
            ..row(name, chaos)
        };
        match by_type.iter_mut().find(|(k, _)| k == kind) {
            Some((_, rows)) => rows.push(made),
            None => by_type.push((kind, vec![made])),
        }
    }
    by_type.iter().map(|(kind, rows)| dense_block(kind, rows, |_| vec![], true)).collect()
}

pub fn row_key(kind: &str, r: &Row) -> String {
    format!("{kind}|{}|{}", r.name, r.variant.as_deref().unwrap_or(""))
}

const DAYS_KEPT: usize = 7;

/// Our own record: one price per item per day the app loaded prices. A day
/// nobody played isn't a gap.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PriceDays {
    /// UTC dates with prices, oldest first, 7 at most.
    pub days: Vec<String>,
    pub prices: BTreeMap<String, Vec<Option<f64>>>,
}

pub fn utc_day(at: f64) -> String {
    let (y, m, d) = js::civil_from_days((at / DAY_MS).floor() as i64);
    format!("{y:04}-{m:02}-{d:02}")
}

impl PriceDays {
    fn is_valid(&self) -> bool {
        self.days.len() <= DAYS_KEPT && self.prices.values().all(|p| p.len() == self.days.len())
    }

    /// Writes today's prices; a later load the same day replaces an earlier one's.
    pub fn record(&mut self, now: f64, today: &BTreeMap<String, f64>) {
        if !self.is_valid() {
            *self = Self::default();
        }
        if today.is_empty() {
            return;
        }
        let date = utc_day(now);
        // A clock set back writes into the last day instead of going back in time.
        if self.days.last().is_none_or(|last| date > *last) {
            self.days.push(date);
            self.prices.values_mut().for_each(|p| p.push(None));
            while self.days.len() > DAYS_KEPT {
                self.days.remove(0);
                self.prices.values_mut().for_each(|p| {
                    p.remove(0);
                });
            }
        }
        let count = self.days.len();
        for (key, chaos) in today.iter().filter(|(_, c)| **c > 0.0) {
            let row = self.prices.entry(key.clone()).or_insert_with(|| vec![None; count]);
            row[count - 1] = Some(*chaos);
        }
        self.prices.retain(|_, p| p.iter().any(Option::is_some));
    }

    /// A row's line in poe.ninja's units (% change from its first priced day),
    /// 7 days long, today last at `chaos`.
    pub fn graph(&self, key: &str, chaos: f64, now: f64) -> Vec<Option<f64>> {
        let mut series = self.prices.get(key).cloned().unwrap_or_else(|| vec![None; self.days.len()]);
        match series.last_mut() {
            Some(last) if self.days.last() == Some(&utc_day(now)) => *last = Some(chaos),
            _ => series.push(Some(chaos)),
        }
        let mut series = series.split_off(series.len().saturating_sub(DAYS_KEPT));
        // Days before the record started take the first recorded price.
        let first = series[0].filter(|v| *v > 0.0);
        let pad = DAYS_KEPT - series.len();
        series.splice(0..0, vec![first; pad]);
        let Some(base) = series.iter().flatten().copied().find(|v| *v > 0.0) else { return vec![Some(0.0); DAYS_KEPT] };
        series.iter().map(|v| v.filter(|v| *v > 0.0).map(|v| js::round((v / base - 1.0) * 10000.0) / 100.0)).collect()
    }
}

/// The daily record on disk, a file per league.
pub struct DaysStore<'a>(pub &'a Path);

const RECORD: &str = "poe2-price-days-";

impl DaysStore<'_> {
    fn file(&self, league: &str) -> std::path::PathBuf {
        // Encoded: a league's name can hold what a file name can't.
        let name: String = js::encode_uri_component(league).replace('*', "%2A").replace('.', "%2E");
        self.0.join(format!("{RECORD}{name}.json"))
    }
    pub fn load(&self, league: &str) -> PriceDays {
        woke_base::file::load(&self.file(league), |b| serde_json::from_slice(b).ok()).unwrap_or_default()
    }
    pub fn save(&self, league: &str, days: &PriceDays) {
        let Ok(json) = serde_json::to_vec(days) else { return };
        // Days gone by can't be asked for again.
        let _ = woke_base::file::keep(&self.file(league), &json);
    }
    /// The records today's page kept (`setup::storage::DAYS`), by league. One of
    /// our own stays unless theirs goes on longer. How many came in.
    pub fn take_over<'b>(&self, theirs: impl Iterator<Item = (&'b str, &'b str)>) -> usize {
        theirs
            .filter(|(league, text)| {
                let Some(days) = serde_json::from_str::<PriceDays>(text).ok().filter(|d| d.is_valid() && !d.days.is_empty()) else { return false };
                let newer = self.load(league).days.last() < days.days.last();
                if newer {
                    self.save(league, &days);
                }
                newer
            })
            .count()
    }
    /// Removes the records of leagues not priced for 30 days.
    pub fn prune(&self, now: f64) {
        for entry in std::fs::read_dir(self.0).into_iter().flatten().flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if !name.starts_with(RECORD) || !name.ends_with(".json") {
                continue;
            }
            // One that can't be read now may be the league being played.
            let Some(days) = std::fs::read(entry.path()).ok().and_then(|b| serde_json::from_slice::<PriceDays>(&b).ok()) else { continue };
            let last = days.days.last().and_then(|d| js::date_parse(d));
            if last.is_none_or(|at| at < now - 30.0 * DAY_MS) {
                let _ = std::fs::remove_file(entry.path());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Days gone by can't be asked for again: a file that can't be read now is neither emptied nor removed.
    #[test]
    fn days_that_cannot_be_read_stay() {
        let dir = std::env::temp_dir().join(format!("woke-days-held-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let store = DaysStore(&dir);
        let at = |d: &str| js::date_parse(d).unwrap();
        let days = |d: &str| serde_json::from_value::<PriceDays>(serde_json::json!({ "days": [d], "prices": { "divine": [2.0] } })).unwrap();
        store.save("Now", &days("2026-12-20"));
        // A folder in its place refuses as a file that another program holds.
        let (file, aside) = (store.file("Now"), dir.join("aside"));
        std::fs::rename(&file, &aside).unwrap();
        std::fs::create_dir(&file).unwrap();
        assert!(store.load("Now").days.is_empty());
        store.prune(at("2026-12-24"));
        std::fs::remove_dir(&file).expect("still there");
        std::fs::rename(&aside, &file).unwrap();
        store.save("Now", &days("2026-12-24"));
        assert_eq!(store.load("Now").days, ["2026-12-20"]);
        store.save("Now", &days("2026-12-24"));
        assert_eq!(store.load("Now").days, ["2026-12-24"]);
        std::fs::write(&file, "{half").unwrap();
        store.prune(at("2026-12-24"));
        assert!(file.exists());
        store.save("Old", &days("2026-10-01"));
        store.prune(at("2026-12-24"));
        assert!(!store.file("Old").exists());
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn days_of_todays_app() {
        let dir = std::env::temp_dir().join(format!("woke-days-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let store = DaysStore(&dir);
        let text = |last: &str| format!(r#"{{"days":["2025-12-20","{last}"],"prices":{{"Made up":[1.5,null]}}}}"#);
        let take = |league: &str, t: &str| store.take_over([(league, t)].into_iter());
        assert_eq!(take("HC Made up/\u{1f600}", &text("2025-12-23")), 1);
        assert_eq!(store.load("HC Made up/\u{1f600}"), serde_json::from_str(&text("2025-12-23")).unwrap());
        // Ours goes on as long or longer.
        assert_eq!((take("HC Made up/\u{1f600}", &text("2025-12-23")), take("HC Made up/\u{1f600}", &text("2025-12-22"))), (0, 0));
        assert_eq!(take("HC Made up/\u{1f600}", &text("2025-12-24")), 1);
        for bad in ["", "{", "null", r#"{"days":[],"prices":{}}"#, r#"{"days":["2025-12-24"],"prices":{"a":[1,2]}}"#] {
            assert_eq!(take("Bad", bad), 0, "{bad}");
        }
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
