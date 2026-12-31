//! The player's settings, put to use once they are read or changed.
use super::*;

impl Overlay {
    /// What the app's own switches decide.
    pub(super) fn apply_prefs(&self, cx: &mut Context<Self>) {
        let (prefs, s) = (self.host.setup.prefs(), self.settings.borrow());
        let price = s.widget("price-check");
        let now = crate::web::Settings { builtin_browser: price["builtinBrowser"] == true, circle: price["showCursor"] != false, stash_reader: prefs.stash_reader };
        self.web.update(cx, |w, _| w.settings = now);
        if !self.titled { platform::send(Cmd::Titles(woke_setup::game::titles(&self.own_title, prefs.game, prefs.last_game))) }
    }
    /// What the Price check page says, for the next checks and the trade client.
    pub(super) fn apply_choices(&self, cx: &mut Context<Self>) {
        let c = Choices::read(&self.settings.borrow().value, self.game == Game::Poe2);
        // One typed in Settings goes before who is signed in.
        let account = Some(c.account.trim()).filter(|a| !a.is_empty()).or(self.health.account.as_deref()).unwrap_or_default().to_string();
        if let Some((m, _)) = &self.market { m.client.set_options(ClientOptions { api_latency_seconds: c.latency, account_name: account, ..m.client.options() }) }
        if let Some(b) = &self.books { b.kit.set_player(c); b.kit.choices.know(Ticks::read(&self.settings.borrow().value)); b.kit.set_unit(woke_choices::unit(&self.settings.borrow().value, self.game == Game::Poe2)) }
        self.know_maps(cx);
        self.lend(cx);
        self.marks_know(cx);
    }
    /// The hotkeys and what else the game side needs, from the settings as they are now.
    pub(super) fn apply_settings(&mut self, cx: &mut Context<Self>) {
        let filled = self.fill_entries(cx);
        if self.keep_tips() || filled { self.save_settings() }
        if filled { self.tools.read(cx).told() }
        self.apply_prefs(cx);
        self.follow_unit(cx);
        self.apply_choices(cx);
        self.loot_settings(cx);
        self.follow_league(cx);
        self.search_anew(cx);
        let s = self.settings.borrow();
        let on = |k: &str| s.value[k] == true;
        let moves = s.value["animations"] != false && platform::windows_moves();
        woke_panel::set_moving(moves);
        cx.set_reduce_motion(!moves);
        platform::send(Cmd::RestoreClipboard(on("restoreClipboard")));
        platform::send(Cmd::StashScroll(on("stashScroll")));
        platform::send(Cmd::Hotkeys(s.shortcuts()));
        let keys = on("logKeys");
        drop(s);
        self.tell_tick_keys(cx);
        self.tools.update(cx, |t, cx| t.needs(cx));
        self.see_features(cx);
        self.play.icons.update(cx, |p, cx| p.settings(cx));
        self.see_health(cx);
        self.see_tray();
        self.follow_windows(cx);
        // Another settings file of the game may have been picked.
        let host = self.host.clone();
        cx.background_spawn(async move { host.setup.read_game_config() }).detach();
        if std::mem::replace(&mut self.notices.keys, keys) != keys { platform::send(Cmd::LogKeys(keys)); self.on_screen(); cx.notify() }
    }
    pub(super) fn features_settings(&self) { if self.hosted == Some(self.game) { let s = self.settings.borrow(); self.host.features.settings(&|kind| s.widget_on(kind)) } }
    pub(super) fn see_tray(&self) {
        let s = self.settings.borrow();
        let text = |k: &str| s.value[k].as_str().unwrap_or("").to_string();
        crate::tray::set(crate::tray::Now { found: self.found, key: text("overlayKey"), icon: text("appIcon") });
    }
    /// Craft's key as the player set it, "" for none. None: Craft is off.
    pub(super) fn craft_key(&self) -> Option<String> {
        let s = self.settings.borrow();
        let key = match &s.widget("woke-craft")["hotkey"] { serde_json::Value::Null if s.widget("woke-craft").is_null() => "Alt + C", k => k.as_str().unwrap_or("") };
        s.widget_on("woke-craft").then(|| key.into())
    }
    /// The price check's hammer.
    pub(super) fn craft_help(&self) -> Option<SharedString> {
        self.craft_key().map(|key| if key.is_empty() { "Craft this item: try currency on it".into() } else { format!("Craft this item: try currency on it ({key} on an item in game)").into() })
    }
    /// The key that keeps a check under the mouse open.
    pub(super) fn hold(&self) -> Hold { if self.settings.borrow().widget("price-check")["hotkeyHold"] == "Alt" { Hold::Alt } else { Hold::Ctrl } }
    pub(super) fn pin_key(&self) -> Option<String> { self.settings.borrow().widget("price-check")["wokePinKey"].as_str().filter(|k| !k.is_empty()).map(Into::into) }
    /// Unticks every mod of a check, and ticks the best.
    pub(super) fn tick_keys(&self) -> [Option<String>; 2] { woke_settings::keys::tick_keys(self.settings.borrow().widget("price-check")) }
    pub(super) fn save_settings(&self) {
        self.keep_prices();
        if self.trial { return }
        self.keep_order();
        let s = self.settings.borrow();
        // One that has the overlay to itself (Settings) doesn't open with the next start.
        // What of ours is alone (Item info, the map check) isn't opened by the settings at all.
        let alone = |w: &serde_json::Value| w["wmZorder"] == "exclusive" && w["wmWants"] == "show";
        if !s.widgets().iter().any(alone) {
            self.host.save(&s.value);
            drop(s);
            return self.features_settings()
        }
        let mut shut = s.value.clone();
        for w in shut["widgets"].as_array_mut().into_iter().flatten().filter(|w| alone(w)) { w["wmWants"] = "hide".into() }
        self.host.save(&shut);
        drop(s);
        self.features_settings();
    }
    /// "Prices in", from the list: the window or the card, and the list with it.
    pub(super) fn show_in(&mut self, unit: PriceUnit, cx: &mut Context<Self>) {
        self.wear_unit(unit, cx);
        self.keep_unit(unit, cx);
    }
    pub(super) fn keep_unit(&mut self, unit: PriceUnit, cx: &mut Context<Self>) {
        self.marks_know(cx);
        if !woke_choices::keep_unit(&mut self.settings.borrow_mut().value, self.game == Game::Poe2, unit) { return }
        self.save_settings();
        self.tools.read(cx).told();
    }
    /// It was picked in Settings, or on a page.
    pub(super) fn follow_unit(&mut self, cx: &mut Context<Self>) {
        let unit = woke_choices::unit(&self.settings.borrow().value, self.game == Game::Poe2);
        if self.books.as_ref().is_some_and(|b| b.kit.unit() != unit) { self.wear_unit(unit, cx) }
    }
    pub(super) fn wear_unit(&mut self, unit: PriceUnit, cx: &mut Context<Self>) {
        if let Some(b) = &self.books { b.kit.set_unit(unit) }
        if let Some(f) = &self.filter { f.update(cx, |f, cx| f.show_in(unit, cx)) }
        match self.open.as_ref().map(|o| &o.shown) {
            Some(Shown::Window(Checked { view: View::Check(p), .. })) => p.clone().update(cx, |p, cx| p.pick_unit(unit, cx)),
            Some(Shown::Card { card, side, .. }) => {
                let (card, side) = (card.clone(), side.clone());
                card.update(cx, |c, cx| c.set_unit(unit, cx));
                side.update(cx, |s, cx| s.set_unit(unit, cx));
            }
            _ => {}
        }
    }
}
