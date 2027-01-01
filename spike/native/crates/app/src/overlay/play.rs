//! What the icons over the game need of the overlay, and what they ask of it.
//! The icons themselves are `woke_dock::play`.
use super::Overlay;
use crate::platform::{self, HitArea, Rect};
use gpui::{ClipboardItem, Context, Entity, Subscription, Window, prelude::*};
use serde_json::Value;
use woke_dock::play::{Play, PlayEvent, look};
use woke_ui::parts::moves;

/// The pinned cards.
const PINS: &str = "pins.json";
/// All the overlay keeps for them.
pub(super) struct Playing {
    pub icons: Entity<Play>,
    /// Some of them are to be seen while you play.
    pub seen: bool,
    /// Hears how the loot filter stands.
    pub filter: Option<Subscription>,
    _heard: Subscription,
}

/// `test`: a script plays, and clicks by what the log says of where things are.
/// `brought`: what came over from the app before this one.
pub(super) fn new(settings: woke_dock::Shared, test: bool, features: &woke_feature::Features, brought: impl FnOnce() -> serde_json::Map<String, Value>, window: &mut Window, cx: &mut Context<Overlay>) -> Playing {
    let play = cx.new(|cx| {
        let mut p = Play::new(settings, woke_panel::chart::local(0.) / 60_000., cx);
        let kept = super::place::load::<String>(PINS).or_else(|| {
            let pins = woke_dock::play::pins_before(brought().get("woke.pins")?.as_str()?)?;
            super::place::save(PINS, &pins);
            Some(pins)
        });
        p.stored_pins(kept.as_deref(), cx);
        crate::features::icons(features, &mut p, cx);
        if test { p.tell_where() }
        p
    });
    let _heard = cx.subscribe_in(&play, window, |this: &mut Overlay, _, e: &PlayEvent, w, cx| this.play_said(e, w, cx));
    Playing { icons: play, seen: false, filter: None, _heard }
}

impl Overlay {
    /// The game is there, the overlay has the keyboard, the settings are open:
    /// after anything that may have changed one of them.
    pub(super) fn playing(&mut self, cx: &mut Context<Self>) {
        let open = self.settings.borrow().widget("settings")["wmWants"] == "show";
        if self.notices.left_open.now(open, self.active) { self.on_screen(); cx.notify() }
        let covered = self.hidden || self.active && open;
        let (found, active) = (self.found, self.active);
        let seen = self.play.icons.update(cx, |p, cx| { p.state(found, active, covered, cx); p.core().wanted() });
        self.see_play(seen, cx);
        self.carried_state(covered, cx);
    }
    fn see_play(&mut self, on: bool, cx: &mut Context<Self>) {
        if std::mem::replace(&mut self.play.seen, on) == on { return }
        // The last of it may be a note.
        if !on { self.fades_out(moves::NOTE_GOES, cx) }
        self.on_screen()
    }
    pub(super) fn league_play(&self, cx: &mut Context<Self>) {
        self.play.icons.update(cx, |p, cx| p.league(&self.played.league, cx));
    }
    fn play_said(&mut self, e: &PlayEvent, window: &mut Window, cx: &mut Context<Self>) {
        match e {
            PlayEvent::Changed => {
                self.save_settings();
                self.apply_settings(cx);
                self.tools.read(cx).told();
                self.dock.update(cx, |_, cx| cx.notify());
            }
            PlayEvent::Shown(on) => {
                self.say(format!("dock over the game: {}", if *on { self.play.icons.read(cx).names() } else { "put away".into() }));
                self.see_play(*on, cx);
            }
            PlayEvent::Open(what) => self.open_from_play(*what, window, cx),
            PlayEvent::Overlay => platform::open_overlay_now(),
            PlayEvent::Settings(page) => self.open_page(page, cx),
            PlayEvent::Past { ts, all } => self.open_past(*ts, *all, window, cx),
            PlayEvent::Search(text) => platform::search_stash(text),
            PlayEvent::Copy(text) => cx.write_to_clipboard(ClipboardItem::new_string(text.clone())),
            PlayEvent::Page(what) => {
                // How a box to type in was left.
                if what["do"] == "press" || what["do"] == "blur" { self.say(format!("dock: {} {} {}", what["id"].as_str().unwrap_or_default(), what["do"].as_str().unwrap_or_default(), what["key"].as_str().unwrap_or_default())) }
                self.tools.read(cx).to_dock(what)
            }
            PlayEvent::Undo(own) => self.undone(*own, cx),
            PlayEvent::Restart => if !crate::updates::install_now() { self.end(true, cx) },
            PlayEvent::ShowNews(id) => self.show_news(id, window, cx),
            PlayEvent::Pins(text) => super::place::save(PINS, &Value::from(text.as_str())),
            PlayEvent::Keyboard(Some(area)) => platform::ask_keyboard(*area),
            PlayEvent::Keyboard(None) => platform::give_back_keyboard(),
            PlayEvent::Filter(what, arg) => self.filter_from_play(what, arg, window, cx),
            PlayEvent::Where(all) => if self.log { woke_ui::places::dock(all.clone()) },
            // Drawn again, the pages in windows make room for it.
            PlayEvent::Front => {}
            PlayEvent::Areas(areas) => {
                let areas: Vec<HitArea> = areas.iter().map(|a| HitArea { id: a.id, rect: Rect { x: a.rect.origin.x.0, y: a.rect.origin.y.0, w: a.rect.size.width.0, h: a.rect.size.height.0 }, takes: a.takes }).collect();
                self.icon_areas(areas);
            }
        }
        // These change nothing here, and the page's clock comes by all the time.
        if !matches!(e, PlayEvent::Page(_) | PlayEvent::Areas(_) | PlayEvent::Where(_) | PlayEvent::Pins(_) | PlayEvent::Keyboard(_)) { cx.notify() }
    }
    fn open_from_play(&mut self, what: look::Window, window: &mut Window, cx: &mut Context<Self>) {
        // One that was never opened gets its entry as it opens.
        let (id, kind) = match what {
            look::Window::Own(id) => (Some(id), self.settings.borrow_mut().widget_by_id(id).and_then(|w| w["wmType"].as_str().map(str::to_owned))),
            look::Window::New(kind) => (None, Some(kind.to_owned())),
        };
        self.say(format!("opened from its icon: {}{}", kind.as_deref().unwrap_or("nothing, its window is gone"), if id.is_none() { ", for the first time" } else { "" }));
        if kind.is_some() { self.picked_in_play(cx) }
        match kind.as_deref() {
            // It brings the overlay up itself.
            Some("woke-loot-filter") => return self.open_loot_at(None, window, cx),
            Some(kind) => self.open_tool(id, kind, &serde_json::Value::Null, window, cx),
            None => return,
        }
        if !self.active { platform::open_overlay_now() }
    }
    fn open_page(&mut self, page: &str, cx: &mut Context<Self>) {
        // It is only a part of its page there.
        if page.starts_with("woke-") { self.settings_at(serde_json::json!({ "kind": page }), cx) }
        else if page.eq_ignore_ascii_case("Icon Row") { self.settings_at(serde_json::json!({ "page": page, "find": page }), cx) } else { self.settings_page(Some(page), cx) }
        if !self.active { platform::open_overlay_now() }
    }
}
