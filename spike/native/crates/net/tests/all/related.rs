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
        let l = Ask { data: &data, item: &item, book: &book, rates: book.rates(PriceUnit::default()), tips: &tips, no_full_stack: false, bases, has_vaults: true }.list();
        l.sections.into_iter().find(|s| s.key == "chance").expect("its uniques")
    };
    let names = |bases: &[&'static str]| { let mut n: Vec<String> = list(bases).rows.iter().map(|r| r.info.name.clone()).collect(); n.sort(); n };
    let own = list(&[]);
    assert_eq!(own.title, "Uniques on Expedition Tablet");
    assert!(own.rows.iter().all(|r| !r.lines.is_empty() && r.clickable));
    assert_ne!(names(&["Breach Tablet"]), names(&[]));
    assert!(names(&["Breach Tablet", "Expedition Tablet"]).len() > own.rows.len());
}
