//! How a boss's runs fall out, by trying four thousand of them.
use crate::calc::Worth;

#[derive(Clone, Debug, PartialEq)]
pub struct Luck {
    /// The share of runs worth more than the entry.
    pub beat_entry: f64,
    pub median_profit: f64,
    /// Of the expected loot, what one drop makes.
    pub top_share: f64,
    pub top_name: Option<String>,
    /// To see it once, on average.
    pub runs_for_top: Option<f64>,
    pub profit_without_top: f64,
}

/// The same numbers each time, so what is shown doesn't jump about.
fn random(mut seed: u32) -> impl FnMut() -> f64 {
    move || {
        seed = seed.wrapping_add(0x6D2B79F5);
        let mut t = (seed ^ (seed >> 15)).wrapping_mul(1 | seed);
        t = t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t)) ^ t;
        f64::from(t ^ (t >> 14)) / 4294967296.
    }
}

const RUNS: usize = 4000;
/// Each drop on its own. A real boss drops a set number of uniques, so this
/// says how far runs swing, not exactly how they fall.
pub fn luck(w: &Worth) -> Luck {
    let rated: Vec<(&str, f64, f64, f64)> = w.drops.iter().filter(|d| d.included)
        .filter_map(|d| Some((d.name.as_str(), d.chance.filter(|c| *c > 0.)?, d.price.chaos? * d.qty, d.value))).collect();
    let mut rand = random(0x5eed);
    let mut wins = 0;
    let mut profits: Vec<f64> = (0..RUNS).map(|_| {
        let loot = rated.iter().fold(0., |n, d| if rand() < d.1 { n + d.2 } else { n });
        if loot > w.entry { wins += 1 }
        loot - w.entry
    }).collect();
    let (_, median, _) = profits.select_nth_unstable_by(RUNS / 2, f64::total_cmp);
    // What every kill gives is no luck.
    let top = rated.iter().find(|d| !w.boss.fight.is_some_and(|f| f.always(d.0)));
    Luck {
        beat_entry: f64::from(wins) / RUNS as f64,
        median_profit: *median,
        top_share: top.filter(|_| w.loot > 0.).map_or(0., |t| t.3 / w.loot),
        top_name: top.map(|t| t.0.into()),
        runs_for_top: top.map(|t| 1. / t.1),
        profit_without_top: w.profit - top.map_or(0., |t| t.3),
    }
}

/// From here on one drop makes too much of it.
pub const SWINGY: f64 = 0.4;
/// The bar of the Luck check: the top drop's share, and what it means.
pub struct Bar { pub share: f64, pub swingy: bool, pub tip: String }
impl Bar {
    pub fn new(top_share: f64) -> Bar {
        let share = top_share.clamp(0., 1.);
        let pct = (share * 100. + 0.5).floor();
        let swingy = share >= SWINGY;
        Bar { share, swingy, tip: if swingy { format!("Swingy: {pct}% of the value is one drop. Plan for many runs.") } else { format!("Steady: no single drop carries most of the value (top drop {pct}%).") } }
    }
    pub fn word(&self) -> &'static str { if self.swingy { "Swingy" } else { "Steady" } }
}
