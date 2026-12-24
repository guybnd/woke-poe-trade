//! The pages' own copy of what they say of the loot filter, see `woke_filter_ui::page`.
use super::Overlay;
use gpui::Context;
use woke_core::Game;
use woke_filter_ui::page::meet;

impl Overlay {
    /// The filter changed, or the settings did.
    pub(super) fn loot_page(&mut self, cx: &mut Context<Self>) {
        let Some(filter) = self.filter.clone() else { return };
        let (rules, file) = { let f = filter.read(cx); if !f.ready() { return } (f.cfg.build_rules, f.file()) };
        let (taken, changed) = match self.settings.borrow_mut().widget_mut("woke-loot-filter") { Some(w) => meet(w, self.game == Game::Poe2, &rules, &file), None => return };
        if let Some(to) = taken { filter.update(cx, |f, cx| f.edit(cx, |c| c.build_rules = to)) }
        if changed { self.settings_changed_here(cx) }
    }
}
