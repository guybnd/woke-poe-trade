//! The boxes to type in that a page's card has: the page says which one is
//! asked for, typing is done here and told to it key by key. And the one a
//! tool's own card opened: only what came of it is told.
use super::super::picture::Part;
use super::*;
use serde_json::json;

pub(super) struct Typing { pub id: Id, pub u: u32, pub field: Entity<Field>, /** The game had the keyboard before. */ asked: bool, /** A tool's own: its name, and what was in it. */ pub own: Option<Own>, _events: Subscription }
pub(super) struct Own { pub name: SharedString, was: String, /** For words: told letter by letter. */ words: bool }

impl Play {
    /// Before each drawing: a box the page opened or gave up.
    pub(super) fn box_asked(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(t) = self.typing.as_ref().filter(|t| t.own.is_some()) {
            // Its card shut: as a press elsewhere.
            if !self.core.open.iter().any(|o| o.0 == t.id) { self.own_done(true, cx) }
            return;
        }
        let want = self.core.asked_box().and_then(|(id, pin, p)| if let Part::Field { u, v, ph, num, .. } = p { Some((id, pin, *u, v.clone(), ph.clone(), *num)) } else { None });
        let Some((id, pin, u, text, hint, num)) = want else { self.dropped = None; return self.box_done(cx) };
        if self.dropped == Some((id, u)) { return }
        self.dropped = None;
        if self.typing.as_ref().is_some_and(|t| t.id == id && t.u == u) { return }
        self.box_done(cx);
        let field = new_field(text, hint, num, window, cx);
        let _events = cx.subscribe(&field, move |this: &mut Play, f, e: &FieldEvent, cx| {
            let text = match e {
                FieldEvent::Changed => ("type", f.read(cx).text().replace(',', if num { "." } else { "," })),
                FieldEvent::Submit => ("press", "Enter".into()),
                FieldEvent::Blur => ("blur", String::new()),
                FieldEvent::Focus | FieldEvent::Step(_) | FieldEvent::Rest => return,
            };
            this.tell_box(text.0, &text.1, cx);
        });
        let asked = !self.core.active;
        self.typing = Some(Typing { id, u, field, asked, own: None, _events });
        if asked { cx.emit(PlayEvent::Keyboard(Some(self.core.area_of(id, pin).number()))) }
    }
    /// A number on a tool's own card is clicked, or its place for `words`.
    pub(super) fn open_box(&mut self, id: Id, name: SharedString, now: &str, words: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.own_done(true, cx);
        let Some(pin) = self.core.open.iter().find(|o| o.0 == id).map(|o| o.1) else { return };
        self.box_done(cx);
        let field = new_field(now.into(), String::new(), !words, window, cx);
        let _events = cx.subscribe(&field, move |this: &mut Play, f, e: &FieldEvent, cx| match e {
            FieldEvent::Submit => { let name = this.typing.as_ref().and_then(|t| t.own.as_ref()).filter(|o| o.words).map(|o| o.name.clone()); this.own_done(true, cx); if let Some(n) = name { this.with(cx, |c| c.act(id, &format!("{n}:enter"), "")) } }
            FieldEvent::Blur => this.own_done(true, cx),
            FieldEvent::Changed if words => { let text = f.read(cx).text().to_string(); let name = this.typing.as_ref().and_then(|t| t.own.as_ref()).map(|o| o.name.clone()); if let Some(n) = name { this.with(cx, |c| c.act(id, &n, &text)) } }
            FieldEvent::Changed | FieldEvent::Focus | FieldEvent::Step(_) | FieldEvent::Rest => (),
        });
        let asked = !self.core.active;
        self.typing = Some(Typing { id, u: 0, field, asked, own: Some(Own { name, was: now.into(), words }), _events });
        self.core.typing = Some(id);
        if asked { cx.emit(PlayEvent::Keyboard(Some(self.core.area_of(id, pin).number()))) }
        cx.notify();
    }
    /// A press anywhere but in the box ends it, before the press does what it does: what was typed
    /// is told first. The parts of a card take no keyboard, so the box itself wouldn't hear of it.
    pub(super) fn press_elsewhere(&self, cx: &Context<Self>) -> Option<impl IntoElement + use<>> {
        let field = self.typing.as_ref().filter(|t| t.own.is_some())?.field.clone();
        let me = cx.entity().downgrade();
        Some(canvas(|_, _, _| (), move |_, _, w, _| w.on_mouse_event(move |e: &MouseDownEvent, phase, _, cx| {
            if !phase.capture() || field.read(cx).at().is_some_and(|b| b.dilate(px(6.)).contains(&e.position)) { return }
            let _ = me.update(cx, |p, cx| p.own_done(true, cx));
        })).absolute().size_0())
    }
    /// It's over: `keep` what was typed, when it's something else than before.
    fn own_done(&mut self, keep: bool, cx: &mut Context<Self>) {
        let Some(t) = self.typing.take_if(|t| t.own.is_some()) else { return };
        self.core.typing = None;
        if t.asked && !self.core.active { cx.emit(PlayEvent::Keyboard(None)) }
        let own = t.own.unwrap();
        if own.words {
            if !keep { self.with(cx, |c| c.act(t.id, &format!("{}:escape", own.name), "")) }
            return cx.notify();
        }
        let now = t.field.read(cx).text().trim().replace(',', ".");
        if keep && now != own.was { self.with(cx, |c| c.act(t.id, &own.name, &now)) }
        cx.notify();
    }
    fn tell_box(&self, what: &str, text: &str, cx: &mut Context<Self>) {
        if let Some(t) = &self.typing { cx.emit(PlayEvent::Page(json!({ "id": t.id, "do": what, "arg": t.u.to_string(), "key": text }))) }
    }
    /// The page took the box away, or its card shut.
    fn box_done(&mut self, cx: &mut Context<Self>) {
        if self.typing.take().is_some_and(|t| t.asked) && !self.core.active { cx.emit(PlayEvent::Keyboard(None)) }
    }
    /// Windows took the keyboard back, or never gave it: as clicking away from the box today.
    pub fn keyboard_lost(&mut self, cx: &mut Context<Self>) {
        if self.typing.is_none() { return }
        if self.core.typing.is_some() { return self.own_done(true, cx) }
        self.tell_box("blur", "", cx);
        self.dropped = self.typing.take().map(|t| (t.id, t.u));
        cx.notify();
    }
    /// Escape in a box is the box's, else a menu's or a held tooltip's. True when there was one.
    pub fn escape(&mut self, cx: &mut Context<Self>) -> bool {
        if self.grip_menu.take().is_some() { cx.notify(); return true }
        if self.typing.is_none() && self.with(cx, Core::shut_item_menu) { return true }
        if self.typing.is_none() && self.core.tip_held() { self.let_go(cx); return true }
        if self.typing.is_none() { return false }
        if self.core.typing.is_some() { self.own_done(false, cx); return true }
        self.tell_box("press", "Escape", cx);
        self.tell_box("blur", "", cx);
        true
    }
}
/// With all of it picked and the keyboard in it.
fn new_field(text: String, hint: String, num: bool, window: &mut Window, cx: &mut Context<Play>) -> Entity<Field> {
    let field = cx.new(|cx| {
        let mut f = if num { Field::number(hint, window, cx) } else { Field::new(hint, window, cx) };
        f.set(text, cx);
        f
    });
    window.focus(&field.focus_handle(cx), cx);
    field.update(cx, |f, cx| f.select_all_text(cx));
    field
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{TestAppContext, actions};
    use std::prelude::v1::test;
    use std::{cell::RefCell, rc::Rc};
    use woke_settings::{Book, Game, Settings};

    actions!(typing_tests, [Escape]);
    /// As the overlay holds the icons: Escape is its key.
    struct Over(Entity<Play>);
    impl Render for Over {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div().key_context("Overlay").size_full().on_action(cx.listener(|this, _: &Escape, _, cx| { this.0.update(cx, |p, cx| p.escape(cx)); }))
                .child(div().absolute().size_full().child(woke_ui::look::window(1.3, self.0.clone())))
        }
    }
    fn card(on: bool) -> Value {
        json!({ "icons": [{ "id": "stacked-decks", "title": "Stacked decks", "show": true, "icon": "fas fa-clone", "card": { "h": 20, "parts": [{ "k": "field", "r": [0, 0, 60, 18], "u": 4, "n": 0, "v": "12", "s": 13, "c": "#ffffffff", "num": true, "on": on }] } }] })
    }
    fn typed(game: Game, key: &str, cx: &mut TestAppContext) -> Vec<String> {
        cx.update(|cx| { woke_ui::text_input::bind_keys(cx); cx.bind_keys([gpui::KeyBinding::new("escape", Escape, Some("Overlay"))]) });
        let settings = Rc::new(RefCell::new(Settings::new(game, Book::of(game).default.clone())));
        let mut play = None;
        let (_, cx) = cx.add_window_view(|_, cx| { let p = cx.new(|cx| Play::new(settings, 0., cx)); play = Some(p.clone()); Over(p) });
        let (play, said) = (play.unwrap(), Rc::new(RefCell::new(vec![])));
        let all = said.clone();
        cx.update(|_, cx| cx.subscribe(&play, move |_, e: &PlayEvent, _| if let PlayEvent::Page(v) = e && let Some(k) = v["key"].as_str() { all.borrow_mut().push(format!("{} {k}", v["do"].as_str().unwrap())) }).detach());
        play.update(cx, |p, cx| { p.state(true, false, false, cx); p.from_page(card(false), cx); p.with(cx, |c| c.hold("stacked-decks")) });
        cx.run_until_parked();
        play.update(cx, |p, cx| p.from_page(card(true), cx));
        cx.run_until_parked();
        cx.simulate_input("7");
        cx.simulate_keystrokes(key);
        cx.run_until_parked();
        let said = said.borrow().clone();
        said
    }
    #[gpui::test]
    fn escape_reaches_the_page_before_the_box_shuts_poe1(cx: &mut TestAppContext) { assert_eq!(typed(Game::Poe1, "escape", cx), ["type 7", "press Escape", "blur "]) }
    #[gpui::test]
    fn escape_reaches_the_page_before_the_box_shuts_poe2(cx: &mut TestAppContext) { assert_eq!(typed(Game::Poe2, "escape", cx), ["type 7", "press Escape", "blur "]) }
    #[gpui::test]
    fn enter_keeps_what_was_typed(cx: &mut TestAppContext) { assert_eq!(typed(Game::Poe1, "enter", cx), ["type 7", "press Enter"]) }

    /// A tool with a price on its card, as a feature's.
    struct Priced(Rc<RefCell<Vec<String>>>);
    impl super::super::super::Tool for Priced {
        fn id(&self) -> Id { "stacked-decks" }
        fn look(&self, _: &super::super::super::World) -> Look { Look { show: true, title: "Stacked decks".into(), icon: "fas fa-clone".into(), card_width: 200., ..Look::default() } }
        fn card(&self, _: &super::super::super::World, ink: &Ink) -> AnyElement {
            let opens = ink.types("price:A", "12");
            match ink.box_of("price:A") { Some(f) => div().w(px(60.)).child(f).into_any_element(), None => div().placed("number").w(px(60.)).h(px(20.)).on_click(move |_, w, cx| opens(w, cx)).into_any_element() }
        }
        fn act(&mut self, act: &str, arg: &str, _: &mut super::super::super::World) { self.0.borrow_mut().push(format!("{act} {arg}")) }
    }
    /// What the tool heard, and how the keyboard went.
    fn own(game: Game, keys: &str, words: bool, cx: &mut TestAppContext) -> (Vec<String>, Vec<bool>) {
        cx.update(|cx| { woke_ui::text_input::bind_keys(cx); cx.bind_keys([gpui::KeyBinding::new("escape", Escape, Some("Overlay"))]) });
        let settings = Rc::new(RefCell::new(Settings::new(game, Book::of(game).default.clone())));
        let (mut play, heard) = (None, Rc::new(RefCell::new(vec![])));
        let (_, cx) = cx.add_window_view(|_, cx| { let p = cx.new(|cx| Play::new(settings, 0., cx)); play = Some(p.clone()); Over(p) });
        let (play, keyboard) = (play.unwrap(), Rc::new(RefCell::new(vec![])));
        let all = keyboard.clone();
        cx.update(|_, cx| cx.subscribe(&play, move |_, e: &PlayEvent, _| if let PlayEvent::Keyboard(k) = e { all.borrow_mut().push(k.is_some()) }).detach());
        let tool = Priced(heard.clone());
        play.update(cx, |p, cx| { p.state(true, false, false, cx); p.with(cx, |c| { c.tools.retain(|t| t.id() != "stacked-decks"); c.tools.push(Box::new(tool)); c.look_again(); c.show_card("stacked-decks") }) });
        cx.run_until_parked();
        cx.update(|w, cx| play.update(cx, |p, cx| p.open_box("stacked-decks", "price:A".into(), "12", words, w, cx)));
        cx.run_until_parked();
        // The mouse is off the card, and it stays as long as the box does.
        play.update(cx, |p, cx| p.with(cx, |c| { c.due.insert("stacked-decks", (0., false)); let now = c.world.now; c.tick(now); assert!(c.is_open("stacked-decks")) }));
        for k in keys.split(' ') { if k == "elsewhere" { cx.simulate_click(point(px(3.), px(3.)), Modifiers::default()) } else if k == "inside" { /* The window is drawn 1.3 times as big. */ let at = play.read_with(cx, |p, cx| p.typing.as_ref().unwrap().field.read(cx).at().unwrap().center().map(|v| v * 1.3)); cx.simulate_click(at, Modifiers::default()) } else if k.len() == 1 { cx.simulate_input(k) } else if k == "lost" { play.update(cx, |p, cx| p.keyboard_lost(cx)) } else { cx.simulate_keystrokes(k) } }
        cx.run_until_parked();
        let r = (heard.borrow().clone(), keyboard.borrow().clone());
        r
    }
    #[gpui::test]
    fn a_tools_own_box_tells_what_was_typed_once(cx: &mut TestAppContext) {
        for game in [Game::Poe1, Game::Poe2] {
            let both = vec![true, false];
            assert_eq!(own(game, "7 5 enter", false, cx), (vec!["price:A 75".to_string()], both.clone()));
            assert_eq!(own(game, "7 escape", false, cx), (vec![], both.clone()));
            assert_eq!(own(game, "enter", false, cx), (vec![], both.clone()), "the same as before");
            assert_eq!(own(game, "9 lost", false, cx), (vec!["price:A 9".to_string()], both.clone()));
            assert_eq!(own(game, "9 elsewhere", false, cx), (vec!["price:A 9".to_string()], both.clone()));
            assert_eq!(own(game, "9 inside escape", false, cx), (vec![], both), "a press in the box leaves it open");
        }
    }
    #[gpui::test]
    fn a_box_for_words_tells_each_letter(cx: &mut TestAppContext) {
        for game in [Game::Poe1, Game::Poe2] {
            let both = vec![true, false];
            let said = |l: &[&str]| l.iter().map(|s| s.to_string()).collect::<Vec<_>>();
            assert_eq!(own(game, "a , enter", true, cx), (said(&["price:A a", "price:A a,", "price:A:enter "]), both.clone()));
            assert_eq!(own(game, "enter", true, cx), (said(&["price:A:enter "]), both.clone()), "the same as before counts too");
            assert_eq!(own(game, "a escape", true, cx), (said(&["price:A a", "price:A:escape "]), both.clone()));
            assert_eq!(own(game, "a elsewhere", true, cx), (said(&["price:A a"]), both));
        }
    }
}
