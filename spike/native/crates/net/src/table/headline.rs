//! The one price a rare's listings give (TypeScript's headlinePrice). poe.ninja
//! has none for a rare.
use super::insight::{Confidence, Insight, SignalKind};

/// Listings enough to say nobody pays less than the cheapest.
const BACKED: usize = 3;

/// In chaos.
pub fn rare(found: &Insight) -> Option<f64> {
    let range = found.range?;
    match (found.confidence, found.buyout) {
        (Confidence::High | Confidence::None, None) | (Confidence::High, _) => return Some(range.fair),
        // Few listings: a price anyone can buy at right now.
        (_, Some(buyout)) => return Some(buyout),
        _ => {}
    }
    if let Some(top) = found.ceiling.filter(|c| range.fair > *c) { return Some(top) }
    let backed = found.kept.len() >= BACKED && !found.signals.iter().any(|s| s.kind == SignalKind::Old);
    let floor = found.floor.unwrap_or(range.low);
    Some(if backed { range.fair.max(floor) } else { range.fair })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::table::insight::{FixRisk, Range};

    #[test]
    fn listings_give_one_price() {
        let of = |confidence, buyout, ceiling| rare(&Insight {
            kept: vec![], dropped: Default::default(), prices: Default::default(), ceiling, range: Some(Range { low: 80., fair: 100., high: 130. }),
            floor: None, buyout, suggest: None, confidence, risk: FixRisk::None, signals: vec![],
        });
        assert_eq!(of(Confidence::High, Some(90.), None), Some(100.));
        assert_eq!(of(Confidence::Low, Some(90.), None), Some(90.));
        assert_eq!(of(Confidence::Low, None, None), Some(100.));
        assert_eq!(of(Confidence::Low, None, Some(95.)), Some(95.));
    }
}
