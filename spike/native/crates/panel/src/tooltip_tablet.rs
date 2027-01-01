//! A PoE 2 tablet in the tooltip look: its own lines are its search box. What a mod is searched as is one icon at its
//! left, and nothing on the item moves as that changes. The searching itself is the usual box's (`tablet_board`).
use woke_ui::beside::Beside as _;
use super::Panel;
use super::item_tip::text::{LINE_FACE, span};
use super::map_board::rating_word;
use super::maps::{MapMenu, Rated};
use super::numbers::Num;
use super::row::kind_colour;
use super::tooltip::{LineId, Marked as _, Pop};
use super::tooltip_add::{Finder, PREFIX, SUFFIX, TALL, LEAST, heading, painted};
use super::tooltip_item::{inked, word};
use super::tooltip_line::{TIER, Tag, TipRow, num_width, tag_chip};
use super::tooltip_map::rated_as;
use gpui::{AnyElement, Context, MouseButton, MouseDownEvent, Pixels, Point, Rgba, ScrollDelta, ScrollEvent, SharedString, Window, div, prelude::*, px};
use std::rc::Rc;
use woke_price::look::kind::{self, Kind};
use woke_price::look::reach::{Goes, Reach};
use woke_price::look::text;
use woke_price::look::tooltip::{Tip, Words};
use woke_price::maps::board::Farm;
use woke_price::maps::settings::Rating;
use woke_price::maps::tablet::{self, Facts, Item, Line, Want};
use woke_ui::parts::scrollbar::scrollbar;
use woke_ui::text_input::{show_number, well};
use woke_ui::theme::*;
use woke_ui::widgets::tip;

/// What "Any" is drawn in.
pub(crate) const ANY: Rgba = c(0x6ad0c6);
pub(crate) const ANY_LINE: Rgba = c(0x3f8f88);
/// How wide an icon in its frame is.
const SIGN: f32 = 20.;

/// Its icon, its colours, and what it asks for.
fn sign(w: Want) -> Option<(char, Rgba, Rgba, &'static str)> {
    match w {
        Want::Must => Some(('\u{f00c}', GOLD_HI, FRAME_HI, "Must: only tablets with this mod")),
        Want::Some => Some(('\u{f03a}', ANY, ANY_LINE, "Any: only tablets with some of these. How many is at the left of the Corrupted line")),
        Want::Never => Some(('\u{f05e}', BAD_FG, BAD_LINE, "Never: only tablets without this mod")),
        Want::Off => None,
    }
}
/// The icon goes round without going out, so it stays under the mouse.
fn after(w: Want) -> Want { match w { Want::Must => Want::Some, Want::Some => Want::Never, _ => Want::Must } }

impl Panel {
    /// The tablet's search, while its item is drawn as the tooltip.
    pub(crate) fn tablet_tip(&self) -> Option<Rc<Facts>> { self.maps.tablet_facts.clone().filter(|_| self.as_tooltip()) }
    fn tablet_at(&self, at: usize) -> Option<Line> { self.tablet_tip()?.lines().find(|l| l.at == at).cloned() }
    fn set_tablet(&mut self, at: usize, to: Want, cx: &mut Context<Self>) { self.tablet_step(false, cx, |s, t, _| s.set(t, at, to)) }

    // ---- what a line does. False: the item is no tablet ----

    /// Asked for, or no longer. `only`: and nothing else.
    pub(crate) fn click_tablet(&mut self, at: usize, only: bool, cx: &mut Context<Self>) -> bool {
        let Some(f) = self.tablet_tip() else { return false };
        let Some(now) = f.lines().find(|l| l.at == at).map(|l| l.state) else { return true };
        if only { self.tablet_step(false, cx, |s, t, _| for l in f.lines() { s.set(t, l.at, if l.at == at { Want::Must } else { Want::Off }) }) }
        else { self.set_tablet(at, if now == Want::Off { Want::Must } else { Want::Off }, cx) }
        true
    }
    pub(crate) fn exclude_tablet(&mut self, at: usize, cx: &mut Context<Self>) -> bool {
        if self.tablet_tip().is_none() { return false }
        if let Some(l) = self.tablet_at(at) { self.set_tablet(at, if l.state == Want::Never { Want::Off } else { Want::Never }, cx) }
        true
    }
    /// Its ratings, from a right click.
    pub(crate) fn rate_tablet(&mut self, listed: Option<usize>, at: Point<Pixels>, cx: &mut Context<Self>) {
        let (Some(key), now) = self.tablet_rating(listed) else { return };
        if !self.keeps() { return }
        self.maps.menu = Some(MapMenu::Rate { at, of: Rated::Poe2(tablet::TAB, key), now });
        cx.notify();
    }
    pub(crate) fn rate_tablet_line(&mut self, at: usize, to: Point<Pixels>, cx: &mut Context<Self>) { let listed = self.tablet_at(at).and_then(|l| l.listed); self.rate_tablet(listed, to, cx) }
    /// Every mod off, or those that were on again.
    pub(crate) fn toggle_tablet(&mut self, cx: &mut Context<Self>) {
        let Some(f) = self.tablet_tip() else { return };
        let now: Vec<(usize, Want)> = f.lines().map(|l| (l.at, l.state)).collect();
        let to = if now.iter().any(|l| l.1 != Want::Off) { let off = now.iter().map(|l| (l.0, Want::Off)).collect(); self.tooltip.tablet_was = now; off } else { std::mem::take(&mut self.tooltip.tablet_was) };
        self.tablet_step(false, cx, |s, t, _| for (at, to) in to { s.set(t, at, to) });
    }
    /// How far a mod's number goes: the tablet's own by its tiers, another's by what it rolls.
    pub(crate) fn tablet_reach(&mut self, at: usize) -> Option<Reach> {
        let m = self.preset().filters.added_mods.get(at)?.clone();
        let own = self.stats().iter().map(|s| s.head()).find(|f| f.roll.is_some() && f.trade_id.iter().any(|i| m.trade_id.contains(i))).cloned();
        if let Some(r) = own.and_then(|f| self.act(|p| p.reach_as(&f, false))) { return Some(r) }
        let listed = self.tablet_at(at)?.listed?;
        let range = self.kit.maps.tablets(&self.data)?.mods[listed].rolls.or_else(|| m.min.map(|v| (v, v)))?;
        Some(Reach::new(Some(range), range.0, vec![], [m.min, m.max], range.0.fract() != 0. || range.1.fract() != 0., Goes::Up))
    }

    // ---- the item ----

    /// The type's own line and the uses left, the tablet's mods, and those you added.
    pub(crate) fn tablet_rows(&mut self, f: &Facts, now: &Tip, alt: bool, w: &Window, cx: &mut Context<Self>) -> [Vec<TipRow>; 3] {
        let mut top: Vec<TipRow> = f.kind.map(|k| TipRow::plain(vec![span(tablet::TYPES[k].1, LINE_FACE, kind_colour(Kind::Implicit))])).into_iter().collect();
        if let Some((least, on)) = f.uses {
            let own = self.stats().iter().map(|s| s.head()).find(|f| woke_price::look::order::is_uses_box(f)).and_then(|f| f.roll.as_ref()).map_or(least, |r| r.value);
            let words = vec![span(show_number(own), LINE_FACE, c(0xffffff)), span(if own == 1. { " use remaining" } else { " uses remaining" }, LINE_FACE, c(0x8f8778))];
            top.push(self.number_line(LineId::Head(Num::Uses), words, on, [Some(least), None]));
        }
        let mut rows = |lines: &[Line]| lines.iter().map(|l| self.tablet_mod(l, now, alt, w, cx)).collect();
        [top, rows(&f.own), rows(&f.added)]
    }
    fn tablet_mod(&mut self, l: &Line, now: &Tip, alt: bool, w: &Window, cx: &mut Context<Self>) -> TipRow {
        let id = LineId::Added(l.at);
        let (on, not) = (!matches!(l.state, Want::Off | Want::Never), l.state == Want::Never);
        let m = self.preset().filters.added_mods[l.at].clone();
        // The item's own line has its ranges and its tier.
        let own = now.lines().find_map(|t| { let f = self.stats()[t.row?].head(); f.trade_id.iter().any(|i| m.trade_id.contains(i)).then(|| (t.words.clone(), f.clone())) });
        let said = match &own { Some((Words::Line(t), _)) => t.clone(), _ => l.text.clone() };
        let mut pieces = vec![];
        text::words(&said, &mut pieces);
        let ranges = self.shows_ranges(l.state != Want::Off);
        pieces.retain(|p| ranges || p.1 != text::Part::Range);
        let mut tags = vec![self.tablet_sign(l, cx)];
        let (key, rating) = self.tablet_rating(l.listed);
        if let Some((art, ink)) = rated_as(rating).filter(|_| key.is_some()) {
            let listed = l.listed;
            tags.push((SIGN, tag_chip(("tablet-rated", l.at), "", ink, Rgba { a: 0.55, ..ink }).gap(px(0.)).child(icon(art, px(10.)))
                .tooltip(tip(if rating == Rating::Good { "High value: starts in the search on every tablet you check\n[[Click]] to change it".to_owned() } else { format!("You rated it {}\n[[Click]] to change it", rating_word(rating)) }))
                .shuts_again(cx, move |this| this.tablet_rating(listed).0.is_some_and(|key| this.rating_open(&Rated::Poe2(tablet::TAB, key))))
                .on_click(cx.listener(move |this, e: &gpui::ClickEvent, _, cx| { cx.stop_propagation(); if !woke_ui::beside::was_open() { this.rate_tablet(listed, e.position(), cx) } })).into_any_element()));
        }
        let rolled = own.as_ref().map(|o| kind::tier(&o.1)).unwrap_or_default();
        // At the left edge, held Alt or not. Alt alone also says the side of one without a tier.
        let lead = (!rolled.is_empty() || l.prefix.is_some()).then(|| {
            let (letter, ink) = match l.prefix { Some(true) => ("P", PREFIX), Some(false) => ("S", SUFFIX), None => ("T", c(0x8f8778)) };
            let words = format!("{letter}{}", rolled.strip_prefix('T').unwrap_or(&rolled));
            let said = self.says_tiers(alt) && !rolled.is_empty() || alt && l.prefix.is_some();
            (num_width(&words, 11., w).max(TIER), said.then(|| div().marked(("tablet-tier", l.at)).num(XS).semibold().text_color(ink).child(words).into_any_element()))
        });
        let nums = l.number.then_some([m.min, m.max]);
        let reach = if on && nums.is_some() { self.reach_of(id) } else { None };
        TipRow { lead, id: Some(id), on, not, any: l.state == Want::Some, nums, reach, tags, help: Some(l.text.clone()), value: own.and_then(|o| o.1.roll).map(|r| r.value),
            ..TipRow::plain(inked(pieces, kind_colour(Kind::Explicit), not)) }
    }
    /// Must, Any or Never. A line that asks for nothing keeps its place empty.
    fn tablet_sign(&self, l: &Line, cx: &mut Context<Self>) -> Tag {
        let (at, to) = (l.at, after(l.state));
        let chip = match sign(l.state) {
            Some((art, ink, edge, help)) => tag_chip(("tablet-sign", at), "", ink, edge).gap(px(0.)).child(icon(art, px(10.))).tooltip(tip(format!("{help}\n[[Click]] for the next one")))
                .on_click(cx.listener(move |this, _, _, cx| { cx.stop_propagation(); this.set_tablet(at, to, cx) })).into_any_element(),
            None => div().into_any_element(),
        };
        (SIGN, chip)
    }
    /// "Any 1 2 of 2", at the left of the Corrupted line, and a sign where no tablet has room for them.
    pub(crate) fn tablet_count(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let f = self.tablet_tip()?;
        let full = tablet::too_many(&f);
        if f.some == 0 && full.is_none() { return None }
        let help = full.clone().unwrap_or_else(|| "How many of your Any mods a tablet needs".into());
        let counts = (f.some > 0).then(|| div().flex().rounded(px(2.)).border_1().border_color(FRAME).children((1..=f.room.max(1)).map(|n| {
            div().marked(("tablet-need", n)).w(px(16.)).h(px(15.)).flex().items_center().justify_center().num(px(11.5)).semibold().line_height(px(15.)).cursor_pointer()
                .map(|d| if n == f.need { d.bg(ACCENT).text_color(c(0x1a1209)) } else { d.text_color(c(0xa0978a)).hover(|s| s.text_color(GOLD_HI)) }).child(n.to_string())
                .on_click(cx.listener(move |this, _, _, cx| this.tablet_step(false, cx, |s, t, _| s.set_need(t, n))))
        })));
        Some(div().marked("tablet-any").flex().items_center().gap(px(5.)).label(px(13.)).text_color(ANY).tooltip(tip(help))
            .when(full.is_some(), |d| d.child(div().marked("tablet-full").text_color(WARN).child(icon('\u{f071}', px(11.)))))
            .when(f.some > 0, |d| d.child("Any")).children(counts).when(f.some > 0, |d| d.child(format!("of {}", f.some)))
            .on_scroll(cx.listener(|this, e: &ScrollEvent, _, cx| {
                cx.stop_propagation();
                let y: f32 = match e.delta { ScrollDelta::Lines(l) => l.y, ScrollDelta::Pixels(p) => p.y.into() };
                if y != 0. { this.tablet_step(false, cx, |s, t, _| s.step_need(t, y > 0.)) }
            })).into_any_element())
    }
    /// The type searched, a word of the plate that opens the others.
    pub(crate) fn tablet_word(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let kind = self.tablet_tip()?.kind;
        let name = kind.map_or("Any Tablet", |k| tablet::TYPES[k].0);
        Some(self.opens(Pop::Tablets, word("tablet-kind", kind.is_some()).gap(px(5.)).child(name).child(icon('\u{f078}', px(8.)).text_color(c(0xa0978a))).tooltip(tip("The type of tablet to search")), cx))
    }
    pub(crate) fn tablets_pop(&self, cx: &mut Context<Self>) -> AnyElement {
        let now = self.maps.tablet_facts.as_ref().and_then(|f| f.kind);
        div().p(px(4.)).flex().flex_col().children(std::iter::once(None).chain((0..tablet::TYPES.len()).map(Some)).enumerate().map(|(i, k)| {
            div().marked(("tablet-type", i)).flex().items_center().gap(px(7.)).px(px(8.)).py(px(3.)).label(px(14.)).line_height(px(18.)).cursor_pointer().hover(|h| h.bg(ACCENT_SOFT)).when(k == now, |d| d.bg(ca(0xd4a64a, 0.18)))
                .child(match k { Some(k) => self.orb(tablet::TYPES[k].0, 18.), None => div().flex_none().w(px(18.)).into_any_element() }).child(k.map_or("Any Type", tablet::short))
                .on_click(cx.listener(move |this, _, w, cx| { this.shut_pop(w, cx); this.tooltip.tablet_was.clear(); this.pick_type(k, cx) }))
        })).into_any_element()
    }

    // ---- the bar ----

    /// How many of its lines are searched, and of how many.
    pub(crate) fn tablet_counted(&self) -> Option<(usize, usize)> {
        let f = self.tablet_tip()?;
        let uses = f.uses.map_or((0, 0), |u| (usize::from(u.1), 1));
        Some((uses.0 + f.lines().filter(|l| l.state != Want::Off).count(), uses.1 + f.lines().count()))
    }
    /// The saved searches, as a map's are told.
    pub(crate) fn tablet_farms(&self) -> Option<Vec<Farm>> {
        Some(self.tablet_tip()?.saved.iter().map(|s| Farm { id: s.id.clone(), name: s.name.clone(), goal: None, changed: false, on: s.on, title: "Your saved search\n[[Right-click]] to replace, rename or delete it".into() }).collect())
    }

    // ---- "Add a mod" ----

    /// The list's headings with their mods, for what is typed.
    fn tablet_found(&self, f: &Finder) -> Vec<(String, Vec<usize>)> {
        let (Some(all), Some(facts)) = (self.kit.maps.tablets(&self.data), self.tablet_tip()) else { return vec![] };
        let mut out: Vec<(String, Vec<usize>)> = vec![];
        for it in all.list(&f.ask.words, facts.kind, &self.kit.maps.set()) {
            match it {
                Item::Head(h) => out.push((h, vec![])),
                Item::Mod(i) => { if out.is_empty() { out.push(("Found".into(), vec![])) } if let Some(l) = out.last_mut() { l.1.push(i) } }
            }
        }
        out
    }
    /// Those of the heading that is picked, or all.
    fn tablet_shown(&self) -> Vec<(String, Vec<usize>)> {
        let Some(f) = &self.tooltip.finder else { return vec![] };
        let all = self.tablet_found(f);
        match f.part.as_ref().filter(|p| all.iter().any(|s| s.0 == **p)) { Some(p) => all.into_iter().filter(|s| s.0 == *p).collect(), None => all }
    }
    /// How many rows are under each heading. None: the item is no tablet.
    pub(crate) fn tablet_found_rows(&self) -> Option<Vec<usize>> { self.tablet_tip().map(|_| self.tablet_shown().iter().map(|s| s.1.len()).collect()) }
    pub(crate) fn enter_tablet(&mut self, sel: usize, w: &mut Window, cx: &mut Context<Self>) {
        let Some(i) = self.tablet_shown().into_iter().flat_map(|s| s.1).nth(sel) else { return };
        self.put_tablet(i, Want::Must, cx);
        self.shut_pop(w, cx);
    }
    fn tablet_listed_now(&self, i: usize) -> Option<Line> { self.tablet_tip()?.lines().find(|l| l.listed == Some(i)).cloned() }
    /// A mod of the list is asked for so, or no longer. One you added goes with it.
    fn turn_listed(&mut self, i: usize, to: Want, cx: &mut Context<Self>) {
        let there = self.tablet_listed_now(i);
        let added = self.maps.tablet_facts.as_ref().is_some_and(|f| f.added.iter().any(|l| l.listed == Some(i)));
        match there { Some(l) if l.state == to && added => self.drop_tablet(l.at, cx), Some(l) if l.state == to => self.set_tablet(l.at, Want::Off, cx), _ => self.put_tablet(i, to, cx) }
    }
    pub(crate) fn tablet_finder(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let f = self.tooltip.finder.as_ref()?;
        let (all, shown) = (self.tablet_found(f), self.tablet_shown());
        let (field, rows, grown, sel, part) = (f.field.clone(), f.rows.clone(), f.grown.get(), f.sel, f.part.clone().filter(|p| all.iter().any(|s| s.0 == *p)));
        let head = div().p(px(8.)).pb(px(7.)).border_b_1().border_color(c(0x2c241a)).child(well(true).h(px(25.)).num(px(12.5)).child(field));
        let count = all.iter().map(|s| s.1.len()).sum::<usize>();
        let heads = std::iter::once((None, count)).chain(all.iter().map(|s| (Some(s.0.clone()), s.1.len())));
        let rail = div().flex_none().w(px(128.)).py(px(3.)).border_r_1().border_color(c(0x2c241a)).id("tip-rail").overflow_y_scroll().children(heads.enumerate().map(|(i, (name, n))| {
            let on = name == part;
            div().marked(("tablet-part", i)).relative().flex().items_center().gap(px(6.)).h(px(23.)).px(px(10.)).label(px(13.)).whitespace_nowrap().text_color(if on { GOLD_HI } else { c(0xb5aa96) }).cursor_pointer()
                .hover(|s| s.bg(ca(0xd4a64a, 0.08))).when(on, |d| d.bg(ca(0xd4a64a, 0.18)).child(div().absolute().left_0().top_0().bottom_0().w(px(2.)).bg(ACCENT)))
                .child(div().flex_1().min_w_0().text_ellipsis().overflow_hidden().child(name.as_deref().map_or("All", |n| n.trim_end_matches(" only")).to_owned())).child(div().num(px(10.5)).text_color(c(0x6a6256)).child(n.to_string()))
                .on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(f) = &mut this.tooltip.finder { f.part = name.clone().filter(|n| f.part.as_ref() != Some(n)); f.sel = None; f.rows.set_offset(gpui::point(px(0.), px(0.))) }
                    cx.notify();
                }))
        }));
        let mut lines: Vec<AnyElement> = vec![];
        let mut at = 0;
        for (i, (name, mods)) in shown.iter().enumerate() {
            lines.push(heading(name, i == 0));
            for m in mods { lines.push(self.tablet_found_line(*m, sel == Some(at), cx)); at += 1 }
        }
        if lines.is_empty() { lines.push(heading("No mods found", true)) }
        let body = div().flex().h(px((TALL - grown).max(LEAST))).child(rail.h_full()).child(div().relative().flex_1().min_w_0().h_full().overflow_hidden()
            .child(div().marked("tip-mods").size_full().overflow_y_scroll().track_scroll(&rows).children(lines).when(grown > 0., |d| d.child(div().flex_none().h(px(grown)))))
            .child(scrollbar("tip-mods-bar", &rows, window, cx)));
        Some(div().flex().flex_col().child(head).child(body).into_any_element())
    }
    fn tablet_found_line(&self, i: usize, sel: bool, cx: &mut Context<Self>) -> AnyElement {
        let Some(m) = self.kit.maps.tablets(&self.data).map(|all| all.mods[i].clone()) else { return div().into_any_element() };
        let now = self.tablet_listed_now(i).map_or(Want::Off, |l| l.state);
        let words = m.text.replace('\n', ", ");
        let (_, rating) = self.tablet_rating(Some(i));
        let tint = match now { Want::Off => None, Want::Must => Some((ACCENT, 0.17)), Want::Some => Some((ANY_LINE, 0.22)), Want::Never => Some((MOD_CORRUPTED, 0.17)) };
        let choice = |n: usize, to: Want| {
            let (art, ink, edge, help) = sign(to)?;
            let on = now == to;
            Some(div().marked(("tablet-put", i * 3 + n)).flex_none().w(px(22.)).h(px(17.)).flex().items_center().justify_center().rounded(px(2.)).border_1().cursor_pointer().tooltip(tip(if on { "Take it out" } else { help }))
                .map(|d| if on { d.border_color(edge).bg(Rgba { a: 0.35, ..edge }).text_color(ink) } else { d.border_color(c(0x2c241a)).text_color(c(0x6a6256)).hover(move |s| s.border_color(edge).text_color(ink)) }).child(icon(art, px(10.)))
                .on_click(cx.listener(move |this, _, _, cx| { cx.stop_propagation(); this.turn_listed(i, to, cx) })))
        };
        div().marked(("tablet-listed", i)).relative().flex_none().flex().items_center().gap(px(4.)).min_h(px(24.)).px(px(8.)).label(px(14.)).line_height(px(18.)).text_color(kind_colour(Kind::Explicit)).cursor_pointer()
            .hover(|s| s.bg(ca(0xd4a64a, 0.12))).when(sel, |d| d.bg(ca(0xd4a64a, 0.12)))
            .when_some(tint, |d, (edge, a)| d.bg(Rgba { a, ..edge }).child(div().absolute().left_0().top_0().bottom_0().w(px(3.)).bg(edge)))
            .child(div().flex_none().w(px(9.)).num(XS).semibold().text_color(if m.prefix { PREFIX } else { SUFFIX }).child(if m.prefix { "P" } else { "S" }))
            .child(div().flex_1().min_w_0().py(px(3.)).child(painted(&words, true)))
            .children(rated_as(rating).map(|(art, ink)| div().flex_none().text_color(ink).child(icon(art, px(10.)))))
            .children([Want::Must, Want::Some, Want::Never].into_iter().enumerate().filter_map(|(n, to)| choice(n, to)))
            .tooltip(tip(SharedString::from(words)))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_mouse_down(MouseButton::Middle, cx.listener(move |this, _, _, cx| { cx.stop_propagation(); this.turn_listed(i, Want::Never, cx) }))
            .on_mouse_down(MouseButton::Right, cx.listener(move |this, e: &MouseDownEvent, _, cx| { cx.stop_propagation(); this.rate_tablet(Some(i), e.position, cx) }))
            .on_click(cx.listener(move |this, _, _, cx| this.turn_listed(i, if now == Want::Off { Want::Must } else { now }, cx))).into_any_element()
    }
}
