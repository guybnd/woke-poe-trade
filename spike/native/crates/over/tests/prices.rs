//! The prices the marks count with, against what today's page counts from the
//! same poe.ninja answer. Some of its prices jump and look fake.
use serde_json::{Value, json};
use std::path::Path;
use woke_net::prices::book::PriceBook;
use woke_over::prices::Prices;

#[test]
fn saved_and_live_are_the_same_as_today() {
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../goldens/over/prices.json");
    let g: Value = serde_json::from_slice(&std::fs::read(file).unwrap()).unwrap();
    let saved = Prices::saved(&json!([g["saved"]]).to_string()).unwrap();
    let live = Prices::live(&PriceBook::read(g["feed"].to_string(), "Testleague", false, 0.).unwrap());
    let (mut held, mut plain) = (0, 0);
    for i in g["saved"]["items"].as_array().unwrap().iter().filter(|i| i["type"] == "Essence") {
        let name = i["name"].as_str().unwrap();
        // countedPrices: a held one at its usual price, or none.
        let counted = if i["held"].is_object() { held += 1; i["held"]["chaos"].as_f64().filter(|c| *c > 0.) } else { plain += 1; i["chaos"].as_f64() };
        assert_eq!((saved.essence(name), live.essence(name)), (counted, counted), "{name}");
    }
    assert!(held > 3 && plain > 60, "{held} held, {plain} plain");
    assert_eq!(saved.vaal(), live.vaal());
    assert_eq!(saved.rates(None, Default::default()), live.rates(None, Default::default()));
}
/// Whichever loaded last counts: a load is saved a moment after it came, or never with no tool on that saves.
#[test]
fn the_newest_prices_count() {
    let is = {
        let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../goldens/over/prices.json");
        let g: Value = serde_json::from_slice(&std::fs::read(file).unwrap()).unwrap();
        PriceBook::read(g["feed"].to_string(), "Testleague", false, 50.).unwrap()
    };
    let saved = |ts: f64| Prices::saved(&json!([{ "ts": ts, "divine": 1, "items": [] }]).to_string());
    let at = |s: Option<Prices>, b: Option<&PriceBook>| Prices::newest(s, b).and_then(|p| p.saved);
    assert_eq!(at(saved(40.), Some(&is)), Some(50.));
    assert!(!Prices::newest(saved(50.), Some(&is)).unwrap().has_essences(), "the same load: the saved one");
    assert_eq!(at(None, Some(&is)), Some(50.));
    let mut stand_in = is.clone();
    stand_in.not_live = true;
    // None loaded yet, or only last league's standing in.
    assert_eq!(at(saved(40.), Some(&PriceBook::default())), Some(40.));
    assert_eq!(at(saved(40.), Some(&stand_in)), Some(40.));
    assert!(Prices::newest(None, Some(&PriceBook::default())).is_none());
}
