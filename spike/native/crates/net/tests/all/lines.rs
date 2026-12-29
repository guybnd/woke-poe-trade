//! What a price line is drawn from: every price the app saved, and poe.ninja's
//! daily ones where it saved none.
use serde_json::{Value, json};
use std::collections::HashMap;
use woke_net::prices::history::{DAY_MS, Point, Trend};
use woke_net::prices::poe2::{PriceDays, Source, overviews};

const HOUR: f64 = DAY_MS / 24.;
/// 13:00 UTC.
const NOW: f64 = 20_000. * DAY_MS + 13. * HOUR;
/// A steady 10 a week ago, 20 since three days.
const WEEK: [Option<f64>; 7] = [Some(0.), Some(0.), Some(0.), Some(100.), Some(100.), Some(100.), Some(100.)];

fn saved(hours: &[f64]) -> Vec<Point> { hours.iter().map(|h| Point { ts: NOW - h * HOUR, chaos: 20. + h }).collect() }
fn hours(t: &Trend) -> Vec<f64> { t.line.iter().map(|p| ((NOW - p.ts) / HOUR).round()).collect() }

#[test]
fn a_day_is_every_saved_price() {
    let day = |hours: &[f64]| Trend::of(&saved(hours), 20., &WEEK, NOW, 1, true).unwrap();
    let t = day(&[30., 24., 20., 19.5, 8., 1.]);
    assert_eq!((hours(&t), t.change.round(), t.own), (vec![24., 20., 20., 8., 1., 0.], -55., true));
    // None is a whole day old: they all count still, and the change says over how long it is.
    let t = day(&[17., 9., 2.]);
    assert_eq!((hours(&t), t.covers / HOUR), (vec![17., 9., 2., 0.], 17.));
    // The app was off till just now: from the day's end nearest to 24 hours ago.
    let t = day(&[1.]);
    assert_eq!((hours(&t), t.covers / HOUR, t.change), (vec![13., 1., 0.], 13., 0.));
}

#[test]
fn a_week_has_the_saved_days_in_detail() {
    let t = Trend::of(&saved(&[60., 50., 40., 2.]), 20., &WEEK, NOW, 6, true).unwrap();
    assert_eq!((hours(&t), t.change, t.days(), t.skips()), (vec![133., 109., 85., 60., 50., 40., 13., 2., 0.], 100., 6, 0));
    // Two days in a row that nobody has a price of.
    let mut gap = WEEK;
    (gap[2], gap[3]) = (None, None);
    assert_eq!(Trend::of(&[], 20., &gap, NOW, 6, true).unwrap().skips(), 2);
    // PoE 1's all zeros: poe.ninja has too few prices.
    assert_eq!(Trend::of(&[], 20., &[Some(0.); 7], NOW, 6, false), None);
}

/// PoE 2: a day the app didn't run on has poe.ninja's price, whichever coin its line is in.
#[test]
fn days_nobody_played_are_poe_ninjas() {
    let line = |id: &str, value: f64, coin: &str, data: Value| json!({ "id": id, "primaryValue": value, "maxVolumeCurrency": coin, "sparkline": { "data": data } });
    let names = ["divine", "exalted", "chaos", "alch"].map(|id| json!({ "id": id, "name": id }));
    // A divine went from 10 to 20 chaos on the last day, and all else stood still in divines.
    let still = json!([1, 1, 1, 1, 1, 1, 1]);
    let currency = json!({ "core": { "primary": "divine", "rates": { "chaos": 20 } }, "items": names, "lines": [
        line("divine", 1., "chaos", json!([0, 0, 0, 0, 0, 0, 100])), line("exalted", 0.1, "divine", still.clone()), line("alch", 0.05, "exalted", still.clone()),
    ] });
    let unique = json!({ "core": { "primary": "divine", "rates": { "chaos": 20 } }, "lines": [{ "name": "U", "baseType": "B", "primaryValue": 2, "sparkLine": { "data": still } }] });
    let source = |kind: &str, exchange| Source { kind: kind.into(), exchange, path: String::new() };
    let answers = [(source("Currency", true), Some(currency)), (source("UniqueJewel", false), Some(unique))];
    let text = overviews("L", &answers, &mut HashMap::new(), &mut PriceDays::default(), None, NOW).unwrap();
    let said: Value = serde_json::from_str(&text).unwrap();
    for (block, row) in [(0, 0), (0, 1), (0, 2), (1, 0)] {
        let r = &said["overviews"][block]["lines"][row];
        assert_eq!(r["graph"], json!([0, 0, 0, 0, 0, 0, 100]), "{r}");
        // Whether a price is new is still told by the days the app saw itself.
        assert_eq!(r["judged"], json!([0, 0, 0, 0, 0, 0, 0]), "{r}");
    }
}
