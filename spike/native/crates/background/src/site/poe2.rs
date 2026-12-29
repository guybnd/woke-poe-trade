//! Your PoE 2 stash. The game has no stash page for it, but the trade site
//! lists what is in your public tabs. A search shows 100 items at most, so
//! the stash is asked for in ever smaller parts, and only items not read
//! before are fetched. Price checks come first: a third of every limit, a
//! wait while one is under way, and a stop at any "slow down". Ported from
//! main/src/woke/personal/poe2-stash-sync.ts.
use super::items::{jn, re, s, sale_fields};
use super::run::{AppRun, Shared};
use super::trade::{Tool, TradeKind};
use super::{Fail, Reader, Reply, SIGNED_OUT, SITE, history};
use crate::files::{Turns, league_name, read_strict, write};
use crate::game::Game;
use crate::json::{fields, num, parse, rows, string, text, utf8};
use serde::Deserialize;
use serde_json::value::RawValue;
use serde_json::{Map, Value, json};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::sync::mpsc::{Receiver, Sender};
use woke_net::http::{Headers, Request};
use woke_net::js::encode_uri_component;
use woke_base::sync::{Anyway, on_panic};

/// Quiet syncs, between maps.
const AUTO_EVERY_MS: f64 = 60. * 60_000.;
/// Sync now, after the last sync of any kind.
const MANUAL_GAP_MS: f64 = 15. * 60_000.;
/// Per sync, 10 items each: the rest comes on the next one.
const MAX_FETCHES: usize = 100;
const MAX_SEARCHES: usize = 80;
/// The site's 5-minute window: a sync that used its third of it carries on.
const MAX_WAIT_MS: f64 = 5. * 60_000.;
/// Price checks made during a pause push its end out.
const MAX_PAUSE_MS: f64 = 15. * 60_000.;
/// A wait worth telling: the usual gap between calls is shorter.
const TELL_WAIT_MS: f64 = 15_000.;
const MAX_BUSY_MS: f64 = 3. * 60_000.;
const FETCH_IDS: usize = 10;
/// Items read longer ago are read again when calls are left.
const REFRESH_MS: f64 = 24. * 3_600_000.;
/// For reading stacks again in turn.
const STACK_FETCHES: usize = 10;
/// Searches for changed items, past MAX_SEARCHES.
const CHANGED_SEARCHES: usize = 10;
const INDEXED: [(&str, f64); 9] =
    [("1hour", 1.), ("3hours", 3.), ("12hours", 12.), ("1day", 24.), ("3days", 72.), ("1week", 168.), ("2weeks", 336.), ("1month", 720.), ("2months", 1440.)];
const INDEX_LAG_MS: f64 = 20. * 60_000.;

/// The site's categories, and what the windows call them.
const CATEGORIES: [(&str, &str); 10] = [
    ("weapon", "Weapons"),
    ("armour", "Armour"),
    ("accessory", "Jewellery"),
    ("gem", "Gems"),
    ("jewel", "Jewels"),
    ("flask", "Flasks and charms"),
    ("map", "Waystones and fragments"),
    ("card", "Cards"),
    ("sanctum.relic", "Relics"),
    ("currency", "Currency"),
];
/// Not a category: gear counts its uniques only.
pub const NON_UNIQUE: &str = "nonunique";
const GEAR: [&str; 4] = ["weapon", "armour", "accessory", "jewel"];
const PRICE_CUTS: [f64; 9] = [0., 1., 3., 10., 30., 100., 300., 1000., 5000.];
/// When kinds and prices are used up: whole numbers, both ends included.
const STACK_CUTS: [f64; 8] = [1., 2., 5., 10., 20., 50., 100., 1000.];
const ILVL_CUTS: [f64; 7] = [1., 65., 75., 80., 81., 82., 84.];
const ILVL_TOP: f64 = 100.;

re!(BETWEEN_MAPS, r#"(?i-u:Generating level [0-9]+ area ")((?i-u:Hideout)[^"]*|[^"]*(?i-u:_town))""#);

/// Currency first, so that a search cap never leaves the stacks unlisted.
fn list_order() -> impl Iterator<Item = &'static str> {
    std::iter::once("currency").chain(CATEGORIES.iter().map(|c| c.0).filter(|c| *c != "currency"))
}

fn sub_categories(category: &str) -> &'static [&'static str] {
    match category {
        "weapon" => &["weapon.onemelee", "weapon.unarmed", "weapon.twomelee", "weapon.ranged", "weapon.caster", "weapon.talisman"],
        "armour" => &["armour.helmet", "armour.chest", "armour.gloves", "armour.boots", "armour.quiver", "armour.shield", "armour.focus", "armour.buckler"],
        "accessory" => &["accessory.amulet", "accessory.belt", "accessory.ring"],
        "gem" => &["gem.activegem", "gem.supportgem", "gem.metagem"],
        "flask" => &["flask.life", "flask.mana", "flask.charm"],
        "map" => &["map.waystone", "map.fragment", "map.logbook", "map.breachstone", "map.barya", "map.bosskey", "map.ultimatum", "map.tablet"],
        _ => &[],
    }
}

/// What can be left out, with its name.
pub fn exclusions() -> impl Iterator<Item = (&'static str, &'static str)> {
    std::iter::once((NON_UNIQUE, "Rare and magic gear")).chain(CATEGORIES)
}

pub fn clean_exclusions<'a>(keys: impl IntoIterator<Item = &'a Value>) -> Vec<&'static str> {
    let mut out = vec![];
    for k in keys {
        if let Some((k, _)) = exclusions().find(|(e, _)| k.as_str() == Some(e))
            && !out.contains(&k)
        {
            out.push(k);
        }
    }
    out
}

fn left_out(category: &str, frame: Option<f64>, excluded: &[&str]) -> bool {
    !category.is_empty()
        && (excluded.contains(&category) || excluded.contains(&NON_UNIQUE) && GEAR.contains(&category) && ![Some(3.), Some(9.)].contains(&frame))
}

fn item_left_out(i: &Value, excluded: &[&str]) -> bool {
    left_out(s(&i["category"]), i["frameType"].as_f64(), excluded)
}

pub fn enters_hub(lines: &[String]) -> bool {
    lines.iter().any(|l| BETWEEN_MAPS.is_match(l))
}

type Band = (f64, Option<f64>);
fn band(b: Band) -> Value {
    match b {
        (min, None) => json!({ "min": jn(min) }),
        (min, Some(max)) => json!({ "min": jn(min), "max": jn(max) }),
    }
}

/// One search: a part of the stash.
#[derive(Clone, Copy, Default)]
struct Bucket {
    category: Option<&'static str>,
    sub: bool,
    /// None: any kind of sale. "buyout" is the only one with a price to split by.
    sale: Option<&'static str>,
    price: Option<Band>,
    rarity: Option<&'static str>,
    stack: Option<Band>,
    ilvl: Option<Band>,
    /// Only what changed within this.
    indexed: Option<&'static str>,
}

impl Bucket {
    /// Gear asks for uniques only while the rest of it is left out.
    fn of(category: &'static str, excluded: &[&str]) -> Bucket {
        let unique = excluded.contains(&NON_UNIQUE) && GEAR.contains(&category);
        Bucket { category: Some(category), rarity: unique.then_some("unique"), ..Bucket::default() }
    }

    fn top(&self) -> Option<&'static str> {
        let c = self.category?;
        CATEGORIES.iter().map(|t| t.0).find(|t| c.strip_prefix(t).is_some_and(|rest| rest.is_empty() || rest.starts_with('.')))
    }

    fn body(&self, account: &str) -> String {
        let option = |v: &str| json!({ "option": v });
        let mut trade = Map::new();
        trade.insert("account".into(), json!({ "input": account }));
        if self.sale != Some("buyout") {
            trade.insert("sale_type".into(), option(self.sale.unwrap_or("any")));
        }
        if let Some(i) = self.indexed {
            trade.insert("indexed".into(), option(i));
        }
        if let Some(p) = self.price {
            trade.insert("price".into(), band(p));
        }
        let mut kind = Map::new();
        for (key, v) in [("category", self.category.map(option)), ("rarity", self.rarity.map(option)), ("ilvl", self.ilvl.map(band))] {
            if let Some(v) = v {
                kind.insert(key.into(), v);
            }
        }
        let mut filters = json!({ "trade_filters": { "filters": trade } });
        if !kind.is_empty() {
            filters["type_filters"] = json!({ "filters": kind });
        }
        if let Some(b) = self.stack {
            filters["misc_filters"] = json!({ "filters": { "stack_size": band(b) } });
        }
        text(&json!({ "query": { "status": { "option": "any" }, "filters": filters }, "sort": { "price": "asc" } }))
    }

    /// The last resort: by stack size or item level. What has neither falls
    /// out of every band, and counts as unseen, never as gone.
    fn last_split(self) -> Vec<Bucket> {
        let bands = |cuts: &[f64], top: Option<f64>| -> Vec<Band> { cuts.iter().enumerate().map(|(i, min)| (*min, cuts.get(i + 1).map(|n| n - 1.).or(top))).collect() };
        if self.category == Some("currency") {
            let parts = self.stack.map_or_else(|| bands(&STACK_CUTS, None), halve);
            return parts.into_iter().map(|b| Bucket { stack: Some(b), ..self }).collect();
        }
        let parts = self.ilvl.map_or_else(|| bands(&ILVL_CUTS, Some(ILVL_TOP)), halve);
        parts.into_iter().map(|b| Bucket { ilvl: Some(b), ..self }).collect()
    }

    /// Kinds first, then prices. None: it can't be split any further.
    fn split(self) -> Vec<Bucket> {
        let Some(category) = self.category else { return list_order().map(|c| Bucket { category: Some(c), ..Bucket::default() }).collect() };
        if self.sale.is_none() {
            return ["buyout", "priced_with_info", "unpriced"].map(|sale| Bucket { sale: Some(sale), ..self }).into();
        }
        let subs = sub_categories(category);
        if !self.sub && !subs.is_empty() {
            return subs.iter().map(|c| Bucket { category: Some(c), sub: true, ..self }).collect();
        }
        if self.rarity.is_none() && category != "currency" {
            return ["normal", "magic", "rare", "unique"].map(|r| Bucket { rarity: Some(r), ..self }).into();
        }
        if self.sale != Some("buyout") || self.stack.is_some() || self.ilvl.is_some() {
            return self.last_split();
        }
        let Some((min, max)) = self.price else {
            return PRICE_CUTS.iter().enumerate().map(|(i, min)| Bucket { price: Some((*min, PRICE_CUTS.get(i + 1).copied())), ..self }).collect();
        };
        let mid = match max {
            None => min.max(1.) * 4.,
            Some(max) if min > 0. => (min * max).sqrt(),
            Some(max) => max / 2.,
        };
        let mid = woke_core::js::round(mid * 100.) / 100.;
        // Narrow enough: many items at one price.
        if max.is_some_and(|max| max - min < 0.02 || mid <= min || mid >= max) {
            return self.last_split();
        }
        vec![Bucket { price: Some((min, Some(mid))), ..self }, Bucket { price: Some((mid, max)), ..self }]
    }

    fn describe(&self) -> String {
        let n = woke_net::js::num;
        let range = |b: Band| format!("{}-{}", n(b.0), b.1.map_or(String::new(), n));
        let parts = [
            self.category.unwrap_or("all").to_string(),
            self.sale.unwrap_or("").to_string(),
            self.price.map_or(String::new(), |b| format!("{}ex", range(b))),
            self.rarity.unwrap_or("").to_string(),
            self.stack.map_or(String::new(), |b| format!("stack {}", range(b))),
            self.ilvl.map_or(String::new(), |b| format!("ilvl {}", range(b))),
        ];
        parts.into_iter().filter(|p| !p.is_empty()).collect::<Vec<_>>().join(" ")
    }
}

/// A whole-number band in two; none when it is one value already.
fn halve((min, max): Band) -> Vec<Band> {
    let Some(max) = max else { return vec![(min, Some(min * 4. - 1.)), (min * 4., None)] };
    if max <= min {
        return vec![];
    }
    let mid = ((min + max) / 2.).floor();
    vec![(min, Some(mid)), (mid + 1., Some(max))]
}

/// The shortest of the site's choices that covers the gap and its own lag.
fn changed_window(since: f64) -> Option<&'static str> {
    let hours = (since + INDEX_LAG_MS) / 3_600_000.;
    INDEXED.iter().find(|w| w.1 >= hours).map(|w| w.0)
}

struct Found {
    id: String,
    total: i64,
    ids: Vec<String>,
}

fn read_search(body: &str) -> Option<Found> {
    let r = parse(body.as_bytes()).ok()?;
    let ids: Vec<String> = r["result"].as_array()?.iter().filter_map(Value::as_str).map(str::to_string).collect();
    Some(Found { id: r["id"].as_str()?.into(), total: r["total"].as_f64().map_or(ids.len() as i64, |n| n as i64), ids })
}

/// One listing: the item, where it is, and its price note.
fn listing(e: &Value, read_at: f64) -> Option<Value> {
    let (item, listing) = (&e["item"], &e["listing"]);
    let id = [&e["id"], &item["id"]].into_iter().map(s).find(|id| !id.is_empty()).filter(|_| item.is_object() && listing.is_object())?;
    let mut out = Map::new();
    out.insert("id".into(), id.into());
    sale_fields(item, &mut out);
    let (stash, price) = (&listing["stash"], &listing["price"]);
    let place = |k: &str| if stash[k].is_number() { stash[k].clone() } else { json!(0) };
    let priced = price["amount"].as_f64().is_some_and(|n| n > 0.) && !s(&price["currency"]).is_empty();
    let rest = [
        ("tab", s(&stash["name"]).into()),
        ("x", place("x")),
        ("y", place("y")),
        ("ask", if priced { json!({ "amount": price["amount"], "currency": price["currency"] }) } else { Value::Null }),
        ("indexed", jn(woke_net::js::date_parse(s(&listing["indexed"])).unwrap_or(0.))),
        ("readAt", jn(read_at)),
    ];
    out.extend(rest.map(|(k, v)| (k.to_string(), v)));
    Some(out.into())
}

fn read_fetch(body: &str, read_at: f64) -> Option<Vec<Value>> {
    let json = parse(body.as_bytes()).ok()?;
    Some(json["result"].as_array()?.iter().filter_map(|e| listing(e, read_at)).collect())
}

type Requests = Map<String, Value>;

#[derive(Clone, Default)]
pub struct Status {
    running: bool,
    phase: Option<&'static str>,
    progress: Option<(usize, usize)>,
    waiting: usize,
    unseen: i64,
    error: Option<Fail>,
    requests: Requests,
    /// Paused for its share of the allowance: when it goes on by itself.
    /// The outer None: not said in this sync yet.
    resume_at: Option<Option<f64>>,
}

impl Status {
    fn put(&self, out: &mut Map<String, Value>, error: Option<&Fail>) {
        let fields = [
            ("running", self.running.into()),
            ("phase", self.phase.into()),
            ("progress", self.progress.map(|(done, total)| json!({ "done": done, "total": total })).into()),
            ("waiting", self.waiting.into()),
            ("unseen", self.unseen.into()),
            ("error", error.map(Fail::json).into()),
            ("requests", self.requests.clone().into()),
        ];
        out.extend(fields.map(|(k, v)| (k.to_string(), v)));
        if let Some(at) = self.resume_at {
            out.insert("resumeAt".into(), at.map(jn).into());
        }
    }
}

/// Of any league: the last sync, and the end of the site's "slow down".
#[derive(Clone, Copy, Default)]
struct Gate {
    at: f64,
    retry_at: f64,
}

#[derive(Default)]
struct State {
    running: Option<String>,
    starting: bool,
    status: Status,
    status_league: Option<String>,
    /// Switched off: a sync under way ends at its next call.
    cancelled: bool,
    logged_out: bool,
    /// Another game was started, whose reader goes on from here: the same.
    over: bool,
    gate: Option<Gate>,
    /// Put back when a sync can't start.
    gate_before: f64,
}

/// Of this run of the app.
#[derive(Default)]
pub struct Times {
    last_auto: f64,
    pause_end: f64,
}

pub struct Poe2 {
    dir: PathBuf,
    search: Shared,
    fetch: Shared,
    times: Arc<Mutex<Times>>,
    state: Mutex<State>,
    writing: Turns,
}

/// A saved stash with its items left as text.
#[derive(Deserialize)]
struct File<'a> {
    #[serde(borrow)]
    version: Option<&'a RawValue>,
    #[serde(borrow)]
    account: Option<&'a RawValue>,
    #[serde(borrow)]
    items: Option<&'a RawValue>,
    #[serde(borrow, rename = "readAt")]
    read_at: Option<&'a RawValue>,
}

/// What is asked of a stash file, looked through once: megabytes.
struct Parts {
    read_at: Option<f64>,
    items: Option<std::ops::Range<usize>>,
}

impl Parts {
    fn of(text: &str, f: &File) -> Parts {
        let at = |i: &RawValue| i.get().as_ptr() as usize - text.as_ptr() as usize;
        Parts { read_at: num(f.read_at), items: f.items.map(|i| at(i)..at(i) + i.get().len()) }
    }
}

#[derive(Deserialize)]
struct Kind<'a> {
    #[serde(borrow)]
    category: Option<&'a RawValue>,
    #[serde(borrow, rename = "frameType")]
    frame: Option<&'a RawValue>,
}

fn empty(league: &str, account: &str) -> Map<String, Value> {
    let v = json!({ "version": 1, "league": league, "account": account, "items": [], "listedAt": null, "listed": null, "readAt": null });
    v.as_object().cloned().unwrap_or_default()
}

fn names(list: &Value) -> Vec<&str> {
    list.as_array().into_iter().flatten().filter_map(Value::as_str).collect()
}

fn array(rows: &[&str]) -> String {
    format!("[{}]", rows.join(","))
}

impl Poe2 {
    pub fn new(dir: PathBuf, game: Game, run: &AppRun) -> Self {
        Poe2 { dir, search: run.search.clone(), fetch: run.fetch.clone(), times: run.times(game).poe2.clone(), state: Mutex::default(), writing: Turns::default() }
    }

    /// The switch: off ends a sync at its next call, on again before that lets it go on.
    pub fn cancel(&self, off: bool) {
        self.state.lock().anyway().cancelled = off;
    }
    /// Ends a sync under way at its next call, with what it read kept, and
    /// starts no other.
    pub fn leave(&self) {
        self.state.lock().anyway().over = true;
    }
    pub fn signed_out(&self) {
        self.state.lock().anyway().logged_out = true;
    }
    pub fn pause(&self, until: f64) {
        self.times.lock().anyway().pause_end = until;
    }
    pub fn paused_until(&self, now: f64) -> Option<f64> {
        Some(self.times.lock().anyway().pause_end).filter(|end| *end > now)
    }

    /// The player's own trade calls say what the site counts.
    pub fn on_trade(&self, kind: TradeKind, status: u16, headers: &Headers, now: f64) {
        match kind {
            TradeKind::Search => self.search.lock().anyway().update(status, headers, now),
            TradeKind::Fetch => self.fetch.lock().anyway().update(status, headers, now),
            TradeKind::Other => {}
        }
    }

    fn file(&self, league: &str) -> PathBuf {
        self.dir.join(format!("{}.json", league_name(&league.into())))
    }

    fn gate(&self) -> Gate {
        let mut st = self.state.lock().anyway();
        *st.gate.get_or_insert_with(|| {
            let g = std::fs::read(self.dir.join("_last-sync.json")).ok().and_then(|b| parse(&b).ok()).unwrap_or_default();
            Gate { at: g["at"].as_f64().unwrap_or(0.), retry_at: g["retryAt"].as_f64().unwrap_or(0.) }
        })
    }

    fn set_gate(&self, at: f64, retry_at: Option<f64>) {
        let old = self.gate();
        let g = Gate { at, retry_at: retry_at.unwrap_or(old.retry_at) };
        self.state.lock().anyway().gate = Some(g);
        let _one = self.writing.wait();
        let _ = write(&self.dir.join("_last-sync.json"), &text(&json!({ "at": jn(g.at), "retryAt": jn(g.retry_at) })));
    }

    /// 15 minutes after the last sync of any league, and not before the
    /// site's "slow down" ends. A time still to come was saved by a clock
    /// that was ahead.
    fn next_sync(&self, read_at: Option<f64>, g: Gate, now: f64) -> f64 {
        let last = if self.state.lock().anyway().status.running { now } else { [g.at, read_at.unwrap_or(0.)].into_iter().filter(|t| *t <= now).fold(0., f64::max) };
        (last + MANUAL_GAP_MS).max(g.retry_at)
    }
    fn next_sync_at(&self, read_at: Option<f64>, now: f64) -> Value {
        Some(self.next_sync(read_at, self.gate(), now)).filter(|n| *n > now).map(jn).into()
    }

    /// Net worth's history, with a point added first when there is one.
    pub fn history(&self, league: &str, point: &Value) -> Result<Value, String> {
        let file = self.dir.join(format!("{}.history.json", league_name(&league.into())));
        let _one = self.writing.wait();
        let h = history::read(read_strict(&file)?, league);
        let Some(p) = history::clean_point(point) else { return Ok(h) };
        let next = history::add(h, league, p);
        write(&file, &text(&next))?;
        Ok(next)
    }

    fn tabs_file(&self, league: &str) -> PathBuf {
        self.dir.join(format!("{}.tabs.json", league_name(&league.into())))
    }
    /// Which tabs were left out, by name, and which there were to pick from.
    /// Null: this account never picked in this league.
    pub fn tabs(&self, league: &str, account: Option<&str>) -> Value {
        let Some(v) = read_strict(&self.tabs_file(league)).ok().flatten() else { return Value::Null };
        if !v["out"].is_array() || account.is_some_and(|a| s(&v["account"]) != a) {
            return Value::Null;
        }
        json!({ "out": names(&v["out"]), "known": names(&v["known"]) })
    }
    pub fn pick_tabs(&self, league: &str, account: &str, args: &Value) -> Result<Value, String> {
        let _one = self.writing.wait();
        let out = names(&args["out"]);
        write(&self.tabs_file(league), &text(&json!({ "version": 1, "league": league, "account": account, "out": out, "known": names(&args["known"]) })))?;
        Ok(self.tabs(league, Some(account)))
    }

    /// The saved stash, unless it is another account's.
    fn cache(&self, league: &str, account: Option<&str>) -> Option<(String, Parts)> {
        let file = utf8(std::fs::read(self.file(league)).ok()?);
        let f: File = serde_json::from_str(&file).ok()?;
        let mine = f.version?.get() == "1" && f.items?.get().starts_with('[') && account.is_none_or(|a| string(f.account).as_deref() == Some(a));
        let parts = mine.then(|| Parts::of(&file, &f))?;
        Some((file, parts))
    }

    pub fn status(&self, league: &str) -> Status {
        let st = self.state.lock().anyway();
        if st.status_league.as_deref() == Some(league) { st.status.clone() } else { Status::default() }
    }

    /// The file and how a sync is going, as JSON text.
    /// `begun`: how the sync this asked for stood, and when it has the file.
    pub fn reply(&self, r: &Reader, league: &str, account: Option<&str>, begun: Option<(Status, Receiver<()>)>) -> String {
        // The status first: a sync that ends meanwhile then shows as still
        // running, never as old items marked done.
        let (status, opened) = match begun {
            Some((status, opened)) => (status, Some(opened)),
            None => (self.status(league), None),
        };
        let (file, parts) = self.cache(league, account).unwrap_or_else(|| {
            // One that can't be read ends the sync at once, and Sync now is
            // free again: told in this answer, as today.
            if let Some(opened) = opened.filter(|_| self.file(league).exists()) {
                let _ = opened.recv();
            }
            (text(&empty(league, account.unwrap_or(""))), Parts { read_at: None, items: None })
        });
        let now = r.site.now();
        let error = status.error.as_ref().filter(|e| !(e.kind == "rate-limited" && e.retry_at.is_some_and(|at| at <= now)));
        self.shown(r, file, parts, &status, error, self.tabs(league, account), now)
    }

    /// A stash file's text with the rest of the reply in it. Items of left-out
    /// categories never reach the windows.
    #[allow(clippy::too_many_arguments)]
    fn shown(&self, r: &Reader, mut file: String, parts: Parts, status: &Status, error: Option<&Fail>, tabs: Value, now: f64) -> String {
        let excluded = r.excluded();
        let mut more = Map::new();
        status.put(&mut more, error);
        more.insert("nextSyncAt".into(), self.next_sync_at(parts.read_at, now));
        more.insert("excluded".into(), json!(excluded));
        more.insert("tabChoice".into(), tabs);
        let more = text(&more);
        if let Some(at) = parts.items.filter(|_| !excluded.is_empty()) {
            let kept = |raw: &&RawValue| {
                let k: Option<Kind> = fields(raw);
                !k.is_some_and(|k| left_out(&string(k.category).unwrap_or_default(), num(k.frame), &excluded))
            };
            let list: Vec<&str> = rows(&file[at.clone()]).unwrap_or_default().into_iter().filter(kept).map(RawValue::get).collect();
            let list = array(&list);
            file.replace_range(at, &list);
        }
        file.truncate(file.trim_end().len());
        if file.ends_with('}') {
            file.pop();
        }
        file.push(',');
        file.push_str(&more[1..]);
        file
    }

    fn change(&self, league: &str, change: impl FnOnce(&mut Status)) {
        let mut st = self.state.lock().anyway();
        if st.status_league.as_deref() != Some(league) {
            st.status = Status::default();
            st.status_league = Some(league.into());
        }
        change(&mut st.status);
    }

    /// While it runs: the status only. The items change at its end.
    fn progress(&self, r: &Reader, league: &str, change: impl FnOnce(&mut Status)) {
        self.change(league, change);
        let mut out = Map::new();
        out.insert("league".into(), league.into());
        out.insert("statusOnly".into(), true.into());
        let status = self.state.lock().anyway().status.clone();
        status.put(&mut out, status.error.as_ref());
        out.insert("nextSyncAt".into(), self.next_sync_at(None, r.site.now()));
        r.site.event("poe2-stash", out.into());
    }

    /// Whether a sync is due, and if so says it has begun. `run` does it.
    pub fn begin(&self, r: &Reader, league: &str, account: &str, manual: bool) -> bool {
        {
            let mut st = self.state.lock().anyway();
            let now = r.site.now();
            let t = self.times.lock().anyway();
            if !r.site.live() || st.over || st.running.is_some() || st.starting || t.pause_end > now || !manual && now - t.last_auto < AUTO_EVERY_MS {
                return false;
            }
            st.starting = true;
        }
        let ended = on_panic(|| self.broke(r, league));
        let due = self.due(r, league, account, manual);
        if due {
            self.set_gate(r.site.now(), None);
            self.progress(r, league, |_| {});
        }
        drop(ended);
        self.state.lock().anyway().starting = false;
        due
    }

    /// A sync that ended in a panic isn't under way.
    fn broke(&self, r: &Reader, league: &str) {
        let mut st = self.state.lock().anyway();
        (st.starting, st.running) = (false, None);
        (st.status.running, st.status.phase, st.status.progress) = (false, None, None);
        st.status.error = Some(Fail::new("failed", super::BROKE));
        drop(st);
        self.progress(r, league, |_| {});
    }

    fn due(&self, r: &Reader, league: &str, account: &str, manual: bool) -> bool {
        let read_at = self.cache(league, Some(account)).and_then(|f| f.1.read_at);
        let (g, now) = (self.gate(), r.site.now());
        if !r.site.live() || now < g.retry_at || manual && now < self.next_sync(read_at, g, now) {
            return false;
        }
        let mut st = self.state.lock().anyway();
        let mut t = self.times.lock().anyway();
        // After a restart the hour runs from the last sync the file knows.
        if !manual && t.last_auto == 0. && g.at <= now && now - g.at < AUTO_EVERY_MS {
            return false;
        }
        (t.last_auto, st.cancelled, st.logged_out, st.gate_before) = (now, false, false, g.at);
        st.running = Some(league.into());
        let resume_at = st.status.resume_at.filter(|_| st.status_league.as_deref() == Some(league));
        st.status = Status { running: true, phase: Some("listing"), resume_at, ..Status::default() };
        st.status_league = Some(league.into());
        true
    }

    /// The sync `begin` said is due. Takes minutes.
    /// `opened` hears when the saved stash was read, or couldn't be.
    pub fn run(&self, r: &Reader, league: &str, account: &str, opened: Sender<()>) {
        let ended = on_panic(|| self.broke(r, league));
        let done = self.sync(r, league, account, opened);
        drop(ended);
        self.state.lock().anyway().running = None;
        if let Ok(v) = parse(done.as_bytes()) {
            r.site.event("poe2-stash", v);
        }
    }

    fn sync(&self, r: &Reader, league: &str, account: &str, opened: Sender<()>) -> String {
        let old = match read_strict(&self.file(league)) {
            Ok(old) => old.filter(|o| o["version"].as_f64() == Some(1.) && o["items"].is_array() && s(&o["account"]) == account),
            // Started from nothing, it would be written over.
            Err(e) => {
                r.site.log(&format!("warn [poe2-stash] couldn't read the stash file: Error: {e}"));
                self.change(league, |st| {
                    (st.running, st.phase, st.progress) = (false, None, None);
                    st.error = Some(Fail::new("failed", "Couldn't read the stash file. Try again in a moment."));
                });
                // Nothing was asked of the site: this one doesn't count.
                let before = self.state.lock().anyway().gate_before;
                self.set_gate(before, None);
                drop(opened);
                return self.reply(r, league, Some(account), None);
            }
        };
        drop(opened);
        let had = old.is_some();
        let mut cache = match old {
            Some(Value::Object(m)) => m,
            _ => empty(league, account),
        };
        let mut known = Map::new();
        if let Value::Array(items) = cache["items"].take() {
            for i in items {
                known.insert(s(&i["id"]).to_string(), i);
            }
        }
        let mut sync = Sync {
            p: self,
            r,
            league,
            account,
            excluded: r.excluded(),
            had,
            cache,
            known,
            seen: vec![],
            place: HashMap::new(),
            fresh: Map::new(),
            searches: 0,
            fetches: 0,
            unseen: 0,
            root: None,
            complete: true,
            totals: vec![],
            done: HashSet::new(),
            short: vec![],
            kept: 0,
            started: r.site.now(),
            changed_done: false,
            listing_done: false,
        };
        let mut error = sync.all().err();
        if error.is_some() {
            sync.complete = false;
            if error.as_ref().is_some_and(|e| e.kind == "signed-out") {
                r.login_lost();
            }
        }
        if let Err(e) = sync.save() {
            r.site.log(&format!("warn [poe2-stash] couldn't save: Error: {e}"));
            error.get_or_insert_with(|| Fail::new("failed", "Couldn't save the stash file. Try again in a moment."));
        }
        if self.state.lock().anyway().over {
            // Nobody switched it off, and nothing went wrong.
            error = None;
        }
        let seen = sync.seen.len() as i64;
        // Overlapping price bands count some twice: the site's own total is exact.
        let unseen = match sync.root {
            Some(total) => (if sync.complete { total - seen } else { sync.unseen.min(total - seen) }).max(0),
            None => sync.unseen,
        };
        let end = r.site.now();
        let slowed = error.as_ref().filter(|e| e.kind == "rate-limited").map(|e| e.retry_at.unwrap_or(end + 3_600_000.));
        self.set_gate(end, slowed);
        let waiting = sync.waiting();
        self.change(league, |st| {
            (st.running, st.phase, st.progress, st.waiting, st.unseen, st.error, st.resume_at) = (false, None, None, waiting, unseen, error, Some(None));
        });
        let status = self.state.lock().anyway().status.clone();
        let file = text(&std::mem::take(&mut sync.cache));
        {
            let parts = serde_json::from_str::<File>(&file).map_or(Parts { read_at: None, items: None }, |f| Parts::of(&file, &f));
            self.shown(r, file, parts, &status, status.error.as_ref(), self.tabs(league, Some(account)), end)
        }
    }
}

/// An item id as the site listed it: the search it came from, and its category.
struct Seen {
    id: String,
    query: String,
    category: Option<&'static str>,
}

struct Sync<'a> {
    p: &'a Poe2,
    r: &'a Reader,
    league: &'a str,
    account: &'a str,
    excluded: Vec<&'static str>,
    had: bool,
    cache: Map<String, Value>,
    /// Items read before, and read now, by id.
    known: Map<String, Value>,
    fresh: Map<String, Value>,
    seen: Vec<Seen>,
    place: HashMap<String, usize>,
    searches: usize,
    fetches: usize,
    unseen: i64,
    root: Option<i64>,
    complete: bool,
    /// Per category: the site's count, whether its listing ran to its end, and
    /// the parts of it that showed less than they held. One listed whole drops
    /// what the site no longer lists, even when another can't be.
    totals: Vec<(&'static str, i64)>,
    done: HashSet<&'static str>,
    short: Vec<Bucket>,
    kept: usize,
    started: f64,
    changed_done: bool,
    /// A stop after it leaves nothing new unread.
    listing_done: bool,
}

const SLOW: &str = "The trade site asked to slow down. The rest is read on the next sync.";
const PACED: &str = "Paused to leave room for price checks. The rest is read on the next sync.";
const PAUSED: &str = "Stash sync is paused, so price checks get the trade allowance. The rest is read on the next sync.";
const BUSY: &str = "Price checks kept the trade site busy. The rest is read on the next sync.";

impl Sync<'_> {
    fn is_new(&self, id: &str) -> bool {
        !self.known.contains_key(id) && !self.fresh.contains_key(id)
    }
    fn waiting(&self) -> usize {
        self.seen.iter().filter(|s| self.is_new(&s.id)).count()
    }
    fn see(&mut self, id: &str, query: &str, category: Option<&'static str>) {
        if !self.place.contains_key(id) {
            self.place.insert(id.into(), self.seen.len());
            self.seen.push(Seen { id: id.into(), query: query.into(), category });
        }
    }
    fn category_of(&self, id: &str) -> Option<&'static str> {
        self.seen[*self.place.get(id)?].category
    }

    fn count(&self, key: &str, fetch: bool) {
        let kind = if fetch { "fetches" } else { "searches" };
        self.p.change(self.league, |st| {
            let c = st.requests.entry(key).or_insert_with(|| json!({ "searches": 0, "fetches": 0 }));
            c[kind] = json!(c[kind].as_u64().unwrap_or(0) + 1);
        });
    }

    fn tell_resume(&mut self, at: Option<f64>) {
        if self.p.state.lock().anyway().status.resume_at.flatten() == at {
            return;
        }
        self.p.progress(self.r, self.league, |st| st.resume_at = Some(at));
        if at.is_some() {
            self.keep_read();
        }
    }

    /// Waits for the limit and for the player's own trade calls, then asks.
    fn call(&mut self, fetch: bool, req: Request, category: Option<&str>) -> Result<Reply, Fail> {
        let (p, r) = (self.p, self.r);
        let limiter = if fetch { &p.fetch } else { &p.search };
        let off = || Fail::new("failed", "PoE 2 stash sync is off.");
        let (mut busy_since, mut paused_since) = (None, None);
        loop {
            let now = r.site.now();
            {
                let st = p.state.lock().anyway();
                if self.p.times.lock().anyway().pause_end > now {
                    return Err(Fail::new("busy", PAUSED));
                }
                if !r.site.live() || st.cancelled || st.over {
                    return Err(off());
                }
                if st.logged_out {
                    return Err(Fail::new("signed-out", SIGNED_OUT));
                }
            }
            let (limit, blocked) = {
                let l = limiter.lock().anyway();
                (l.delay(now), l.blocked_until)
            };
            if limit > 0. {
                let since = *paused_since.get_or_insert(now);
                if limit > MAX_WAIT_MS || now + limit - since > MAX_PAUSE_MS {
                    return Err(if blocked > now { Fail::new("rate-limited", SLOW).until(now + limit) } else { Fail::new("busy", PACED) });
                }
            }
            let busy = r.traffic.busy_for(now);
            if busy <= 0. || limit > 0. {
                busy_since = None;
            } else if now - *busy_since.get_or_insert(now) > MAX_BUSY_MS {
                return Err(Fail::new("busy", BUSY));
            }
            let wait = limit.max(busy);
            if wait <= 0. {
                break;
            }
            if limit <= 0. {
                self.tell_resume(None);
            } else if limit >= TELL_WAIT_MS {
                self.tell_resume(Some(now + limit));
            }
            r.site.sleep(wait.min(5000.));
        }
        self.tell_resume(None);
        limiter.lock().anyway().record(r.site.now());
        let reply = r.site.send(req).map_err(|e| Fail::new("failed", &e))?;
        let blocked = {
            let mut l = limiter.lock().anyway();
            l.update(reply.status, &reply.headers, r.site.now());
            l.blocked_until
        };
        r.trade_reply(if fetch { TradeKind::Fetch } else { TradeKind::Search }, reply.status, &reply.headers, Tool::StashSync, category);
        if !r.site.live() {
            return Err(off());
        }
        match reply.status {
            200 => Ok(reply),
            429 => Err(Fail::new("rate-limited", SLOW).until(blocked)),
            401 | 300..=399 if !reply.only_this => Err(Fail::new("signed-out", SIGNED_OUT)),
            n => {
                r.site.log(&format!("warn [poe2-stash] HTTP {n}"));
                Err(Fail::new("failed", &format!("The trade site answered {n}.")))
            }
        }
    }

    fn ask(&mut self, b: &Bucket, key: &str) -> Result<Found, Fail> {
        let path = format!("/api/trade2/search/poe2/{}", encode_uri_component(self.league));
        let reply = self.call(false, Request::post(SITE, path, b.body(self.account)), b.top())?;
        self.searches += 1;
        self.count(key, false);
        read_search(&reply.body).ok_or_else(|| Fail::new("failed", "The trade site's reply wasn't a search."))
    }

    /// Reads items, 10 a call, while the sync has calls left.
    fn read_ids(&mut self, ids: &[String], query: &str, category: Option<&str>) -> Result<(), Fail> {
        for group in ids.chunks(FETCH_IDS) {
            if self.fetches >= MAX_FETCHES {
                return Ok(());
            }
            let path = format!("/api/trade2/fetch/{}?query={}&realm=poe2", group.join(","), encode_uri_component(query));
            let reply = self.call(true, Request::get(SITE, path), category)?;
            self.fetches += 1;
            self.count(category.unwrap_or("other"), true);
            let items = read_fetch(&reply.body, self.r.site.now()).ok_or_else(|| Fail::new("failed", "The trade site's reply wasn't items."))?;
            for mut i in items {
                if let Some(c) = category {
                    i["category"] = c.into();
                }
                self.fresh.insert(s(&i["id"]).to_string(), i);
            }
            let (done, left) = (self.fresh.len(), self.waiting());
            self.p.progress(self.r, self.league, |st| (st.phase, st.progress) = (Some("reading"), Some((done, done + left))));
        }
        Ok(())
    }

    /// Lists a part of the stash, in smaller parts while it holds more than a
    /// search shows. How many the site says it holds.
    fn visit(&mut self, b: Bucket, parent: Option<i64>, flat: u32) -> Result<i64, Fail> {
        let category = b.top();
        if self.searches >= MAX_SEARCHES {
            self.complete = false;
            self.short.push(b);
            return Ok(0);
        }
        let found = self.ask(&b, category.unwrap_or("all"))?;
        let shown = found.ids.len() as i64;
        if b.category.is_none() {
            self.root = Some(found.total);
        }
        // A category's own first search: its count, and its listing done once
        // every part of it was asked for.
        let top = category.filter(|c| b.category == Some(*c) && b.sale.is_none() && !b.sub);
        if let Some(c) = top {
            self.totals.push((c, found.total));
        }
        let n = self.searches;
        self.p.progress(self.r, self.league, |st| (st.phase, st.progress) = (Some("listing"), Some((n, n.max(1 + CATEGORIES.len())))));
        // The first search is always split, so that every item is read under its category.
        if found.total > shown || b.category.is_none() && found.total > 0 {
            // Prices that kept every item three halvings running sit at one price.
            let same = b.price.is_some() && b.stack.is_none() && b.ilvl.is_none() && parent.is_some_and(|p| found.total >= p);
            let flat = if same { flat + 1 } else { 0 };
            let mut parts = if flat >= 3 { b.last_split() } else { b.split() };
            parts.retain(|p| !p.category.is_some_and(|c| self.excluded.contains(&c)));
            if !parts.is_empty() {
                for p in parts {
                    self.visit(p, Some(found.total), flat)?;
                }
                // A kind in no category we know, in a stash small enough to show it.
                if b.category.is_none() && found.total <= shown && self.excluded.is_empty() {
                    let left: Vec<String> = found.ids.iter().filter(|id| !self.place.contains_key(*id)).cloned().collect();
                    left.iter().for_each(|id| self.see(id, &found.id, None));
                    let left: Vec<String> = left.into_iter().filter(|id| self.is_new(id)).collect();
                    self.read_ids(&left, &found.id, None)?;
                }
                self.done.extend(top);
                return Ok(found.total);
            }
            self.unseen += found.total - shown;
            self.short.push(b);
            self.r.site.log(&format!("info [poe2-stash] {}: {} items, {shown} seen", b.describe(), found.total));
        }
        found.ids.iter().for_each(|id| self.see(id, &found.id, category));
        // Read now, while the search is fresh.
        let new: Vec<String> = found.ids.iter().filter(|id| self.is_new(id)).cloned().collect();
        self.read_ids(&new, &found.id, category)?;
        self.done.extend(top);
        Ok(found.total)
    }

    fn all(&mut self) -> Result<(), Fail> {
        if self.excluded.is_empty() {
            self.visit(Bucket::default(), None, 0)?;
        } else {
            // Never asked for: the others' totals stand for the whole.
            let mut total = 0;
            for c in list_order().filter(|c| !self.excluded.contains(c)).collect::<Vec<_>>() {
                total += self.visit(Bucket::of(c, &self.excluded), None, 0)?;
            }
            self.root = self.complete.then_some(total);
        }
        self.listing_done = true;
        self.changed()?;
        self.again()
    }

    /// Items read before that changed since: a stack spent or added to keeps
    /// its id, so the site is asked what it indexed again.
    fn changed(&mut self) -> Result<(), Fail> {
        let since = self.cache.get("changedFrom").and_then(Value::as_f64).or_else(|| self.cache.get("readAt")?.as_f64()).filter(|_| self.had);
        let window = since.and_then(|at| changed_window(self.r.site.now() - at));
        let held: HashSet<&str> = self.known.values().filter(|i| !item_left_out(i, &self.excluded)).map(|i| s(&i["category"])).collect();
        let asks: Vec<&'static str> = list_order().filter(|c| window.is_some() && held.contains(c) && !self.excluded.contains(c)).collect();
        if self.searches + asks.len() > MAX_SEARCHES + CHANGED_SEARCHES {
            // Skipped, and the next sync asks from the same time.
            return Ok(());
        }
        for c in asks {
            let found = self.ask(&Bucket { indexed: window, ..Bucket::of(c, &self.excluded) }, c)?;
            let ids: Vec<String> =
                found.ids.iter().filter(|id| self.place.contains_key(*id) && self.known.contains_key(*id) && !self.fresh.contains_key(*id)).cloned().collect();
            self.read_ids(&ids, &found.id, Some(c))?;
        }
        self.changed_done = true;
        Ok(())
    }

    /// With calls left: your priced items, then stacks, oldest read first,
    /// then what was read a day or more back.
    fn again(&mut self) -> Result<(), Fail> {
        let now = self.r.site.now();
        let read_at = |i: &Value| i["readAt"].as_f64().unwrap_or(0.);
        let due: Vec<(&Seen, &Value)> = self.seen.iter().filter(|s| !self.fresh.contains_key(&s.id)).filter_map(|s| Some((s, self.known.get(&s.id)?))).collect();
        // What nobody counts isn't asked for at every sync: once a day will do.
        let choice = self.p.tabs(self.league, Some(self.account));
        let out: HashSet<&str> = names(&choice["out"]).into_iter().collect();
        let counts = |i: &Value| !out.contains(s(&i["tab"]));
        let listed = |i: &Value| !i["ask"].is_null() && counts(i);
        let mut stacks: Vec<&(&Seen, &Value)> =
            due.iter().filter(|(_, i)| !listed(i) && counts(i) && (i["stack"].as_f64().unwrap_or(0.) > 1. || s(&i["category"]) == "currency")).collect();
        stacks.sort_by(|a, b| read_at(a.1).total_cmp(&read_at(b.1)));
        // Those that fit in the fetches they get, 10 a call per search.
        let (mut per, mut fetches) = (HashMap::<&str, usize>::new(), 0);
        stacks.retain(|(seen, _)| {
            let n = per.entry(&seen.query).or_default();
            if n.is_multiple_of(FETCH_IDS) {
                if fetches >= STACK_FETCHES {
                    return false;
                }
                fetches += 1;
            }
            *n += 1;
            true
        });
        let mut picked: Vec<&Seen> = due.iter().filter(|(_, i)| listed(i)).map(|d| d.0).chain(stacks.iter().map(|d| d.0)).collect();
        let ids: HashSet<&str> = picked.iter().map(|s| s.id.as_str()).collect();
        let mut old: Vec<&(&Seen, &Value)> = due.iter().filter(|(s, i)| !ids.contains(s.id.as_str()) && now - read_at(i) > REFRESH_MS).collect();
        old.sort_by(|a, b| read_at(a.1).total_cmp(&read_at(b.1)));
        picked.extend(old.iter().map(|d| d.0));
        let mut queries: Vec<(String, Vec<String>)> = vec![];
        let mut at = HashMap::<&str, usize>::new();
        for s in picked {
            let i = *at.entry(&s.query).or_insert_with(|| {
                queries.push((s.query.clone(), vec![]));
                queries.len() - 1
            });
            queries[i].1.push(s.id.clone());
        }
        for (query, ids) in queries {
            let category = self.category_of(&ids[0]).map(str::to_string).or_else(|| self.known.get(&ids[0])?["category"].as_str().map(str::to_string));
            let ids: Vec<String> = ids.into_iter().filter(|id| !self.fresh.contains_key(id)).collect();
            self.read_ids(&ids, &query, category.as_deref())?;
        }
        Ok(())
    }

    /// Categories whose every item was seen.
    fn whole(&self) -> HashSet<&'static str> {
        let seen = |c: &str| self.seen.iter().filter(|s| s.category == Some(c)).count() as i64;
        self.totals.iter().filter(|(c, total)| self.done.contains(c) && !self.short.iter().any(|b| b.top() == Some(*c)) && seen(c) >= *total).map(|t| t.0).collect()
    }

    /// Stacks that went, while some part of the currency can't be listed whole: a
    /// stack this sync didn't see, of a size it saw all of, or an older read of a
    /// place that has the same in it since. They'd be counted beside the new ones for ever.
    fn gone(&self, items: &Map<String, Value>) -> HashSet<String> {
        if !self.done.contains("currency") {
            return HashSet::new();
        }
        let hidden: Vec<Option<Band>> = self.short.iter().filter(|b| b.top() == Some("currency")).map(|b| b.stack).collect();
        let may_hide = |n: f64| hidden.iter().any(|b| b.is_none_or(|(min, max)| n >= min && max.is_none_or(|max| n <= max)));
        let place = |i: &Value| (s(&i["tab"]).to_string(), i["x"].to_string(), i["y"].to_string(), s(&i["typeLine"]).to_string());
        let read_at = |i: &Value| i["readAt"].as_f64().unwrap_or(0.);
        let stacks = || items.iter().filter(|(_, i)| s(&i["category"]) == "currency");
        let mut newest = HashMap::new();
        for (_, i) in stacks() {
            let at = newest.entry(place(i)).or_insert(0.);
            *at = read_at(i).max(*at);
        }
        // One without a size is in no part by size: only its place tells.
        let went = |i: &Value| i["stack"].as_f64().is_some_and(|n| n > 1. && !may_hide(n)) || read_at(i) < newest[&place(i)];
        stacks().filter(|(id, i)| !self.place.contains_key(*id) && went(i)).map(|(id, _)| id.clone()).collect()
    }

    fn write(&self, cache: &Map<String, Value>) -> Result<(), String> {
        let _one = self.p.writing.wait();
        write(&self.p.file(self.league), &text(&Value::Object(cache.clone())))
    }

    /// Before a pause of minutes: quitting in it would lose what was read. The
    /// last sync's time, and what that covered, stay.
    fn keep_read(&mut self) {
        if !self.r.site.live() || self.fresh.len() == self.kept {
            return;
        }
        self.kept = self.fresh.len();
        let mut items = self.known.clone();
        items.extend(self.fresh.clone());
        let mut part = self.cache.clone();
        part["items"] = items.into_iter().map(|(_, i)| i).collect();
        if !self.had {
            part.insert("readOnce".into(), Value::Null);
        }
        if let Err(e) = self.write(&part) {
            self.r.site.log(&format!("warn [poe2-stash] couldn't save: Error: {e}"));
        }
    }

    fn save(&mut self) -> Result<(), String> {
        let mut items = std::mem::take(&mut self.known);
        // Items from before categories were kept get theirs from this listing.
        for (id, i) in &mut items {
            if s(&i["category"]).is_empty()
                && let Some(c) = self.category_of(id)
            {
                i["category"] = c.into();
            }
        }
        let new = self.seen.iter().filter(|s| !items.contains_key(&s.id) && !self.fresh.contains_key(&s.id)).count();
        let stopped = !self.r.site.live();
        if !stopped {
            // Gone only when every item the site counts was seen. Left-out ones
            // weren't asked for: they stay, and need no new reads later.
            let all = self.complete && self.root.is_some_and(|total| self.seen.len() as i64 >= total);
            if all {
                items.retain(|id, i| self.place.contains_key(id) || item_left_out(i, &self.excluded));
            }
            let fresh = self.fresh.iter().filter(|(id, _)| !all || self.place.contains_key(*id)).map(|(id, i)| (id.clone(), i.clone()));
            items.extend(fresh);
            let whole = self.whole();
            items.retain(|id, i| self.place.contains_key(id) || !whole.contains(s(&i["category"])) || item_left_out(i, &self.excluded));
            let gone = self.gone(&items);
            items.retain(|id, _| !gone.contains(id));
            let now = jn(self.r.site.now());
            if all {
                self.cache.insert("listedAt".into(), now.clone());
            }
            if let Some(total) = self.root.filter(|_| self.complete) {
                self.cache.insert("listed".into(), total.into());
            }
            self.cache.insert("readAt".into(), now);
            if self.changed_done {
                self.cache.insert("changedFrom".into(), jn(self.started));
            }
            if self.listing_done && new == 0 {
                self.cache.insert("readOnce".into(), json!(self.excluded));
            } else {
                self.cache.entry("readOnce").or_insert(Value::Null);
            }
        }
        self.cache["items"] = items.values().cloned().collect();
        let end = if stopped { Ok(()) } else { self.write(&self.cache) };
        self.known = items;
        end
    }
}
