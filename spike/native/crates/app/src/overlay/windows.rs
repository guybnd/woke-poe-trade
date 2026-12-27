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
pub(super) struct Layers(Vec<Layer>, /** The tools' windows were in sight as last drawn. */ bool, Option<Picked>);
/// A tool picked while you play is what the overlay opens with: the others are out of sight until it opens again.
struct Picked { /** In sight, with those opened since. */ seen: Vec<Layer>, /** The overlay is on its way for it. */ since: Instant }
/// It has come by then, or it won't.
const COMES: Duration = Duration::from_secs(3);
impl Default for Layers { fn default() -> Layers { Layers(vec![Layer::Loot, Layer::Check], false, None) } }
impl Layers {
    /// False: it is there.
    pub fn raise(&mut self, l: Layer) -> bool {
        let back = self.aside(l);
        if back && let Some(p) = &mut self.2 { p.seen.push(l) }
        if self.0.last() == Some(&l) { return back }
        self.0.retain(|x| *x != l);
        self.0.push(l);
        true
    }
    /// From here on only what is raised is seen, and `stays`.
    pub fn pick(&mut self, stays: Vec<Layer>) { self.2 = Some(Picked { seen: stays, since: Instant::now() }) }
    /// The overlay came or went: without a pick just now all are seen again.
    pub fn turned(&mut self, on: bool, now: Instant) { if self.2.as_ref().is_some_and(|p| !on || now.saturating_duration_since(p.since) > COMES) { self.2 = None } }
    /// Open but out of sight. Never a check: one that isn't pinned went.
    pub fn aside(&self, l: Layer) -> bool { l != Layer::Check && self.2.as_ref().is_some_and(|p| !p.seen.contains(&l)) }
    /// What was raised since the start, the lowest first: the filter's window isn't back yet.
    fn over_loot(&self) -> impl Iterator<Item = Layer> + '_ { self.0.iter().copied().skip_while(|l| *l != Layer::Loot).skip(1) }
    /// Those that lie over the filter's window as it comes back: by the numbers kept (`over`), and what was raised before.
    pub fn over_the_filter(&self, over: impl Fn(Layer) -> bool) -> Vec<Layer> {
        let raised: Vec<Layer> = self.over_loot().collect();
        self.0.iter().copied().filter(|l| *l != Layer::Loot && (raised.contains(l) || over(*l))).collect()
    }
    pub fn from_below(&self) -> impl DoubleEndedIterator<Item = Layer> + use<> { self.0.clone().into_iter() }
    #[cfg(test)]
    pub fn in_front(&self, l: Layer) -> bool { self.0.last() == Some(&l) }
    /// Those open now, the lowest first: one that came by itself lies under what was there.
    fn follow(&mut self, open: &[i64]) {
        self.0.retain(|l| !matches!(l, Layer::Tool(id) if !open.contains(id)));
        let new: Vec<Layer> = open.iter().map(|id| Layer::Tool(*id)).filter(|l| !self.0.contains(l)).collect();
        self.0.splice(0..0, new);
    }
}

/// One of the page that has the overlay to itself while it's open, as Settings has.
fn alone(w: &Value) -> bool { w["wmZorder"] == "exclusive" && w["wmWants"] == "show" && !w["wmType"].as_str().is_some_and(|k| matches!(opens(k), Opens::Native | Opens::Search)) }

impl Overlay {
    pub(super) fn raise(&mut self, l: Layer, cx: &mut Context<Self>) { if self.layers.raise(l) { cx.notify() } }
    /// They are drawn: not under Settings, nor under anything else of the page that has the overlay to itself, nor under a check that isn't pinned.
    pub(super) fn windows_seen(&self) -> bool { self.active && !self.hidden && !self.search.up && !self.card_alone() && !self.settings.borrow().widgets().iter().any(alone) }

    /// The window that has the overlay to itself now (`Body::ALONE`), or the search: all else is out of sight.
    pub(super) fn by_itself(&self, cx: &App) -> Option<i64> {
        if self.search_seen() { return Some(search::ALONE) }
        self.windows.read(cx).alone().filter(|_| self.windows_seen())
    }
    /// A check out of sight feels no mouse, and the trade site beside it goes with it.
    fn cover_check(&mut self, cx: &mut Context<Self>) {
        let alone = self.by_itself(cx);
        let aside = self.put_aside();
        self.dock.update(cx, |d, _| (d.alone, d.aside) = (alone, aside));
        let covered = alone.is_some();
        if std::mem::replace(&mut self.covered, covered) == covered || self.open.is_none() { return }
        if covered { self.hovered = false; self.rest.mouse(false); }
        self.feel();
        if self.active { self.show_trade(self.trade_seen(cx), cx) }
    }
    /// The pinned ones (`Body::PIN`) are drawn while you play, but not under a price check that goes with the mouse, as today.
    pub(super) fn stays_seen(&self) -> bool { self.stays && self.in_game && !self.active && !self.hidden && (self.pinned || !self.open.as_ref().is_some_and(|o| o.fade.is_some())) }
    /// Those, under all else: a click in play goes to what has a place to click, or to the game.
    pub(super) fn stays_drawn(&self, cx: &App) -> Vec<AnyElement> {
        if !self.stays_seen() { return vec![] }
        self.layers.from_below().filter_map(|l| match l { Layer::Tool(id) => self.windows.read(cx).frame(id).filter(|f| f.read(cx).stays()).map(|f| f.clone().into_any_element()), _ => None }).collect()
    }
    /// A pinned one opened or shut, or another is pinned: it keeps the overlay's window up.
    pub(super) fn see_stays(&mut self, cx: &mut Context<Self>) {
        let now = self.windows.read(cx).any_stays(cx);
        if std::mem::replace(&mut self.stays, now) != now { self.on_screen(); cx.notify() }
    }
    /// A tool is picked while you play: the overlay comes with it alone. What is pinned was in sight already.
    pub(super) fn picked_in_play(&mut self, cx: &App) {
        if self.active { return }
        let windows = self.windows.read(cx);
        let stays = windows.open_ones().filter(|id| windows.frame(*id).is_some_and(|f| f.read(cx).stays())).map(Layer::Tool).collect();
        self.layers.pick(stays);
    }
    /// By their numbers in the settings.
    pub(super) fn put_aside(&self) -> Vec<i64> {
        let s = self.settings.borrow();
        s.widgets().iter().filter(|w| w["wmWants"] == "show").filter_map(|w| { let id = w["wmId"].as_i64()?; self.layers.aside(if w["wmType"] == "woke-loot-filter" { Layer::Loot } else { Layer::Tool(id) }).then_some(id) }).collect()
    }
    /// Which lies over which goes to the settings too, for the next start.
    pub(super) fn keep_order(&self) {
        // Somebody is reading them: the next save has it.
        let Ok(mut s) = self.settings.try_borrow_mut() else { return };
        let loot = s.widget("woke-loot-filter")["wmId"].as_i64().filter(|_| self.loot_up.is_some());
        let open: Vec<i64> = self.layers.from_below().filter_map(|l| match l { Layer::Tool(id) => Some(id), Layer::Loot => loot, Layer::Check => None }).collect();
        s.lie_so(&open);
    }
    /// The lowest first, without what is out of sight for a window that is alone (`Body::ALONE`).
    pub(super) fn layers_drawn(&self, cx: &App) -> Vec<Layer> {
        let alone = self.by_itself(cx);
        self.layers.from_below().filter(|l| alone.is_none_or(|id| *l == Layer::Tool(id)) && !self.layers.aside(*l)).collect()
    }
    pub(super) fn loot_seen(&self, cx: &App) -> bool { self.loot_up.is_some() && !self.layers.aside(Layer::Loot) && !self.hidden && !self.check_alone() && self.by_itself(cx).is_none() }
    /// The open windows: out of sight, what is scrolled in them stays where it was.
    pub(super) fn kept_scrolled(&self, cx: &App) -> Vec<EntityId> {
        let windows = self.windows.read(cx);
        windows.open_ones().filter_map(|id| Some(windows.frame(id)?.entity_id())).chain(self.loot_up.as_ref().map(|w| w.editor.entity_id())).collect()
    }
    /// Something else is opened: one that is alone goes for it, and the search. `but`: that one is asked for itself.
    pub(super) fn shut_alone(&mut self, but: Option<i64>, cx: &mut Context<Self>) {
        self.shut_search(cx);
        self.lent = false;
        while let Some(id) = self.windows.read(cx).alone().filter(|id| Some(*id) != but) { self.shut_own(id, cx) }
    }
    /// The page's windows that have the overlay to themselves shut.
    pub(super) fn pages_give_way(&mut self, cx: &mut Context<Self>) {
        let shut: Vec<i64> = self.settings.borrow().widgets().iter().filter(|w| alone(w)).filter_map(|w| w["wmId"].as_i64()).collect();
        for id in shut { self.tools.update(cx, |t, cx| t.set(id, false, cx)) }
    }
    /// A tool's window on the page, asked for.
    pub(super) fn open_page_tool(&mut self, id: i64, cx: &mut Context<Self>) {
        self.shut_alone(None, cx);
        self.tools.update(cx, |t, cx| t.set(id, true, cx));
    }

    pub(super) fn window_told(&mut self, e: &Told, cx: &mut Context<Self>) {
        match *e {
            Told::Front(id) => return self.raise(Layer::Tool(id), cx),
            Told::Kept(id) => {
                if let Some(entry) = self.settings.borrow_mut().widget_by_id(id) { self.windows.read(cx).keep(id, entry, cx) }
                self.windows_changed(cx);
            }
            Told::Shut { id, undo } => {
                // One that goes with the overlay takes you back to the game, as today.
                // So does one that had it to itself: there was nothing else to see.
                let own = self.windows.read(cx).kind(id).is_some_and(|k| woke_settings::opens::alone().contains(&k));
                let back = !undo && self.active && (own || self.settings.borrow_mut().widget_by_id(id).is_some_and(|w| self.windows.read(cx).goes(w)));
                self.settings.borrow_mut().set_open(id, false);
                self.windows_changed(cx);
                if let Some(kind) = self.windows.read(cx).kind(id).filter(|_| undo) { self.note_at("Window hidden. Open it again from its icon or All tools.", BACK_FOR, Place::Foot, Some(Own::Window(id, kind)), cx) }
                if back { self.leave(cx) }
            }
            Told::Away(id) => { self.settings.borrow_mut().set_open(id, false); self.windows_changed(cx) }
            Told::Settings(id) => self.settings_at(serde_json::json!({ "widget": id }), cx),
            Told::ToGame => self.leave(cx),
            // It closes, and the overlay stays. One that stays while you play stays now too.
            Told::Back(id) => {
                let closes = self.active && {
                    let all = self.windows.read(cx);
                    all.kind(id).is_some_and(|k| woke_settings::opens::alone().contains(&k)) || self.settings.borrow_mut().widget_by_id(id).is_some_and(|w| all.goes(w))
                };
                if !closes { self.leave(cx) } else if !self.windows.update(cx, |w, cx| w.asks(id, cx)) { self.shut_own(id, cx) }
            }
            Told::Noted => self.play.icons.update(cx, |p, cx| p.end_foot(cx)),
            Told::Notes => for n in self.windows.update(cx, |w, _| w.notes_left()) { self.note_left(n, cx) },
        }
    }
    /// Their entries in the settings are others.
    fn windows_changed(&mut self, cx: &mut Context<Self>) {
        self.see_stays(cx);
        self.save_settings();
        self.tools.read(cx).told();
        self.dock.update(cx, |_, cx| cx.notify());
        cx.notify();
    }
    /// A tool's window, asked for: in front, with the keyboard, and at `to`.
    pub(super) fn open_own(&mut self, id: i64, to: &Value, window: &mut Window, cx: &mut Context<Self>) {
        // A pinned check stays beside it. One that isn't has the overlay to itself, so it goes, as today.
        if !self.pinned { self.close(cx) }
        self.shut_alone(Some(id), cx);
        self.pages_give_way(cx);
        let entry = {
            let mut s = self.settings.borrow_mut();
            s.set_open(id, true);
            // Asked for, so it isn't switched off any more: the page's own word on that may come later.
            if let Some(kind) = s.widget_by_id(id).and_then(|w| w["wmType"].as_str()).map(String::from) { s.switch_on(&kind) }
            let Some(w) = s.widget_by_id(id) else { return };
            w.clone()
        };
        // Switched on just now, its feature must be there to hear that its window opens.
        self.features_settings();
        let to = Some(to).filter(|t| !t.is_null());
        self.windows.update(cx, |w, cx| w.open(&entry, to, window, cx));
        // Whole again, if it was its bar alone: before anyone reads the old place.
        if let Some(entry) = self.settings.borrow_mut().widget_by_id(id) { self.windows.read(cx).keep(id, entry, cx) }
        self.windows_changed(cx);
        self.keys_here(cx);
    }
    /// The page's window had the keyboard, and what is asked for now is one of ours.
    pub(super) fn keys_here(&mut self, cx: &mut Context<Self>) {
        self.tools.update(cx, |t, _| t.went_elsewhere());
        if self.active { platform::send(Cmd::Front) }
    }
    pub(super) fn shut_own(&mut self, id: i64, cx: &mut Context<Self>) {
        self.windows.update(cx, |w, cx| w.shut(id, cx));
        self.settings.borrow_mut().set_open(id, false);
        self.windows_changed(cx);
    }
    /// Its icon, which counts as off already. It may ask something first, and stays until that's answered.
    pub(super) fn shut_from_dock(&mut self, id: i64, cx: &mut Context<Self>) {
        let asks = self.active && self.windows.read(cx).is_drawn(id) && self.windows.update(cx, |w, cx| w.asks(id, cx));
        if !asks { return self.shut_own(id, cx) }
        self.settings.borrow_mut().set_open(id, true);
        self.windows_changed(cx);
    }
    /// Its own key: over the game it opens, and shuts again.
    pub(super) fn toggle_own(&mut self, id: i64, kind: &str, window: &mut Window, cx: &mut Context<Self>) {
        if self.windows_seen() && self.windows.read(cx).is_drawn(id) {
            if !self.windows.update(cx, |w, cx| w.asks(id, cx)) { self.shut_own(id, cx) }
            // The guide is looked up in the middle of a fight: its key takes you back too.
            if kind == woke_challenges::KIND { self.leave(cx) }
            return
        }
        if !self.active { self.settings.borrow_mut().key_known(kind); }
        self.open_own(id, &Value::Null, window, cx);
        platform::open_overlay_now();
    }
    /// One never used yet gets its entry.
    pub(super) fn new_own(&mut self, kind: &str, cx: &mut Context<Self>) -> i64 {
        let id = self.settings.borrow_mut().place(kind);
        self.fill_entries(cx);
        self.apply_settings(cx);
        id
    }
    /// The number a page gave, if it is that tool's here too.
    pub(super) fn own_id(&self, id: Option<i64>, kind: &str) -> Option<i64> { id.filter(|id| self.settings.borrow().widgets().iter().any(|w| w["wmId"] == *id && w["wmType"] == kind)) }
    /// Undo of "Window hidden". Not once it's gone, back already, or something has the overlay to itself.
    pub(super) fn show_again(&mut self, id: i64, kind: &str, cx: &mut Context<Self>) {
        let hidden = { let s = self.settings.borrow(); s.widgets().iter().any(|w| w["wmId"] == id && w["wmType"] == kind && w["wmWants"] == "hide") && !s.widgets().iter().any(alone) };
        if hidden { self.open_later(Some(id), kind, Value::Null, cx) }
    }
    /// The overlay went: some go with it, and aren't there the next time.
    pub(super) fn shut_with_overlay(&mut self, cx: &mut Context<Self>) {
        let go: Vec<i64> = self.settings.borrow().widgets().iter().filter(|w| w["wmWants"] == "show" && self.windows.read(cx).goes(w) && w["wmType"].as_str().is_some_and(|k| opens(k) == Opens::Native)).filter_map(|w| w["wmId"].as_i64()).collect();
        for id in go { self.shut_own(id, cx) }
    }
    /// They came into sight: the one in front has the keyboard, unless something else took it.
    pub(super) fn windows_in_sight(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.cover_check(cx);
        let seen = self.windows_seen();
        if std::mem::replace(&mut self.layers.1, seen) == seen || !seen { return }
        self.loot_back(cx);
        let Some(to) = self.front_focus(cx).filter(|_| window.focused(cx).is_none_or(|f| f == self.keys)) else { return };
        window.defer(cx, move |w, cx| w.focus(&to, cx));
        self.keys_here(cx);
    }
    /// The same as `open_tool`, from where there is no window at hand.
    pub(super) fn open_later(&mut self, id: Option<i64>, kind: &str, to: Value, cx: &mut Context<Self>) {
        let Some(win) = self.win else { return self.say(format!("not opened, no game yet: {kind}")) };
        let kind = kind.to_string();
        let me = cx.weak_entity();
        cx.defer(move |cx| { let _ = win.update(cx, |_, w, cx| me.update(cx, |this, cx| { this.open_tool(id, &kind, &to, w, cx); if !this.active { platform::open_overlay_now() } })); });
    }
    /// A feature has something to say in its window: that is there with the overlay, and the game stays
    /// in front till then. One that's switched off stays off.
    pub(super) fn show_later(&mut self, kind: &str, cx: &mut Context<Self>) {
        let id = { let s = self.settings.borrow(); s.widgets().iter().find(|w| w["wmType"] == kind).and_then(|w| w["wmId"].as_i64()).filter(|_| s.widget_on(kind)) };
        let Some(id) = id else { return };
        self.settings.borrow_mut().set_open(id, true);
        self.follow_windows(cx);
        self.windows_changed(cx);
    }
    /// The settings changed: windows open, shut and move as they say. New entries get what they start with.
    pub(super) fn follow_windows(&mut self, cx: &mut Context<Self>) {
        let Some(win) = self.win else { return };
        let me = cx.weak_entity();
        cx.defer(move |cx| { let _ = win.update(cx, |_, w, cx| me.update(cx, |this, cx| {
            let s = this.settings.borrow();
            let poe2 = this.game == Game::Poe2;
            this.windows.update(cx, |all, cx| all.follow(s.widgets(), poe2, |kind| s.widget_on(kind), w, cx));
            // One that has the overlay to itself doesn't come back by itself (`Windows::follow`). It counts as shut
            // then, or its button would only shut what isn't there.
            let gone: Vec<i64> = { let all = this.windows.read(cx); s.widgets().iter().filter(|e| e["wmWants"] == "show" && e["wmType"].as_str().is_some_and(|k| all.alone_kinds().contains(&k))).filter_map(|e| e["wmId"].as_i64()).filter(|id| !all.is_open(*id)).collect() };
            drop(s);
            if !gone.is_empty() {
                for id in gone { this.settings.borrow_mut().set_open(id, false) }
                this.windows_changed(cx);
                this.playing(cx);
            }
            this.see_stays(cx);
            // As they lay when today's app last had them.
            let mut open: Vec<(i64, f64)> = this.windows.read(cx).open_ones().map(|id| (id, 0.)).collect();
            for o in &mut open { o.1 = this.settings.borrow_mut().widget_by_id(o.0).and_then(|w| w["wmZorder"].as_f64()).unwrap_or(0.) }
            open.sort_by(|a, b| a.1.total_cmp(&b.1));
            this.layers.follow(&open.into_iter().map(|o| o.0).collect::<Vec<_>>());
            cx.notify();
        })); });
    }
    /// True: an entry lacked something, so the settings are others now.
    /// Not before the game is known.
    pub(super) fn fill_entries(&mut self, cx: &mut Context<Self>) -> bool {
        if self.hosted != Some(self.game) { return false }
        let poe2 = self.game == Game::Poe2;
        let mut s = self.settings.borrow_mut();
        let windows = self.windows.read(cx);
        let on = s.scans_on();
        let was = self.scans_on.replace((self.game, on)).filter(|w| w.0 == self.game).map(|w| w.1);
        let mut changed = s.add_scans(was, |kind| windows.first(kind, poe2));
        for i in 0..s.widgets().len() {
            let w = &s.widgets()[i];
            // The filter's window is one of its own, and none of these.
            let Some(first) = w["wmType"].as_str().and_then(|k| if k == "woke-loot-filter" { Some(woke_filter_ui::ties::first()) } else { windows.first(k, poe2) }) else { continue };
            let Some(first) = first.as_object() else { continue };
            let spared = s.first_of_scan(i, first);
            changed |= woke_settings::fresh::fill(&mut s.value["widgets"][i], spared.as_ref().unwrap_or(first));
        }
        changed
    }
    /// The window that lies over all else, unless that is a check or the loot filter.
    fn front_window(&self, cx: &App) -> Option<i64> {
        if !self.windows_seen() { return None }
        let front = self.layers_drawn(cx).into_iter().rev().find(|l| match l { Layer::Check => self.open.is_some(), Layer::Loot => self.loot_up.is_some(), Layer::Tool(id) => self.windows.read(cx).is_open(*id) });
        match front { Some(Layer::Tool(id)) => Some(id), _ => None }
    }
    /// What had the keyboard is gone: whose it is now.
    pub(super) fn front_focus(&self, cx: &App) -> Option<FocusHandle> {
        if self.search_seen() { return Some(self.search_handle(cx)) }
        self.windows.read(cx).focus(self.front_window(cx)?, cx)
    }
    /// Escape, for the window in front. False: it had nothing open, or it's another's turn.
    pub(super) fn window_back_out(&mut self, w: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.dock.read(cx).has_popup() { return false }
        let Some(id) = self.front_window(cx) else { return false };
        self.windows.clone().update(cx, |a, cx| a.back_out(id, w, cx))
    }
    pub(super) fn window_drawn(&self, id: i64, cx: &App) -> Option<AnyElement> {
        if !self.windows_seen() { return None }
        let all = self.windows.read(cx);
        Some(all.frame(id).filter(|_| all.is_drawn(id))?.clone().into_any_element())
    }
}

#[cfg(test)]
mod tests {
    use super::{COMES, Instant, Layer::*, Layers};
    #[test]
    fn the_one_pressed_last_lies_in_front() {
        let mut l = Layers::default();
        assert!(l.in_front(Check) && !l.raise(Check));
        assert!(l.raise(Tool(3)) && l.raise(Tool(4)) && l.raise(Loot) && l.raise(Tool(3)));
        assert_eq!(l.from_below().collect::<Vec<_>>(), [Check, Tool(4), Loot, Tool(3)]);
        // One shut, and two that the settings opened.
        l.follow(&[7, 4, 9]);
        assert_eq!(l.from_below().collect::<Vec<_>>(), [Tool(7), Tool(9), Check, Tool(4), Loot]);
    }
    #[test]
    fn a_tool_picked_in_play_comes_alone() {
        let mut l = Layers::default();
        l.follow(&[3, 4, 5]);
        l.raise(Loot);
        let aside = |l: &Layers| [Loot, Check, Tool(3), Tool(4), Tool(5)].into_iter().filter(|x| l.aside(*x)).collect::<Vec<_>>();
        assert!(aside(&l).is_empty());
        // 5 is pinned.
        l.pick(vec![Tool(5)]);
        l.raise(Tool(3));
        l.turned(true, Instant::now());
        assert_eq!(aside(&l), [Loot, Tool(4)]);
        // Opened from there it comes too, also one that lies in front of all.
        assert!(l.raise(Loot) && !l.raise(Loot) && aside(&l) == [Tool(4)]);
        // The next time all are there, as they lay.
        l.turned(false, Instant::now());
        l.turned(true, Instant::now());
        assert!(aside(&l).is_empty());
        assert_eq!(l.from_below().collect::<Vec<_>>(), [Tool(4), Tool(5), Check, Tool(3), Loot]);
        // Picked, but the overlay didn't come: opened later it is the usual way.
        l.pick(vec![]);
        l.turned(true, Instant::now() + COMES * 2);
        assert!(aside(&l).is_empty());
    }
    /// The filter's window was left open: it comes back with the first opening, under what was picked for that.
    #[test]
    fn the_filter_comes_back_under_the_pick() {
        let mut l = Layers::default();
        l.follow(&[3, 4]);
        l.raise(Tool(3));
        assert_eq!(l.over_the_filter(|x| x == Tool(4)), [Tool(4), Check, Tool(3)]);
        let over = l.over_the_filter(|_| false);
        l.raise(Loot);
        for x in over { l.raise(x); }
        assert!(l.in_front(Tool(3)));
    }
}
