//! What the icons over the game need of the overlay, and what they ask of it.
//! The icons themselves are `woke_dock::play`.
use super::Overlay;
use crate::platform::{self, Cmd, HitArea, Rect};
use crate::tools::READY;
use gpui::{ClipboardItem, Context, Entity, Window, prelude::*};
use serde_json::{Value, json};
use woke_dock::play::{Play, PlayEvent};
use woke_pages::Said;

pub(super) fn new(settings: woke_dock::Shared, window: &mut Window, cx: &mut Context<Overlay>) -> (Entity<Play>, gpui::Subscription) {
    let play = cx.new(|cx| {
        let mut p = Play::new(settings, woke_panel::chart::local(0.) / 60_000., cx);
        p.stored_pins(super::place::load::<String>("pins.json").as_deref(), super::place::load::<String>("pin-scale.json").as_deref(), cx);
        p
    });
    let said = cx.subscribe_in(&play, window, |this: &mut Overlay, _, e: &PlayEvent, w, cx| this.play_said(e, w, cx));
    (play, said)
}

impl Overlay {
    /// The game is there, the overlay has the keyboard, the settings are open:
    /// after anything that may have changed one of them.
    pub(super) fn playing(&mut self, cx: &mut Context<Self>) {
        let covered = self.active && self.settings.borrow().widget("settings")["wmWants"] == "show";
        let (found, active) = (self.found, self.active);
        let seen = self.play.update(cx, |p, cx| { p.state(found, active, covered, cx); p.core().wanted() });
        self.see_play(seen);
    }
    fn see_play(&mut self, on: bool) { if std::mem::replace(&mut self.play_seen, on) != on { self.on_screen() } }
    /// Prices and the league, for the bosses' worth.
    pub(super) fn price_play(&self, cx: &mut Context<Self>) {
        let Some((market, _)) = &self.market else { return };
        let (book, league) = (market.prices.book(), self.league.clone());
        self.play.update(cx, |p, cx| p.prices(Some(book), &league, cx));
    }
    fn play_said(&mut self, e: &PlayEvent, window: &mut Window, cx: &mut Context<Self>) {
        match e {
            PlayEvent::Changed => {
                self.save_settings();
                self.apply_settings(cx);
                self.tools.read(cx).told();
                self.dock.update(cx, |_, cx| cx.notify());
            }
            PlayEvent::Shown(on) => self.see_play(*on),
            PlayEvent::Open(id) => self.open_from_play(*id, window, cx),
            PlayEvent::Settings(page) => self.open_page(page, cx),
            PlayEvent::Search(text) => self.asked(&Said::StashSearch(text.clone()), window, cx),
            PlayEvent::Copy(text) => cx.write_to_clipboard(ClipboardItem::new_string(text.clone())),
            PlayEvent::Page(what) => self.tools.read(cx).to_dock(what),
            // The page knows each line's own place.
            PlayEvent::ShowNews(id) => { platform::send(Cmd::OpenOverlay); self.tools.read(cx).to_dock(&json!({ "id": "whats-new", "do": "show", "arg": id })) }
            PlayEvent::Pins(text) => super::place::save("pins.json", &Value::from(text.as_str())),
            PlayEvent::Keyboard(Some(area)) => platform::ask_keyboard(*area),
            PlayEvent::Keyboard(None) => platform::give_back_keyboard(),
            PlayEvent::Filter(what, arg) => self.filter_from_play(what, arg, window, cx),
            PlayEvent::Areas(areas) => {
                let areas: Vec<HitArea> = areas.iter().map(|a| HitArea { id: a.id, rect: Rect { x: a.rect.origin.x.0, y: a.rect.origin.y.0, w: a.rect.size.width.0, h: a.rect.size.height.0 }, takes: a.takes }).collect();
                platform::set_hit_areas(&areas);
            }
        }
        cx.notify();
    }
    fn open_from_play(&mut self, id: i64, window: &mut Window, cx: &mut Context<Self>) {
        let kind = self.settings.borrow_mut().widget_by_id(id).and_then(|w| w["wmType"].as_str().map(str::to_owned));
        match kind.as_deref() {
            Some("woke-loot-filter") => return self.open_loot_at(None, window, cx),
            Some(kind) if READY.contains(&kind) => self.tools.update(cx, |t, cx| t.set(id, true, cx)),
            Some(kind) => self.other(kind, window, cx),
            None => return,
        }
        if !self.active { platform::send(Cmd::OpenOverlay) }
    }
    fn open_page(&mut self, page: &str, cx: &mut Context<Self>) {
        let id = {
            let mut s = self.settings.borrow_mut();
            let Some(w) = s.widget_mut("settings") else { return };
            let mut flags: Vec<Value> = w["wmFlags"].as_array().cloned().unwrap_or_default();
            flags.retain(|f| !f.as_str().is_some_and(|f| f.starts_with("settings::page=")));
            flags.push(format!("settings::page={page}").into());
            w["wmFlags"] = flags.into();
            w["wmId"].as_i64()
        };
        if let Some(id) = id { self.tools.update(cx, |t, cx| t.set(id, true, cx)) }
        if !self.active { platform::send(Cmd::OpenOverlay) }
    }
}
