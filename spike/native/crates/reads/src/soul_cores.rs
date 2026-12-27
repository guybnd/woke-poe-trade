//! Soul cores of PoE 1: which skill gems pay most once a core has imbued them. The sums
//! are the price check's own (woke_net::prices::imbue).
use crate::{value, word};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;
use woke_feature::{Cx, Feature, Lane, Played, topics};
use woke_net::prices::imbue::{CORES, Core, ImbuedPrices, Ranked, Roll, SoulData, clean_prices, costs, rank, read_lines, result};
use woke_net::prices::overview::OP;
use woke_net::prices::units::{PriceUnit, Rates};

pub const KIND: &str = "woke-soul-cores";
const FRESH: i64 = 3_600_000;
const RETRY: i64 = 300_000;

/// What the ranking was made of, for one gem's rolls.
pub struct Known { data: Arc<SoulData>, imbued: Arc<ImbuedPrices> }
impl Known {
    /// Most valuable first, bad ones last.
    pub fn rolls(&self, core: Core, skill: &str) -> Vec<Roll> { result(&self.data, &self.imbued, core, None, skill, None).map_or(vec![], |r| r.rolls) }
}
#[derive(Clone, Default)]
pub enum Found {
    #[default] Waiting,
    /// poe.ninja has none for this league.
    None,
    /// Why there are none, for the player.
    Failed(String),
    Ranked { list: Arc<Vec<Ranked>>, known: Arc<Known> },
}
/// For its window: cheap to make.
#[derive(Clone, Default)]
pub struct State {
    pub league: String,
    /// When the imbued gems' prices were had.
    pub prices_at: Option<f64>,
    pub core: Core,
    pub pays_only: bool,
    pub costs: [Option<f64>; CORES.len()],
    pub rates: Rates,
    pub found: Found,
    pub title: Option<String>,
    pub hotkey: Option<String>,
    /// It works for a window. Not after a fault: the window says so again.
    pub looked_at: bool,
}
pub enum Do { /** Its window came into sight, or went. */ Open(bool), Core(Core), PaysOnly(bool) }

struct Imbued { league: Arc<str>, at: i64, prices: Arc<ImbuedPrices> }
#[derive(Default)]
pub struct SoulCores {
    tool: Value,
    unit: PriceUnit,
    open: bool,
    data: Option<Arc<SoulData>>,
    /// The table couldn't be read.
    no_data: bool,
    imbued: Option<Imbued>,
    /// Why the last try failed, and when.
    failed: Option<(i64, String)>,
    asking: bool,
    /// One read of poe.ninja's gems for all four cores.
    clean: Option<Arc<HashMap<String, f64>>>,
    now: State,
}
impl SoulCores {
    fn core(&self) -> Core { CORES.iter().position(|c| self.tool["core"].as_str().is_some_and(|t| c.0.eq_ignore_ascii_case(t))).unwrap_or(0) }
    /// Its prices, at most hourly, and only while somebody looks.
    fn want(&mut self, cx: &mut Cx<Self>) {
        if !self.open || cx.played().poe2() { return }
        if self.data.is_none() {
            self.data = std::fs::read(cx.data_root().join("data/soul-cores.json")).ok().and_then(|t| serde_json::from_slice(&t).ok()).map(Arc::new);
            self.no_data = self.data.is_none();
        }
        let Some(league) = cx.played().priced.clone() else { return };
        let now = cx.now();
        if self.imbued.as_ref().is_some_and(|i| i.league != league) { (self.imbued, self.failed) = (None, None) }
        let left = |at: i64, keep: i64| (at + keep - now).max(0);
        let wait = self.imbued.as_ref().map_or(0, |i| left(i.at, FRESH)).max(self.failed.as_ref().map_or(0, |f| left(f.0, RETRY)));
        if wait > 0 { return cx.tick_in(Duration::from_millis(wait as u64)) }
        if std::mem::replace(&mut self.asking, true) { return }
        cx.ask_later(Lane::Aside, OP, json!({ "of": "stash", "league": &*league, "type": "ImbuedGem" }), move |said, me, cx| {
            me.asking = false;
            if cx.played().poe2() || cx.played().priced.as_ref() != Some(&league) { return me.want(cx) }
            match value(said) {
                Ok(v) if v["wait"].is_number() => cx.tick_in(Duration::from_millis(v["wait"].as_f64().unwrap_or(0.) as u64 + 1000)),
                Ok(v) => {
                    me.failed = None;
                    me.imbued = Some(Imbued { league, at: cx.now(), prices: Arc::new(read_lines(&v["page"])) });
                    me.want(cx);
                }
                Err(why) => { me.failed = Some((cx.now(), why)); me.want(cx) }
            }
            me.work(cx);
        });
    }
    fn found(&mut self, cx: &Cx<Self>) -> Found {
        if self.no_data { return Found::Failed("The list of supports couldn't be read. A restart of the app reads it again.".into()) }
        if cx.played().priced.is_none() && !cx.played().league.is_empty() { return Found::None }
        let Some(i) = &self.imbued else { return self.failed.as_ref().map_or(Found::Waiting, |f| Found::Failed(format!("Couldn't load imbued gem prices: {}", f.1))) };
        if i.prices.is_empty() { return Found::None }
        let (Some(data), book) = (&self.data, cx.prices()) else { return Found::Waiting };
        if book.is_empty() { return Found::Waiting }
        let clean = self.clean.get_or_insert_with(|| Arc::new(clean_prices(data, book)));
        let core = self.now.core;
        Found::Ranked { list: Arc::new(rank(data, &i.prices, core, self.now.costs[core], clean)), known: Arc::new(Known { data: data.clone(), imbued: i.prices.clone() }) }
    }
    /// Nobody looks: what was found stays as it is, for the next time.
    fn work(&mut self, cx: &mut Cx<Self>) {
        cx.changed();
        let found = std::mem::take(&mut self.now.found);
        self.now = State {
            league: cx.played().league.to_string(), prices_at: self.imbued.as_ref().map(|i| i.at as f64), core: self.core(), pays_only: self.tool["paysOnly"] == true,
            costs: if self.open { costs(cx.prices()) } else { self.now.costs }, rates: cx.prices().rates(self.unit), found: Found::Waiting, title: word(&self.tool, "wmTitle"), hotkey: word(&self.tool, "hotkey"), looked_at: self.open,
        };
        self.now.found = if self.open { self.found(cx) } else { found };
    }
    fn look(&mut self, cx: &Cx<Self>) -> bool {
        let now = (cx.tool(KIND), woke_choices::unit(&cx.settings(), cx.played().poe2()));
        let other = now.0 != self.tool || now.1 != self.unit;
        (self.tool, self.unit) = now;
        other
    }
}
impl Feature for SoulCores {
    const KINDS: &'static [&'static str] = &[KIND];
    type State = State;
    type Do = Do;

    fn state(&self) -> State { self.now.clone() }
    fn start(&mut self, cx: &mut Cx<Self>) { self.look(cx); self.work(cx) }
    fn act(&mut self, what: Do, cx: &mut Cx<Self>) {
        match what {
            Do::Open(on) => { self.open = on; if on { self.want(cx); self.work(cx) } else { cx.no_tick(); self.now.looked_at = false } }
            // The settings come back changed, and with them the list.
            Do::Core(c) => if let Some(c) = CORES.get(c) { cx.change_tool(KIND, |w| w["core"] = c.0.to_lowercase().into()) },
            Do::PaysOnly(on) => cx.change_tool(KIND, |w| w["paysOnly"] = on.into()),
        }
    }
    fn played(&mut self, was: &Played, cx: &mut Cx<Self>) {
        if was.same_place(cx.played()) && was.priced == cx.played().priced { return }
        // Another league's numbers don't stay for the next look.
        (self.clean, self.now.found) = (None, Found::Waiting);
        if was.game != cx.played().game { self.data = None }
        self.look(cx);
        self.want(cx);
        self.work(cx);
    }
    fn prices(&mut self, cx: &mut Cx<Self>) { self.clean = None; self.want(cx); self.work(cx) }
    fn settings(&mut self, cx: &mut Cx<Self>) { if self.look(cx) { self.work(cx) } }
    fn told(&mut self, topic: &str, _: &Value, cx: &mut Cx<Self>) { if topic == topics::DATA { self.data = None; self.want(cx); self.work(cx) } }
    fn tick(&mut self, cx: &mut Cx<Self>) { self.want(cx) }
}
