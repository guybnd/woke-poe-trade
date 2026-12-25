//! Disenchant: every unique that gives Thaumaturgic Dust at Kingsmarch, by the
//! dust for what it costs. PoE 1 only.
//!
//! The logic is poe-disenchant-tool's (github.com/deronek/poe-disenchant-tool,
//! MIT): dust at item level 84, weapons and armour at 20% quality, jewellery as
//! it is or after 20 catalysts, whichever gives more for a chaos, and the gold
//! fee of an async trade. Written from scratch on our own prices and item data.
use crate::pages::{self, Reply};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use woke_feature::{Cx, Feature, Lane, Played, topics};
use woke_net::dust::{self, Unique};
use woke_net::js;
use woke_net::prices::list::{Item, List};
use woke_net::prices::overview::Of;
use woke_net::prices::trust::THIN_GAPS;
use woke_net::prices::units::Rates;
use woke_net::related::locale_cmp;
use woke_net::trade::poe2::{INTL_SITE, search_url};

pub const KIND: &str = "woke-disenchant";
const LEVEL: f64 = 84.;
/// For 20% quality.
pub const CATALYSTS: f64 = 20.;
/// Under so many listed, a cheap price may be a lucky one or two.
pub const FEW: f64 = 10.;
/// poe.ninja's counts change hourly: counted again this soon they're the same.
const RECOUNT_MS: i64 = 5 * 60_000;
const KINDS: [&str; 3] = ["UniqueWeapon", "UniqueArmour", "UniqueAccessory"];

// ---- the rules ----

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Rank { #[default] Chaos, Gold, Slot, PerGold }
impl Rank {
    pub const ALL: [Rank; 4] = [Rank::Chaos, Rank::Gold, Rank::Slot, Rank::PerGold];
    pub fn id(self) -> &'static str { match self { Rank::Chaos => "per-chaos", Rank::Gold => "total-cost", Rank::Slot => "per-slot", Rank::PerGold => "per-gold" } }
    pub fn label(self) -> &'static str { match self { Rank::Chaos => "Dust/c", Rank::Gold => "With gold", Rank::Slot => "Per slot", Rank::PerGold => "Per gold" } }
    pub fn title(self) -> &'static str {
        match self { Rank::Chaos => "Dust per chaos spent on the item (and catalysts)", Rank::Gold => "Dust per chaos, counting the gold fee at your gold value", Rank::Slot => "Dust per chaos per inventory cell, so small items rank higher", Rank::PerGold => "Dust per gold fee, price left out" }
    }
    fn of(id: &Value) -> Rank { Rank::ALL.into_iter().find(|r| id == r.id()).unwrap_or_default() }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub name: Arc<str>,
    pub base: Arc<str>,
    pub chaos: f64,
    /// At item level 84 and this quality.
    pub dust: f64,
    pub quality: u8,
    /// Catalysts first, which pays.
    pub catalyse: bool,
    /// The price, and the catalysts.
    pub cost: f64,
    pub gold: f64,
    pub cells: u32,
    /// poe.ninja had no price for it on 3 or more of the last 7 days.
    pub gaps: u32,
    /// What it ranks by.
    pub value: f64,
}
impl Row {
    pub fn thin(&self) -> bool { self.gaps >= THIN_GAPS }
    fn worth(&self, rank: Rank, gold: f64) -> f64 {
        let per_chaos = self.dust / self.cost;
        match rank { Rank::Chaos => per_chaos, Rank::Gold => self.dust / (self.cost + self.gold / 10_000. * gold.max(0.)), Rank::Slot => per_chaos / f64::from(self.cells.max(1)), Rank::PerGold => if self.gold > 0. { self.dust / self.gold } else { 0. } }
    }
}

/// The cheapest plain copy of each: links and relics cost more, and a Foulborn
/// one gives what its unique does.
fn cheapest(list: &List) -> HashMap<&str, (&Item, f64)> {
    let mut out: HashMap<&str, (&Item, f64)> = HashMap::new();
    for (i, c) in list.counted() {
        let linked = ["5L", "6L"].iter().any(|l| i.variant.strip_suffix(l).is_some_and(|r| r.is_empty() || r.ends_with(", ")));
        if !KINDS.contains(&&*i.kind) || linked || &*i.variant == "Relic" || c <= 0. { continue }
        let at = out.entry(pages::plain_unique(&i.name)).or_insert((i, c));
        if c < at.1 { *at = (i, c) }
    }
    out
}
/// The ranking before any filter, and how many poe.ninja has a price for that the item data has no dust of.
pub fn rows(uniques: &[Unique], list: &List) -> (Vec<Row>, usize) {
    let mut prices = cheapest(list);
    // Tainted ones only work on corrupted items.
    let catalyst = list.counted().filter(|(i, c)| matches!(&*i.kind, "Currency" | "Catalyst") && i.name.ends_with(" Catalyst") && !i.name.starts_with("Tainted ") && *c > 0.).map(|x| x.1).reduce(f64::min);
    let rows = uniques.iter().filter_map(|u| {
        let (item, chaos) = *prices.get(&*u.name)?;
        let (plain, best) = (dust::dust(u.number, LEVEL, 0.), dust::dust(u.number, LEVEL, 20.));
        let with = catalyst.map(|c| chaos + c * CATALYSTS).filter(|w| best / w > plain / chaos);
        let (dust, quality, cost) = match with { _ if u.no_quality => (plain, 0, chaos), _ if !u.jewellery => (best, 20, chaos), Some(w) => (best, 20, w), None => (plain, 0, chaos) };
        Some(Row { name: u.name.clone(), base: u.base.clone(), chaos, dust, quality, catalyse: quality == 20 && u.jewellery, cost, gold: dust::gold(u.number), cells: u.cells, gaps: item.gaps, value: 0. })
    }).collect();
    for u in uniques { prices.remove(&*u.name); }
    (rows, prices.len())
}

/// A limit under a chip.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Limit { Dust, Chaos, Gold, /** What 10,000 gold is worth. */ Worth }
impl Limit {
    fn key(self) -> &'static str { match self { Limit::Dust => "minDust", Limit::Chaos => "maxChaos", Limit::Gold => "maxGold", Limit::Worth => "goldChaosPer10k" } }
    pub fn title(self) -> &'static str { match self { Limit::Dust => "Least dust", Limit::Chaos => "Highest price in chaos", Limit::Gold => "Highest gold fee", Limit::Worth => "10k gold is worth, in chaos" } }
    pub fn sign(self) -> &'static str { match self { Limit::Dust => "≥", Limit::Worth => "10k =", _ => "≤" } }
    /// What was typed. The least dust and the worth are never under 0 and 0 when
    /// nothing is said; the highest of a thing is no limit then.
    pub fn read(self, typed: &str) -> Option<f64> {
        let t = typed.replace(',', "");
        let n = t.trim().parse::<f64>().ok().filter(|n| n.is_finite());
        match self { Limit::Dust | Limit::Worth => Some(n.unwrap_or(0.).max(0.)), _ => n.filter(|n| *n > 0.) }
    }
    /// On its chip: "48,200", or "any" when it limits nothing.
    pub fn text(self, v: Option<f64>) -> String { match v.filter(|v| *v > 0.) { Some(v) => js::locale_to(v, 2), None if self == Limit::Worth => "0".into(), None => "any".into() } }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Filters { pub rank: Rank, pub least_dust: f64, pub most_chaos: Option<f64>, pub most_gold: Option<f64>, pub worth: f64, pub skip_thin: bool }
impl Filters {
    fn read(tool: &Value) -> Filters { let n = |l: Limit| tool[l.key()].as_f64(); Filters { rank: Rank::of(&tool["mode"]), least_dust: n(Limit::Dust).unwrap_or(0.), most_chaos: n(Limit::Chaos), most_gold: n(Limit::Gold), worth: n(Limit::Worth).unwrap_or(5.), skip_thin: tool["hideThin"] == true } }
    pub fn of(&self, l: Limit) -> Option<f64> { match l { Limit::Dust => Some(self.least_dust), Limit::Chaos => self.most_chaos, Limit::Gold => self.most_gold, Limit::Worth => Some(self.worth) } }
}
pub fn rank(all: &[Row], f: &Filters, typed: &str) -> Vec<Row> {
    let q = typed.trim().to_lowercase();
    let mut l: Vec<Row> = all.iter().filter(|r| r.dust >= f.least_dust && f.most_gold.is_none_or(|g| r.gold <= g) && f.most_chaos.is_none_or(|c| r.chaos <= c) && !(f.skip_thin && r.thin()) && (q.is_empty() || r.name.to_lowercase().contains(&q) || r.base.to_lowercase().contains(&q))).map(|r| Row { value: r.worth(f.rank, f.worth), ..r.clone() }).collect();
    l.sort_by(|a, b| b.value.partial_cmp(&a.value).unwrap_or(std::cmp::Ordering::Equal).then_with(|| locale_cmp(&a.name, &b.name)));
    l
}

/// How many of each are listed, plain copies, by poe.ninja's pages.
fn listed(pages: &[Value]) -> HashMap<Arc<str>, f64> {
    let mut out: HashMap<Arc<str>, f64> = HashMap::new();
    for l in pages.iter().filter_map(|p| p["lines"].as_array()).flatten() {
        let (Some(name), Some(n)) = (l["name"].as_str(), l["listingCount"].as_f64()) else { continue };
        if !pages::special_copy(l) { *out.entry(pages::plain_unique(name).into()).or_default() += n }
    }
    out
}

// ---- the tool ----

#[derive(Clone, Debug, PartialEq)]
pub struct Counts { pub at: i64, pub of: HashMap<Arc<str>, f64> }
#[derive(Clone, Debug, PartialEq)]
pub enum Data { Reading, /** The item data has no dust at all. */ NoDust, There }

#[derive(Clone, Debug, PartialEq)]
pub struct Shown {
    pub poe2: bool,
    pub league: Arc<str>,
    pub rates: Rates,
    /// When the prices were loaded; none while they are.
    pub at: Option<f64>,
    pub data: Data,
    pub rows: Arc<Vec<Row>>,
    /// Before the filters.
    pub all: usize,
    /// With a price, and no dust known.
    pub unknown: usize,
    pub filters: Filters,
    pub bought: Arc<HashSet<Arc<str>>>,
    pub counts: Option<Arc<Counts>>,
    pub counting: bool,
    /// They were counted a moment ago.
    pub too_soon: bool,
    pub failed: Option<String>,
}
impl Shown {
    pub fn count_title(&self) -> String { format!("{} of {} uniques{}", js::locale(self.rows.len() as f64), js::locale(self.all as f64), if self.unknown > 0 { format!(" · {} with no dust information", self.unknown) } else { String::new() }) }
    pub fn recount_title(&self) -> String {
        if self.counts.is_none() { return format!("Fetch listing counts from poe.ninja (three requests, only now). Fewer than {FEW} listed shows in red.") }
        (if self.too_soon { "poe.ninja updates about hourly; you can count again in a few minutes." } else { "Count again (three poe.ninja requests). Counts never refresh on their own." }).into()
    }
    /// The words under a name, after its base.
    pub fn note(r: &Row) -> &'static str { match (r.quality, r.catalyse) { (0, _) => " · quality 0", (_, true) => " · catalyse", _ => "" } }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Do {
    /// Its window came into sight, or went.
    Look(bool),
    Rank(Rank),
    Limit(Limit, Option<f64>),
    SkipThin(bool),
    /// In the search box.
    Find(String),
    /// Counts the listings: three requests, and never by itself.
    Count,
    /// Bought, or not.
    Tick(Arc<str>),
    /// All ticks go; `Back` is its Undo.
    Clear,
    Back,
    /// Opens it on the trade site, the cheapest first.
    Trade(Arc<str>),
}

pub struct Disenchant {
    look: bool,
    poe2: bool,
    league: Arc<str>,
    tool: Value,
    rates: Rates,
    /// The items it is about, and where they were read.
    uniques: Option<(PathBuf, Arc<Vec<Unique>>)>,
    reading: bool,
    prices: Option<(f64, Arc<List>)>,
    saved: bool,
    all: Vec<Row>,
    unknown: usize,
    rows: Arc<Vec<Row>>,
    typed: String,
    bought: Arc<HashSet<Arc<str>>>,
    cleared: (Arc<str>, Vec<Value>),
    counts: Option<Arc<Counts>>,
    /// The pages that came, of the three asked for by this number.
    count: (u32, Vec<Value>),
    counting: bool,
    failed: Option<String>,
}
impl Default for Disenchant {
    fn default() -> Self {
        Disenchant {
            look: false, poe2: false, league: "".into(), tool: Value::Null, rates: Rates::default(), uniques: None, reading: false, prices: None, saved: false, all: vec![], unknown: 0, rows: Arc::default(), typed: String::new(), bought: Arc::default(), cleared: ("".into(), vec![]),
            counts: None, count: (0, vec![]), counting: false, failed: None,
        }
    }
}
impl Disenchant {
    fn read(&mut self, cx: &Cx<Self>) {
        self.tool = cx.tool(KIND);
        self.rates.pick = woke_choices::unit(&cx.settings(), self.poe2);
        self.bought = Arc::new(self.tool["bought"][&*self.league].as_array().into_iter().flatten().filter_map(|n| Some(n.as_str()?.into())).collect());
    }
    fn place(&mut self, cx: &mut Cx<Self>) {
        let count = self.count.0 + 1;
        *self = Disenchant { look: self.look, uniques: self.uniques.take(), reading: self.reading, typed: std::mem::take(&mut self.typed), cleared: std::mem::replace(&mut self.cleared, ("".into(), vec![])), poe2: cx.played().poe2(), league: cx.played().league.clone(), count: (count, vec![]), ..Disenchant::default() };
        self.read(cx);
        self.again(cx);
    }
    /// Prices and items as they are now; nothing is kept while no window shows it.
    fn again(&mut self, cx: &mut Cx<Self>) {
        cx.changed();
        if !self.look || self.poe2 { (self.prices, self.uniques, self.all, self.rows, self.saved) = (None, None, vec![], Arc::default(), false); return }
        let book = cx.prices().clone();
        if let Some(at) = book.updated_at.filter(|_| !book.not_live) {
            self.rates.divine = book.divine;
            if self.prices.as_ref().is_none_or(|p| p.0 != at) { self.prices = Some((at, book.list())) }
        } else if !self.saved && !self.league.is_empty() {
            self.saved = true;
            let league = self.league.clone();
            cx.ask_later(Lane::Files, "market-latest", json!({ "league": &*league, "count": 1 }), move |said, me, cx| {
                if me.league != league || me.poe2 || !me.look || me.prices.is_some() { return }
                let Some((at, list)) = said.ok().and_then(|t| pages::last_saved(&t, false)) else { return };
                me.rates.divine = list.divine;
                me.prices = Some((at, Arc::new(list)));
                me.again(cx);
            });
        }
        let root = cx.data_root();
        if self.uniques.as_ref().is_none_or(|u| u.0 != root) && !std::mem::replace(&mut self.reading, true) {
            let from = root.clone();
            cx.later(Lane::Aside, move || dust::uniques(&from), move |l, me, cx| {
                me.reading = false;
                if let Err(e) = &l { cx.log(&format!("disenchant: the items can't be read: {e}")) }
                me.uniques = Some((root, Arc::new(l.unwrap_or_default())));
                me.again(cx);
            });
        }
        (self.all, self.unknown) = match (&self.uniques, &self.prices) { (Some((_, u)), Some((_, l))) => rows(u, l), _ => (vec![], 0) };
        self.sort();
    }
    fn sort(&mut self) { self.rows = Arc::new(rank(&self.all, &Filters::read(&self.tool), &self.typed)) }
    fn change(&mut self, cx: &mut Cx<Self>, f: impl Fn(&mut Value)) {
        f(&mut self.tool);
        cx.change_tool(KIND, |w| f(w));
        self.read(cx);
        self.sort();
    }
    fn too_soon(&self) -> bool { self.counts.as_ref().is_some_and(|c| woke_base::time::now_ms() - c.at < RECOUNT_MS) }
    fn count(&mut self, cx: &mut Cx<Self>) {
        if self.league.is_empty() || self.poe2 || self.counting || self.too_soon() { return }
        let n = self.count.0 + 1;
        (self.count, self.counting, self.failed) = ((n, vec![]), true, None);
        for kind in KINDS {
            pages::ask(cx, Of::Stash, &self.league.clone(), kind, move |reply, me: &mut Self, cx| {
                if me.count.0 != n || !me.counting { return }
                cx.changed();
                let failed = match reply {
                    Reply::Page(p) => { me.count.1.push(p); None }
                    Reply::Nothing => Some("poe.ninja answered 404".into()),
                    Reply::Wait(ms) => { let min = (ms / 60_000.).ceil().max(1.); Some(format!("poe.ninja is busy. Try again in {}", if min == 1. { "a minute".into() } else { format!("{min} minutes") })) }
                    Reply::Failed(e) => Some(e),
                };
                if failed.is_some() { (me.counting, me.failed) = (false, failed); return }
                if me.count.1.len() < KINDS.len() { return }
                me.counting = false;
                me.counts = Some(Arc::new(Counts { at: cx.now(), of: listed(&std::mem::take(&mut me.count.1)) }));
                cx.tick_in(Duration::from_millis(RECOUNT_MS as u64 + 100));
            });
        }
    }
    fn tick_names(&mut self, cx: &mut Cx<Self>, league: &Arc<str>, f: impl Fn(&mut Vec<Value>)) {
        if league.is_empty() { return }
        self.change(cx, |w| {
            if !w["bought"].is_object() { w["bought"] = json!({}) }
            let mut l = w["bought"][&**league].as_array().cloned().unwrap_or_default();
            f(&mut l);
            if l.is_empty() { if let Some(o) = w["bought"].as_object_mut() { o.shift_remove(&**league); } } else { w["bought"][&**league] = l.into() }
        });
    }
}

impl Feature for Disenchant {
    const KINDS: &'static [&'static str] = &[KIND];
    const OWN_COPY: bool = true;
    type State = Shown;
    type Do = Do;

    fn state(&self) -> Shown {
        let data = match &self.uniques { None => Data::Reading, Some((_, u)) if u.is_empty() => Data::NoDust, _ => Data::There };
        Shown {
            poe2: self.poe2, league: self.league.clone(), rates: self.rates, at: self.prices.as_ref().map(|p| p.0), data, rows: self.rows.clone(), all: self.all.len(), unknown: self.unknown, filters: Filters::read(&self.tool), bought: self.bought.clone(),
            counts: self.counts.clone(), counting: self.counting, too_soon: self.too_soon(), failed: self.failed.clone(),
        }
    }
    fn start(&mut self, cx: &mut Cx<Self>) { self.place(cx) }
    fn played(&mut self, was: &Played, cx: &mut Cx<Self>) { if (was.game, &was.league) != (cx.played().game, &cx.played().league) { self.place(cx) } }
    fn prices(&mut self, cx: &mut Cx<Self>) { if self.look { self.again(cx) } }
    fn settings(&mut self, cx: &mut Cx<Self>) {
        let (was, unit) = (self.tool.clone(), self.rates.pick);
        self.read(cx);
        if was != self.tool || unit != self.rates.pick { self.sort(); cx.changed() }
    }
    fn told(&mut self, topic: &str, _: &Value, cx: &mut Cx<Self>) { if topic == topics::DATA && self.look { self.uniques = None; self.again(cx) } }
    fn tick(&mut self, cx: &mut Cx<Self>) { cx.changed() }
    fn act(&mut self, what: Do, cx: &mut Cx<Self>) {
        cx.changed();
        match what {
            Do::Look(on) => if self.look != on { self.look = on; self.again(cx) },
            Do::Rank(r) => self.change(cx, |w| w["mode"] = r.id().into()),
            Do::Limit(l, v) => self.change(cx, |w| w[l.key()] = json!(v)),
            Do::SkipThin(on) => self.change(cx, |w| w["hideThin"] = on.into()),
            Do::Find(t) => { self.typed = t; self.sort() }
            Do::Count => self.count(cx),
            Do::Tick(name) => self.tick_names(cx, &self.league.clone(), |l| match l.iter().position(|n| *n == *name) { Some(at) => { l.remove(at); } None => l.push((*name).into()) }),
            Do::Clear => { let was = self.tool["bought"][&*self.league].as_array().cloned().unwrap_or_default(); self.cleared = (self.league.clone(), was); self.tick_names(cx, &self.league.clone(), Vec::clear) }
            // Those ticked since stay.
            Do::Back => { let (of, was) = std::mem::replace(&mut self.cleared, ("".into(), vec![])); self.tick_names(cx, &of, |l| for n in &was { if !l.contains(n) { l.push(n.clone()) } }) }
            Do::Trade(name) => if let Some(r) = self.all.iter().find(|r| r.name == name) {
                let level = self.tool["tradeIlvl"].as_f64().filter(|l| *l > 0.).unwrap_or(LEVEL);
                cx.link(&link(&self.league, r, level));
            },
        }
    }
}
/// The trade site's page of it.
pub fn link(league: &str, r: &Row, level: f64) -> String {
    search_url(INTL_SITE, league, &json!({ "query": { "status": { "option": "online" }, "name": r.name, "type": r.base, "filters": { "misc_filters": { "filters": { "ilvl": { "min": level as i64 } } } } }, "sort": { "price": "asc" } }), false)
}
