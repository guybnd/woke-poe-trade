//! The box of a tablet: its type, its mods, the count, what is saved.
use super::*;
use woke_price::maps::settings::{HIGH_VALUE, Rating};
use woke_price::maps::tablet::{Facts, TYPES, Want, short};

fn facts(o: &Open) -> std::rc::Rc<Facts> { o.panel.read_with(o.cx, |p, _| p.maps.tablet_facts.clone().expect("the box")) }
fn tablet<'a>(cx: &'a mut TestAppContext) -> Open<'a> {
    let mut o = open(Game::Poe2, &item(Game::Poe2, "TabletRareRemnant"), empty(), |p, _| p, cx);
    o.cx.simulate_resize(gpui::size(gpui::px(crate::WIDTH), gpui::px(1500.)));
    o.cx.run_until_parked();
    o
}
fn press(o: &mut Open, what: &'static str) {
    let at = o.cx.debug_bounds(what).unwrap_or_else(|| panic!("no {what}")).center();
    o.cx.simulate_click(at, gpui::Modifiers::none());
    o.cx.run_until_parked();
}
fn kind(name: &str) -> usize { (0..TYPES.len()).find(|i| short(*i) == name).unwrap() }
fn states(o: &Open) -> Vec<Want> { facts(o).own.iter().map(|l| l.state).collect() }
fn listed(o: &Open, key: &str) -> usize { o.panel.read_with(o.cx, |p, _| p.kit.maps.tablets(&p.data).unwrap().mods.iter().position(|m| m.key == key).unwrap()) }
/// What goes to the trade site.
fn sent(o: &Open) -> String { o.panel.read_with(o.cx, |p, _| { let f = &p.preset().filters; format!("{:?} {:?} {:?}", f.search_exact.base_type, f.added_groups, f.added_mods) }) }

#[gpui::test]
fn high_value_mods_start_in_the_search(cx: &mut TestAppContext) {
    let o = tablet(cx);
    let f = facts(&o);
    assert_eq!(f.kind, Some(kind("Expedition")));
    assert_eq!(f.own.len(), 4);
    assert_eq!(states(&o), [Want::Off, Want::Must, Want::Off, Want::Must]);
    assert_eq!((f.must, f.some), (2, 0));
    assert_eq!(f.own[1].text, "Map has 20% increased Monster Rarity");
    assert_eq!(o.panel.read_with(o.cx, |p, _| p.preset().filters.added_mods[1].min), Some(20.), "its own roll");
}
#[gpui::test]
fn a_press_goes_round_and_the_line_stays(cx: &mut TestAppContext) {
    let mut o = tablet(cx);
    for to in [Want::Must, Want::Some, Want::Never, Want::Off] {
        o.panel.update(o.cx, |p, cx| p.press_tablet(0, cx));
        assert_eq!((states(&o)[0], facts(&o).own.len()), (to, 4));
    }
    // Its number is there again after Never.
    assert_eq!(o.panel.read_with(o.cx, |p, _| p.preset().filters.added_mods[0].min), Some(14.));
    o.panel.update(o.cx, |p, cx| p.drop_tablet(0, cx));
    assert_eq!(facts(&o).own.len(), 3);
}
#[gpui::test]
fn some_it_must_have_and_any_of_the_others(cx: &mut TestAppContext) {
    let mut o = tablet(cx);
    let all = ["#% increased Rarity of Items found in Map", "#% increased Pack Size in Map"].map(|key| listed(&o, key));
    for i in all { o.panel.update(o.cx, |p, cx| p.put_tablet(i, Want::Some, cx)) }
    let f = facts(&o);
    // One prefix it must have, so one more fits.
    assert_eq!((f.must, f.some, f.room, f.need, f.added.len()), (2, 2, 1, 1, 2));
    assert!(woke_price::maps::tablet::too_many(&f).unwrap().contains("so 1 is the most"));
    let groups = |o: &Open| o.panel.read_with(o.cx, |p, _| { let f = &p.preset().filters; f.added_groups.iter().map(|g| (format!("{:?}", g.kind), g.min, f.added_mods.iter().filter(|m| !m.disabled && m.group == g.id).count())).collect::<Vec<_>>() });
    let is = |all: &[(&str, Option<f64>, usize)]| all.iter().map(|g| (g.0.to_owned(), g.1, g.2)).collect::<Vec<_>>();
    assert_eq!(groups(&o), is(&[("And", None, 0), ("And", None, 2), ("Not", None, 0), ("Count", Some(1.), 2)]));
    // Without it two of them fit, and both can be asked for.
    o.panel.update(o.cx, |p, cx| { p.drop_tablet(1, cx); p.tablet_step(false, cx, |s, at, _| s.set_need(at, 2)) });
    assert_eq!(groups(&o), is(&[("And", None, 0), ("And", None, 1), ("Not", None, 0), ("Count", Some(2.), 2)]));
    for i in all { o.panel.update(o.cx, |p, cx| p.put_tablet(i, Want::Must, cx)) }
    assert!(!facts(&o).over && groups(&o).len() == 3);
    let third = o.panel.read_with(o.cx, |p, _| p.kit.maps.tablets(&p.data).unwrap().mods.iter().position(|m| m.text.contains("increased Monster Rarity")).unwrap());
    o.panel.update(o.cx, |p, cx| p.put_tablet(third, Want::Must, cx));
    assert!(facts(&o).over, "three prefixes don't fit");
}
#[gpui::test]
fn the_list_opens_on_a_press_and_keeps_the_wheel(cx: &mut TestAppContext) {
    let mut o = tablet(cx);
    o.cx.simulate_resize(gpui::size(gpui::px(crate::WIDTH), gpui::px(420.)));
    o.cx.run_until_parked();
    let open = |o: &Open| o.panel.read_with(o.cx, |p, _| p.maps.finder.is_some());
    assert!(!open(&o), "it starts closed");
    o.panel.update_in(o.cx, |p, w, cx| p.open_finder(w, cx));
    o.cx.run_until_parked();
    let page = |o: &Open| o.panel.read_with(o.cx, |p, _| p.scroll.offset().y);
    let listed = |o: &Open| o.panel.read_with(o.cx, |p, _| p.maps.finder.as_ref().unwrap().scrolled());
    // The box is brought into sight first, as a player would.
    o.panel.update(o.cx, |p, cx| { let most = p.scroll.max_offset().y; p.scroll.set_offset(gpui::point(gpui::px(0.), -most / 2.)); cx.notify() });
    o.cx.run_until_parked();
    let (was, at) = (page(&o), o.cx.debug_bounds("tablet-find").expect("the box").bottom_left() + gpui::point(gpui::px(60.), gpui::px(40.)));
    for _ in 0..60 {
        o.cx.simulate_event(gpui::ScrollEvent { position: at, delta: gpui::ScrollDelta::Lines(gpui::point(0., -3.)), ..Default::default() });
    }
    o.cx.run_until_parked();
    assert!(listed(&o) > gpui::px(0.), "the list scrolled");
    assert_eq!(page(&o), was, "at its end too the page stays");
}
#[gpui::test]
fn another_type_takes_its_mods_along(cx: &mut TestAppContext) {
    let mut o = tablet(cx);
    o.panel.update(o.cx, |p, cx| { p.press_tablet(3, cx); p.pick_type(Some(kind("Breach")), cx) });
    assert_eq!(facts(&o).own.len(), 3, "the Expedition mod is gone");
    assert_eq!(o.note().as_deref(), Some("Took out 1 mod this type can't have"));
    assert!(sent(&o).contains("Breach Tablet"), "{}", sent(&o));
    o.panel.update(o.cx, |p, cx| p.pick_type(None, cx));
    assert!(o.panel.read_with(o.cx, |p, _| p.preset().filters.search_relaxed.as_ref().is_some_and(|r| !r.disabled)));
}
#[gpui::test]
fn a_saved_search_brings_every_line_back(cx: &mut TestAppContext) {
    let mut o = tablet(cx);
    o.panel.update(o.cx, |p, cx| { p.press_tablet(0, cx); p.press_tablet(0, cx) });
    let was = (states(&o), sent(&o));
    o.panel.update(o.cx, |p, cx| p.save_tablet("", cx));
    let s = facts(&o).saved.clone();
    assert_eq!((s.len(), s[0].name.as_str(), s[0].kind, s[0].on), (1, "My Expedition", Some(kind("Expedition")), true));
    o.panel.update(o.cx, |p, cx| { p.drop_tablet(0, cx); p.pick_type(None, cx) });
    assert!(!facts(&o).saved[0].on);
    o.panel.update(o.cx, |p, cx| p.load_tablet(&s[0].id, cx));
    assert_eq!((states(&o), sent(&o)), was);
}
#[gpui::test]
fn a_high_value_mod_is_yours_to_pick(cx: &mut TestAppContext) {
    let mut o = tablet(cx);
    let high = |o: &Open| o.panel.read_with(o.cx, |p, _| p.kit.maps.set().poe2.tablet.ratings.iter().filter(|r| r.1 == Rating::Good).count());
    assert_eq!(high(&o), HIGH_VALUE.len());
    press(&mut o, "high-value-1");
    assert_eq!((high(&o), states(&o)[1]), (HIGH_VALUE.len() - 1, Want::Must), "this search stays as it is");
}
/// The table's column of a "reduced" mod has the tablet's own number and a listing's in the same words.
#[gpui::test]
fn a_reduced_mods_column_reads_as_the_tablet_does(cx: &mut TestAppContext) {
    let text = "Item Class: Tablet\nRarity: Rare\nDoom Reach\nRitual Tablet\n--------\nItem Level: 80\n--------\n{ Suffix Modifier \"of Devotion\" (Tier: 1) }\nDeferring Favours at Ritual Altars in Map costs 24(30-20)% reduced Tribute\n";
    let o = open(Game::Poe2, text, empty(), |p, _| p, cx);
    o.panel.update(o.cx, |p, cx| p.tablet_step(false, cx, |s, at, _| s.set(at, 0, Want::Must)));
    let column = o.panel.read_with(o.cx, |p, _| p.columns().into_iter().find(|c| c.title.contains("Deferring")).expect("its column"));
    assert!(column.yours == Some(24.) && column.title.contains("reduced Tribute") && column.title.contains("24 or more"), "{column:?}");
    let listing = serde_json::json!({ "explicitMods": [{ "description": "Deferring Favours at [ContainsRitual|Ritual Altars] in Map costs 27% reduced Tribute", "domain": "explicit", "hash": "stat.explicit.stat_1345835998" }] });
    let data = game_data(Game::Poe2);
    let read = woke_net::table::columns::ListedStats::read(&data, &listing, None);
    assert_eq!(column.value(&listing, &read, true), Some(27.));
}
