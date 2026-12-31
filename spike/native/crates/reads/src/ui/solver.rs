//! Expedition Solver's window: its two ways to read the screen, and the runes you
//! take to the next Remnant.
use super::{PAD, add_key, light, trouble};
use crate::solver::{Do, KIND, Light, Slot, Solver, State, Unnamed};
use gpui::{Context, Div, Entity, EventEmitter, FocusHandle, Focusable, IntoElement, Render, Rgba, SharedString, Stateful, Window, div, prelude::*, px, rgb};
use serde_json::{Value, json};
use std::sync::{Arc, LazyLock};
use std::time::Duration;
use woke_feature::Handle;
use woke_over::rules::rune::{self, Colour};
use woke_settings::upgrade::{CARRY_KEY, KEYS_JX, WATCH_KEY};
use woke_ui::parts::bits::{icon_button, keys, toggle};
use woke_ui::parts::choose::choose;
use woke_ui::parts::look::*;
use woke_ui::parts::on;
use woke_ui::parts::popup::Popups;
use woke_ui::parts::reach::ByKey as _;
use woke_ui::parts::states::chip_button;
use woke_ui::places::Placed as _;
use woke_ui::widgets::{item_picture, tip};
use woke_window::{At, Body, Head, Say, Spec, follow};

pub struct SolverWindow { of: Handle<Solver>, focus: FocusHandle, popups: Entity<Popups> }
impl EventEmitter<Say> for SolverWindow {}
impl Focusable for SolverWindow { fn focus_handle(&self, _: &gpui::App) -> FocusHandle { self.focus.clone() } }
impl SolverWindow {
    pub fn new(of: Handle<Solver>, at: At, _: &mut Window, cx: &mut Context<Self>) -> Self { follow(&of, cx); SolverWindow { of, focus: cx.focus_handle(), popups: at.popups } }
    /// Where its keys are set.
    fn set_key(&self, id: &'static str, title: &'static str, cx: &mut Context<Self>) -> Stateful<Div> { add_key(id, title).on_click(cx.listener(|_, _, _, cx| { cx.stop_propagation(); cx.emit(Say::Settings) })) }

    /// A way to read: lit while it goes on, a click starts or stops it.
    fn tile(&self, t: Tile, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let (lit, what) = (t.is != Light::Off, t.what);
        let key = match &t.key { Some(k) => keys(k).into_any_element(), None => self.set_key(t.key_id, t.key_title, cx).into_any_element() };
        div().placed(t.id).flex().flex_col().flex_1().min_w_0().items_center().gap(px(4.)).px(px(6.)).py(px(8.)).border_1().rounded(px(3.)).text_color(FG).body(MD).cursor_pointer().reach()
            .map(|d| if lit { d.border_color(ACCENT).bg(Rgba { a: 0.12, ..ACCENT }).shadow(vec![shadow(0., 0., 8., 0., Rgba { a: 0.3, ..ACCENT }, false)]) } else { d.border_color(LINE).bg(PANEL_2).hover(|s| s.border_color(LINE_STRONG)) })
            .tooltip(tip(t.title)).on_click(cx.listener(move |this, _, _, _| this.of.act(what())))
            .child(div().flex().items_center().justify_center().gap(px(6.)).child(light(match t.is { Light::Off => FAINT, Light::On => UP, Light::Paused => WARN }, t.is == Light::On)).child(div().semibold().child(t.word)))
            .child(key)
    }
    fn unnamed(&self, i: usize, u: &Unnamed) -> impl IntoElement + use<> {
        static BY_NAME: LazyLock<Vec<(String, SharedString)>> = LazyLock::new(|| { let mut all: Vec<_> = rune::all().iter().map(|r| (r.id.clone(), SharedString::from(r.name.clone()))).collect(); all.sort_by(|a, b| a.1.cmp(&b.1)); all });
        let (of, u) = (self.of.clone(), u.clone());
        let all = std::iter::once((String::new(), "Which rune?".into())).chain(BY_NAME.iter().cloned()).collect();
        div().flex().flex_none().items_center().gap(px(6.)).px(PAD).py(px(2.)).body(SM)
            .child(div().flex_1().min_w_0().truncate().text_color(DIM).child(u.place.clone()))
            .child(choose(format!("name-{i}"), &String::new(), all, &self.popups, on(move |rune: String, _, _| of.act(Do::Name { of: u.clone(), rune }))).w(px(150.)))
    }
}
struct Tile { id: &'static str, word: &'static str, is: Light, title: &'static str, key: Option<String>, key_id: &'static str, key_title: &'static str, what: fn() -> Do }

fn edge(c: Option<Colour>) -> Rgba { match c { Some(Colour::Gold) => rgb(0xe6c35c), Some(Colour::Purple) => rgb(0xb07cff), Some(Colour::Silver) => rgb(0xd8dce4), Some(Colour::Blue) => rgb(0x5aa0ff), None => FRAME } }
/// A rune's square, framed in the rune's colour.
pub(super) fn square(r: &Slot) -> Stateful<Div> {
    div().placed(SharedString::from(format!("rune-{}", r.id))).relative().flex().flex_none().h(woke_ui::look::tall(34.)).min_w(woke_ui::look::tall(34.)).items_center().justify_center().border_1().border_color(edge(r.colour)).rounded(px(2.)).bg(WELL).shadow(vec![shadow(0., 0., 6., 0., ca(0, 0.6), true)])
        .child(match &r.icon { Some(p) => item_picture(p, 27.), None if r.colour.is_none() => div().px(px(6.)).body(XS).text_color(DIM).child(r.name.clone()).into_any_element(), None => div().label(LG).text_color(GOLD_HI).child(r.letter.clone()).into_any_element() })
}
/// The same in the window and in the card: what it is at once on hover.
pub(super) fn slot(r: &Slot, more: &str) -> Stateful<Div> { square(r).tooltip_show_delay(Duration::ZERO).tooltip(tip(format!("{}{more}", r.title))) }
pub(super) fn head(text: &'static str) -> Div { div().flex().flex_none().items_center().gap(px(6.)).px(PAD).pt(px(6.)).pb(px(2.)).min_h(woke_ui::look::tall(28.)).body(SM).text_color(DIM).child(text) }
pub(super) fn count(n: usize) -> impl IntoElement { div().flex_none().px(px(5.)).rounded_full().bg(PANEL_2).num(XS).text_color(FG).child(n.to_string()) }

impl Body for SolverWindow {
    const KIND: &'static str = KIND;
    fn spec(_: bool) -> Spec { Spec { title: "Expedition Solver", picture: Some("/images/runeshape/power.png"), width: 412., ..Spec::default() } }
    fn first(_: bool) -> Value {
        json!({
            "wmFlags": ["invisible-on-blur"], "wmTitle": "Expedition Solver", "anchor": { "pos": "tr", "x": 98, "y": 30 },
            "hotkey": WATCH_KEY, "scanHotkey": "Alt + Q", "carryHotkey": CARRY_KEY, "resetHotkey": "Ctrl + Alt + G", KEYS_JX: true,
            "weights": {}, "carried": [], "glyphs": [], "showPrices": true, "showRumours": true, "showEssences": true, "area": null,
        })
    }
    fn head(&mut self, _: &mut Window, _: &mut Context<Self>) -> Head {
        let Some(s) = self.of.state() else { return Head::default() };
        let of = self.of.clone();
        let area = chip_button("scan-area", false).child(if s.area { "Area: set" } else { "Area: auto" }).child(icon('\u{f304}', px(9.)).opacity(0.7))
            .tooltip(tip(if s.area { "Scan area set by hand. Click: show it and move it" } else { "Scan area: the built-in place. Click: show it and move it" })).on_click(move |_, _, _| of.act(Do::Area));
        Head { title: s.title.clone().map(Into::into), buttons: vec![area.into_any_element()], ..Head::default() }
    }
}

impl Render for SolverWindow {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let s: Arc<State> = self.of.state().unwrap_or_default();
        let read = Tile {
            id: "read", word: "Read once", is: s.read, key: s.read_key.clone(), key_id: "read-key", key_title: "Set the read key", what: || Do::Read,
            title: match s.read { Light::Paused => "Paused while another scan runs", Light::On => "Reading the screen until your next click in game. Click: stop", Light::Off => "Read the screen once: the Combinations panel, a charted island, an essence monster's label or an atlas passive's essence options. Any click in game puts it away" },
        };
        let watch = Tile {
            id: "watch", word: "Watch", is: s.watch, key: s.watch_key.clone(), key_id: "watch-key", key_title: "Set the Watch key", what: || Do::Watch,
            title: match s.watch { Light::Paused => "Paused while another scan runs. Click: take the screen over", Light::On => "Watching: marks each panel as it opens. Click: stop", Light::Off => "Watch: re-reads the screen whenever a panel is open, till stopped" },
        };
        let (add, how) = match &s.carry_key {
            Some(k) => (keys(k).into_any_element(), format!("Taking a rune? Hover it and press {k}, or right-click it while marked")),
            None => (self.set_key("carry-key", "Set the carry key", cx).into_any_element(), "Taking a rune? Right-click it while marked".into()),
        };
        div().flex().flex_col().flex_1().min_h_0()
            .children(s.message.as_ref().map(|m| trouble(m, false)).or_else(|| s.problem.as_ref().map(|p| trouble(p, true))))
            .child(div().flex().flex_none().gap(px(8.)).px(PAD).pt(px(8.)).pb(px(2.)).child(self.tile(read, cx)).child(self.tile(watch, cx)))
            .child(head("Taking to the next Remnant").children((!s.carried.is_empty()).then(|| count(s.carried.len()))).child(div().flex_1())
                .children((!s.carried.is_empty()).then(|| icon_button("clear", '\u{f01e}', match &s.clear_key { Some(k) => format!("Clear the list ({k}). You can undo."), None => "Clear the list. You can undo.".into() })
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.of.act(Do::Clear);
                        let of = this.of.clone();
                        cx.emit(Say::Note(CLEARED.into(), Some(on(move |(), _, _| of.act(Do::PutBack)))));
                    })))))
            .child(div().placed("carried").flex().flex_none().flex_wrap().gap(px(4.)).px(PAD).pt(px(2.)).pb(px(8.))
                .children(s.carried.iter().map(|r| {
                    let id = r.id.clone();
                    slot(r, "\nClick: not carried after all").cursor_pointer().reach().hover(|s| s.bg(PANEL_2)).on_click(cx.listener(move |this, _, _, _| this.of.act(Do::Carry(id.clone()))))
                }))
                .child(div().placed("add").flex().flex_none().h(woke_ui::look::tall(34.)).min_w(woke_ui::look::tall(34.)).items_center().justify_center().px(px(4.)).border_1().border_dashed().border_color(FRAME).rounded(px(2.)).child(add).tooltip(tip(how))))
            .child(div().flex().flex_none().px(PAD).pb(px(8.)).child({
                let of = self.of.clone();
                toggle("bar-names", s.names, "Names on the bar in game", on(move |is: bool, _, _| of.act(Do::Names(is)))).tooltip(tip("In the map you took them in, your runes stand in a row above the toolbar. On: with their names, off: only their pictures"))
            }))
            .when(!s.unnamed.is_empty(), |d| d.child(head("Name these once (the reward beside them can't be read)")).child(div().flex().flex_col().flex_none().pb(px(6.)).children(s.unnamed.iter().enumerate().map(|(i, u)| self.unnamed(i, u)))))
    }
}
pub(super) const CLEARED: &str = "Taking to the next Remnant: list cleared";
