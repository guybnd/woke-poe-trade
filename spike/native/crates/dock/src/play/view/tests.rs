use super::*;
use super::hovered::AWAY;
use gpui::{Modifiers, ScrollDelta, ScrollEvent, TestAppContext};
use serde_json::json;
use std::prelude::v1::test;
use woke_settings::{Book, Game, Settings};

fn comes_back(game: Game, cx: &mut TestAppContext) {
    let settings = Rc::new(RefCell::new(Settings::new(game, Book::of(game).default.clone())));
    let (play, cx) = cx.add_window_view(|_, cx| Play::new(settings, 0., cx));
    let wrong = |text: Option<&str>, cx: &mut gpui::VisualTestContext| {
        play.update(cx, |p, cx| { p.state(true, false, false, cx); p.tell("toolkit", "problem", &json!({ "key": "client-log", "text": text }), cx) });
        cx.run_until_parked();
        play.read_with(cx, |p, _| (p.row.get().size.width > px(0.), p.unseen))
    };
    for _ in 0..3 {
        assert_eq!(wrong(Some("Not found"), cx), (true, false), "{game:?}: its icon is drawn, and seen");
        // It went with the mouse still on it.
        play.update(cx, |p, cx| p.mouse_over(&[Spot::Icon("toolkit").number()], cx));
        assert!(!wrong(None, cx).0);
    }
}
/// The row as a hand uses it, at three sizes: an icon dragged past another, Ctrl and the wheel, and the three signs.
#[gpui::test]
fn the_row_by_hand(cx: &mut TestAppContext) {
    cx.update(super::dressed);
    for (game, size) in [Game::Poe1, Game::Poe2].into_iter().flat_map(|g| ["s", "m", "xxl"].map(|s| (g, s))) {
        let mut book = Book::of(game).default.clone();
        book["woke"]["setupDone"] = json!(true);
        book["woke"]["dock"] = json!({ "x": 50, "y": 60, "centred": true, "size": size });
        let settings = Rc::new(RefCell::new(Settings::new(game, book)));
        let kept = settings.clone();
        let (play, cx) = cx.add_window_view(|_, cx| Play::new(settings, 0., cx));
        let said = Rc::new(RefCell::new(vec![]));
        let to = said.clone();
        cx.update(|_, cx| cx.subscribe(&play, move |_, e: &PlayEvent, _| match e { PlayEvent::Settings(p) => to.borrow_mut().push(p.to_string()), PlayEvent::Open(_) => to.borrow_mut().push("window".into()), _ => {} }).detach());
        let icons = json!({ "icons": [{ "id": "trade", "title": "Trades", "show": true, "wmId": 4 }, { "id": "boss-runs", "title": "Boss Runs", "show": true }, { "id": "market", "title": "Market Movers", "show": true }] });
        play.update(cx, |p, cx| { p.state(true, false, false, cx); p.from_page(icons, cx) });
        let settle = |cx: &mut gpui::VisualTestContext| for _ in 0..3 { cx.update(|w, _| w.refresh()); cx.run_until_parked() };
        settle(cx);
        let at = |id: &str, cx: &mut gpui::VisualTestContext| play.read_with(cx, |p, _| p.icons.borrow()[id]);
        let playing = at("trade", cx);
        play.update(cx, |p, cx| p.state(true, true, false, cx));
        settle(cx);
        assert_eq!(playing, at("trade", cx), "{game:?} {size}: the icons stay where they are as the overlay opens");
        let z = play.read_with(cx, |p, _| p.row_zoom());
        assert!((playing.size.width - px(SLOT * z)).abs() < px(1.), "{game:?} {size}: {:?}", playing.size);
        let order = |cx: &mut gpui::VisualTestContext| play.read_with(cx, |p, _| p.core.groups().iter().map(|g| g.host.id).filter(|i| *i != "whats-new").collect::<Vec<_>>());

        // Past the middle of the last one, step by step.
        let (from, last) = (at("trade", cx).center(), at("market", cx).center());
        cx.simulate_mouse_move(from, None, Modifiers::none());
        cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
        for i in 1..=8 { cx.simulate_mouse_move(point(from.x + (last.x + px(4.) - from.x) * (i as f32 / 8.), from.y), Some(MouseButton::Left), Modifiers::none()); settle(cx) }
        cx.simulate_mouse_up(point(last.x + px(4.), from.y), MouseButton::Left, Modifiers::none());
        settle(cx);
        assert_eq!(order(cx), ["boss-runs", "market", "trade"], "{game:?} {size}");
        assert!(said.borrow().is_empty(), "{game:?} {size}: the end of a drag is no click");
        let now = at("trade", cx).center();
        cx.simulate_click(now, Modifiers::none());
        assert_eq!(said.take(), ["window"], "{game:?} {size}: a click still is one");

        // The signs: plus in the row, bell and gear after it.
        let row = play.read_with(cx, |p, _| p.row.get());
        let sign = |along: f32| point(row.right() + px(along * z), row.top() + px(15. * z));
        cx.simulate_click(sign(-8.), Modifiers::none());
        settle(cx);
        assert_eq!(play.read_with(cx, |p, _| p.sheet.map(|s| s.what)), Some(sheets::What::Icons), "{game:?} {size}: the plus");
        assert!(play.update(cx, |p, cx| p.escape(cx)));
        settle(cx);
        cx.simulate_click(sign(GAP + 11.), Modifiers::none());
        assert!(play.read_with(cx, |p, _| p.core.silent().is_some()), "{game:?} {size}: the bell");
        cx.simulate_click(sign(GAP * 2. + 22. + 8.), Modifiers::none());
        settle(cx);
        let sheet = play.read_with(cx, |p, _| p.sheet.unwrap());
        assert_eq!(sheet.what, sheets::What::Switches, "{game:?} {size}: the gear");
        // "All settings" is its last line, just over the gear.
        cx.simulate_click(point(sheet.by.center().x, sheet.by.top() - px(GAP + THIN + 8. + 12.)), Modifiers::none());
        settle(cx);
        assert_eq!(said.take(), ["Icon Row"], "{game:?} {size}");
        assert!(play.read_with(cx, |p, _| p.sheet.is_none()));

        // A step smaller, from between two icons too.
        let gap = at("boss-runs", cx);
        let turn = |y: f32, control: bool, cx: &mut gpui::VisualTestContext| { cx.simulate_event(ScrollEvent { position: point(gap.right() + px(GAP * z / 2.), gap.center().y), delta: ScrollDelta::Pixels(point(px(0.), px(y))), modifiers: Modifiers { control, ..Default::default() }, ..Default::default() }); settle(cx) };
        turn(-16., false, cx);
        assert_eq!(Row::of(&kept.borrow()).size(), size, "the wheel alone does nothing");
        turn(-16., true, cx);
        assert_eq!(Row::of(&kept.borrow()).size(), match size { "s" | "m" => "s", _ => "xl" }, "{game:?}");
    }
}
#[gpui::test]
fn an_icon_that_comes_back_is_seen_poe1(cx: &mut TestAppContext) { comes_back(Game::Poe1, cx) }

/// A name cut short shows whole on hover, one that fits shows nothing.
#[gpui::test]
fn a_cut_name_shows_whole(cx: &mut TestAppContext) {
    cx.update(super::dressed);
    struct Names;
    impl Render for Names {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().size_full().flex().flex_col()
                .child(div().w(px(60.)).h(px(20.)).child(whole("cut", "Orb of Unravelling and more")))
                .child(div().w(px(600.)).h(px(20.)).child(whole("fits", "Orb")))
        }
    }
    let (_, cx) = cx.add_window_view(|_, _| Names);
    for (y, shows) in [(10., true), (30., false)] {
        cx.simulate_mouse_move(point(px(5.), px(y)), None, Modifiers::default());
        cx.executor().advance_clock(Duration::from_secs(2));
        cx.run_until_parked();
        assert_eq!(cx.debug_bounds("tip").is_some(), shows, "at {y}");
    }
}
/// A right click, its menu's Pin, and the half-moon by a click and the keys, as a hand does it.
#[gpui::test]
fn pinned_and_faded_by_hand(cx: &mut TestAppContext) {
    for game in [Game::Poe1, Game::Poe2] {
        let mut book = Book::of(game).default.clone();
        book["woke"]["seenNews"] = json!([]);
        book["woke"]["setupDone"] = json!(true);
        let settings = Rc::new(RefCell::new(Settings::new(game, book)));
        woke_ui::places::on();
        let (play, cx) = cx.add_window_view(|_, cx| { let mut p = Play::new(settings, 0., cx); p.tell_where(); p });
        let last = Rc::new(RefCell::new(Value::Null));
        let kept = last.clone();
        cx.update(|_, cx| cx.subscribe(&play, move |_, e: &PlayEvent, _| if let PlayEvent::Where(v) = e { *kept.borrow_mut() = serde_json::from_str(v).unwrap() }).detach());
        play.update(cx, |p, cx| p.state(true, true, false, cx));
        // In the window's own pixels: the icons' and cards' by `dock where`, the rest by `overlay where`.
        let find = |name: &str, cx: &mut gpui::VisualTestContext| {
            for _ in 0..3 { woke_ui::places::taken(); cx.update(|w, _| w.refresh()); cx.run_until_parked() }
            let z = cx.update(|w, _| w.scale_factor());
            let mine: Vec<(String, [i32; 4])> = serde_json::from_value(last.borrow()["areas"].clone()).unwrap();
            let all: Vec<_> = mine.into_iter().chain(woke_ui::places::taken().concat()).collect();
            let b = all.iter().find(|a| a.0 == name).unwrap_or_else(|| panic!("{game:?}: no {name} in {all:?}")).1.map(|v| v as f32 / z);
            point(px(b[0] + b[2] / 2.), px(b[1] + b[3] / 2.))
        };
        let press = |name: &str, button: MouseButton, cx: &mut gpui::VisualTestContext| {
            let at = find(name, cx);
            cx.simulate_mouse_move(at, None, Modifiers::none());
            cx.simulate_mouse_down(at, button, Modifiers::none());
            cx.simulate_mouse_up(at, button, Modifiers::none());
            cx.executor().advance_clock(Duration::from_secs(1));
            cx.run_until_parked();
        };
        press("icon whats-new", MouseButton::Right, cx);
        press("pin-card", MouseButton::Left, cx);
        press("pin-fade", MouseButton::Left, cx);
        let level = |cx: &mut gpui::VisualTestContext| play.read_with(cx, |p, _| (p.core.slider, p.core.pin_level("whats-new")));
        assert_eq!(level(cx).0, Some("whats-new"), "{game:?}: its slider");
        find(&format!("{}%", level(cx).1), cx);
    }
}
#[gpui::test]
fn a_long_line_of_the_shelf_shows_whole(cx: &mut TestAppContext) {
    cx.update(super::dressed);
    const LONG: &str = "Buyer_two wants Headhunter Leather Belt of the very long name that no line of the shelf has room for, 5 chaos";
    for (game, zoom) in [Game::Poe1, Game::Poe2].into_iter().flat_map(|g| [0.75, 1., 1.33].map(|z| (g, z))) {
        let mut book = Book::of(game).default.clone();
        book["woke"]["setupDone"] = json!(true);
        book["woke"]["seenNews"] = json!([]);
        let settings = Rc::new(RefCell::new(Settings::new(game, book)));
        woke_ui::places::on();
        // On a big screen all of it is drawn bigger, on a small one smaller.
        struct Zoomed(Entity<Play>, f32);
        impl Render for Zoomed { fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement { div().size_full().child(woke_ui::look::window(self.1, self.0.clone())) } }
        let (at, cx) = cx.add_window_view(|_, cx| Zoomed(cx.new(|cx| Play::new(settings, 0., cx)), zoom));
        let play = at.read_with(cx, |z, _| z.0.clone());
        play.update(cx, |p, cx| { p.state(true, true, false, cx); p.with(cx, |c| c.peek("whats-new", "x", LONG, None)) });
        for _ in 0..3 { woke_ui::places::taken(); cx.update(|w, _| w.refresh()); cx.run_until_parked() }
        let z = cx.update(|w, _| w.scale_factor());
        let [_, words] = woke_ui::places::taken();
        let b = words.iter().find(|w| w.0 == LONG).unwrap_or_else(|| panic!("{game:?}: {words:?}")).1.map(|v| v as f32 / z);
        cx.simulate_mouse_move(point(px(b[0] + b[2] / 2.), px(b[1] + b[3] / 2.)), None, Modifiers::none());
        cx.executor().advance_clock(Duration::from_secs(2));
        cx.run_until_parked();
        assert!(cx.debug_bounds("tip").is_some(), "{game:?}: at {b:?}, zoom {zoom}");
    }
}
/// The dock with a window over all of it, drawn after it, that counts its clicks.
struct Under(Entity<Play>, Rc<Cell<u32>>);
impl Render for Under {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let hit = self.1.clone();
        div().size_full().child(self.0.clone()).child(div().id("window").absolute().inset_0().occlude().on_any_mouse_down(move |_, _, _| hit.set(hit.get() + 1)))
    }
}
fn under_a_window(game: Game, active: bool, place: Value, cx: &mut TestAppContext) -> (Entity<Play>, Rc<Cell<u32>>, &mut gpui::VisualTestContext) {
    let mut book = Book::of(game).default.clone();
    book["woke"]["setupDone"] = json!(true);
    book["woke"]["seenNews"] = json!([]);
    if !place.is_null() { book["woke"]["dock"] = place }
    let settings = Rc::new(RefCell::new(Settings::new(game, book)));
    let hit = Rc::new(Cell::new(0));
    let seen = hit.clone();
    let (at, cx) = cx.add_window_view(|_, cx| Under(cx.new(|cx| Play::new(settings, 0., cx)), seen));
    let play = at.read_with(cx, |u, _| u.0.clone());
    play.update(cx, |p, cx| p.state(true, active, false, cx));
    (play, hit, cx)
}
fn frames(cx: &mut gpui::VisualTestContext) { for _ in 0..3 { cx.update(|w, _| w.refresh()); cx.run_until_parked() } }

/// A window covers the icons and their lines while the overlay is open; over the game, and with an icon's card open, they are on top.
#[gpui::test]
fn a_window_covers_the_row(cx: &mut TestAppContext) {
    for game in [Game::Poe1, Game::Poe2] {
        // The overlay open, an icon's card open, who gets the click.
        for (active, card, window) in [(true, false, true), (true, true, false), (false, false, false)] {
            let (play, hit, cx) = under_a_window(game, active, Value::Null, cx);
            play.update(cx, |p, cx| p.with(cx, |c| { c.peek("whats-new", "x", "Buyer wants a Divine Orb", None); if card { c.show_card("whats-new") } }));
            frames(cx);
            let (line, icon) = play.read_with(cx, |p, _| { assert_eq!(p.core.busy(), card); (p.shelf.get(), p.icons.borrow()["whats-new"]) });
            assert!(line.size.width > px(0.), "{game:?}: the line is there");
            // The line's own button at its right end, then the icon.
            for (what, at) in [("line", point(line.right() - px(14.), line.bottom() - px(13.))), ("icon", icon.center())] {
                hit.set(0);
                cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
                assert_eq!(hit.get() == 1, window, "{game:?}: {what}, overlay open {active}, card open {card}");
            }
        }
    }
}
/// The words of a line open its icon's card, and the click is ours over the game too.
#[gpui::test]
fn a_click_on_a_line_opens_its_card(cx: &mut TestAppContext) {
    for game in [Game::Poe1, Game::Poe2] {
        let (play, hit, cx) = under_a_window(game, false, Value::Null, cx);
        play.update(cx, |p, cx| p.with(cx, |c| c.peek("whats-new", "x", "Buyer wants a Divine Orb", None)));
        frames(cx);
        let line = play.read_with(cx, |p, _| p.shelf.get());
        cx.simulate_click(line.center(), Modifiers::none());
        assert!(play.read_with(cx, |p, _| p.core.is_open("whats-new")), "{game:?}");
        assert_eq!(hit.get(), 0, "{game:?}: the game under it got it");
    }
}
/// What is over the windows is told, for the pages in them to make room; what is under them isn't, a card held open with it.
#[gpui::test]
fn what_is_over_the_windows_is_told(cx: &mut TestAppContext) {
    for game in [Game::Poe1, Game::Poe2] {
        let (play, hit, cx) = under_a_window(game, true, Value::Null, cx);
        let told = Rc::new(Cell::new(0));
        let kept = told.clone();
        cx.update(|_, cx| cx.subscribe(&play, move |_, e: &PlayEvent, _| if matches!(e, PlayEvent::Front) { kept.set(kept.get() + 1) }).detach());
        play.update(cx, |p, cx| p.with(cx, |c| { c.peek("whats-new", "x", "Buyer wants a Divine Orb", None); c.hold("whats-new"); c.close() }));
        frames(cx);
        let card = |cx: &mut gpui::VisualTestContext| play.read_with(cx, |p, _| { assert!(p.core.is_open("whats-new"), "{game:?}: held open"); p.cards.borrow()["whats-new"] });
        let at = card(cx);
        assert!(play.read_with(cx, |p, _| p.front().is_empty() && !p.core.busy()), "{game:?}: nothing is over the windows");
        cx.simulate_mouse_down(at.center(), MouseButton::Left, Modifiers::none());
        assert_eq!(hit.get(), 1, "{game:?}: the held card is under the window, with its icon");
        play.update(cx, |p, cx| p.with(cx, |c| c.show_card("whats-new")));
        frames(cx);
        let at = card(cx);
        let (front, line, icon) = play.read_with(cx, |p, _| (p.front().to_vec(), p.shelf.get(), p.icons.borrow()["whats-new"]));
        for (what, b) in [("card", at), ("line", line), ("icon", icon)] {
            assert!(front.iter().any(|f| f.contains(&b.origin) && f.contains(&(b.bottom_right() - point(px(1.), px(1.))))), "{game:?}: the {what} is over them: {b:?} in {front:?}");
        }
        assert!(told.get() > 0);
        let was = told.get();
        frames(cx);
        assert_eq!(told.get(), was, "{game:?}: told once");
        // The press left the mouse on the card.
        cx.simulate_mouse_move(point(px(1.), px(1.)), None, Modifiers::none());
        play.update(cx, |p, cx| p.with(cx, |c| c.close()));
        frames(cx);
        assert!(play.read_with(cx, |p, _| p.front().is_empty()) && told.get() > was, "{game:?}: and that it went");
    }
}
/// From a card straight onto a page in a window: the card shuts, and makes no hole in it any more. Back on it in time, it stays.
#[gpui::test]
fn the_mouse_goes_from_a_card_onto_a_page(cx: &mut TestAppContext) {
    for (game, back) in [Game::Poe1, Game::Poe2].into_iter().flat_map(|g| [(g, false), (g, true)]) {
        let (play, _, cx) = under_a_window(game, true, Value::Null, cx);
        play.update(cx, |p, cx| { p.still = Some(1000.); p.with(cx, |c| { c.peek("whats-new", "x", "Buyer wants a Divine Orb", None); c.show_card("whats-new") }) });
        frames(cx);
        let card = play.read_with(cx, |p, _| p.cards.borrow()["whats-new"]);
        let on = |cx: &mut gpui::VisualTestContext| play.read_with(cx, |p, _| p.core.is_over(Spot::Card("whats-new")));
        cx.simulate_mouse_move(card.center(), None, Modifiers::none());
        assert!(on(cx), "{game:?}: the mouse is on the card");
        play.update(cx, |p, cx| p.mouse_gone(cx));
        frames(cx);
        assert!(!on(cx));
        if back { cx.simulate_mouse_move(card.center() + point(px(3.), px(3.)), None, Modifiers::none()); assert!(on(cx), "{game:?}: and is on it again") }
        play.update(cx, |p, cx| { p.still = Some(2000.); p.with(cx, |c| c.tick(2000.)) });
        frames(cx);
        assert!(play.read_with(cx, |p, _| (p.core.is_open("whats-new"), p.front().is_empty()) == (back, !back)), "{game:?}, back on it {back}");
    }
}
/// The right-click menu of something in a card lies over that card, and takes the clicks there.
#[gpui::test]
fn a_cards_own_menu_is_above_it(cx: &mut TestAppContext) {
    for (game, active) in [Game::Poe1, Game::Poe2].into_iter().flat_map(|g| [(g, true), (g, false)]) {
        let (play, hit, cx) = under_a_window(game, active, Value::Null, cx);
        let page = json!({ "icons": [{ "id": "trade", "title": "Trades", "show": true, "card": { "h": 200, "parts": [] } }], "menu": { "id": "trade", "card": { "w": 100, "h": 50, "parts": [] } } });
        play.update(cx, |p, cx| { p.with(cx, |c| c.show_card("trade")); p.from_page(page, cx) });
        frames(cx);
        // Opened in the middle of the card.
        let card = play.read_with(cx, |p, _| p.cards.borrow()["trade"]);
        play.update(cx, |p, cx| { p.press_at = card.center(); cx.notify() });
        frames(cx);
        let on = |cx: &mut gpui::VisualTestContext, s: Spot| play.read_with(cx, |p, _| p.core.is_over(s));
        cx.simulate_mouse_move(card.center() + point(px(10.), px(10.)), None, Modifiers::none());
        // While you play the game's side says what the mouse is on, by the areas.
        if active { assert!(on(cx, Spot::Popup) && !on(cx, Spot::Card("trade")), "{game:?}: the menu has the mouse, not the card under it") }
        cx.simulate_mouse_down(card.center() + point(px(10.), px(10.)), MouseButton::Left, Modifiers::none());
        assert!(hit.get() == 0 && play.read_with(cx, |p, _| p.core.item_menu.is_some()), "{game:?}: pressed on it, it stays");
    }
}
/// A card hangs at its icon wherever the row is, from the first frame it can be seen in, and goes with it.
#[gpui::test]
fn a_card_hangs_at_its_icon(cx: &mut TestAppContext) {
    for (x, y, vertical) in [(5., 5., false), (90., 80., true)] {
        let (play, _, cx) = under_a_window(Game::Poe1, true, json!({ "x": x, "y": y, "vertical": vertical }), cx);
        play.update(cx, |p, cx| { p.with(cx, |c| c.show_card("toolkit")); p.tell("toolkit", "problem", &json!({ "key": "client-log", "text": "Not found" }), cx) });
        let look = |cx: &mut gpui::VisualTestContext| { frames(cx); play.read_with(cx, |p, _| (p.icons.borrow()["toolkit"], p.cards.borrow()["toolkit"])) };
        let by = |(i, c): (Bounds<Pixels>, Bounds<Pixels>)| {
            let near = |a: Pixels, b: Pixels| (a - b).abs() < px(1.);
            if vertical { (near(c.left(), i.right() + px(GAP)) || near(c.right(), i.left() - px(GAP))) && (near(c.top(), i.top()) || near(c.bottom(), i.bottom())) }
            else { (near(c.top(), i.bottom() + px(GAP)) || near(c.bottom(), i.top() - px(GAP))) && (near(c.left(), i.left()) || near(c.right(), i.right())) }
        };
        let was = look(cx);
        assert!(by(was), "at {x} {y} {vertical}: {was:?}");
        play.update(cx, |p, cx| p.with(cx, |c| c.world.change(|s| s.value["woke"]["dock"]["y"] = json!(y - 4.))));
        let now = look(cx);
        assert!(by(now) && now.0 != was.0, "at {x} {y} {vertical}: {now:?}");
    }
}
/// Over the game an Undo takes its click whoever's note it is; the rest of the note, and one without it, lets clicks through.
#[gpui::test]
fn an_undo_over_the_game_takes_its_click(cx: &mut TestAppContext) {
    for game in [Game::Poe1, Game::Poe2] {
        for (undo, ours) in [(true, false), (true, true), (false, false)] {
            let settings = Rc::new(RefCell::new(Settings::new(game, Book::of(game).default.clone())));
            let (play, cx) = cx.add_window_view(|_, cx| Play::new(settings, 0., cx));
            play.update(cx, |p, cx| {
                p.state(true, false, false, cx);
                p.with(cx, |c| {
                    if ours { c.icon_note("trade", "Trades turned off".into(), super::super::notes::Back::Module("x".into())) } else { c.say_note("Removed Maps, all of it".into(), 9000., Place::Foot, undo.then_some(super::super::notes::Own::Scan)) }
                });
            });
            for _ in 0..3 { cx.update(|w, _| w.refresh()); cx.run_until_parked() }
            let takes: Vec<_> = play.read_with(cx, |p, _| p.areas.borrow().iter().filter(|a| a.takes).map(|a| a.rect.size.width.0).collect());
            let z = cx.update(|w, _| w.scale_factor());
            match (undo, ours) {
                (false, _) => assert!(takes.is_empty(), "{game:?}: {takes:?}"),
                // The whole note, as with every icon's own.
                (_, true) => assert!(takes.len() == 1 && takes[0] as f32 / z > 80., "{game:?}: {takes:?}"),
                _ => assert!(takes.len() == 1 && takes[0] as f32 / z < 60., "{game:?}: only the word, {takes:?}"),
            }
        }
    }
}
/// The overlay opens with the mouse already on an icon: its card opens as it does today, without leaving first.
fn opened_under_the_mouse(game: Game, cx: &mut TestAppContext) {
    let settings = Rc::new(RefCell::new(Settings::new(game, Book::of(game).default.clone())));
    let (play, cx) = cx.add_window_view(|_, cx| Play::new(settings, 0., cx));
    play.update(cx, |p, cx| { p.state(true, false, false, cx); p.from_page(json!({ "icons": [{ "id": "boss-runs", "title": "Boss Runs", "show": true, "card": { "h": 200, "parts": [] } }] }), cx) });
    for _ in 0..3 { cx.update(|w, _| w.refresh()); cx.run_until_parked() }
    let icon = Spot::Icon("boss-runs");
    let at = play.read_with(cx, |p, _| p.icons.borrow()["boss-runs"].center());
    // While you play the game side says so, and the overlay's window is handed the move.
    play.update(cx, |p, cx| p.mouse_over(&[icon.number()], cx));
    cx.simulate_mouse_move(at, None, Modifiers::none());
    play.update(cx, |p, cx| p.state(true, true, false, cx));
    cx.run_until_parked();
    assert!(!play.read_with(cx, |p, _| p.core.is_over(icon)), "{game:?}: opened, it knows of no mouse yet");
    // The one it hears when it opened (platform/opening.rs, `opened`).
    cx.simulate_mouse_move(at, None, Modifiers::none());
    assert!(play.read_with(cx, |p, _| p.core.is_over(icon)), "{game:?}: the mouse on it is heard");
    play.update(cx, |p, cx| p.with(cx, |c| { let later = c.world.now + 1000.; c.tick(later) }));
    assert!(play.read_with(cx, |p, _| p.core.is_open("boss-runs")), "{game:?}: its card opens");
    // More moves on it change nothing, and off it the card goes.
    cx.simulate_mouse_move(at + point(px(2.), px(2.)), None, Modifiers::none());
    assert!(play.read_with(cx, |p, _| p.core.is_open("boss-runs")));
    cx.simulate_mouse_move(point(px(3.), px(3.)), None, Modifiers::none());
    assert!(!play.read_with(cx, |p, _| p.core.is_over(icon)), "{game:?}: gone from it");
}
#[gpui::test]
fn the_overlay_opens_under_the_mouse_poe1(cx: &mut TestAppContext) { opened_under_the_mouse(Game::Poe1, cx) }
/// Opening a tool from its icon or its card's "Open" line: the card goes at once, and comes back
/// only for a mouse that was elsewhere. `playing`: with the overlay still shut.
fn makes_way(game: Game, playing: bool, by_line: bool, cx: &mut TestAppContext) {
    let why = format!("{game:?}, playing {playing}, by its line {by_line}");
    let settings = Rc::new(RefCell::new(Settings::new(game, Book::of(game).default.clone())));
    woke_ui::places::on();
    let (play, cx) = cx.add_window_view(|_, cx| Play::new(settings, 0., cx));
    let opened = Rc::new(Cell::new(0));
    let count = opened.clone();
    cx.update(|_, cx| cx.subscribe(&play, move |_, e: &PlayEvent, _| if matches!(e, PlayEvent::Open(super::super::look::Window::Own(12))) { count.set(count.get() + 1) }).detach());
    let draw = |cx: &mut gpui::VisualTestContext| for _ in 0..3 { woke_ui::places::taken(); cx.update(|w, _| w.refresh()); cx.run_until_parked() };
    // A click of today's would keep this one open: `pinnable`.
    play.update(cx, |p, cx| { p.state(true, !playing, false, cx); p.from_page(json!({ "icons": [{ "id": "campaign", "title": "Campaign", "show": true, "pinnable": true, "wmId": 12, "card": { "h": 200, "parts": [] } }] }), cx) });
    draw(cx);
    let icon = Spot::Icon("campaign");
    let is_open = |cx: &mut gpui::VisualTestContext| play.read_with(cx, |p, _| p.core.is_open("campaign"));
    // The game side says where the mouse is while you play.
    let mouse = |at: Point<Pixels>, on: &[Spot], cx: &mut gpui::VisualTestContext| {
        let ids: Vec<u32> = on.iter().map(|s| s.number()).collect();
        play.update(cx, |p, cx| p.mouse_over(&ids, cx));
        cx.simulate_mouse_move(at, None, Modifiers::none());
    };
    let later = |cx: &mut gpui::VisualTestContext| { play.update(cx, |p, cx| p.with(cx, |c| { let t = c.world.now + 500.; c.tick(t) })); draw(cx) };
    let at = play.read_with(cx, |p, _| p.icons.borrow()["campaign"].center());
    mouse(at, &[icon], cx);
    later(cx);
    assert!(is_open(cx), "{why}: its card, before");
    let press = if by_line {
        let z = cx.update(|w, _| w.scale_factor());
        let all = woke_ui::places::taken().concat();
        let b = all.iter().find(|a| a.0 == "open").unwrap_or_else(|| panic!("{why}: {all:?}")).1.map(|v| v as f32 / z);
        let at = point(px(b[0] + b[2] / 2.), px(b[1] + b[3] / 2.));
        mouse(at, &[Spot::Card("campaign")], cx);
        at
    } else { at };
    cx.simulate_mouse_down(press, MouseButton::Left, Modifiers::none());
    if by_line { cx.simulate_mouse_up(press, MouseButton::Left, Modifiers::none()) }
    assert!(by_line || !playing || opened.get() == 1, "{why}: with the button down");
    if playing {
        // The areas are gone for a moment before the overlay is up.
        play.update(cx, |p, cx| { p.mouse_over(&[], cx); p.mouse_over(&[icon.number()], cx); p.state(true, true, false, cx) });
    }
    if !by_line { cx.simulate_mouse_up(press, MouseButton::Left, Modifiers::none()) }
    assert_eq!((opened.get(), is_open(cx)), (1, false), "{why}: opened once, and the card gone at once");
    for by in [0., 1., 2.] {
        cx.simulate_mouse_move(press + point(px(by), px(0.)), None, Modifiers::none());
        later(cx);
        assert!(!is_open(cx), "{why}: it stays away");
    }
    cx.simulate_mouse_move(point(px(3.), px(3.)), None, Modifiers::none());
    later(cx);
    cx.simulate_mouse_move(at, None, Modifiers::none());
    later(cx);
    assert!(is_open(cx), "{why}: back for a mouse that comes again");
    // One pinned was asked for.
    play.update(cx, |p, cx| p.with(cx, |c| { c.pin("campaign", None); c.click("campaign") }));
    assert_eq!((opened.get(), play.read_with(cx, |p, _| p.core.pins.has("campaign"))), (2, true), "{why}: its pin stays");
}
#[gpui::test]
fn a_card_makes_way_for_its_window_poe1(cx: &mut TestAppContext) { for (playing, line) in [(true, false), (true, true), (false, false), (false, true)] { makes_way(Game::Poe1, playing, line, cx) } }
fn in_a_card(game: Game, cx: &mut TestAppContext) {
    let settings = Rc::new(RefCell::new(Settings::new(game, Book::of(game).default.clone())));
    let (play, cx) = cx.add_window_view(|_, cx| Play::new(settings, 0., cx));
    let said = Rc::new(RefCell::new(Vec::<Value>::new()));
    let all = said.clone();
    cx.update(|_, cx| cx.subscribe(&play, move |_, e: &PlayEvent, _| if let PlayEvent::Page(v) = e { all.borrow_mut().push(v.clone()) }).detach());
    let take = |what: &str| said.borrow_mut().extract_if(.., |v| v["do"] == what).collect::<Vec<_>>();
    let page = |tall: u32, more: Value| {
        let mut all = json!({ "icons": [{ "id": "campaign", "title": "Campaign", "show": true, "pinnable": true, "card": { "h": tall, "parts": [
            { "k": "wheel", "r": [0, 0, 320, 60] }, { "k": "hit", "r": [10, 70, 200, 20], "n": 3, "over": true, "still": true }] } }] });
        all.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        all
    };
    let show = |all: Value, cx: &mut gpui::VisualTestContext| { play.update(cx, |p, cx| p.from_page(all, cx)); for _ in 0..3 { cx.update(|w, _| w.refresh()); cx.run_until_parked() } };
    play.update(cx, |p, cx| p.state(true, true, false, cx));
    show(page(200, json!({})), cx);
    play.update(cx, |p, cx| p.with(cx, |c| c.click("campaign")));
    show(page(200, json!({ "x": 1 })), cx);
    let card = play.read_with(cx, |p, _| p.scroll(Spot::Card("campaign")).bounds());
    // The body starts under the card's own head.
    let head = card.size.height - px(200.);
    let on = |x: f32, y: f32| point(card.left() + px(x), card.top() + head + px(y));
    let turn = |at: Point<Pixels>, y: f32, cx: &mut gpui::VisualTestContext| { cx.simulate_event(ScrollEvent { position: at, delta: ScrollDelta::Pixels(point(px(0.), px(y))), ..Default::default() }); cx.run_until_parked() };

    // The wheel over the steps is the icon's; a card taller than its frame scrolls.
    cx.simulate_mouse_move(on(20., 20.), None, Modifiers::none());
    turn(on(20., 20.), -30., cx);
    assert_eq!(take("wheel").iter().map(|v| v["arg"].clone()).collect::<Vec<_>>(), [json!("1")], "{game:?}");
    show(page(4000, json!({})), cx);
    turn(on(20., 20.), -30., cx);
    assert!(take("wheel").is_empty(), "{game:?}: it scrolled");
    turn(on(20., 20.), 9000., cx);
    show(page(200, json!({ "x": 2 })), cx);

    // Right button: the page hears where, and its menu comes up there and takes the mouse.
    let at = on(30., 80.);
    cx.simulate_mouse_down(at, MouseButton::Right, Modifiers::none());
    cx.run_until_parked();
    let right = take("right");
    assert_eq!((right.len(), &right[0]["id"], right[0]["at"][2].as_f64(), right[0]["at"][3].as_f64()), (1, &json!("campaign"), Some(30.), Some(80.)), "{game:?}");
    let menu = json!({ "menu": { "id": "campaign", "card": { "w": 150, "h": 60, "parts": [{ "k": "hit", "r": [0, 0, 150, 30], "n": 9 }] } } });
    show(page(200, menu.clone()), cx);
    play.read_with(cx, |p, _| assert!(p.areas.borrow().iter().any(|a| a.id == Spot::Popup.number() && a.takes), "{game:?}"));
    take("click");
    cx.simulate_mouse_move(at + point(px(5.), px(5.)), None, Modifiers::none());
    cx.simulate_click(at + point(px(5.), px(5.)), Modifiers::none());
    cx.run_until_parked();
    assert_eq!(take("click").iter().map(|v| v["arg"].clone()).collect::<Vec<_>>(), [json!("9")], "{game:?}");
    // A press beside it shuts it, and does nothing else.
    cx.simulate_click(on(20., 20.), Modifiers::none());
    cx.run_until_parked();
    assert_eq!((take("menu-shut").len(), take("click").len()), (1, 0), "{game:?}");
    assert!(play.read_with(cx, |p, _| p.core.item_menu.is_none() && p.core.is_open("campaign")));
    show(page(200, json!({})), cx);

    // A gem's tooltip: the wheel turns its level, until its last.
    let tip = |held: bool, level: u32| json!({ "tip": { "id": "campaign", "n": 3, "held": held, "level": [level, 1, 20], "card": { "w": 200, "h": 80, "parts": [{ "k": "hit", "r": [0, 0, 200, 20], "n": 12, "over": true }] },
        "words": if held { json!([{ "r": [10, 5, 40, 12], "card": { "w": 100, "h": 40, "parts": [] } }]) } else { json!([]) } } });
    cx.simulate_mouse_move(on(20., 82.), None, Modifiers::none());
    cx.run_until_parked();
    show(page(200, tip(false, 19)), cx);
    turn(on(20., 82.), 30., cx);
    assert_eq!(take("level").iter().map(|v| (v["arg"].clone(), v["key"].clone())).collect::<Vec<_>>(), [(json!("3"), json!("-1"))], "{game:?}");
    show(page(200, tip(false, 20)), cx);
    turn(on(20., 82.), 30., cx);
    assert!(take("level").is_empty());

    // Alt keeps it where it is, and the mouse goes into it.
    play.update(cx, |p, cx| p.alt(true, false, cx));
    assert!(take("alt").is_empty(), "with Ctrl it is another key");
    play.update(cx, |p, cx| p.alt(true, true, cx));
    assert_eq!(take("alt").len(), 1);
    show(page(200, tip(true, 20)), cx);
    let kept = play.read_with(cx, |p, _| p.under.as_ref().unwrap().at);
    take("hover");
    cx.simulate_mouse_move(kept + point(px(AWAY + 20.), px(AWAY + 10.)), None, Modifiers::none());
    cx.run_until_parked();
    assert_eq!(take("hover").last().map(|v| v["arg"].clone()), Some(json!("12")), "{game:?}: a word in it");
    assert_eq!(play.read_with(cx, |p, _| p.under.as_ref().unwrap().at), kept);
    // Up again: it goes, as the mouse isn't on its row.
    play.update(cx, |p, cx| p.alt(false, true, cx));
    assert_eq!(take("alt")[0]["on"], json!(false));
    show(page(200, tip(false, 20)), cx);
    assert!(play.read_with(cx, |p, _| p.under.is_none()), "{game:?}");
    // Shut with Alt down: nothing stays held.
    play.update(cx, |p, cx| p.over_part("campaign", 3, true, kept, cx));
    show(page(200, tip(false, 5)), cx);
    play.update(cx, |p, cx| { p.alt(true, true, cx); p.state(true, false, false, cx) });
    assert_eq!(take("alt").last().unwrap()["on"], json!(false));
}
/// A chart on a card: the page hears where along it the mouse is, first of the chart itself, and not too often.
#[gpui::test]
fn a_chart_follows_the_mouse(cx: &mut TestAppContext) {
    for game in [Game::Poe1, Game::Poe2] {
        let settings = Rc::new(RefCell::new(Settings::new(game, Book::of(game).default.clone())));
        let (play, cx) = cx.add_window_view(|_, cx| Play::new(settings, 0., cx));
        let said = Rc::new(RefCell::new(Vec::<Value>::new()));
        let all = said.clone();
        cx.update(|_, cx| cx.subscribe(&play, move |_, e: &PlayEvent, _| if let PlayEvent::Page(v) = e { all.borrow_mut().push(v.clone()) }).detach());
        let page = |x: u32| json!({ "icons": [{ "id": "campaign", "title": "Campaign", "show": true, "card": { "h": 200, "parts": [{ "k": "hit", "r": [0, 100, 200, 50], "n": 4, "over": true, "move": true }] } }], "x": x });
        let show = |x: u32, cx: &mut gpui::VisualTestContext| { play.update(cx, |p, cx| p.from_page(page(x), cx)); for _ in 0..3 { cx.update(|w, _| w.refresh()); cx.run_until_parked() } };
        play.update(cx, |p, cx| p.state(true, true, false, cx));
        show(0, cx);
        play.update(cx, |p, cx| p.with(cx, |c| c.click("campaign")));
        show(1, cx);
        let card = play.read_with(cx, |p, _| p.scroll(Spot::Card("campaign")).bounds());
        let on = |x: f32, y: f32| point(card.left() + px(x), card.bottom() - px(200.) + px(y));
        let acts = || said.borrow_mut().drain(..).filter(|v| v["do"] == "hover" || v["do"] == "move").map(|v| if v["do"] == "hover" { format!("on {}", v["arg"].as_str().unwrap()) } else { format!("{:.2} {:.2}", v["at"][0].as_f64().unwrap(), v["at"][1].as_f64().unwrap()) }).collect::<Vec<_>>();
        let wait = |ms: u64, cx: &mut gpui::VisualTestContext| { cx.executor().advance_clock(Duration::from_millis(ms)); cx.run_until_parked() };
        acts();
        cx.simulate_mouse_move(on(50., 125.), None, Modifiers::none());
        wait(0, cx);
        assert!(acts().is_empty(), "{game:?}: it only passes");
        wait(70, cx);
        assert_eq!(acts(), ["on 4", "0.25 0.50"], "{game:?}");
        wait(40, cx);
        for x in [60., 80., 100.] { cx.simulate_mouse_move(on(x, 125.), None, Modifiers::none()) }
        wait(0, cx);
        assert_eq!(acts(), ["0.30 0.50"], "{game:?}");
        wait(40, cx);
        assert_eq!(acts(), ["0.50 0.50"], "{game:?}: where it ended");
        wait(200, cx);
        assert!(acts().is_empty(), "{game:?}: a mouse at rest says nothing");
        cx.simulate_mouse_move(on(50., 20.), None, Modifiers::none());
        wait(200, cx);
        assert_eq!(acts(), ["on "], "{game:?}");
    }
}
/// Alt over a tooltip, then its name dragged: it stays there, and a word's card with a click.
#[gpui::test]
fn a_tooltip_dragged_off_is_kept(cx: &mut TestAppContext) {
    use woke_ui::kept::KeptTips;
    struct Both(Entity<Play>, Entity<KeptTips>);
    impl Render for Both {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement { div().size_full().child(self.0.clone()).child(self.1.clone()) }
    }
    for game in [Game::Poe1, Game::Poe2] {
        let settings = Rc::new(RefCell::new(Settings::new(game, Book::of(game).default.clone())));
        let (both, cx) = cx.add_window_view(|_, cx| Both(cx.new(|cx| Play::new(settings, 0., cx)), KeptTips::host(cx)));
        let (play, tips) = both.read_with(cx, |b, _| (b.0.clone(), b.1.clone()));
        let tip = |held: bool| json!({ "id": "trade", "n": 3, "held": held, "card": { "w": 200, "h": 120, "parts": [
                { "k": "text", "r": [10, 60, 60, 16], "t": "+40 to", "f": "body", "s": 13, "c": "#ffffff" }, { "k": "text", "r": [75, 60, 60, 16], "t": "Life", "f": "body", "s": 13, "c": "#ffffff" },
                { "k": "hit", "r": [75, 60, 60, 16], "n": 12, "over": true }] },
            "words": if held { json!([{ "r": [75, 60, 60, 16], "foot": 10, "card": { "w": 100, "h": 40, "parts": [] } }]) } else { json!([]) } });
        let show = |tip: Value, cx: &mut gpui::VisualTestContext| {
            let all = json!({ "icons": [{ "id": "trade", "title": "Trades", "show": true, "card": { "h": 200, "parts": [{ "k": "hit", "r": [10, 70, 200, 20], "n": 3, "over": true }] } }], "tip": tip });
            play.update(cx, |p, cx| p.from_page(all, cx));
            for _ in 0..3 { cx.update(|w, _| w.refresh()); cx.run_until_parked() }
        };
        play.update(cx, |p, cx| p.state(true, true, false, cx));
        show(Value::Null, cx);
        play.update(cx, |p, cx| p.with(cx, |c| c.click("trade")));
        show(Value::Null, cx);
        let card = play.read_with(cx, |p, _| p.scroll(Spot::Card("trade")).bounds());
        cx.simulate_mouse_move(point(card.left() + px(20.), card.bottom() - px(200. - 80.)), None, Modifiers::none());
        cx.run_until_parked();
        show(tip(false), cx);
        play.update(cx, |p, cx| p.alt(true, true, cx));
        cx.simulate_modifiers_change(Modifiers::alt());
        show(tip(true), cx);
        // The word's card: Alt + click, and it is there without the page.
        let corner = play.read_with(cx, |p, _| p.under.as_ref().unwrap().at) + point(px(AWAY), px(AWAY));
        cx.simulate_click(corner + point(px(80.), px(66.)), Modifiers::alt());
        cx.run_until_parked();
        assert!(cx.debug_bounds("kept-word-0").is_some_and(|b| b.size.height == px(30.)), "{game:?}: {:?}", cx.debug_bounds("kept-word-0"));
        // The name, dragged.
        let name = corner + point(px(20.), px(10.));
        cx.simulate_mouse_down(name, MouseButton::Left, Modifiers::alt());
        cx.simulate_mouse_move(name + point(px(60.), px(90.)), Some(MouseButton::Left), Modifiers::alt());
        cx.simulate_mouse_up(name + point(px(60.), px(90.)), MouseButton::Left, Modifiers::alt());
        cx.run_until_parked();
        assert_eq!(tips.read_with(cx, |t, _| t.pairs().len()), 1, "{game:?}");
        assert!(play.read_with(cx, |p, _| p.tip.is_none() && p.under.is_none() && !p.alt), "{game:?}");
        cx.simulate_modifiers_change(Modifiers::none());
        show(Value::Null, cx);
        assert!(cx.debug_bounds("kept-1").is_some_and(|b| b.size.width == px(200.) && b.size.height >= px(120.)), "{game:?}: {:?}", cx.debug_bounds("kept-1"));
    }
}
#[gpui::test]
fn the_mouse_in_a_card_poe1(cx: &mut TestAppContext) { in_a_card(Game::Poe1, cx) }
