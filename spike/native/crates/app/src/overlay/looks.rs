//! Settings › Look on the native windows. Today's page keeps those settings and
//! tells them; the last ones wait in a file for the next start.
use super::{Overlay, place};
use gpui::{App, Context};
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;
use woke_core::Game;
use woke_ui::art::Set;
use woke_ui::look::{self, Look};

const FILE: &str = "looks.json";
type Kept = BTreeMap<String, String>;

fn only_ours(all: &Map<String, Value>) -> Kept {
    all.iter().filter(|(k, _)| look::KEYS.contains(&k.as_str())).filter_map(|(k, v)| Some((k.clone(), v.as_str()?.to_string()))).collect()
}
fn wear(kept: &Kept, cx: &mut App) { look::set(Look::read(|k| kept.get(k).map(String::as_str)), cx) }

/// Before the first window. `brought`: what came over from today's app, until the page has told its own.
pub(super) fn first(brought: impl FnOnce() -> Map<String, Value>, cx: &mut App) {
    let kept = place::load::<Kept>(FILE).unwrap_or_else(|| only_ours(&brought()));
    wear(&kept, cx);
}

impl Overlay {
    /// The page's words on how things look.
    pub(super) fn looks(&mut self, all: &Value, cx: &mut Context<Self>) {
        let Some(kept) = all.as_object().map(only_ours) else { return };
        if place::load::<Kept>(FILE).as_ref() != Some(&kept) { place::save(FILE, &kept) }
        self.wear(|cx| wear(&kept, cx), cx);
    }
    /// Picked in the price check's window. The page keeps it, and tells it at its next start.
    pub(super) fn keep_art(&mut self, art: Set, cx: &mut Context<Self>) {
        self.keep_look(look::ART[usize::from(self.game == Game::Poe2)], if art == Set::Poe2 { "poe2" } else { "poe1" }, "art", cx);
    }
    /// `act`: what the page calls it.
    pub(super) fn keep_look(&mut self, key: &str, to: &str, act: &str, cx: &mut Context<Self>) {
        let mut kept = place::load::<Kept>(FILE).unwrap_or_default();
        kept.insert(key.into(), to.into());
        place::save(FILE, &kept);
        self.wear(|cx| wear(&kept, cx), cx);
        self.to_page(&json!({ "id": "rail", "do": act, "arg": to }), cx);
    }
    /// What is open takes its new size where it stands.
    fn wear(&mut self, set: impl FnOnce(&mut App), cx: &mut Context<Self>) {
        let was = look::now();
        set(cx);
        if look::now() == was { return }
        self.stand(cx);
        self.redrawn();
        cx.notify();
    }
    /// The price check and its lists.
    pub(super) fn check_zoom(&self) -> f32 { look::now().check_zoom(self.check_font()) }
    /// "Price check window size", as its text size.
    pub(super) fn check_font(&self) -> f64 { self.settings.borrow().value["fontSize"].as_f64().unwrap_or(16.) }
    /// Size in the window's own look menu.
    pub(super) fn size_check(&mut self, font: f64, cx: &mut Context<Self>) {
        self.settings.borrow_mut().value["fontSize"] = font.into();
        self.save_settings();
        self.tools.read(cx).told();
        self.stand(cx);
        self.redrawn();
        cx.notify();
    }
    /// The icons over the game, the loot filter and its item card. The dock has sizes of its own.
    pub(super) fn panel_zoom(&self) -> f32 { look::now().panel_zoom(self.rect.h as f32 / self.scale) }
}
