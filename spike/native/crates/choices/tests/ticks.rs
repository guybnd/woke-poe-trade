//! Against today's tick-prefs.ts (goldens/choices/ticks.golden.ts).
use serde_json::Value;
use std::io::Read;
use woke_choices::Ticks;
use woke_core::parser::modifiers::ModifierType;
use woke_price::filters::{FilterOrGroup, FilterTag, StatFilter};

#[test]
fn as_today() {
    let mut text = String::new();
    let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../../goldens/choices/ticks.ndjson.gz");
    flate2::read::GzDecoder::new(std::fs::File::open(file).unwrap()).read_to_string(&mut text).unwrap();
    let tags = [ModifierType::Pseudo, ModifierType::Explicit, ModifierType::Implicit, ModifierType::Fractured, ModifierType::Crafted, ModifierType::Enchant].map(FilterTag::Type).into_iter().chain([FilterTag::Property]).collect::<Vec<_>>();
    let (mut runs, mut chosen) = (0, 0);
    for line in text.lines() {
        let l: Value = serde_json::from_str(line).unwrap();
        let mut rows: Vec<FilterOrGroup> = l["rows"].as_array().unwrap().iter().map(|r| {
            let tag = *tags.iter().find(|t| r["tag"] == t.as_str()).unwrap();
            let mut row = StatFilter::new(vec![], r["statRef"].as_str().unwrap(), "", tag);
            (row.disabled, row.not, row.in_total, row.map_extra) = (r["disabled"] == true, r["not"] == true, r["inTotal"] == true, r["mapExtra"] == true);
            row.hidden = r["hidden"].is_string().then_some("hidden");
            FilterOrGroup::Row(row)
        }).collect();
        let mut settings = l["config"].clone();
        let mut ticks = Ticks::read(&settings);
        for (row, want) in rows.iter().zip(l["prefs"].as_array().unwrap()) {
            let want = want.as_str().map(|w| w == "on");
            chosen += usize::from(want.is_some());
            assert_eq!(ticks.get(row.head()), want, "{line}");
        }
        ticks.apply(&mut rows);
        assert_eq!(rows.iter().map(|r| r.head().disabled).collect::<Vec<_>>(), l["after"].as_array().unwrap().iter().map(|d| *d == true).collect::<Vec<_>>(), "{line}");
        ticks.set(&mut settings, rows[l["set"]["row"].as_u64().unwrap() as usize].head(), l["set"]["choice"].as_str().map(|c| c == "on"));
        let kept = settings["widgets"].as_array().unwrap().iter().find(|w| w["wmType"] == "price-check").unwrap();
        assert_eq!(kept["wokeTickPrefs"], l["saved"], "{line}");
        assert_eq!(Ticks::read(&settings), ticks);
        runs += 1;
    }
    let distinct = text.lines().collect::<std::collections::HashSet<_>>().len();
    println!("ticks: {runs} settings, {distinct} distinct");
    assert!(distinct > 780);
    assert!(runs == 800 && chosen > 1000, "{runs} {chosen}");
}
