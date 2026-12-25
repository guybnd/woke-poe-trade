//! The Gear page's drops preview (WeightsTab.vue): test drops, best first,
//! ajar on the right edge, open over the cards; and why each one shows.
use woke_ui::places::Placed as _;
use super::gear::change;
use super::gear_rares::Rares;
use crate::gear;
use crate::look::*;
use crate::parts::bits::{NONE, icon_button};
use crate::parts::label::label;
use crate::parts::on;
use crate::parts::points_ruler::GEAR_CSS;
use crate::parts::rank_pick::{drop_points, rank_pick};
use crate::parts::score_row::NEG;
use gpui::{AnyElement, App, Context, Entity, SharedString, div, prelude::*, px};
use std::sync::Arc;
use woke_loot::doc::Action;
use woke_loot::matcher::{Facts, Matcher};
use woke_loot::names::rule_label;
use woke_loot::style::{self, Colour, Patch};
use woke_loot::weight_settings::{Mult, TYPE, Wk, Wk::*, pts};
use woke_loot::weights::score::{Item, fit_points, is_mark, look_of, points_text};
use woke_loot::weights::{BaseRow, STEP_NAMES};
use woke_panel::item_tip::words_tip;
use woke_ui::widgets::tip;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Side { Weights, Now }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Source { Set, Random, Pasted }
pub(super) struct Drop { pub row: BaseRow, pub it: Item, pub facts: Facts, pub pts: f64, pub step: u8, pub terms: Vec<(Wk, bool)>, pub live: Mult }
/// What the built filter does with each drop: its look without the weights'
/// rules, and the rule that decides where that isn't the weights'.
pub(super) struct Decided { looks: Vec<Option<(Patch, bool)>>, by: Vec<String> }

/// The game's text colour for a rarity.
pub(super) fn text_of(rarity: Wk) -> Colour { Colour::new(match rarity { Wm => [136., 136., 255.], Wn => [200., 200., 200.], _ => [255., 255., 119.] }, 255.) }
pub(super) fn patch_of(actions: &[Action], rarity: Wk) -> Patch {
    let mut p = style::read(actions);
    p.text.get_or_insert_with(|| text_of(rarity));
    p
}
/// The tooltip of a base with these marks.
pub(super) fn drop_tip(poe2: bool, name: &str, it: &Item) -> impl Fn(&mut gpui::Window, &mut App) -> gpui::AnyView + 'static {
    let (top, marks) = gear::drop_lines(it);
    let ink = |l: Vec<String>, c: gpui::Rgba| l.into_iter().map(|t| (t, c)).collect::<Vec<_>>();
    words_tip(poe2, match it.rarity { Wm => "magic", Wn => "normal", _ => "rare" }, name.to_string(), vec![ink(top, DIM), ink(marks, MAGIC)])
}

impl Rares {
    /// Asks the built filter about the drops, off the window's thread.
    pub(super) fn decide(&mut self, cx: &mut Context<Self>) {
        if self.decided.is_some() { return }
        let f = self.p.filter.read(cx);
        let (Some(b), stamp) = (f.built.clone(), f.stamp()) else { return };
        let facts: Vec<(Facts, Wk)> = self.drops.iter().map(|d| (d.facts.clone(), d.it.rarity)).collect();
        let game = f.game;
        let job = cx.background_spawn(async move {
            let (own, all) = (Matcher::without(game, &b.doc, TYPE), Matcher::new(game, &b.doc));
            Decided {
                looks: facts.iter().map(|(x, r)| { let m = own.find(x); m.rule.map(|_| (patch_of(&m.actions().into_iter().cloned().collect::<Vec<_>>(), *r), m.hidden())) }).collect(),
                by: facts.iter().map(|(x, _)| all.find(x).rule.filter(|r| r.kind != TYPE).map(|r| format!("decided by {}", rule_label(game, &r.kind, &r.tier))).unwrap_or_default()).collect(),
            }
        });
        let n = self.drops.len();
        cx.spawn(async move |this, cx| {
            let done = job.await;
            let _ = this.update(cx, |this, cx| if this.p.filter.read(cx).stamp() == stamp && this.drops.len() == n { this.decided = Some(done); cx.notify() });
        }).detach();
    }
    /// A drop's look on the side picked, and whether it hides.
    fn drop_look(&self, i: usize, cx: &App) -> (Patch, bool) {
        let (d, f) = (&self.drops[i], self.p.filter.read(cx));
        if self.side == Side::Now { return self.decided.as_ref().and_then(|x| x.looks.get(i)?.clone()).unwrap_or_else(|| (patch_of(&[], d.it.rarity), false)) }
        let look = f.ctx().map(|c| look_of(&c, &d.it, &f.cfg.presets.weights.look, d.step)).unwrap_or_default();
        (patch_of(&look, d.it.rarity), d.step == 0)
    }
    fn words(&self, i: usize) -> SharedString { let d = &self.drops[i]; if d.it.tier > 1 { format!("{} (Tier {})", d.row.name, d.it.tier) } else { d.row.name.to_string() }.into() }
    fn shown(&self, cx: &App) -> usize { (0..self.drops.len()).filter(|i| !self.drop_look(*i, cx).1).count() }

    pub(super) fn ajar(&self, cx: &mut Context<Self>) -> AnyElement {
        let list: Vec<AnyElement> = self.order.iter().take(18).map(|i| {
            let (look, hidden) = self.drop_look(*i, cx);
            div().flex().flex_none().border_l(px(3.)).pl(px(2.)).border_color(if hidden { NONE } else { GEAR_CSS[self.drops[*i].step as usize] }).when(hidden, |d| d.opacity(0.4)).child(label(self.words(*i), &look, 0.75, hidden).flex_none().max_w(px(400.))).into_any_element()
        }).collect();
        div().placed("ajar").absolute().top_0().right_0().bottom_0().w(px(58.)).flex().flex_col().overflow_hidden().cursor_pointer().occlude().border_1().border_r_0().border_color(ca(0xc8a565, 0.45)).rounded_l(px(2.))
            .bg(vertical(c(0x1a150e), c(0x14100b))).shadow(vec![shadow(-8., 0., 16., 0., ca(0, 0.7), false)]).hover(|s| s.border_color(ACCENT))
            .child(div().flex().flex_none().items_center().gap(px(2.)).px(px(3.)).py(px(3.)).border_b_1().border_color(LINE).body(px(10.)).text_color(GOLD_HI).whitespace_nowrap().child(icon('\u{f053}', px(8.))).child(format!("{} of {}", self.shown(cx), self.drops.len())))
            .child(div().flex().flex_col().gap(px(2.)).pt(px(4.)).pl(px(4.)).children(list))
            // The labels run out to the right instead of being cut.
            .child(div().absolute().top(px(22.)).right_0().bottom_0().w(px(28.)).bg(gpui::linear_gradient(90., gpui::linear_color_stop(ca(0x14100b, 0.), 0.), gpui::linear_color_stop(c(0x14100b), 1.))))
            .tooltip(tip("Drops preview: click to slide it open. The test drops, best first, and why each one shows."))
            .on_click(cx.listener(|this, _, _, cx| { this.open = true; this.decide(cx); cx.notify() })).into_any_element()
    }
    pub(super) fn preview(&self, cx: &mut Context<Self>) -> AnyElement {
        let entity: Entity<Self> = cx.entity();
        let seg = |id: &'static str, sign: char, words: Option<String>, lit: bool, says: &'static str, act: fn(&mut Self, &mut Context<Self>)| {
            let this = entity.clone();
            div().placed(id).flex().items_center().gap(px(4.)).px(px(7.)).h(woke_ui::look::tall(18.)).body(XS).cursor_pointer().text_color(if lit { GOLD_HI } else { DIM }).when(lit, |d| d.bg(PANEL_2).border_b_2().border_color(ACCENT)).hover(|s| s.text_color(FG)).child(icon(sign, XS)).children(words).tooltip(tip(says))
                .on_click(move |_, _, cx| this.update(cx, |t, cx| { act(t, cx); cx.notify() }))
        };
        let group = || div().flex().flex_none().border_1().border_color(LINE).rounded(px(2.)).overflow_hidden();
        let n = self.pasted.len();
        let head = div().flex().flex_none().items_center().gap(px(4.))
            .child(icon_button("close", '\u{f054}', "Slide it back").on_click(cx.listener(|this, _, _, cx| { this.open = false; cx.notify() })))
            .child(group().child(seg("weights", '\u{f005}', None, self.side == Side::Weights, "Weights: how this page shows them", |t, _| t.side = Side::Weights)).child(seg("now", '\u{f0b0}', None, self.side == Side::Now, "How the filter shows them without the weights", |t, cx| { t.side = Side::Now; t.decide(cx) })))
            .child(group().child(seg("set", '\u{f5fd}', None, self.source == Source::Set, "Test set: one of each kind of mark, and the mixes", |t, cx| t.pick_source(Source::Set, cx)))
                .child(seg("random", '\u{f522}', None, self.source == Source::Random, "Random map drops, with rough odds for each mark. Click again to reroll.", |t, cx| t.pick_source(Source::Random, cx)))
                .when(n > 0, |d| d.child(seg("pasted", '\u{f0ea}', Some(n.to_string()), self.source == Source::Pasted, "Only the items you pasted, newest first", |t, cx| t.pick_source(Source::Pasted, cx)))))
            .child(div().flex_1())
            .child(icon_button("paste", '\u{f0ea}', "Copy an item in game (Ctrl+C), then paste here (Ctrl+V)").on_click(cx.listener(|this, _, _, cx| this.paste(cx))))
            .when(n > 0, |d| d.child(icon_button("clear", '\u{f00d}', "Clear pasted items").on_click(cx.listener(|this, _, _, cx| { this.pasted.clear(); if this.source == Source::Pasted { this.source = Source::Set } this.read_drops(cx) }))));
        let at = self.pinned.unwrap_or(self.over).min(self.drops.len().saturating_sub(1));
        let rows: Vec<AnyElement> = self.order.iter().map(|i| self.drop_row(*i, *i == at, cx)).collect();
        div().placed("gear-preview").absolute().top_0().right_0().bottom_0().w(px(352.)).occlude().flex().flex_col().gap(px(4.)).p(px(4.)).border_1().border_color(LINE).rounded(px(2.)).bg(vertical(c(0x2a261f), c(0x14120f))).shadow(vec![shadow(-10., 0., 24., 0., ca(0, 0.7), false)])
            .child(head).when(!self.note.is_empty(), |d| d.child(div().body(XS).text_color(FAINT).child(self.note.clone()))).children(self.drops.get(at).map(|d| self.why(at, d, cx)))
            .child(div().placed("drops").flex().flex_col().flex_1().min_h_0().overflow_y_scroll().gap(px(2.)).children(rows)).into_any_element()
    }
    fn pick_source(&mut self, s: Source, cx: &mut Context<Self>) {
        if s == Source::Random && self.source == s { self.seed = self.seed * 48271 % 2147483647 }
        self.source = s;
        self.read_drops(cx);
    }
    /// The parts of its score, as whole points that add up.
    fn why(&self, i: usize, d: &Drop, cx: &App) -> AnyElement {
        let f = self.p.filter.read(cx);
        let (poe2, c) = (f.poe2(), f.ctx());
        let name = |k: Wk| c.as_ref().map_or_else(|| k.label(), |c| woke_loot::weights::score::label(c, k));
        let counted: Vec<Wk> = d.terms.iter().filter(|t| t.1).map(|t| t.0).collect();
        // Your extra score for the base counts with the marks.
        let own = (d.it.extra != 0.).then_some(d.it.extra);
        let fit = fit_points(&counted.iter().map(|k| pts(d.live[*k])).chain(own).collect::<Vec<_>>(), d.pts);
        let extra = own.map(|_| fit[counted.len()]);
        let chips = d.terms.iter().enumerate().map(|(n, (k, counts))| {
            let (sign, ink) = gear::sign(*k);
            let p = counted.iter().position(|x| x == k).map_or_else(|| gear::points_of(&d.live, *k), |i| fit[i]);
            let says = if *counts { name(*k).to_string() } else { format!("{}: doesn't count here (only the biggest mark counts, and none on a corrupted or mirrored item)", name(*k)) };
            div().placed(n).flex().flex_none().items_center().gap(px(4.)).px(px(5.)).border_1().border_color(LINE).rounded(px(2.)).bg(ca(0, 0.35)).body(XS).line_height(px(15.)).text_color(FG).whitespace_nowrap().when(!counts, |d| d.opacity(0.45).line_through())
                .child(icon(sign, px(9.)).text_color(ink)).child(gear::chip_label(*k, poe2)).child(div().text_color(if p < 0. { NEG } else { GOLD_HI }).child(points_text(p))).tooltip(tip(says))
        });
        let by = self.decided.as_ref().and_then(|x| x.by.get(i)).filter(|b| !b.is_empty()).cloned();
        // One height for all: the list under it never moves as the mouse goes over it.
        div().flex_none().h(px(56.)).overflow_hidden().flex().flex_wrap().items_start().content_start().gap(px(3.)).p(px(3.)).border_b_1().border_color(LINE)
            .children(chips).children(extra.map(|p| div().placed("extra").flex().flex_none().items_center().gap(px(4.)).px(px(5.)).border_1().border_color(LINE).rounded(px(2.)).bg(ca(0, 0.35)).body(XS).line_height(px(15.)).text_color(FG).whitespace_nowrap()
                .child(icon('\u{e43c}', px(9.))).child("Extra").child(div().text_color(if p < 0. { NEG } else { GOLD_HI }).child(points_text(p))).tooltip(tip("Your extra score for this base and its class, on top of its rank"))))
            .child(div().ml_auto().body(XS).text_color(GEAR_CSS[d.step.max(1) as usize]).whitespace_nowrap().child(format!("= {} · {}", points_text(d.pts), STEP_NAMES[d.step as usize]))).children(by.map(|b| div().body(XS).text_color(FAINT).child(b))).into_any_element()
    }
    fn drop_row(&self, i: usize, lit: bool, cx: &mut Context<Self>) -> AnyElement {
        let d = &self.drops[i];
        let (look, hidden) = self.drop_look(i, cx);
        let row = self.bases.iter().find(|b| b.name == d.row.name).unwrap_or(&d.row);
        let f = self.p.filter.read(cx);
        let (p, name, was, ours) = (self.p.clone(), row.name.clone(), row.was, row.was.unwrap_or(row.rank));
        let pick = on(move |k: Option<Wk>, _, cx: &mut App| change(&p, cx, |_, w| w.set_rank(&name, ours, k.unwrap_or(ours))));
        let chip = rank_pick(format!("rank-{i}"), &self.p.popups, &row.name, row.rank, was, f.cfg.presets.weights.mult, pick, cx);
        let marks = d.terms.iter().filter(|t| is_mark(t.0)).map(|t| { let (s, ink) = gear::sign(t.0); icon(s, XS).text_color(ink) });
        div().placed(("drop", i)).flex().flex_none().items_center().gap(px(4.)).px(px(4.)).py(px(1.)).border_l(px(3.)).border_color(if hidden { NONE } else { GEAR_CSS[d.step as usize] }).rounded(px(2.)).cursor(woke_ui::cursors::ROW).when(hidden, |x| x.opacity(0.45)).hover(|s| s.bg(ca(0xffffff, 0.05))).when(lit, |x| x.bg(ca(0xffffff, 0.05)).shadow(vec![shadow(0., 0., 0., 1., ACCENT, true)]))
            .child(chip)
            .child(div().placed("label").flex().flex_1().min_w_0().items_center().gap(px(3.)).children(marks).child(label(self.words(i), &look, 0.9, hidden)).tooltip(drop_tip(f.poe2(), &d.row.name, &d.it)))
            .child(drop_points(d.pts))
            .on_hover(cx.listener(move |this, on: &bool, _, cx| if *on && this.over != i { this.over = i; cx.notify() }))
            .on_click(cx.listener(move |this, _, _, cx| { this.pinned = if this.pinned == Some(i) { None } else { Some(i) }; cx.notify() })).into_any_element()
    }
}
pub(super) type Bases = Arc<Vec<BaseRow>>;
