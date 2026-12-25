//! Market's card in the Ctrl + Space search against today's (goldens/market/search.golden.ts).
mod common;
use common::*;
use serde_json::{Value, json};
use std::path::Path;
use std::sync::Arc;
use woke_core::data::{Game, GameData};
use woke_market::{KIND, offers};
use woke_net::prices::book::{PriceBook, Query, namespace_for_type};
use woke_search_rows::{Card, Cx, Prices};

fn ask(typed: &str, poe2: bool, prices: &Prices, data: &Arc<GameData>, tool: Option<&Value>) -> Vec<Card> {
    let all = offers::all();
    let tool = |k: &str| tool.filter(|_| k == KIND).cloned();
    let cx = Cx { poe2, league: "L", league_start: None, now: 0., prices, rates: prices.book.rates(Default::default()), data, root: Path::new(""), on: &|_| true, unid: &|_| None, tool: &tool, ran: None };
    assert_eq!((all.len(), all[0].id(), all[0].order(true)), (1, "market", 22));
    all[0].look_up(typed, &cx)
}
#[test]
fn as_today() {
    let data = Arc::new(GameData::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../renderer/public"), Game::Poe2).unwrap());
    let all = lines("search-poe2");
    for w in all[0]["words"].as_array().unwrap() { assert_eq!(w[1], offers::asked(w[0].as_str().unwrap()), "{w}") }
    let (mut movers, mut found, mut left_out) = (0, 0, 0);
    for (n, c) in all.iter().enumerate().skip(1) {
        let prices = Prices::new(Arc::new(PriceBook::read(c["text"].as_str().unwrap().into(), "L", true, 0.).unwrap()));
        let cards = ask("movers", true, &prices, &data, Some(&c["tool"]));
        // What the list lacks was asked of the lookup, which knew nothing there.
        let mut want = c["cards"].clone();
        for w in c["tool"]["poe2"]["watchlist"].as_array().into_iter().flatten().zip(0..) {
            let word = |k: &str| w.0[k].as_str().unwrap();
            if want[0]["sections"][0]["rows"][w.1]["value"] != "No price" { continue }
            let Some(f) = prices.book.find(&Query::new(namespace_for_type(word("type")), word("name"), Some(word("variant")).filter(|v| !v.is_empty()))) else { continue };
            found += 1;
            assert!(f.row.chaos > 0.);
            want[0]["sections"][0]["rows"][w.1]["value"] = json!(cards[0].sections[0].rows[w.1].value);
            assert_ne!(cards[0].sections[0].rows[w.1].value.as_deref(), Some("No price"));
        }
        // Today's card measured moves in chaos when the exalt has no price from yesterday, and called them exalts: left out here.
        let list = &prices.list;
        if list.exalt.is_some() && list.items.iter().find(|i| i.key() == ("Currency", "Exalted Orb", "")).is_none_or(|i| i.d1.is_none()) {
            want[0]["sections"].as_array_mut().unwrap().retain(|s| s["label"] != "Moved most today");
            left_out += 1;
        }
        movers += usize::from(cards[0].sections.iter().any(|s| s.label.as_deref() == Some("Moved most today")));
        same(&format!("case {n}"), serde_json::to_value(&cards).unwrap(), &want);
        // PoE 1's search has no such card, and a tool that's off says nothing.
        assert!(ask("movers", false, &prices, &data, Some(&c["tool"])).is_empty() && ask("movers", true, &prices, &data, None).is_empty());
    }
    assert!(movers > 60 && found > 0 && left_out < 20, "{movers} {found} {left_out}");
}
#[test]
fn before_prices_load() {
    let data = Arc::new(GameData::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../renderer/public"), Game::Poe2).unwrap());
    let none = Prices::new(Arc::new(PriceBook::empty("L", true)));
    let tool = json!({ "poe2": { "watchlist": [{ "type": "Currency", "name": "Divine Orb", "variant": "" }] } });
    let card = &ask("market", true, &none, &data, Some(&tool))[0];
    assert_eq!((&*card.sub, card.sections.len(), card.sections[0].rows[0].value.as_deref()), ("1 watched", 1, Some("No price")));
}
