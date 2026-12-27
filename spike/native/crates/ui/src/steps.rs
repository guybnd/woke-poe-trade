//! What the wheel and the arrow keys do to a number in a box (number-wheel.ts).

/// How a number box steps. As it comes: by 1, and never from above zero to below it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Steps { by: f64, /** No grid: one more or less than whatever is there. */ any: bool, least: Option<f64>, most: Option<f64>, first: Option<f64>, wheel: bool }
impl Default for Steps {
    fn default() -> Steps { Steps { by: 1., any: false, least: None, most: None, first: None, wheel: true } }
}
impl Steps {
    pub fn from(least: f64) -> Steps { Steps { least: Some(least), ..Steps::default() } }
    pub fn within(least: f64, most: f64) -> Steps { Steps { least: Some(least), most: Some(most), ..Steps::default() } }
    /// A price: one more or less, from nothing up.
    pub fn price() -> Steps { Steps { any: true, ..Steps::from(0.) } }
    pub fn by(self, by: f64) -> Steps { Steps { by: if by > 0. { by } else { 1. }, ..self } }
    /// Where an empty box starts.
    pub fn first(self, n: f64) -> Steps { Steps { first: Some(n), ..self } }
    /// The wheel is what the box stands in does: only the keys step it.
    pub fn keys_only(self) -> Steps { Steps { wheel: false, ..self } }
    pub(crate) fn takes_wheel(&self) -> bool { self.wheel }
    pub fn at(self, v: impl Into<Option<f64>>) -> Stepped { Stepped { v: v.into(), steps: self } }

    /// The number one step on, or None when it stays.
    pub fn next(&self, now: Option<f64>, up: bool) -> Option<f64> {
        let clamp = |n: f64| n.min(self.most.unwrap_or(f64::INFINITY)).max(self.least.unwrap_or(f64::NEG_INFINITY));
        let Some(now) = now else {
            return Some(clamp(self.first.unwrap_or(if up { self.least.unwrap_or(0.) } else { self.most.or(self.least).unwrap_or(0.) })))
        };
        // Past the end it moves to already: what was typed is left alone.
        if up && self.most.is_some_and(|m| now >= m) || !up && self.least.is_some_and(|m| now <= m) { return None }
        if !up && self.least.is_none() && now >= 0. && now - self.by < 0. { return (now != 0.).then_some(0.) }
        // On the grid, so that steps of 0.01 never come to 0.30000000000000004.
        let base = if self.any { now } else { self.least.unwrap_or(0.) };
        let places = [self.by, base, now].map(decimals).into_iter().max().unwrap_or(0);
        let k = (now - base) / self.by;
        let k = if (k - k.round()).abs() < 1e-9 { k.round() + if up { 1. } else { -1. } } else if up { k.ceil() } else { k.floor() };
        let next = clamp(format!("{:.*}", places, base + k * self.by).parse().unwrap_or(now));
        (next != now).then_some(next + 0.)
    }
}
fn decimals(n: f64) -> usize { let s = format!("{n}"); s.find('.').map_or(0, |dot| s.len() - dot - 1) }

/// The number of a box, and how it steps: a bare number steps as it comes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stepped { pub v: Option<f64>, pub steps: Steps }
impl From<f64> for Stepped { fn from(v: f64) -> Stepped { Steps::default().at(v) } }
impl From<Option<f64>> for Stepped { fn from(v: Option<f64>) -> Stepped { Steps::default().at(v) } }

#[cfg(test)]
mod tests {
    use super::*;
    /// number-wheel.test.ts's cases, and some more.
    #[test]
    fn steps_as_todays_boxes_do() {
        let plain = Steps::default();
        let (roll, cent) = (Steps::within(30., 40.), Steps::default().by(0.01));
        assert_eq!([cent.next(Some(0.29), true), cent.by(0.1).next(Some(0.1), true), roll.next(Some(40.), true), roll.next(Some(30.), false), roll.next(Some(45.), true)], [Some(0.3), Some(0.2), None, None, None]);
        assert_eq!([plain.next(Some(34.4), true), plain.next(Some(34.4), false), Steps::within(-10., -1.).next(Some(-5.), true)], [Some(35.), Some(34.), Some(-4.)]);
        assert_eq!([roll.first(37.).next(None, true), roll.first(37.).next(None, false), roll.next(None, true), roll.next(None, false)], [Some(37.), Some(37.), Some(30.), Some(40.)]);
        assert_eq!([plain.next(Some(5.), true), plain.next(Some(5.), false), plain.next(Some(0.5), false), plain.next(Some(0.), false), plain.next(Some(-2.), false)], [Some(6.), Some(4.), Some(0.), None, Some(-3.)]);
        assert_eq!([plain.next(Some(1.5), true), plain.next(Some(1.5), false), plain.next(None, true), plain.next(None, false)], [Some(2.), Some(1.), Some(0.), Some(0.)]);
        let b = Steps::within(0., 100.).by(5.);
        assert_eq!([b.next(Some(98.), true), b.next(Some(100.), true), b.next(Some(140.), true), b.next(Some(140.), false), b.next(None, false), b.next(None, true)], [Some(100.), None, None, Some(100.), Some(100.), Some(0.)]);
        let fine = Steps::from(0.).by(0.1);
        assert_eq!([fine.next(Some(0.2), true), fine.next(Some(0.3), false), fine.next(Some(0.), false)], [Some(0.3), Some(0.2), None]);
        assert_eq!([Steps::price().next(Some(2.37), true), Steps::price().next(Some(0.4), false)], [Some(3.37), Some(0.)]);
        assert_eq!([Steps::from(1.).by(2.).next(Some(2.), true), plain.first(42.).next(None, true)], [Some(3.), Some(42.)]);
    }
}
