//! The Sessions icon over the game, while a session goes on: how it goes.
use super::night_card::{night_card, on_top};
use crate::feature::{Do, KIND, Sessions, State};
use gpui::{AnyElement, IntoElement, MouseButton, MouseDownEvent, div, prelude::*};
use serde_json::json;
use std::sync::Arc;
use woke_base::time::now_ms;
use woke_dock::play::look::{Choice, Look};
use woke_dock::play::{Id, Ink, Tool, World};
use woke_feature::Handle;
use woke_ui::parts::on;
use woke_ui::parts::price::units_menu;

const ID: Id = "session-analytics";

pub struct SessionsIcon(Handle<Sessions>);
impl SessionsIcon {
    pub fn new(of: Handle<Sessions>) -> SessionsIcon { SessionsIcon(of) }
    fn state(&self, w: &World) -> Option<Arc<State>> { self.0.state().filter(|s| s.poe2 == w.poe2()) }
}
impl Tool for SessionsIcon {
    fn id(&self) -> Id { ID }
    fn look(&self, w: &World) -> Look {
        let live = self.state(w).is_some_and(|s| s.live.is_some());
        Look {
            wm_id: Some(w.window(KIND)), card_width: 384., menu: vec![Choice::new("Map history", "fas fa-map", "history"), Choice::new("All play sessions", "fas fa-list", "nights")],
            ..Look::of(w.facts, ID, "Sessions", live)
        }
    }
    fn card(&self, w: &World, ink: &Ink) -> AnyElement {
        let Some(s) = self.state(w) else { return div().into_any_element() };
        let (popups, menus, of) = (ink.popups(), ink.popups().clone(), self.0.clone());
        let card = on_top(&s, None, now_ms()).map(|(n, live)| night_card(&s, n, live, None, None, on(move |t, _, _| of.act(Do::Per(t))), popups));
        gpui::zoomed(ink.z, div().children(card).on_mouse_down(MouseButton::Right, move |e: &MouseDownEvent, _, cx| if units_menu(e.position, &menus, cx) { cx.stop_propagation() })).into_any_element()
    }
    fn act(&mut self, act: &str, _: &str, _: &mut World) {
        let tab = match act { "activate" | "history" => "history", "nights" => "nights", _ => return };
        self.0.act(Do::Show(json!({ "tab": tab })));
    }
}
