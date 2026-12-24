//! The filter follows where you are (store.ts): the area's level for what an
//! item does there, and the Strictness your last maps ask for. That switches in
//! town or your hideout only, and saves; the game reads it once you reload.
use crate::areas::Areas;
use crate::ladder::{KEY, push_area};
use crate::model::{Filter, FilterEvent};
use gpui::{Context, SharedString};
use std::time::Duration;
use woke_loot::LEVEL_NAMES;

/// The log names an area while its loading screen is still up.
const LOADED: Duration = Duration::from_secs(4);
/// The level of an area nothing is known of yet, unless the settings say another.
const ANY_AREA: f64 = 83.;

/// The Strictness before a switch, and whether undoing it pauses auto.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Back { pub level: usize, pub paused: bool }
/// A switch on its way to the file: what to say when it's there, and how things were.
pub(crate) struct Switch { said: Option<SharedString>, was: Back, undo: Back, /** Yours, not the maps'. */ yours: bool }

#[derive(Default)]
pub(crate) struct Follow {
    /// Area levels of your last maps, or campaign zones.
    recent: Vec<f64>,
    area: Option<f64>,
    town: Option<bool>,
    /// Grows with every area: a wait from before it is over.
    turn: u64,
    /// The level it said it waits with, until you save.
    held: Option<usize>,
    switch: Option<Switch>,
    /// Told that a filter you saved waits for a reload, and one new prices went into.
    reminded: bool,
    reminded_prices: bool,
}

impl Filter {
    /// "Generating level 83 area "MapWorldsStrand"" in the game's log: live
    /// lines only, not what is read back from before.
    pub fn entered(&mut self, id: &str, level: u32, cx: &mut Context<Self>) {
        let shapes;
        let areas = match self.areas() { Some(a) => a, None => { shapes = Areas::shapes(self.poe2()); &shapes } };
        let (town, ladder) = (areas.town(id), areas.ladder(id));
        let f = &mut self.follow;
        f.town = Some(town);
        f.turn += 1;
        if !town {
            f.area = Some(level.into());
            if ladder { push_area(&mut f.recent, level.into()) }
        } else {
            let turn = f.turn;
            // The game rewrites its settings now and then: this is when a filter it couldn't load shows up.
            self.look_at_game(Duration::ZERO, cx);
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(LOADED).await;
                let _ = this.update(cx, |f, cx| if f.follow.turn == turn && !f.follow_maps(cx) { f.remind(cx) });
            }).detach();
        }
        cx.notify();
    }
    /// The area you're in, or were in last; not towns.
    pub fn area_now(&self) -> Option<f64> { self.follow.area }
    /// The one items are looked up in.
    pub fn area_level(&self) -> f64 {
        self.follow.area.unwrap_or_else(|| self.cfg.rest.get("fallbackAreaLevel").and_then(|v| v.as_f64()).map_or(ANY_AREA, |n| n.clamp(1., 100.)))
    }
    /// None until the log names an area.
    pub fn in_town(&self) -> Option<bool> { self.follow.town }
    /// What auto would pick, while you've paused it and it's another than yours.
    pub fn wanted(&self) -> Option<usize> { let a = self.auto(); self.auto_pick().filter(|l| a.on && a.paused && *l != self.cfg.level) }
    fn auto_pick(&self) -> Option<usize> { Some(self.auto().level_for(self.follow.recent.iter().copied().reduce(f64::max)?)) }

    /// A level picked on the dock's card. Auto's own pick isn't taking over from it.
    pub fn pick_level(&mut self, level: usize, cx: &mut Context<Self>) {
        if !self.ready() || self.busy() { return }
        let (level, mut auto) = (level.min(6), self.auto());
        let (was, wanted) = (Back { level: self.cfg.level, paused: auto.paused }, self.auto_pick() == Some(level));
        if level == was.level {
            if auto.on && auto.paused && wanted { auto.paused = false; self.keep_apart(KEY, auto.save(), cx) }
            // Moved with the slider and not saved: now it's meant.
            if self.last_save().is_some_and(|s| s.level != level) { self.save_quietly(true, cx) }
            return;
        }
        let edits = self.edited();
        if auto.on { auto.paused = !wanted }
        self.cfg.rest.insert(KEY.into(), auto.save());
        let said = if edits { Some(format!("Loot filter: {}. Your unsaved edits were saved with it.", LEVEL_NAMES[level])) }
            else { (self.disk_in_game() && self.reload().is_none()).then(|| format!("Loot filter: {}. Reload it in the game's options to use it.", LEVEL_NAMES[level])) };
        self.switch_to(level, Switch { said: said.map(Into::into), was, undo: was, yours: true }, cx);
    }
    /// "Back to auto", and Resume.
    pub fn resume_auto(&mut self, cx: &mut Context<Self>) {
        let mut auto = self.auto();
        auto.paused = false;
        self.keep_apart(KEY, auto.save(), cx);
        self.follow_maps(cx);
        if self.follow.recent.is_empty() { cx.emit(FilterEvent::Toast("Auto strictness is back on. It picks a level from your next map.".into())) }
    }
    /// Undo of a switch: the level, and auto as it was or held.
    pub fn undo_switch(&mut self, to: Back, cx: &mut Context<Self>) {
        if !self.ready() || self.busy() { return }
        let was = Back { level: self.cfg.level, paused: self.auto().paused };
        self.pause(to.paused);
        self.switch_to(to.level, Switch { said: None, was, undo: was, yours: true }, cx);
    }

    /// Switches to what your last maps ask for. False when there's nothing to switch.
    fn follow_maps(&mut self, cx: &mut Context<Self>) -> bool {
        // A filter you never saved has no file to keep up.
        if !self.ready() || self.busy() || self.last_save().is_none() { return false }
        let Some(to) = self.auto().target(&self.follow.recent).filter(|l| *l != self.cfg.level) else { return false };
        // A switch saves, and you haven't said your changes are ready for the game.
        if self.dirty() {
            if self.follow.held.replace(to) != Some(to) { cx.emit(FilterEvent::Toast(format!("Auto strictness wants {}, but waits until you save your changes.", LEVEL_NAMES[to]).into())) }
            return false;
        }
        self.follow.held = None;
        let top = self.follow.recent.iter().copied().fold(0., f64::max);
        let was = Back { level: self.cfg.level, paused: self.auto().paused };
        let said = format!("Loot filter: {}, for area level {top} maps.{}", LEVEL_NAMES[to], self.reload_hint().map(|h| format!(" {h}")).unwrap_or_default());
        self.switch_to(to, Switch { said: Some(said.into()), was, undo: Back { paused: true, ..was }, yours: false }, cx);
        true
    }
    fn switch_to(&mut self, level: usize, s: Switch, cx: &mut Context<Self>) {
        let yours = s.yours;
        self.follow.switch = Some(s);
        self.save_quietly(yours, cx);
        self.edit(cx, |c| { c.level = level; c.presets.currency.mult = None });
    }
    /// The switch reached the file, or didn't: then it's back to the level the file has.
    pub(crate) fn switched(&mut self, saved: bool, asked: bool, cx: &mut Context<Self>) {
        let Some(s) = self.follow.switch.take() else { return };
        if saved {
            // The game reads it only when you say so; a save of yours just did.
            if !asked { self.wait_for_reload() }
            if let Some(t) = s.said { cx.emit(FilterEvent::Switched(t, s.undo)) }
            return;
        }
        let tried = LEVEL_NAMES[self.cfg.level];
        self.pause(s.was.paused);
        self.edit(cx, |c| c.level = s.was.level);
        cx.emit(FilterEvent::Toast(format!("Couldn't switch to {tried}.{}", self.error.as_ref().map(|e| format!(" {e}")).unwrap_or_default()).into()));
    }
    /// Another profile: what was on its way is that one's.
    pub(crate) fn follow_reset(&mut self) { (self.follow.switch, self.follow.held) = (None, None) }
    pub(crate) fn remind_again(&mut self) { self.follow.reminded = false }
    /// The game has read it.
    pub(crate) fn remind_afresh(&mut self) { (self.follow.reminded, self.follow.reminded_prices) = (false, false) }

    pub(crate) fn switches(&self) -> bool { self.follow.switch.is_some() }
    fn busy(&self) -> bool { self.saving || self.switches() }
    fn pause(&mut self, paused: bool) {
        let mut auto = self.auto();
        auto.paused = paused;
        self.cfg.rest.insert(KEY.into(), auto.save());
    }
    /// How a filter that's saved gets into the game, when there is a way.
    fn reload_hint(&self) -> Option<String> {
        self.reload()?;
        Some(match self.hotkey("reloadHotkey") { Some(k) => format!("Press {k} to use it."), None => "Click its dock icon to use it.".into() })
    }
    /// In town, once: a saved filter waits. A command of ours only ever follows a key or a click.
    fn remind(&mut self, cx: &mut Context<Self>) {
        let Some(hint) = self.reload_hint() else { return };
        let (yours, prices) = (self.waits_for_reload() && !self.follow.reminded, self.prices_wait() && !self.follow.reminded_prices);
        if !yours && !prices { return }
        // One reminder covers both.
        self.follow.reminded_prices = true;
        self.follow.reminded |= yours;
        let said = if self.is_new_in_game() { "Saved as a new filter file, which the game can't see yet: in Options › Game, press Reload next to Item Filter, then press Reload now.".into() }
            else { format!("{} {hint}", if yours { "Loot filter saved." } else { self.why_waiting().note() }) };
        cx.emit(FilterEvent::Toast(said.into()));
    }
}
