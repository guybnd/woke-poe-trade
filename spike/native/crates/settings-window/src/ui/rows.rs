//! Drawing a setting: its words, its control, and the marks every one has.
use woke_ui::parts::moves::Folds as _;
use super::{Cell, Picking, SettingsWindow, hint, small, told};
use crate::feature::Do as Ask;
use gpui::{AnyElement, App, Context, Div, IntoElement, Rgba, SharedString, Window, canvas, div, point, prelude::*, px, relative};
use serde_json::{Value, json};
use std::rc::Rc;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::time::Instant;
use woke_options::{At, Button, Control, Do, Docs, Dress, Hands, List, Page, Part, Place, Row, See, Unit, Which, same};
use woke_ui::parts::bits::{Spot, check, ghost, icon_button, words};
use woke_ui::parts::carved;
use woke_ui::parts::choose::{choose, maybe_number, number_box, number_field, segmented, segmented_some};
use woke_ui::parts::entry::{There, lines_box, path_box, text_box, whole_box, whole_text_box};
use woke_ui::parts::hotkey::{Rules, hotkey};
use woke_ui::parts::ink;
use woke_ui::parts::look::*;
use woke_ui::parts::reach::ByKey;
use woke_ui::parts::slider::{Range, slider};
use woke_ui::parts::states::{chip_button, empty_with, sign};
use woke_ui::parts::{On, on};
use woke_ui::places::{Placed as _, spot as place, word};
use woke_ui::text_input::well;
use woke_ui::widgets::{button, tip};
use woke_window::Say;

fn text(v: &Value) -> &str { v.as_str().unwrap_or("") }
fn id(s: String) -> SharedString { s.into() }
pub(super) fn fold_key(cell: &Cell, part: usize) -> SharedString { format!("{}-part-{part}", cell.key).into() }
/// Which of the parts in tabs is seen: the one picked, else the one it opens on.
pub(super) fn open_tab(page: &Page, picked: &Option<SharedString>, see: &See) -> Option<usize> {
    let all = || page.parts.iter().enumerate().filter_map(|(i, p)| Some((i, p.tab.as_ref()?)));
    all().find(|(_, t)| Some(&t.name) == picked.as_ref()).or_else(|| all().find(|(_, t)| picked.is_none() && (t.first)(see))).or_else(|| all().next()).map(|t| t.0)
}
/// How wide the tools' list is, and one of many short rows.
const TOOLS: f32 = 624.;
const CLOSE: f32 = 576.;
/// Corrupted and Vaal things, and what reads the game's log.
const CORRUPT: Rgba = c(0xc58bd6);
/// The names of settings and the titles over them, as in the game's Options window. The setup window has plain ones.
pub(super) const NAME: gpui::Rgba = c(0xab774c);
pub(super) const TITLE: gpui::Rgba = c(0xe3c48d);
pub(super) fn section_title(plain: bool, t: impl Into<SharedString>) -> Div {
    let t = t.into();
    if !plain { return div().relative().flex().flex_none().items_center().pt(px(16.)).pb(px(8.)).label(XL).line_height(relative(1.15)).spaced(0.02).text_color(TITLE).children(word(|| t.clone())).child(t) }
    div().relative().flex().flex_none().items_center().pb(px(4.)).border_b_1().border_color(LINE).label(LG).text_color(ACCENT).children(word(|| t.clone())).child(t)
}
/// What stands on a page: over all of its width, or a card beside another. The number: how tall it is, in rows.
pub(super) enum Piece { Wide(AnyElement), Card(AnyElement, f32) }
/// A group of settings in a frame of its own.
pub(super) fn card() -> Div { div().flex().flex_col().flex_none().px(px(14.)).pt(px(8.)).pb(px(8.)).bg(ca(0, 0.42)).border_1().border_color(LINE).rounded(px(2.)) }
pub(super) fn card_title(sign: Option<AnyElement>, t: impl Into<SharedString>) -> Div {
    let t = t.into();
    div().relative().flex().flex_none().items_center().gap(px(8.)).min_h(woke_ui::look::tall(28.)).label(LG).spaced(0.02).text_color(ACCENT).children(sign.map(signed)).children(word(|| t.clone())).child(t)
}
/// The place of a sign before a name, as wide for each.
pub(super) fn signed(what: impl IntoElement) -> Div { div().flex().flex_none().items_center().justify_center().w(px(17.)).child(what) }
/// Cards beside each other in two columns, each in the shorter one; one column where two don't fit.
pub(super) fn columns(all: Vec<Piece>) -> Div {
    let mut out = div().flex().flex_col().flex_none().gap(px(12.));
    let mut beside: [(Vec<AnyElement>, f32); 2] = Default::default();
    let flush = |beside: &mut [(Vec<AnyElement>, f32); 2]| {
        let of = std::mem::take(beside);
        (!of[0].0.is_empty()).then(|| div().flex().flex_wrap().flex_none().items_start().gap(px(12.)).children(of.into_iter().map(|(cards, _)| div().flex().flex_col().flex_1().min_w(woke_ui::look::wide(290.)).gap(px(12.)).children(cards))))
    };
    for p in all {
        match p {
            Piece::Card(el, tall) => { let to = &mut beside[usize::from(beside[1].1 < beside[0].1)]; to.0.push(el); to.1 += tall }
            Piece::Wide(el) => { out = out.children(flush(&mut beside)).child(el) }
        }
    }
    out.children(flush(&mut beside))
}
/// Its rows need the width of the page.
fn needs_all(p: &Part, see: &See) -> bool {
    p.columns > 1 || p.rows.iter().filter(|r| r.here(see)).any(|r| r.wide || matches!(r.control, Control::Cards { .. } | Control::Chips { .. } | Control::Lines { .. } | Control::Path { .. } | Control::Block(_) | Control::List(_) | Control::Own(_) | Control::Switches(_)))
}

/// "Changed. Default: ..": the mark in the margin, and what a click on it does.
pub(super) struct Back { pub says: String, pub act: On<()> }

/// The light over a row looked for, and the mark of a changed one. `line`: under it.
pub(super) fn frame(this: &mut SettingsWindow, cell: &Cell, label: &str, back: Option<Back>, off: bool, line: bool) -> Div {
    let found = this.is_target(label);
    div().relative().flex().flex_none().children(place(|| format!("row {label}"))).min_h(if line { woke_ui::look::row_height() } else { woke_ui::look::tall(32.) }).py(px(if line { 8. } else { 5. })).when(line, |d| d.border_b_1().border_color(LINE_SOFT)).body(MD).text_color(FG).when(off, |d| d.opacity(0.6))
        .when_some(found, |d, spot| d.bg(ACCENT_SOFT).child(spot.mark()))
        .children(this.tick_of(cell))
        .children(back.map(|b| div().placed(id(format!("reset-{}", cell.key))).absolute().left(px(-14.)).top(px(9.)).size(px(13.)).cursor_pointer().reach()
            .child(canvas(|_, _, _| (), |b, _, w, _| {
                let (c, r) = (b.center(), px(4.5));
                let mut p = gpui::PathBuilder::fill();
                p.move_to(point(c.x, c.y - r));
                for (x, y) in [(r, px(0.)), (px(0.), r), (-r, px(0.))] { p.line_to(point(c.x + x, c.y + y)) }
                p.close();
                if let Ok(p) = p.build() { w.paint_path(p, GOLD_HI) }
            }).size_full())
            .tooltip(tip(format!("Default: {}\n[[Click]] to reset", b.says))).on_click(move |_, w, cx| (b.act)((), w, cx))))
}

impl SettingsWindow {
    /// "Saved", for a moment after a change. In the page's right margin, so nothing in the row moves.
    fn tick_of(&self, cell: &Cell) -> Option<Div> {
        self.saved.as_ref().filter(|s| s.0 == cell.key && s.1.elapsed() < super::SAVED).map(|_| div().absolute().right(px(-13.)).top_0().bottom_0().flex().items_center().child(icon('\u{f00c}', XS).text_color(UP)))
    }
    /// A page as it stands in the Settings window: its plain parts in cards, the rest as wide as the page.
    pub(super) fn pieces(&mut self, cell: &Cell, page: &Rc<Page>, docs: &Docs, w: &mut Window, cx: &mut Context<Self>) -> Vec<Piece> {
        let see = See { docs, tool: cell.tool, poe2: self.poe2 };
        let mut out = vec![];
        let (mut tools, mut tabs): (Option<Div>, bool) = (None, false);
        for (i, p) in page.parts.iter().enumerate().filter(|(_, p)| p.when.as_ref().is_none_or(|f| f(&see)) && p.rows.iter().any(|r| r.here(&see))) {
            if p.dress != Dress::Tools { out.extend(tools.take().map(|t| Piece::Wide(t.into_any_element()))) }
            if p.tab.is_some() {
                if !std::mem::replace(&mut tabs, true) { out.push(Piece::Wide(self.tabbed(cell, page, docs, w, cx).into_any_element())) }
                continue
            }
            if p.dress == Dress::Rows {
                let all = needs_all(p, &see);
                let signs = self.signs;
                (self.narrow, self.signs) = (true, p.rows.iter().any(|r| r.here(&see) && (r.sign.is_some() || r.art.is_some())));
                let el = card().when(all, |d| d.w_full()).child(self.part(cell, i, p, docs, w, cx)).into_any_element();
                (self.narrow, self.signs) = (false, signs);
                let tall = if p.folded { 1. } else { p.rows.iter().filter(|r| r.here(&see)).map(|r| 1. + if r.shown.is_some() { 0.6 } else { 0. } + if let Control::Many { picks, .. } = &r.control { picks(&see).len() as f32 / 4. } else { 0. }).sum() };
                out.push(if all { Piece::Wide(el) } else { Piece::Card(el, tall + if p.title.is_empty() { 0.6 } else { 1.6 }) });
                continue
            }
            let part = self.part(cell, i, p, docs, w, cx);
            // A table of switches stands in a card of its own.
            if p.dress == Dress::Close && !p.heads.is_empty() { out.push(Piece::Wide(card().w_full().child(part).into_any_element())); continue }
            if p.dress != Dress::Tools { out.push(Piece::Wide(part.into_any_element())); continue }
            tools = Some(tools.take().unwrap_or_else(|| div().flex().flex_col().flex_none().w_full().max_w(woke_ui::look::wide(TOOLS)).pb(px(6.)).bg(PANEL).border_1().border_color(LINE)).child(part));
        }
        out.extend(tools.map(|t| Piece::Wide(t.into_any_element())));
        out
    }
    /// The same in the setup window, one part under another.
    pub(super) fn parts(&mut self, cell: &Cell, page: &Rc<Page>, docs: &Docs, w: &mut Window, cx: &mut Context<Self>) -> Div {
        let see = See { docs, tool: cell.tool, poe2: self.poe2 };
        let mut out = div().flex().flex_col().flex_none().gap(px(16.));
        let here = |p: &Part| p.when.as_ref().is_none_or(|f| f(&see)) && p.rows.iter().any(|r| r.here(&see));
        // The tools stand in one box, their bars across it.
        let (mut tools, mut tabs): (Option<Div>, bool) = (None, false);
        for (i, p) in page.parts.iter().enumerate().filter(|(_, p)| here(p)) {
            if p.tab.is_some() {
                if !std::mem::replace(&mut tabs, true) { out = out.children(tools.take()).child(self.tabbed(cell, page, docs, w, cx)) }
                continue
            }
            let part = self.part(cell, i, p, docs, w, cx);
            if p.dress == Dress::Tools {
                let boxed = tools.take().unwrap_or_else(|| div().flex().flex_col().flex_none());
                tools = Some(boxed.child(part));
                continue
            }
            out = out.children(tools.take()).child(part);
        }
        out.children(tools)
    }
    fn part(&mut self, cell: &Cell, i: usize, p: &Part, docs: &Docs, w: &mut Window, cx: &mut Context<Self>) -> Div {
        let see = See { docs, tool: cell.tool, poe2: self.poe2 };
        let key = fold_key(cell, i);
        let kept = p.open_at.as_ref().map(|at| see.on(at));
        let open = !p.folded || kept == Some(true) || self.open.contains(&key);
        let mut out = div().flex().flex_col().flex_none();
        if p.dress == Dress::Close && !p.heads.is_empty() {
            // Close under the rows before it: it goes on from them.
            out = out.when(self.in_setup, |d| d.mt(px(-12.))).child(div().flex().items_center().min_h(woke_ui::look::row_height()).border_b_1().border_color(LINE_SOFT).label(MD).spaced(0.06).text_color(DIM).child(div().relative().flex_1().children(word(|| p.title.clone())).child(p.title.clone()).when_some(self.met(&p.title, true), |d, spot| d.bg(ACCENT_SOFT).child(spot.mark())))
                .children(p.heads.iter().map(|h| div().w(woke_ui::look::wide(64.)).child(*h))));
        } else if p.dress == Dress::Close {
            let changed = p.rows.iter().filter_map(|r| Some((r.at()?.clone(), r.changed(&see)?))).collect::<Vec<_>>();
            let (cell, label, off) = (cell.clone(), p.title.clone(), changed.is_empty());
            out = out.w_full().max_w(woke_ui::look::wide(CLOSE)).px(px(20.)).py(px(8.)).gap(px(2.)).child(div().flex().items_center().gap(px(8.)).child(div().relative().flex_1().label(MD).spaced(0.05).text_color(ACCENT).children(word(|| p.title.clone())).child(p.title.clone()).when_some(self.met(&p.title, true), |d, spot| d.bg(ACCENT_SOFT).child(spot.mark())))
                .child(ghost("reset-all").children(word(|| "Reset")).child("Reset").when(off, |b| b.opacity(0.35).cursor_default()).when(!off, |b| b.on_click(cx.listener(move |this, _, _, cx| {
                    let see_doc = changed[0].0.doc;
                    this.change(see_doc, cell.tool, label.clone(), None, &|root, a| for (at, first) in &changed { at.write(root, first.clone(), a) }, cx);
                })))));
        } else if !p.title.is_empty() {
            // More of the part before it: a fold in the accent, its sign first.
            let more = !self.in_setup && p.open_at.is_some() && p.dress != Dress::Rows;
            // The ready-made sets, before the tools.
            let first = p.dress == Dress::Tools && matches!(p.rows[0].control, Control::Chips { .. });
            let head = if more { div().relative().flex().flex_none().items_center().py(px(8.)).body(MD).text_color(ACCENT).child(div().w(px(10.)).child(icon(if open { '\u{f078}' } else { '\u{f054}' }, px(10.)))).children(word(|| p.title.clone())).child(p.title.clone()) } else if p.dress == Dress::Tools { carved::group(p.title.clone(), woke_ui::look::worn()).children(word(|| p.title.clone())).when(first, |d| d.mx(px(12.)).mt(px(if self.in_setup { 0. } else { 16. })).mb(px(10.))) } else if self.in_setup { section_title(true, p.title.clone()) } else { card_title(p.sign.map(|s| icon(s, px(12.)).text_color(ACCENT).into_any_element()), p.title.clone()) };
            let head = head.gap(px(8.)).children(hint(id(format!("{key}-hint")), &p.hint)).when_some(self.met(&p.title, true), |d, spot| d.relative().bg(ACCENT_SOFT).child(spot.mark()));
            out = out.child(if p.folded {
                let (at, cell, label) = (p.open_at.clone(), cell.clone(), p.title.clone());
                div().placed(key.clone()).folds(open).cursor_pointer().reach().when(more, |d| d.mt(px(-20.)).self_start().hover(|s| s.text_color(FG))).child(head.when(!more, |d| d.child(icon(if open { '\u{f0d7}' } else { '\u{f0da}' }, XS).text_color(DIM)))).on_click(cx.listener(move |this, _, _, cx| {
                    if open { this.open.remove(&key); } else { this.open.insert(key.clone()); }
                    // No change of the player's: nothing to undo.
                    if let Some(at) = &at { let had = this.undo.len(); this.put(&cell, at, (!open).into(), label.clone(), false, cx); this.undo.truncate(had) }
                    cx.notify();
                })).into_any_element()
            } else if p.title == "Economy" && self.page == "modules" {
                div().id("economy").child(head).on_click(cx.listener(|this, _, _, cx| {
                    let now = Instant::now();
                    this.knocks.retain(|t| now - *t < std::time::Duration::from_secs(3));
                    this.knocks.push(now);
                    if this.knocks.len() < 5 { return }
                    this.knocks.clear();
                    this.feature.act(Ask::Ask("experimental-set", json!({ "unlocked": true })));
                    cx.emit(Say::Note("Experimental settings unlocked".into(), None));
                })).into_any_element()
            } else {
                head.when(!p.heads.is_empty(), |d| d.child(div().flex_1()).children(p.heads.iter().map(|h| div().w(woke_ui::look::wide(72.)).text_center().label(MD).text_color(DIM).child(*h)))).into_any_element()
            });
        }
        if !open { return out }
        // Any other part's are behind the "?" by its name.
        if p.dress == Dress::Close && !p.hint.is_empty() { out = out.child(div().pb(px(8.)).body(SM).line_height(relative(1.75)).text_color(DIM).child(words(&p.hint))) }
        self.slim = p.columns > 1;
        // After a heading of its own a tool's part has plain rows.
        let mut plain = false;
        let rows: Vec<AnyElement> = p.rows.iter().filter(|r| r.here(&see)).map(|r| {
            plain |= !r.over.is_empty();
            // A switch among them stands as the tools do.
            let plain = plain && r.tag.is_none() || matches!(r.control, Control::Buttons(_));
            let row = match p.dress {
                Dress::Rows => self.row(cell, r, docs, w, cx),
                Dress::Tools if plain => div().px(px(12.)).child(self.row(cell, r, docs, w, cx)).into_any_element(),
                dress => self.row_as(dress, cell, r, docs, w, cx),
            };
            if r.over.is_empty() { return row }
            div().flex().flex_col().child(section_title(false, r.over.clone()).px(px(12.))).child(row).into_any_element()
        }).collect();
        self.slim = false;
        if p.columns < 2 { return out.children(rows) }
        let wide = relative(1. / f32::from(p.columns));
        out.child(div().flex().flex_wrap().children(rows.into_iter().map(|r| div().w(wide).pr(px(20.)).child(r))))
    }
    /// The parts of a page in tabs, as one: a table of the open one's rows, in a list of its own.
    fn tabbed(&mut self, cell: &Cell, page: &Rc<Page>, docs: &Docs, w: &mut Window, cx: &mut Context<Self>) -> Div {
        let see = See { docs, tool: cell.tool, poe2: self.poe2 };
        let Some((p, tab)) = open_tab(page, &self.tab, &see).and_then(|i| Some((&page.parts[i], page.parts[i].tab.as_ref()?))) else { return div() };
        let title: SharedString = p.title.split(':').next().unwrap_or_default().to_string().into();
        let grid = || div().flex().flex_none().items_center().gap(px(8.)).w_full();
        let (source, share, reset) = (woke_ui::look::wide(112.), woke_ui::look::wide(80.), woke_ui::look::wide(51.));
        let link = |id: SharedString| div().placed(id).relative().flex_none().body(SM).text_color(ACCENT).cursor_pointer().reach().hover(|s| s.underline());
        let mut under: Vec<AnyElement> = vec![];
        let mut rows: Vec<AnyElement> = vec![];
        for r in p.rows.iter().filter(|r| r.here(&see)) {
            let of = Cell { key: id(format!("{}.{}", cell.key, r.id)), tool: cell.tool };
            if let Control::Buttons(all) = &r.control {
                for b in all.iter().filter(|b| b.when.as_ref().is_none_or(|f| f(&see))) {
                    let (act, words, of) = (b.act.clone(), b.words.clone(), of.clone());
                    under.push(link(id(format!("{}-b", of.key))).mt(px(4.)).self_start().children(word(|| words.clone())).child(words.clone()).on_click(cx.listener(move |this, _, w, cx| this.act(&act, words.clone(), &of, w, cx))).into_any_element());
                }
                continue
            }
            let name = r.label.clone();
            let from: SharedString = r.shown.as_ref().map(|f| f(&see)).unwrap_or_default().into();
            let set_to = word(|| r.at().map_or(String::new(), |at| format!("= {}", r.says(&see.get(at), &see))));
            let found = self.is_target(&name);
            self.in_tab |= found.is_some();
            let back = r.changed(&see).zip(r.at().cloned());
            let ink = r.tag.as_ref().map_or(DIM, |f| f(&see));
            self.sums = true;
            let control = self.control(&of, r, &name, false, docs, w, cx);
            self.sums = false;
            rows.push(grid().relative().py(px(3.)).border_t_1().border_color(LINE_SOFT).body(MD).text_color(FG).children(place(|| format!("row {name}"))).children(set_to).when_some(found, |d, spot| d.bg(ACCENT_SOFT).child(spot.mark()))
                .child(div().relative().flex_1().min_w_0().truncate().children(word(|| name.clone())).child(name.clone()))
                .child(div().relative().flex_none().w(source).truncate().text_size(SM).text_color(ink).children(word(|| from.clone())).child(from))
                .child(div().flex_none().w(share).children(control))
                .child(div().flex().flex_none().justify_end().w(reset).children(back.map(|(first, at)| {
                    let (of, name) = (of.clone(), name.clone());
                    link(id(format!("reset-{}", of.key))).child("Reset").on_click(cx.listener(move |this, _, _, cx| this.put(&of, &at, first.clone(), name.clone(), false, cx)))
                }))).into_any_element());
        }
        let all = page.parts.iter().filter_map(|p| p.tab.as_ref()).map(|t| woke_ui::parts::tabs::tab(t.name.clone(), t.name.clone())).collect();
        let pick = told(cx, |this, t: SharedString, _, cx| { this.tab = Some(t); this.tab_list.set_offset(point(px(0.), px(0.))); cx.notify() });
        let (list, was) = (self.tab_list.clone(), self.tab_list.offset().y);
        // What slides in from the side of the tab picked.
        let mut page = vec![
            grid().mt(px(6.)).py(px(3.)).body(SM).text_color(DIM).child(div().relative().flex_1().min_w_0().children(word(|| tab.what.clone())).child(tab.what.clone())).child(div().flex_none().w(source).child("Source")).child(div().flex_none().w(share).text_right().whitespace_nowrap().child("% of results")).child(div().flex_none().w(reset)).into_any_element(),
            // The wheel is the list's as long as it moves, then the page's.
            div().placed("tab-list").on_scroll_wheel(move |_, _, cx| if list.offset().y.clamp(-list.max_offset().y, px(0.)) != was { cx.stop_propagation() }).child(div().id("tab-rows").flex().flex_col().max_h(woke_ui::look::tall(320.)).overflow_y_scroll().track_scroll(&self.tab_list).children(rows)).into_any_element(),
        ];
        page.extend(under);
        div().flex().flex_col().flex_none().w_full().max_w(woke_ui::look::wide(CLOSE))
            .child(div().relative().flex().items_center().gap(px(8.)).mt(px(4.)).mb(px(8.)).body(MD).text_color(FG).children(word(|| title.clone())).child(title).children(hint("tabs-hint", &p.hint)).when_some(self.met(&p.title, true), |d, spot| d.bg(ACCENT_SOFT).child(spot.mark())))
            .child(woke_ui::parts::tabs::tabs("tabs", &tab.name, all, woke_ui::look::art(self.poe2), pick, w, cx))
            .children(woke_ui::parts::tabs::pages("tabs", page, w, cx))
    }
    /// "Turn it on?", under the row that asks first.
    fn asks_first(&mut self, cell: &Cell, r: &Row, name: &SharedString, cx: &mut Context<Self>) -> Option<Div> {
        let (question, know) = r.sure.clone().filter(|_| self.sure.as_ref() == Some(&cell.key))?;
        let (yes, at, name) = (cell.clone(), r.at().cloned(), name.clone());
        Some(div().flex().flex_col().gap(px(8.)).mt(px(8.)).px(px(12.)).py(px(10.)).body(SM).bg(PANEL_2).border_1().border_color(Rgba { a: 0.55, ..WARN }).rounded(px(3.)).child(div().label(MD).text_color(WARN).children(word(|| question.clone())).child(question.clone())).child(div().child(words(know.trim_start_matches("- ")).replace("\n• ", "\n")))
            .child(div().flex().justify_end().gap(px(4.)).child(small("sure-no", "Cancel").on_click(cx.listener(|this, _, _, cx| { this.sure = None; cx.notify() })))
                .child(small("sure-yes", "Turn on").on_click(cx.listener(move |this, _, _, cx| { this.sure = None; if let Some(at) = &at { this.put(&yes, at, true.into(), name.clone(), false, cx) } cx.notify() })))))
    }
    /// A row of a part that isn't in the usual columns.
    fn row_as(&mut self, dress: Dress, of: &Cell, r: &Row, docs: &Docs, w: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let see = See { docs, tool: of.tool, poe2: self.poe2 };
        let cell = Cell { key: id(format!("{}.{}", of.key, r.id)), tool: of.tool };
        let off = r.off.as_ref().is_some_and(|f| f(&see));
        let name = r.label.clone();
        let under: SharedString = r.shown.as_ref().map(|f| f(&see)).unwrap_or_default().into();
        let status: SharedString = r.status.as_ref().map(|f| f(&see)).unwrap_or_default().into();
        let set_to = word(|| r.at().map_or(String::new(), |at| format!("= {}", r.says(&see.get(at), &see))));
        let found = self.is_target(&name);
        let row = div().relative().flex().flex_none().children(place(|| format!("row {name}"))).children(set_to).body(MD).text_color(FG).when_some(found, |d, spot| d.bg(ACCENT_SOFT).child(spot.mark()));
        let named = |d: Div| d.relative().children(word(|| name.clone())).child(name.clone());
        if dress == Dress::Close {
            let control = self.control(&cell, r, &name, off, docs, w, cx);
            let words = div().flex().flex_1().min_w_0().overflow_hidden().items_center().gap(px(8.)).whitespace_nowrap().child(named(div().flex_none())).when(!under.is_empty(), |d| d.child(div().min_w_0().truncate().text_size(SM).text_color(FAINT).child(under)));
            return row.items_center().gap(px(8.)).min_h(woke_ui::look::tall(30.)).border_b_1().border_color(LINE_SOFT).child(words).children(control).into_any_element()
        }
        if dress == Dress::Links {
            let act = match &r.control { Control::Buttons(all) => all.first().map(|b| b.act.clone()), _ => None };
            let go = name.clone();
            return row.items_center().gap(px(12.)).py(px(8.)).border_b_1().border_color(LINE)
                .child(div().flex().flex_col().items_start().flex_1().min_w_0().child(div().placed(cell.key.clone()).relative().text_color(ACCENT).cursor_pointer().reach().hover(|s| s.underline()).children(word(|| name.clone())).child(name.clone()).on_click(cx.listener(move |this, _, w, cx| if let Some(act) = &act { this.act(act, go.clone(), &cell, w, cx) })))
                    .child(div().pt(px(2.)).text_size(SM).line_height(relative(1.4)).text_color(DIM).child(under)))
                .when(!status.is_empty(), |d| d.child(div().flex_none().px(px(8.)).border_1().border_color(LINE).body(XS).line_height(woke_ui::look::tall(18.)).text_color(DIM).child(status))).into_any_element()
        }
        if dress == Dress::Line {
            let control = self.control(&cell, r, &name, off, docs, w, cx);
            let beside: Vec<AnyElement> = r.beside.iter().enumerate().filter_map(|(i, b)| self.button(&cell, &name, i, b, &see, cx)).collect();
            return row.w_full().max_w(woke_ui::look::wide(TOOLS)).px(px(8.)).items_center().gap(px(12.)).child(div().flex().flex_1().min_w_0().items_center().gap(px(8.)).child(named(div())).children(hint(id(format!("{}-hint", cell.key)), &r.hint)))
                .children(control).children(beside).into_any_element()
        }
        if dress == Dress::Light {
            let light = r.tag.as_ref().map_or(FAINT, |f| f(&see));
            let control = self.control(&cell, r, &name, off, docs, w, cx);
            // Its name works the switch too.
            let set = r.at().map(|at| (self.sets(&cell, at, &name, false, cx), !see.on(at)));
            return row.items_center().gap(px(8.)).w_full().px(px(8.)).child(div().flex_none().size(px(10.)).rounded_full().bg(light))
                .child(div().relative().flex_1().min_w_0().children(word(|| under.clone())).child(under)).children(control)
                .child(named(div()).id("name").flex_none().cursor_pointer().on_click(move |_, w, cx| if let Some((set, to)) = &set { set((*to).into(), w, cx) })).into_any_element()
        }
        if let Control::Chips { at, picks, .. } = &r.control {
            let (now, set) = (see.get(at), self.sets(&cell, at, &name, false, cx));
            return row.flex_wrap().px(px(12.)).pb(px(10.)).children(picks(&see).into_iter().enumerate().map(|(i, (v, label))| {
                let (lit, set) = (same(&v, &now), set.clone());
                woke_ui::widgets::choice(id(format!("{}-{i}", cell.key)), lit).reach().children(word(|| label.clone())).child(label).on_click(move |_, w, cx| if !lit { set(v.clone(), w, cx) })
            })).into_any_element()
        }
        // What is there without a switch: its light stands where a switch would.
        let light = |on: bool| div().flex_none().size(px(8.)).rounded_full().bg(if on { UP } else { FAINT });
        let service = matches!(r.control, Control::Note);
        let first = if service { light(status == "On").into_any_element() } else { self.control(&cell, r, &name, off, docs, w, cx).unwrap_or_else(|| div().into_any_element()) };
        let last = div().relative().flex().flex_none().items_center().gap(px(4.)).children(word(|| status.clone()));
        let tagged = r.tag.as_ref().filter(|_| !status.is_empty()).map(|f| f(&see));
        let last = if status.is_empty() || tagged.is_some() { div() } else if self.in_setup {
            last.children(status.split(" · ").map(|need| {
                let (ink, line) = match need { "poe.ninja" => (INFO, Rgba { a: 0.35, ..INFO }), "Client.txt" => (CORRUPT, Rgba { a: 0.35, ..CORRUPT }), "OCR" => (WARN, Rgba { a: 0.4, ..WARN }), _ => (DIM, LINE_STRONG) };
                div().px(px(6.)).border_1().border_color(line).bg(ca(0, 0.5)).body(XS).line_height(woke_ui::look::tall(15.)).text_color(ink).child(need.to_string())
            }))
        } else {
            let last = last.gap(px(5.)).body(XS).text_color(DIM);
            if service { last.child(status.clone()) } else {
                let ink = match &*status { "Running" | "On" => UP, "Off" => FAINT, _ => WARN };
                last.child(div().size(px(7.)).rounded_full().bg(ink)).child(status.clone())
            }
        };
        let ask = self.asks_first(&cell, r, &name, cx);
        let line = div().flex().items_center().gap(px(10.)).w_full()
            .child(div().flex().flex_none().justify_center().w(woke_ui::look::tall(34.)).when(!service, |d| d.justify_start()).child(first))
            .child(div().flex().flex_col().flex_1().min_w_0().child(div().flex().items_center().gap(px(8.)).child(named(div()).when(!service, |d| d.text_color(c(0xe7d3a8))))
                .children(tagged.map(|ink| div().relative().flex_none().px(px(5.)).border_1().border_color(ink).rounded(px(2.)).body(XS).line_height(woke_ui::look::tall(14.)).text_color(ink).children(word(|| status.clone())).child(status.clone())))).when(!under.is_empty(), |d| d.child(div().relative().truncate().text_size(SM).text_color(DIM).children(word(|| under.clone())).child(under)))).child(last);
        row.flex_col().px(px(12.)).py(px(6.)).border_b_1().border_color(ca(0x3d3121, 0.6)).child(line).children(ask).into_any_element()
    }
    /// `cell`: of the block, or of an entry in a list.
    pub(super) fn row(&mut self, of: &Cell, r: &Row, docs: &Docs, w: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let see = See { docs, tool: of.tool, poe2: self.poe2 };
        let cell = Cell { key: id(format!("{}.{}", of.key, r.id)), tool: of.tool };
        let off = r.off.as_ref().is_some_and(|f| f(&see));
        let name = if r.label.is_empty() { r.id.clone() } else { r.label.clone() };
        let back = r.changed(&see).filter(|_| !off).and_then(|first| {
            let at = r.at()?.clone();
            let says = if first.is_null() { "none".into() } else { r.says(&first, &see) };
            let (cell, name) = (cell.clone(), name.clone());
            Some(Back { says: if says.is_empty() { "empty".into() } else { says }, act: told(cx, move |this, (), _, cx| this.put(&cell, &at, first.clone(), name.clone(), false, cx)) })
        });
        let shown = r.shown.as_ref().map(|f| f(&see)).filter(|t| !t.is_empty());
        let tells = r.tells.as_ref().map(|f| f(&see));
        let options = !self.in_setup;
        let quiet = options && matches!(r.control, Control::Note) && r.status.is_none() && r.beside.is_empty() && shown.is_none() && (!r.hint.is_empty() || r.label.ends_with('.'));
        // Its words in the left two fifths, the control beside them.
        let empty = r.label.is_empty() || matches!(r.control, Control::Note) && r.beside.is_empty() && r.status.is_none();
        let help = tells.as_deref().unwrap_or(&r.hint);
        // What explains a setting waits over its name; one that only explains keeps its coin.
        let coin = if options && !empty { None } else { hint(id(format!("{}-hint", cell.key)), help).map(|h| div().flex_none().child(h)) };
        let over = (options && !empty && !help.is_empty()).then(|| help.to_string());
        let before = match &r.art {
            Some((picture, line)) => { let pic = |size: f32| picture.as_ref().map(|p| woke_ui::widgets::item_picture(p, size)); Some(if line.is_some() { div().flex().flex_none().items_center().gap(px(5.)).child(div().w(px(3.)).h(woke_ui::look::tall(22.)).when_some(*line, |d, ink| d.bg(ink))).child(div().size(px(20.)).children(pic(20.))) } else { signed(div().size(px(17.)).children(pic(17.))) }) }
            None => r.sign.map(|s| signed(icon(s, px(12.)).text_color(c(0xb08d4c)))).or_else(|| (options && self.signs && !r.label.is_empty()).then(|| signed(div()))),
        };
        let words_of = div().id(id(format!("{}-name", cell.key))).flex().items_center().gap(px(8.)).min_w_0().children(before)
            .children(word(|| r.label.clone())).child(div().min_w_0().child(words(&r.label))).children(coin);
        let words_of = match over { Some(t) => words_of.child(div().placed(id(format!("{}-hint", cell.key))).absolute().inset_0().tooltip(woke_ui::widgets::help_tip(t))).relative().hover(|s| s.text_color(GOLD_HI)), None => words_of };
        let label = div().relative().flex().flex_wrap().items_center().gap(px(8.)).when(options, |d| d.text_size(LG).line_height(relative(1.33)).text_color(FG)).when(quiet, |d| d.text_size(SM).text_color(DIM))
            // A long name breaks and keeps its ? beside it, not on a line of its own.
            .child(words_of)
            .when(r.restart, |d| d.child(div().flex_none().px(px(6.)).border_1().border_color(WARN).rounded(px(2.)).body(XS).line_height(woke_ui::look::tall(16.)).text_color(WARN).child("Restart to Apply")));
        let narrow = options && self.narrow;
        let shown = shown.map(|t| { let t = words(&t).replace("\n• ", if options { " " } else { "\n• " }); div().relative().mt(px(2.)).body(SM).line_height(relative(1.4)).text_color(DIM).children(word(|| t.clone())).child(t) });
        // In a card it stands under both, as wide as the card.
        let (shown, below) = if narrow && !r.label.is_empty() { (None, shown.map(|d| d.when(self.signs, |d| d.pl(px(25.))))) } else { (shown, None) };
        let left = div().flex().flex_col().min_w_0().when(!r.wide, |d| d.flex_1()).when(!r.label.is_empty(), |d| d.child(label))
            .children(shown);
        let status = r.status.as_ref().map(|f| f(&see)).filter(|t| !t.is_empty()).map(|t| {
            let d = div().relative().flex_none().text_color(DIM).children(word(|| t.clone()));
            // In a box of its colour, ticked when it's good.
            match &r.tag { None => d.child(t), Some(ink) => { let ink = ink(&see); d.flex().items_center().gap(px(4.)).px(px(8.)).border_1().border_color(ink).rounded(px(2.)).body(XS).line_height(woke_ui::look::tall(18.)).text_color(ink).when(ink == UP && t.starts_with("Up to date"), |d| d.child(icon('\u{f00c}', XS))).child(t) } }
        });
        let beside: Vec<AnyElement> = r.beside.iter().enumerate().filter_map(|(i, b)| self.button(&cell, &name, i, b, &see, cx)).collect();
        let control = self.control(&cell, r, &name, off, docs, w, cx);
        let ask = self.asks_first(&cell, r, &name, cx);
        // Without words of its own it starts where they would.
        let bare = r.label.is_empty() && r.shown.is_none() && !matches!(r.control, Control::Buttons(_)) || matches!(r.control, Control::Own(_));
        let right = div().flex().items_center().gap(px(8.)).children(r.before.as_ref().map(|f| f(&see)).filter(|t| !t.is_empty()).map(|t| { div().relative().flex_none().num(MD).text_color(FG).children(word(|| t.clone())).child(t) })).children(status).children(control).children(beside);
        // Beside each other in columns a number box keeps its size, words to type in give way.
        let slim = self.slim && !matches!(r.control, Control::Text { .. });
        let line = if narrow && !slim && !r.wide && !bare {
            // At the card's edge, or under the name where they don't both fit.
            div().flex().flex_wrap().items_center().gap_x(px(12.)).gap_y(px(4.)).w_full().when(!r.label.is_empty() || r.shown.is_some(), |d| d.child(left.flex_none().max_w_full()))
                .when(!empty || !matches!(r.control, Control::Note), |d| d.child(right.flex_none().max_w_full().ml_auto().flex_wrap().justify_end()))
        } else if options && !r.wide && !bare {
            div().flex().items_center().gap(px(12.)).w_full().when(!r.label.is_empty() || r.shown.is_some(), |d| d.child(if empty { left } else if slim { left.min_w_0() } else { left.flex_none().w(relative(0.4)) })).when(!empty || !matches!(r.control, Control::Note), |d| d.child(if slim { right.flex_none() } else { right.flex_1().min_w_0().flex_wrap() }))
        } else if r.wide || bare { div().flex().flex_col().gap(px(8.)).w_full().when(!bare || !options, |d| d.child(left)).child(right.w_full().flex_wrap()) } else { div().flex().items_center().gap(px(16.)).w_full().child(left).child(right.flex_none().max_w(relative(0.62)).flex_wrap().justify_end()) };
        // For a test: what it is set to.
        let set_to = word(|| r.at().map_or(String::new(), |at| format!("= {}", r.says(&see.get(at), &see))));
        frame(self, &cell, &name, back, off, !options).flex_col().children(set_to).child(line).children(below).children(ask).into_any_element()
    }
    fn button(&mut self, cell: &Cell, label: &SharedString, i: usize, b: &Button, see: &See, cx: &mut Context<Self>) -> Option<AnyElement> {
        if b.when.as_ref().is_some_and(|f| !f(see)) { return None }
        let key = id(format!("{}-b{i}", cell.key));
        let (off, asks) = (b.off.as_ref().is_some_and(|f| f(see)), self.sure.as_ref() == Some(&key));
        let says = b.sure.clone().filter(|_| asks).unwrap_or(b.words.clone());
        let (act, sure, cell) = (b.act.clone(), b.sure.is_some(), cell.clone());
        let what: SharedString = if matches!(act, Do::Change(..)) { b.words.clone() } else { label.clone() };
        let face = if b.quiet { ghost(key.clone()) } else { button(key.clone()).reach() };
        let face = face.children(b.sign.map(|s| if s == woke_ui::signs::DISCORD { woke_ui::signs::discord_in_text(woke_ui::look::tall(12.5)).into_any_element() } else { icon(s, XS).into_any_element() })).children(word(|| says.clone())).when(!says.is_empty(), |d| d.child(says)).when(!b.says.is_empty(), |d| d.tooltip(tip(b.says.clone())));
        Some(face.when(off, |b| b.opacity(0.45).cursor_default()).when(!off, |b| b.on_click(cx.listener(move |this, _, w, cx| {
            if sure && !asks { this.sure = Some(key.clone()); return cx.notify() }
            this.sure = None;
            this.act(&act, what.clone(), &cell, w, cx);
        }))).into_any_element())
    }
    /// A window of Windows to pick what goes there. No `file`: a folder.
    pub(super) fn browse(&mut self, cell: &Cell, at: &Place, name: &SharedString, file: Option<&'static [&'static str]>, start: &str, op: &'static str) {
        // One count for all windows: the answer of one never goes to another.
        static ASKED: AtomicU32 = AtomicU32::new(0);
        let number = ASKED.fetch_add(1, Relaxed) + 1;
        self.picking = Some(Picking { number, cell: cell.clone(), at: at.clone(), label: name.clone() });
        self.feature.act(Ask::Browse(number, op, json!({ "kind": if file.is_some() { "file" } else { "dir" }, "defaultPath": (!start.is_empty()).then_some(start), "extensions": file })));
    }
    /// What writes that place.
    fn sets(&self, cell: &Cell, at: &Place, name: &SharedString, flows: bool, cx: &Context<Self>) -> On<Value> {
        let (cell, at, name) = (cell.clone(), at.clone(), name.clone());
        told(cx, move |this, v, _, cx| this.put(&cell, &at, v, name.clone(), flows, cx))
    }
    fn hands(&self, cell: &Cell, cx: &Context<Self>) -> Hands {
        let (me, a) = (cx.weak_entity(), cell.clone());
        let (me2, b) = (me.clone(), cell.clone());
        Hands {
            popups: self.at.popups.clone(),
            set: Rc::new(move |at, v, label, _, cx| { let _ = me.update(cx, |this, cx| this.put(&a, at, v, SharedString::from(label.to_string()), true, cx)); }),
            act: Rc::new(move |what, label, w, cx| { let _ = me2.update(cx, |this, cx| this.act(&what, SharedString::from(label.to_string()), &b, w, cx)); }),
        }
    }
    fn control(&mut self, cell: &Cell, r: &Row, name: &SharedString, off: bool, docs: &Docs, w: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let see = See { docs, tool: cell.tool, poe2: self.poe2 };
        let key = cell.key.clone();
        let (popups, options) = (self.at.popups.clone(), !self.in_setup);
        Some(match &r.control {
            Control::Switch(at) => {
                let (is, sure, mine) = (see.on(at), r.sure.is_some(), key.clone());
                let set = self.sets(cell, at, name, false, cx);
                check(key, is).when(!off, |d| d.reach().on_click(cx.listener(move |this, _, w, cx| if sure && !is { this.sure = Some(mine.clone()); cx.notify() } else { let set = set.clone(); w.defer(cx, move |w, cx| set((!is).into(), w, cx)) }))).into_any_element()
            }
            Control::Switches(all) => div().flex().children(all.iter().enumerate().map(|(i, (at, grey))| {
                let (is, grey, set) = (see.on(at), grey.as_ref().is_some_and(|f| f(&see)), self.sets(cell, at, name, false, cx));
                div().flex().w(woke_ui::look::wide(64.)).child(check(id(format!("{key}-{i}")), is).when(grey, |d| d.opacity(0.4).cursor_default()).when(!grey, |d| d.reach().on_click(move |_, w, cx| set((!is).into(), w, cx))))
            })).into_any_element(),
            Control::Pick { at, picks, side } => {
                let (now, all, set) = (see.get(at), picks(&see), self.sets(cell, at, name, false, cx));
                if !side {
                    let now = all.iter().find(|p| same(&p.0, &now)).map_or(now, |p| p.0.clone());
                    let set = if off { on(|_, _: &mut Window, _: &mut App| {}) } else { set };
                    return Some(choose(key, &now, all, &popups, set).when(options, |d| d.min_w(woke_ui::look::wide(160.)).justify_between()).into_any_element())
                }
                let lit = all.iter().position(|p| same(&p.0, &now)).unwrap_or(usize::MAX);
                let parts: Vec<_> = all.iter().enumerate().map(|(i, p)| (i, p.1.clone(), "".into(), !off)).collect();
                if !r.signs.is_empty() {
                    let parts: Vec<_> = parts.into_iter().zip(r.signs).map(|((i, label, _, _), sign)| (i, label, Some(*sign), if &*all[i].1 == "Off" { DOWN } else { GOLD_HI })).collect();
                    return Some(segmented(key, lit, &parts, on(move |i: usize, w, cx| if let Some(p) = all.get(i) { set(p.0.clone(), w, cx) })).into_any_element())
                }
                segmented_some(key, lit, parts, on(move |i: usize, w, cx| if let Some(p) = all.get(i) { set(p.0.clone(), w, cx) })).into_any_element()
            }
            Control::Cards { at, picks, picture, columns, says } => {
                let (now, set) = (see.get(at), self.sets(cell, at, name, false, cx));
                if options && *columns > 0 {
                    // Each in a bag slot, the picked one lit like an item that is.
                    let all: Vec<_> = picks(&see).into_iter().enumerate().map(|(i, (v, label))| {
                        let (lit, set, art, under) = (same(&v, &now), set.clone(), picture(&v, &see, cx), says.as_ref().map(|f| f(&v)));
                        div().placed(id(format!("{key}-{i}"))).relative().flex().min_w_0().items_center().gap(px(12.)).p(px(8.)).bg(ca(0, 0.55)).border_1().body(MD).line_height(relative(1.3)).cursor_pointer().reach()
                            .map(|d| if says.is_none() { let edge = if lit { ACCENT } else { LINE }; d.bg(PANEL_2).rounded(px(3.)).border_color(edge).when(lit, |d| d.border_2().p(px(7.))).when(!lit, |d| d.hover(|s| s.border_color(LINE_STRONG))) } else if lit { d.border_color(c(0xa8834c)).shadow(vec![shadow(0., 0., 0., 1., c(0), true), shadow(0., 0., 14., 0., ca(0xa8834c, 0.35), true)]) } else { d.border_color(c(0x3d3121)).shadow(vec![shadow(0., 0., 0., 1., c(0), true), shadow(0., 2., 5., 0., ca(0, 0.75), true)]).hover(|s| s.border_color(c(0x6b5434))) })
                            .child(art).child(div().flex().flex_col().min_w_0().children(word(|| label.clone())).child(label).children(under.filter(|u| !u.is_empty()).map(|u| div().text_size(SM).text_color(DIM).child(u))))
                            .on_click(move |_, w, cx| if !lit { set(v.clone(), w, cx) })
                    }).collect();
                    // As many beside each other as fit: a name keeps room beside its picture.
                    // A hair less than their part: three thirds can add up to more than the whole, and the last would wrap.
                    let (n, least) = (f32::from(*columns), woke_ui::look::wide(150.));
                    let all = all.into_iter().map(|one| div().flex().w(relative(1. / n - 0.001)).min_w(least).pr(px(8.)).pb(px(8.)).child(one.flex_1()));
                    return Some(div().flex().w_full().child(div().flex().flex_1().min_w_0().flex_wrap().mr(px(-8.)).children(all)).into_any_element())
                }
                if options {
                    let all: Vec<_> = picks(&see).into_iter().enumerate().map(|(i, (v, label))| {
                        let (lit, set, art) = (same(&v, &now), set.clone(), picture(&v, &see, cx));
                        chip_button(id(format!("{key}-{i}")), lit).relative().gap(px(6.)).child(art).children(word(|| label.clone())).child(label).on_click(move |_, w, cx| if !lit { set(v.clone(), w, cx) })
                    }).collect();
                    return Some(div().flex().flex_wrap().gap(px(4.)).children(all).into_any_element())
                }
                let all: Vec<_> = picks(&see).into_iter().enumerate().map(|(i, (v, label))| {
                    let (lit, set, art) = (same(&v, &now), set.clone(), picture(&v, &see, cx));
                    div().placed(id(format!("{key}-{i}"))).relative().flex().flex_none().items_center().gap(px(8.)).px(px(10.)).py(px(6.)).border_1().rounded(px(2.)).label(MD).cursor_pointer().reach()
                        .map(|d| if lit { d.border_color(FRAME_LIT).bg(CHIP_ON).text_color(GOLD_HI) } else { d.border_color(CHIP_LINE).bg(CHIP_GROUND).text_color(DIM) }).hover(|s| s.border_color(FRAME_HI).text_color(GOLD_HI))
                        .child(art).children(word(|| label.clone())).child(label).on_click(move |_, w, cx| if !lit { set(v.clone(), w, cx) })
                }).collect();
                div().flex().flex_wrap().gap(px(8.)).children(all).into_any_element()
            }
            Control::Chips { at, picks, own } => self.chips(cell, at, picks(&see), own.as_ref(), &see.get(at), name, w, cx),
            Control::Many { at, picks } => {
                let now: Vec<Value> = see.get(at).as_array().cloned().unwrap_or_default();
                div().flex().flex_wrap().when(!options && !r.label.is_empty() && !r.wide, |d| d.justify_end()).gap(px(6.)).children(picks(&see).into_iter().enumerate().map(|(i, (v, label))| {
                    let (lit, set, now) = (now.contains(&v), self.sets(cell, at, name, false, cx), now.clone());
                    chip_button(id(format!("{key}-{i}")), lit).relative().children(word(|| label.clone())).child(label).on_click(move |_, w, cx| {
                        let mut next = now.clone();
                        if lit { next.retain(|x| *x != v) } else { next.push(v.clone()) }
                        set(next.into(), w, cx)
                    })
                })).into_any_element()
            }
            Control::Slider { at, from, to, step, unit, late } => {
                let (v, set) = (see.get(at).as_f64().unwrap_or(*from), self.sets(cell, at, name, true, cx));
                let done = { let set = set.clone(); on(move |n: f64, w: &mut Window, cx: &mut App| set(woke_options::num(n), w, cx)) };
                let (now, el) = slider(key.clone(), v, Range { min: *from, max: *to, step: *step }, off, done, w, cx);
                // Seen as it moves; one that moves what is under the mouse waits until it's let go.
                let sent = w.use_keyed_state(id(format!("{key}-sent")), cx, |_, _| v);
                if now != v && !late && *sent.read(cx) != now { sent.update(cx, |s, _| *s = now); w.defer(cx, move |w, cx| set(woke_options::num(now), w, cx)) }
                let says = format!("{}{unit}", woke_ui::text_input::show_number((now * 10.).round() / 10.));
                // What it is stands before it, as the game has it.
                if options { return Some(div().relative().flex().items_center().gap(px(8.)).children(word(|| format!("{from} to {to}"))).child(div().relative().flex_none().min_w(woke_ui::look::wide(34.)).num(MD).text_color(DIM).children(word(|| says.clone())).child(says)).child(div().flex().w(woke_ui::look::wide(192.)).child(el)).into_any_element()) }
                div().relative().flex().items_center().gap(px(10.)).w(woke_ui::look::wide(230.)).children(word(|| format!("{from} to {to}"))).child(el).child(div().relative().flex_none().w(woke_ui::look::wide(42.)).text_right().num(MD).children(word(|| says.clone())).child(says)).into_any_element()
            }
            Control::Number { at, from, to, unit, clears, placeholder } => {
                let now = see.get(at);
                let (set, from, to) = (self.sets(cell, at, name, true, cx), *from, *to);
                let unit = match unit { Unit::Is(u) => u.to_string(), Unit::Now(f) => f(&see) };
                let field = if *clears {
                    let (now, set) = (woke_ui::steps::Steps::within(from, to).at(now.as_f64()), on(move |n: Option<f64>, w: &mut Window, cx: &mut App| match n {
                        None => set(Value::Null, w, cx),
                        Some(n) if n >= from && n <= to => set(woke_options::num(n), w, cx),
                        _ => w.refresh(),
                    }));
                    if self.sums {
                        let (field, focused) = number_field(key, now, placeholder.clone(), set, w, cx);
                        field.update(cx, |f, _| { f.set_align(gpui::TextAlign::Right); f.set_colour(FG) });
                        return Some(well(focused).flex().items_center().w_full().h(woke_ui::look::tall(22.)).px(px(4.)).child(div().flex_1().min_w_0().child(field)).into_any_element())
                    }
                    maybe_number(key, now, placeholder.clone(), 72., set, w, cx)
                } else { number_box(key, woke_ui::steps::Steps::within(from, to).at(now.as_f64().unwrap_or(0.)), 64., on(move |n: f64, w, cx| if n >= from && n <= to { set(woke_options::num(n), w, cx) } else { w.refresh() }), w, cx) };
                div().flex().flex_none().items_center().gap(px(6.)).child(field).when(!unit.is_empty(), |d| d.child(div().text_color(DIM).child(unit))).into_any_element()
            }
            Control::Text { at, placeholder, stands, wrong, whole } => {
                let placeholder = stands.as_ref().map(|f| f(&see)).filter(|t| !t.is_empty()).map_or_else(|| placeholder.clone(), SharedString::from);
                let (now, set) = (see.get(at), self.sets(cell, at, name, true, cx));
                let (bad, width) = (wrong.as_ref().and_then(|f| f(text(&now))), if r.wide { 1000. } else if options { 216. } else { 260. });
                let set = on(move |t: String, w: &mut Window, cx: &mut App| set(t.into(), w, cx));
                div().flex().flex_col().gap(px(4.)).max_w_full().child(if *whole { whole_text_box(key, text(&now), placeholder.clone(), width, bad.is_some(), set, w, cx) } else { text_box(key, text(&now), placeholder.clone(), width, bad.is_some(), set, w, cx) })
                    .children(bad.map(|b| div().relative().body(SM).text_color(DOWN).children(word(|| b.clone())).child(b))).into_any_element()
            }
            Control::Lines { at, placeholder } => {
                let (now, set) = (see.get(at), self.sets(cell, at, name, true, cx));
                lines_box(key, text(&now), placeholder.clone(), on(move |t: String, w, cx| set(t.into(), w, cx)), w, cx).into_any_element()
            }
            Control::Path { at, file, placeholder, empty } => {
                let now = see.get(at);
                let path = text(&now).to_string();
                if !path.is_empty() && self.paths.insert(path.clone()) { self.feature.act(Ask::Path(path.clone())) }
                let there = match &docs.facts["paths"][&path] {
                    _ if path.is_empty() => There::Empty((*empty).into()),
                    Value::Null => There::Unknown,
                    v if v["exists"] != true => There::No("Not found"),
                    v if (v["isDir"] == true) != file.is_none() => There::No(if file.is_none() { "Not a folder" } else { "Not a file" }),
                    _ => There::Found,
                };
                let set = self.sets(cell, at, name, false, cx);
                let (cell, at, name, file, start) = (cell.clone(), at.clone(), name.clone(), *file, path.clone());
                let browse = told(cx, move |this, (), _, _| this.browse(&cell, &at, &name, file, &start, "browse-path"));
                path_box(key, &path, placeholder.clone(), there, on(move |t: String, w, cx| set(if t.is_empty() { Value::Null } else { t.into() }, w, cx)), browse, w, cx).flex_1().into_any_element()
            }
            Control::Key { at, keep, held } => {
                let (now, set) = (see.get(at), self.sets(cell, at, name, false, cx));
                hotkey(key, now.as_str(), Rules { required: *keep, alone: held.is_some(), bad: false }, on(move |k: Option<String>, w, cx| set(k.map_or(Value::Null, Value::from), w, cx)), w, cx).into_any_element()
            }
            Control::Colour(at) => {
                let now = see.get(at);
                let rgb = ink::from_hex(text(&now)).unwrap_or([0.; 3]);
                let (spot, set, moved) = (Spot::default(), self.sets(cell, at, name, true, cx), self.sets(cell, at, name, true, cx));
                let hex = ink::hex(rgb);
                if options { return Some(div().flex().items_center().gap(px(8.)).child(div().num(MD).text_color(DIM).child(hex.clone())).child(div().placed(key.clone()).relative().w(px(34.)).h(px(22.)).p(px(3.)).border_1().border_color(LINE_STRONG).rounded(px(2.)).cursor_pointer().reach().child(spot.mark()).child(ink::swatch(crate::says::hex(&now), None)).children(word(|| hex.clone()))
                    .on_click(ink::opens(&spot, &popups, format!("{key}-ink"), rgb, on(move |c, w, cx| moved(ink::hex(c).into(), w, cx)), on(move |c, w, cx| set(ink::hex(c).into(), w, cx))))).into_any_element()) }
                div().placed(key.clone()).relative().flex().items_center().gap(px(8.)).h(woke_ui::look::tall(24.)).px(px(6.)).bg(PANEL_2).border_1().border_color(LINE).rounded(px(2.)).num(SM).cursor_pointer().reach().hover(|s| s.border_color(LINE_STRONG)).child(spot.mark())
                    .child(div().size(px(14.)).border_1().border_color(LINE_STRONG).child(ink::swatch(crate::says::hex(&now), None))).child(hex)
                    .on_click(ink::opens(&spot, &popups, format!("{key}-ink"), rgb, on(move |c, w, cx| moved(ink::hex(c).into(), w, cx)), on(move |c, w, cx| set(ink::hex(c).into(), w, cx)))).into_any_element()
            }
            Control::Buttons(all) => { let all: Vec<AnyElement> = all.iter().enumerate().filter_map(|(i, b)| self.button(&Cell { key: id(format!("{key}-c")), tool: cell.tool }, name, i, b, &see, cx)).collect(); div().flex().flex_wrap().when(!options, |d| d.justify_end()).gap(px(8.)).children(all).into_any_element() }
            Control::Note => return None,
            Control::Block(f) => {
                let t = f(&see);
                let copy = t.clone();
                let scroll = id(format!("{key}-text"));
                // A log's newest lines are its last.
                let last = |t: &str| t.chars().rev().take(8000).collect::<Vec<_>>().into_iter().rev().collect::<String>();
                div().relative().flex().flex_col().gap(px(6.)).w_full().children(word(|| format!("text {}", last(&t)))).child(div().id(scroll).max_h(px(320.)).overflow_y_scroll().p(px(8.)).bg(WELL).border_1().border_color(WELL_LINE).rounded(px(2.)).num(SM).line_height(px(17.)).text_color(DIM).child(if t.is_empty() { "Nothing yet.".into() } else { t }))
                    .child(div().flex().child(small(id(format!("{key}-copy")), "Copy").on_click(cx.listener(move |_, _, _, cx| { cx.emit(copied(&copy, cx)) })))).into_any_element()
            }
            Control::List(l) => self.list(cell, l, name, docs, w, cx),
            Control::Own(f) => { let hands = self.hands(cell, cx); let f = f.clone(); f(&see, &hands, w, cx) }
        })
    }
    #[allow(clippy::too_many_arguments)]
    fn chips(&mut self, cell: &Cell, at: &Place, all: Vec<(Value, SharedString)>, own: Option<&[&'static str; 3]>, now: &Value, name: &SharedString, w: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let (key, set) = (cell.key.clone(), self.sets(cell, at, name, false, cx));
        let typed = own.is_some() && !text(now).is_empty() && !all.iter().any(|p| same(&p.0, now));
        let writing = id(format!("{key}-own"));
        let open = self.open.contains(&writing);
        let plates = self.in_setup;
        let face = move |id: SharedString, lit: bool| if plates { woke_ui::widgets::choice(id, lit).px(px(26.)).when(!lit, |d| d.opacity(0.8)).reach() } else { chip_button(id, lit).relative() };
        let mut out = div().flex().flex_wrap().items_center().gap(px(if plates { 8. } else { 6. })).when(!plates && own.is_some(), |d| d.flex_1().justify_end()).children(all.into_iter().enumerate().map(|(i, (v, label))| {
            let (lit, set) = (same(&v, now), set.clone());
            face(id(format!("{key}-{i}")), lit).children(word(|| label.clone())).child(label).on_click(move |_, w, cx| if !lit { set(v.clone(), w, cx) })
        }));
        if let Some([chip, like, what]) = own {
            let shown = if typed { SharedString::from(text(now).to_string()) } else { (*chip).into() };
            let k = writing.clone();
            out = out.child(face(id(format!("{key}-type")), typed).child(div().mr(px(4.)).opacity(0.8).child(icon(if typed { '\u{f023}' } else { '\u{f067}' }, XS))).children(word(|| shown.clone())).child(shown).tooltip(tip(*what)).on_click(cx.listener(move |this, _, _, cx| { if !this.open.remove(&k) { this.open.insert(k.clone()); } cx.notify() })));
            if open {
                let set = set.clone();
                out = out.child(whole_box(writing, if typed { text(now) } else { "" }, *like, 220., on(move |t: String, w, cx| { let t = t.trim().to_string(); if !t.is_empty() { set(t.into(), w, cx) } }), w, cx));
            }
        }
        out.into_any_element()
    }

    // ---- lists ----

    /// One edit of the whole list as it is then.
    fn edit_list(&mut self, cell: &Cell, l: &Rc<List>, label: SharedString, f: impl Fn(&mut Vec<Value>, &mut Vec<Value>), gone: bool, cx: &mut Context<Self>) {
        let l = l.clone();
        self.change(l.at.doc, cell.tool, label, None, &|root, a| {
            let mut now = l.at.read(root, a).as_array().cloned().unwrap_or_default();
            // Those put in, or taken out.
            let mut which = vec![];
            f(&mut now, &mut which);
            l.at.write(root, now.into(), a);
            if let Some(also) = if gone { &l.gone } else { &l.came } { for e in &which { also(root, e) } }
        }, cx);
    }
    fn list(&mut self, cell: &Cell, l: &Rc<List>, name: &SharedString, docs: &Docs, w: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let see = See { docs, tool: cell.tool, poe2: self.poe2 };
        let all = see.get(&l.at).as_array().cloned().unwrap_or_default();
        let entry_key = |which: Which| id(format!("{}.{}", cell.key, match which { Which::Id(n) => format!("i{n}"), Which::Nth(n) => format!("n{n}") }));
        let count = all.len();
        // An entry's rows have no signs.
        self.signs = false;
        let mut out = div().flex().flex_col().w_full();
        for (i, e) in all.iter().enumerate() {
            let which = Which::of(e, i);
            let key = entry_key(which);
            let open = self.open.contains(&key);
            let called: SharedString = (l.name)(e).into();
            let k = key.clone();
            let mv = |this: &Self, by: isize, cx: &mut Context<Self>| {
                let _ = this;
                let (l, cell, called) = (l.clone(), cell.clone(), called.clone());
                let to = i as isize + by;
                let ok = to >= 0 && (to as usize) < count;
                icon_button(id(format!("{key}-{}", if by < 0 { "up" } else { "down" })), if by < 0 { '\u{f062}' } else { '\u{f063}' }, if by < 0 { "Move Up" } else { "Move Down" }).when(!ok, |b| b.opacity(0.3).cursor_default())
                    .on_click(cx.listener(move |this, _, _, cx| { cx.stop_propagation(); if ok { this.edit_list(&cell, &l, called.clone(), |now, _| if let Some(at) = which.find(now) { let to = at as isize + by; if to >= 0 && (to as usize) < now.len() { now.swap(at, to as usize) } }, true, cx) } }))
            };
            let mut buttons: Vec<AnyElement> = vec![];
            if l.ordered { buttons.push(mv(self, -1, cx).into_any_element()); buttons.push(mv(self, 1, cx).into_any_element()) }
            if l.new.is_some() || l.share.is_some() {
                let (l, cell, called) = (l.clone(), cell.clone(), called.clone());
                buttons.push(icon_button(id(format!("{key}-remove")), '\u{f1f8}', "Remove").on_click(cx.listener(move |this, _, _, cx| {
                    cx.stop_propagation();
                    this.edit_list(&cell, &l, called.clone(), |now, gone| if let Some(at) = which.find(now) { gone.push(now.remove(at)) }, true, cx);
                })).into_any_element());
            }
            out = out.child(div().placed(key.clone()).relative().flex().items_center().gap(px(8.)).min_h(woke_ui::look::row_height()).px(px(8.)).border_b_1().border_color(LINE_SOFT).cursor_pointer().reach().hover(|s| s.bg(ACCENT_SOFT))
                .child(div().w(px(10.)).child(icon(if open { '\u{f0d7}' } else { '\u{f0da}' }, XS).text_color(DIM))).child(div().relative().flex_1().min_w_0().truncate().children(word(|| called.clone())).child(called.clone()))
                // Its keys show while it's folded too.
                .children(["hotkey", "hotkeyOverlay", "hotkeyExternal"].iter().map(|k| text(&e[*k])).filter(|k| !k.is_empty()).map(woke_ui::parts::bits::keys)).children(buttons)
                .on_click(cx.listener(move |this, _, _, cx| { if !this.open.remove(&k) { this.open.insert(k.clone()); } cx.notify() })));
            if !open { continue }
            let inside = Cell { key, tool: cell.tool };
            let rows: Vec<AnyElement> = (l.rows)(&At::new(&l.at, which)).iter().filter(|r| r.here(&see)).map(|r| self.row(&inside, r, docs, w, cx)).collect();
            out = out.child(div().flex().flex_col().pl(px(32.)).pr(px(8.)).pb(px(8.)).bg(ca(0, 0.25)).children(rows));
        }
        if all.is_empty() { out = out.child(empty_with(Some(sign('\u{f03a}')), "Nothing in it yet.", vec![])) }
        let mut foot = div().flex().gap(px(8.)).pt(px(8.));
        if let Some(new) = l.new.clone() {
            let (l, cell) = (l.clone(), cell.clone());
            foot = foot.child(small(id(format!("{}-add", cell.key)), l.add.clone()).on_click(cx.listener(move |this, _, _, cx| {
                let docs = this.docs();
                let made = new(See { docs: &docs, tool: cell.tool, poe2: this.poe2 }.get(&l.at).as_array().map_or(&[], |a| a), &See { docs: &docs, tool: cell.tool, poe2: this.poe2 });
                let at = See { docs: &docs, tool: cell.tool, poe2: this.poe2 }.get(&l.at).as_array().map_or(0, Vec::len);
                this.edit_list(&cell, &l, l.add.clone(), |now, came| { now.push(made.clone()); came.push(made.clone()) }, false, cx);
                // Open, to be filled in.
                this.open.insert(id(format!("{}.{}", cell.key, match Which::of(&made, at) { Which::Id(n) => format!("i{n}"), Which::Nth(n) => format!("n{n}") })));
            })));
        }
        if let Some(share) = l.share.clone() {
            let (out_, all_) = (share.out.clone(), all.clone());
            let (l, cell2, name) = (l.clone(), cell.clone(), name.clone());
            foot = foot.when(!all.is_empty(), |d| d.child(small(id(format!("{}-copy", cell.key)), "Copy all").tooltip(tip("To the clipboard, to share or keep")).on_click(cx.listener(move |_, _, _, cx| { cx.emit(copied(&out_(&all_), cx)) }))))
                .child(small(id(format!("{}-paste", cell.key)), "Paste").tooltip(tip("Adds what someone shared, from the clipboard")).on_click(cx.listener(move |this, _, _, cx| {
                    let got = cx.read_from_clipboard().and_then(|c| c.text()).unwrap_or_default();
                    let docs = this.docs();
                    let see = See { docs: &docs, tool: cell2.tool, poe2: this.poe2 };
                    match (share.back)(&got, see.get(&l.at).as_array().map_or(&[], |a| a), &see) {
                        Ok(new) if new.is_empty() => cx.emit(Say::Note("Nothing new in it".into(), None)),
                        Ok(new) => {
                            cx.emit(Say::Note(format!("{} added", new.len()).into(), None));
                            this.edit_list(&cell2, &l, name.clone(), |now, came| { now.extend(new.iter().cloned()); came.extend(new.iter().cloned()) }, false, cx);
                        }
                        Err(e) => cx.emit(Say::Note(e.into(), None)),
                    }
                })));
        }
        out.child(foot).into_any_element()
    }
}
/// Puts it on the clipboard, and what to say of it.
fn copied(text: &str, cx: &App) -> Say { Say::Note(if woke_ui::copy(text, cx) { "Copied" } else { woke_ui::NOT_COPIED }.into(), None) }
