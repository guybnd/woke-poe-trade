//! Wickerman of PoE 1: every Viscera with its versions and prices, and what the bosses of
//! the zone you're in drop. The table is woke_net::prices::special.
use crate::word;
use serde_json::Value;
use std::collections::HashMap;
use std::sync::Arc;
use woke_feature::facts::Facts;
use woke_feature::zone::Zone;
use woke_feature::{Cx, Feature, Log, Played, topics};
use woke_net::prices::special::{Viscera, VisceraTable};
use woke_net::prices::units::{PriceUnit, Rates};

pub const KIND: &str = "woke-wickerman";
/// The zone you're in may have been entered before the app started.
const BACK: i64 = 3_600_000;

#[derive(Clone, Debug, PartialEq)]
pub struct Here { pub v: Viscera, pub boss: String, pub unsure: bool }

/// For its window and card: cheap to make.
#[derive(Clone, Default)]
pub struct State {
    pub poe2: bool,
    /// None until it's read. `no_table`: it couldn't be.
    pub table: Option<Arc<VisceraTable>>,
    pub no_table: bool,
    pub zone: String,
    /// What drops where you are.
    pub here: Arc<Vec<Here>>,
    /// Of the last zone you fought in.
    pub level: Option<u32>,
    /// None: all of them.
    pub slot: Option<String>,
    prices: Arc<HashMap<String, Vec<Option<f64>>>>,
    pub prices_at: Option<f64>,
    pub rates: Rates,
    pub title: Option<String>,
    pub hotkey: Option<String>,
    /// It works for a window. Not after a fault: the window says so again.
    pub looked_at: bool,
}
impl State {
    /// Of one of its versions, in chaos.
    pub fn price(&self, v: &Viscera, tier: usize) -> Option<f64> { self.prices.get(&v.name)?.get(tier).copied().flatten() }
}
pub enum Do { /** Its window came into sight, or went. */ Open(bool), /** Lists these alone; none: all. */ Slot(Option<String>) }

#[derive(Default)]
pub struct Wickerman {
    tool: Value,
    unit: PriceUnit,
    open: bool,
    zone: Zone,
    level: Option<u32>,
    table: Option<Arc<VisceraTable>>,
    no_table: bool,
    here: Arc<Vec<Here>>,
    prices: Arc<HashMap<String, Vec<Option<f64>>>>,
    prices_at: Option<f64>,
    rates: Rates,
    poe2: bool,
}
impl Wickerman {
    fn read(&mut self, cx: &Cx<Self>) {
        if cx.played().poe2() || self.table.is_some() { return }
        self.table = VisceraTable::read(&cx.data_root()).map(Arc::new);
        self.no_table = self.table.is_none();
    }
    /// What drops where you are, and the prices of all that is looked at.
    fn work(&mut self, cx: &mut Cx<Self>) {
        cx.changed();
        let (book, poe2) = (cx.prices(), cx.played().poe2());
        (self.poe2, self.prices_at, self.rates) = (poe2, book.updated_at, book.rates(self.unit));
        let Some(table) = self.table.as_ref().filter(|_| !poe2) else { (self.here, self.prices) = Default::default(); return };
        let here = if self.zone.at_home() { vec![] } else { table.here(&self.zone.name, self.zone.act()) };
        self.here = Arc::new(here.into_iter().map(|h| Here { v: h.v.clone(), boss: h.boss.into(), unsure: h.unsure }).collect());
        let of = |v: &Viscera| (v.name.clone(), (0..v.tiers.len()).map(|t| v.price(t, book)).collect());
        self.prices = Arc::new(if book.is_empty() { HashMap::new() } else if self.open { table.all().iter().map(of).collect() } else { self.here.iter().map(|h| of(&h.v)).collect() });
    }
    fn look(&mut self, cx: &Cx<Self>) -> bool {
        let now = (cx.tool(KIND), woke_choices::unit(&cx.settings(), cx.played().poe2()));
        let other = now.0 != self.tool || now.1 != self.unit;
        (self.tool, self.unit) = now;
        other
    }
}
impl Feature for Wickerman {
    const KINDS: &'static [&'static str] = &[KIND];
    type State = State;
    type Do = Do;

    fn state(&self) -> State {
        State { slot: word(&self.tool, "slot").filter(|s| s != "all"), title: word(&self.tool, "wmTitle"), hotkey: word(&self.tool, "hotkey"), looked_at: self.open, zone: self.zone.name.clone(), level: self.level, table: self.table.clone(), no_table: self.no_table, here: self.here.clone(), prices: self.prices.clone(), prices_at: self.prices_at, rates: self.rates, poe2: self.poe2 }
    }
    fn start(&mut self, cx: &mut Cx<Self>) { self.look(cx); self.read(cx); self.work(cx) }
    fn act(&mut self, what: Do, cx: &mut Cx<Self>) {
        match what {
            Do::Open(on) => { self.open = on; self.work(cx) }
            // The settings come back changed.
            Do::Slot(s) => cx.change_tool(KIND, |w| w["slot"] = s.unwrap_or_else(|| "all".into()).into()),
        }
    }
    fn back_to(&self, cx: &Cx<Self>) -> Option<i64> { Some(cx.now() - BACK) }
    fn log(&mut self, log: Log<'_>, cx: &mut Cx<Self>) {
        let facts = Facts::of(cx.played().game);
        let mut moved = false;
        for said in log.lines().iter().filter_map(|l| l.said.as_ref()) {
            if !self.zone.hear(facts, said, log.live()) { continue }
            moved = true;
            if !self.zone.at_home() && self.zone.level.is_some() { self.level = self.zone.level }
        }
        if moved { self.work(cx) }
    }
    fn played(&mut self, was: &Played, cx: &mut Cx<Self>) {
        let now = cx.played();
        let shut = was.running && !now.running;
        if was.same_place(now) && !shut { return }
        // You're nowhere once the game is shut.
        if was.game != now.game || shut { self.zone = Zone::default() }
        if was.game != now.game { (self.table, self.level) = (None, None) }
        self.look(cx);
        self.read(cx);
        self.work(cx);
    }
    fn prices(&mut self, cx: &mut Cx<Self>) { self.work(cx) }
    fn settings(&mut self, cx: &mut Cx<Self>) { if self.look(cx) { self.rates = cx.prices().rates(self.unit); cx.changed() } }
    fn told(&mut self, topic: &str, _: &Value, cx: &mut Cx<Self>) { if topic == topics::DATA { self.table = None; self.read(cx); self.work(cx) } }
}
