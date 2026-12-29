//! The name's click and menu, a cluster jewel's title, and the roll buttons.
use super::*;
use crate::KeepMagicBase;
use crate::magic_menu::Mode;
use serde_json::{Value, json};
use std::cell::RefCell;
use std::rc::Rc;

/// A cluster jewel's title picks another size and type; nothing is searched, and its own puts all back.
#[gpui::test]
fn a_cluster_title_picks_its_type(cx: &mut TestAppContext) {
    let searches = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let n = searches.clone();
    let site: Trade = Arc::new(move |_| { n.fetch_add(1, std::sync::atomic::Ordering::Relaxed); json(200, json!({ "id": "Q", "total": 0, "result": [] })) });
    let mut o = open(Game::Poe1, &item(Game::Poe1, "rare-cluster-large"), site, |p, _| p, cx);
    let title = |o: &mut Open| o.panel.read_with(o.cx, |p, _| p.cluster_title(p.cluster_size().unwrap()));
    let body = |o: &mut Open| o.panel.read_with(o.cx, |p, _| p.body().unwrap());
    let shown = |o: &mut Open| o.panel.read_with(o.cx, |p, _| p.cluster.is_some());
    let before = (title(&mut o), body(&mut o));
    assert_eq!(before.0, "Large Cluster Jewel \u{b7} Fire Damage");
    // Words found in no Large type go to the size that has them.
    o.step("cluster=critical chance");
    assert!(shown(&mut o));
    o.step("cluster-take");
    assert!(!shown(&mut o));
    assert_eq!(title(&mut o), "Medium Cluster Jewel \u{b7} Critical Chance");
    assert_eq!(body(&mut o)["query"]["type"], "Medium Cluster Jewel");
    // Opens on what's searched now; Shift + Tab from there goes to Small.
    o.step("cluster");
    o.step("cluster-key=shift-tab");
    o.step("cluster-take");
    assert_eq!(title(&mut o), "Small Cluster Jewel \u{b7} Life");
    o.step("cluster=fire damage");
    for _ in 0..3 { if title(&mut o) != before.0 { o.step("cluster-key=tab"); } }
    o.step("cluster=increased fire damage");
    o.step("cluster-take");
    assert_eq!((title(&mut o), body(&mut o)), before);
    assert_eq!(searches.load(std::sync::atomic::Ordering::Relaxed), 0);
}

fn on_base(o: &Open) -> bool { o.panel.read_with(o.cx, |p, _| p.preset().filters.search_relaxed.as_ref().unwrap().disabled) }

fn magic_items_remember(game: Game, name: &str, group: &str, cx: &mut TestAppContext) {
    let settings = Rc::new(RefCell::new(json!({ "widgets": [{ "wmType": "price-check" }] })));
    let s = settings.clone();
    let keep: KeepMagicBase = Rc::new(move |m, g, _| { woke_choices::keep_magic_base(&mut s.borrow_mut(), m, g); });
    let kept = |s: &Rc<RefCell<Value>>| s.borrow()["widgets"][0]["wokeMagicBase"].clone();
    let o = open(game, &item(game, name), empty(), |p, _| p.with_magic_base(keep), cx);
    assert!(!on_base(&o), "a new player's magic items start on their category");
    // The click switches this check and is remembered for its group alone.
    o.panel.update(o.cx, |p, cx| p.swap_scope(cx));
    o.cx.run_until_parked();
    assert!(on_base(&o));
    assert_eq!(kept(&settings), json!({ "mode": "group", "groups": [group] }));
    o.panel.update(o.cx, |p, cx| p.swap_scope(cx));
    o.cx.run_until_parked();
    assert!(!on_base(&o));
    assert_eq!(kept(&settings), Value::Null, "nothing is kept for what a new player has");
    // The menu: the open check follows at once, and draws.
    o.panel.update(o.cx, |p, cx| p.open_magic_menu(gpui::point(gpui::px(60.), gpui::px(60.)), cx));
    o.cx.run_until_parked();
    assert!(o.panel.read_with(o.cx, |p, _| p.magic_menu.is_some()));
    o.panel.update(o.cx, |p, cx| p.pick_magic_mode(Mode::Always, cx));
    o.cx.run_until_parked();
    assert!(on_base(&o));
    assert_eq!(kept(&settings)["mode"], "always");
    // Not per group: a click is for this check only.
    o.panel.update(o.cx, |p, cx| p.swap_scope(cx));
    o.cx.run_until_parked();
    assert!(!on_base(&o));
    assert_eq!(kept(&settings)["mode"], "always");
    o.panel.update(o.cx, |p, cx| { p.pick_magic_mode(Mode::Group, cx); p.pick_magic_group(group, cx) });
    o.cx.run_until_parked();
    assert!(on_base(&o));
    assert_eq!(kept(&settings), json!({ "mode": "group", "groups": [group] }));
    o.panel.update(o.cx, |p, cx| p.pick_magic_mode(Mode::Never, cx));
    o.cx.run_until_parked();
    assert!(!on_base(&o));
    assert_eq!(kept(&settings), json!({ "mode": "never", "groups": [group] }), "the ticks stay for later");
}

#[gpui::test]
fn magic_items_remember_poe1(cx: &mut TestAppContext) { magic_items_remember(Game::Poe1, "magic-ring", "rings", cx) }

/// The name's click: any item of the kind, this base, as a base to craft on, and round again.
fn the_name_steps(game: Game, text: &str, base: bool, cx: &mut TestAppContext) {
    use crate::magic_menu::Scope::{self, *};
    let o = open(game, text, empty(), |p, _| p, cx);
    let now = |o: &Open| o.panel.read_with(o.cx, |p, _| p.scope());
    let body = |o: &Open| o.panel.read_with(o.cx, |p, _| p.body().unwrap().to_string());
    let all: &[Scope] = if base { &[Any, Own, Base] } else { &[Any, Own] };
    assert_eq!(o.panel.read_with(o.cx, |p, _| p.scopes()), all);
    let from = now(&o);
    let (mut seen, mut bodies) = (vec![], vec![]);
    for _ in 0..all.len() {
        seen.push(now(&o));
        bodies.push(body(&o));
        o.panel.update(o.cx, |p, cx| p.step_scope(cx));
        o.cx.run_until_parked();
    }
    assert_eq!(now(&o), from, "round again");
    seen.sort_by_key(|s| *s as usize);
    assert_eq!(seen, all);
    bodies.sort();
    bodies.dedup();
    assert_eq!(bodies.len(), all.len(), "each is a search of its own");
}

#[gpui::test]
fn the_name_steps_poe1(cx: &mut TestAppContext) { the_name_steps(Game::Poe1, &item(Game::Poe1, "rare-eldritch"), true, cx) }

/// Mine, Top and Smart on every ticked mod, and the bare base, which has no roll button lit.
fn the_roll_buttons_work(game: Game, name: &str, cx: &mut TestAppContext) {
    let mut o = open(game, &item(game, name), empty(), |p, _| p, cx);
    let now = |o: &Open| o.panel.read_with(o.cx, |p, _| (p.roll_now(), p.facts.base));
    let (words, base) = o.panel.read_with(o.cx, |p, _| (p.roll_words(), p.can_price_as_base()));
    assert_eq!((words, base), (vec!["Any", "Mine", "Top", "Smart"], true));
    assert_eq!(now(&o), (Some("Any"), false));
    let body = |o: &Open| o.panel.read_with(o.cx, |p, _| p.body().unwrap().to_string());
    let before = body(&o);
    for (step, is) in [("near", (Some("Mine"), false)), ("value", (Some("Smart"), false)), ("top", (Some("Top"), false)), ("base", (None, true))] {
        o.step(step);
        assert_eq!(now(&o), is);
        assert_ne!(body(&o), before, "{step} searches for something else");
    }
    o.step("base");
    assert_eq!(now(&o), (Some("Top"), false), "a second click on As base puts back what was");
    o.step("any");
    assert_eq!((now(&o), body(&o)), ((Some("Any"), false), before));
}

#[gpui::test]
fn the_roll_buttons_work_poe1(cx: &mut TestAppContext) { the_roll_buttons_work(Game::Poe1, "rare-ring", cx) }
