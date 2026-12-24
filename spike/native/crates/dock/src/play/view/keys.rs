//! Keys over the open overlay: the grip's menu, a pin's see-through button, and
//! Ctrl + Z for the note over the row.
use super::*;
use std::time::Instant;

/// The grip's right-click menu: where, and the line the mouse or the arrow keys are on.
#[derive(Clone, Copy)]
pub(super) struct GripMenu { pub at: Point<Pixels>, pub lit: Option<usize> }

impl Play {
    /// A key no box took. True: it was for something here.
    pub fn key(&mut self, e: &KeyDownEvent, cx: &mut Context<Self>) -> bool {
        if e.keystroke.modifiers.modified() { return false }
        let key = e.keystroke.key.as_str();
        if let Some(m) = &mut self.grip_menu {
            // The icons put away, then Icon row settings.
            let n = self.core.away().len() + 1;
            match key {
                "down" => m.lit = Some(m.lit.map_or(0, |l| (l + 1) % n)),
                "up" => m.lit = Some(m.lit.map_or(n, |l| l.min(n)).checked_sub(1).unwrap_or(n - 1)),
                "enter" => { let lit = m.lit; if let Some(i) = lit && !e.is_held { self.grip_pick(i, cx) } }
                _ => return false,
            }
            cx.notify();
            return true
        }
        let sliding = self.core.slider;
        let by = match key { "up" => 5, "down" => -5, "right" if sliding.is_some() => 5, "left" if sliding.is_some() => -5, _ => return false };
        let Some(id) = self.core.on_moon.or(sliding) else { return false };
        self.with(cx, |c| c.fade(id, i64::from(c.pin_level(id)) + by));
        true
    }
    pub(super) fn grip_pick(&mut self, i: usize, cx: &mut Context<Self>) {
        self.grip_menu = None;
        let id = self.core.away().get(i).map(|a| a.0);
        self.with(cx, |c| match id { Some(id) => c.bring_back(id), None => c.world.say(PlayEvent::Settings("Icon row".into())) });
    }
    /// When the newest note with an Undo came up.
    pub fn undo_since(&self) -> Option<Instant> { self.core.undo_since() }
    /// Ctrl + Z: the Undo of the newest note that has one. False: none is up.
    pub fn undo_note(&mut self, cx: &mut Context<Self>) -> bool { self.with(cx, |c| c.undo(None)) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::super::pins::Spot as At;
    use super::super::super::row::For;
    use gpui::{Keystroke, TestAppContext, VisualTestContext};
    use std::prelude::v1::test;
    use serde_json::json;
    use woke_settings::{Book, Game, Settings};

    fn opened(game: Game, cx: &mut TestAppContext) -> (Entity<Play>, Rc<RefCell<Settings>>, &mut VisualTestContext) {
        let settings = Rc::new(RefCell::new(Settings::new(game, Book::of(game).default.clone())));
        let (play, cx) = cx.add_window_view(|_, cx| Play::new(settings.clone(), 0., cx));
        play.update(cx, |p, cx| p.state(true, true, true, cx));
        (play, settings, cx)
    }
    fn press(play: &Entity<Play>, key: &'static str, cx: &mut VisualTestContext) -> bool {
        let e = KeyDownEvent { keystroke: Keystroke::parse(key).unwrap(), is_held: false, prefer_character_input: false };
        let ours = play.update(cx, |p, cx| p.key(&e, cx));
        cx.run_until_parked();
        ours
    }

    #[gpui::test]
    fn the_grips_menu_takes_the_arrow_keys(cx: &mut TestAppContext) {
        for game in [Game::Poe1, Game::Poe2] {
            let (play, _, cx) = opened(game, cx);
            assert!(!press(&play, "down", cx) && !press(&play, "enter", cx), "{game:?}: nothing is open");
            play.update(cx, |p, cx| {
                p.from_page(json!({ "icons": [{ "id": "stacked-decks", "title": "Stacked decks", "show": true, "icon": "fas fa-cog" }] }), cx);
                p.with(cx, |c| c.dismiss("stacked-decks", For::Today));
                p.grip_menu = Some(GripMenu { at: point(px(300.), px(300.)), lit: None });
            });
            let lit = |cx: &mut VisualTestContext| play.read_with(cx, |p, _| p.grip_menu.map(|m| m.lit));
            // Nothing is lit yet: Enter does nothing, Up starts at the bottom.
            assert!(press(&play, "enter", cx) && lit(cx) == Some(None), "{game:?}");
            assert!(press(&play, "up", cx) && lit(cx) == Some(Some(1)));
            assert!(press(&play, "down", cx) && lit(cx) == Some(Some(0)));
            assert!(!press(&play, "ctrl-down", cx) && !press(&play, "a", cx) && lit(cx) == Some(Some(0)));
            assert!(press(&play, "enter", cx) && lit(cx).is_none());
            assert!(play.read_with(cx, |p, _| p.core.away().is_empty()), "{game:?}: it's back");
            // Escape shuts the menu and nothing else.
            play.update(cx, |p, cx| { p.grip_menu = Some(GripMenu { at: Point::default(), lit: None }); assert!(p.escape(cx) && p.grip_menu.is_none() && !p.escape(cx)) });
        }
    }
    #[gpui::test]
    fn a_pins_half_moon_takes_up_and_down(cx: &mut TestAppContext) {
        for game in [Game::Poe1, Game::Poe2] {
            let (play, _, cx) = opened(game, cx);
            play.update(cx, |p, cx| {
                p.from_page(json!({ "icons": [{ "id": "stacked-decks", "title": "Stacked decks", "show": true, "icon": "fas fa-cog" }] }), cx);
                p.with(cx, |c| { c.pin("stacked-decks", Some(At { x: 10., y: 20. })); c.fade("stacked-decks", 50) });
            });
            let level = |cx: &mut VisualTestContext| play.read_with(cx, |p, _| p.core.pin_level("stacked-decks"));
            assert!(!press(&play, "up", cx) && level(cx) == 50, "{game:?}");
            play.update(cx, |p, cx| p.with(cx, |c| c.slider = Some("stacked-decks")));
            assert!(press(&play, "up", cx) && level(cx) == 55);
            assert!(press(&play, "down", cx) && press(&play, "left", cx) && level(cx) == 45, "{game:?}");
        }
    }
    #[gpui::test]
    fn undo_of_the_note_that_is_up(cx: &mut TestAppContext) {
        for game in [Game::Poe1, Game::Poe2] {
            let (play, _, cx) = opened(game, cx);
            play.update(cx, |p, cx| {
                assert!(!p.undo_note(cx));
                p.from_page(json!({ "icons": [{ "id": "stacked-decks", "title": "Stacked decks", "show": true, "icon": "fas fa-cog" }] }), cx);
                p.with(cx, |c| c.dismiss("stacked-decks", For::Today));
                assert!(p.undo_note(cx) && p.core.away().is_empty() && !p.undo_note(cx), "{game:?}");
                // One with nothing to undo stays as it is.
                p.page_notes(&json!({ "list": [{ "n": 3, "text": "Copied" }] }), cx);
                assert!(!p.undo_note(cx) && p.core.notes.shown().count() == 1);
            });
        }
    }
}
