//! The mods picked from a list, for a unique that rolls them.
use super::*;

fn text(path: &str) -> String { std::fs::read_to_string(fixtures().join(path)).unwrap() }
fn picks(p: &Panel) -> Vec<String> { p.preset().filters.picker.as_ref().map(|f| f.picks.clone()).unwrap_or_default() }
fn body(o: &Open) -> String { o.panel.read_with(o.cx, |p, _| p.body().unwrap().to_string()) }

/// Picks by typing, then takes it out: the search follows both times.
fn a_pick_changes_the_search(game: Game, path: &str, words: &str, cx: &mut TestAppContext) {
    let mut o = open(game, &text(path), empty(), |p, _| p, cx);
    o.until("the list", |p, _| p.picks_read());
    let (was, before) = (o.panel.read_with(o.cx, |p, _| picks(p)), body(&o));
    o.step(&format!("pick-type={words}"));
    o.panel.update(o.cx, |p, cx| p.take_pick(cx));
    o.cx.run_until_parked();
    let now = o.panel.read_with(o.cx, |p, _| picks(p));
    assert_ne!(now, was, "{words} was not picked");
    assert_ne!(body(&o), before);
    assert_eq!(o.note(), None);
    let new = now.iter().find(|k| !was.contains(k)).unwrap().clone();
    o.panel.update(o.cx, |p, cx| p.toggle_pick(&new, cx));
    assert!(!o.panel.read_with(o.cx, |p, _| picks(p)).contains(&new));
}

#[gpui::test]
fn a_pick_changes_the_search_poe1(cx: &mut TestAppContext) { a_pick_changes_the_search(Game::Poe1, "items/unique-forbidden-flame-unnatural-strength.txt", "a", cx) }

fn ring(cx: &mut TestAppContext) -> Open<'_> {
    let mut o = open(Game::Poe2, &text("pickers/poe2/grip-of-kulemak.txt"), empty(), |p, _| p, cx);
    o.cx.simulate_resize(gpui::size(gpui::px(700.), gpui::px(1400.)));
    o.until("the list", |p, _| p.picks_read());
    draw(&mut o);
    o
}

fn draw(o: &mut Open) { for _ in 0..2 { o.cx.run_until_parked(); o.cx.update(|w, cx| { w.refresh(); w.draw(cx).clear(cx) }) } }

/// Its tick leaves a mod out of the search and in the list. The ring's armour is the global
/// stat: the local one, on armour alone, finds no ring.
#[gpui::test]
fn an_unticked_mod_stays_in_the_list(cx: &mut TestAppContext) {
    let mut o = ring(cx);
    let (was, before) = (o.panel.read_with(o.cx, |p, _| picks(p)), body(&o));
    assert_eq!(was.len(), 2);
    assert!(before.contains("stat_2866361420") && !before.contains("stat_1062208444"), "{before}");
    for armour in [false, true] {
        let at = o.cx.debug_bounds("unpick-0").expect("the first mod's tick").center();
        o.cx.simulate_click(at, gpui::Modifiers::none());
        draw(&mut o);
        assert_eq!(o.panel.read_with(o.cx, |p, _| picks(p)), was);
        assert_eq!(body(&o).contains("stat_2866361420"), armour);
    }
    assert_eq!(body(&o), before);
}

/// A real one: its evasion and deflection mod, and the critical one from the list, are the global stats too.
#[gpui::test]
fn a_rings_evasion_and_crit_are_global(cx: &mut TestAppContext) {
    const RING: &str = "Item Class: Rings\nRarity: Unique\nGrip of Kulemak\nAbyssal Signet\n--------\nItem Level: 82\n--------\n{ Implicit Modifier }\nInflict Abyssal Wasting on Hit\n--------\n{ Unique Modifier \u{2014} Aura }\n20(30-20)% reduced Presence Area of Effect\n{ Unique Modifier }\n26(30-20)% reduced Light Radius\n{ Unique Modifier }\nAbyssal Wasting you inflict has Infinite Duration \u{2014} Unscalable Value\n{ Unique Modifier \u{2014} Damage, Elemental, Fire, Ailment }\n34(30-40)% increased Ignite Magnitude\n{ Unique Modifier }\n16(10-16)% increased Skill Effect Duration\n{ Unique Modifier }\n37(30-40)% increased Evasion Rating\nGain Deflection Rating equal to 11(10-20)% of Evasion Rating\n--------\nDrink deeply of the Well.\nLet the Abyss coil within.";
    let mut o = open(Game::Poe2, RING, empty(), |p, _| p, cx);
    o.until("the list", |p, _| p.picks_read());
    let (mine, sent) = (o.panel.read_with(o.cx, |p, _| picks(p)), body(&o));
    assert_eq!(mine.len(), 4, "{mine:?}");
    assert!(sent.contains("stat_2106365538") && sent.contains("stat_3033371881") && !sent.contains("stat_124859000"), "{sent}");
    o.panel.update(o.cx, |p, cx| p.toggle_pick(&mine[0], cx));
    o.step("pick=increased Critical Hit Chance");
    assert!(body(&o).contains("stat_587431675") && !body(&o).contains("stat_2375316951"), "{}", body(&o));
}

/// PoE 2's unrevealed mods are counted: all of them, or one side's.
#[gpui::test]
fn an_unborn_lichs_unrevealed_mods_are_counted(cx: &mut TestAppContext) {
    const LICH: &str = "Item Class: Staves\nRarity: Unique\nThe Unborn Lich\nRavenous Staff\n--------\nRequires: Level 65, 109 (augmented) Int\n--------\nItem Level: 86\n--------\nGrants Skill: Level 20 Feast of Flesh\n--------\n{ Unique Modifier }\n78(60-80)% increased Desecrated Modifier magnitudes \u{2014} Unscalable Value\n{ Prefix Modifier \"\" }\nDesecrated Prefix\n{ Prefix Modifier \"\" }\nDesecrated Prefix\n{ Suffix Modifier \"of the Veil\" }\nDesecrated Suffix\n{ Suffix Modifier \"of the Veil\" }\nDesecrated Suffix\n--------\nIn ghastly pits beneath the world,\nKulemak grows countless new bodies,\neach more powerful than the last.\nNot all of his abominations survive.";
    let mut o = open(Game::Poe2, LICH, empty(), |p, _| p, cx);
    o.until("the list", |p, _| p.picks_read());
    let sent: serde_json::Value = serde_json::from_str(&body(&o)).expect("a body");
    let asked: Vec<_> = sent["query"]["stats"].as_array().into_iter().flatten().flat_map(|g| g["filters"].as_array().into_iter().flatten())
        .filter(|f| f["id"].as_str().is_some_and(|id| id.contains("unrevealed"))).map(|f| (f["id"].as_str().unwrap_or_default().to_owned(), f["value"]["min"].as_f64(), f["disabled"] == true)).collect();
    let one = |id: &str, n, off| (format!("pseudo.pseudo_number_of_unrevealed_{id}"), Some(n), off);
    assert_eq!(asked, [one("mods", 4., false), one("prefix_mods", 2., true), one("suffix_mods", 2., true)]);
    assert!(o.panel.read_with(o.cx, |p, _| p.preset().filters.veiled.is_none() && p.item.unknown_modifiers.is_empty()));
}

#[gpui::test]
fn a_mods_lines_take_ranges(cx: &mut TestAppContext) {
    use crate::numbers::{End2, NumberBox};
    let mut o = ring(cx);
    let min = |pick, line| NumberBox::PickLine(pick, line, End2::Min);
    let set = |o: &mut Open, id, v| o.panel.update(o.cx, |p, cx| p.set_number(id, Some(v), cx));
    set(&mut o, min(0, 0), 35.);
    assert!(body(&o).contains("\"min\":35"), "{}", body(&o));
    // The next mod isn't given the range of the one taken out; the wheel starts at its lowest roll.
    let first = o.panel.read_with(o.cx, |p, _| picks(p))[0].clone();
    o.panel.update(o.cx, |p, cx| p.toggle_pick(&first, cx));
    assert_eq!(o.panel.read_with(o.cx, |p, _| p.number(min(0, 0))), None);
    o.panel.update(o.cx, |p, cx| p.step(min(0, 0), true, cx));
    assert_eq!(o.panel.read_with(o.cx, |p, _| p.number(min(0, 0))), Some(5.));
    // "15% reduced" or more is -15 or less there.
    o.step("pick=reduced Slowing Potency");
    set(&mut o, min(1, 1), 15.);
    assert!(body(&o).contains("\"max\":-15"), "{}", body(&o));
}

/// Its notables are said once, by the box, and any number of them can be asked for.
fn any_of_the_notables(game: Game, path: &str, words: &str, own: u64, cx: &mut TestAppContext) {
    let mut o = open(game, &text(path), empty(), |p, _| p, cx);
    o.cx.simulate_resize(gpui::size(gpui::px(700.), gpui::px(1400.)));
    o.step("tooltip");
    o.until("the list", |p, _| p.picks_read());
    draw(&mut o);
    let said = |o: &mut Open| o.panel.update(o.cx, |p, _| { let tip = p.tip(); p.is_picked_line(&tip, words) });
    assert!(said(&mut o), "the item says it as well");
    let counts = |o: &Open| {
        let sent: serde_json::Value = serde_json::from_str(&body(o)).unwrap();
        sent["query"]["stats"].as_array().unwrap().iter().filter(|g| g["type"] == "count").map(|g| (g["value"]["min"].as_u64().unwrap(), g["filters"].as_array().unwrap().len() as u64)).collect::<Vec<_>>()
    };
    assert_eq!(counts(&o), [], "all of its own are asked for");
    let fewer = o.cx.debug_bounds("fewer").expect("the number").center();
    o.cx.simulate_click(fewer, gpui::Modifiers::none());
    draw(&mut o);
    assert_eq!(counts(&o), [(own - 1, own)]);
    // Taken out of the box, it's a line of the item again.
    let first = o.panel.read_with(o.cx, |p, _| picks(p))[0].clone();
    o.panel.update(o.cx, |p, cx| p.toggle_pick(&first, cx));
    assert!(!said(&mut o));
}
#[gpui::test]
fn any_of_the_notables_poe1(cx: &mut TestAppContext) { any_of_the_notables(Game::Poe1, "pickers/poe1/megalomaniac.txt", "1 Added Passive Skill is Feed the Fury", 3, cx) }
#[gpui::test]
fn any_of_the_notables_poe2(cx: &mut TestAppContext) { any_of_the_notables(Game::Poe2, "pickers/poe2/megalomaniac.txt", "Allocates Void", 2, cx) }

/// Copies have two or three Affinities, and one with three costs several times as much. It starts as any
/// with three; the trade site counts them as modifiers.
#[gpui::test]
fn any_three_affinities(cx: &mut TestAppContext) {
    let jewel = |lines: &[&str]| format!("Item Class: Jewels\nRarity: Unique\nPale Sovereign's Demand\nDiamond\n--------\nLimited to: 1\n--------\nItem Level: 84\n--------\n{}\n--------\nHer endeavours to halt the Waking Decay demanded blood,", lines.iter().map(|l| format!("{{ Unique Modifier }}\nGrants {l} Affinity")).collect::<Vec<_>>().join("\n"));
    const COUNT: &str = "pseudo.pseudo_number_of_affix_mods";
    let asked = |o: &Open| {
        let sent: serde_json::Value = serde_json::from_str(&body(o)).unwrap();
        let all = sent["query"]["stats"].as_array().unwrap().iter().flat_map(|g| g["filters"].as_array().unwrap().clone());
        all.filter(|f| f["disabled"] != true).map(|f| (f["id"].as_str().unwrap().to_owned(), f["value"]["min"].as_u64())).collect::<Vec<_>>()
    };
    let click = |o: &mut Open, at: &'static str| { let at = o.cx.debug_bounds(at).expect(at).center(); o.cx.simulate_click(at, gpui::Modifiers::none()); draw(o) };
    let (lesser, moderate, greater) = (("explicit.stat_1867001943|18".to_owned(), None), ("explicit.stat_3850797892|52".to_owned(), None), ("explicit.stat_2541588780|2".to_owned(), None));
    let three = (COUNT.to_owned(), Some(3));
    {
        let mut o = open(Game::Poe2, &jewel(&["Lesser Wasting", "Moderate Insulation", "Greater Glacial"]), empty(), |p, _| p, cx);
        o.until("the list", |p, _| p.picks_read());
        draw(&mut o);
        assert_eq!(asked(&o), [three.clone()]);
        click(&mut o, "unpick-1");
        assert_eq!(asked(&o), [three.clone(), moderate.clone()], "any three, this one among them");
        click(&mut o, "unpick-0");
        click(&mut o, "unpick-2");
        assert_eq!(asked(&o), [lesser.clone(), moderate.clone(), greater], "all three by name are three");
        for at in ["unpick-0", "unpick-1", "unpick-2"] { click(&mut o, at) }
        let count = |o: &Open| o.panel.read_with(o.cx, |p, _| p.counted());
        assert_eq!((asked(&o), count(&o).as_str()), (vec![three.clone()], "1 of 1 mod"));
        click(&mut o, "three");
        assert_eq!((asked(&o), count(&o).as_str()), (vec![], "0 of 1 mod"), "nothing selected, so the box is off");
        o.panel.update(o.cx, |p, cx| p.tick_box(cx));
        assert_eq!(asked(&o), [three.clone()], "selected again as it began");
        o.panel.update(o.cx, |p, _| p.before_changes());
        click(&mut o, "unpick-1");
        assert!(o.panel.update(o.cx, |p, cx| p.is_changed() && p.undo_change(cx)));
        assert_eq!(asked(&o), [three.clone()], "a pick is a change that can be taken back");
    }
    let mut o = open(Game::Poe2, &jewel(&["Lesser Wasting", "Moderate Insulation"]), empty(), |p, _| p, cx);
    o.until("the list", |p, _| p.picks_read());
    draw(&mut o);
    assert_eq!(asked(&o), [lesser.clone(), moderate.clone()]);
    click(&mut o, "three");
    assert_eq!(asked(&o), [three, lesser.clone(), moderate.clone()], "what the better one costs");
    click(&mut o, "three");
    assert_eq!(asked(&o), [lesser, moderate]);
}
