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
/// Picked here while there was no page to keep it: art and size. It hears them as it starts.
const OWED: &str = "looks-owed.json";
const SIZE: &str = "woke.uiSize";
type Kept = BTreeMap<String, String>;
/// As the page is told a look.
fn told(key: &str, v: &str) -> Value { json!({ "id": "rail", "do": if key == SIZE { "ui-size" } else { "art" }, "arg": v }) }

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
        let Some(mut kept) = all.as_object().map(only_ours) else { return };
        // It wasn't told of these yet.
        kept.extend(place::load::<Kept>(OWED).unwrap_or_default());
        if place::load::<Kept>(FILE).as_ref() != Some(&kept) { place::save(FILE, &kept) }
        self.wear(|cx| wear(&kept, cx), cx);
    }
    /// Picked in the price check's window.
    pub(super) fn keep_art(&mut self, art: Set, cx: &mut Context<Self>) {
        self.keep_look(look::ART[usize::from(self.game == Game::Poe2)], if art == Set::Poe2 { "poe2" } else { "poe1" }, cx)
    }
    /// What the dock has for the page. A look is seen at once, and kept also with no page.
    pub(super) fn dock_page(&mut self, what: &Value, cx: &mut Context<Self>) {
        match (what["do"].as_str(), what["arg"].as_str()) {
            (Some("art"), Some(v)) => self.keep_look(look::ART[usize::from(self.game == Game::Poe2)], v, cx),
            (Some("ui-size"), Some(v)) => self.keep_look(SIZE, v, cx),
            _ => self.to_page(what, cx),
        }
    }
    /// The page keeps it. With none it is owed: the next one hears it as it starts.
    fn keep_look(&mut self, key: &str, v: &str, cx: &mut Context<Self>) {
        let mut kept = place::load::<Kept>(FILE).unwrap_or_default();
        kept.insert(key.into(), v.into());
        place::save(FILE, &kept);
        let mut owed = place::load::<Kept>(OWED).unwrap_or_default();
        let was = owed.clone();
        if self.tools.read(cx).hears() { owed.remove(key); self.to_page(&told(key, v), cx) } else { owed.insert(key.into(), v.into()); }
        if owed != was { place::save(OWED, &owed) }
        self.wear(|cx| wear(&kept, cx), cx);
    }
    /// The page listens from here on. It starts with what it kept itself: what changed since then, it's told.
    pub(super) fn page_is_up(&mut self, cx: &mut Context<Self>) {
        // The other game's art waits for that game's page.
        let other = look::ART[usize::from(self.game != Game::Poe2)];
        let (later, now): (Kept, Kept) = place::load::<Kept>(OWED).unwrap_or_default().into_iter().partition(|(k, _)| k == other);
        if !now.is_empty() { place::save(OWED, &later) }
        for (k, v) in now { self.to_page(&told(&k, &v), cx) }
        if self.hidden { self.to_page(&json!({ "id": "rail", "do": "panels-hidden", "arg": "1" }), cx) }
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
