//! The list beside the window.
use std::path::Path;
use woke_core::{Game, GameData, parse};
use woke_net::prices::book::PriceBook;
use woke_net::prices::units::PriceUnit;
use woke_net::related::{Ask, Tips};

/// A tablet's list follows the type searched, and each unique says what it does.
#[test]
fn a_tablets_uniques_follow_the_type() {
    let public = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../renderer/public");
    let data = GameData::load(&public, Game::Poe2).unwrap();
    let tips = Tips::load(&public, &data);
    let text = std::fs::read_to_string(public.join("../../testing/fixtures/poe2/TabletRareRemnant.txt")).unwrap();
    let (item, mut book) = (parse(&data, &text).unwrap(), PriceBook::default());
    book.updated_at = Some(1.);
    let list = |bases: &[&'static str]| {
        let l = Ask { data: &data, item: &item, book: &book, rates: book.rates(PriceUnit::default()), tips: &tips, no_full_stack: false, bases, has_vaults: true, unid: &|_| Default::default() }.list();
        l.sections.into_iter().find(|s| s.key == "chance").expect("its uniques")
    };
    let names = |bases: &[&'static str]| { let mut n: Vec<String> = list(bases).rows.iter().map(|r| r.info.name.clone()).collect(); n.sort(); n };
    let own = list(&[]);
    assert_eq!(own.title, "Uniques on Expedition Tablet");
    assert!(own.rows.iter().all(|r| !r.lines.is_empty() && r.clickable));
    assert_ne!(names(&["Breach Tablet"]), names(&[]));
    assert!(names(&["Breach Tablet", "Expedition Tablet"]).len() > own.rows.len());
}

/// poe.ninja has one price for Voices and none for Split Personality: trade is asked for each version, by its own line.
#[test]
fn a_version_is_searched_by_its_own_line() {
    use woke_net::prices::{unid::version_query, variable::versions};
    let public = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../renderer/public");
    let data = GameData::load(&public, Game::Poe2).unwrap();
    let asked = |name: &str| -> Vec<serde_json::Value> { versions(name, true).iter().map(|v| version_query(&data, &v.1).unwrap()["query"].clone()).collect() };
    let voices = asked("Voices");
    assert_eq!(voices.iter().map(|q| q["stats"][0]["filters"][0]["value"]["min"].as_u64().unwrap()).collect::<Vec<_>>(), [2, 3, 4]);
    let three = serde_json::json!([{ "type": "and", "filters": [{ "id": "explicit.stat_3929993388", "value": { "min": 3, "max": 3 } }] }]);
    assert_eq!((&voices[1]["name"], &voices[1]["type"], &voices[1]["stats"]), (&"Voices".into(), &"Sapphire".into(), &three));
    // Every class the data has a line for, each by another id.
    let starts = data.stats("starting point", &[]).filter(|s| s.ref_.starts_with("Can Allocate Passive Skills from the ")).count();
    let split: std::collections::HashSet<String> = asked("Split Personality").iter().map(|q| q["stats"][0]["filters"][0]["id"].to_string()).collect();
    assert_eq!((split.len(), versions("Split Personality", true).len()), (starts, starts));
    // A click on its price opens that search, not the unique's.
    let opts = woke_net::client::ClientOptions { poe2: true, ..Default::default() };
    let page = |key: &str| woke_net::prices::unid::search_url(&opts, &data, "Standard", key).unwrap();
    assert!(page("Voices, 3 sockets").contains("/trade2/search/poe2/Standard") && page("Voices, 3 sockets").contains("stat_3929993388") && page("Voices").contains("identified"));
    assert!(versions("Voices", false).is_empty() && version_query(&data, "Voices").is_none());
}
