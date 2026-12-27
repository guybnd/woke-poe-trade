//! The box of a tablet: its type, its mods, the count, what is saved.
use super::*;
use woke_price::maps::State;
use woke_price::maps::settings::Rating;
use woke_price::maps::tablet::{Facts, TYPES, short};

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
fn states(o: &Open) -> Vec<State> { facts(o).own.iter().map(|l| l.state).collect() }
fn listed(o: &Open, key: &str) -> usize { o.panel.read_with(o.cx, |p, _| p.kit.maps.tablets(&p.data).unwrap().mods.iter().position(|m| m.key == key).unwrap()) }
/// What goes to the trade site.
fn sent(o: &Open) -> String { o.panel.read_with(o.cx, |p, _| { let f = &p.preset().filters; format!("{:?} {:?} {:?}", f.search_exact.base_type, f.added_groups, f.added_mods) }) }

#[gpui::test]
fn high_value_mods_start_in_the_search(cx: &mut TestAppContext) {
    let o = tablet(cx);
    let f = facts(&o);
    assert_eq!(f.kind, Some(kind("Expedition")));
    assert_eq!(f.own.len(), 4);
    assert_eq!(states(&o), [State::Any, State::Has, State::Any, State::Any]);
    assert_eq!((f.wanted, f.room, f.need), (1, 1, 1));
    assert_eq!(f.own[1].text, "Map has 20% increased Monster Rarity");
    assert_eq!(o.panel.read_with(o.cx, |p, _| p.preset().filters.added_mods[1].min), Some(18.));
}
#[gpui::test]
fn a_press_goes_round_and_the_line_stays(cx: &mut TestAppContext) {
    let mut o = tablet(cx);
    for to in [State::Has, State::Not, State::Any] {
        o.panel.update(o.cx, |p, cx| p.press_tablet(0, cx));
        assert_eq!((states(&o)[0], facts(&o).own.len()), (to, 4));
    }
    // Its number is there again after Never.
    assert_eq!(o.panel.read_with(o.cx, |p, _| p.preset().filters.added_mods[0].min), Some(12.));
    o.panel.update(o.cx, |p, cx| p.drop_tablet(0, cx));
    assert_eq!(facts(&o).own.len(), 3);
}
#[gpui::test]
fn the_count_is_what_one_tablet_can_have(cx: &mut TestAppContext) {
    let mut o = tablet(cx);
    for key in ["#% increased Rarity of Items found in Map", "#% increased Pack Size in Map"] {
        let i = listed(&o, key);
        o.panel.update(o.cx, |p, cx| p.put_tablet(i, State::Has, cx));
    }
    let f = facts(&o);
    // Three prefixes wanted, two fit.
    assert_eq!((f.wanted, f.room, f.need, f.added.len()), (3, 2, 2, 2));
    assert!(woke_price::maps::tablet::too_many(&f).unwrap().contains("so 2 is the most"));
    assert!(sent(&o).contains("Count"), "{}", sent(&o));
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
    assert_eq!(high(&o), 8);
    press(&mut o, "high-value-1");
    assert_eq!((high(&o), states(&o)[1]), (7, State::Has), "this search stays as it is");
}
