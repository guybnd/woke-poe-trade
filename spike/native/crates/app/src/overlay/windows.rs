//! The tools' own windows (crates/window), and what on the overlay lies over what.
use super::*;
use serde_json::Value;
use woke_dock::play::notes::{Own, Place};
use woke_window::Told;

/// How long a window hidden by its menu can be had back: that is easily done by mistake.
const BACK_FOR: Duration = Duration::from_secs(10);

/// What can lie over something else.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Layer { /** The price check, and what stands in its place. */ Check, Loot, /** By its number in the settings. */ Tool(i64) }
/// The last one lies in front.
pub(super) struct Layers(Vec<Layer>);
impl Default for Layers { fn default() -> Layers { Layers(vec![Layer::Loot, Layer::Check]) } }
impl Layers {
    /// False: it is there.
    pub fn raise(&mut self, l: Layer) -> bool {
        if self.0.last() == Some(&l) { return false }
        self.0.retain(|x| *x != l);
        self.0.push(l);
        true
    }
    pub fn from_below(&self) -> impl DoubleEndedIterator<Item = Layer> + use<> { self.0.clone().into_iter() }
    /// Whether anything lies over it, seen or not.
    pub fn in_front(&self, l: Layer) -> bool { self.0.last() == Some(&l) }
    fn keep(&mut self, open: impl Fn(i64) -> bool) { self.0.retain(|l| !matches!(l, Layer::Tool(id) if !open(*id))) }
}

/// One that has the overlay to itself while it's open, as Settings has.
fn alone(w: &Value) -> bool { w["wmZorder"] == "exclusive" && w["wmWants"] == "show" }

impl Overlay {
    pub(super) fn raise(&mut self, l: Layer, cx: &mut Context<Self>) { if self.layers.raise(l) { cx.notify() } }
    /// They are drawn: not under Settings, nor under anything else of the page that has the overlay to itself.
    pub(super) fn windows_seen(&self) -> bool { self.active && !self.hidden && !self.settings.borrow().widgets().iter().any(alone) }

    pub(super) fn window_told(&mut self, e: &Told, cx: &mut Context<Self>) {
        match *e {
            Told::Front(id) => return self.raise(Layer::Tool(id), cx),
            Told::Kept(id) => {
                if let Some(entry) = self.settings.borrow_mut().widget_by_id(id) { self.windows.read(cx).keep(id, entry, cx) }
                self.windows_changed(cx);
            }
            Told::Shut { id, undo } => {
                self.settings.borrow_mut().set_open(id, false);
                self.windows_changed(cx);
                if undo { self.note_at("Window hidden. Open it again from its icon or All tools.", BACK_FOR, Place::Foot, Some(Own::Window(id)), cx) }
            }
            Told::ToGame => self.leave(cx),
        }
    }
    /// Their entries in the settings are others.
    fn windows_changed(&mut self, cx: &mut Context<Self>) {
        self.save_settings();
        self.tools.read(cx).told();
        self.dock.update(cx, |_, cx| cx.notify());
        cx.notify();
    }
    /// A tool's window, asked for: in front, with the keyboard, and at `to`.
    pub(super) fn open_own(&mut self, id: i64, to: &Value, window: &mut Window, cx: &mut Context<Self>) {
        // A check on screen to stay is kept beside it; one that goes with the mouse isn't.
        let stays = (self.active || self.pinned) && matches!(&self.open, Some(Open { shown: Shown::Window(_), .. }));
        if !stays { self.close(cx) }
        let shut: Vec<i64> = self.settings.borrow().widgets().iter().filter(|w| alone(w)).filter_map(|w| w["wmId"].as_i64()).collect();
        for id in shut { self.tools.update(cx, |t, cx| t.set(id, false, cx)) }
        let entry = {
            let mut s = self.settings.borrow_mut();
            s.set_open(id, true);
            let Some(w) = s.widget_by_id(id) else { return };
            w.clone()
        };
        let to = Some(to).filter(|t| !t.is_null());
        self.windows.update(cx, |w, cx| w.open(&entry, to, fade_now(), window, cx));
        self.windows_changed(cx);
    }
    pub(super) fn shut_own(&mut self, id: i64, cx: &mut Context<Self>) {
        self.windows.update(cx, |w, cx| w.shut(id, cx));
        self.settings.borrow_mut().set_open(id, false);
        self.windows_changed(cx);
    }
    /// Its own key: over the game it opens, and shuts again.
    pub(super) fn toggle_own(&mut self, id: i64, kind: &str, window: &mut Window, cx: &mut Context<Self>) {
        if self.active && self.windows.read(cx).is_open(id) { return self.shut_own(id, cx) }
        if !self.active { self.settings.borrow_mut().key_known(kind); }
        self.open_own(id, &Value::Null, window, cx);
        platform::send(Cmd::OpenOverlay);
    }
    /// The same as `open_tool`, from where there is no window at hand.
    pub(super) fn open_later(&mut self, id: Option<i64>, kind: &str, to: Value, cx: &mut Context<Self>) {
        let Some(win) = self.win else { return self.say(format!("not opened, no game yet: {kind}")) };
        let kind = match id { Some(id) => { let mut s = self.settings.borrow_mut(); s.widget_by_id(id).and_then(|w| w["wmType"].as_str()).unwrap_or_default().to_string() } None => kind.to_string() };
        let me = cx.weak_entity();
        cx.defer(move |cx| { let _ = win.update(cx, |_, w, cx| me.update(cx, |this, cx| { this.open_tool(id, &kind, &to, w, cx); if !this.active { platform::send(Cmd::OpenOverlay) } })); });
    }
    /// The settings changed: windows open, shut and move as they say. New entries get what they start with.
    pub(super) fn follow_windows(&mut self, cx: &mut Context<Self>) {
        let Some(win) = self.win else { return };
        let me = cx.weak_entity();
        cx.defer(move |cx| { let _ = win.update(cx, |_, w, cx| me.update(cx, |this, cx| {
            let s = this.settings.borrow();
            let poe2 = this.game == Game::Poe2;
            this.windows.update(cx, |all, cx| all.follow(s.widgets(), poe2, |kind| s.widget_on(kind), fade_now(), w, cx));
            drop(s);
            this.layers.keep(|id| this.windows.read(cx).is_open(id));
            cx.notify();
        })); });
    }
    /// True: an entry lacked something, so the settings are others now.
    pub(super) fn fill_entries(&mut self, cx: &mut Context<Self>) -> bool {
        let mut s = self.settings.borrow_mut();
        let windows = self.windows.read(cx);
        let mut changed = false;
        for w in s.value["widgets"].as_array_mut().into_iter().flatten() {
            let Some(first) = w["wmType"].as_str().and_then(|k| windows.first(k)) else { continue };
            if let Some(first) = first.as_object() { changed |= woke_settings::fresh::fill(w, first) }
        }
        changed
    }
    /// The window that lies over all else, unless that is a check or the loot filter.
    fn front_window(&self, cx: &App) -> Option<i64> {
        if !self.windows_seen() { return None }
        let front = self.layers.from_below().rev().find(|l| match l { Layer::Check => self.open.is_some(), Layer::Loot => self.loot_up.is_some(), Layer::Tool(id) => self.windows.read(cx).is_open(*id) });
        match front { Some(Layer::Tool(id)) => Some(id), _ => None }
    }
    /// What had the keyboard is gone: whose it is now.
    pub(super) fn front_focus(&self, cx: &App) -> Option<FocusHandle> { self.windows.read(cx).focus(self.front_window(cx)?, cx) }
    /// Escape, for the window in front. False: it had nothing open, or it's another's turn.
    pub(super) fn window_back_out(&mut self, w: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.dock.read(cx).has_popup() { return false }
        let Some(id) = self.front_window(cx) else { return false };
        self.windows.clone().update(cx, |a, cx| a.back_out(id, w, cx))
    }
    pub(super) fn window_drawn(&self, id: i64, cx: &App) -> Option<AnyElement> {
        if !self.windows_seen() { return None }
        Some(self.windows.read(cx).frame(id)?.clone().into_any_element())
    }
}

#[cfg(test)]
mod tests {
    use super::{Layer::*, Layers};
    #[test]
    fn the_one_pressed_last_lies_in_front() {
        let mut l = Layers::default();
        assert!(l.in_front(Check) && !l.raise(Check));
        assert!(l.raise(Tool(3)) && l.raise(Tool(4)) && l.raise(Loot) && l.raise(Tool(3)));
        assert_eq!(l.from_below().collect::<Vec<_>>(), [Check, Tool(4), Loot, Tool(3)]);
        l.keep(|id| id == 4);
        assert_eq!(l.from_below().collect::<Vec<_>>(), [Check, Tool(4), Loot]);
    }
}
