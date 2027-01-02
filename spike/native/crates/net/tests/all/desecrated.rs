//! A PoE 2 listing's desecrated mods, as the trade site sent them on 2 January 2027.
use serde_json::json;
use woke_core::{GameData, data::Game};
use woke_net::table::{detail::{LineKind, detail}, tip::tip_item};

/// Its own colour, but a fractured one stays fractured, and one not revealed yet has the game's name. PoE 1's veiled mods are as they were.
#[test]
fn a_desecrated_mod_is_told_apart() {
    let public = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../renderer/public");
    let item = json!({ "frameType": 2, "rarity": "Rare", "name": "Agony Knuckle", "typeLine": "Lazuli Ring", "baseType": "Lazuli Ring", "fractured": true, "desecrated": true,
        "explicitMods": [
            { "description": "+29% to [Resistances|Cold Resistance]", "flags": { "fractured": true, "desecrated": true }, "domain": "fractured", "hash": "stat.fractured.stat_4220027924", "mods": [{ "name": "of the Walrus", "tier": "S4", "magnitudes": [{ "min": "26", "max": "30" }] }] },
            { "description": "Adds 13 to 22 [Physical|Physical] Damage to [Attack|Attacks]", "domain": "explicit", "hash": "stat.explicit.stat_3032590688", "mods": [{ "name": "Tempered", "tier": "P2", "magnitudes": [{ "min": "10", "max": "15" }, { "min": "18", "max": "26" }] }] },
            { "description": "+13% to Cold and Chaos Resistances", "flags": { "desecrated": true }, "domain": "desecrated", "hash": "stat.desecrated.stat_3393628375", "mods": [{ "name": "of Kurgal", "tier": "S1", "magnitudes": [{ "min": "13", "max": "17" }] }] }],
        "veiledMods": [{ "description": "Suffix Modifier \"of the Veil\"", "image": "Suffix05", "flags": { "veiled": true } }] });
    let lines = |game| {
        let of = detail(&GameData::load(&public, game).unwrap(), &item);
        of.groups.iter().flat_map(|g| g.lines.iter().map(|l| (g.heading.clone(), l.parts.iter().map(|p| p.text.as_str()).collect::<String>(), l.kind))).collect::<Vec<_>>()
    };
    let (two, one) = (lines(Game::Poe2), lines(Game::Poe1));
    let kind = |all: &[(String, String, LineKind)], has: &str| all.iter().find(|l| l.1.contains(has)).unwrap_or_else(|| panic!("{has}: {all:?}")).2;
    assert_eq!(["Cold Resistance", "Physical", "Cold and Chaos", "Desecrated Suffix"].map(|t| kind(&two, t)), [LineKind::Fractured, LineKind::Plain, LineKind::Desecrated, LineKind::Desecrated]);
    assert_eq!(kind(&one, "Veiled Suffix"), LineKind::Plain);
    assert!(one.iter().any(|l| l.0 == "\"Veiled\""), "{one:?}");
    assert_eq!(tip_item(&item).unwrap().mod_kinds, ["fractured", "", "desecrated"]);
}
