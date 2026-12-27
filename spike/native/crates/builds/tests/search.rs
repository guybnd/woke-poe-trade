//! Builds in the Ctrl + Space search against today's (goldens/builds/search.golden.ts).
mod made;
use serde_json::{Value, json};
use std::path::Path;
use std::sync::Arc;
use woke_builds::open::{Open, With};
use woke_builds::feature::{Import, Me};
use woke_builds::passives::Passives;
use woke_builds::search_box::{in_use, saved, yours};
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
#[test]
fn your_character_answers_as_today() {
    let r = made::run("yours", woke_settings::Game::Poe2, &[], json!({}), json!({}));
    let mut s = (*r.until("a list", |s| !s.loading)).clone();
    s.passives = Some(Arc::new(Passives::load(&made::public(), true).unwrap()));
    let all: Vec<_> = golden("loot/build-poe2.json.gz")["xmls"].as_array().unwrap().iter().take(21).map(|x| Arc::new(details(x.as_str().unwrap()))).collect();
    let mut found = 0;
    for c in golden("builds/search-character.json.gz").as_array().unwrap() {
        s.me = Me { name: c["name"].as_str().unwrap().into(), ..Me::default() };
        s.character.looked = c["looked"] == true;
        s.character.import = c["you"].as_u64().map(|y| Arc::new(Import { rel: "My import.xml".into(), name: "My import".into(), mtime: 1., d: all[y as usize].clone() }));
        let rel = c["rel"].as_str();
        s.tool = Arc::new(json!({ "fieldsGame": "poe2", "activeBuild": rel, "loadouts": if c["pick"].is_object() { json!({ rel.unwrap(): c["pick"] }) } else { json!({}) } }));
        s.in_use = rel.map(|rel| Arc::new(Open::new(rel, all[c["x"].as_u64().unwrap() as usize].clone(), &With { poe2: true, ..Default::default() })));
        for a in c["asked"].as_array().unwrap() {
            let ours: Vec<_> = yours(&s, a[0].as_str().unwrap()).into_iter().collect();
            assert_eq!(serde_json::to_value(ours).unwrap(), a[1], "build {} against {} in {} as \"{}\": \"{}\"", c["x"], c["you"], c["rel"], s.me.name, a[0]);
            found += a[1].as_array().unwrap().len();
        }
    }
    assert!(found > 200, "{found}");
}
