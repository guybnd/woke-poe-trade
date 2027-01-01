//! Every menu of the check over the empty screen.
use super::*;

/// A menu that is open, and the empty screen behind the check: the first press there shuts the menu, the next one leaves.
struct Beside { panel: Entity<Panel>, focus: gpui::FocusHandle, leaves: usize }

impl gpui::Render for Beside {
    fn render(&mut self, _: &mut gpui::Window, cx: &mut Context<Self>) -> impl gpui::IntoElement {
        use gpui::prelude::*;
        gpui::div().track_focus(&self.focus).size_full().relative().child(woke_ui::beside::starts())
            .child(gpui::div().id("ground").absolute().size_full().on_mouse_down(gpui::MouseButton::Left, cx.listener(|s, _, _, cx| if !woke_ui::beside::shut_one(cx) { s.leaves += 1 })))
            .child(gpui::div().absolute().top_0().left_0().w(gpui::px(520.)).h(gpui::px(900.)).occlude().child(self.panel.clone()))
    }
}

impl Open<'_> {
    pub(crate) fn shuts_beside(self, what: &str, is_open: impl Fn(&Panel) -> bool) {
        self.shuts(what, |o| o.panel.read_with(o.cx, |p, _| is_open(p)))
    }
    fn shuts(mut self, what: &str, is_open: impl Fn(&mut Self) -> bool) {
        let empty = gpui::point(gpui::px(1900.), gpui::px(850.));
        let panel = self.panel.clone();
        self.cx.simulate_resize(gpui::size(gpui::px(2000.), gpui::px(900.)));
        // Else no box hears that it lost the keyboard.
        self.cx.update(|w, _| w.activate_window());
        let screen = self.cx.update(|w, cx| w.replace_root(cx, |_, cx| Beside { panel: panel.clone(), focus: cx.focus_handle(), leaves: 0 }));
        self.cx.run_until_parked();
        assert!(is_open(&mut self), "{what} is open");
        for leaves in [0, 1] {
            self.cx.simulate_mouse_move(empty, None, gpui::Modifiers::none());
            self.cx.simulate_click(empty, gpui::Modifiers::none());
            self.cx.run_until_parked();
            let open = is_open(&mut self);
            assert_eq!((open, screen.read_with(self.cx, |s, _| s.leaves)), (false, leaves), "{what}, press {}", leaves + 1);
        }
    }
}

fn every_menu_shuts_alone(game: Game, cx: &mut TestAppContext) {
    let poe2 = game == Game::Poe2;
    let (rare, magic, map) = if poe2 { ("RareItem", "MagicRingLifeCast", "RareWaystoneT15Corrupted") } else { ("rare-ring", "magic-ring", "map-rare-t16") };
    type Is = fn(&Panel) -> bool;
    let menus: [(&str, &str, Is); 10] = [
        ("menu=", rare, |p| p.menu.is_some()), ("group=", rare, |p| p.adding.menu.is_some()), ("online", rare, |p| p.online.is_some()),
        ("look", rare, |p| !p.frame_shut()), ("league", rare, |p| !p.frame_shut()), ("magic-menu", magic, |p| p.magic_menu.is_some()),
        ("map=kinds", map, |p| p.maps.kinds_open), ("map=list", map, |p| p.maps.picking.is_some()), (if poe2 { "map=save=Mine" } else { "map=farm-menu=Any" }, map, |p| p.maps.menu.is_some()), ("unit", rare, |p| p.parts.as_ref().is_some_and(|p| p.unit_menu.is_some())),
    ];
    for (step, name, is) in menus {
        // Only PoE 1's maps are of a kind.
        if poe2 && step == "map=kinds" { continue }
        let mut o = open(game, &item(game, name), empty(), |p, _| p, cx);
        o.step(step);
        // PoE 2's farming buttons are the saved ones alone.
        if step == "map=save=Mine" { o.step("map=farm-menu=Mine") }
        o.shuts_beside(&format!("{game:?} {step}"), is);
    }
    let o = open(game, &item(game, rare), empty(), |p, _| p, cx);
    let at = gpui::point(gpui::px(40.), gpui::px(40.));
    o.panel.update(o.cx, |p, cx| p.open_name_menu(&crate::item_menu::Named::Item("Mageblood".into()), at, cx));
    o.shuts_beside("an item's own menu", |p| p.item_menu.is_some());
    let o = open(game, &item(game, map), empty(), |p, _| p, cx);
    o.panel.update(o.cx, |p, cx| { p.maps.menu = Some(crate::maps::MapMenu::Profiles(at)); cx.notify() });
    o.shuts_beside("a map's menu", |p| p.maps.menu.is_some());
}

#[gpui::test]
fn every_menu_shuts_alone_poe1(cx: &mut TestAppContext) {
    every_menu_shuts_alone(Game::Poe1, cx);
    let mut o = open(Game::Poe1, &item(Game::Poe1, "unique-forbidden-flame-unnatural-strength"), empty(), |p, _| p, cx);
    o.until("the classes", |p, _| p.has_classes());
    o.panel.update(o.cx, |p, cx| { p.picking.class_open = true; cx.notify() });
    o.shuts_beside("the list of classes", |p| p.picking.class_open);
}

/// A press elsewhere in the check shuts a list too, not only one on the empty screen.
#[gpui::test]
fn a_press_in_the_check_shuts_its_lists(cx: &mut TestAppContext) {
    type Is = fn(&mut Open) -> bool;
    let picks: Is = |o| o.cx.debug_bounds("pick-list").is_some();
    let types: Is = |o| o.panel.read_with(o.cx, |p, _| p.cluster.is_some());
    let typing: Is = |o| o.cx.update(|w, cx| w.focused(cx).is_some());
    let replace: Is = |o| o.cx.debug_bounds("replace-list").is_some();
    let reward: Is = |o| o.panel.read_with(o.cx, |p, _| p.maps.reward.is_some());
    let lists: [(Game, &str, &[&str], Is); 6] = [
        (Game::Poe2, "pickers/poe2/megalomaniac", &["pick-type="], picks), (Game::Poe2, "pickers/poe2/megalomaniac", &["tooltip", "pick-type="], picks),
        (Game::Poe1, "items/rare-cluster-large", &["cluster"], types), (Game::Poe1, "items/rare-ring", &["type=maximum Life"], typing),
        (Game::Poe1, "items/rare-ring", &["save", "save-list"], replace), (Game::Poe1, "items/map-valdo", &["map=reward"], reward),
    ];
    for (game, file, steps, is) in lists {
        let text = std::fs::read_to_string(fixtures().join(format!("{file}.txt"))).unwrap();
        let shelf: crate::Searches = std::rc::Rc::new(|edit, _| { edit(&mut serde_json::json!({ "entries": [{ "id": 3, "name": "Other", "url": "https://www.pathofexile.com/trade/search/Standard/x", "category": "" }] })); });
        let mut o = open(game, &text, empty(), move |p, cx| p.with_searches(shelf, cx), cx);
        o.cx.simulate_resize(gpui::size(gpui::px(700.), gpui::px(1400.)));
        o.cx.update(|w, _| w.activate_window());
        for s in steps { o.step(s) }
        o.cx.run_until_parked();
        assert!(is(&mut o), "{file} {steps:?} is open");
        let at = o.cx.debug_bounds("filters").expect("the item").origin + gpui::point(gpui::px(2.), gpui::px(2.));
        o.cx.simulate_mouse_move(at, None, gpui::Modifiers::none());
        o.cx.simulate_click(at, gpui::Modifiers::none());
        o.cx.run_until_parked();
        assert!(!is(&mut o), "{file} {steps:?} is still open");
    }
}

/// A second click on what opened a menu shuts it, and a third opens it again.
fn a_second_click_shuts(game: Game, cx: &mut TestAppContext) {
    use super::tooltip::{click, draw, place, styled};
    type Is = fn(&Panel) -> bool;
    let name = if game == Game::Poe2 { "RareItem" } else { "rare-ring" };
    let buttons: [(&str, bool, Is); 5] = [
        ("look", false, |p| !p.frame_shut()), ("league", false, |p| !p.frame_shut()),
        ("look", true, |p| !p.frame_shut()), ("rarity-arrow", true, |p| p.tooltip.pop.is_some()), ("tip-add-button", true, |p| p.tooltip.pop.is_some()),
    ];
    for (button, tooltip, is) in buttons {
        let mut o = if tooltip { styled(game, name, cx) } else { open(game, &item(game, name), empty(), |p, _| p, cx) };
        // The list of leagues comes with its step; the clicks are what counts here.
        if button == "league" { o.step("league"); o.panel.update(o.cx, |p, cx| { p.frame.shut(); cx.notify() }) }
        draw(&mut o);
        for (n, want) in [true, false, true].into_iter().enumerate() {
            let at = place(&mut o, button).center();
            click(&mut o, at, gpui::MouseButton::Left);
            assert_eq!(o.panel.read_with(o.cx, |p, _| is(p)), want, "{game:?} {button}, in the tooltip look: {tooltip}, click {}", n + 1);
        }
    }
}
#[gpui::test]
fn a_second_click_shuts_poe1(cx: &mut TestAppContext) { a_second_click_shuts(Game::Poe1, cx) }
#[gpui::test]
fn a_second_click_shuts_poe2(cx: &mut TestAppContext) { a_second_click_shuts(Game::Poe2, cx) }
