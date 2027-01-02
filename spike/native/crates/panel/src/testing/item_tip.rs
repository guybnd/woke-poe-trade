//! An item's tooltip: kept with Alt, dragged off, and what its words open.
use super::*;
use crate::item_tip::inspect::{self, Say};
use gpui::{Context, Modifiers, Render, Window, div, point, px, size, Bounds, Entity, MouseButton, Pixels, Point};
use gpui::prelude::*;
use woke_ui::kept::KeptTips;

struct Rows(Arc<GameData>);

impl Render for Rows {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let row = |id: &'static str| div().id(id).w(px(80.)).h(px(20.)).tooltip(super::super::by_name::name_tip(&self.0, "Headhunter"));
        div().size_full().child(row("one")).child(div().h(px(560.))).child(row("two"))
    }
}

fn shows(cx: &mut VisualTestContext) -> bool {
    cx.run_until_parked();
    cx.update(|w, cx| { w.refresh(); w.draw(cx).clear(cx) });
    cx.debug_bounds("item-tip").is_some()
}

fn alt_keeps_a_tooltip(game: Game, keyword: bool, cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    super::super::item_tip::set_data_root(public());
    let data = game_data(game);
    super::super::related::read_tips(&data);
    let (_, cx) = cx.add_window_view(|_, _| Rows(data));
    cx.simulate_resize(size(px(1200.), px(800.)));
    let (one, two, off, alt) = (point(px(20.), px(10.)), point(px(20.), px(590.)), point(px(900.), px(700.)), Modifiers::alt());
    let hover = |cx: &mut VisualTestContext| {
        cx.simulate_mouse_move(one, None, Modifiers::none());
        cx.executor().advance_clock(Duration::from_millis(600));
        assert!(shows(cx));
    };
    hover(cx);
    cx.simulate_mouse_move(off, None, Modifiers::none());
    assert!(!shows(cx), "it goes with the pointer");
    hover(cx);
    let at = cx.debug_bounds("item-tip").unwrap();
    for p in [off, two] {
        cx.simulate_mouse_move(p, None, alt);
        cx.executor().advance_clock(Duration::from_millis(600));
        assert!(shows(cx), "Alt keeps it");
        assert_eq!(cx.debug_bounds("item-tip").map(|b| b.origin), Some(at.origin), "where it was, whatever row is under the pointer");
    }
    let mut said = vec![];
    let (mut x, mut y) = (at.left(), at.top());
    while y < at.bottom() {
        while x < at.right() {
            cx.simulate_mouse_move(point(x, y), None, alt);
            shows(cx);
            if let Some(s) = inspect::open() { if !said.contains(&s) { said.push(s) } }
            x += px(25.);
        }
        (x, y) = (at.left(), y + px(12.));
    }
    assert_eq!(said.iter().any(|s| matches!(&**s, Say::Keyword { term, means } if !term.is_empty() && !means.is_empty() && !means.contains('['))), keyword, "{said:?}");
    cx.simulate_mouse_move(off, None, Modifiers::none());
    assert!(!shows(cx), "and it goes with Alt");
    assert!(inspect::open().is_none());
}

/// A listing's tooltip over its row, with the skill it gives.
struct Listed { data: Arc<GameData>, item: Arc<serde_json::Value> }

impl Render for Listed {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(div().id("row").mt(px(300.)).w(px(80.)).h(px(20.)).tooltip(crate::item_tip::item_tip(self.data.clone(), self.item.clone())))
    }
}

/// The skill's own tooltip opens over a listing's with Alt held, and stays while the pointer goes to it.
fn a_listings_skill_opens(game: Game, item: serde_json::Value, skill: &str, of: &str, level: u32, cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    crate::item_tip::set_data_root(public());
    woke_ui::places::on();
    let data = game_data(game);
    let (_, cx) = cx.add_window_view(|_, _| Listed { data, item: Arc::new(item) });
    cx.simulate_resize(size(px(1200.), px(800.)));
    cx.simulate_mouse_move(point(px(20.), px(310.)), None, Modifiers::none());
    cx.executor().advance_clock(Duration::from_millis(600));
    assert!(shows(cx));
    let scale = cx.update(|w, _| w.scale_factor());
    let place = |cx: &mut VisualTestContext, name: &str| {
        let _ = woke_ui::places::taken();
        shows(cx);
        woke_ui::places::taken().into_iter().flatten().find(|(n, _)| n == name).map(|(_, b)| b.map(|v| v as f32 / scale))
    };
    // Its text is read once it's asked for.
    let from = Instant::now();
    let name = format!("skill {skill}");
    let [x, y, w, h] = loop {
        if let Some(b) = place(cx, &name) { break b }
        assert!(from.elapsed() < Duration::from_secs(20), "{name}");
        std::thread::sleep(Duration::from_millis(5));
    };
    let middle = point(px(x + w / 2.), px(y + h / 2.));
    cx.simulate_mouse_move(middle, None, Modifiers::alt());
    shows(cx);
    assert!(matches!(inspect::open().as_deref(), Some(Say::Skill(s)) if s.name == skill && s.of == of && s.level == Some((level, level))), "{:?}", inspect::open());
    let [x, y, w, h] = place(cx, "word-card").expect("its card");
    assert!(w > 200. && h > 80., "{w} by {h}");
    assert!(!gpui::Bounds::new(point(px(x), px(y)), size(px(w), px(h))).contains(&middle), "not over the word");
    cx.simulate_mouse_move(middle, None, Modifiers::none());
    assert!(!shows(cx), "it all goes with Alt");
}

#[gpui::test]
fn a_listings_skill_opens_poe2(cx: &mut TestAppContext) {
    let crown = serde_json::json!({ "frameType": 3, "name": "The Hallowed Monarch", "typeLine": "Lavish Crown", "baseType": "Lavish Crown", "ilvl": 80, "grantedSkills": [{ "name": "Grants Skill", "values": [["Level 17 Holyflame Link", 0]] }], "explicitMods": ["50% increased Light Radius"] });
    a_listings_skill_opens(Game::Poe2, crown, "Holyflame Link", "Holyflame Link", 17, cx)
}

#[gpui::test]
fn alt_keeps_a_tooltip_poe2(cx: &mut TestAppContext) { alt_keeps_a_tooltip(Game::Poe2, true, cx) }

/// Rows of names with the kept tooltips over them, as the overlay has them.
struct Table { data: Arc<GameData>, names: [&'static str; 2], tips: Entity<KeptTips> }

impl Render for Table {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let row = |id: &'static str, n: usize| div().id(id).w(px(80.)).h(px(20.)).tooltip(super::super::by_name::name_tip(&self.data, self.names[n]));
        div().size_full().relative().child(row("one", 0)).child(div().h(px(560.))).child(row("two", 1))
            .children(self.tips.read(cx).busy().then(|| self.tips.clone()))
    }
}

const OFF: Point<Pixels> = point(px(2300.), px(850.));

fn table<'a>(game: Game, names: [&'static str; 2], cx: &'a mut TestAppContext) -> (Entity<KeptTips>, &'a mut VisualTestContext) {
    cx.executor().allow_parking();
    super::super::item_tip::set_data_root(public());
    let data = game_data(game);
    super::super::related::read_tips(&data);
    let tips = cx.update(KeptTips::host);
    let kept = tips.clone();
    let (_, cx) = cx.add_window_view(|_, cx| { cx.observe(&kept, |_, _, cx| cx.notify()).detach(); Table { data, names, tips: kept } });
    cx.simulate_resize(size(px(2400.), px(900.)));
    (tips, cx)
}

fn at(cx: &mut VisualTestContext, what: &'static str) -> Option<Bounds<Pixels>> { shows(cx); shows(cx); cx.debug_bounds(what) }

fn point_at(cx: &mut VisualTestContext, p: Point<Pixels>) {
    cx.simulate_mouse_move(OFF, None, Modifiers::none());
    cx.simulate_mouse_move(p, None, Modifiers::none());
    cx.executor().advance_clock(Duration::from_millis(600));
    assert!(shows(cx));
}

/// Grabs what is at `from` and lets it go at `to`.
fn drag(cx: &mut VisualTestContext, from: Point<Pixels>, to: Point<Pixels>) {
    let alt = Modifiers::alt();
    cx.simulate_mouse_move(from, None, alt);
    shows(cx);
    cx.simulate_mouse_down(from, MouseButton::Left, alt);
    for p in [from + point(px(6.), px(0.)), to] { shows(cx); cx.simulate_mouse_move(p, Some(MouseButton::Left), alt) }
    shows(cx);
    cx.simulate_mouse_up(to, MouseButton::Left, alt);
    shows(cx);
}

fn click(cx: &mut VisualTestContext, p: Point<Pixels>) { cx.simulate_mouse_move(p, None, Modifiers::none()); shows(cx); cx.simulate_click(p, Modifiers::none()); shows(cx); }

fn a_tooltip_is_dragged_off_and_compared(game: Game, cx: &mut TestAppContext) {
    let (tips, cx) = table(game, ["Headhunter", "Mageblood"], cx);
    let grip = |b: Bounds<Pixels>| b.origin + point(px(60.), px(14.));
    point_at(cx, point(px(20.), px(10.)));
    assert!(at(cx, "tip-handle").is_none(), "only with Alt");
    assert!(!tips.read_with(cx, |t, _| t.busy()), "nothing is drawn for it before");
    cx.simulate_mouse_move(point(px(21.), px(10.)), None, Modifiers::alt());
    let from = grip(at(cx, "tip-handle").unwrap());
    drag(cx, from, point(px(500.), px(80.)));
    cx.simulate_mouse_move(OFF, None, Modifiers::none());
    let first = at(cx, "kept-1").expect("it stays without Alt and the pointer");
    assert_eq!(grip(first), point(px(500.), px(80.)), "where it was dropped");

    // A press and let go without a move leaves it.
    click(cx, grip(first));
    assert_eq!(at(cx, "kept-1"), Some(first));

    point_at(cx, point(px(20.), px(590.)));
    cx.simulate_mouse_move(point(px(21.), px(590.)), None, Modifiers::alt());
    // Both are in the frame, and the one at the pointer is drawn last.
    let from = grip(at(cx, "tip-handle").unwrap());
    drag(cx, from, first.center());
    let second = at(cx, "kept-2").unwrap();
    assert_eq!((second.left(), second.top()), (first.right(), first.top()), "side by side");
    assert_eq!(tips.read_with(cx, |t, _| t.pairs()), [(1, Some(2)), (2, Some(1))]);
    assert!(tips.read_with(cx, |t, _| t.lacks(1) > 0 && t.lacks(2) > 0), "each has lines the other lacks: {:?}", tips.read_with(cx, |t, _| (t.lacks(1), t.lacks(2))));
    cx.simulate_mouse_move(OFF, None, Modifiers::none());
    drag(cx, grip(second), point(px(1700.), px(400.)));
    assert_eq!(tips.read_with(cx, |t, _| t.pairs()), [(1, None), (2, None)], "dragged apart");

    // Escape closes the one under the mouse, else says there is none.
    assert!(!tips.update(cx, |t, cx| t.escape(OFF, cx)));
    assert!(tips.update(cx, |t, cx| t.escape(first.center(), cx)));
    assert!(at(cx, "kept-1").is_none() && at(cx, "kept-2").is_some());
    let x = at(cx, "tip-close").unwrap().center();
    click(cx, x);
    assert!(at(cx, "kept-2").is_none());
    assert!(!tips.read_with(cx, |t, _| t.busy()));
}

#[gpui::test]
fn a_tooltip_is_dragged_off_and_compared_poe1(cx: &mut TestAppContext) { a_tooltip_is_dragged_off_and_compared(Game::Poe1, cx) }

/// Its pin leaves it over the game, where only Alt gives it the mouse.
fn a_kept_tooltip_stays_over_the_game(game: Game, cx: &mut TestAppContext) {
    let (tips, cx) = table(game, ["Headhunter", "Mageblood"], cx);
    point_at(cx, point(px(20.), px(10.)));
    cx.simulate_mouse_move(point(px(21.), px(10.)), None, Modifiers::alt());
    let from = at(cx, "tip-handle").unwrap().origin + point(px(60.), px(14.));
    drag(cx, from, point(px(500.), px(80.)));
    cx.simulate_mouse_move(OFF, None, Modifiers::none());
    tips.update(cx, |t, cx| t.opened(false, cx));
    assert!(at(cx, "kept-1").is_none(), "without its pin it goes with the overlay");
    tips.update(cx, |t, cx| t.opened(true, cx));
    assert!(!tips.read_with(cx, |t, _| t.in_play()));
    let pin = at(cx, "tip-over").expect("and comes back with it").center();
    click(cx, pin);
    cx.simulate_mouse_move(OFF, None, Modifiers::none());
    tips.update(cx, |t, cx| t.opened(false, cx));
    let there = at(cx, "kept-1").unwrap();
    assert!(at(cx, "tip-close").is_none(), "clicks go to the game");
    assert_eq!(tips.read_with(cx, |t, _| t.areas()), (vec![(1, there)], false));
    tips.update(cx, |t, cx| t.alt(true, cx));
    assert!(tips.read_with(cx, |t, _| t.areas().1), "until Alt is held");
    let x = at(cx, "tip-close").unwrap().center();
    click(cx, x);
    assert_eq!(tips.read_with(cx, |t, _| t.areas()), (vec![], true));
    assert!(!tips.read_with(cx, |t, _| t.busy()));
}

#[gpui::test]
fn a_kept_tooltip_stays_over_the_game_poe1(cx: &mut TestAppContext) { a_kept_tooltip_stays_over_the_game(Game::Poe1, cx) }

/// PoE 2's mitts of 2 January 2027: a rune's line, and two that only a Shaman has the good of.
fn mitts() -> serde_json::Value {
    let line = |t: &str| serde_json::json!({ "description": t });
    serde_json::json!({ "frameType": 2, "rarity": "Rare", "name": "Fate Talons", "typeLine": "Massive Mitts", "baseType": "Massive Mitts", "ilvl": 80, "runeMods": [line("+75 to maximum Life"), line("[ShamanOnlyMods|Bonded:] +20 to maximum [Mana|Mana]"), line("[ShamanOnlyMods|Bonded:] 30% increased [Armour|Armour] if you haven't Dodge Rolled Recently")], "explicitMods": [line("+41 to Strength")] })
}

/// Bonded modifiers wait for Alt, unless the player has them always, and a kept tooltip has them.
#[gpui::test]
fn bonded_modifiers_wait_for_alt(cx: &mut TestAppContext) {
    let kit = { let o = open(Game::Poe2, &item(Game::Poe2, "RareItem"), empty(), |p, _| p, cx); o.panel.read_with(o.cx, |p, _| p.kit.clone()) };
    woke_ui::places::on();
    let tips = cx.update(KeptTips::host);
    let (row, own, none) = (point(px(20.), px(510.)), kit.clone(), Modifiers::none());
    cx.update(|cx| cx.set_global(crate::ties::Ties { kit: Some(own), ..Default::default() }));
    let (_, cx) = cx.add_window_view(|_, cx| { cx.observe(&tips, |_, _, cx| cx.notify()).detach(); Kept { of: Listed { data: kit.data.clone(), item: Arc::new(mitts()) }, tips: tips.clone() } });
    cx.simulate_resize(size(px(2400.), px(900.)));
    let bonded = |cx: &mut VisualTestContext| { let _ = woke_ui::places::taken(); shows(cx); let all = woke_ui::places::taken(); let has = |t: &str| all.iter().flatten().filter(|(n, _)| n.contains(t)).count(); assert!(has("+75 to maximum Life") > 0); (has("Bonded"), has("Hold to Inspect")) };
    point_at(cx, row);
    let small = cx.debug_bounds("item-tip").unwrap();
    assert_eq!(bonded(cx), (0, 1));
    cx.simulate_mouse_move(row, None, Modifiers::alt());
    assert!(bonded(cx).0 >= 2);
    let big = cx.debug_bounds("item-tip").unwrap();
    assert!(big.size.height > small.size.height && big.origin == small.origin, "{small:?} {big:?}");
    // In a window it then is too tall for, it slides up and doesn't jump over the pointer.
    cx.simulate_mouse_move(OFF, None, none);
    shows(cx);
    cx.simulate_resize(size(px(2400.), small.bottom()));
    point_at(cx, row);
    assert_eq!(cx.debug_bounds("item-tip").map(|b| b.origin), Some(small.origin));
    cx.simulate_mouse_move(row, None, Modifiers::alt());
    assert!(bonded(cx).0 >= 2);
    let up = small.top() - cx.debug_bounds("item-tip").unwrap().top();
    assert!(up > px(0.) && up <= big.size.height - small.size.height, "{up:?}");
    cx.simulate_mouse_move(OFF, None, none);
    shows(cx);
    cx.simulate_resize(size(px(2400.), px(900.)));
    point_at(cx, row);
    cx.simulate_mouse_move(row, None, Modifiers::alt());
    shows(cx);
    drag(cx, big.origin + point(px(60.), px(30.)), point(px(900.), px(80.)));
    cx.simulate_mouse_move(OFF, None, none);
    assert!(cx.debug_bounds("kept-1").is_some() && bonded(cx).0 >= 2, "a kept one has all of it");
    tips.update(cx, |t, cx| t.clear(cx));
    kit.set_player({ let mut p = kit.player(); p.pick(&woke_choices::Pick::BondedAlways(true)); p });
    point_at(cx, row);
    let always = bonded(cx);
    assert!(always.0 >= 2, "{always:?}");
}
/// Mod names and a total said twice wait for Alt; the tiers and a total worked out at 20% quality don't.
fn names_wait_for_alt(game: Game, cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    crate::item_tip::set_data_root(public());
    woke_ui::places::on();
    let data = game_data(game);
    let gloves = |quality: u32, top: u32, base: Option<u32>| {
        let of = |t: &str, name: &str, tier: &str| serde_json::json!({ "description": t, "domain": "explicit", "mods": [{ "name": name, "tier": tier, "level": 60, "magnitudes": [{ "min": "28", "max": "56" }] }] });
        serde_json::json!({ "frameType": 2, "rarity": "Rare", "name": "Fate Talons", "typeLine": "Titan Gauntlets", "baseType": "Titan Gauntlets", "ilvl": 80,
            "properties": [{ "name": "Quality", "values": [[format!("+{quality}%"), 1]], "displayMode": 0, "type": 6 }, { "name": "Armour", "values": [[top.to_string(), 1]], "displayMode": 0, "type": 16 }],
            "explicitMods": [of("+53 to Armour", "Studded", "P6"), of("+32 to Strength", "of the Titan", "S1")], "extended": { "ar": 599, "base_defence_percentile": base } })
    };
    let [twice, based, once] = [(20, 599, None), (20, 599, Some(87)), (0, 520, None)].map(|(quality, top, base)| {
        let (_, cx) = cx.add_window_view(|_, _| Listed { data: data.clone(), item: Arc::new(gloves(quality, top, base)) });
        cx.simulate_resize(size(px(1200.), px(900.)));
        let row = point(px(20.), px(310.));
        point_at(cx, row);
        let has = |cx: &mut VisualTestContext| {
            let _ = woke_ui::places::taken();
            shows(cx);
            let all = woke_ui::places::taken();
            let has = |t: &str| all.iter().flatten().any(|(n, _)| n.contains(t));
            assert!(has("Strength") && has("tier P6") && has("tier S1"), "{game:?}");
            has("Studded") || has("of the Titan")
        };
        let small = cx.debug_bounds("item-tip").unwrap().size;
        assert!(!has(cx), "{game:?}");
        cx.simulate_mouse_move(row, None, Modifiers::alt());
        assert!(has(cx), "{game:?}");
        cx.debug_bounds("item-tip").unwrap().size.height - small.height
    });
    // All grow by their two headings, and by the foot where it only says 599 again.
    assert!(once > px(20.) && based == once && twice > once + px(15.), "{game:?} {once:?} {based:?} {twice:?}");
}
#[gpui::test]
fn names_wait_for_alt_poe1(cx: &mut TestAppContext) { names_wait_for_alt(Game::Poe1, cx) }
#[gpui::test]
fn names_wait_for_alt_poe2(cx: &mut TestAppContext) { names_wait_for_alt(Game::Poe2, cx) }
struct Kept { of: Listed, tips: Entity<KeptTips> }
impl Render for Kept {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let busy = self.tips.read(cx).busy();
        div().size_full().relative().child(div().id("row").mt(px(500.)).w(px(80.)).h(px(20.)).tooltip(crate::item_tip::item_tip(self.of.data.clone(), self.of.item.clone()))).children(busy.then(|| self.tips.clone()))
    }
}
