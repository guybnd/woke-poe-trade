//! Searches players said were wrong.
use crate::world::*;
use serde_json::Value;
use woke_core::parse;
use woke_price::*;

fn opened(text: &str) -> (FilterPreset, Value) {
    let item = parse(&TWO.data, text).unwrap();
    let made = create_presets(&TWO.data, &TWO.tables, &item, &Options::new("Standard")).unwrap();
    let preset = made.presets.into_iter().find(|p| p.id == made.active).unwrap();
    let query = asked(&preset);
    (preset, query)
}
fn asked(p: &FilterPreset) -> Value { woke_price::trade::search_body(&TWO.data, &p.filters, &p.stats).unwrap()["query"].take() }

/// The site refuses a big search from a player who isn't signed in: a belt's extra copies are asked for with no filter to spare.
#[test]
fn a_mageblood_asks_for_its_copies_once() {
    let belt = |names: [&str; 4]| {
        let mut text = text("poe2/UniqueMagebloodDuplicates.txt");
        for (was, now) in ["Legacy of Topaz(", "Legacy of Topaz(", "Legacy of Bismuth(", "Legacy of Bismuth("].iter().zip(names) { text = text.replacen(was, &format!("Legacy_of {now}("), 1) }
        text.replace("Legacy_of", "Legacy of")
    };
    let copies = |q: &Value| -> Vec<(String, f64)> {
        let g = q["stats"].as_array().unwrap().iter().find(|g| g["type"] == "count").expect("copies");
        g["filters"].as_array().unwrap().iter().map(|f| (f["id"].as_str().unwrap().rsplit('|').next().unwrap().into(), f["value"]["min"].as_f64().unwrap_or(0.))).collect()
    };
    let is = |l: &[(&str, f64)]| l.iter().map(|(a, b)| (a.to_string(), *b)).collect::<Vec<_>>();
    let (mut p, q) = opened(&belt(["Gold", "Diamond", "Silver", "Gold"]));
    assert_eq!(copies(&q), is(&[("4", 2.), ("5", 2.), ("11", 2.)]));
    // An older kept search can still say copies of any legacy, which the site refuses.
    p.filters.mageblood.as_mut().unwrap().copies_of_picks = false;
    assert_eq!(copies(&asked(&p)), copies(&q));
    assert_eq!(copies(&opened(&belt(["Gold", "Silver", "Gold", "Silver"])).1), is(&[("5", 2.), ("5", 3.), ("11", 2.), ("11", 3.)]));
    assert_eq!(copies(&opened(&belt(["Gold", "Gold", "Gold", "Gold"])).1), is(&[("5", 2.), ("5", 3.), ("5", 4.)]));
}

/// A click on a line of the belt asks for that legacy or not, and never for more than its 4 lines.
#[test]
fn a_magebloods_lines_never_ask_for_more_than_fits() {
    let mut p = opened(&text("poe2/UniqueMagebloodDuplicates.txt")).0;
    let f = p.filters.mageblood.as_mut().unwrap();
    let now = |f: &MagebloodFilter| (f.lit().to_vec(), f.duplicates(), f.is_full());
    assert_eq!(now(f), (vec![3, 14], 2, true));
    // Without its Bismuths the belt has one duplicate, and is still found.
    f.toggle(3);
    assert_eq!(now(f), (vec![14], 1, false));
    f.toggle(3);
    assert_eq!(now(f), (vec![3, 14], 2, true));
    f.toggle(5);
    assert_eq!(now(f), (vec![3, 5, 14], 1, true));
    f.set_duplicates(2);
    assert_eq!(f.duplicates(), 1, "no room for 2");
    f.toggle(5);
    assert_eq!(now(f), (vec![3, 14], 2, true));
    f.toggle(3);
    f.toggle(14);
    assert_eq!(now(f), (vec![], 0, false));
    f.toggle(14);
    assert_eq!(now(f), (vec![14], 1, false), "the last one comes back as it was");
    // All turned off at once: only the one clicked comes back.
    f.disabled = true;
    f.toggle(5);
    assert_eq!(now(f), (vec![5], 0, false));
    assert_eq!(f.shown(), [14, 3, 5], "its own lines stay");
    let mut kept = serde_json::to_value(&*f).unwrap();
    kept.as_object_mut().unwrap().remove("own");
    assert!(serde_json::from_value::<MagebloodFilter>(kept).is_ok(), "a search kept by an older version still opens");
}

/// The trade site doesn't count a socket whose rune can't be replaced, so neither does the search.
#[test]
fn a_socket_with_a_bound_rune_is_not_asked_for() {
    let dagger = |sockets: &str, runes: &str| {
        let text = text("poe2/FracturedCraftedDagger.txt");
        let mut parts: Vec<String> = text.split("--------\n").filter(|p| !p.contains("(rune)") && !p.starts_with("Sockets")).map(String::from).collect();
        let at = parts.iter().position(|p| p.starts_with("Item Level")).unwrap();
        parts.insert(at + 1, runes.lines().map(|l| format!("{l} (rune)\n")).collect());
        parts.insert(at, format!("Sockets: {sockets}\n"));
        parts.retain(|p| !p.is_empty());
        parts.join("--------\n")
    };
    let min = |text: &str| {
        let (p, q) = opened(text);
        let row = p.stats.iter().map(|s| s.head()).find(|r| r.trade_id.first().is_some_and(|t| t == "item.rune_sockets"));
        (row.map_or(0., |r| r.roll.as_ref().unwrap().min.unwrap()), q["filters"]["equipment_filters"]["filters"]["rune_sockets"]["min"].as_f64())
    };
    const ASTRID: &str = "Can have 1 additional Crafted Modifier";
    const IRON: &str = "18% increased Physical Damage";
    assert_eq!(min(&dagger("S S", IRON)), (2., Some(2.)), "a rune that can be replaced");
    assert_eq!(min(&dagger("S S", &format!("{IRON}\n{ASTRID}"))), (1., Some(1.)));
    assert_eq!(min(&dagger("S S", &format!("Forged by the Passion of Aldur\n{IRON}"))), (1., Some(1.)));
    assert_eq!(min(&dagger("S S", &format!("Forged by the Passion of Aldur\n{ASTRID}"))), (0., None), "none left to ask for");
    assert_eq!(min(&dagger("S", ASTRID)), (0., None));
    // Two lines of one rune are one socket, also where the data has that rune twice.
    let helmet2 = text("poe2/CorruptedHelmetVaalAdvanced.txt").replace("Sockets: S", "Sockets: S S")
        .replace("+4 to Maximum Rage (rune)", "Every Rage also grants 1% increased Armour (rune)\nGain 5 Rage on Melee Hit (rune)");
    assert_eq!(min(&helmet2), (1., Some(1.)));
    let helmet = text("poe2/CorruptedHelmetVaalAdvanced.txt").replace("Sockets: S", "Sockets: S S")
        .replace("+4 to Maximum Rage (rune)", "Corrupting will always result in change (rune)\n1% increased Spirit for each Corrupted Item Equipped (rune)");
    assert_eq!(min(&helmet), (1., Some(1.)));
    // A shield's rune gives this line too, a body armour's only one that stays. And a rune whose one line is two on the item.
    let on = |class: &str, base: &str, runes: &str| format!("Item Class: {class}\nRarity: Normal\n{base}\n--------\nSockets: S S S\n--------\nItem Level: 80\n--------\n{runes}\n");
    assert_eq!(min(&on("Body Armours", "Rusted Cuirass", "50% of Armour also applies to Elemental Damage (rune)")), (2., Some(2.)));
    let hit = "On Hitting an enemy, gains maximum added Lightning damage equal to (rune)\nthe enemy's Power for 20 seconds, up to a total of 120 (rune)";
    assert_eq!(min(&on("One Hand Maces", "Wooden Club", hit)), (2., Some(2.)));
}

/// PoE 1: a map's kinds, left out one by one, made its search too big for a player who isn't signed in.
#[test]
fn a_map_leaves_out_other_kinds_at_once() {
    let query = |file: &str| Open::of(&ONE, file).query();
    let none = |q: &Value| q["stats"].as_array().unwrap().iter().find(|g| g["type"] == "not").map(|g| g["filters"].clone()).unwrap();
    let at_least = |n: u32| serde_json::json!([{ "id": "pseudo.pseudo_number_of_implicit_mods", "value": { "min": n } }]);
    for (file, others) in [("items/map-rare-t16.txt", 1), ("items/map-citadel.txt", 2)] {
        let q = query(file);
        assert_eq!(none(&q), at_least(others), "{file}");
        assert!(q["filters"]["map_filters"]["filters"]["map_blighted"].is_null(), "{file}");
    }
    // The site counts an Elder map's two lines, the Elder and its guardian, as one implicit.
    assert_eq!(none(&query("items/map-originator-elder.txt")), at_least(3));
    // The site knows the Elder by an id of its own: as an option's value it finds nothing.
    assert_eq!(query("items/map-originator-elder.txt")["stats"][0]["filters"][0], serde_json::json!({ "id": "implicit.stat_1792283443|2" }));
    assert!(query("items/map-originator-elder.txt")["filters"]["type_filters"].is_null(), "that it isn't unique goes without saying");
    let elder = text("items/map-originator-elder.txt").replace("{ Implicit Modifier }\nArea is Influenced by the Originator's Memories\n", "").replace("{ Implicit Modifier }\nArea is Influenced by the Originator's Memories (implicit)\n", "");
    let opened = |text: &str| {
        let item = parse(&ONE.data, text).unwrap();
        let made = create_presets(&ONE.data, &ONE.tables, &item, &Options::new("Standard")).unwrap();
        let p = made.presets.into_iter().find(|p| p.id == made.active).unwrap();
        woke_price::trade::search_body(&ONE.data, &p.filters, &p.stats).unwrap()["query"].take()
    };
    assert_eq!(none(&opened(&elder)), at_least(2));
    // An implicit we can't read is one more than we know of.
    let new = elder.replacen("{ Implicit Modifier }\n", "{ Implicit Modifier }\nSomething the next patch brings\n{ Implicit Modifier }\n", 1);
    assert!(none(&opened(&new)).as_array().unwrap().len() > 1);
    let mut o = Open::of(&ONE, "items/map-rare-t16.txt");
    for s in &mut o.preset.stats {
        if let FilterOrGroup::Row(r) = s && let Some(k) = r.map_kind.as_mut().filter(|k| k.family == "elder") { k.pick = "has:2".into() }
    }
    assert_eq!(none(&o.query()), at_least(2));
    // An implicit the player adds isn't left out with them.
    let mut o = Open::of(&ONE, "items/map-rare-t16.txt");
    let ix = add::Index::new(&ONE.data, false);
    let gear = add::Gear::new(&ONE.data, &o.item, None, None);
    let hit = ix.search("vaal skills do not apply soul gain", Some(AddedModKind::Implicit), &gear, &[]).into_iter().next().expect("the implicit");
    ix.add(&ONE.data, &o.item, &gear, &hit, &mut o.preset.filters, 0);
    assert_eq!(none(&o.query()).as_array().unwrap().len(), 7);
    // One picked as any: the others are left out by name again, blighted ones too.
    let mut o = Open::of(&ONE, "items/map-rare-t16.txt");
    for s in &mut o.preset.stats {
        if let FilterOrGroup::Row(r) = s && let Some(k) = r.map_kind.as_mut().filter(|k| k.family == "elder") { k.pick = "off".into() }
    }
    let q = o.query();
    assert_eq!(none(&q).as_array().unwrap().len(), 5);
    assert_eq!(q["filters"]["map_filters"]["filters"]["map_blighted"]["option"], "false");
}

/// What every copy of a unique has says nothing of this one: its base's implicit and skill start off, before it is identified and after.
#[test]
fn a_unique_starts_without_what_every_copy_has() {
    let starts = |w: &'static World, text: &str, name: &str| {
        let item = parse(&w.data, text).unwrap();
        let item = if item.is_unidentified { woke_core::make_identified_unique(&w.data, w.data.items_by_ref(woke_core::Namespace::Unique, name).unwrap()[0].clone(), &item) } else { item };
        let made = create_presets(&w.data, &w.tables, &item, &Options::new("Standard")).unwrap();
        let preset = made.presets.into_iter().find(|p| p.id == made.active).unwrap();
        let rows: Vec<&StatFilter> = preset.stats.iter().map(|s| s.head()).filter(|r| r.hidden.is_none()).collect();
        (rows.iter().filter(|r| r.fold == Some(Fold::Skill) || r.is_kind(woke_core::parser::modifiers::ModifierType::Implicit)).count(), rows.iter().filter(|r| !r.disabled).map(|r| r.stat_ref.clone()).collect::<Vec<_>>())
    };
    let (spear, belt, belt2) = (text("poe2/UnidentifiedGrandSpear.txt"), text("items/unique-mageblood-unid.txt"), text("poe2/UnidentifiedUnique.txt"));
    // There to select, and off.
    assert_eq!(starts(&TWO, &spear, "The Ordained"), (2, vec![]));
    assert_eq!(starts(&TWO, &belt2, "Mageblood"), (1, vec![]));
    assert_eq!(starts(&ONE, &belt, "Mageblood"), (1, vec![]));
    let own = |w: &'static World, text: String, name: &str| starts(w, &text, name).1;
    // Identified, its skill of level 19 is off too.
    assert_eq!(own(&TWO, spear.replace("Grand Spear\n", "The Ordained\nGrand Spear\n").replace("Unidentified\n", "{ Unique Modifier }\n50% increased Elemental Damage\n"), "The Ordained"), Vec::<String>::new());
    // What a Vaal Orb put there stays on, beside what the base has.
    let vaal = own(&TWO, spear.replace("{ Implicit", "{ Corruption Enhancement }\n15% increased Attack Speed\n--------\n{ Implicit") + "--------\nCorrupted\n", "The Ordained");
    assert_eq!(vaal, ["#% increased Attack Speed"]);
    assert_eq!(own(&ONE, belt.replace("{ Implicit Modifier \u{2014} Attribute }\n+33(25-35) to Strength", "{ Corruption Implicit Modifier }\n6(6-8)% increased maximum Life") + "--------\nCorrupted\n", "Mageblood"), ["#% increased maximum Life"]);
    // More charm slots than it has to have, and a skill only some copies have.
    let slots = |n: u32| belt2.replace("20% of Flask Recovery applied Instantly", &format!("Has {n}(1-3) Charm Slots"));
    assert_eq!(own(&TWO, slots(3), "Mageblood"), ["Has # Charm Slot"]);
    assert_eq!(own(&TWO, slots(1), "Mageblood"), Vec::<String>::new());
    assert_eq!(own(&TWO, text("poe2/UniqueVariantSceptre.txt"), ""), ["Grants Skill: Purity of Lightning"]);
    // A tablet's uses left are its price.
    for (name, rest) in [("The Grand Project\nIrradiated Tablet", "{ Unique Modifier }\n25% increased Quantity of Items found in Map"), ("Irradiated Tablet", "Unidentified")] {
        let tablet = format!("Item Class: Tablet\nRarity: Unique\n{name}\n--------\nItem Level: 80\n--------\n{{ Implicit Modifier }}\nAdds Irradiated to a Map\n1 use remaining\n--------\n{rest}\n");
        let item = parse(&TWO.data, &tablet).unwrap();
        let made = create_presets(&TWO.data, &TWO.tables, &item, &Options::new("Standard")).unwrap();
        let uses = made.presets[0].stats.iter().map(|s| s.head()).find(|r| look::order::is_uses_box(r)).expect(name);
        assert!(!uses.disabled, "{name}");
    }
    let ring = "Item Class: Rings\nRarity: Unique\nTwo-Stone Ring\n--------\nItem Level: 80\n--------\n{ Implicit Modifier \u{2014} Elemental, Fire, Cold, Resistance }\n+14(12-16)% to Fire and Cold Resistances\n--------\nUnidentified\n";
    assert_eq!(own(&ONE, ring.into(), "Precursor's Emblem"), ["+#% to Fire and Cold Resistances"]);
}
