//! poe.ninja's PoE 2 prices. Each category is its own answer, priced in the
//! unit it names (divines so far). They become the text PoE 1's reader already
//! searches, in Chaos Orbs, with a 7-day line from our own daily record and, for the days
//! it lacks, from poe.ninja's.

use super::book::{OLD_NAMES, Row, is_runic_base, slug_for_type, type_for_slug};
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

/// A price on each of the last 7 days, today last, as a part of today's.
type Parts = Vec<Option<f64>>;

fn parts(line: &Value) -> Option<Parts> {
    let said = line.get("sparkline").or(line.get("sparkLine"))?.get("data")?.as_array()?;
    let part = |v: &Value| v.as_f64().map(|v| 1.0 + v / 100.0).filter(|p| *p > 0.0);
    let today = part(said.last()?)?;
    // All zeros: poe.ninja has too few prices for a line.
    let told = said.len() == DAYS_KEPT && said.iter().any(|v| v.as_f64().is_some_and(|v| v != 0.0));
    told.then(|| said.iter().map(|v| part(v).map(|p| p / today)).collect())
}
fn times(a: &Parts, b: &Parts) -> Parts {
    a.iter().zip(b).map(|(a, b)| Some((*a)? * (*b)?)).collect()
}

/// What an orb was worth in chaos on those days, by the Currency answer. Each
/// line there is in the currency its item is traded in most.
fn orb_parts(currency: &Value) -> HashMap<String, Parts> {
    let line = |id: &str| list(currency, "lines").find(|l| text(l, "id") == Some(id));
    let in_ = |id: &str, other: &str| line(id).filter(|l| text(l, "maxVolumeCurrency") == Some(other)).and_then(parts);
    let turned = |p: Parts| p.into_iter().map(|v| v.map(|v| 1.0 / v)).collect();
    let mut out = HashMap::from([("chaos".to_string(), vec![Some(1.0); DAYS_KEPT])]);
    // The Divine Orb again at the end: it can be known only by the Exalted Orb.
    for (orb, other) in [("divine", "exalted"), ("exalted", "divine"), ("divine", "exalted")] {
        if out.contains_key(orb) { continue }
        let by_other = || Some(times(&in_(orb, other)?, out.get(other)?));
        if let Some(p) = in_(orb, "chaos").or_else(|| in_("chaos", orb).map(turned)).or_else(by_other) {
            out.insert(orb.into(), p);
        }
    }
    out
}

/// The same of every row of an answer, in chaos, by name and variant.
fn row_parts(source: &Source, reply: &Value, orbs: &HashMap<String, Parts>) -> HashMap<String, Parts> {
    let names: HashMap<&str, &str> = list(reply, "items").filter_map(|i| Some((text(i, "id")?, text(i, "name")?))).collect();
    let primary = reply.get("core").and_then(|c| text(c, "primary"));
    let mut out = HashMap::new();
    for line in list(reply, "lines") {
        let named = if source.exchange {
            text(line, "id").and_then(|id| names.get(id)).map(|was| (OLD_NAMES.iter().find(|(_, old)| old == was).map_or(*was, |(now, _)| *now), None, text(line, "maxVolumeCurrency")))
        } else {
            text(line, "name").filter(|_| text(line, "variant").is_none()).map(|n| (n, item_variant(&source.kind, line), primary))
        };
        let Some((name, variant, coin)) = named else { continue };
        if let Some(p) = coin.and_then(|c| orbs.get(c)).and_then(|orb| Some(times(&parts(line)?, orb))) {
            out.entry(row_key(&source.kind, &Row { variant: variant.map(String::from), ..row(name, 1.0) })).or_insert(p);
        }
    }
    out
}

/// A unique priced from fewer listings than this is left out.
const MIN_LISTINGS: f64 = 3.0;

fn item_variant<'a>(kind: &str, line: &'a Value) -> Option<&'a str> {
    match kind {
        "UniqueFlask" => None,
        "UniqueSanctumRelic" => Some("Relic"),
        _ => text(line, "baseType"),
    }
}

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
        let variant = item_variant(kind, line);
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
    block(kind, rows, |r| (graph(r), None), est)
}

/// `line`: a row's line, and the one to judge it by when that isn't the same.
fn block(kind: &str, rows: &[Row], line: impl Fn(&Row) -> (Vec<Option<f64>>, Option<Vec<Option<f64>>>), est: bool) -> String {
    let quote = |s: &str| Value::from(s).to_string();
    let lines: Vec<String> = rows
        .iter()
        .map(|r| {
            let days = |g: &[Option<f64>]| g.iter().map(|v| v.map_or("null".into(), js::num)).collect::<Vec<_>>().join(",");
            let (graph, judged) = line(r);
            let mut s = format!("{{\"name\":{}", quote(&r.name));
            if let Some(v) = &r.variant {
                s += &format!(",\"variant\":{}", quote(v));
            }
            s += &format!(",\"chaos\":{},\"graph\":[{}]", js::num(r.chaos), days(&graph));
            if let Some(g) = &judged {
                s += &format!(",\"judged\":[{}]", days(g));
            }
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
    let answered = || answers.iter().filter_map(|(s, r)| Some((s, r.as_ref()?)));
    let orbs = answered().find(|(s, _)| s.kind == "Currency").map(|(_, r)| orb_parts(r)).unwrap_or_default();
    let theirs: HashMap<String, Parts> = answered().flat_map(|(s, r)| row_parts(s, r, &orbs)).collect();
    let line = |c: &Category, r: &Row| {
        let key = row_key(&c.kind, r);
        days.lines(&key, r.chaos, now, theirs.get(&key).map_or(&[], |p| p))
    };
    let mut blocks: Vec<String> = kept.iter().map(|c| block(&c.kind, &c.rows, |r| line(c, r), false)).collect();
    if let Some(t) = day1 {
        blocks.extend(stand_ins(t, &kept));
    }
    let live = if kept.iter().any(|c| c.fresh) { "" } else { "\"live\":false," };
    Ok(format!("{{{live}\"overviews\":[{}]{RECORDED}", blocks.join(",")))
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
/// How a download ends whose lines are the app's own record.
pub(super) const RECORDED: &str = ",\"recorded\":true}";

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

/// Prices as % change from the first of them.
fn in_percent(prices: Vec<Option<f64>>) -> Vec<Option<f64>> {
    let Some(base) = prices.iter().flatten().copied().next() else { return prices };
    prices.iter().map(|v| v.map(|v| js::round((v / base - 1.0) * 10000.0) / 100.0)).collect()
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
    /// a week long, today last at `chaos`. `theirs`: poe.ninja's own days, for
    /// those the app didn't run on. A day neither has a price of is empty.
    pub fn graph(&self, key: &str, chaos: f64, now: f64, theirs: &[Option<f64>]) -> Vec<Option<f64>> {
        let today = (now / DAY_MS).floor();
        let mut week = vec![None; DAYS_KEPT];
        for (day, price) in self.days.iter().zip(self.prices.get(key).into_iter().flatten()) {
            let ago = js::date_parse(day).map_or(-1.0, |d| today - (d / DAY_MS).floor());
            if ago >= 1.0 && ago < DAYS_KEPT as f64 {
                week[DAYS_KEPT - 1 - ago as usize] = price.filter(|v| *v > 0.0);
            }
        }
        for (day, part) in week.iter_mut().zip(theirs) {
            *day = day.or(part.map(|p| p * chaos).filter(|v| *v > 0.0));
        }
        week[DAYS_KEPT - 1] = Some(chaos).filter(|v| *v > 0.0);
        in_percent(week)
    }

    /// The line a price is judged by (thin, priced only today): the last 7 days
    /// written down side by side, however long ago they were, so a day nobody
    /// played isn't a gap. Days before the record count as its first one did,
    /// or every price would look new in the record's first week.
    pub fn judged(&self, key: &str, chaos: f64, now: f64) -> Vec<Option<f64>> {
        let real = |v: f64| Some(v).filter(|v| *v > 0.0);
        let mut row: Vec<_> = self.prices.get(key).map_or_else(|| vec![None; self.days.len()], |p| p.iter().map(|v| v.and_then(real)).collect());
        if self.days.last().is_some_and(|d| *d == utc_day(now)) { row.pop(); }
        row.push(real(chaos));
        let row = &row[row.len().saturating_sub(DAYS_KEPT)..];
        in_percent(std::iter::repeat_n(row[0], DAYS_KEPT - row.len()).chain(row.iter().copied()).collect())
    }

    /// `graph`, and `judged` when it isn't the same.
    fn lines(&self, key: &str, chaos: f64, now: f64, theirs: &[Option<f64>]) -> (Vec<Option<f64>>, Option<Vec<Option<f64>>>) {
        let (graph, judged) = (self.graph(key, chaos, now, theirs), self.judged(key, chaos, now));
        let other = judged != graph;
        (graph, other.then_some(judged))
    }

    /// Both records' days, for one that was kept in two places. What `self` has of a day stays.
    pub fn joined(&self, other: &PriceDays) -> PriceDays {
        let mut all: BTreeMap<&str, Vec<(&PriceDays, usize)>> = BTreeMap::new();
        for from in [self, other].into_iter().filter(|d| d.is_valid()) {
            for (i, d) in from.days.iter().enumerate() {
                all.entry(d).or_default().push((from, i));
            }
        }
        let kept: Vec<_> = all.into_iter().rev().take(DAYS_KEPT).collect::<Vec<_>>().into_iter().rev().collect();
        let mut out = PriceDays { days: kept.iter().map(|(d, _)| d.to_string()).collect(), ..Default::default() };
        for key in self.prices.keys().chain(other.prices.keys()) {
            if !out.prices.contains_key(key) {
                let row: Vec<_> = kept.iter().map(|(_, at)| at.iter().find_map(|(from, i)| *from.prices.get(key)?.get(*i)?)).collect();
                if row.iter().any(Option::is_some) {
                    out.prices.insert(key.clone(), row);
                }
            }
        }
        out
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
    /// A record that lacks days this app was open on takes them from the prices
    /// that Market saved those days (background/src/files/market.rs), by the same
    /// names. `kinds`: the categories a download has. Whether any came in.
    pub fn fill(&self, league: &str, days: &mut PriceDays, kinds: &[&str], now: f64) -> bool {
        let folder = self.0.join("woke-market-poe2").join(woke_base::text::safe_name(league)).join("daily");
        let mut found = PriceDays::default();
        for ago in (1..DAYS_KEPT).rev() {
            let day = utc_day(now - ago as f64 * DAY_MS);
            if days.days.contains(&day) { continue }
            let Ok(text) = std::fs::read(folder.join(format!("{day}.json"))) else { continue };
            #[derive(Deserialize)]
            struct Saved { #[serde(rename = "type")] kind: String, name: String, #[serde(default)] variant: String, chaos: f64 }
            let Ok(rows) = serde_json::from_slice::<Vec<Saved>>(&text) else { continue };
            // Market files a category under PoE 1's name for it where there is one.
            let of: HashMap<&str, &str> = kinds.iter().map(|k| (type_for_slug(&slug_for_type(k, true), k, true), *k)).collect();
            let prices = rows.into_iter().filter(|r| r.chaos > 0.0).filter_map(|r| Some((format!("{}|{}|{}", of.get(&*r.kind)?, r.name, r.variant), vec![Some(r.chaos)]))).collect::<BTreeMap<_, _>>();
            if !prices.is_empty() {
                found = found.joined(&PriceDays { days: vec![day], prices });
            }
        }
        let more = !found.days.is_empty();
        if more { *days = days.joined(&found) }
        more
    }
    /// The records today's page kept (`setup::storage::DAYS`), by league. One of
    /// our own gets the days it lacks: days gone by can't be asked for again. How many came in.
    pub fn take_over<'b>(&self, theirs: impl Iterator<Item = (&'b str, &'b str)>) -> usize {
        theirs
            .filter(|(league, text)| {
                let Some(days) = serde_json::from_str::<PriceDays>(text).ok().filter(|d| d.is_valid() && !d.days.is_empty()) else { return false };
                let ours = self.load(league);
                let both = ours.joined(&days);
                let more = both.days != ours.days;
                if more {
                    self.save(league, &both);
                }
                more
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
    /// Guy's record of 25 December: one record had taken the other's place, and Market's own files still had the day.
    #[test]
    fn a_lost_day_comes_back_from_the_saved_prices() {
        let dir = std::env::temp_dir().join(format!("woke-days-filled-{}", std::process::id()));
        let daily = dir.join("woke-market-poe2/Made up/daily");
        std::fs::create_dir_all(&daily).unwrap();
        let row = |kind: &str, name: &str, variant: &str, chaos: f64| serde_json::json!({ "date": "x", "ts": 1, "type": kind, "name": name, "variant": variant, "chaos": chaos, "gaps": 0 });
        let kind = type_for_slug(&slug_for_type("Essences", true), "Essences", true);
        assert_ne!(kind, "Essences");
        std::fs::write(daily.join("2025-12-23.json"), serde_json::json!([row(kind, "Essence of X", "", 3.0), row("UniqueWeapon", "Hymn", "Oak", 7.0), row("Gone", "Y", "", 1.0)]).to_string()).unwrap();
        // One that is there already, and a broken one.
        std::fs::write(daily.join("2025-12-24.json"), serde_json::json!([row("UniqueWeapon", "Hymn", "Oak", 99.0)]).to_string()).unwrap();
        std::fs::write(daily.join("2025-12-22.json"), "[{").unwrap();
        let now = js::date_parse("2025-12-25").unwrap() + 1.0;
        let mut days: PriceDays = serde_json::from_value(serde_json::json!({ "days": ["2025-12-24", "2025-12-25"], "prices": { "UniqueWeapon|Hymn|Oak": [8.0, 9.0] } })).unwrap();
        let store = DaysStore(&dir);
        assert!(store.fill("Made up", &mut days, &["Essences", "UniqueWeapon"], now));
        assert_eq!(days.days, ["2025-12-23", "2025-12-24", "2025-12-25"]);
        assert_eq!((&days.prices["UniqueWeapon|Hymn|Oak"], &days.prices["Essences|Essence of X|"], days.prices.len()), (&vec![Some(7.0), Some(8.0), Some(9.0)], &vec![Some(3.0), None, None], 2));
        assert!(!store.fill("Made up", &mut days, &["Essences", "UniqueWeapon"], now));
        std::fs::remove_dir_all(dir).unwrap();
    }
}
