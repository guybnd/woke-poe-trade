//! A unique bought for one mod opens with that mod ticked at its own roll, however low.
use crate::world::*;
use woke_core::parse;
use woke_price::*;

fn opens_ticked(w: &World, name: &str, base: &str, line: &str, roll: f64) {
    let text = format!("Item Class: Unique\nRarity: Unique\n{name}\n{base}\n--------\nItem Level: 80\n--------\n{{ Unique Modifier }}\n{line}");
    let item = parse(&w.data, &text).unwrap_or_else(|e| panic!("{name}: {}", e.as_str()));
    let made = create_presets(&w.data, &w.tables, &item, &Options::new("Standard")).unwrap();
    let p = made.presets.iter().find(|p| p.id == made.active).unwrap();
    let on: Vec<_> = p.stats.iter().map(FilterOrGroup::head).filter(|r| !r.disabled && r.hidden.is_none()).collect();
    assert_eq!(on.len(), 1, "{name}: {:?}", on.iter().map(|r| &r.stat_ref).collect::<Vec<_>>());
    let r = on[0].roll.as_ref().unwrap();
    assert_eq!(r.value, roll, "{name}");
    assert!(r.min.is_some_and(|m| m <= roll) && r.max.is_none(), "{name}: {:?} to {:?}", r.min, r.max);
}

#[test]
fn the_mod_it_is_bought_for_starts_ticked() {
    for (name, base, line, roll) in [
        ("Widowhail", "Crude Bow", "217(150-250)% increased bonuses gained from Equipped Quiver", 217.),
        ("The Brass Dome", "Gladiator Plate", "+2(1-5)% to all maximum Elemental Resistances", 2.),
        ("The Hand of Phrecia", "Mesh Gloves", "25(20-40)% increased Effect of Non-Curse Auras from your Skills while you have a Linked Target", 25.),
    ] { opens_ticked(&ONE, name, base, line, roll) }
    for (name, base, line, roll) in [
        ("Widowhail", "Crude Bow", "208(150-250)% increased bonuses gained from Equipped Quiver", 208.),
        ("Thunderfist", "Utility Wraps", "+0.4(0.1-1.1)% to Unarmed Melee Attack Critical Hit Chance", 0.4),
        ("Fireflower", "Solar Amulet", "+2(1-4) to Level of all Fire Skills", 2.),
        ("Mjölner", "Torment Club", "+3(2-4) to Level of all Lightning Skills", 3.),
        ("Spinehail", "Penetrating Quiver", "47(40-60)% increased Reservation Efficiency of Minion Skills", 47.),
    ] { opens_ticked(&TWO, name, base, line, roll) }
}
