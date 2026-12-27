//! A mod line's numbers with their tier's ranges, as an advanced copy shows them
//! ("106(85-109)% increased Physical Damage"), for the card's roll bars.
use crate::text::{decimals, n, re};
use woke_base::num::round;
use woke_net::js::{fixed, num, to_fixed};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Roll { pub now: f64, pub lo: f64, pub hi: f64, pub step: f64 }
impl Roll {
    /// One step up or down the range from where it is now.
    pub fn stepped(&self, up: bool) -> f64 {
        let v = (self.now + if up { self.step } else { -self.step }).min(self.hi).max(self.lo);
        fixed(round(v / self.step) * self.step, 6)
    }
}
macro_rules! ranged { () => { re!(r"(-?[0-9]+(?:\.[0-9]+)?)\((-?[0-9.]+)-(-?[0-9.]+)\)") } }
fn places(a: &str, b: &str) -> usize { decimals(a).max(decimals(b)) }

/// Each number on the line that has a range, in order. A range of one value is left out.
pub fn rolls(line: &str) -> Vec<Roll> {
    ranged!().captures_iter(line).map(|c| {
        let (a, b) = (n(&c[2]), n(&c[3]));
        Roll { now: n(&c[1]), lo: a.min(b), hi: a.max(b), step: [1., 0.1, 0.01, 0.001][places(&c[2], &c[3]).min(3)] }
    }).filter(|r| r.hi > r.lo).collect()
}
/// The line with its `k`th number of `rolls` set to `value`, kept inside its range.
pub fn set_roll(line: &str, k: usize, value: f64) -> String {
    let mut at = 0;
    ranged!().replace_all(line, |c: &regex::Captures| {
        let (a, b) = (n(&c[2]), n(&c[3]));
        if a == b { return c[0].to_owned() }
        at += 1;
        if at != k + 1 { return c[0].to_owned() }
        let v = value.min(a.max(b)).max(a.min(b));
        let dp = places(&c[2], &c[3]);
        format!("{}({}-{})", if dp > 0 { to_fixed(v, dp) } else { num(round(v)) }, &c[2], &c[3])
    }).into_owned()
}
