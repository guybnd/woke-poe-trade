//! Essence scan's window: the monoliths it read, the last one on top.
use super::{NO_PRICE, PAD, light, price, trouble};
use crate::essence::{Do, Entry, Essences, KIND, Now, State};
use gpui::{Context, EventEmitter, FocusHandle, Focusable, IntoElement, Render, Window, div, prelude::*, px};
use serde_json::{Value, json};
use std::sync::Arc;
use woke_feature::Handle;
use woke_net::prices::units::Rates;
use woke_over::rules::essence::MEDS;
use woke_ui::parts::bits::{icon_button, keys};
use woke_ui::parts::item::{Named, art};
use woke_ui::parts::look::*;
use woke_ui::parts::on;
use woke_ui::parts::reach::ByKey as _;
use woke_ui::places::Placed as _;
use woke_ui::parts::states::empty_with;
use woke_ui::widgets::{bar_button, picture, tip};
use woke_window::{Age, At, Body, Head, Say, Spec, follow};

/// So many of the last ones.
const LISTED: usize = 8;

pub struct EssenceWindow { of: Handle<Essences>, focus: FocusHandle }
impl EventEmitter<Say> for EssenceWindow {}
impl Focusable for EssenceWindow { fn focus_handle(&self, _: &gpui::App) -> FocusHandle { self.focus.clone() } }
impl EssenceWindow {
    pub fn new(of: Handle<Essences>, _: At, _: &mut Window, cx: &mut Context<Self>) -> Self { follow(&of, cx); EssenceWindow { of, focus: cx.focus_handle() } }
}

impl Body for EssenceWindow {
    const KIND: &'static str = KIND;
    fn spec(_: bool) -> Spec { Spec { title: "Essence scan", picture: Some("/images/essence.png"), width: 484., ..Spec::default() } }
    fn first(_: bool) -> Value {
        json!({
            "wmFlags": ["invisible-on-blur"], "wmTitle": "Essence scan", "anchor": { "pos": "tr", "x": 98, "y": 30 },
            "hotkey": "Alt + V", "onceHotkey": null, "flagTypes": MEDS, "valueAlertChaos": 50, "autoInMaps": false, "iconWhenOff": true,
        })
    }
    fn head(&mut self, _: &mut Window, _: &mut Context<Self>) -> Head {
        let Some(s) = self.of.state() else { return Head::default() };
        let act = |what: fn() -> Do| { let of = self.of.clone(); move |_: &gpui::ClickEvent, _: &mut Window, _: &mut gpui::App| of.act(what()) };
        let (runs, ink) = (s.now != Now::Off, light_of(s.now));
        let caps = |k: &Option<String>| k.as_ref().map(|k| keys(k));
        // Its title keeps its room whatever its keys are; the width it starts with is for two caps.
        let caps_in = [&s.hotkey, &s.once_hotkey].into_iter().flatten().map(|k| k.split(" + ").count()).sum::<usize>();
        Head {
            wider: 37.4 * (caps_in as f32 - 2.),
            title: s.title.clone().map(Into::into), updated: s.prices_at.map(|at| (at as i64, Age { fresh: 40, old: 180 })),
            buttons: vec![
                bar_button("read-once").reach().child("Read once").children(caps(&s.once_hotkey)).tooltip(tip("Read every essence on screen once")).on_click(act(|| Do::Once)).into_any_element(),
                bar_button("toggle").reach().child(light(ink, s.now == Now::Scanning)).child(if runs { "Stop" } else { "Start" }).children(caps(&s.hotkey))
                    .on_click(act(|| Do::Toggle)).into_any_element(),
            ],
            ..Head::default()
        }
    }
    fn shown(&mut self, on: bool, _: &mut Context<Self>) { self.of.act(Do::Open(on)) }
}
pub(super) fn light_of(now: Now) -> gpui::Rgba { match now { Now::Off => FAINT, Now::Scanning => UP, Now::Paused => WARN } }

/// One monolith, in the window and in the card.
pub(super) fn entry(e: &Entry, rates: &Rates) -> impl IntoElement + use<> {
    let (tag, why) = woke_over::verdict(e.rated.verdict, art(&Named::new("Vaal Orb"), 16., '\u{f0c3}'));
    div().flex().flex_none().items_center().gap(px(8.)).px(PAD).py(px(3.)).border_b_1().border_color(LINE_SOFT).body(MD)
        .child(tag.min_w(px(76.)).placed(gpui::SharedString::from(format!("verdict-{}", e.label()))).tooltip(tip(why)))
        .child(div().flex_1().min_w_0().truncate().child(e.label()))
        .child(price(("total", e.id as usize), rates, e.total(), MD, NO_PRICE))
}

impl Render for EssenceWindow {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let s: Arc<State> = self.of.state().unwrap_or_default();
        let flags = if s.flags.is_empty() { "nothing".into() } else { s.flags.join(", ") };
        div().flex().flex_col().flex_1().min_h_0()
            .children(s.message.as_ref().map(|m| trouble(m, false)).or_else(|| s.problem.as_ref().map(|p| trouble(p, true))))
            .children(s.once.clone().map(|t| div().flex_none().px(PAD).pt(px(8.)).body(XS).text_color(DIM).child(t)))
            .children(s.entries.iter().rev().take(LISTED).map(|e| entry(e, &s.rates)))
            .children(s.entries.is_empty().then(|| empty_with(Some(picture("essence.png", 32.)), "Hover a monolith", vec![])))
            .child(div().flex().flex_none().items_center().gap(px(8.)).px(PAD).py(px(4.)).min_h(woke_ui::look::tall(28.)).border_t_1().border_color(LINE).body(SM).text_color(DIM)
                .child(div().flex_1().min_w_0().truncate().child(format!("{} read \u{b7} flag {flags}", s.entries.len())))
                .children((!s.entries.is_empty()).then(|| icon_button("clear", '\u{f12d}', "Clear. You can undo.").on_click(cx.listener(|this, _, _, cx| {
                    this.of.act(Do::Clear);
                    let of = this.of.clone();
                    cx.emit(Say::Note("Scan list cleared".into(), Some(on(move |(), _, _| of.act(Do::PutBack)))));
                })))))
    }
}
