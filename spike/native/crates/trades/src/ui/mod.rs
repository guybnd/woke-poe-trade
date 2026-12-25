//! The Trades window, as it was in WidgetTrade.vue: your offers, and the sales
//! log. Everything it shows is in `Shown`, everything it does is a `Do`. The
//! offers' rows are the dock card's too.
mod dock;
mod history;
mod item;
mod log;
mod offer;

pub use dock::TradesIcon;
use crate::feature::{Do, KIND, Shown, Trades};
use futures::StreamExt;
use gpui::{AnyElement, App, Context, Div, Entity, EventEmitter, FocusHandle, Focusable, IntoElement, Render, Rgba, SharedString, Stateful, Task, Window, div, prelude::*, px};
use crate::replies;
use serde_json::{Value, json};
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;
use woke_base::time::now_ms;
use woke_core::Game;
use woke_feature::Handle;
use woke_ui::parts::bits::keys;
use woke_ui::parts::look::*;
use woke_ui::parts::on;
use woke_ui::parts::popup::Popups;
use woke_ui::parts::reach::ByKey;
use woke_ui::parts::tabs::{tab, tabs};
use woke_ui::places::Placed as _;
use woke_ui::widgets::{Act, bevel, button, item_picture, tip};
use woke_window::{At, Body, Head, Say, Spec, Tall};

/// The room at a row's ends.
const PAD: f32 = 12.;
/// How long the frame shows a note.
const NOTE: Duration = Duration::from_millis(5200);
const SET_KEY: &str = "A \"next step\" key answers without the mouse. Set it in Settings › Trades.";

/// Tells the feature.
type Tell = Rc<dyn Fn(Do)>;

pub struct TradesWindow {
    at: At,
    feature: Handle<Trades>,
    focus: FocusHandle,
    seen: bool,
    /// The last note handed to the frame.
    told: u32,
    /// How many of the history's rows are made.
    older: usize,
    /// Draws the ages anew while any is on screen.
    clock: Option<Task<()>>,
}
impl EventEmitter<Say> for TradesWindow {}
impl Focusable for TradesWindow { fn focus_handle(&self, _: &App) -> FocusHandle { self.focus.clone() } }

impl TradesWindow {
    pub fn new(at: At, feature: Handle<Trades>, _: &mut Window, cx: &mut Context<Self>) -> TradesWindow {
        let mut rings = feature.watch();
        cx.spawn(async move |this, cx| while rings.next().await.is_some() { if this.update(cx, |this, cx| { this.hear(cx); cx.notify() }).is_err() { break } }).detach();
        TradesWindow { at, feature, focus: cx.focus_handle(), seen: false, told: 0, older: history::PAGE, clock: None }
    }
    /// What there is to show, unless you have just gone to the other game.
    fn state(&self) -> Option<Arc<Shown>> { self.feature.state().filter(|s| (s.game == Game::Poe2) == self.at.poe2) }
    fn tell(&self) -> Tell { let f = self.feature.clone(); Rc::new(move |what| f.act(what)) }
    /// A new note goes to the window's foot. With the window shut it's the dock's.
    fn hear(&mut self, cx: &mut Context<Self>) {
        // The feature was made anew after a fault, and thinks it's shut.
        if self.seen && let Some(s) = self.state().filter(|s| !s.window) { self.looks(s.on_log) }
        let Some(note) = self.state().filter(|_| self.seen).and_then(|s| s.note.clone()).filter(|n| n.n != self.told) else { return };
        self.told = note.n;
        let (n, tell) = (note.n, self.tell());
        cx.emit(Say::Note(note.text.into(), note.undo.then(|| { let tell = tell.clone(); on(move |(), _: &mut Window, _: &mut App| tell(Do::Undo(n))) })));
        let feature = self.feature.clone();
        cx.spawn(async move |_, cx| { cx.background_executor().timer(NOTE).await; feature.act(Do::NoteOver(n)) }).detach();
    }
    fn looks(&self, on_log: bool) { self.feature.act(Do::Window { shown: self.seen, on_offers: !on_log }) }
    /// Ticks only while something on screen gets older.
    fn wind(&mut self, s: &Shown, cx: &mut Context<Self>) {
        let ages = self.seen && !s.on_log && (!s.offers.is_empty() || (s.history_open && !s.older.is_empty()));
        if !ages { self.clock = None; return }
        if self.clock.is_some() { return }
        self.clock = Some(cx.spawn(async move |this, cx| loop {
            cx.background_executor().timer(Duration::from_secs(1)).await;
            if this.update(cx, |_, cx| cx.notify()).is_err() { break }
        }));
    }
    fn foot(&self, s: &Shown, tell: &Tell) -> Div {
        let cues = div().flex().items_center().gap(px(10.)).mr_auto();
        let cues = if s.on_log { cues.child(cue("cue-remove", Act::Right.sign().into_any_element(), "remove", "Right-click a trade to remove it")) } else {
            cues.children(s.step_key.as_ref().map(|k| cue("cue-step", keys(k).into_any_element(), "next step", "Next step for the top offer")))
                .child(cue("cue-reply", Act::Click.sign().into_any_element(), "reply", "Replies send one chat line per click"))
        };
        div().flex().flex_none().items_center().gap(px(8.)).px(px(PAD)).py(px(5.)).border_t_1().border_color(LINE).num(SM).text_color(DIM).child(cues)
            .children((!s.on_log && s.step_key.is_none()).then(|| { let tell = tell.clone(); chip("set-key").child(icon('\u{f11c}', XS)).child("set key").tooltip(tip(SET_KEY)).on_click(move |_, _, _| tell(Do::Settings)) }))
            .child(prices_age(s.prices_at))
    }
}

/// A key or the mouse, and what it does here.
fn cue(id: &'static str, sign: AnyElement, words: &'static str, title: &'static str) -> Stateful<Div> {
    div().placed(id).flex().flex_none().items_center().gap(px(4.)).num(XS).text_color(DIM).whitespace_nowrap().child(sign).child(words).tooltip(tip(title))
}
/// A square tag to click.
fn chip(id: impl Into<gpui::ElementId>) -> Stateful<Div> {
    div().placed(id).flex().flex_none().items_center().gap(px(4.)).h(woke_ui::look::tall(20.)).px(px(7.)).label(MD).text_color(DIM).bg(CHIP_GROUND).border_1().border_color(CHIP_LINE).rounded(px(2.))
        .cursor_pointer().reach().hover(|s| s.text_color(GOLD_HI).border_color(FRAME_HI))
}
/// A small button; the lit one is what's next.
fn small(id: impl Into<gpui::ElementId>, lit: bool) -> Stateful<Div> {
    bevel(id).reach().h(woke_ui::look::tall(22.)).gap(px(4.)).when(lit, |d| d.bg(BEVEL_PRIMARY).border_color(FRAME_LIT).text_color(GOLD_HI))
}
/// How old the prices are (WAgeDot).
fn prices_age(at: Option<i64>) -> Stateful<Div> {
    let mins = at.map(|t| (now_ms() - t).max(0) / 60_000);
    let ink = match mins { Some(m) if m < 15 => UP, Some(m) if m < 120 => WARN, _ => FAINT };
    let words: SharedString = at.map_or("—".into(), |t| woke_net::prices::units::ago(Some(t as f64), now_ms() as f64).into());
    let title: SharedString = at.map_or("No prices from poe.ninja yet".into(), |t| format!("Prices from poe.ninja, read {} at {}", log::day_name(t, now_ms()), log::clock(t)).into());
    div().placed("prices-age").flex().flex_none().items_center().gap(px(4.)).num(XS).text_color(if ink == FAINT { FAINT } else { DIM }).whitespace_nowrap().child(div().flex_none().size(px(6.)).rounded_full().bg(ink)).child(words).tooltip(tip(title))
}
/// What is said where nothing is: a picture, a few words, and what to do.
fn nothing(id: &'static str, picture: &str, words: &'static str, title: &'static str) -> Stateful<Div> {
    div().placed(id).flex().flex_none().flex_col().items_center().gap(px(8.)).px(px(PAD)).py(px(20.)).body(MD).text_color(DIM).child(item_picture(picture, 24.)).child(words).tooltip(tip(title))
}
fn signed(ink_up: bool) -> Rgba { if ink_up { UP } else { DOWN } }

impl Body for TradesWindow {
    const KIND: &'static str = KIND;
    fn spec(_: bool) -> Spec { Spec { title: "Trades", picture: Some("/images/divine.png"), width: 416., tall: Tall::Fits(0.7), least: (300., 200.) } }
    fn first(_: bool) -> Value {
        let replies: serde_json::Map<String, Value> = replies::ALL.iter().map(|r| (r.0.into(), r.2.into())).collect();
        json!({ "wmTitle": "Trades", "anchor": { "pos": "tr", "x": 98, "y": 15 }, "stepHotkey": null, "busyHotkey": null, "skipHotkey": null, "replies": replies, "ping": true, "trackBuying": true, "tab": "offers" })
    }
    fn head(&mut self, _: &mut Window, _: &mut Context<Self>) -> Head {
        Head { hotkey: self.state().and_then(|s| s.step_key.clone()), ..Head::default() }
    }
    fn go(&mut self, to: &Value, _: &mut Window, _: &mut Context<Self>) {
        if let Some(tab) = to["tab"].as_str().filter(|t| ["log", "offers"].contains(t)) { self.feature.act(Do::OnLog(tab == "log")); self.looks(tab == "log") }
    }
    fn shown(&mut self, on: bool, cx: &mut Context<Self>) {
        self.seen = on;
        self.looks(self.state().is_some_and(|s| s.on_log));
        if !on { self.clock = None }
        self.hear(cx);
        cx.notify();
    }
}

impl Render for TradesWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let root = div().flex().flex_col().flex_auto().min_h_0().body(MD);
        let Some(s) = self.state() else { return root };
        self.wind(&s, cx);
        let tell = self.tell();
        let open = s.offers.iter().filter(|r| r.offer.is_open()).count();
        let pick = { let me = cx.weak_entity(); on(move |to: bool, _: &mut Window, cx: &mut App| { let _ = me.update(cx, |this, _| { this.feature.act(Do::OnLog(to)); this.looks(to) }); }) };
        let head = div().flex_none().px(px(8.)).pt(px(8.)).bg(ca(0, 0.18)).child(tabs("trades-tabs", &s.on_log, vec![tab(false, "Offers").count(open), tab(true, "Log")], woke_ui::look::art(self.at.poe2), pick, window, cx));
        let problem = s.sales_error.as_ref().map(|e| { let tell = tell.clone();
            div().flex().flex_none().items_center().gap(px(8.)).px(px(PAD)).py(px(6.)).num(SM).bg(Rgba { a: 0.1, ..DOWN }).border_b_1().border_color(Rgba { a: 0.3, ..DOWN })
                .child(icon('\u{f071}', XS).text_color(DOWN)).child(div().flex_1().min_w_0().child(format!("Couldn't read the sales log: {e}"))).child(button("retry").flex_none().child("Retry").on_click(move |_, _, _| tell(Do::ReadSales))) });
        let page = div().id(if s.on_log { "log" } else { "offers" }).flex().flex_col().flex_auto().min_h_0().overflow_y_scroll();
        let page = if s.on_log { page.children(log::page(&s, &self.at.popups, &tell)) } else {
            let more = { let me = cx.weak_entity(); on(move |(), _: &mut Window, cx: &mut App| { let _ = me.update(cx, |this, cx| { this.older += history::PAGE; cx.notify() }); }) };
            let none = s.offers.is_empty().then(|| {
                let set = s.step_key.is_none().then(|| { let tell = tell.clone(); button("set-next-step").reach().child(icon('\u{f11c}', XS)).child("Set next-step key").on_click(move |_, _, _| tell(Do::Settings)) });
                nothing("no-offers", "/images/divine.png", "No open offers", "Trade whispers you get (and send) show up here and in the trade icon while you play.").children(set)
            });
            page.children(none).children(offers(&s, Some(&self.at.popups), &tell)).children(history::history(&s, self.older, more, Some(&self.at.popups), &tell))
        };
        root.children(problem).child(head).child(page).child(self.foot(&s, &tell))
    }
}

/// Every offer in the queue and those that just closed: in the window and in the dock's card.
fn offers(s: &Shown, popups: Option<&Entity<Popups>>, tell: &Tell) -> Vec<AnyElement> {
    let now = now_ms();
    s.offers.iter().enumerate().map(|(i, r)| {
        let look = offer::Look { now, game: s.game, rows: s.rows, first: i == 0, open: s.expanded.as_ref() == Some(&r.offer.id), key: s.step_key.as_deref().filter(|_| s.front.as_ref() == Some(&r.offer.id)), popups };
        offer::offer(&r.offer, Some(r), look, tell)
    }).collect()
}
