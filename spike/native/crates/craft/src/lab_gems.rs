//! Lab gems at work (PoE 1): the sums of `gems` for the gem you'd bring, made anew when the prices or
//! a setting change. The window and the card in the lab show them.
use crate::Str;
use crate::gems::*;
use serde_json::{Value, json};
use std::sync::Arc;
use woke_feature::{Cx, Feature, Played};
use woke_net::prices::units::{PriceUnit, Rates};

pub const KIND: &str = "woke-lab-gems";
const OFFERING: &str = "Offering to the Goddess";
/// So many bases at most, the best first.
const PICKS: usize = 60;

/// The player's choices, as the tool's entry has them.
#[derive(Clone, Debug, PartialEq)]
pub struct Set {
    /// The tab: another version of one gem, not any of a colour.
    pub one_gem: bool,
    pub state: &'static str,
    pub mode: Mode,
    /// Gems shown of a colour.
    pub top: usize,
    pub min_profit: f64,
    pub skip_thin: bool,
    /// The way in, the gem and the time count too.
    pub runner: bool,
    pub eternal: bool,
    pub gem_cost: f64,
    pub minutes: f64,
}
impl Default for Set { fn default() -> Set { Set::read(&Value::Null) } }
impl Set {
    fn read(w: &Value) -> Set {
        let number = |k: &str, first: f64| w[k].as_f64().unwrap_or(first);
        Set {
            one_gem: w["view"] == "specific", state: STATES.into_iter().find(|s| w["gemState"] == *s).unwrap_or("20/20"),
            mode: if w["specificMode"] == "choose" { Mode::Choose } else { Mode::Random }, top: w["topN"].as_u64().filter(|n| *n > 0).unwrap_or(5) as usize, min_profit: number("minProfit", 0.),
            skip_thin: w["skipThin"] == true, runner: w["runner"] == true, eternal: w["runnerLab"] == "eternal", gem_cost: number("runnerGemCost", 1.), minutes: number("runnerMinutes", 6.),
        }
    }
}

/// What a run makes with the best colour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ran { pub entry: f64, pub profit: f64, pub an_hour: Option<f64> }
/// A base, with what it's worth as the player means to pick.
#[derive(Clone, Debug, PartialEq)]
pub struct Row { pub pick: Pick, pub value: f64, pub profit: f64, /** Makes the value. */ pub best: Option<Str> }

#[derive(Clone, Debug)]
pub struct Sums {
    pub prices: Prices,
    pub rolls: [Roll; 3],
    pub states: [State; 4],
    /// The state worth the most for each colour.
    pub best: [Option<&'static str>; 3],
    pub picks: Vec<Row>,
    pub ran: Option<Ran>,
}
impl Sums {
    pub fn best_roll(&self) -> f64 { self.rolls.iter().map(|r| r.ev).fold(0., f64::max) }
    pub fn new(items: &[(&woke_net::prices::list::Item, f64)], set: &Set) -> Sums {
        let prices = Prices::new(items.iter().copied(), set.state, set.skip_thin);
        let (rolls, states) = (rolls(&prices, set.top), states(items, set.skip_thin));
        let entry = if set.eternal { items.iter().find(|(i, _)| &*i.name == OFFERING).map_or(0., |i| i.1) } else { 0. };
        let run = Run { eternal: set.eternal, entry, gem: set.gem_cost, minutes: set.minutes };
        let most = rolls.iter().map(|r| r.ev).fold(0., f64::max);
        let mut picks: Vec<Row> = picks(&prices).into_iter().map(|pick| Row { value: pick.value(set.mode), profit: pick.profit(set.mode) - if set.runner { entry } else { 0. }, best: pick.best_version(set.mode).cloned(), pick }).collect();
        picks.retain(|r| r.value > 0. && r.profit >= set.min_profit);
        picks.sort_by(|a, b| b.profit.total_cmp(&a.profit));
        picks.truncate(PICKS);
        if set.skip_thin { for r in &mut picks { r.pick.versions.retain(|v| !prices.thin(&v.name)) } }
        Sums { best: best_states(&states), ran: set.runner.then(|| Ran { entry, profit: run.profit(most), an_hour: run.an_hour(most) }), prices, rolls, states, picks }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Shown {
    pub set: Set,
    /// None until there are prices.
    pub sums: Option<Arc<Sums>>,
    /// When poe.ninja's were had, in ms.
    pub updated: Option<i64>,
    pub rates: Rates,
    pub hotkey: Option<String>,
}
pub enum Do { OneGem(bool), State(&'static str), Mode(Mode), MinProfit(f64), SkipThin(bool), Runner(bool) }

#[derive(Default)]
pub struct LabGems { now: Shown, unit: PriceUnit }
impl LabGems {
    fn read(&mut self, cx: &Cx<Self>) {
        let w = cx.tool(KIND);
        self.now.set = Set::read(&w);
        self.now.hotkey = w["hotkey"].as_str().filter(|k| !k.is_empty()).map(String::from);
        self.unit = woke_choices::unit(&cx.settings(), false);
    }
    fn sum(&mut self, cx: &mut Cx<Self>) {
        cx.changed();
        let book = cx.prices().clone();
        self.now.rates = book.rates(self.unit);
        self.now.updated = book.updated_at.map(|t| t as i64);
        let list = book.list();
        self.now.sums = (!cx.played().poe2() && !list.items.is_empty()).then(|| Sums::new(&list.counted().collect::<Vec<_>>(), &self.now.set).into());
    }
}
impl Feature for LabGems {
    const KINDS: &'static [&'static str] = &[KIND];
    type State = Shown;
    type Do = Do;
    fn state(&self) -> Shown { self.now.clone() }
    fn start(&mut self, cx: &mut Cx<Self>) { self.read(cx); self.sum(cx) }
    fn settings(&mut self, cx: &mut Cx<Self>) {
        let (was, unit, key) = (self.now.set.clone(), self.unit, self.now.hotkey.clone());
        self.read(cx);
        if was != self.now.set || unit != self.unit { self.sum(cx) } else if key != self.now.hotkey { cx.changed() }
    }
    fn played(&mut self, _: &Played, cx: &mut Cx<Self>) { self.sum(cx) }
    fn prices(&mut self, cx: &mut Cx<Self>) { self.sum(cx) }
    fn act(&mut self, what: Do, cx: &mut Cx<Self>) {
        let (key, to) = match what {
            Do::OneGem(on) => ("view", json!(if on { "specific" } else { "color" })),
            Do::State(s) => ("gemState", json!(s)),
            Do::Mode(m) => ("specificMode", json!(if m == Mode::Choose { "choose" } else { "random" })),
            Do::MinProfit(n) => ("minProfit", if n.fract() == 0. { json!(n as i64) } else { json!(n) }),
            Do::SkipThin(on) => ("skipThin", json!(on)),
            Do::Runner(on) => ("runner", json!(on)),
        };
        cx.change_tool(KIND, |w| w[key] = to);
        self.settings(cx);
    }
}
