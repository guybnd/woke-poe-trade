//! The Sessions icon over the game, while a session goes on: how it goes.
use super::night_card::{night_card, on_top};
use crate::glance;
use crate::feature::{Do, KIND, Sessions, State};
use gpui::{AnyElement, IntoElement, MouseButton, MouseDownEvent, div, prelude::*};
use serde_json::json;
use std::sync::Arc;
use woke_base::time::now_ms;
use woke_dock::play::look::{Choice, Look};
use woke_dock::play::{Bar, Id, Ink, PlayEvent, Popped, Tool, World};
use woke_feature::Handle;
use woke_ui::parts::on;
use woke_ui::parts::price::units_menu;

const ID: Id = "session-analytics";

pub struct SessionsIcon { of: Handle<Sessions>, /** The map its summary was put up for, by when you left it. */ said: Option<i64>, /** The run of it that the mouse is on. */ bar: Option<usize> }
impl SessionsIcon {
    pub fn new(of: Handle<Sessions>) -> SessionsIcon { SessionsIcon { of, said: None, bar: None } }
    fn state(&self, w: &World) -> Option<Arc<State>> { self.of.state().filter(|s| s.poe2 == w.poe2()) }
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
        let (popups, menus, of) = (ink.popups(), ink.popups().clone(), self.of.clone());
        let card = on_top(&s, None, now_ms()).map(|(n, live)| night_card(&s, n, live, None, None, on(move |t, _, _| of.act(Do::Per(t))), popups));
        gpui::zoomed(ink.z, div().children(card).on_mouse_down(MouseButton::Right, move |e: &MouseDownEvent, _, cx| if units_menu(e.position, &menus, cx) { cx.stop_propagation() })).into_any_element()
    }
    fn pop(&self, w: &World, ink: &Ink) -> Option<Popped> {
        let s = self.state(w)?;
        Some(super::after::after(s.after.as_ref()?, &s.desk.rules, s.desk.after_at, self.bar, ink))
    }
    fn bar(&self, w: &World) -> Option<Bar> {
        let s = self.state(w)?;
        Some(Bar { at: s.desk.glance.at, again: glance::shows(&s, w.now as i64)? })
    }
    fn bar_body(&self, w: &World, ink: &Ink) -> AnyElement { match self.state(w) { Some(s) => super::glance::bar(&s, w.now as i64, w.active, ink), None => div().into_any_element() } }
    fn changed(&mut self, w: &mut World) {
        let s = self.state(w).filter(|s| s.desk.after);
        let left = s.as_ref().and_then(|s| Some(s.after.as_ref()?.at));
        if left == std::mem::replace(&mut self.said, left) { return }
        self.bar = None;
        // None: until you're in the next one.
        let ms = s.map_or(0., |s| if s.desk.after_secs > 0. { s.desk.after_secs * 1000. } else { f64::INFINITY });
        match left {
            // Made anew for a game, or turned on again, this hears of one from before.
            Some(at) if w.now - (at as f64) < ms.min(8_000.) => w.pop(ID, ms),
            _ => w.unpop(ID),
        }
    }
    fn act(&mut self, act: &str, arg: &str, w: &mut World) {
        let tab = match act {
            "activate" | "history" => "history",
            "nights" => "nights",
            "bar" => { self.bar = arg.parse().ok(); return }
            // The next one may have it already.
            "bar-left" => { if self.bar == arg.parse().ok() { self.bar = None } return }
            "pop-at" | "bar-at" => {
                let Some((x, y)) = arg.split_once(' ').and_then(|(x, y)| Some((x.parse::<f64>().ok()?, y.parse::<f64>().ok()?))) else { return };
                return self.of.act(Do::Set(if act == "pop-at" { "chipPos" } else { "glancePos" }, json!({ "x": x, "y": y })))
            }
            "bar-settings" => return w.say(PlayEvent::Settings(KIND.into())),
            _ => return,
        };
        self.of.act(Do::Show(json!({ "tab": tab })));
    }
}
