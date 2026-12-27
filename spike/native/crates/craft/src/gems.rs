//! Lab gems (PoE 1): what a try at the Divine Font is worth. You bring a gem;
//! the font offers three transfigured ones of a colour, or of that gem.
use crate::Str;
use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;
use woke_net::prices::list::Item;
use woke_net::prices::trust::THIN_GAPS;

/// The font offers this many; you take one.
pub const DRAWS: i32 = 3;
/// Level and quality of the gem you bring, as poe.ninja names them.
pub const STATES: [&str; 4] = ["1", "1/20", "20", "20/20"];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Colour { Red, Green, Blue }
impl Colour {
    pub const ALL: [Colour; 3] = [Colour::Red, Colour::Green, Colour::Blue];
    pub fn name(self) -> &'static str { ["Red", "Green", "Blue"][self as usize] }
    /// The font's gems of this colour.
    pub fn pool(self) -> &'static [Str] {
        static POOLS: OnceLock<[Vec<Str>; 3]> = OnceLock::new();
        &POOLS.get_or_init(|| {
            #[derive(serde::Deserialize)]
            struct File { r: Vec<Str>, g: Vec<Str>, b: Vec<Str> }
            let f: File = serde_json::from_str(include_str!("../data/gem-colors.json")).expect("gem-colors.json");
            [f.r, f.g, f.b]
        })[self as usize]
    }
}

/// "Cleave of Rage": "Cleave".
pub fn base_name(gem: &str) -> &str { gem.rfind(" of ").map_or(gem, |i| &gem[..i]) }

/// "20/20": "20 / 20%".
pub fn state_text(state: &str) -> String {
    let (level, quality) = state.split_once('/').unwrap_or((state, "0"));
    format!("{level} / {quality}%")
}

/// The cheapest listing of every gem at one level and quality.
#[derive(Clone, Debug, Default)]
pub struct Prices {
    chaos: HashMap<Str, f64>,
    /// Those whose listing few people trade: easy to fake.
    thin: HashSet<Str>,
    /// Thin transfigured gems count as without a price.
    skip: bool,
}
impl Prices {
    /// `items` with the price to count each at (`List::counted`).
    pub fn new<'a>(items: impl IntoIterator<Item = (&'a Item, f64)>, state: &str, skip_thin: bool) -> Prices {
        let mut best: HashMap<&Str, (f64, u32)> = HashMap::new();
        for (i, chaos) in items {
            if &*i.kind != "SkillGem" || &*i.variant != state { continue }
            let seen = best.entry(&i.name).or_insert((chaos, i.gaps));
            if chaos < seen.0 { *seen = (chaos, i.gaps) }
        }
        let thin = best.iter().filter(|(_, b)| b.1 >= THIN_GAPS).map(|(n, _)| (*n).clone()).collect();
        Prices { chaos: best.into_iter().map(|(n, b)| (n.clone(), b.0)).collect(), thin, skip: skip_thin }
    }
    pub fn thin(&self, gem: &str) -> bool { self.thin.contains(gem) }
    /// Of a transfigured gem. A thin one can still be offered, so it stays in the pool, at 0.
    pub fn of(&self, gem: &str) -> Option<f64> { if self.skip && self.thin(gem) { None } else { self.chaos.get(gem).copied() } }
    /// Of the gem you bring: a thin price still counts, or it would be free.
    pub fn base(&self, gem: &str) -> Option<f64> { self.chaos.get(gem).copied() }
    /// How many of a colour's gems have only a thin price.
    pub fn thin_in(&self, c: Colour) -> usize { c.pool().iter().filter(|n| self.thin(n)).count() }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Gem { pub name: Str, pub chaos: Option<f64> }

/// Any gem of a colour.
#[derive(Clone, Debug, PartialEq)]
pub struct Roll {
    pub colour: Colour,
    pub pool: usize,
    /// Those with a price.
    pub listed: usize,
    /// What the best of the offered gems is worth on average.
    pub ev: f64,
    /// The chance that a given gem is among the offered.
    pub each: f64,
    pub top: Vec<Gem>,
}

fn dearest_first(gems: &mut [Gem]) { gems.sort_by(|a, b| b.chaos.unwrap_or(0.).total_cmp(&a.chaos.unwrap_or(0.))) }
fn cube(x: f64) -> f64 { x.powi(DRAWS) }

pub fn rolls(p: &Prices, top: usize) -> [Roll; 3] {
    Colour::ALL.map(|colour| {
        let mut gems: Vec<Gem> = colour.pool().iter().map(|n| Gem { name: n.clone(), chaos: p.of(n) }).collect();
        dearest_first(&mut gems);
        let n = gems.len() as f64;
        // The gem at place i is the best of the draws when none is dearer and not all are cheaper.
        let ev = gems.iter().enumerate().map(|(i, g)| g.chaos.unwrap_or(0.) * (cube((n - i as f64) / n) - cube((n - i as f64 - 1.) / n))).sum();
        let listed = gems.iter().filter(|g| g.chaos.is_some()).count();
        gems.retain(|g| g.chaos.is_some());
        gems.truncate(top);
        Roll { colour, pool: n as usize, listed, ev, each: 1. - cube((n - 1.) / n), top: gems }
    })
}

/// A colour's worth for each gem you could bring.
#[derive(Clone, Debug, PartialEq)]
pub struct State { pub state: &'static str, pub ev: [f64; 3] }

pub fn states(items: &[(&Item, f64)], skip_thin: bool) -> [State; 4] {
    STATES.map(|state| State { state, ev: rolls(&Prices::new(items.iter().copied(), state, skip_thin), 0).map(|r| r.ev) })
}
/// The state worth the most for each colour; none where nothing has a price.
pub fn best_states(all: &[State; 4]) -> [Option<&'static str>; 3] {
    [0, 1, 2].map(|c| {
        let mut top = (0., None);
        for s in all { if s.ev[c] > top.0 { top = (s.ev[c], Some(s.state)) } }
        top.1
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode { /** You pick the version. */ Choose, Random }

/// Another version of one gem.
#[derive(Clone, Debug, PartialEq)]
pub struct Pick {
    pub base: Str,
    pub colour: Colour,
    pub base_chaos: Option<f64>,
    /// Dearest first.
    pub versions: Vec<Gem>,
    pub best: f64,
    pub average: f64,
}
impl Pick {
    pub fn value(&self, mode: Mode) -> f64 { if mode == Mode::Choose { self.best } else { self.average } }
    /// After paying for the gem you bring; one without a price counts as free.
    pub fn profit(&self, mode: Mode) -> f64 { self.value(mode) - self.base_chaos.unwrap_or(0.) }
    /// The version that makes the value. An average has none.
    pub fn best_version(&self, mode: Mode) -> Option<&Str> {
        if mode != Mode::Choose || self.best <= 0. { return None }
        self.versions.iter().find(|v| v.chaos == Some(self.best)).map(|v| &v.name)
    }
}

pub fn picks(p: &Prices) -> Vec<Pick> {
    let mut out: Vec<Pick> = vec![];
    for colour in Colour::ALL {
        let from = out.len();
        for name in colour.pool() {
            let gem = Gem { name: name.clone(), chaos: p.of(name) };
            let base = base_name(name);
            match out[from..].iter_mut().find(|k| &*k.base == base) {
                Some(k) => k.versions.push(gem),
                None => out.push(Pick { base: base.into(), colour, base_chaos: p.base(base), versions: vec![gem], best: 0., average: 0. }),
            }
        }
        for k in &mut out[from..] {
            let worth = |v: &Gem| v.chaos.unwrap_or(0.);
            k.best = k.versions.iter().map(worth).fold(f64::NEG_INFINITY, f64::max);
            k.average = k.versions.iter().map(worth).sum::<f64>() / k.versions.len() as f64;
            dearest_first(&mut k.versions);
        }
    }
    out
}

/// What a run costs beside the gem you bring.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Run { /** Two font tries, and an offering to get in. */ pub eternal: bool, /** The offering's price. */ pub entry: f64, pub gem: f64, pub minutes: f64 }
impl Run {
    fn tries(&self) -> f64 { if self.eternal { 2. } else { 1. } }
    /// With the best colour on every try.
    pub fn profit(&self, best: f64) -> f64 { best * self.tries() - (self.entry + self.gem * self.tries()) }
    pub fn an_hour(&self, best: f64) -> Option<f64> { (self.minutes > 0.).then(|| self.profit(best) * 60. / self.minutes) }
}
