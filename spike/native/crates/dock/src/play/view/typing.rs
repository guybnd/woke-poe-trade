//! The boxes to type in that a page's card has: the page says which one is
//! asked for, typing is done here and told to it key by key.
use super::super::picture::Part;
use super::*;
use serde_json::json;

pub(super) struct Typing { pub id: Id, pub u: u32, pub field: Entity<Field>, /** The game had the keyboard before. */ asked: bool, _events: Subscription }

impl Play {
    /// Before each drawing: a box the page opened or gave up.
    pub(super) fn box_asked(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let want = self.core.asked_box().and_then(|(id, pin, p)| if let Part::Field { u, v, ph, num, .. } = p { Some((id, pin, *u, v.clone(), ph.clone(), *num)) } else { None });
        let Some((id, pin, u, text, hint, num)) = want else { self.dropped = None; return self.box_done(cx) };
        if self.dropped == Some((id, u)) { return }
        self.dropped = None;
        if self.typing.as_ref().is_some_and(|t| t.id == id && t.u == u) { return }
        self.box_done(cx);
        let field = cx.new(|cx| {
            let mut f = if num { Field::number(hint, window, cx) } else { Field::new(hint, window, cx) };
            f.set(text, cx);
            f
        });
        window.focus(&field.focus_handle(cx), cx);
        field.update(cx, |f, cx| f.select_all_text(cx));
        let _events = cx.subscribe(&field, move |this: &mut Play, f, e: &FieldEvent, cx| {
            let text = match e {
                FieldEvent::Changed => ("type", f.read(cx).text().replace(',', if num { "." } else { "," })),
                FieldEvent::Submit => ("press", "Enter".into()),
                FieldEvent::Blur => ("blur", String::new()),
                FieldEvent::Focus | FieldEvent::Step(_) => return,
            };
            this.tell_box(text.0, &text.1, cx);
        });
        let asked = !self.core.active;
        self.typing = Some(Typing { id, u, field, asked, _events });
        if asked { cx.emit(PlayEvent::Keyboard(Some(self.core.area_of(id, pin).number()))) }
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
        self.tell_box("press", "Escape", cx);
        self.tell_box("blur", "", cx);
        true
    }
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
}
