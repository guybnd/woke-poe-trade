//! What a build's weapons do against today's (goldens/builds/weapon.golden.ts).
use serde_json::{Value, json};
use std::path::Path;
use woke_core::weapon::Weapons;

fn root() -> std::path::PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..") }

#[test]
fn poe1_as_today() {
    let all: Value = serde_json::from_reader(flate2::read::GzDecoder::new(std::fs::File::open(root().join("spike/native/goldens/builds/weapon-poe1.json.gz")).unwrap())).unwrap();
    let weapons = Weapons::load(&root().join("renderer/public"), false).unwrap();
    // 12 and 12.0 are one number.
    fn plain(v: Value) -> Value { match v { Value::Array(a) => a.into_iter().map(plain).collect(), Value::Number(n) => json!(n.as_f64()), v => v } }
    for c in all.as_array().unwrap() {
        let mods = c["mods"].as_array().unwrap().iter().filter_map(Value::as_str);
        let is = weapons.stats(c["name"].as_str().unwrap(), c["base"].as_str().unwrap(), mods, c["quality"].as_f64().unwrap() as i32);
        let ours = is.map(|w| json!([w.damage, w.crit, w.aps, w.pdps, w.edps, w.cdps, w.dps, w.changed[0], w.changed[1], w.changed[2]]));
        assert_eq!(plain(ours.unwrap_or_default()), plain(c["is"].clone()), "{c}");
    }
}
#[test]
fn poe2_by_its_own_numbers() {
    let w = Weapons::load(&root().join("renderer/public"), true).unwrap();
    // 35-59 and 14-32 chaos of its own, 1.2 a second.
    let s = w.stats("Doom Bite", "Adherent Bow", ["100% increased Physical Damage", "Adds 1 to 3 Chaos Damage"].into_iter(), 20).unwrap();
    assert_eq!((s.damage[0], s.damage[4], s.aps, s.crit), (Some((84., 142.)), Some((15., 35.)), 1.2, 5.));
    assert_eq!((s.pdps, s.cdps, s.dps), (135.6, 30., 165.6));
    // PoE 1 has one of that name with other numbers.
    assert_ne!(w.stats("", "Crude Bow", [].into_iter(), 0), Weapons::load(&root().join("renderer/public"), false).unwrap().stats("", "Crude Bow", [].into_iter(), 0));
    assert!(w.stats("Hale Iron Ring of the Fox", "", [].into_iter(), 0).is_none());
}
