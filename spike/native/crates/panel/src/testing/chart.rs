//! poe.ninja's chart, with the last days from the app's saved prices.
use super::*;
use serde_json::{Value, json};
use std::sync::Mutex;
use woke_net::prices::history::ChartRange;

const HOUR: f64 = 3_600_000.;

fn the_day_comes_when_the_chart_opens(game: Game, name: &str, kind: &str, cx: &mut TestAppContext) {
    let asked = Arc::new(Mutex::new(Vec::<Value>::new()));
    let seen = asked.clone();
    let mut o = open(game, &item(game, name), empty(), move |p, _| p.with_saved(Arc::new(move |q| {
        let start = 1_797_854_400_000. - 25. * HOUR;
        let times: Vec<f64> = (0..13).map(|i| start + 1.5 * HOUR + i as f64 * 1.9 * HOUR).collect();
        let mut prices: Vec<Value> = (0..13).map(|i| json!(10 + i)).collect();
        prices[4] = Value::Null;
        // Its row has a variant where poe.ninja names one: every key it could be.
        let of = q["names"][0].as_str().unwrap().to_owned();
        let rows: serde_json::Map<String, Value> = ["", "Organic Ring", "Utility Belt"].iter().map(|v| (format!("{of}\0{v}"), json!(prices))).collect();
        seen.lock().unwrap().push(q);
        Some(json!({ "times": times, "rows": rows }))
    })), cx);
    let day = |p: &Panel, cx: &gpui::App| p.chart_view(cx).unwrap().series(ChartRange::Day).len();
    o.cx.run_until_parked();
    assert!(asked.lock().unwrap().is_empty(), "nothing is read before the chart is asked for");
    o.step("chart");
    o.until("the saved prices", move |p, cx| day(p, cx) == 13);
    let asked = asked.lock().unwrap();
    assert_eq!((asked.len(), &asked[0]["league"], &asked[0]["type"], &asked[0]["span"], &asked[0]["every"]), (1, &json!("Standard"), &json!(kind), &json!(7. * 24. * HOUR), &json!(true)));
    assert_eq!(o.panel.read_with(o.cx, |p, cx| p.chart_view(cx).unwrap().ranges()[0]), ChartRange::Day);
}

#[gpui::test]
fn the_day_comes_when_the_chart_opens_poe1(cx: &mut TestAppContext) { the_day_comes_when_the_chart_opens(Game::Poe1, "unique-will-of-uul-netol", "UniqueAccessory", cx) }
