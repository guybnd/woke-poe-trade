//! The Lab gems window (WidgetLabGems.vue) and its part of the Labyrinth's card over the game.
use woke_ui::parts::moves::Folds as _;
use super::bits::{caret, grow, tag};
use crate::gems::{Colour, Mode, STATES, state_text};
use crate::lab_gems::{Do, KIND, LabGems, Row, Shown, Sums};
use gpui::{AnyElement, App, ClickEvent, Context, Div, ElementId, Entity, EventEmitter, FocusHandle, Focusable, Pixels, Rgba, Render, ScrollHandle, SharedString, Stateful, Window, div, prelude::*, px};
use serde_json::{Value, json};
use std::sync::Arc;
use woke_dock::play::look::Look;
use woke_dock::play::zone::Kind;
use woke_dock::play::{Id, Ink, Tool, World};
use woke_feature::Handle;
use woke_net::prices::units::{Rates, Show};
use woke_ui::look::{row_height, tall, wide};
use woke_ui::parts::bits::{icon_button, info};
use woke_ui::parts::choose::{choose, number_box};
use woke_ui::parts::item::{Named, art, names, tipped};
use woke_ui::parts::look::*;
use woke_ui::parts::popup::Popups;
use woke_ui::parts::price::window_price;
use woke_ui::parts::reach::ByKey as _;
use woke_ui::parts::states::{chip, empty_with, skeleton};
use woke_ui::parts::tabs::{page, pages, tab, tabs};
use woke_ui::parts::{On, on};
use woke_ui::places::{Placed as _, word};
use woke_ui::widgets::{item_picture, picture, tip};
use woke_window::{Age, At, Body, Head, Say, Spec, Tall};

/// A Gemcutter's Prism.
const ART: &str = "https://web.poecdn.com/gen/image/WzI1LDE0LHsiZiI6IjJESXRlbXMvQ3VycmVuY3kvQ3VycmVuY3lHZW1RdWFsaXR5Iiwic2NhbGUiOjF9XQ/dbe9678a28/CurrencyGemQuality.png";
const PAD: Pixels = px(12.);
const COLUMN: f32 = 76.;
const THIN: &str = "Thin market: few poe.ninja days this week";
const SKIP: &str = "Skip low confidence: leave thin-market gems out. They count as 0 and leave the lists. Most gems are thin, so EVs become a floor.";

fn ink_of(of: Colour) -> Rgba { c([0xd0533f, 0x57b04d, 0x4f7ed6][of as usize]) }
fn dot(ink: Rgba, size: f32) -> Div { div().flex_none().size(px(size)).rounded_full().bg(ink) }
/// The gem at the level and quality these prices are for.
fn gem(name: &str, state: &'static str) -> Named { Named::new(name.to_owned()).kind(Some("SkillGem")).variant(Some(state)) }
fn row(id: impl Into<ElementId>) -> Stateful<Div> { div().placed(id).flex().flex_none().items_center().gap(px(8.)).min_h(row_height()).px(PAD).border_b_1().border_color(ROW_FADE).body(MD).hover(|s| s.bg(ACCENT_SOFT)) }
fn heads() -> Div { div().flex().flex_none().items_center().gap(px(8.)).min_h(tall(24.)).px(PAD).border_b_1().border_color(LINE_SOFT).label(MD).text_color(GOLD) }
/// A cell at the right of a row.
fn cell(width: f32) -> Div { div().flex().flex_none().items_center().justify_end().gap(px(3.)).w(wide(width)).num(MD) }
fn price(rates: &Rates, chaos: f64) -> Div { window_price(&rates.format(chaos, Show::Auto, false), MD.into(), false) }
fn price_or_none(id: impl Into<ElementId>, rates: &Rates, chaos: Option<f64>) -> AnyElement {
    match chaos { Some(v) => price(rates, v).into_any_element(), None => div().placed(id).text_color(FAINT).child("—").tooltip(tip("No poe.ninja price yet")).into_any_element() }
}
/// After a price few people trade at.
fn thin(id: impl Into<ElementId>) -> Stateful<Div> { div().placed(id).flex_none().ml(px(-1.)).num(SM).bold().text_color(WARN).cursor(woke_ui::cursors::HELP).child("!").tooltip(tip(THIN)) }

pub struct LabGemsWindow { feature: Handle<LabGems>, focus: FocusHandle, popups: Entity<Popups>, scroll: ScrollHandle, /** The base with its versions unfolded. */ open: Option<SharedString> }
impl EventEmitter<Say> for LabGemsWindow {}
impl Focusable for LabGemsWindow { fn focus_handle(&self, _: &App) -> FocusHandle { self.focus.clone() } }
impl Body for LabGemsWindow {
    const KIND: &'static str = KIND;
    fn spec(_: bool) -> Spec { Spec { title: "Lab gems", picture: Some(ART), width: 480., tall: Tall::Fits(0.75), least: (380., 220.) } }
    fn first(_: bool) -> Value { json!({ "wmTitle": "Lab gems", "wmFlags": ["invisible-on-blur"], "view": "color", "gemState": "20/20", "specificMode": "random", "topN": 5, "minProfit": 0 }) }
    fn head(&mut self, _: &mut Window, _: &mut Context<Self>) -> Head {
        let s = self.state();
        Head { hotkey: s.hotkey.clone(), updated: s.updated.filter(|_| s.sums.is_some()).map(|t| (t, Age { fresh: 40, old: 180 })), ..Head::default() }
    }
}
impl LabGemsWindow {
    pub fn new(at: At, feature: Handle<LabGems>, _: &mut Window, cx: &mut Context<Self>) -> LabGemsWindow {
        woke_window::follow(&feature, cx);
        LabGemsWindow { feature, focus: cx.focus_handle(), popups: at.popups, scroll: ScrollHandle::new(), open: None }
    }
    fn state(&self) -> Arc<Shown> { self.feature.state().unwrap_or_default() }
    fn click(&self, what: impl Fn() -> Do + 'static) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static { let h = self.feature.clone(); move |_, _, cx| { cx.stop_propagation(); h.act(what()) } }
    fn sets<T: 'static>(&self, what: impl Fn(T) -> Do + 'static) -> On<T> { let h = self.feature.clone(); on(move |v, _: &mut Window, _: &mut App| h.act(what(v))) }

    fn tabs(&self, s: &Shown, w: &mut Window, cx: &mut App) -> Div {
        let switch = |id: &'static str, sign: char, lit: bool, title: &'static str| icon_button(id, sign, title).border_1().map(|d| if lit { d.border_color(FRAME_HI).text_color(GOLD_HI).bg(ACCENT_SOFT) } else { d.border_color(super::bits::NONE) });
        let (skip, runner) = (!s.set.skip_thin, !s.set.runner);
        div().relative().flex().flex_none().flex_col().px(px(8.)).pt(px(8.)).bg(ca(0, 0.18))
            .child(tabs("lab-gems-tabs", &s.set.one_gem, vec![tab(false, "Colour roll"), tab(true, "Specific gem")], woke_ui::look::art(false), self.sets(Do::OneGem), w, cx))
            .child(div().absolute().right(px(8.)).bottom(px(4.)).flex().gap(px(2.))
                .child(switch("skip-thin", '\u{f06a}', s.set.skip_thin, SKIP).on_click(self.click(move || Do::SkipThin(skip))))
                .child(switch("runner", '\u{f70c}', s.set.runner, "Runner: count the lab entry, the gem you insert and your run time").on_click(self.click(move || Do::Runner(runner)))))
    }
    fn tools(&self, s: &Shown, w: &mut Window, cx: &mut App) -> Div {
        let label = |t: &'static str| div().flex_none().body(SM).text_color(FAINT).whitespace_nowrap().child(t);
        let about = format!("EV: the best of 3 offered gems. Unpriced{} gems count as 0. poe.ninja prices, uncorrupted only.", if s.set.skip_thin { " and thin" } else { "" });
        let states = STATES.map(|x| (x, state_text(x).into())).to_vec();
        div().flex().flex_none().flex_wrap().items_center().gap(px(6.)).p(px(8.)).child(label("Bring"))
            .child(choose("gem-state", &s.set.state, states, &self.popups, self.sets(Do::State)).tooltip(tip("The gem's level / quality you bring")))
            .when(s.set.one_gem, |d| d
                .child(choose("gem-mode", &s.set.mode, vec![(Mode::Choose, "I pick the version".into()), (Mode::Random, "Random version".into())], &self.popups, self.sets(Do::Mode)).tooltip(tip("The font only sometimes offers the choice of version; otherwise it's a random gem of that colour")))
                .child(grow()).child(label("Min profit"))
                .child(div().placed("min-profit").flex().flex_none().items_center().gap(px(3.)).child(number_box("min-profit-box", woke_ui::steps::Steps::from(0.).at(s.set.min_profit), 56., self.sets(Do::MinProfit), w, cx)).child(picture("chaos.png", 16.)).tooltip(tip("Minimum profit, in chaos"))))
            .when(!s.set.one_gem, |d| d.child(grow()))
            .child(info("about-ev", &about))
    }
    fn runner(&self, s: &Shown, sums: &Sums) -> Option<Stateful<Div>> {
        let ran = sums.ran?;
        let part = || div().flex().flex_none().items_center().gap(px(3.)).body(XS).text_color(DIM).whitespace_nowrap();
        let minutes = woke_net::js::num(s.set.minutes);
        Some(div().placed("runner-line").flex().flex_none().flex_wrap().items_center().gap(px(10.)).px(PAD).py(px(6.)).border_b_1().border_color(LINE)
            .child(icon('\u{f70c}', MD).text_color(FAINT))
            .child(part().child(format!("{} ·", if s.set.eternal { "Eternal" } else { "Merciless" })).child(price(&s.rates, s.set.gem_cost)).child(format!("gem · {minutes} min")))
            .child(part().child("Entry").child(price(&s.rates, ran.entry)))
            .when(!s.set.one_gem, |d| d.child(grow()).child(part().placed("run-profit").num(MD).text_color(FG).child(gain(&s.rates, ran.profit)).child("/ run").children(ran.an_hour.map(|n| part().num(MD).text_color(FG).child("·").child(price(&s.rates, n)).child("/h")))
                .tooltip(tip("Best colour EV for each font craft in this lab, minus entry and gems, per run and per hour"))))
            )
    }

    fn colours(&self, s: &Shown, sums: &Sums) -> Vec<AnyElement> {
        let head = heads().placed("states").child("Bring").child(grow()).children(Colour::ALL.map(|c| cell(COLUMN).child(dot(ink_of(c), 8.)))).tooltip(tip("Colour-roll EV for each level / quality you could bring"));
        let states = sums.states.iter().map(|x| {
            let (state, here) = (x.state, x.state == s.set.state);
            row(SharedString::from(format!("state-{state}"))).relative().cursor_pointer().reach_row().on_click(self.click(move || Do::State(state)))
                .when(here, |d| d.bg(ACCENT_SOFT).text_color(GOLD_HI).child(div().absolute().left_0().top_0().bottom_0().w(px(2.)).bg(ACCENT)).tooltip(tip("The gem you bring")))
                .child(div().flex_1().num(MD).child(state_text(state)))
                .children(Colour::ALL.map(|c| {
                    let ev = price(&s.rates, x.ev[c as usize]);
                    cell(COLUMN).child(if sums.best[c as usize] == Some(state) { boxed(SharedString::from(format!("best-{}", c.name()))).child(ev).tooltip(tip("Best level / quality to bring for this colour")).into_any_element() } else { div().text_color(DIM).child(ev).into_any_element() })
                })).into_any_element()
        });
        let most = sums.best_roll();
        let rolls = sums.rolls.iter().map(|r| {
            let name = r.colour.name();
            let share = if s.set.skip_thin { format!("{} thin left out", sums.prices.thin_in(r.colour)) } else { format!("{:.1}% each", r.each * 100.) };
            div().flex().flex_none().flex_col().pb(px(4.))
                .child(div().placed(SharedString::from(format!("pool-{name}"))).flex().flex_none().items_center().gap(px(6.)).min_h(row_height()).mt(px(4.)).px(PAD).border_b_1().border_color(LINE)
                    .child(dot(ink_of(r.colour), 8.)).child(div().label(MD).text_color(GOLD).child(name)).child(chip(false).child(format!("{} / {} priced", r.listed, r.pool))).child(chip(false).child(share)).child(grow())
                    .child(div().placed(SharedString::from(format!("ev-{name}"))).flex().flex_none().items_center().gap(px(3.)).num(MD).when(r.ev > 0. && r.ev == most, |d| d.text_color(UP)).child("EV").child(price(&s.rates, r.ev)).tooltip(tip("Expected value of the best of the 3 offered gems"))))
                .children(r.top.iter().map(|g| self.gem_row(s, sums, &g.name, g.chaos, 30., None))).into_any_element()
        });
        std::iter::once(head.into_any_element()).chain(states).chain(rolls).collect()
    }
    /// A transfigured gem and its price.
    fn gem_row(&self, s: &Shown, sums: &Sums, name: &str, chaos: Option<f64>, left: f32, best: Option<AnyElement>) -> AnyElement {
        let of = gem(name, s.set.state);
        let text = name.to_owned();
        names(row(SharedString::from(format!("gem-{name}"))).pl(px(left)), of.clone(), &self.popups, Vec::new)
            .child(art(&of, 20., '\u{f3a5}')).child(div().flex().flex_1().items_center().gap(px(6.)).min_w_0().child(div().relative().min_w_0().truncate().text_color(GEM).children(word(|| text.clone())).child(text.clone())).children(best))
            .child(cell(COLUMN).child(price_or_none(SharedString::from(format!("none-{name}")), &s.rates, chaos)).children((chaos.is_some() && sums.prices.thin(name)).then(|| thin(SharedString::from(format!("thin-{name}")))))).into_any_element()
    }

    fn bases(&self, s: &Shown, sums: &Sums, cx: &mut Context<Self>) -> Vec<AnyElement> {
        if sums.picks.is_empty() { return vec![empty_with(Some(item_picture(ART, 40.)), "No gems match these filters.", vec![]).into_any_element()] }
        let head = heads().child(div().w(px(39.)).flex_none()).child("Base gem").child(grow()).children([("Base", 70.), ("Value", 70.), ("Profit", 80.)].map(|(t, w)| cell(w).label(MD).child(t)));
        std::iter::once(head.into_any_element()).chain(sums.picks.iter().flat_map(|p| {
            let open = self.open.as_deref() == Some(&*p.pick.base);
            std::iter::once(self.base(s, p, open, cx)).chain(open.then(|| self.versions(s, sums, p)))
        })).collect()
    }
    fn base(&self, s: &Shown, r: &Row, open: bool, cx: &mut Context<Self>) -> AnyElement {
        let name: SharedString = r.pick.base.to_string().into();
        let of = gem(&name, s.set.state);
        let id = |what: &str| SharedString::from(format!("{what}-{name}"));
        let (toggled, base, told) = (name.clone(), r.pick.base_chaos, if s.set.runner { "Profit after the base gem and the lab entry" } else { "Profit after buying the base gem" });
        names(row(id("base")), of.clone(), &self.popups, Vec::new).cursor_pointer().reach_row()
            .on_click(cx.listener(move |this, _, _, cx| { cx.stop_propagation(); this.open = (this.open.as_ref() != Some(&toggled)).then(|| toggled.clone()); cx.notify() }))
            .folds(open).child(caret(open)).child(dot(ink_of(r.pick.colour), 10.))
            .child(div().flex().flex_1().items_center().gap(px(6.)).min_w_0().child(art(&of, 20., '\u{f3a5}')).child(div().relative().min_w_0().truncate().children(word(|| name.clone())).child(name.clone())))
            .child(cell(70.).text_color(DIM).child(div().placed(id("paid")).when(base.is_some(), |d| d.tooltip(tip("Base gem price"))).child(price_or_none(id("no-price"), &s.rates, base))))
            .child(cell(70.).child(price(&s.rates, r.value)))
            .child(cell(80.).child(div().placed(id("profit")).flex().items_center().gap(px(3.)).text_color(sign_ink(r.profit)).child(icon(if r.profit >= 0. { '\u{f0d8}' } else { '\u{f0d7}' }, XS)).child(price(&s.rates, r.profit.abs())).tooltip(tip(told)))).into_any_element()
    }
    fn versions(&self, s: &Shown, sums: &Sums, r: &Row) -> AnyElement {
        div().placed("versions").flex().flex_none().flex_col().ml(px(17.)).border_l_1().border_color(FRAME)
            .children(r.pick.versions.iter().map(|v| {
                let best = (r.best.as_ref() == Some(&v.name)).then(|| tag(GOLD).placed("best-version").child("best").tooltip(tip("This version makes the Value")).into_any_element());
                self.gem_row(s, sums, &v.name, v.chaos, 20., best)
            })).into_any_element()
    }
}
fn sign_ink(v: f64) -> Rgba { if v >= 0. { UP } else { DOWN } }
fn gain(rates: &Rates, v: f64) -> Div { div().flex().items_center().text_color(sign_ink(v)).child(if v >= 0. { "+" } else { "−" }).child(price(rates, v.abs())) }
/// The gold box of a colour's best.
fn boxed(id: impl Into<ElementId>) -> Stateful<Div> { div().placed(id).flex().px(px(4.)).rounded(px(2.)).border_1().border_color(FRAME_HI).bg(ACCENT_SOFT).text_color(GOLD_HI) }

impl Render for LabGemsWindow {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let s = self.state();
        let root = div().flex().flex_col().flex_auto().min_h_0().body(MD).child(self.tabs(&s, w, cx)).child(self.tools(&s, w, cx));
        let Some(sums) = s.sums.clone() else { 
            let waits = vec![div().flex_none().px(PAD).pb(px(6.)).num(SM).text_color(DIM).child("Waiting for poe.ninja prices.").into_any_element(), skeleton("lab-gems-load", 8).into_any_element()];
            return root.children(pages("lab-gems-tabs", waits, w, cx))
        };
        let rows = if s.set.one_gem { self.bases(&s, &sums, cx) } else { self.colours(&s, &sums) };
        let gems = div().relative().flex().flex_col().flex_auto().min_h_0()
            .child(div().placed("gems").flex().flex_col().flex_auto().min_h_0().overflow_y_scroll().track_scroll(&self.scroll).children(rows));
        root.children(self.runner(&s, &sums).map(|r| page("lab-gems-tabs", r, w, cx))).child(page("lab-gems-tabs", gems, w, cx))
    }
}

const ICON: Id = "lab-gems";
/// In the lab: the dearest gem of each colour, inside the Labyrinth's card.
pub struct LabGemsIcon(Handle<LabGems>);
impl LabGemsIcon { pub fn new(of: Handle<LabGems>) -> LabGemsIcon { LabGemsIcon(of) } }
impl Tool for LabGemsIcon {
    fn id(&self) -> Id { ICON }
    fn look(&self, w: &World) -> Look {
        let show = !w.poe2() && w.zone.kind == Some(Kind::Lab) && self.0.state().is_some();
        Look { into: Some("lab".into()), wm_id: Some(w.window(KIND)), ..Look::of(w.facts, ICON, "Lab gems, best per colour", show) }
    }
    fn card(&self, _: &World, ink: &Ink) -> AnyElement {
        let Some(s) = self.0.state() else { return div().into_any_element() };
        let rows = Colour::ALL.map(|c| {
            let line = ink.row(8.).child(dot(ink_of(c), 10. * ink.z));
            let words = |t: &'static str| div().flex_1().child(t);
            let Some(sums) = &s.sums else { return line.child(words("no prices yet")) };
            let r = &sums.rolls[c as usize];
            let money = |v: f64, size: Pixels| div().num(size).child(window_price(&s.rates.format(v, Show::Auto, false), size.into(), false));
            let line = match r.top.first() {
                Some(g) => line.child(tipped(div().placed(SharedString::from(format!("lab-top-{}", c.name()))), gem(&g.name, s.set.state)).flex_1().min_w_0().truncate().child(g.name.to_string())).child(money(g.chaos.unwrap_or(0.), ink.px(13.))),
                None => line.child(words(if sums.prices.thin_in(c) > 0 { "only thin prices" } else { "no prices yet" })),
            };
            line.child(ink.row(3.).placed(SharedString::from(format!("lab-ev-{}", c.name()))).flex_none().num(ink.px(11.)).text_color(FAINT).child("EV").child(money(r.ev, ink.px(11.))).tooltip(tip("Expected value of a roll of this colour")))
        });
        ink.col(0.).px(ink.px(12.)).pt(ink.px(2.)).pb(ink.px(6.)).text_size(ink.px(13.)).children(rows).into_any_element()
    }
}
