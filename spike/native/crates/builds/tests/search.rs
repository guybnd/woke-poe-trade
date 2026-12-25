//! Builds in the Ctrl + Space search against today's (goldens/builds/search.golden.ts).
use serde_json::{Value, json};
use std::path::Path;
use std::sync::Arc;
use woke_builds::open::{Open, With};
use woke_builds::search_box::{in_use, saved};
use woke_pob::Entry;
use woke_pob::in_use::Progress;
use woke_pob::parse::details;

fn golden(name: &str) -> Value { serde_json::from_reader(flate2::read::GzDecoder::new(std::fs::File::open(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../goldens").join(name)).unwrap())).unwrap() }

#[test]
fn saved_builds_are_found_as_today() {
    let all = golden("builds/search-saved.json.gz");
    for c in all.as_array().unwrap() {
        let s = saved(&Entry::of(&c["entry"]).unwrap());
        let mut card = serde_json::to_value(&s.card).unwrap();
        // `SavedItems` gives it.
        card["group"] = "Your saved items".into();
        assert_eq!(json!([s.folder, s.tags, card]), json!([c["folder"], c["tags"], c["card"]]), "{}", c["entry"]);
    }
}
#[test]
fn the_build_in_use_answers_as_today() {
    let xmls = golden("loot/build-poe2.json.gz");
    let mut found = 0;
    for c in golden("builds/search-poe2.json.gz").as_array().unwrap() {
        let d = Arc::new(details(xmls["xmls"][c["x"].as_u64().unwrap() as usize].as_str().unwrap()));
        let pick = |k: &str| c["pick"][k].as_str().map(Into::into);
        let now = Progress { skill_set: pick("skillSet"), item_set: pick("itemSet"), ..Default::default() };
        let o = Open::new(&format!("Bosses/Frost {}.xml", c["x"]), d, &With { poe2: true, now, ..Default::default() });
        for a in c["asked"].as_array().unwrap() {
            let ours = serde_json::to_value(in_use(&o, a[0].as_str().unwrap())).unwrap();
            assert_eq!(ours, a[1], "build {} {} \"{}\"", c["x"], c["pick"], a[0]);
            found += a[1].as_array().unwrap().len();
        }
    }
    assert!(found > 200, "{found}");
}
