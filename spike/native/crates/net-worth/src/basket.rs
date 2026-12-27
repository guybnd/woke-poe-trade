//! Which side moved, the divine or chaos: a dozen everyday orbs, priced now and
//! a day ago from the app's own saved prices. What they held still against is
//! what kept its worth. PoE 1 only. From basket.ts and basket-now.ts.
use std::collections::HashMap;
use woke_net::js;

pub const ORBS: [&str; 12] = ["Exalted Orb", "Chromatic Orb", "Orb of Fusing", "Orb of Alchemy", "Orb of Scouring", "Vaal Orb", "Gemcutter's Prism", "Orb of Annulment", "Regal Orb", "Orb of Regret", "Stacked Deck", "Ancient Orb"];
pub const CATEGORY: &str = "Currency";
const DIVINE: &str = "Divine Orb";
const HOUR: i64 = 3_600_000;
/// How far back the other price is looked for, the longest first.
pub const BACK: [i64; 8] = [24 * HOUR, 21 * HOUR, 18 * HOUR, 15 * HOUR, 12 * HOUR, 9 * HOUR, 6 * HOUR, 3 * HOUR];
/// Closer together than this it's poe.ninja's noise.
pub const LEAST: i64 = 2 * HOUR;
/// Under this it held still; over three times as much is a bad read.
const FLAT: f64 = 0.02;
const MOST: f64 = 3.;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mover { Divine, Chaos, Both, Neither }
/// `chaos`, `divines`: how the basket moved in each (0.06 is 6% up). `divine`: a divine's own price in chaos.
#[derive(Clone, Debug, PartialEq)]
pub struct Basket { pub items: usize, pub chaos: f64, pub divines: f64, pub divine: f64, pub mover: Mover, pub span: String }

pub fn mover(chaos: f64, divines: f64, divine: f64) -> Mover {
    if divine.abs() < FLAT { return Mover::Neither }
    let (c, d) = (chaos.abs(), divines.abs());
    if c <= d / 2. || (c < FLAT && d >= FLAT) { Mover::Divine } else if d <= c / 2. || (d < FLAT && c >= FLAT) { Mover::Chaos } else { Mover::Both }
}
impl Basket {
    /// From `before` to `after`, `gap` apart. None without a divine at both, or with under half the orbs.
    pub fn of(before: &HashMap<String, f64>, after: &HashMap<String, f64>, gap: i64) -> Option<Basket> {
        let step = |name: &str| { let at = |m: &HashMap<String, f64>| m.get(name).copied().filter(|p| p.is_finite() && *p > 0.); let r = at(after)? / at(before)?; (r <= MOST && r >= 1. / MOST).then_some(r) };
        let divine = step(DIVINE)?;
        let all: Vec<f64> = ORBS.iter().filter_map(|n| step(n)).collect();
        if all.len() < ORBS.len().div_ceil(2) { return None }
        let up = (all.iter().map(|r| r.ln()).sum::<f64>() / all.len() as f64).exp();
        let (chaos, divines, divine) = (up - 1., up / divine - 1., divine - 1.);
        Some(Basket { items: all.len(), chaos, divines, divine, mover: mover(chaos, divines, divine), span: gap_label(gap) })
    }
    pub fn sentence(&self) -> String {
        match self.mover {
            Mover::Divine => format!("Mostly the divine {}, not your items.", if self.divine > 0. { "rose" } else { "fell" }),
            Mover::Chaos => format!("Mostly chaos {}; your items held in divines.", if self.chaos > 0. { "fell" } else { "rose" }),
            Mover::Both => "Split: the divine and your items both moved.".into(),
            Mover::Neither => "The divine held its chaos price.".into(),
        }
    }
    /// All of it in a line, for the hover of what inflation did.
    pub fn line(&self) -> String {
        format!("Last {}: Divine {} in chaos. {} (Basket of {} staple currencies: {} in chaos, {} in divines)", self.span, way(self.divine), self.sentence(), self.items, way(self.chaos), way(self.divines))
    }
}
fn whole(x: f64) -> f64 { js::round(x * 100.) }
pub fn size(x: f64) -> String { format!("{}%", js::num(js::round(x.abs() * 100.))) }
fn way(x: f64) -> String { if whole(x) == 0. { "flat".into() } else { format!("{} {}", if x > 0. { "up" } else { "down" }, size(x)) } }
/// "+8%".
pub fn percent(x: f64) -> String { if whole(x) == 0. { "0%".into() } else { format!("{}{}", if x > 0. { '+' } else { '−' }, size(x)) } }
/// Up, down or neither, as it's shown.
pub fn went(x: f64) -> std::cmp::Ordering { whole(x).partial_cmp(&0.).unwrap_or(std::cmp::Ordering::Equal) }
/// "21h", "2d 3h".
pub fn gap_label(ms: i64) -> String {
    let h = js::round(ms as f64 / HOUR as f64) as i64;
    if h < 48 { format!("{h}h") } else if h % 24 != 0 { format!("{}d {}h", h / 24, h % 24) } else { format!("{}d", h / 24) }
}
