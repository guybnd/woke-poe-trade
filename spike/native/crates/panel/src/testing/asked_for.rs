//! A tool's list, a menu or a paste asks for a check: what is made of it, and what is searched.
use super::*;
use crate::by_name::asked;
use serde_json::{Value, json};
use woke_core::parser::meta::ItemCategory;

/// `[name, kind, a unique's base]` as the page has it.
fn named(name: &str, kind: &str, base: Option<&str>) -> Value {
    json!({ "rawText": "VIRTUAL_ITEM", "info": { "refName": name, "namespace": kind, "unique": base.map(|b| json!({ "base": b })) } })
}

fn by_name(game: Game, unique: (&str, &str), base: (&str, ItemCategory), gem: &str) {
    crate::item_tip::set_data_root(public());
    let data = game_data(game);
    let made = |v: Value| asked(&data, "VIRTUAL_ITEM", &v);
    let u = made(named(unique.0, "UNIQUE", Some(unique.1))).unwrap();
    assert_eq!((u.info.ref_name.as_str(), u.info.unique.as_ref().unwrap().base.as_str()), unique);
    let b = made(named(base.0, "ITEM", None)).unwrap();
    assert_eq!((b.info.ref_name.as_str(), b.category.as_ref(), b.item_level), (base.0, Some(&base.1), Some(86.)));
    assert_eq!(made(named(gem, "GEM", None)).unwrap().gem_level, Some(1.));
    assert!(made(named("No Such Thing", "ITEM", None)).is_err());
    // One with its mods comes with a text, each roll at its lowest.
    let text = u.raw_text.clone();
    let mut v = named(unique.0, "UNIQUE", Some(unique.1));
    v["rollsFromData"] = json!(true);
    let again = asked(&data, &text, &v).unwrap();
    assert!(u.rolls_from_data && again.rolls_from_data && !u.new_mods.is_empty());
    assert_eq!((again.new_mods.len(), again.is_corrupted), (u.new_mods.len(), false));
    // A copy, or what stands for one.
    let own = item(game, if game == Game::Poe2 { "RareItem" } else { "rare-ring" });
    assert_eq!(asked(&data, &own, &Value::Null).unwrap().raw_text, parse(&data, &own).unwrap().raw_text);
}

#[test]
fn by_name_poe1() { by_name(Game::Poe1, ("Headhunter", "Leather Belt"), ("Vaal Regalia", ItemCategory::BodyArmour), "Arc") }

/// From a tool a base is searched at once, and poe.ninja's price doesn't stand in for listings.
fn searches(game: Game, base: &str, coin: &str, cx: &mut TestAppContext) {
    for (name, wanted) in [(base, false), (base, true), (coin, false), (coin, true)] {
        let v = named(name, "ITEM", None);
        let text = format!("Item Class: Stackable Currency\nRarity: Currency\n{name}\n--------\nStack Size: 1/1\n");
        let o = open_made(game, move |data| if name == base { asked(data, "VIRTUAL_ITEM", &v) } else { asked(data, &text, &Value::Null) }.unwrap(), empty(), |p, _| p, cx);
        let itself = o.panel.read_with(o.cx, |p, _| { p.kit.set_player(woke_choices::Choices::read(&json!({}), game == Game::Poe2)); p.searches_itself(wanted) });
        assert_eq!(itself, wanted, "{name}, {wanted}");
    }
}

#[gpui::test]
fn searches_poe1(cx: &mut TestAppContext) { searches(Game::Poe1, "Vaal Regalia", "Divine Orb", cx) }
