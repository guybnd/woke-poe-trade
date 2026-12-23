//! The currency chip beside Bulk, and Pricier's floor: which of the loaded
//! listings show, by what they ask. Neither searches by itself.

use crate::trade::listing::Listing;
use crate::js;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum View {
    All,
    Chaos,
    Divine,
    Exalted,
}

impl View {
    /// The trade site's currency id; None for every currency.
    pub fn tag(self) -> Option<&'static str> {
        match self {
            View::All => None,
            View::Chaos => Some("chaos"),
            View::Divine => Some("divine"),
            View::Exalted => Some("exalted"),
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            View::All => "All",
            View::Chaos => "Chaos",
            View::Divine => "Divine",
            View::Exalted => "Exalted",
        }
    }
    /// "divines", "chaos", "exalts": listings priced in that currency.
    pub fn what(self) -> &'static str {
        match self {
            View::All => "every currency",
            View::Chaos => "chaos",
            View::Divine => "divines",
            View::Exalted => "exalts",
        }
    }
    pub fn holds(self, currency: &str) -> bool {
        self.tag().is_none_or(|t| t == currency)
    }
}

/// The chip's steps for a search in `searched` currency.
pub fn steps(poe2: bool, searched: Option<&str>) -> &'static [View] {
    match (poe2, searched) {
        (false, _) => &[View::All, View::Chaos, View::Divine],
        (true, Some("exalted_divine")) => &[View::All, View::Exalted, View::Divine],
        (true, _) => &[View::All, View::Exalted, View::Divine, View::Chaos],
    }
}

/// Enough listings in the picked currency to stop loading pages.
pub const ENOUGH: usize = 10;

/// Whether the search's price filter lets more than one currency through.
pub fn has_choice(searched: Option<&str>, poe2: bool) -> bool {
    matches!(searched, None | Some("chaos_divine")) || (poe2 && searched == Some("exalted_divine"))
}

pub fn next(now: View, poe2: bool, searched: Option<&str>) -> View {
    let steps = steps(poe2, searched);
    let at = steps.iter().position(|s| *s == now).map_or(0, |i| i + 1);
    steps[at % steps.len()]
}

pub fn title(view: View, searched: Option<&str>, poe2: bool) -> String {
    let steps = steps(poe2, searched);
    let now = if view != View::All {
        format!("Showing only listings priced in {}.", if steps.contains(&view) { view } else { View::All }.what())
    } else if searched.is_none() || (poe2 && searched == Some("chaos_divine")) {
        "Showing listings in every currency.".into()
    } else if searched == Some("exalted_divine") {
        "Showing listings in exalts and divines.".into()
    } else {
        "Showing listings in chaos and divines.".into()
    };
    let labels: Vec<_> = steps.iter().map(|s| s.label()).collect();
    format!("{now} Click to change: {}. Filters the listings already loaded, without a new search.", labels.join(", "))
}

/// How far the opening fetch goes looking for chaos listings behind divine ones.
pub const CHAOS_HUNT_LIMIT: usize = 50;
/// Above this many divines nobody lists in chaos anyway.
const CHAOS_HUNT_MAX_DIV: f64 = 10.0;

/// The trade site sorts a mixed search by its own divine rate, which lags the
/// market, so the first pages can hold divine listings only while cheaper chaos
/// ones wait behind them. True while that may be so.
pub fn chaos_may_hide(listings: &[Listing], searched: Option<&str>, poe2: bool) -> bool {
    if poe2 || !has_choice(searched, poe2) || listings.iter().any(|l| l.price_currency == "chaos") {
        return false;
    }
    let divine = listings.iter().filter(|l| l.price_currency == "divine").map(|l| l.price_amount);
    divine.fold(f64::INFINITY, f64::min) <= CHAOS_HUNT_MAX_DIV
}

/// PoE 1's Exalted Orb asks are struck through: nobody pays in them there.
pub fn strikes_ask(currency: &str, poe2: bool) -> bool {
    currency == "exalted" && !poe2
}

/// Where Pricier's next search starts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Floor {
    pub min: f64,
    pub unit: &'static str,
}

impl Floor {
    /// "none new from 3 div".
    pub fn none_new(&self) -> String {
        let n = js::num(self.min);
        match self.unit {
            "divine" => format!("none new from {n} div"),
            "exalted" => format!("none new from {n} ex"),
            _ => format!("none new from {n}c"),
        }
    }
}

/// The priciest listing loaded, as its own amount: converted, it could skip
/// listings. `past`: a floor that already brought back nothing new.
pub fn pricier_floor(listings: &[Listing], searched: Option<&str>, poe2: bool, past: Option<f64>) -> Option<Floor> {
    let known: &[&str] = if poe2 { &["exalted", "exalted_divine", "divine", "chaos", "chaos_divine"] } else { &["chaos", "chaos_divine", "divine"] };
    if searched.is_some_and(|s| !s.is_empty() && !known.contains(&s)) {
        return None;
    }
    let unit = match searched {
        Some("divine") => "divine",
        Some("chaos") => "chaos",
        _ if poe2 => "exalted",
        _ => "chaos",
    };
    let top = listings.iter().filter(|l| l.price_currency == unit).map(|l| l.price_amount).fold(0.0, f64::max);
    if top == 0.0 {
        return None;
    }
    let (floor, step) = if unit == "divine" { ((top * 100.0).floor() / 100.0, 0.01) } else { (top.floor(), 1.0) };
    let min = match past {
        Some(p) if floor <= p => js::round((p + step) * 100.0) / 100.0,
        _ => floor,
    };
    Some(Floor { min, unit })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn l(amount: f64, currency: &str) -> Listing {
        Listing { price_amount: amount, price_currency: currency.into(), ..Default::default() }
    }

    #[test]
    fn chip_steps() {
        assert_eq!(next(View::All, false, None), View::Chaos);
        assert_eq!(next(View::Divine, false, None), View::All);
        assert_eq!(next(View::Divine, true, None), View::Chaos);
        assert_eq!(next(View::Divine, true, Some("exalted_divine")), View::All);
        assert!(has_choice(None, false) && has_choice(Some("chaos_divine"), false));
        assert!(!has_choice(Some("divine"), false) && !has_choice(Some("exalted_divine"), false));
    }

    #[test]
    fn hunts_for_chaos_only_behind_cheap_divines() {
        assert!(chaos_may_hide(&[l(2.0, "divine")], None, false));
        assert!(!chaos_may_hide(&[l(2.0, "divine"), l(300.0, "chaos")], None, false));
        assert!(!chaos_may_hide(&[l(200.0, "divine")], None, false));
        assert!(!chaos_may_hide(&[l(2.0, "divine")], Some("divine"), false));
        assert!(!chaos_may_hide(&[l(2.0, "divine")], None, true));
    }

    #[test]
    fn pricier() {
        let list = [l(3.0, "divine"), l(120.5, "chaos"), l(90.0, "chaos")];
        assert_eq!(pricier_floor(&list, None, false, None), Some(Floor { min: 120.0, unit: "chaos" }));
        assert_eq!(pricier_floor(&list, None, false, Some(120.0)).unwrap().none_new(), "none new from 121c");
        assert_eq!(pricier_floor(&list, Some("divine"), false, Some(3.0)).unwrap().min, 3.01);
        assert_eq!(pricier_floor(&list, None, true, None), None);
        assert_eq!(pricier_floor(&list, Some("mirror"), false, None), None);
    }
}
