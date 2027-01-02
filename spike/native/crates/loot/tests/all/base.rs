use crate::common::*;
use woke_loot::{doc, own_base, tuning::*};

#[test]
fn changed_rules() {
    let (t1, t2) = (tables(Game::Poe1), tables(Game::Poe2));
    check("dirty", texts("dirty").into_iter().map(|c| {
        let t = if c.id.ends_with('1') { &t1 } else { &t2 };
        let cx = t.ctx(TuningId::Std);
        let got = if c.id.starts_with("special") {
            own_base::unique_specials(&cx).iter().map(|b| b.raw.iter().map(|l| l.to_string()).collect::<Vec<_>>().join("\n")).collect::<Vec<_>>().join("\n")
        } else {
            let mut d = doc::parse(&own_base::text(&cx, Some("2-SEMI-STRICT"), None, 1.0));
            d.blocks_mut().for_each(|b| b.dirty = true);
            doc::serialize(&d, &[])
        };
        (c.id, got, c.text)
    }));
}

/// The game's own text colour says a waystone's rarity, at every Strictness and from every tier.
#[test]
fn waystones_keep_their_rarity_colour() {
    let t = tables(Game::Poe2);
    for (level, from) in [("0-SOFT", 1.0), ("3-STRICT", 1.0), ("6-UBER-PLUS-STRICT", 11.0)] {
        let d = doc::parse(&own_base::text(&t.ctx(TuningId::Std), Some(level), None, from));
        let all: Vec<_> = d.blocks().filter(|b| b.tier.starts_with("maps")).collect();
        assert!(all.len() > 8);
        for b in all {
            assert!(b.actions.iter().all(|a| a.key != "SetTextColor"), "{level}: {}", b.tier);
        }
    }
}

/// A waystone's box is its tier, and every corrupted one has the red outline and icon.
#[test]
fn corrupted_waystones_are_red() {
    let t = tables(Game::Poe2);
    let d = doc::parse(&own_base::text(&t.ctx(TuningId::Std), Some("2-SEMI-STRICT"), None, 1.0));
    let arg = |b: &doc::Block, k: &str| b.actions.iter().find(|a| a.key == k).unwrap().args.iter().map(|a| a.to_string()).collect::<Vec<_>>().join(" ");
    for b in d.blocks().filter(|b| b.tier.starts_with("maps") && b.shows()) {
        let red = b.cond("Corrupted").is_some() || b.tier == "mapsenchanted";
        assert_eq!(red, arg(b, "SetBorderColor") == "255 35 35 255", "{}", b.tier);
        assert_eq!(red, arg(b, "MinimapIcon").contains("Red Square"), "{}", b.tier);
        let tier: i64 = b.conditions.iter().find(|c| c.key == "WaystoneTier").unwrap().first().parse().unwrap();
        let bg = if tier >= 11 { "104 40 0 255" } else if tier >= 6 { "74 56 0 255" } else { "44 48 56 255" };
        assert_eq!(bg, arg(b, "SetBackgroundColor"), "{}", b.tier);
    }
}

/// PoE 1: a white map rule becomes one per rarity, red outlined while corrupted; a box of your own stays.
#[test]
fn maps_are_tinted_by_rarity() {
    let plain = "Show # $type->woke->rest $tier->maps6\n\tClass == \"Maps\"\n\tMapTier >= 6\n\tSetTextColor 0 0 0 255\n\tSetBorderColor 150 150 150 255\n\tSetBackgroundColor 214 214 214 255\n\tMinimapIcon 2 White Square\n";
    let mut d = doc::parse(plain);
    woke_loot::map_floor::tint(&mut d, false);
    let got: Vec<String> = d.blocks().map(|b| {
        let c = |k: &str| b.cond(k).map_or("-", |c| c.first()).to_string();
        let a = |k: &str| b.actions.iter().find(|a| a.key == k).unwrap().args.iter().map(|a| a.to_string()).collect::<Vec<_>>().join(" ");
        format!("{} {} | {} | {} | {}", c("Rarity"), c("Corrupted"), a("SetBackgroundColor"), a("SetBorderColor"), a("MinimapIcon"))
    }).collect();
    assert_eq!(got, [
        "Rare True | 214 200 92 255 | 215 0 0 255 | 2 Red Square",
        "Magic True | 141 144 214 255 | 215 0 0 255 | 2 Red Square",
        "- True | 214 214 214 255 | 215 0 0 255 | 2 Red Square",
        "Rare - | 214 200 92 255 | 190 140 0 255 | 2 White Square",
        "Magic - | 141 144 214 255 | 70 70 210 255 | 2 White Square",
        "- - | 214 214 214 255 | 150 150 150 255 | 2 White Square",
    ]);
    let mut own = doc::parse(&plain.replace("214 214 214", "20 20 90"));
    woke_loot::map_floor::tint(&mut own, false);
    assert_eq!(own.blocks().count(), 1);
}
