//! A Viscera's name as the text of a copy, for its price check (PoE 1; as
//! renderer/test/woke/wickerman.test.ts says of today's).
use crate::common;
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

