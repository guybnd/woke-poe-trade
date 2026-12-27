//! Every tool's window: which are open, and which bodies are kept for a while.
//! Whoever draws them says in which order. They go by the number of their
//! entry in the settings, since a player can have a tool twice.
use crate::frame::{Frame, FrameEvent, NoteLeft};
use crate::place::Kept;
use crate::{At, Body, Held, Shelf, Spec};
use gpui::{App, Bounds, Context, Entity, EntityId, EventEmitter, FocusHandle, Pixels, SharedString, Subscription, Task, Window, prelude::*};
use serde_json::Value;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};
use woke_core::GameData;
use woke_ui::parts::popup::Popups;

/// Closed this long, a window's body is let go.
const REST: Duration = Duration::from_secs(60);

type Make = Rc<dyn Fn(At, &mut Window, &mut App) -> Rc<dyn Held>>;
struct Kind { name: &'static str, alone: bool, pins: bool, spec: fn(bool) -> Spec, first: fn(bool) -> Value, make: Make }
struct One { id: i64, kind: &'static str, frame: Entity<Frame>, open: bool, /** Its entry is its tool's first. */ first: Option<bool>, /** Lets it go. */ rest: Option<Task<()>>, _heard: Subscription }

/// What the app does for them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Told {
    /** Opened, or pressed: it goes over the others. */ Front(i64),
    /** Its place, size or being small is another: `Windows::keep` writes it. */ Kept(i64),
    /** Closed in its own window. With `undo` the player gets a way back. */ Shut { id: i64, undo: bool },
    /** The same, and the player goes on to something else: not to the game. */ Away(i64),
    /** Its gear. */ Settings(i64),
    ToGame,
    /** The mouse's Back on it, which it had no step back for. */ Back(i64),
    /** Notes of windows that went: `Windows::notes_left` has them. */ Notes,
    /** One has a new note: it takes the place of what stands at the foot of the screen, as the only one there. */ Noted,
}

pub struct Windows { kinds: Vec<Kind>, all: Vec<One>, poe2: bool, /** They can be seen: the overlay is up. */ seen: bool, /** You play, and nothing hides those that are pinned. */ playing: bool, data: Shelf, left: Vec<NoteLeft>, /** Those out of sight for the one that was picked. */ aside: Vec<i64> }
impl EventEmitter<Told> for Windows {}

impl Windows {
    pub fn new(poe2: bool) -> Windows { Windows { kinds: vec![], all: vec![], poe2, seen: false, playing: false, data: Shelf::default(), left: vec![], aside: vec![] } }
    /// One line per tool, in crates/app/src/features.rs.
    pub fn add<B: Body>(&mut self, make: impl Fn(At, &mut Window, &mut Context<B>) -> B + 'static) {
        let make = Rc::new(make);
        self.kinds.push(Kind { name: B::KIND, alone: B::ALONE, pins: B::PIN, spec: B::spec, first: B::first, make: Rc::new(move |at, w, cx| { let make = make.clone(); Rc::new(cx.new(|cx| make(at, w, cx))) }) });
    }
    /// Those drawn here, not by today's page.
    pub fn kinds(&self) -> Vec<&'static str> { self.kinds.iter().map(|k| k.name).collect() }
    /// Those with `Body::ALONE`.
    pub fn alone_kinds(&self) -> Vec<&'static str> { self.kinds.iter().filter(|k| k.alone).map(|k| k.name).collect() }
    /// The open one that has the overlay to itself.
    pub fn alone(&self) -> Option<i64> { self.all.iter().rev().find(|o| o.open && self.kinds.iter().any(|k| k.alone && k.name == o.kind)).map(|o| o.id) }
    /// These stay open, out of sight. Asked on every draw.
    pub fn put_aside(&mut self, ids: Vec<i64>, cx: &mut Context<Self>) {
        if self.aside == ids { return }
        self.aside = ids;
        if self.seen { self.look(cx) }
        cx.notify();
    }
    /// Open, and not out of sight for one that is alone, or put aside.
    pub fn is_drawn(&self, id: i64) -> bool { self.is_open(id) && !self.aside.contains(&id) && self.alone().is_none_or(|a| a == id) }
    fn drawn(&self) -> impl Iterator<Item = &One> { self.all.iter().filter(|o| self.is_drawn(o.id)) }
    /// Tells each whether it can be seen now.
    fn look(&self, cx: &mut Context<Self>) { for o in self.all.iter().filter(|o| o.open) { let on = if self.seen { self.is_drawn(o.id) } else { self.playing && o.frame.read(cx).stays() }; o.frame.update(cx, |f, cx| f.sight(on, cx)) } }
    /// What an entry of that tool starts with in that game.
    pub fn first(&self, kind: &str, poe2: bool) -> Option<Value> { self.kinds.iter().find(|k| k.name == kind).map(|k| (k.first)(poe2)) }
    /// The game's items and mods, once they are read, and again when they are newer.
    pub fn use_data(&self, data: Option<Arc<GameData>>, cx: &mut App) {
        self.data.put(data);
        for o in &self.all { o.frame.update(cx, |_, cx| cx.notify()) }
    }
    pub fn has(&self, kind: &str) -> bool { self.kinds.iter().any(|k| k.name == kind) }
    pub fn is_open(&self, id: i64) -> bool { self.frame(id).is_some() }
    /// Of an open one.
    pub fn frame(&self, id: i64) -> Option<&Entity<Frame>> { self.all.iter().find(|o| o.id == id && o.open).map(|o| &o.frame) }
    pub fn open_ones(&self) -> impl Iterator<Item = i64> + '_ { self.all.iter().filter(|o| o.open).map(|o| o.id) }

    /// Asked for: on the screen, in front, whole, with the keyboard, and at `to`.
    /// `entry`: the tool's in the settings. False: no window of ours.
    pub fn open(&mut self, entry: &Value, to: Option<&Value>, w: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(id) = self.bring(entry, w, cx) else { return false };
        let Some(frame) = self.frame(id).cloned() else { return false };
        frame.update(cx, |f, cx| {
            f.small(false, cx);
            let body = f.body.clone();
            let focus = body.focus(cx);
            // Asked for twice: what in it has the keyboard keeps it.
            if to.is_some() || !focus.contains_focused(w, cx) { w.focus(&focus, cx) }
            if let Some(to) = to { body.go(to, w, cx) }
        });
        cx.emit(Told::Front(id));
        true
    }
    /// On the screen as it was left.
    fn bring(&mut self, entry: &Value, w: &mut Window, cx: &mut Context<Self>) -> Option<i64> {
        let id = entry["wmId"].as_i64()?;
        let k = self.kinds.iter().find(|k| entry["wmType"] == k.name)?;
        if !self.all.iter().any(|o| o.id == id) {
            let popups = cx.new(|_| Popups::alone());
            let (poe2, kept) = (self.poe2, Kept::read(entry));
            let (name, spec, body) = (k.name, (k.spec)(poe2), (k.make)(At { id, poe2, data: self.data.clone(), popups: popups.clone() }, w, cx));
            let frame = cx.new(|cx| Frame::new(name, spec, poe2, body, popups, kept, w, cx));
            let _heard = cx.subscribe(&frame, move |this: &mut Windows, _, e: &FrameEvent, cx| match e {
                FrameEvent::Raised => cx.emit(Told::Front(id)),
                FrameEvent::Kept => cx.emit(Told::Kept(id)),
                FrameEvent::ToGame => cx.emit(Told::ToGame),
                FrameEvent::Back => cx.emit(Told::Back(id)),
                FrameEvent::Settings => cx.emit(Told::Settings(id)),
                FrameEvent::Shut { undo } => { this.shut(id, cx); cx.emit(Told::Shut { id, undo: *undo }) }
                FrameEvent::Away => { this.shut(id, cx); cx.emit(Told::Away(id)) }
                FrameEvent::Noted => cx.emit(Told::Noted),
                FrameEvent::Left(n) => { this.left.push(n.clone()); cx.emit(Told::Notes) }
            });
            self.all.push(One { id, kind: name, frame, open: false, first: None, rest: None, _heard });
        } else if let Some(o) = self.all.iter().find(|o| o.id == id && !o.open) {
            // Kept from before: its place may be another since.
            let kept = Kept::read(entry);
            o.frame.update(cx, |f, cx| f.keeps(kept, cx));
        }
        let one = self.all.iter_mut().find(|o| o.id == id)?;
        one.rest = None;
        if !std::mem::replace(&mut one.open, true) {
            self.look(cx);
            cx.notify();
        }
        Some(id)
    }
    /// It has something to ask before the player shuts it (`Body::asks`).
    pub fn asks(&mut self, id: i64, cx: &mut Context<Self>) -> bool { self.all.iter().find(|o| o.id == id && o.open).is_some_and(|o| o.frame.clone().update(cx, |f, cx| f.asks(cx))) }
    /// Off the screen. Its body stays a while, with what was typed in it.
    pub fn shut(&mut self, id: i64, cx: &mut Context<Self>) {
        let Some(one) = self.all.iter_mut().find(|o| o.id == id && o.open) else { return };
        one.open = false;
        one.frame.update(cx, |f, cx| { f.sight(false, cx); f.body.closed(cx) });
        one.rest = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(REST).await;
            let _ = this.update(cx, |this, _| this.all.retain(|o| o.id != id || o.open));
        }));
        self.look(cx);
        cx.notify();
    }
    /// The settings changed, or were read for another game: windows open and
    /// shut as they say, each where it is kept. `on`: the tool isn't switched off.
    /// One that is alone opens only when asked for: what it was about isn't there after a start, or in the other game.
    pub fn follow(&mut self, widgets: &[Value], poe2: bool, on: impl Fn(&str) -> bool, w: &mut Window, cx: &mut Context<Self>) {
        if std::mem::replace(&mut self.poe2, poe2) != poe2 {
            for id in self.open_ones().collect::<Vec<_>>() { self.shut(id, cx) }
            self.all.clear();
        }
        let wanted = |e: &&Value| e["wmWants"] == "show" && e["wmType"].as_str().is_some_and(|k| self.has(k) && on(k));
        let wanted: Vec<&Value> = widgets.iter().filter(wanted).collect();
        for id in self.open_ones().collect::<Vec<_>>() { if !wanted.iter().any(|e| e["wmId"] == id) { self.shut(id, cx) } }
        for e in wanted {
            if e["wmId"].as_i64().is_none_or(|id| !self.is_open(id)) && self.kinds.iter().any(|k| k.alone && e["wmType"] == k.name) { continue }
            let Some(id) = self.bring(e, w, cx) else { continue };
            let kept = Kept::read(e);
            if let Some(f) = self.frame(id) { f.update(cx, |f, cx| f.keeps(kept, cx)) }
        }
        // Its feature may be another one now (`OWN_COPY`), which doesn't know that it is looked at.
        for o in &mut self.all {
            let first = widgets.iter().find(|e| e["wmType"] == o.kind).is_some_and(|e| e["wmId"] == o.id);
            if o.first.replace(first).is_some_and(|was| was != first) && o.open { o.frame.update(cx, |f, cx| f.shown_again(cx)) }
        }
        // Taken off the list: nothing of it comes back.
        self.all.retain(|o| o.open || widgets.iter().any(|e| e["wmId"] == o.id));
    }
    /// Writes where the window is into its entry.
    pub fn keep(&self, id: i64, entry: &mut Value, cx: &App) { if let Some(o) = self.all.iter().find(|o| o.id == id) { o.frame.read(cx).write(entry) } }
    /// Any open that is pinned, to stay while you play.
    pub fn any_stays(&self, cx: &App) -> bool { self.all.iter().any(|o| o.open && o.frame.read(cx).stays()) }
    /// Whether it shuts when the overlay goes. `entry`: its own in the settings.
    pub fn goes(&self, entry: &Value) -> bool {
        if self.kinds.iter().any(|k| k.pins && entry["wmType"] == k.name) { return entry["pinned"] != true }
        entry["wmFlags"].as_array().is_some_and(|f| f.iter().any(|f| f == crate::place::GOES))
    }
    /// The overlay came up, or went. Asked on every draw.
    pub fn see(&mut self, on: bool, cx: &mut Context<Self>) { self.see_or_play(on, false, cx) }
    /// `play`: you play, with nothing in the way of those that are pinned.
    pub fn see_or_play(&mut self, on: bool, play: bool, cx: &mut Context<Self>) {
        if (self.seen, self.playing) == (on, play) { return }
        if self.seen && !on { for o in self.all.iter().filter(|o| o.open) { o.frame.update(cx, |f, cx| f.left(cx)) } }
        (self.seen, self.playing) = (on, play);
        self.look(cx);
    }
    /// "Next time: Alt + G from the game": `what` is what the key does.
    pub fn next_time(&self, id: i64, keys: SharedString, what: &'static str, cx: &mut App) { if let Some(f) = self.frame(id) { f.update(cx, |f, cx| f.next_time(keys, what, cx)) } }
    /// Where the keyboard goes when what had it in there is gone.
    pub fn focus(&self, id: i64, cx: &App) -> Option<FocusHandle> { Some(self.frame(id)?.read(cx).body.focus(cx)) }
    /// Escape, for the one in front. False: it had nothing open.
    pub fn back_out(&self, id: i64, w: &mut Window, cx: &mut App) -> bool { self.frame(id).cloned().is_some_and(|f| f.update(cx, |f, cx| f.back_out(w, cx))) }
    pub fn kind(&self, id: i64) -> Option<&'static str> { self.all.iter().find(|o| o.id == id).map(|o| o.kind) }
    /// What they cover, their notes and menus too, on the screen.
    pub fn cover(&self, cx: &App) -> Vec<Bounds<Pixels>> { self.drawn().flat_map(|o| o.frame.read(cx).covers(cx)).collect() }
    /// The open one that this frame is of.
    pub fn of_frame(&self, frame: EntityId) -> Option<i64> { self.all.iter().find(|o| o.open && o.frame.entity_id() == frame).map(|o| o.id) }
    /// A page in this window has the keyboard now: a box in it is left as it is, and Escape isn't for that any more.
    pub fn page_held(&self, id: i64, w: &mut Window, cx: &mut App) { if let Some(f) = self.frame(id).cloned() { f.update(cx, |f, cx| f.leave_box(w, cx)) } }
    /// Something beside the overlay was clicked: no menu stays open.
    pub fn close_menus(&self, cx: &mut App) { for o in self.all.iter().filter(|o| o.open) { o.frame.update(cx, |f, cx| f.close_menu(cx)) } }
    /// To show on, the oldest first. Each is given once.
    pub fn notes_left(&mut self) -> Vec<NoteLeft> { let mut all = std::mem::take(&mut self.left); all.sort_by_key(|n| n.since); all }
    /// The newest note with an Undo.
    pub fn undo_since(&self, cx: &App) -> Option<(Instant, Entity<Frame>)> { self.drawn().filter_map(|o| Some((o.frame.read(cx).undo_since()?, o.frame.clone()))).max_by_key(|a| a.0) }
}
