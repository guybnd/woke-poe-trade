//! Settings › Look on the native windows, as the app keeps them (`woke_setup::looks`).
use super::Overlay;
use gpui::{App, Context};
use serde_json::json;
use woke_core::Game;
use woke_setup::looks::Looks;
use woke_ui::art::Set;
use woke_ui::look::{self, Look};

/// Before the first window.
pub(super) fn first(looks: &Looks, cx: &mut App) { look::set(Look::read(|k| looks.get(k)), cx) }

impl Overlay {
    /// They changed: here, on the page, or in the settings.
    pub(super) fn looks_changed(&mut self, cx: &mut Context<Self>) {
        let look = self.host.with_looks(|l| Look::read(|k| l.get(k)));
        self.wear(|cx| look::set(look, cx), cx);
    }
    /// Picked in the price check's window.
    pub(super) fn keep_art(&mut self, art: Set, cx: &mut Context<Self>) {
        self.keep_look(look::ART[usize::from(self.game == Game::Poe2)], if art == Set::Poe2 { "poe2" } else { "poe1" }, cx);
    }
    pub(super) fn keep_look(&mut self, key: &str, to: &str, cx: &mut Context<Self>) {
        self.host.change_looks(&json!({ key: to }));
        self.looks_changed(cx);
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
