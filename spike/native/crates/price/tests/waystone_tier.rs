//! A waystone's tier box moves the name searched with it, and its mod count can
//! be searched. What a check opens with is in the goldens; this moves the box.
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use woke_core::{Game, GameData, ParsedItem, parse};
use woke_price::filters::waystone::{asks_top_tier, tier_of, top_tier_changed};
use woke_price::saved_search::propose_name;
use woke_price::tables::Tables;
use woke_price::trade::search_body;
use woke_price::*;

const MOD_COUNT: &str = "pseudo.pseudo_number_of_affix_mods";

fn root() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..") }
fn text(name: &str) -> String { std::fs::read_to_string(root().join(format!("testing/fixtures/poe2/{name}.txt"))).unwrap().replace('\r', "") }
/// The 8-mod Tier 15 two mods short and uncorrupted.
fn six() -> String {
    let t = text("RareWaystoneT15Corrupted");
    let from = t.find("{ Suffix Modifier \"of the Prism\"").unwrap();
    let to = from + t[from..].find("--------").unwrap();
    format!("{}{}", &t[..from], &t[to..]).trim_end().trim_end_matches("--------\nCorrupted").to_owned()
}
fn open(data: &GameData, text: &str) -> (ParsedItem, Presets) {
    let item = parse(data, text).unwrap();
    let tables = Tables::load(&root().join("renderer/public/data"), Game::Poe2).unwrap();
    let made = create_presets(data, &tables, &item, &Options::new("Standard")).unwrap();
    (item, made)
}
fn data() -> GameData { GameData::load(&root().join("renderer/public"), Game::Poe2).unwrap() }
fn query(data: &GameData, p: &FilterPreset) -> Value { search_body(data, &p.filters, &p.stats).unwrap()["query"].take() }
fn mod_count(p: &FilterPreset) -> Option<(bool, Option<f64>)> {
    p.stats.iter().find_map(|s| match s {
        FilterOrGroup::Row(r) if r.trade_id[0] == MOD_COUNT => Some((r.disabled, r.roll.as_ref()?.min)),
        _ => None,
    })
}

#[test]
fn the_name_follows_the_tier_box() {
    let data = data();
    let (_, mut made) = open(&data, &text("RareWaystoneT15Corrupted"));
    for p in &mut made.presets {
        assert_eq!(query(&data, p)["type"], "Waystone (Tier 15)");
        for tier in 1..=16 {
            p.filters.map_tier.as_mut().unwrap().value = f64::from(tier);
            let q = query(&data, p);
            assert_eq!(q["type"], format!("Waystone (Tier {tier})"));
            assert_eq!(q["filters"]["map_filters"]["filters"]["map_tier"], json!({ "min": tier, "max": tier }));
        }
        p.filters.map_tier.as_mut().unwrap().disabled = true;
        let q = query(&data, p);
        assert_eq!(q["type"], Value::Null);
        assert_eq!(q["filters"]["type_filters"]["filters"]["category"]["option"], "map.waystone");
        assert_eq!(q["filters"]["map_filters"]["filters"]["map_tier"], Value::Null);
    }
}

#[test]
fn a_magic_waystone_has_the_box_too() {
    let data = data();
    let tier = open(&data, &text("WaystoneMagic10")).1.presets[0].filters.map_tier.unwrap();
    assert_eq!((tier.value, tier.disabled), (2., false));
}

#[test]
fn eight_mods_are_searched_and_fewer_wait() {
    let data = data();
    let opens = |t: &str| {
        let (_, made) = open(&data, t);
        made.presets.into_iter().find(|p| p.id == made.active).unwrap()
    };
    assert_eq!(mod_count(&opens(&text("RareWaystoneT15Corrupted"))), Some((false, Some(8.))));
    assert_eq!(mod_count(&opens(&six())), Some((true, Some(6.))));
    // No mod headers: which lines are one mod isn't said.
    let plain: String = text("RareWaystoneT15Corrupted").lines().filter(|l| !l.starts_with('{')).map(|l| format!("{l}\n")).collect();
    assert_eq!(mod_count(&opens(&plain)), None);
}

#[test]
fn what_no_top_tier_has_goes_off_there() {
    let data = data();
    let set = |p: &mut FilterPreset, tier: f64| {
        p.filters.map_tier.as_mut().unwrap().value = tier;
        assert_eq!(asks_top_tier(&p.filters), tier == 16.);
        top_tier_changed(p, tier == 16.);
    };
    let search = |p: &FilterPreset| p.filters.corrupted.unwrap().search;
    let (_, mut made) = open(&data, &six());
    let p = &mut made.presets[0];
    assert_eq!((search(p), asks_top_tier(&p.filters)), (CorruptedSearch::NotCorrupted, false));
    for (tier, corrupted) in [(16., CorruptedSearch::Any), (15., CorruptedSearch::NotCorrupted)] {
        set(p, tier);
        assert_eq!((search(p), mod_count(p)), (corrupted, Some((true, Some(6.)))));
    }
    let (_, mut made) = open(&data, &text("RareWaystoneT15Corrupted"));
    let p = &mut made.presets[0];
    for tier in [16., 15.] {
        set(p, tier);
        assert_eq!((search(p), mod_count(p)), (CorruptedSearch::Any, Some((tier == 16., Some(8.)))));
    }
}

#[test]
fn what_you_set_yourself_stays() {
    let data = data();
    let (item, mut made) = open(&data, &six());
    let p = &mut made.presets[0];
    let set = |p: &mut FilterPreset, search| p.filters.corrupted.as_mut().unwrap().search = search;
    for (before, at_the_top, after) in [
        (CorruptedSearch::Any, None, CorruptedSearch::Any),
        (CorruptedSearch::NotCorrupted, Some(CorruptedSearch::Corrupted), CorruptedSearch::Corrupted),
    ] {
        set(p, before);
        top_tier_changed(p, true);
        if let Some(search) = at_the_top { set(p, search) }
        top_tier_changed(p, false);
        assert_eq!(p.filters.corrupted.unwrap().search, after);
    }
    let mut tier = p.filters.map_tier.unwrap();
    assert_eq!(propose_name(&item, &p.stats, Some(tier)), "Waystone (Tier 15)");
    tier.value = 16.;
    assert_eq!(propose_name(&item, &p.stats, Some(tier)), "Waystone (Tier 16)");
    tier.disabled = true;
    assert_eq!(propose_name(&item, &p.stats, Some(tier)), "Waystone");
}

#[test]
fn only_a_waystones_name_has_a_tier() {
    assert_eq!(tier_of("Waystone (Tier 9)"), Some(9.));
    for other in ["Map (Tier 16)", "Waystone", "Waystone (Tier )", "Waystone (Tier 2) of Smothering"] { assert_eq!(tier_of(other), None, "{other}") }
}
