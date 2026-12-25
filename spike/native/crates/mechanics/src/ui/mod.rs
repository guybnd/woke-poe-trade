//! The League mechanics window: the mechanics at the left, what the open one
//! drops by price, and what helps with it at the right. It draws the feature's
//! `State` and asks it for changes; of its own it has Betrayal's open division,
//! its board and whom you meet.
mod betrayal;
mod bits;
mod dock;
mod prices;

pub use dock::{MechanicsIcon, key_used};

use crate::feature::{BETRAYAL, Do, KIND, Mechanics, State, View};
use crate::prefs::Edit;
use crate::table::{Mechanic, table};
use bits::{Money, PAD, art_of, count, group, named, picture, price, row, sign_of};
use gpui::{AnyElement, Context, Div, Entity, EventEmitter, FocusHandle, Focusable, IntoElement, Render, ScrollHandle, SharedString, Stateful, Subscription, Window, canvas, div, prelude::*, px};
use prices::Prices;
use serde_json::{Value, json};
use std::sync::Arc;
use woke_feature::Handle;
use woke_net::prices::trust::skip_thin_title;
use woke_ui::look::{art, wide};
use woke_ui::parts::item::names;
use woke_ui::parts::look::*;
use woke_ui::parts::on;
use woke_ui::parts::reach::ByKey as _;
use woke_ui::parts::scrollbar::scrollbar;
use woke_ui::parts::states::{chip, chip_button};
use woke_ui::places::Placed as _;
use woke_ui::text_input::{Field, FieldEvent};
use woke_ui::widgets::{picture_or, tip};
use woke_window::{Age, At, Beside, Body, Head, Say, Spec, Tall, follow};

pub struct MechanicsWindow {
    of: Handle<Mechanics>,
    at: At,
    focus: FocusHandle,
    /// As last drawn.
    now: Arc<State>,
    in_sight: bool,
    /// The mechanic that was open then.
    last: String,
    /// Betrayal's: the open division, the board beside it with what is looked for in it, and whom you meet.
    division: usize,
    board: bool,
    query: Entity<Field>,
    met: SharedString,
    /// Of the mechanics, the prices and what stands at their right; and of the board.
    scroll: [ScrollHandle; 3],
    across: ScrollHandle,
    /// Opened at this mechanic before it had an entry in the settings to keep that in.
    to: Option<String>,
    _heard: Subscription,
}
impl EventEmitter<Say> for MechanicsWindow {}
impl Focusable for MechanicsWindow { fn focus_handle(&self, _: &gpui::App) -> FocusHandle { self.focus.clone() } }

impl Body for MechanicsWindow {
    const KIND: &'static str = KIND;
    fn spec(_: bool) -> Spec { Spec { title: "League mechanics", picture: Some("/images/delve.png"), width: 640., tall: Tall::Px(520.), least: (520., 260.) } }
    fn first(_: bool) -> Value {
        json!({
            "wmFlags": ["invisible-on-blur"], "wmTitle": "League mechanics", "anchor": { "pos": "tl", "x": 10, "y": 8 },
            "tab": "delve", "expanded": false, "autoSwitch": true, "hidden": [], "betrayalStars": [], "betrayalOverrides": {},
        })
    }
    fn head(&mut self, _: &mut Window, _: &mut Context<Self>) -> Head {
        let Some(s) = self.of.state() else { return Head::default() };
        Head { title: s.title.clone().map(Into::into), updated: s.prices_at.map(|at| (at as i64, Age { fresh: 40, old: 180 })), hotkey: s.hotkey.clone(), wider: if s.prefs.names { 80. } else { 0. }, ..Head::default() }
    }
    fn beside(&mut self, w: &mut Window, cx: &mut Context<Self>) -> Option<Beside> {
        // It's drawn before the rest of the window is.
        self.now = self.of.state().filter(|s| s.poe2 == self.at.poe2)?;
        if !self.has_board() { return None }
        Some(Beside { width: 0.45, tall: 0.5, view: self.board(w, cx) })
    }
    fn go(&mut self, to: &Value, _: &mut Window, cx: &mut Context<Self>) {
        cx.notify();
        // What's new and the search name a mechanic: one that was hidden is back.
        if let Some(id) = to["tab"].as_str() && table(self.at.poe2).find(id).is_some() { self.to = Some(id.into()) }
    }
    fn shown(&mut self, on: bool, _: &mut Context<Self>) { self.in_sight = on; self.of.act(Do::Open(on)) }
    fn back_out(&mut self, _: &mut Window, cx: &mut Context<Self>) -> bool {
        if !self.has_board() { return false }
        cx.notify();
        let typed = !self.query.read(cx).text().is_empty();
        if typed { self.query.update(cx, |f, cx| f.set("", cx)) } else { self.board = false }
        true
    }
}

impl MechanicsWindow {
    pub fn new(of: Handle<Mechanics>, at: At, w: &mut Window, cx: &mut Context<Self>) -> Self {
        follow(&of, cx);
        let query = cx.new(|cx| Field::new("Search rewards", w, cx));
        let _heard = cx.subscribe(&query, |_, _, e, cx| if matches!(e, FieldEvent::Changed) { cx.notify() });
        // Research pays most, so it's looked at most.
        MechanicsWindow { of, at, focus: cx.focus_handle(), now: Arc::default(), in_sight: false, last: String::new(), division: 2, board: false, query, met: crate::betrayal::members().next().unwrap_or_default().into(), scroll: Default::default(), across: Default::default(), to: None, _heard }
    }
    fn has_board(&self) -> bool { self.board && self.now.open.as_ref().is_some_and(|v| v.of.id == BETRAYAL) }
    fn edit(&self, e: Edit) { self.of.act(Do::Edit(e)) }
    fn money(&self) -> Money { Money { rates: self.now.rates, poe2: self.now.poe2 } }

    // ---- the mechanics ----

    fn rail(&self, open: &Mechanic, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let p = self.now.prefs.clone();
        let names = p.names;
        let all = table(self.now.poe2).mechanics.iter().filter(|m| !p.hidden.contains(&m.id)).map(|m| self.slot(m, m.id == open.id, names, cx)).collect::<Vec<_>>();
        div().flex().flex_none().flex_col().when(names, |d| d.w(wide(136.))).border_r_1().border_color(LINE)
            .child(div().relative().flex().flex_1().min_h_0()
                .child(div().placed("mechanics").flex().flex_col().flex_1().gap(px(2.)).py(px(6.)).pl(px(4.)).pr(px(12.)).overflow_y_scroll().track_scroll(&self.scroll[0]).children(all))
                .child(scrollbar("mechanics-bar", &self.scroll[0], w, cx)))
            .child(div().placed("names").flex().flex_none().items_center().justify_center().h(woke_ui::look::tall(24.)).border_t_1().border_color(LINE).text_color(DIM).cursor_pointer().reach().hover(|s| s.text_color(FG))
                .child(icon(if names { '\u{f100}' } else { '\u{f101}' }, SM)).tooltip(tip(if names { "Hide names" } else { "Show full names" })).on_click(cx.listener(move |this, _, _, _| this.edit(Edit::Names(!names)))))
    }
    /// One in its bag slot; the open one glows.
    fn slot(&self, m: &'static Mechanic, lit: bool, names: bool, cx: &mut Context<Self>) -> Stateful<Div> {
        let set = art(self.now.poe2);
        let here = self.now.here.is_some_and(|h| h.id == m.id);
        let sign = move || div().size(px(26.)).flex().items_center().justify_center().child(icon(sign_of(m), LG)).into_any_element();
        let seen = match art_of(m) { Some(p) => picture_or(&p, 26., sign), None => sign() };
        div().placed(SharedString::from(format!("mechanic-{}", m.id))).relative().flex().flex_none().items_center().gap(px(8.)).px(px(3.)).min_h(px(40.)).label(MD).cursor_pointer().reach()
            .text_color(if lit { c(0xe3c48d) } else { c(0xab774c) }).hover(|s| s.text_color(c(0xe7d3a8)))
            .child(div().relative().flex().flex_none().items_center().justify_center().size(px(36.)).border_1().border_color(if lit { c(0xc9a464) } else { LINE }).bg(ca(0, if lit { 0.55 } else { 0.35 }))
                .child(canvas(|_, _, _| (), move |b, _, w, _| if let Some(img) = set.get("slot") { woke_ui::art::whole(w, &img, b) }).absolute().inset_0().opacity(if lit { 0.75 } else { 0.5 }))
                .child(div().relative().child(seen))
                .when(here, |d| d.child(div().placed("here").absolute().top(px(1.)).right(px(1.)).size(px(7.)).rounded_full().bg(UP))))
            .when(names, |d| d.child(div().min_w_0().truncate().child(m.label.clone())))
            .tooltip(tip(if here { format!("{} · your zone", m.label) } else { m.label.clone() }))
            .on_click(cx.listener(move |this, _, _, _| this.edit(Edit::Tab(m.id.clone()))))
    }

    // ---- what it drops ----

    fn drops(&self, v: &View, w: &mut Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        if v.of.id == BETRAYAL { return std::iter::once(self.divisions(w, cx).into_any_element()).chain(self.slots()).collect() }
        let skip = self.now.prefs.skip_thin;
        let me = self.of.clone();
        let list = Prices {
            groups: v.groups.iter().collect(), loaded: self.now.prices_at.is_some(), money: self.money(), set: art(self.now.poe2), popups: &self.at.popups, top: None,
            pick: Some(on(move |kind, _, _| me.act(Do::Kind(kind)))),
        };
        let chip = (!v.groups.is_empty()).then(|| div().flex().flex_none().px(PAD).pt(px(8.)).pb(px(4.)).child(chip_button("skip-thin", skip).child(icon('\u{f06a}', XS)).child("Skip low confidence")
            .tooltip(tip(skip_thin_title(self.now.poe2))).on_click(cx.listener(move |this, _, _, _| this.edit(Edit::SkipThin(!skip))))).into_any_element());
        chip.into_iter().chain(list.show()).collect()
    }

    // ---- what helps with it ----

    fn help(&self, v: &View, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let set = art(self.now.poe2);
        let mut out = if v.of.id == BETRAYAL { self.plan(cx) } else { vec![] };
        if !v.scarabs.is_empty() {
            let any = v.scarabs.iter().any(|s| &*s.of.kind == "Scarab");
            out.push(group(if any { "Scarabs" } else { "Thread" }, set).child(count(v.scarabs.len())).into_any_element());
            out.extend(v.scarabs.iter().map(|s| {
                let name = names(div().placed(SharedString::from(s.of.name.to_string())).flex().flex_1().items_center().gap(px(5.)).min_w_0(), named(&s.of), &self.at.popups, Vec::new);
                row().id(SharedString::from(format!("scarab-{}", s.of.name))).child(name.child(picture(&s.of, 18.)).child(div().min_w_0().truncate().child(short_scarab(&s.of.name)))).child(price(s, true, self.money())).into_any_element()
            }));
        }
        let open = self.now.prefs.tips;
        let head = group("Rules of thumb", set).placed("tips").cursor_pointer().reach().child(count(v.of.tips.len()))
            // To go when WOKEPOET-156 rewrites the guide for 3.30.
            .when(!self.now.poe2, |d| d.child(chip(false).id("guide-version").relative().text_color(WARN).border_color(WARN.alpha(0.45)).child("3.29").tooltip(tip("Written for 3.29: many mechanics change in 3.30, and this guide is being updated."))))
            .child(div().relative().flex_1()).child(icon(if open { '\u{f107}' } else { '\u{f105}' }, SM).relative().flex_none())
            .on_click(cx.listener(move |this, _, _, _| this.edit(Edit::Tips(!open))));
        out.push(head.into_any_element());
        if open {
            out.push(div().placed("tips-list").flex().flex_none().flex_col().gap(px(4.)).mx(PAD).mt(px(2.)).mb(px(10.)).px(px(10.)).py(px(6.)).bg(PANEL_2).border_1().border_color(LINE).rounded(px(3.)).body(MD)
                .children(v.of.tips.iter().map(|t| div().flex().gap(px(7.)).child(div().flex_none().text_color(c(0xab774c)).child("•")).child(div().flex_1().min_w_0().child(t.clone())))).into_any_element());
        }
        out
    }
}
/// "Delve Scarab of Runes" as "Delve: Runes": the heading says what they are.
fn short_scarab(name: &str) -> String {
    let short = match name.split_once(" Scarab") { Some((a, b)) => format!("{a}:{}", b.strip_prefix(" of").unwrap_or(b)), None => name.into() };
    short.strip_suffix(':').map(Into::into).unwrap_or(short)
}

impl Render for MechanicsWindow {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let root = div().track_focus(&self.focus).flex().flex_col().flex_1().min_h_0();
        let Some(s) = self.of.state().filter(|s| s.poe2 == self.at.poe2) else { return root };
        // The feature was made anew after a fault, and thinks it's shut.
        if self.in_sight && !s.looked_at { self.of.act(Do::Open(true)) }
        if s.kept && let Some(id) = self.to.take() { self.edit(Edit::Open(id)) }
        // Another mechanic starts at its top.
        if let Some(v) = s.open.as_ref().filter(|v| self.last != v.of.id) {
            self.last = v.of.id.clone();
            for h in &self.scroll[1..] { h.set_offset(Default::default()) }
            // The one you're in came up by itself: it's in sight at the left too.
            if let Some(i) = table(s.poe2).mechanics.iter().filter(|m| !s.prefs.hidden.contains(&m.id)).position(|m| m.id == v.of.id) { self.scroll[0].scroll_to_item(i) }
        }
        self.now = s.clone();
        let Some(v) = s.open.clone() else { return root };
        let col = |id: &'static str, i: usize, rows: Vec<AnyElement>, w: &mut Window, cx: &mut Context<Self>| div().relative().flex().flex_col().min_w_0().min_h_0()
            .child(div().placed(id).flex().flex_col().flex_1().min_h_0().pb(px(8.)).pr(px(9.)).overflow_y_scroll().track_scroll(&self.scroll[i]).children(rows)).child(scrollbar(SharedString::from(format!("{id}-bar")), &self.scroll[i], w, cx));
        let (drops, help) = (self.drops(&v, w, cx), self.help(&v, cx));
        let (drops, help) = (col("drops", 1, drops, w, cx), col("help", 2, help, w, cx));
        root.child(div().flex().flex_1().min_h_0().child(self.rail(v.of, w, cx))
            .child(drops.flex_basis(px(0.)).flex_grow(1.3).border_r_1().border_color(LINE)).child(help.flex_basis(px(0.)).flex_grow(1.)))
    }
}
#[cfg(test)]
mod tests {
    use super::short_scarab;
    #[test]
    fn scarabs_by_their_own_part() {
        assert_eq!(["Delve Scarab of Runes", "Delve Scarab", "Umbral Thread"].map(short_scarab), ["Delve: Runes", "Delve", "Umbral Thread"]);
    }
}
