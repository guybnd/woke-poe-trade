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
