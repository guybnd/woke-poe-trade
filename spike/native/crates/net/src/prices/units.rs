//! Prices as text and in the unit the player reads them in. Prices are kept in
//! Chaos Orbs; these only turn them into what is shown.

use crate::js;
use serde::{Deserialize, Serialize};

/// The player's pick: PoE 2 exalts (its default), chaos or divines; PoE 1 chaos
/// (where `Exalt` reads as chaos) or divines.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum PriceUnit {
    #[default]
    #[serde(rename = "ex")]
    Exalt,
    #[serde(rename = "chaos")]
    Chaos,
    #[serde(rename = "div")]
    Divine,
}
impl PriceUnit {
    /// Its short word. PoE 1 has no price in exalts.
    pub fn coin(self, poe2: bool) -> &'static str { match self { PriceUnit::Divine => "div", PriceUnit::Exalt if poe2 => "ex", _ => "c" } }
    pub fn of_coin(word: &str) -> PriceUnit { match word { "div" => PriceUnit::Divine, "ex" => PriceUnit::Exalt, _ => PriceUnit::Chaos } }
}

/// The rates every shown price goes through. Unset until prices load.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rates {
    /// A Divine Orb in chaos.
    pub divine: Option<f64>,
    /// An Exalted Orb in chaos, PoE 2 only.
    pub exalt: Option<f64>,
    pub pick: PriceUnit,
}

/// What a lone price or a range reads as.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct CurrencyValue {
    pub min: f64,
    pub max: f64,
    /// "chaos", "div" or "ex".
    pub currency: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Show {
    /// Divines once it's worth at least one.
    Auto,
    Chaos,
    Divine,
}

fn some(rate: Option<f64>) -> Option<f64> {
    rate.filter(|r| *r > 0.0)
}

impl Rates {
    /// The small unit when it is the exalt: PoE 2, unless the player picked chaos.
    pub fn small_exalt(&self) -> Option<f64> {
        some(self.exalt).filter(|_| self.pick != PriceUnit::Chaos)
    }

    /// What follows a small-unit number written tight: "40c", "40 ex".
    pub fn small_suffix(&self) -> &'static str {
        if self.small_exalt().is_some() { " ex" } else { "c" }
    }
    pub fn to_small(&self, chaos: f64) -> f64 {
        self.small_exalt().map_or(chaos, |e| chaos / e)
    }

    /// One price, or the two ends of a range, in the unit it reads best in.
    pub fn auto_currency(&self, value: &[f64]) -> CurrencyValue {
        let (Some(&min), Some(&max)) = (value.first(), value.last()) else {
            return CurrencyValue { min: 0.0, max: 0.0, currency: "chaos" };
        };
        let divine = some(self.divine);
        let rate = divine.unwrap_or(9999.0);
        let in_div = |currency| CurrencyValue { min: min / rate, max: max / rate, currency };
        if self.pick == PriceUnit::Divine && divine.is_some() {
            return in_div("div");
        }
        if worth_a_divine(max, rate) {
            return if value.len() == 1 && max < rate * 1.06 { CurrencyValue { min: 1.0, max: 1.0, currency: "div" } } else { in_div("div") };
        }
        match self.small_exalt() {
            Some(e) => CurrencyValue { min: min / e, max: max / e, currency: "ex" },
            None => CurrencyValue { min, max, currency: "chaos" },
        }
    }

    /// "45 c", "1.5 div", or "120 ex" in PoE 2. `orb`: the item is an Exalted
    /// Orb itself, whose price in exalts would always be 1.
    pub fn format(&self, chaos: f64, show: Show, orb: bool) -> String {
        let divine = some(self.divine);
        let div = |d: f64| format!("{} div", format_amount(chaos / d));
        if let Some(d) = divine
            && (self.pick == PriceUnit::Divine || (show != Show::Chaos && (show == Show::Divine || worth_a_divine(chaos, d))))
        {
            return div(d);
        }
        if !orb {
            // With chaos picked, under 1c still reads in exalts.
            let mixed = some(self.exalt).filter(|_| self.pick == PriceUnit::Chaos && show == Show::Auto && chaos != 0.0 && chaos.abs() < 1.0);
            if let Some(e) = self.small_exalt().or(mixed) {
                return format!("{} ex", format_amount(chaos / e));
            }
        }
        format!("{} c", format_amount(chaos))
    }

    /// A price in the player's unit.
    pub fn price(&self, chaos: f64) -> String {
        self.format(chaos, Show::Auto, false)
    }

    /// "1 div / 12,000" for a bulk item under 1c (PoE 2: under an exalt).
    pub fn unit_price(&self, chaos: f64) -> String {
        let bulk = if self.small_exalt().is_some_and(|e| chaos >= e) { None } else { bulk_per_divine(chaos, self.divine) };
        bulk.map_or_else(|| self.price(chaos), |n| format!("1 div / {}", js::locale(n)))
    }

    /// A price back in chaos: its top end.
    pub fn chaos_of(&self, v: &CurrencyValue) -> f64 {
        match v.currency {
            "div" => v.max * self.divine.unwrap_or(1.0),
            "ex" => v.max * self.small_exalt().unwrap_or(1.0),
            _ => v.max,
        }
    }
}

/// How many of a cheap item a divine buys, rounded to read at a glance.
pub fn bulk_per_divine(chaos: f64, divine: Option<f64>) -> Option<f64> {
    let divine = some(divine)?;
    if !(chaos > 0.0 && chaos < 1.0) {
        return None;
    }
    let n = divine / chaos;
    if !n.is_finite() || n < 1.0 {
        return None;
    }
    if n < 100.0 {
        return Some(js::round(n));
    }
    let step = 10f64.powi(n.log10().floor() as i32 - 1);
    Some(js::round(n / step) * step)
}

/// One rounding for every price: one decimal under 10, whole above, and under
/// 0.1 the first digit that isn't zero, so a price never reads as 0.
pub fn format_amount(v: f64) -> String {
    let abs = v.abs();
    js::num(if abs >= 10.0 {
        js::round(v)
    } else if abs > 0.0 && abs < 0.1 {
        js::precision(v, 1)
    } else {
        js::fixed(v, 1)
    })
}

/// "90,000": the digits before the point grouped.
pub fn group_amount(text: &str) -> String {
    let (int, frac) = text.split_once('.').map_or((text, None), |(i, f)| (i, Some(f)));
    let (sign, digits) = int.strip_prefix('-').map_or(("", int), |d| ("-", d));
    if !digits.bytes().all(|b| b.is_ascii_digit()) {
        return text.to_string();
    }
    let mut out = sign.to_string();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    match frac {
        Some(f) => format!("{out}.{f}"),
        None => out,
    }
}

/// Decided on the price and the divine both rounded as shown, so 199.6c with a
/// divine at 200 reads "1 div", and never "0.9 div".
pub fn worth_a_divine(chaos: f64, divine: f64) -> bool {
    let shown = |v: f64| js::number(&format_amount(v));
    let abs = chaos.abs();
    shown(abs) >= shown(divine) && shown(abs / divine) >= 1.0
}

/// "3.5" with hair spaces round the point, or "1 / 12" for a fraction.
pub fn display_rounding(value: f64, fraction: bool) -> String {
    let hair = |n: f64| js::num(n).replacen('.', "\u{200A}.\u{200A}", 1);
    if fraction && value.abs() < 1.0 {
        if value == 0.0 {
            return "0".into();
        }
        let n = display_rounding(1.0 / value, false);
        return if n == "1" { n } else { format!("1\u{200A}/\u{200A}{n}") };
    }
    if value != 0.0 && value.abs() < 0.1 {
        hair(js::precision(value, 1))
    } else if value.abs() < 10.0 {
        hair(js::fixed(value, 1))
    } else {
        js::num(js::round(value))
    }
}

/// "just now", "4m", "2h", "3d".
pub fn ago(at: Option<f64>, now: f64) -> String {
    let Some(at) = at.filter(|t| *t != 0.0) else { return String::new() };
    let s = ((now - at) / 1000.0).max(0.0);
    match s {
        _ if s < 60.0 => "just now".into(),
        _ if s < 3600.0 => format!("{}m", (s / 60.0).floor()),
        _ if s < 86400.0 => format!("{}h", (s / 3600.0).floor()),
        _ => format!("{}d", (s / 86400.0).floor()),
    }
}

/// For a sentence: "just now", "4m ago".
pub fn ago_phrase(at: Option<f64>, now: f64) -> String {
    let a = ago(at, now);
    if a.is_empty() || a == "just now" { a } else { format!("{a} ago") }
}
