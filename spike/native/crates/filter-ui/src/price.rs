//! Loot prices as text (loot-game.ts): kept in chaos, read in chaos, exalts or divines.
use woke_loot::currency::Unit;
use woke_loot::js;
pub use woke_net::prices::units::PriceUnit;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Label { C, Ex, Div }
impl Label {
    pub fn as_str(self) -> &'static str {
        match self { Label::C => "c", Label::Ex => "ex", Label::Div => "div" }
    }
    pub fn words(self) -> &'static str {
        match self { Label::C => "chaos", Label::Ex => "exalts", Label::Div => "divines" }
    }
}

/// What the other units cost in chaos now.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Rates {
    pub poe2: bool,
    pub divine: Option<f64>,
    pub exalt: Option<f64>,
    /// The unit you read prices in: exalts in PoE 2 unless you pick another.
    pub pick: PriceUnit,
}

pub fn grouped(n: f64) -> String {
    let s = format!("{:.0}", n.abs());
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 { out.push(',') }
        out.push(c);
    }
    if n < 0. { format!("-{out}") } else { out }
}

impl Rates {
    pub fn label(&self, v: f64, name: Option<&str>) -> Label {
        let rounded = |n: f64| if n >= 10. { js::round(n) } else { js::fixed(n, 1) };
        if self.pick == PriceUnit::Divine && self.divine.is_some_and(|d| d > 0.) { return Label::Div }
        if let Some(d) = self.divine.filter(|d| *d > 0. && v > 0. && name != Some("Divine Orb"))
            && rounded(v) >= rounded(d) && rounded(v / d) >= 1. { return Label::Div }
        if self.poe2 && self.exalt.is_some_and(|e| e > 0.) && (self.pick == PriceUnit::Exalt || self.pick == PriceUnit::Chaos && v < 1.) { return Label::Ex }
        Label::C
    }
    /// The unit a price is read in, and what one costs: None for chaos.
    pub fn unit(&self, v: f64, name: Option<&str>) -> crate::edit::In {
        match self.label(v, name) {
            Label::C => None,
            Label::Ex => self.of(Unit::Exalt),
            Label::Div => self.of(Unit::Divine),
        }
    }
    pub fn of(&self, u: Unit) -> crate::edit::In {
        match u { Unit::Exalt => self.exalt, Unit::Divine => self.divine }.filter(|p| *p > 0.).map(|p| (u, p))
    }
    fn per(&self, l: Label) -> f64 {
        match l {
            Label::C => 1.,
            Label::Ex => self.exalt.map_or(1., |e| 1. / e),
            Label::Div => self.divine.map_or(1., |d| 1. / d),
        }
    }
    /// A price in chaos as a number of `l`, and back.
    pub fn to(&self, v: f64, l: Label) -> f64 { v * self.per(l) }
    pub fn from(&self, n: f64, l: Label) -> f64 { n / self.per(l) }

    /// "12c", "0.25c", "40 ex", "1.9 div".
    pub fn text(&self, v: f64, name: Option<&str>) -> String {
        let l = self.label(v, name);
        let v = self.to(v, l);
        let sep = if l == Label::C { "" } else { " " };
        let n = if v >= 100. { grouped(js::round(v)) } else if v >= 10. { js::num(js::round(v)).to_string() } else if v >= 1. { js::num(js::fixed(v, 1)).to_string() } else { js::num(js::precision(v, 2)).to_string() };
        format!("{n}{sep}{}", l.as_str())
    }
    /// Divines from one up, as chancing counts: "12 div", "3.4 div" (lootPriceDiv).
    pub fn divs(&self, v: f64) -> String {
        let Some(d) = self.divine.filter(|d| *d > 0. && v >= *d).map(|d| v / d) else { return self.text(v, None) };
        format!("{} div", if d >= 100. { grouped(js::round(d)) } else if d >= 10. { js::num(js::round(d)).to_string() } else { js::num(js::fixed(d, 1)).to_string() })
    }
    /// The number under a ruler's handle, and its unit.
    pub fn ruler(&self, v: f64) -> (f64, Label) {
        let l = self.label(v, None);
        (round(self.to(v, l)), l)
    }
    pub fn ruler_text(&self, v: f64) -> String {
        let (n, l) = self.ruler(v);
        if n >= 1000. { format!("{}k{}", js::num(js::precision(n / 1000., 2)), l.as_str()) } else { format!("{}{}", js::num(n), l.as_str()) }
    }
}
/// Two significant figures under 10, whole above.
pub fn round(v: f64) -> f64 {
    if v >= 10. { js::round(v) } else { js::precision(v, 2) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn units() {
        let one = Rates { poe2: false, divine: Some(174.), exalt: None, pick: PriceUnit::Exalt };
        assert_eq!(one.text(0.25, None), "0.25c");
        assert_eq!(one.text(1.54, None), "1.5c");
        assert_eq!(one.text(12.4, None), "12c");
        assert_eq!(one.text(1740., None), "10 div");
        assert_eq!(one.text(174., Some("Divine Orb")), "174c");
        assert_eq!(one.text(50_000. * 174., None), "50,000 div");
        assert_eq!(one.divs(174. * 3.44), "3.4 div");
        assert_eq!(one.divs(174. * 12.), "12 div");
        assert_eq!(one.divs(50.), "50c");
        let two = Rates { poe2: true, divine: Some(20.), exalt: Some(0.1), pick: PriceUnit::Exalt };
        assert_eq!((two.text(0.5, None), two.ruler_text(2.5), two.text(30., None)), ("5 ex".into(), "25ex".into(), "1.5 div".into()));
        let chaos = Rates { pick: PriceUnit::Chaos, ..two };
        assert_eq!((chaos.text(0.5, None), chaos.ruler_text(2.5)), ("5 ex".into(), "2.5c".into()));
        assert_eq!(Rates { pick: PriceUnit::Divine, ..one }.text(1.74, None), "0.01 div");
    }
}
