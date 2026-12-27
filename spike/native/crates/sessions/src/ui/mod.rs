//! The Sessions window: the play session on top, every map you ran with what
//! killed you in it, your play sessions, and Farming's old ones. It draws the
//! feature's `State` and asks it for changes; of its own it has what is picked,
//! unfolded or half typed.
mod after;
mod deaths;
mod dock;
mod farming;
mod glance;
mod history;
mod night_card;
mod nights;
pub(crate) mod words;
pub use words::date;

pub use dock::SessionsIcon;
pub use night_card::per_hour_of;

use crate::feature::{Do, KIND, Sessions, State};
use crate::listing::{Away, Listing, Pick};
use crate::totals::Range;
use farming::Typing;
use gpui::{AnyElement, App, Context, Entity, EventEmitter, FocusHandle, Focusable, IntoElement, KeyDownEvent, Render, ScrollHandle, SharedString, Window, div, prelude::*, px};
use serde_json::{Value, json};
use std::sync::Arc;
use woke_base::time::now_ms;
use woke_feature::Handle;
use woke_market::deck_tool::{self, Decks};
use woke_market::ui::DecksWindow;
use woke_net::prices::units::PriceUnit;
use woke_ui::look::art;
use woke_ui::parts::choose::segmented;
use woke_ui::parts::look::*;
use woke_ui::parts::on;
use woke_ui::parts::reach::ByKey as _;
use woke_ui::parts::states::{Tone, banner};
use woke_ui::parts::table::{Table, stepped, time_key};
use woke_ui::parts::tabs::{page, tab, tabs};
use woke_ui::widgets::button;
use woke_window::{At, Body, Head, Say, Spec, Tall, follow};
use words::Money;

/// Its picture: a Chronicle of Atzoatl.
pub(crate) const ART: &str = "https://web.poecdn.com/gen/image/WzI1LDE0LHsiZiI6IjJESXRlbXMvTWFwcy9UZW1wbGVNYXAiLCJ3IjoxLCJoIjoxLCJzY2FsZSI6MX1d/9be10cc6b3/TempleMap.png";
const OLD: &str = "From Farming's old history";
const RANGES: [Range; 3] = [Range::Week, Range::League, Range::All];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Tab { #[default] History, Nights, /** The Stacked decks tool's past ones, PoE 1 only. */ Decks, /** Farming's old ones, and the maps in them. */ Sessions, Maps }

/// Map history as last worked out, and what of.
struct Listed { of: Arc<State>, pick: Pick, minute: i64, is: Arc<Listing> }
/// A row that is open: a map's instance or a death, and the map its mods are of.
#[derive(Clone, PartialEq)]
struct Unfolded { row: String, run: Option<String> }

pub struct SessionsWindow {
    of: Handle<Sessions>,
    /// Its state is there while the tool is on.
    decks: Handle<Decks>,
    decks_tab: Entity<DecksWindow>,
    at: At,
    focus: FocusHandle,
    /// As last drawn.
    now: Arc<State>,
    in_sight: bool,
    /// Which game's maps were asked for, all of them.
    asked: Option<bool>,
    tab: Tab,
    /// The play session picked to stand on top.
    night: Option<String>,

    pick: Pick,
    listed: Option<Listed>,
    /// The map picked, by when you entered it; and one still to be found in the list.
    map: Option<i64>,
    bring: Option<i64>,
    away: Option<Away>,
    /// The list goes to the picked one with the next draw.
    to_picked: bool,
    unfolded: Option<Unfolded>,

    /// Only that strategy's.
    strategy: Option<String>,
    /// The old session that is open, and in it a drop on its way to another map.
    open: Option<String>,
    moving: Option<(usize, usize)>,
    typing: Option<Typing>,

    nights: Table,
    sessions: Table,
    tiles: Table,
    /// Of Map history, and of an open session.
    scroll: [ScrollHandle; 2],
}
impl EventEmitter<Say> for SessionsWindow {}
impl Focusable for SessionsWindow { fn focus_handle(&self, _: &App) -> FocusHandle { self.focus.clone() } }

impl Body for SessionsWindow {
    const KIND: &'static str = KIND;
    fn spec(_: bool) -> Spec { Spec { title: "Sessions", picture: Some(ART), width: 544., tall: Tall::Fits(0.75), least: (440., 320.) } }
    fn first(_: bool) -> Value {
        json!({ "wmTitle": "Sessions", "wmFlags": ["invisible-on-blur"], "anchor": { "pos": "tl", "x": 10, "y": 12 }, "unit": "div", "range": "league", "bosses": true })
    }
    fn head(&mut self, _: &mut Window, _: &mut Context<Self>) -> Head {
        let Some(s) = self.of.state() else { return Head::default() };
        let waits = Money(s.desk.rates).waits();
        Head {
            title: s.desk.title.clone().map(Into::into), hotkey: s.desk.hotkey.clone(),
            lights: if waits { vec![(WARN, "Waiting for poe.ninja prices: sessions saved without a divine rate need today's".into())] } else { vec![] },
            keys: vec![("Esc", "Back out of an open session"), ("Shift + ←", "The range before (Shift + →: after)"), ("Del", "Remove or leave out (Undo for a moment after)")],
            ..Head::default()
        }
    }
    /// "history", "nights", or "map:" with when you entered it: a tab, or what a search has under "saved".
    fn go(&mut self, to: &Value, _: &mut Window, cx: &mut Context<Self>) {
        let Some(name) = to["tab"].as_str().or(to["saved"].as_str()) else { return };
        if let Some(at) = name.strip_prefix("map:").and_then(|n| n.parse().ok()) { self.night = None; return self.pick_map(at, cx) }
        let tab = match name { "history" => Tab::History, "nights" => Tab::Nights, "decks" => Tab::Decks, "sessions" => Tab::Sessions, "maps" => Tab::Maps, _ => return };
        self.night = None;
        self.turn_to(tab, cx);
    }
    fn shown(&mut self, on: bool, cx: &mut Context<Self>) {
        self.in_sight = on;
        // A price half typed counts, as when you click beside it: the list goes with the window.
        if !on {
            self.keep(cx);
            self.decks.act(deck_tool::Do::Tab(None));
        }
        self.of.act(Do::Open(on));
        if !on && self.asked.take().is_some() { self.of.act(Do::History(false)) }
        cx.notify();
    }
    fn back_out(&mut self, w: &mut Window, cx: &mut Context<Self>) -> bool {
        cx.notify();
        if self.tab == Tab::Decks && self.decks_tab.update(cx, |d, cx| d.back_out(w, cx)) { return true }
        // What was typed is dropped.
        self.typing.take().is_some() || self.moving.take().is_some() || (self.tab == Tab::Sessions && self.open.take().is_some())
    }
    fn key(&mut self, e: &KeyDownEvent, w: &mut Window, cx: &mut Context<Self>) -> bool {
        if let Some(by) = time_key(e, w) {
            if let Some(r) = stepped(self.now.desk.range, &RANGES, by) { self.of.act(Do::Range(r)) }
            return true
        }
        match self.tab {
            Tab::History => false,
            Tab::Nights => self.nights.key(e, w, cx),
            Tab::Decks => self.decks_tab.update(cx, |d, cx| d.key(e, w, cx)),
            Tab::Sessions if self.open.is_some() => false,
            Tab::Sessions => self.session_key(e, cx) || self.sessions.key(e, w, cx),
            Tab::Maps => self.tiles.key(e, w, cx),
        }
    }
}

impl SessionsWindow {
    pub fn new(of: Handle<Sessions>, decks: Handle<Decks>, at: At, _: &mut Window, cx: &mut Context<Self>) -> Self {
        follow(&of, cx);
        follow(&decks, cx);
        let focus = cx.focus_handle();
        let decks_tab = cx.new(|cx| DecksWindow::in_sessions(at.clone(), decks.clone(), focus.clone(), cx));
        cx.subscribe(&decks_tab, |_, _, say: &Say, cx| cx.emit(say.clone())).detach();
        SessionsWindow {
            of, decks, decks_tab, at, focus, now: Arc::default(), in_sight: false, asked: None, tab: Tab::default(), night: None,
            pick: Pick::default(), listed: None, map: None, bring: None, away: None, to_picked: false, unfolded: None,
            strategy: None, open: None, moving: None, typing: None,
            nights: Table::new(), sessions: Table::new(), tiles: Table::new(), scroll: Default::default(),
        }
    }
    fn money(&self) -> Money { Money(self.now.desk.rates) }
    fn turn_to(&mut self, tab: Tab, cx: &mut Context<Self>) { self.keep(cx); self.tab = tab; cx.notify() }
    /// A map of the strip, or of a search: its row in Map history.
    fn pick_map(&mut self, at: i64, cx: &mut Context<Self>) {
        self.turn_to(Tab::History, cx);
        (self.map, self.bring, self.away) = (Some(at), Some(at), None);
    }
    /// Farming's old sessions have their tabs while there are any, or while that isn't known yet.
    fn has_old(&self) -> bool { self.now.desk.farming.as_ref().is_none_or(|f| !f.is_empty()) }

    fn has_decks(&self) -> bool { self.decks.state().is_some_and(|s| !s.poe2) && !self.now.poe2 }
    /// Which deck sessions its tab lists, while it's in sight.
    fn decks_view(&self) -> Option<deck_tool::View> {
        let d = &self.now.desk;
        (self.in_sight && self.tab == Tab::Decks).then(|| deck_tool::View { league: (d.range != Range::All).then(|| d.league.clone()), days: (d.range == Range::Week).then_some(7), div: d.rates.pick == PriceUnit::Divine })
    }

    fn tabs(&self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let me = cx.entity().downgrade();
        let mut all = vec![tab(Tab::History, "Map history"), tab(Tab::Nights, "Play sessions")];
        if self.has_decks() { all.push(tab(Tab::Decks, "Stacked decks")) }
        if self.has_old() { all.extend([tab(Tab::Sessions, "Sessions").title(OLD).quiet(), tab(Tab::Maps, "Maps").title(OLD).quiet()]) }
        tabs("sessions-tabs", &self.tab, all, art(self.now.poe2), on(move |t, _: &mut Window, cx: &mut App| { let _ = me.update(cx, |this, cx| this.turn_to(t, cx)); }), w, cx)
    }
    fn tools(&self) -> impl IntoElement + use<> {
        let (of, per) = (self.of.clone(), self.of.clone());
        div().flex().flex_none().flex_wrap().items_center().gap(px(6.)).px(PAD).py(px(6.))
            .child(segmented("range", self.now.desk.range, &[(Range::Week, "7 days", None, GOLD_HI), (Range::League, "League", None, GOLD_HI), (Range::All, "All", None, GOLD_HI)], on(move |r, _, _| of.act(Do::Range(r)))))
            .child(div().ml(px(8.)).num(XS).text_color(DIM).child("Per hour of"))
            .child(per_hour_of("per-hour", self.now.desk.time, on(move |t, _, _| per.act(Do::Per(t)))))
    }
    /// What couldn't be read or saved. What was there stays under it.
    fn faults(&self) -> Vec<AnyElement> {
        let s = &self.now;
        [("play sessions", &s.nights_error), ("map history", &s.maps_error), ("deaths", &s.deaths_error), ("Farming sessions", &s.desk.farming_error)].into_iter().filter(|e| !e.1.is_empty()).map(|(what, why)| {
            let of = self.of.clone();
            let again = button(SharedString::from(format!("again-{what}"))).reach().child("Try again").on_click(move |_, _, _| of.act(Do::Retry));
            banner(Tone::Error, words::short(&format!("Couldn't read or save your {what}: {why}")), vec![again.into_any_element()]).into_any_element()
        }).collect()
    }
}
/// Between the window's edge and what is in it.
const PAD: gpui::Pixels = px(12.);

impl Render for SessionsWindow {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Back to the list from a session. It keeps the button with none open too, as today.
        let body = div().flex().flex_col().flex_1().min_h_0().on_mouse_down(gpui::MouseButton::Navigate(gpui::NavigationDirection::Back), cx.listener(|this, _, w, cx| { cx.stop_propagation(); this.back_out(w, cx); }));
        let Some(now) = self.of.state() else { return body.h(px(480.)) };
        // Made anew after a fault, it doesn't know of this window.
        let new = !Arc::ptr_eq(&self.now, &now);
        if new && self.in_sight && !now.desk.open {
            self.of.act(Do::Open(true));
            self.asked = None;
            if let Some(u) = &self.unfolded { self.of.act(Do::Unfold(u.run.clone())) }
        }
        // The other game: what was picked is of the one before.
        if new && now.poe2 != self.now.poe2 { (self.night, self.map, self.bring, self.unfolded, self.open, self.moving, self.typing) = (None, None, None, None, None, None, None) }
        self.now = now;
        if !self.has_old() && matches!(self.tab, Tab::Sessions | Tab::Maps) { self.tab = Tab::History }
        if self.tab == Tab::Decks && !self.has_decks() { self.tab = Tab::History }
        let view = self.decks_view();
        self.decks_tab.update(cx, |d, cx| d.lists(view, w, cx));
        if self.tab == Tab::History && self.in_sight && self.asked != Some(self.now.poe2) {
            self.asked = Some(self.now.poe2);
            self.of.act(Do::History(true));
        }
        let s = self.now.clone();
        let top = night_card::on_top(&s, self.night.as_deref(), now_ms()).map(|(n, live)| {
            let (me, of) = (cx.entity().downgrade(), self.of.clone());
            let pick = on(move |at: i64, _: &mut Window, cx: &mut App| { let _ = me.update(cx, |this, cx| this.pick_map(at, cx)); });
            night_card::night_card(&s, n, live, self.map, Some(pick), on(move |t, _, _| of.act(Do::Per(t))), &self.at.popups).border_b_1().border_color(LINE)
        });
        let page = match self.tab { Tab::History => self.history(w, cx), Tab::Nights => self.play_sessions(w, cx), Tab::Decks => self.decks_tab.clone().into_any_element(), Tab::Sessions => self.old_sessions(w, cx), Tab::Maps => self.old_maps(w, cx) };
        body.children(top).child(self.tabs(w, cx)).child(self.tools()).children(self.faults())
            .child(div().flex().flex_col().flex_basis(px(380.)).flex_grow(1.).flex_shrink(1.).min_h_0().border_t_1().border_color(LINE).child(self::page("sessions-tabs", page, w, cx)))
    }
}
