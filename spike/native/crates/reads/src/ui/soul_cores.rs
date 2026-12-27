//! Soul cores' window: every skill gem a core can imbue, best paying first, and under
//! the one picked what it can roll.
use woke_ui::parts::moves::Folds as _;
use super::{NO_PRICE, PAD, price, word};
use crate::soul_cores::{Do, Found, KIND, SoulCores, State};
use gpui::{AnyElement, Context, Entity, EventEmitter, FocusHandle, Focusable, IntoElement, KeyDownEvent, Pixels, Render, Rgba, SharedString, Subscription, Window, div, prelude::*, px};
use serde_json::{Value, json};
use std::sync::Arc;
use woke_feature::Handle;
use woke_net::prices::gems::{chance, percent, signed};
use woke_net::prices::imbue::{CORES, Core, MIN_LISTINGS, Ranked, Roll};
use woke_ui::look::{tall, wide};
use woke_ui::parts::bits::{info, measured, text_width};
use woke_ui::parts::item::{Named, art, names};
use woke_ui::parts::look::*;
use woke_ui::parts::on;
use woke_ui::parts::popup::Popups;
use woke_ui::parts::price::window_price;
use woke_ui::parts::reach::ByKey as _;
use woke_ui::parts::search::search;
use woke_ui::parts::states::{chip, chip_button, empty_with, sign, skeleton};
use woke_ui::parts::table::{Col, Rows, Sort, Table, one_line};
use woke_ui::places::Placed as _;
use woke_ui::text_input::{Field, FieldEvent};
use woke_ui::widgets::tip;
use woke_window::{Age, At, Body, Head, Say, Spec, Tall, follow};

/// So many good rolls before the fold.
const ROLLS: usize = 6;
const GEMS: char = '\u{f3a5}';
/// Left of an opened gem's rolls.
const IN: f32 = 32.;
fn about() -> String {
    format!("Skill gems ranked by what imbuing a clean level 20/20 copy with a Soul Core pays on average.\n- Which supports each core can roll comes from the game's own files, the 12 bad ones included.\n- Odds are a community estimate: every outcome equally likely. GGG hasn't published them.\n- Prices are poe.ninja's. Imbued gems with under {MIN_LISTINGS} listings count as 0.\n- Profit %: how often the result sells for more than the core and the clean gem.")
}

/// What stands in the table.
enum Line { Gem(Ranked), /** With its chance. */ Roll(Roll, f64), More(usize), Bad { all: Vec<Roll>, chance: f64 } }

pub struct SoulCoresWindow {
    of: Handle<SoulCores>,
    focus: FocusHandle,
    popups: Entity<Popups>,
    typed: Entity<Field>,
    _typed: Subscription,
    in_sight: bool,
    /// The gem whose rolls show, and whether all of them do.
    open: Option<String>,
    all_rolls: bool,
    /// As last drawn: another one shuts what is open.
    core: Core,
    table: Table,
}
impl EventEmitter<Say> for SoulCoresWindow {}
impl Focusable for SoulCoresWindow { fn focus_handle(&self, _: &gpui::App) -> FocusHandle { self.focus.clone() } }
impl SoulCoresWindow {
    pub fn new(of: Handle<SoulCores>, at: At, w: &mut Window, cx: &mut Context<Self>) -> Self {
        follow(&of, cx);
        let typed = cx.new(|cx| Field::new("Skill gem", w, cx));
        let _typed = cx.subscribe(&typed, |this, _, e, cx| if matches!(e, FieldEvent::Changed) { this.table.top(); cx.notify() });
        SoulCoresWindow { of, focus: cx.focus_handle(), popups: at.popups, typed, _typed, in_sight: false, open: None, all_rolls: false, core: 0, table: Table::new() }
    }
    fn toggle(&mut self, skill: &str, cx: &mut Context<Self>) {
        self.open = Some(skill.to_string()).filter(|s| self.open.as_ref() != Some(s));
        self.all_rolls = false;
        cx.notify();
    }
    fn tools(&self, s: &State, w: &Window, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let cores = CORES.iter().enumerate().map(|(i, (name, _))| {
            let (lit, of, named) = (i == s.core, self.of.clone(), Named::new(format!("Soul Core of {name}")));
            names(div().placed(SharedString::from(format!("core-{name}"))), named.clone(), &self.popups, Vec::new).flex().flex_none().items_center().gap(px(4.)).px(px(7.)).h(tall(22.)).label(SM).cursor_pointer().reach()
                .when(i > 0, |d| d.border_l_1().border_color(LINE)).map(|d| if lit { d.bg(ACCENT_SOFT).text_color(GOLD_HI) } else { d.text_color(DIM).hover(|s| s.text_color(FG)) })
                .child(art(&named, 16., GEMS)).child(*name).child(price(("core-price", i), &s.rates, s.costs[i], SM, "No poe.ninja price for this core").text_color(DIM))
                .on_click(move |_, _, _| if !lit { of.act(Do::Core(i)) })
        });
        let (pays, of) = (s.pays_only, self.of.clone());
        div().flex().flex_none().items_center().gap(px(6.)).px(PAD).py(px(6.)).border_b_1().border_color(LINE)
            .child(div().flex().flex_none().border_1().border_color(LINE).rounded(px(2.)).bg(WELL).children(cores))
            .child(div().flex_1().min_w(px(80.)).max_w(px(160.)).child(search(&self.typed, 0., w, cx)))
            .child(chip_button("pays-only", pays).min_h(woke_ui::look::row_height()).child(icon('\u{f51e}', XS)).child("Pays only").tooltip(tip("Only skills whose average result sells for more than the core and the clean gem")).on_click(move |_, _, _| of.act(Do::PaysOnly(!pays))))
            .child(div().flex_1()).child(info("about", &about()))
    }
    fn lines(&self, s: &State, list: Vec<Ranked>) -> Vec<Line> {
        let mut out = vec![];
        for r in list {
            let opened = self.open.as_ref() == Some(&r.skill);
            let (skill, one, bad_chance) = (r.skill.clone(), r.result.chance(), r.result.bad_chance());
            out.push(Line::Gem(r));
            let Found::Ranked { known, .. } = &s.found else { continue };
            if !opened { continue }
            let (bad, good): (Vec<Roll>, Vec<Roll>) = known.rolls(s.core, &skill).into_iter().partition(|r| r.bad);
            let more = good.len().saturating_sub(ROLLS);
            out.extend(good.into_iter().take(if self.all_rolls { usize::MAX } else { ROLLS }).map(|r| Line::Roll(r, one)));
            if more > 0 { out.push(Line::More(more)) }
            if !bad.is_empty() { out.push(Line::Bad { all: bad, chance: bad_chance }) }
        }
        out
    }
    fn rows(&mut self, s: &Arc<State>, list: Vec<Ranked>, w: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let cols = [
            Col::new("gem", "Skill gem").plain(),
            Col::new("clean", "Clean").wide(58.).right().plain().title("A clean level 20/20 copy on poe.ninja: what you give up by imbuing it"),
            Col::new("bad", "Bad roll").wide(52.).right().plain().title("Chance of one of the bad supports"),
            Col::new("chance", "Profit %").wide(60.).right().plain().title("Profit chance: how often the result sells for more than the core and the clean gem"),
            Col::new("average", "Average").wide(62.).right().plain().title("Average price of the imbued gem"),
            Col::new("vs", "vs cost").wide(66.).right().plain().title("Average minus the core and the clean gem"),
        ];
        let (width, mark) = measured("soul-width", 780., w, cx);
        let lines = Arc::new(self.lines(s, list));
        let high: Vec<Pixels> = lines.iter().map(|l| match l { Line::Gem(_) => one_line(), Line::Roll(..) => tall(20.), Line::More(_) => tall(22.), Line::Bad { all, .. } => tall(22.) * bad_lines(all, width - IN - 24., w) as f32 + px(8.) }).collect();
        let gems: Vec<bool> = lines.iter().map(|l| matches!(l, Line::Gem(_))).collect();
        let (me, open, all, popups, state, made) = (cx.entity().downgrade(), self.open.clone(), self.all_rolls, self.popups.clone(), s.clone(), lines.clone());
        let fold = me.clone();
        let rows = Rows::new(lines.len(), move |line, _, _| match &made[line.i] {
            Line::Gem(r) => {
                let lit = open.as_ref() == Some(&r.skill);
                let right = |d: gpui::Div| d.w_full().flex().justify_end().num(MD);
                line.cells([
                    div().flex().items_center().min_w_0().gap(px(6.)).child(fold_mark(lit))
                        .child(names(div().placed(SharedString::from(format!("gem-{}", r.skill))), Named::new(r.skill.clone()), &popups, Vec::new).body(MD).min_w_0().truncate().text_color(gem_ink(r.colour)).child(r.skill.clone())).into_any_element(),
                    match r.clean { Some(c) => right(div()).child(price("clean", &state.rates, Some(c), MD, NO_PRICE)), None => right(div()).text_color(FAINT).child("none") }.into_any_element(),
                    right(div()).text_color(DIM).child(percent(r.result.bad_chance())).into_any_element(),
                    right(div()).children(r.result.profit_chance.map(percent)).into_any_element(),
                    right(div()).child(price("average", &state.rates, Some(r.result.average), MD, NO_PRICE)).into_any_element(),
                    match r.result.profit { Some(p) => right(div()).text_color(if p > 0. { UP } else if p < 0. { DOWN } else { FG }).child(window_price(&signed(p, |v| state.rates.price(v)), MD.into(), false)), None => right(div()).child(price("vs", &state.rates, None, MD, NO_PRICE)) }.into_any_element(),
                ]).when(lit, |d| d.bg(Rgba { a: 0.08, ..ACCENT })).into_any_element()
            }
            Line::Roll(r, one) => {
                let cell = |w: f32| div().flex().flex_none().justify_end().w(wide(w));
                div().flex().size_full().items_center().gap(px(6.)).pl(px(IN)).pr(PAD).body(SM)
                    .child(div().flex().flex_1().min_w_0().child(support(r, &popups).body(SM).truncate().text_color(gem_ink(r.colour)).child(r.support.clone())))
                    .child(cell(52.).digits().text_color(DIM).child(chance(*one)))
                    .child(cell(66.).child(match r.chaos {
                        Some(c) => price(SharedString::from(format!("roll-{}", r.support)), &state.rates, Some(c), SM, NO_PRICE),
                        None => word(SharedString::from(format!("thin-{}", r.support)), "\u{b7}", format!("Under {MIN_LISTINGS} poe.ninja listings: counted as 0")).text_color(FAINT),
                    })).into_any_element()
            }
            Line::More(n) => {
                let me = fold.clone();
                div().flex().size_full().items_center().pl(px(IN)).child(div().placed("more-rolls").folds(all).flex().items_center().gap(px(6.)).body(SM).text_color(DIM).cursor_pointer().reach().hover(|s| s.text_color(FG))
                    .child(fold_mark(all)).child(format!("+{n} more"))
                    .on_click(move |_, _, cx| { let _ = me.update(cx, |this, cx| { this.all_rolls = !this.all_rolls; cx.notify() }); })).into_any_element()
            }
            Line::Bad { all, chance } => div().flex().flex_wrap().size_full().content_start().items_center().gap(px(4.)).pl(px(IN)).pr(PAD).pt(px(2.)).pb(px(6.)).border_b_1().border_color(LINE_SOFT).body(SM)
                .child(word("bad-rolls", format!("{} bad", all.len()), format!("{} chance of one of these", percent(*chance))).text_color(DIM))
                .children(all.iter().map(|r| support(r, &popups).flex().flex_none().items_center().h(tall(18.)).px(px(5.)).border_1().rounded(px(2.)).border_color(Rgba { a: 0.45, ..DOWN }).bg(Rgba { a: 0.08, ..DOWN }).text_color(c(0xdf9f8e)).child(r.support.clone()))).into_any_element(),
        }).tall(move |i| high[i]).skip(move |i| !gems[i]).open(on(move |i: usize, _, cx| if let Line::Gem(r) = &lines[i] { let skill = r.skill.clone(); let _ = me.update(cx, |this, cx| this.toggle(&skill, cx)); }));
        div().relative().flex().flex_col().flex_1().min_h_0().child(mark).child(self.table.heads(&cols, Sort { by: "", down: true }, on(|_, _, _| ()))).child(self.table.rows("soul-gems", &cols, rows, w, cx)).into_any_element()
    }
}
fn support(r: &Roll, popups: &Entity<Popups>) -> gpui::Stateful<gpui::Div> { names(div().placed(SharedString::from(format!("support-{}", r.support))), Named::new(format!("{} Support", r.support)), popups, Vec::new) }
/// WFoldCaret.
fn fold_mark(open: bool) -> gpui::Div { div().flex().flex_none().justify_center().w(px(10.)).text_color(DIM).child(icon(if open { '\u{f078}' } else { '\u{f054}' }, px(9.))) }
/// How many lines the bad supports take, as they're drawn: their count, then a chip each.
fn bad_lines(all: &[Roll], room: f32, w: &Window) -> usize {
    let (mut lines, mut x) = (1, 0.);
    for wide in std::iter::once(40.).chain(all.iter().map(|r| text_width(&r.support, BODY, SM.into(), w) + 13.)) {
        if x > 0. && x + wide > room { lines += 1; x = 0. }
        x += wide + 4.;
    }
    lines
}

impl Body for SoulCoresWindow {
    const KIND: &'static str = KIND;
    fn spec(_: bool) -> Spec { Spec { title: "Soul cores", picture: None, width: 800., tall: Tall::Share(0.7), least: (640., 240.) } }
    fn first(_: bool) -> Value { json!({ "wmFlags": ["invisible-on-blur"], "wmTitle": "Soul cores", "anchor": { "pos": "tl", "x": 10, "y": 12 }, "core": "instability", "paysOnly": false }) }
    fn head(&mut self, _: &mut Window, _: &mut Context<Self>) -> Head {
        let Some(s) = self.of.state() else { return Head::default() };
        Head { title: s.title.clone().map(Into::into), updated: s.prices_at.map(|at| (at as i64, Age { fresh: 70, old: 180 })), hotkey: s.hotkey.clone(), ..Head::default() }
    }
    fn shown(&mut self, on: bool, _: &mut Context<Self>) { self.in_sight = on; self.of.act(Do::Open(on)) }
    fn back_out(&mut self, _: &mut Window, cx: &mut Context<Self>) -> bool { cx.notify(); self.open.take().is_some() }
    fn key(&mut self, e: &KeyDownEvent, w: &mut Window, cx: &mut Context<Self>) -> bool { self.table.key(e, w, cx) }
    fn search_box(&self) -> Option<Entity<Field>> { Some(self.typed.clone()) }
}
impl Render for SoulCoresWindow {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let body = div().flex().flex_col().flex_1().min_h_0();
        let Some(s) = self.of.state() else { return body };
        // Made anew after a fault, it doesn't know of this window.
        if self.in_sight && !s.looked_at { self.of.act(Do::Open(true)) }
        if std::mem::replace(&mut self.core, s.core) != s.core { self.open = None; self.table.top() }
        let typed = self.typed.read(cx).text().trim().to_lowercase();
        let pays = |r: &Ranked| r.result.profit.is_some_and(|p| p > 0.);
        let mut foot = None;
        let none = |text: String| empty_with(Some(sign(GEMS)), text, vec![]).into_any_element();
        let inside = match &s.found {
            Found::Waiting => skeleton("soul-waits", 8).into_any_element(),
            Found::Failed(why) => div().flex_none().px(PAD).py(px(6.)).body(MD).text_color(DOWN).child(why.clone()).into_any_element(),
            Found::None => none(format!("No imbued gem prices from poe.ninja for {}.", s.league)),
            Found::Ranked { list, .. } => {
                let shown: Vec<Ranked> = list.iter().filter(|r| (typed.is_empty() || r.skill.to_lowercase().contains(&typed)) && (!s.pays_only || pays(r))).cloned().collect();
                foot = Some(div().flex().flex_none().items_center().gap(px(8.)).px(PAD).py(px(4.)).border_t_1().border_color(LINE).body(XS).text_color(DIM)
                    .child(chip(false).placed("count").child(format!("{} / {}", shown.len(), list.len())).tooltip(tip("Skill gems shown / found")))
                    .child(div().placed("pays").flex().gap(px(4.)).child(div().num(XS).text_color(UP).child(list.iter().filter(|r| pays(r)).count().to_string())).child("pay")
                        .tooltip(tip(format!("Skill gems whose average result pays more than the {} core and the clean gem", CORES[s.core].0)))));
                if shown.is_empty() { none("No skill gem matches.".into()) } else { self.rows(&s, shown, w, cx) }
            }
        };
        body.child(self.tools(&s, w, cx)).child(div().flex().flex_col().flex_1().min_h_0().child(inside)).children(foot)
    }
}
