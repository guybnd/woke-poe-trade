//! The Craft window (CraftWindow.vue): the item as the game shows it with what is in hand under it,
//! and every mod it can have beside it. What it shows is the feature's `Bench`, what it does is a
//! `Do`; only what the mouse is over, what is typed and what is unfolded in the lists is its own.
mod bits;
mod card;
mod drag;
mod essences;
mod frame;
mod held;
mod lab_gems;
mod lists;
mod picked;
mod setup;
mod sockets;
mod sources;
mod ways;

pub use lab_gems::{LabGemsIcon, LabGemsWindow};
use crate::fates::Shows;
use crate::bench::{Bench, View};
use crate::feature::{Craft, Do, Edit, KIND, Phase, State};
use crate::pool::Gen;
use crate::rows;
use bits::{BOX_GROUND, dim, pic};
use gpui::{Animation, AnimationExt as _, AnyElement, App, ClickEvent, Context, DispatchPhase, Entity, EventEmitter, FocusHandle, Focusable, KeyDownEvent, MouseButton, MouseMoveEvent, MouseUpEvent, NavigationDirection, Pixels, Point, Render, ScrollHandle, SharedString, Subscription, WeakEntity, Window, canvas, div, point, prelude::*, px};
use futures::StreamExt;
use serde_json::{Value, json};
use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;
use woke_core::Game;
use woke_feature::Handle;
use woke_ui::parts::bits::{Spot, keys};
use woke_ui::parts::item::{self, Named};
use woke_ui::parts::look::*;
use woke_ui::parts::popup::Popups;
use woke_ui::parts::reach::typing;
use woke_ui::parts::states::{empty_with, skeleton};
use woke_ui::places::Placed as _;
use woke_ui::text_input::{Field, FieldEvent};
use woke_ui::widgets::picture;
use woke_window::{At, Body, Head, Say, Spec, Tall};

/// The left column: as it comes, its least as it comes and as dragged, and the least the lists keep.
const LEFT: (f32, f32, f32) = (352., 288., 240.);
const MAIN_LEAST: f32 = 380.;
const FLASH: Duration = Duration::from_millis(1400);
/// How long the wheel rests on a level before the lists follow it.
const REST: Duration = Duration::from_millis(400);

/// How long the mouse is on an icon before its menu opens, and off both before it goes.
const OPENS: Duration = Duration::from_millis(120);
const SHUTS: Duration = Duration::from_millis(180);

type Tell = Rc<dyn Fn(Do)>;

/// A roll set with the mouse. While its answer is on the way the bar stays where it was put, and the
/// wheel's next turns wait.
#[derive(Clone, Debug, PartialEq)]
struct Rolling { rev: u64, at: usize, line: usize, k: usize, sent: f64, want: f64 }

/// What is the window's own.
#[derive(Clone, Default)]
struct Own {
    words: Vec<String>,
    /// Only the modifiers of this tag.
    tag: Option<String>,
    /// Only the rows of this state.
    filter: Option<rows::State>,
    /// The rows with their tiers unfolded.
    open: HashSet<String>,
    /// A unique's outcomes unfolded or folded by hand: the currency's and the outcome's.
    outcomes: HashMap<(&'static str, &'static str), bool>,
    /// Under the mouse: a mod that can roll, a rune and an outcome.
    row: Option<(Gen, String)>,
    rune: Option<crate::Str>,
    /// The socket whose rune the next one picked takes the place of.
    slot: Option<usize>,
    outcome: Option<&'static str>,
    omen: Option<&'static str>,
    /// The icon of the rail whose menu is open.
    menu: Option<crate::Str>,
    /// The mod in hand from the lists, and the one on the item under it, by its place.
    drag: Option<drag::Drag>,
    aim: Option<usize>,
    /// "Replace with…": the mod on the item the lists are for, by its place, and the one under the mouse there.
    place: Option<usize>,
    new: Option<drag::New>,
    /// The corrupting currency whose results are listed, when it isn't the one in hand.
    block: Option<&'static str>,
    /// The rows that exclude the one under the mouse.
    clashes: Option<Vec<String>>,
    /// The row a click on the item led to, by its turn.
    flash: Option<(String, u32)>,
    /// The last of those that was scrolled to.
    reached: Rc<Cell<u32>>,
    /// Goes up with each currency picked up, and up to which each box has brought what it works on into sight.
    touch: u32,
    touched: Rc<Cell<[u32; 2]>>,
    rolling: Option<Rolling>,
    /// The item level while the wheel turns it.
    level: Option<i32>,
    /// The left column's width while it's dragged.
    left: Option<f32>,
}

impl Own {
    /// Nothing of the lists' is in hand, and they show everything again.
    fn put_down(&mut self) { (self.drag, self.aim, self.place, self.new, self.slot) = (None, None, None, None, None) }
    fn replaces(&self) -> bool { self.place.is_some() || self.slot.is_some() || self.drag.as_ref().is_some_and(|d| d.picked) }
}

/// What every part of the window is drawn from.
#[derive(Clone)]
struct U { s: Arc<State>, b: Arc<Bench>, own: Rc<Own>, tell: Tell, me: WeakEntity<CraftWindow>, popups: Entity<Popups>, focus: FocusHandle, /** What the item shows of a press, and whether that is with the omen under the mouse. */ shows: Arc<Shows>, tried: bool, /** The essences' list, for the keyboard. */ list: FocusHandle, poe2: bool }
impl U {
    /// After a click the keys are the window's again: Space uses what is in hand, it doesn't click the button once more.
    fn back(e: &ClickEvent, focus: &FocusHandle, w: &mut Window, cx: &mut App) { if !e.is_keyboard() { w.focus(focus, cx) } }
    fn click<F: Fn() -> Do + 'static>(&self, what: F) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static + use<F> {
        let (tell, focus) = (self.tell.clone(), self.focus.clone());
        move |e, w, cx| { cx.stop_propagation(); U::back(e, &focus, w, cx); tell(what()) }
    }
    /// A click that changes this item: nothing on a later one.
    fn edit<F: Fn() -> Edit + 'static>(&self, what: F) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static + use<F> { let rev = self.b.rev; self.click(move || Do::On(rev, what())) }
    /// Changes what is the window's own.
    fn own<F: Fn(&mut Own) + 'static>(&self, f: F) -> impl Fn(&mut App) + 'static + use<F> { let me = self.me.clone(); move |cx| { let _ = me.update(cx, |this, cx| { f(Rc::make_mut(&mut this.own)); cx.notify() }); } }
    fn own_click<F: Fn(&mut Own) + 'static>(&self, f: F) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static + use<F> { let (set, focus) = (self.own(f), self.focus.clone()); move |e, w, cx| { cx.stop_propagation(); U::back(e, &focus, w, cx); set(cx) } }
    /// Under the mouse: set by `on`, and taken back where nothing else was by then.
    fn over<T: Clone + PartialEq + 'static>(&self, at: fn(&mut Own) -> &mut Option<T>, it: T) -> impl Fn(&bool, &mut Window, &mut App) + 'static + use<T> {
        let me = self.me.clone();
        move |on, _, cx| { let _ = me.update(cx, |this, cx| {
            let now = at(Rc::make_mut(&mut this.own));
            if *on { *now = Some(it.clone()) } else if now.as_ref() == Some(&it) { *now = None } else { return }
            cx.notify()
        }); }
    }
    /// A row the search and the tag leave in.
    fn shows(&self, r: &rows::ModRow) -> bool {
        self.matches(&r.text) && self.own.tag.as_ref().is_none_or(|t| crate::tags::has(t, &r.text, r.tiers.first().map(|t| &*t.data).or(r.data.as_deref()), &self.b.pool.counts, &self.b.item.types))
    }
    fn matches(&self, text: &str) -> bool { if self.own.words.is_empty() { return true } let t = text.to_lowercase(); self.own.words.iter().all(|w| t.contains(w)) }
    /// The mouse over an icon of the rail that has a menu, or over that menu (`inside`).
    fn menu(&self, id: &crate::Str, inside: bool) -> impl Fn(&bool, &mut Window, &mut App) + 'static + use<> {
        let (me, id) = (self.me.clone(), id.clone());
        move |on, _, cx| { let _ = me.update(cx, |this, cx| this.over_menu(&id, inside, *on, cx)); }
    }
    /// Sets a roll. One at a time: the item's next `rev` answers it.
    fn roll(&self, at: usize, line: usize, k: usize, value: f64, cx: &mut App) {
        let (rev, tell) = (self.b.rev, self.tell.clone());
        let _ = self.me.update(cx, |this, cx| {
            let own = Rc::make_mut(&mut this.own);
            match &mut own.rolling {
                Some(r) if r.rev == rev && (r.at, r.line, r.k) == (at, line, k) => r.want = value,
                Some(r) if r.rev == rev => {}
                r => { *r = Some(Rolling { rev, at, line, k, sent: value, want: value }); tell(Do::On(rev, Edit::Roll { at, line, k, value })) }
            }
            cx.notify()
        });
    }
}

pub struct CraftWindow {
    at: At,
    feature: Handle<Craft>,
    focus: FocusHandle,
    list: FocusHandle,
    seen: bool,
    own: Rc<Own>,
    /// The omen under the mouse, what it was tried on and what came of it.
    tried: std::cell::RefCell<Option<(&'static str, Arc<Bench>, Option<Arc<Shows>>)>>,
    /// The item's `rev` and `run` as last drawn, and whether a currency was on the mouse.
    was: (u64, u64),
    /// The part it showed, and what was picked.
    sees: (View, Option<(crate::Str, Option<(crate::Str, Gen)>)>),
    /// The last tag it was opened with.
    tagged: u64,
    held: bool,
    search: Entity<Field>,
    notable: Entity<Field>,
    start: setup::Start,
    pick: Option<Entity<setup::Pick>>,
    /// The mouse, in the window's own pixels, for what it holds.
    mouse: Point<Pixels>,
    /// What was just used, and where.
    slam: Option<(crate::Str, Point<Pixels>, u32)>,
    turn: u32,
    room: Spot,
    left_at: Spot,
    /// Where on the bar between the two the mouse holds it.
    split: Option<f32>,
    /// The rail's icon under the mouse, or its menu.
    menu_on: Option<(crate::Str, bool)>,
    menu_turn: u32,
    rests: u32,
    left: ScrollHandle,
    main: ScrollHandle,
    sides: [ScrollHandle; 2],
    steps: ScrollHandle,
    runes: ScrollHandle,
    _heard: Vec<Subscription>,
}
impl EventEmitter<Say> for CraftWindow {}
impl Focusable for CraftWindow { fn focus_handle(&self, _: &App) -> FocusHandle { self.focus.clone() } }

impl CraftWindow {
    pub fn new(at: At, feature: Handle<Craft>, w: &mut Window, cx: &mut Context<Self>) -> CraftWindow {
        let mut rings = feature.watch();
        cx.spawn(async move |this, cx| while rings.next().await.is_some() { if this.update(cx, |this, cx| { this.hear(); cx.notify() }).is_err() { break } }).detach();
        // The skills mods give have the game's tooltip: their texts are read before one is asked for.
        let (poe2, read) = (at.poe2, cx.background_executor().clone());
        cx.spawn(async move |this, cx| { read.spawn(async move { woke_panel::item_tip::warm(poe2) }).await; let _ = this.update(cx, |_, cx| cx.notify()); }).detach();
        let search = cx.new(|cx| Field::new("Search mods or essences…", w, cx));
        let notable = cx.new(|cx| Field::new("Search notables or what they do…", w, cx));
        let heard = vec![
            cx.subscribe(&search, |this, field, e: &FieldEvent, cx| if let FieldEvent::Changed = e {
                let words: Vec<String> = field.read(cx).text().to_lowercase().split_whitespace().map(String::from).collect();
                // The search is the mods': used on Rolls, it goes there.
                if !words.is_empty() && this.state().and_then(|s| s.bench.clone()).is_some_and(|b| b.view == View::Rolls) { this.feature.act(Do::View(View::Mods)) }
                Rc::make_mut(&mut this.own).words = words;
                cx.notify();
            }),
            // Back in the game, a pinned one has nothing in hand any more.
            cx.observe_window_activation(w, |this, w, cx| if !w.is_window_active() { this.put_down(cx); if this.state().and_then(|s| s.bench.clone()).is_some_and(|b| b.held) { this.feature.act(Do::Drop) } }),
            cx.subscribe(&notable, |_, _, e: &FieldEvent, cx| if let FieldEvent::Changed = e { cx.notify() }),
        ];
        CraftWindow { at, feature, focus: cx.focus_handle(), list: cx.focus_handle(), seen: false, own: Rc::default(), tried: Default::default(), was: (0, 0), sees: Default::default(), tagged: 0, held: false, search, notable, start: setup::Start::default(), pick: None, mouse: Point::default(), slam: None, turn: 0, room: Spot::default(), left_at: Spot::default(),
            split: None, menu_on: None, menu_turn: 0, rests: 0, left: ScrollHandle::new(), main: ScrollHandle::new(), sides: [ScrollHandle::new(), ScrollHandle::new()], steps: ScrollHandle::new(), runes: ScrollHandle::new(), _heard: heard }
    }
    /// What there is to show, unless you have just gone to the other game.
    fn state(&self) -> Option<Arc<State>> { self.feature.state().filter(|s| (s.game == Game::Poe2) == self.at.poe2) }
    fn tell(&self) -> Tell { let f = self.feature.clone(); Rc::new(move |what| f.act(what)) }
    fn hear(&mut self) {
        // The feature was made anew after a fault, and thinks it's shut.
        let Some(s) = self.state() else { return };
        if self.seen && !s.shown { self.feature.act(Do::Shown(true)) }
        if std::mem::replace(&mut self.tagged, s.tag.0) != s.tag.0 { Rc::make_mut(&mut self.own).tag = s.tag.1.clone() }
        let Some(b) = &s.bench else { self.slam = None; return };
        // A currency on the mouse takes the place of a mod in hand.
        if b.held && !std::mem::replace(&mut self.held, b.held) && self.own.replaces() { Rc::make_mut(&mut self.own).put_down() }
        self.held = b.held;
        // What another currency does, or another part, starts at its top.
        let seen = (b.view, b.pick.as_ref().map(|p| (p.action.id.clone(), p.essence.as_ref().map(|e| (e.essence.clone(), e.side)))));
        if seen != self.sees {
            if (seen.1.is_some() && seen.1 != self.sees.1) || (seen.0 != self.sees.0 && seen.0 != View::Mods) {
                for h in self.sides.iter().chain([&self.main, &self.runes]) { h.set_offset(point(px(0.), px(0.))) }
                let own = Rc::make_mut(&mut self.own);
                (own.block, own.omen, own.touch) = (None, None, own.touch + 1);
            }
            self.sees = seen;
        }
        if self.was == (b.rev, b.run) { return }
        let new = self.was.1 != b.run;
        self.was = (b.rev, b.run);
        let own = Rc::make_mut(&mut self.own);
        (own.row, own.rune, own.outcome, own.level, own.clashes) = (None, None, None, None, None);
        // The mouse is still on it after an undo.
        own.omen = own.omen.filter(|o| b.omens.iter().any(|x| x.0.name == *o));
        own.put_down();
        self.steps.scroll_to_item(b.at);
        if new { self.slam = None; own.menu = None; own.open.clear(); own.flash = None; own.outcomes.clear(); own.block = None; for h in self.sides.iter().chain([&self.main, &self.left]) { h.set_offset(point(px(0.), px(0.))) } }
        // The wheel turned on while the last one was set.
        own.rolling = own.rolling.take().filter(|r| r.want != r.sent && b.steps[b.at].roll == Some((r.at, r.line))).map(|r| Rolling { rev: b.rev, sent: r.want, ..r });
        if let Some(r) = &own.rolling { self.feature.act(Do::On(b.rev, Edit::Roll { at: r.at, line: r.line, k: r.k, value: r.want })) }
    }
    fn parts(&self, cx: &Context<Self>) -> Option<U> {
        let s = self.state()?;
        let b = s.bench.clone()?;
        let mut own = self.own.clone();
        // A unique has no search: the words wait for the next item that has.
        if b.stacked() && !own.words.is_empty() { Rc::make_mut(&mut own).words.clear() }
        // Worked out once for as long as the mouse stays.
        if own.omen.is_none() { self.tried.take(); }
        let tried = own.omen.and_then(|name| {
            let mut kept = self.tried.borrow_mut();
            if !kept.as_ref().is_some_and(|k| k.0 == name && Arc::ptr_eq(&k.1, &b)) { *kept = Some((name, b.clone(), crate::fates::with_omen(&b, name).map(Arc::new))) }
            kept.as_ref().and_then(|k| k.2.clone())
        });
        Some(U { shows: tried.clone().unwrap_or_else(|| b.shows.clone()), tried: tried.is_some(), b, s, own, tell: self.tell(), me: cx.weak_entity(), popups: self.at.popups.clone(), focus: self.focus.clone(), list: self.list.clone(), poe2: self.at.poe2 })
    }
    /// A menu opens once the mouse rests on its icon, at once while another is open, and stays until it has left both.
    fn over_menu(&mut self, id: &crate::Str, inside: bool, on: bool, cx: &mut Context<Self>) {
        let at = Some((id.clone(), inside));
        let wait = if on { self.menu_on = at; if self.own.menu.as_ref() == Some(id) { return } if self.own.menu.is_some() { Duration::ZERO } else { OPENS } } else if self.menu_on == at { self.menu_on = None; SHUTS } else { return };
        self.menu_turn += 1;
        let turn = self.menu_turn;
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(wait).await;
            let _ = this.update(cx, |this, cx| if this.menu_turn == turn { Rc::make_mut(&mut this.own).menu = this.menu_on.as_ref().map(|m| m.0.clone()); cx.notify() });
        }).detach();
    }
    /// The wheel over the item level: the number moves at once, the lists once it rests.
    fn turn_level(&mut self, to: i32, cx: &mut Context<Self>) {
        Rc::make_mut(&mut self.own).level = Some(to);
        self.rests += 1;
        let turn = self.rests;
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(REST).await;
            let _ = this.update(cx, |this, cx| if this.rests == turn && let Some(l) = Rc::make_mut(&mut this.own).level.take() { this.feature.act(Do::Level(l)); cx.notify() });
        }).detach();
        cx.notify();
    }
    /// Uses what is in hand on the item, or on one of its mods.
    fn slam(&mut self, on: Option<usize>, cx: &mut Context<Self>) {
        let Some(b) = self.state().and_then(|s| s.bench.clone()) else { return };
        let Some(a) = b.action().filter(|_| b.can_use) else { return };
        // A Forgemark goes on the mod you click, nowhere else.
        if a.op == crate::actions::Op::Forgemark && on.is_none() { return }
        self.turn += 1;
        self.slam = Some((a.name.clone(), self.mouse, self.turn));
        self.feature.act(Do::On(b.rev, Edit::Slam(on)));
        cx.notify();
    }
    /// To a mod's line in the lists, its tiers open.
    fn show_mod(&mut self, at: usize, cx: &mut Context<Self>) {
        let Some(s) = self.state() else { return };
        let Some(b) = &s.bench else { return };
        let Some(side) = b.item.mods.get(at).map(|m| m.side) else { return };
        let Some(key) = b.lists[side].rows.iter().find(|r| r.of.on == Some(at)).map(|r| r.of.key.clone()) else { return };
        if b.view != View::Mods { self.feature.act(Do::View(View::Mods)) }
        for p in [crate::focus::Part::Side(side), crate::focus::Part::List(side)] { if !s.folds.part(&p) { self.feature.act(Do::Fold(crate::feature::Fold::Part(p))) } }
        self.search.update(cx, |f, cx| f.set("", cx));
        self.turn += 1;
        let turn = self.turn;
        let own = Rc::make_mut(&mut self.own);
        (own.words, own.filter, own.tag) = (vec![], None, None);
        own.open.insert(key.clone());
        own.flash = Some((key, turn));
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(FLASH).await;
            let _ = this.update(cx, |this, cx| if this.own.flash.as_ref().is_some_and(|f| f.1 == turn) { Rc::make_mut(&mut this.own).flash = None; cx.notify() });
        }).detach();
        cx.notify();
    }

    /// The lists for what can go in place of a mod.
    fn replace_with(&mut self, at: usize, cx: &mut Context<Self>) {
        let Some(s) = self.state() else { return };
        let Some(side) = s.bench.as_ref().and_then(|b| b.item.mods.get(at)).map(|m| m.side) else { return };
        self.feature.act(Do::View(View::Mods));
        let part = crate::focus::Part::Side(side);
        if !s.folds.part(&part) { self.feature.act(Do::Fold(crate::feature::Fold::Part(part))) }
        self.search.update(cx, |f, cx| f.set("", cx));
        self.sides[(side == Gen::Suffix) as usize].set_offset(point(px(0.), px(0.)));
        let own = Rc::make_mut(&mut self.own);
        own.put_down();
        (own.words, own.filter, own.tag, own.place) = (vec![], None, None, Some(at));
        cx.notify();
    }
    fn put_down(&mut self, cx: &mut Context<Self>) -> bool {
        let any = self.own.replaces();
        if any { Rc::make_mut(&mut self.own).put_down(); cx.notify() }
        any
    }

    /// The bar between the two columns.
    fn split(&self, u: &U) -> AnyElement {
        let (me, held, left) = (u.me.clone(), self.split, self.left_at.clone());
        let (grab, at, tell) = (u.me.clone(), self.left_at.clone(), u.tell.clone());
        div().placed("split").group("split").relative().flex_none().w(px(12.)).cursor_col_resize().tooltip(woke_ui::widgets::tip("[[Drag]] to resize\n[[Double-click]] to reset"))
            .on_mouse_down(MouseButton::Left, move |e, _, cx| {
                cx.stop_propagation();
                if e.click_count == 2 { return tell(Do::Left(None)) }
                let from = f32::from(e.position.x - at.get().right());
                let _ = grab.update(cx, |this, cx| { this.split = Some(from); cx.notify() });
            })
            .child(div().absolute().top_0().bottom_0().left(px(5.)).w(px(2.)).rounded(px(1.)).group_hover("split", |s| s.bg(dim(GOLD, 0.6))).when(held.is_some(), |d| d.bg(dim(GOLD, 0.6))))
            .children(held.map(|from| canvas(|_, _, _| (), move |_, _, w, _| {
                let (drag, least) = (me.clone(), LEFT.2);
                w.on_mouse_event(move |e: &MouseMoveEvent, phase, _, cx| if phase == DispatchPhase::Capture {
                    let to = (f32::from(e.position.x - left.get().left()) - from).max(least);
                    let _ = drag.update(cx, |this, cx| { Rc::make_mut(&mut this.own).left = Some(to); cx.notify() });
                    cx.stop_propagation();
                });
                let done = me.clone();
                w.on_mouse_event(move |_: &MouseUpEvent, phase, _, cx| if phase == DispatchPhase::Capture {
                    let _ = done.update(cx, |this, cx| {
                        this.split = None;
                        // As wide as it could get, not as far as the mouse went.
                        if Rc::make_mut(&mut this.own).left.is_some() { this.feature.act(Do::Left(Some(f32::from(this.left_at.get().size.width)))) }
                        cx.notify();
                    });
                });
            }).absolute().size_0()))
            .into_any_element()
    }
    fn page(&mut self, u: &U, w: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        // Dragged, then kept: from then on it's the settings' again.
        if self.split.is_none() && self.own.left.is_some() && self.own.left.map(f32::round) != u.s.left.map(f32::round) && u.s.left.is_none() { Rc::make_mut(&mut self.own).left = None }
        let wide = if self.split.is_some() { self.own.left } else { u.s.left };
        let left = div().relative().flex().flex_col().min_h_0().map(|d| match wide { Some(l) => d.w(px(l.max(LEFT.2))).min_w(px(LEFT.2)), None => d.w(px(LEFT.0)).min_w(px(LEFT.1)) }).child(self.left_at.mark())
            .child(div().placed("left").flex().flex_col().gap(px(8.)).flex_1().min_h_0().pr(px(4.)).overflow_y_scroll().track_scroll(&self.left)
                .child(picked::steps(u, &self.steps))
                .child(card::card(u, w, cx))
                .child(picked::picked(u, w, cx))
                .children(picked::well(u))
                .children(picked::bench(u))
                .child(picked::log(u))
                .children(sources::anoint(u, &self.notable, w, cx))
                .children(sources::emotions(u))
                .children(essences::found(u)));
        let stacked = u.b.stacked();
        let main = div().placed("main").flex().flex_col().gap(px(8.)).flex_1().min_h_0().children(lists::tabs_row(u, &self.search, w, cx)).children(lists::implicits(u));
        let main = if stacked {
            // What the currency in hand does, or the part asked for, comes first.
            let mut parts = [(View::Rolls, held::unique_rolls(u)), (View::Sockets, sockets::on_unique(u, w, cx).into_iter().collect()), (View::Corrupting, held::corruption(u).into_iter().collect())];
            parts.sort_by_key(|p| p.0 != u.b.view);
            main.child(div().relative().flex().flex_col().flex_1().min_h_0()
                .child(div().placed("unique").flex().flex_col().gap(px(8.)).flex_1().min_h_0().pr(px(4.)).overflow_y_scroll().track_scroll(&self.main).children(parts.into_iter().flat_map(|p| p.1))))
        } else {
            let runes = u.b.view == View::Sockets;
            let seeks = !u.own.words.is_empty() && u.own.place.is_none();
            let mods = Gen::BOTH.iter().any(|g| lists::finds(u, *g) > 0);
            // A search shows every part that has something; the sockets first when it began there.
            let (lists_too, runes_too) = if seeks { (!runes || mods, sockets::finds(u) > 0 || (runes && !mods)) } else { (!runes, runes) };
            let lists = lists_too.then(|| if matches!(u.b.view, View::Mods | View::Sockets) { lists::sides(u, &self.sides, w, cx) } else { held::boxes(u, &self.sides, w, cx) });
            let both = lists_too && runes_too && (mods || !matches!(u.b.view, View::Mods | View::Sockets));
            let found = runes_too.then(|| { let b = sockets::boxes(u, &self.runes, w, cx); if both { div().flex().flex_none().max_h(gpui::relative(0.45)).child(b).into_any_element() } else { b } });
            if runes { main.children(found).children(lists) } else { main.children(lists).children(found) }
        };
        let right = div().flex().flex_col().flex_1().min_h_0().min_w(px(MAIN_LEAST)).child(main);
        div().flex().flex_col().flex_auto().h(px(4000.)).min_h_0().gap(px(8.)).pl(px(8.)).pr(px(10.)).py(px(8.))
            .child(setup::strip(self, u, w, cx))
            .child(div().flex().flex_1().min_h_0().child(picked::rail(u, w.viewport_size().height - px(24.), cx)).child(div().w(px(12.)).flex_none()).child(left).child(self.split(u)).child(right))
            .into_any_element()
    }
    /// What the mouse holds is the mouse itself, once its picture is in: nothing is drawn as it moves. Until
    /// then, or when it can't be one, it's drawn there. `drawn`: it is.
    fn in_hand(&self, b: &Bench, w: &mut Window, cx: &mut App) -> (Option<AnyElement>, bool) {
        let Some(a) = b.action().filter(|_| b.held) else { return (None, false) };
        let picture = item::picture(&Named::new(a.art().to_owned()));
        let cursor = picture.and_then(|at| woke_ui::cursors::hold(&at, &woke_ui::widgets::pixels(&at, w, cx)?));
        match cursor { Some(c) => (Some(c.into_any_element()), false), None => (Some(self.at_mouse(self.mouse, -18.).size(px(24.)).child(bits::face(a, 24.)).into_any_element()), true) }
    }
    fn at_mouse(&self, at: Point<Pixels>, by: f32) -> gpui::Div {
        let from = self.room.get().origin;
        div().absolute().left(at.x - from.x + px(by)).top(at.y - from.y + px(by))
    }
    /// What was just used, going down on the item.
    fn used(&self) -> Option<AnyElement> {
        let (name, at, n) = self.slam.as_ref()?;
        let name = name.clone();
        Some(self.at_mouse(*at, 2.4).with_animation(("slam", *n), Animation::new(Duration::from_millis(500)), move |d, t| {
            let Some((scale, seen)) = slam_at(t) else { return d.hidden() };
            let size = 24. * scale;
            d.opacity(seen).child(div().absolute().left(px(-size / 2.)).top(px(-size / 2.)).size(px(size)).child(pic(&name, size, '\u{f51e}')))
        }).into_any_element())
    }
}
/// How big and how clear what was used is: today's `slam`, each stretch slow at first. None: it's over.
fn slam_at(t: f32) -> Option<(f32, f32)> {
    let slow = |x: f32| gpui::bezier(0.42, 0., 1., 1., x);
    if t >= 1. { None } else if t < 0.7 { Some((1.5 - 0.95 * slow(t / 0.7), 1.)) } else { let k = slow((t - 0.7) / 0.3); Some((0.55 - 0.15 * k, 1. - k)) }
}

impl Body for CraftWindow {
    const KIND: &'static str = KIND;
    const PIN: bool = true;
    fn spec(_: bool) -> Spec { Spec { title: "Craft", picture: Some("/images/essence.png"), width: 1600., tall: Tall::Fits(0.92), least: (760., 420.) } }
    fn first(_: bool) -> Value {
        json!({ "wmTitle": "Craft", "wmFlags": ["hide-on-blur"], "pinned": false, "anchor": { "pos": "cc", "x": 50, "y": 50 }, "moved": true, "hotkey": "Alt + C", "action": null, "omens": [], "lastBase": null, "lastLevel": null })
    }
    fn head(&mut self, _: &mut Window, _: &mut Context<Self>) -> Head {
        Head { hotkey: self.state().and_then(|s| s.hotkey.clone()), keys: vec![("1 to 9", "Pick up a currency"), ("Space", "Use what is in hand"), ("Ctrl + Z", "Undo a step"), ("Ctrl + Y", "Redo it"), ("Escape", "Put down what is in hand")], ..Head::default() }
    }
    fn shown(&mut self, on: bool, cx: &mut Context<Self>) {
        self.seen = on;
        self.feature.act(Do::Shown(on));
        self.slam = None;
        // Nothing says the mouse left what is no longer drawn.
        if !on { self.put_down(cx); let own = Rc::make_mut(&mut self.own); (own.menu, own.row, own.rune, own.outcome, own.omen, own.level) = (None, None, None, None, None, None); self.tried.take(); }
        self.hear();
        cx.notify();
    }
    fn back_out(&mut self, w: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.put_down(cx) { return true }
        if self.own.menu.is_some() { if self.list.contains_focused(w, cx) { w.focus(&self.focus, cx) } Rc::make_mut(&mut self.own).menu = None; cx.notify(); return true }
        let held = self.state().and_then(|s| s.bench.clone()).is_some_and(|b| b.held);
        if held { self.feature.act(Do::Drop) }
        held
    }
    fn key(&mut self, e: &KeyDownEvent, w: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(b) = self.state().and_then(|s| s.bench.clone()) else { return false };
        let (k, m) = (e.keystroke.key.as_str(), e.keystroke.modifiers);
        if typing(w) || m.alt || m.platform { return false }
        match k {
            "z" if m.control => self.feature.act(Do::Step(if m.shift { 1 } else { -1 })),
            "y" if m.control => self.feature.act(Do::Step(1)),
            // Shift + Space puts the overlay away, with a currency in hand too.
            "space" if !m.control && !m.shift => if b.held && !e.is_held { self.slam(None, cx) },
            _ => match k.parse::<usize>() { Ok(n @ 1..=9) if !m.control => if !e.is_held { self.feature.act(Do::PickNth(n - 1)) }, _ => return false },
        }
        true
    }
    fn search_box(&self) -> Option<Entity<Field>> { Some(self.search.clone()) }
}

impl Render for CraftWindow {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let root = div().relative().flex().flex_col().flex_auto().min_h_0().body(MD).child(self.room.mark());
        let Some(s) = self.state() else { return root.into_any_element() };
        if self.seen && s.phase == Phase::Empty && s.bases.is_none() && s.why.is_none() { return root.child(skeleton("craft-loads", 6)).into_any_element() }
        // Let go of, wherever that was.
        if self.own.drag.as_ref().is_some_and(|d| !d.picked) && !cx.has_active_drag() { let own = Rc::make_mut(&mut self.own); (own.drag, own.aim) = (None, None) }
        let key = || s.hotkey.as_deref().map(keys);
        let Some(u) = self.parts(cx) else {
            let says = |text: SharedString| div().flex().flex_wrap().items_center().justify_center().gap(px(5.)).body(MD).text_color(DIM).child(text);
            return root.child(match (&s.phase, &s.bases) {
                (Phase::Loading, _) => skeleton("craft-loads", 6).into_any_element(),
                (Phase::Failed, _) => empty_with(Some(picture("essence.png", 40.)), "Couldn't load the mod list, try again", key().map(|k| k.into_any_element()).into_iter().collect()).into_any_element(),
                (_, Some(bases)) => setup::scratch(self, &s, bases, w, cx),
                _ => div().p(px(24.)).child(says(s.why.clone().unwrap_or_default().into())).into_any_element(),
            }).into_any_element()
        };
        let held = u.b.held && u.b.pick.is_some();
        let (in_hand, drawn) = self.in_hand(&u.b, w, cx);
        // The item's rows show none under what is held; what can be picked still does.
        let mod_in_hand = u.picked().map(|d| self.at_mouse(self.mouse, 14.).child(d.of.face()));
        let drawn = drawn || mod_in_hand.is_some();
        if held || mod_in_hand.is_some() { w.quiet_tooltips() }
        let picks = u.b.pick.is_some();
        // A jewel's texts go by its base.
        let class = if u.b.item.class.contains("Jewel") { u.b.item.base.as_str().into() } else { u.b.item.class.clone() };
        // A material's tooltip has what it does for this item first.
        let page = woke_ui::parts::item::on_gear(&class, || self.page(&u, w, cx));
        root.child(page)
            .on_mouse_move(cx.listener(move |this, e: &MouseMoveEvent, _, cx| { this.mouse = e.position; if drawn { cx.notify() } }))
            // Anywhere on the window it lets go. With empty hands the click is the window's own.
            .on_mouse_down(MouseButton::Right, cx.listener(move |this, _, w, cx| if this.put_down(cx) { cx.stop_propagation() } else if picks && !typing(w) { cx.stop_propagation(); this.feature.act(Do::LetGo) }))
            .on_mouse_down(MouseButton::Navigate(NavigationDirection::Back), cx.listener(|this, _, _, cx| { cx.stop_propagation(); this.feature.act(Do::Step(-1)) }))
            .on_mouse_down(MouseButton::Navigate(NavigationDirection::Forward), cx.listener(|this, _, _, cx| { cx.stop_propagation(); this.feature.act(Do::Step(1)) }))
            .children(in_hand).children(mod_in_hand).children(self.used()).into_any_element()
    }
}
/// A box on the right: its head stays, what is in it scrolls.
fn scrolls(id: &'static str, head: AnyElement, scroll: &ScrollHandle, inside: impl IntoIterator<Item = AnyElement>) -> gpui::Div {
    bits::boxed().flex_1().min_w_0().min_h_0().bg(BOX_GROUND).child(head)
        .child(div().relative().flex().flex_col().flex_1().min_h_0()
            .child(div().placed(id).flex().flex_col().gap(px(8.)).flex_1().min_h_0().p(px(8.)).overflow_y_scroll().track_scroll(scroll).children(inside)))
}
