//! A Viscera's name as the text of a copy, for its price check (PoE 1; as
//! renderer/test/woke/wickerman.test.ts says of today's).
mod common;
use woke_search::answers::viscera_text;

#[test]
fn a_name_is_written_as_a_copy_of_that_version() {
    let app = common::App::new("poe1");
    let w = &app.search.world;
    let of = |name: &str, effect: Option<&str>| viscera_text(w, name, effect).unwrap_or_else(|| panic!("no text for {name}"));
    let leg = of("Greater Skeletal Warrior's Leg", None);
    assert!(leg.starts_with("Item Class: Viscera\nGreater Skeletal Warrior's Leg\n--------\nLower Limb\n"), "{leg}");
    assert!(of("Lesser Scorched Arm", None).contains("10(10-15)% chance to Ignite"));
    // The weaker end isn't always the first.
    assert!(of("Hollowed Skull", None).contains("-20(-30--20) "));
    let uber = of("Greater Eater of Worlds' Head", Some("+#% to Quality of all Skill Gems"));
    assert!(uber.contains("to Quality of all Skill Gems"), "{uber}");
    assert_eq!(viscera_text(w, "Divine Orb", None), None);
    // Each is read as the item it's of.
    for text in [leg, uber] {
        let item = woke_core::parse(&w.data, &text).unwrap();
        assert_eq!(item.info.ref_name, text.lines().nth(1).unwrap().trim_start_matches("Greater "));
    }
}

/// Every "Lesser" and "Greater" name, as today's app writes it (goldens/net/net-viscera-poe1.golden.ts).
#[test]
fn every_version_by_name_is_as_todays() {
    let app = common::App::new("poe1");
    let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../goldens/net/net-viscera-poe1.json.gz");
    let cases: Vec<serde_json::Value> = serde_json::from_reader(flate2::read::GzDecoder::new(std::fs::File::open(file).unwrap())).unwrap();
    let mut seen = 0;
    for want in cases.iter().flat_map(|c| c["alone"].as_array().unwrap()).map(|t| t.as_str().unwrap()) {
        let name = want.lines().nth(1).unwrap();
        if !name.starts_with("Lesser ") && !name.starts_with("Greater ") { continue }
        seen += 1;
        assert_eq!(viscera_text(&app.search.world, name, None).as_deref(), Some(want));
    }
    assert!(seen > 200, "{seen}");
}
