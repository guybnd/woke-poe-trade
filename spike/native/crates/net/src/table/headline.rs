//! The one price the listings and poeprices.info give a rare together
//! (TypeScript's buildBlend and headlinePrice). poe.ninja has none for a rare.
use super::insight::{Confidence, Insight, SignalKind};
use crate::prices::poeprices::RarePrice;

const POEPRICES_WEIGHT: f64 = 0.6;
/// Listings enough to say nobody pays less than the cheapest.
const BACKED: usize = 3;

/// In chaos. `divine`: its price, for an answer given in divines.
pub fn rare(found: Option<&Insight>, guess: Option<&RarePrice>, divine: Option<f64>) -> Option<f64> {
    let range = found.and_then(|f| f.range);
    if let (Some(f), Some(r)) = (found, range) {
        if f.confidence == Confidence::High { return Some(r.fair) }
        if f.buyout.is_some() { return f.buyout }
    }
    let mut points: Vec<(f64, f64)> = Vec::new();
    if let (Some(f), Some(r)) = (found, range) {
        points.push((r.fair, match f.confidence { Confidence::High => 3., Confidence::Medium => 1.5, Confidence::Low => 0.5, Confidence::None => 0. }));
    }
    if let (Some(p), Some(divine)) = (guess, divine.filter(|d| *d > 0.)) && p.max > 0. {
        let rate = if p.currency == "div" { divine } else { 1. };
        let (lo, hi) = (p.min.min(p.max) * rate, p.min.max(p.max) * rate);
        points.push((if lo > 0. { (lo * hi).sqrt() } else { hi / 2. }, POEPRICES_WEIGHT * p.confidence.clamp(0., 100.) / 100.));
    }
    points.retain(|(mid, weight)| *mid > 0. && *weight > 0.);
    let blend = match points[..] {
        [] => return range.map(|r| r.fair),
        [(mid, _)] => mid,
        _ => (points.iter().map(|(mid, w)| w * mid.ln()).sum::<f64>() / points.iter().map(|p| p.1).sum::<f64>()).exp(),
    };
    let Some(f) = found else { return Some(blend) };
    if let Some(top) = f.ceiling.filter(|c| blend > *c) { return Some(top) }
    let backed = f.kept.len() >= BACKED && !f.signals.iter().any(|s| s.kind == SignalKind::Old);
    let floor = f.floor.or(range.map(|r| r.low)).filter(|_| backed);
    Some(floor.map_or(blend, |low| blend.max(low)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::table::insight::{FixRisk, Kept, Range, Signal};

    fn found(confidence: Confidence, buyout: Option<f64>) -> Insight {
        Insight {
            kept: vec![], dropped: Default::default(), prices: Default::default(), ceiling: None, range: Some(Range { low: 80., fair: 100., high: 130. }),
            floor: None, buyout, suggest: None, confidence, risk: FixRisk::None, signals: vec![],
        }
    }
    fn guess(min: f64, max: f64, currency: &'static str) -> RarePrice {
        RarePrice { min, max, confidence: 100., currency, explanation: vec![] }
    }

    #[test]
    fn many_listings_speak_alone() {
        let g = guess(400., 400., "chaos");
        assert_eq!(rare(Some(&found(Confidence::High, Some(90.))), Some(&g), Some(200.)), Some(100.));
        assert_eq!(rare(Some(&found(Confidence::Low, Some(90.))), Some(&g), Some(200.)), Some(90.));
    }

    #[test]
    fn poeprices_alone() {
        assert_eq!(rare(None, Some(&guess(1., 4., "div")), Some(200.)), Some(400.));
        assert_eq!(rare(None, Some(&guess(0., 40., "chaos")), Some(200.)), Some(20.));
        assert_eq!(rare(None, Some(&guess(1., 4., "div")), None), None);
        assert_eq!(rare(None, None, Some(200.)), None);
    }

    #[test]
    fn few_listings_blend_within_what_is_for_sale() {
        let g = guess(400., 400., "chaos");
        let mut f = found(Confidence::Low, None);
        let both = rare(Some(&f), Some(&g), Some(200.)).unwrap();
        assert!((both - (0.6 * 4f64.ln() / 1.1).exp() * 100.).abs() < 1e-9);
        f.ceiling = Some(150.);
        assert_eq!(rare(Some(&f), Some(&g), Some(200.)), Some(150.));
        let g = guess(2., 2., "chaos");
        assert!(rare(Some(&f), Some(&g), Some(200.)).unwrap() < 80.);
        f.kept = (0..3).map(|i| Kept { id: i.to_string(), chaos: 80., weight: 1., instant: false }).collect();
        assert_eq!(rare(Some(&f), Some(&g), Some(200.)), Some(80.));
        f.signals = vec![Signal { kind: SignalKind::Old, text: String::new() }];
        assert!(rare(Some(&f), Some(&g), Some(200.)).unwrap() < 80.);
    }
}
