//! Drawing a setting: its words, its control, and the marks every one has.
use woke_ui::parts::moves::Folds as _;
use super::{Cell, Picking, SettingsWindow, hint, small, told};
use crate::feature::Do as Ask;
use gpui::{AnyElement, App, ClipboardItem, Context, Div, IntoElement, SharedString, Window, canvas, div, point, prelude::*, px, relative};
use serde_json::{Value, json};
use std::rc::Rc;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::time::Instant;
use woke_options::{At, Button, Control, Do, Docs, Hands, List, Page, Part, Place, Row, See, Unit, Which, same};
use woke_ui::parts::bits::{Spot, check, icon_button, words};
use woke_ui::parts::choose::{choose, maybe_number, number_box, segmented_some};
use woke_ui::parts::entry::{There, lines_box, path_box, text_box, whole_box, whole_text_box};
use woke_ui::parts::hotkey::{Rules, hotkey};
use woke_ui::parts::ink;
use woke_ui::parts::look::*;
use woke_ui::parts::reach::ByKey;
use woke_ui::parts::slider::{Range, slider};
use woke_ui::parts::states::{chip_button, empty_with, sign};
use woke_ui::parts::{On, on};
use woke_ui::places::{Placed as _, spot as place, word};
use woke_ui::widgets::tip;
use woke_window::Say;

fn text(v: &Value) -> &str { v.as_str().unwrap_or("") }
fn id(s: String) -> SharedString { s.into() }
pub(super) fn fold_key(cell: &Cell, part: usize) -> SharedString { format!("{}-part-{part}", cell.key).into() }
/// The names of settings and the titles over them, as in the game's Options window. The setup window has plain ones.
pub(super) const NAME: gpui::Rgba = c(0xab774c);
pub(super) const TITLE: gpui::Rgba = c(0xe3c48d);
pub(super) fn section_title(plain: bool, t: impl Into<SharedString>) -> Div {
    let t = t.into();
    if !plain { return div().relative().flex().flex_none().items_center().pt(px(16.)).pb(px(8.)).label(XL).spaced(0.02).text_color(TITLE).children(word(|| t.clone())).child(t) }
    div().relative().flex().flex_none().items_center().pb(px(4.)).border_b_1().border_color(LINE).label(LG).text_color(ACCENT).children(word(|| t.clone())).child(t)
}
/// "Changed. Default: ..": the mark in the margin, and what a click on it does.
pub(super) struct Back { pub says: String, pub act: On<()> }

/// The light over a row looked for, and the mark of a changed one. `line`: under it.
pub(super) fn frame(this: &mut SettingsWindow, cell: &Cell, label: &str, back: Option<Back>, off: bool, line: bool) -> Div {
    let found = this.is_target(label);
    div().relative().flex().flex_none().children(place(|| format!("row {label}"))).min_h(if line { woke_ui::look::row_height() } else { woke_ui::look::tall(36.) }).py(px(8.)).when(line, |d| d.border_b_1().border_color(LINE_SOFT)).body(MD).text_color(FG).when(off, |d| d.opacity(0.6))
        .when_some(found, |d, spot| d.bg(ACCENT_SOFT).child(spot.mark()))
        .children(back.map(|b| div().placed(id(format!("reset-{}", cell.key))).absolute().left(px(-15.)).top(px(9.)).size(px(13.)).cursor_pointer().reach()
            .child(canvas(|_, _, _| (), |b, _, w, _| {
                let (c, r) = (b.center(), px(4.5));
                let mut p = gpui::PathBuilder::fill();
                p.move_to(point(c.x, c.y - r));
                for (x, y) in [(r, px(0.)), (px(0.), r), (-r, px(0.))] { p.line_to(point(c.x + x, c.y + y)) }
                p.close();
                if let Ok(p) = p.build() { w.paint_path(p, GOLD_HI) }
            }).size_full())
            .tooltip(tip(format!("Changed. Default: {}. Click to reset.", b.says))).on_click(move |_, w, cx| (b.act)((), w, cx))))
}

impl SettingsWindow {
    /// "Saved", for a moment after a change.
    pub(super) fn tick_of(&self, cell: &Cell) -> Option<Div> {
        self.saved.as_ref().filter(|s| s.0 == cell.key && s.1.elapsed() < super::SAVED).map(|_| icon('\u{f00c}', XS).text_color(UP))
    }
    pub(super) fn parts(&mut self, cell: &Cell, page: &Rc<Page>, docs: &Docs, w: &mut Window, cx: &mut Context<Self>) -> Div {
        let see = See { docs, tool: cell.tool, poe2: self.poe2 };
        let mut out = div().flex().flex_col().flex_none().gap(px(if self.in_setup { 16. } else { 20. }));
        for (i, p) in page.parts.iter().enumerate() {
            if p.when.as_ref().is_some_and(|f| !f(&see)) || !p.rows.iter().any(|r| r.here(&see)) { continue }
            out = out.child(self.part(cell, i, p, docs, w, cx));
        }
        out
    }
    fn part(&mut self, cell: &Cell, i: usize, p: &Part, docs: &Docs, w: &mut Window, cx: &mut Context<Self>) -> Div {
        let see = See { docs, tool: cell.tool, poe2: self.poe2 };
        let key = fold_key(cell, i);
        let kept = p.open_at.as_ref().map(|at| see.on(at));
        let open = !p.folded || kept == Some(true) || self.open.contains(&key);
        let mut out = div().flex().flex_col().flex_none();
        if !p.title.is_empty() {
            // More of the part before it: a fold in the accent, its sign first.
            let more = !self.in_setup && p.open_at.is_some();
            let head = if more { div().relative().flex().flex_none().items_center().py(px(8.)).body(MD).text_color(ACCENT).child(div().w(px(10.)).child(icon(if open { '\u{f078}' } else { '\u{f054}' }, px(10.)))).children(word(|| p.title.clone())).child(p.title.clone()) } else { section_title(self.in_setup, p.title.clone()) };
            let head = head.gap(px(8.)).when_some(self.met(&p.title, true), |d, spot| d.relative().bg(ACCENT_SOFT).child(spot.mark()));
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
                head.when(!p.heads.is_empty(), |d| d.child(div().flex_1()).children(p.heads.iter().map(|h| div().w(woke_ui::look::wide(72.)).text_center().num(XS).text_color(DIM).child(*h)))).into_any_element()
            });
        }
        if !open { return out }
        if !p.hint.is_empty() { out = out.child(div().pt(px(8.)).body(MD).text_color(DIM).child(words(&p.hint))) }
        self.slim = p.columns > 1;
        let rows: Vec<AnyElement> = p.rows.iter().filter(|r| r.here(&see)).map(|r| self.row(cell, r, docs, w, cx)).collect();
        self.slim = false;
        if !self.in_setup && p.open_at.is_some() { return out.child(div().flex().flex_col().pl(px(16.)).border_l_1().border_color(LINE).children(rows)) }
        if p.columns < 2 { return out.children(rows) }
        let wide = relative(1. / f32::from(p.columns));
        out.child(div().flex().flex_wrap().children(rows.into_iter().map(|r| div().w(wide).pr(px(20.)).child(r))))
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
        let label = div().relative().flex().flex_wrap().items_center().gap(px(8.)).when(options, |d| d.text_size(LG).text_color(NAME)).children(word(|| r.label.clone())).child(div().min_w_0().child(words(&r.label))).children(hint(id(format!("{}-hint", cell.key)), tells.as_deref().unwrap_or(&r.hint)))
            .when(r.restart, |d| d.child(div().flex_none().px(px(6.)).border_1().border_color(WARN).rounded(px(2.)).num(XS).text_color(WARN).child("Restart to apply"))).children(self.tick_of(&cell));
        let left = div().flex().flex_col().min_w_0().when(!r.wide, |d| d.flex_1()).when(!r.label.is_empty(), |d| d.child(label))
            .children(shown.map(|t| { let t = words(&t); div().relative().mt(px(2.)).text_color(DIM).children(word(|| t.clone())).child(t) }));
        let status = r.status.as_ref().map(|f| f(&see)).filter(|t| !t.is_empty()).map(|t| div().relative().flex_none().text_color(DIM).children(word(|| t.clone())).child(t));
        let beside: Vec<AnyElement> = r.beside.iter().enumerate().filter_map(|(i, b)| self.button(&cell, &name, i, b, &see, cx)).collect();
        let control = self.control(&cell, r, &name, off, docs, w, cx);
        let ask = r.sure.clone().filter(|_| self.sure.as_ref() == Some(&cell.key)).map(|(question, know)| {
            let (yes, at) = (cell.clone(), r.at().cloned());
            let name = name.clone();
            div().flex().flex_col().gap(px(8.)).mt(px(8.)).p(px(12.)).bg(WELL).border_1().border_color(FRAME).rounded(px(2.)).child(div().label(MD).text_color(GOLD_HI).children(word(|| question.clone())).child(question.clone())).child(div().text_color(DIM).child(words(know.trim_start_matches("- ")).replace("\n• ", "\n")))
                .child(div().flex().gap(px(8.)).child(small("sure-yes", "Turn on").on_click(cx.listener(move |this, _, _, cx| { this.sure = None; if let Some(at) = &at { this.put(&yes, at, true.into(), name.clone(), false, cx) } cx.notify() })))
                    .child(small("sure-no", "Cancel").on_click(cx.listener(|this, _, _, cx| { this.sure = None; cx.notify() }))))
        });
        // Without words of its own it starts where they would.
        let bare = r.label.is_empty() && r.shown.is_none() && !matches!(r.control, Control::Buttons(_));
        let right = div().flex().items_center().gap(px(8.)).children(status).children(control).children(beside);
        // Its words in the left two fifths, the control beside them.
        let empty = r.label.is_empty() || matches!(r.control, Control::Note) && r.beside.is_empty() && r.status.is_none();
        // Beside each other in columns a number box keeps its size, words to type in give way.
        let slim = self.slim && !matches!(r.control, Control::Text { .. });
        let line = if options && !r.wide && !bare {
            div().flex().items_center().gap(px(12.)).w_full().when(!r.label.is_empty() || r.shown.is_some(), |d| d.child(if empty { left } else if slim { left.min_w_0() } else { left.flex_none().w(relative(0.4)) })).when(!empty || !matches!(r.control, Control::Note), |d| d.child(if slim { right.flex_none() } else { right.flex_1().min_w_0().flex_wrap() }))
        } else if r.wide || bare { div().flex().flex_col().gap(px(8.)).w_full().when(!bare || !options, |d| d.child(left)).child(right.w_full().flex_wrap()) } else { div().flex().items_center().gap(px(16.)).w_full().child(left).child(right.flex_none().max_w(relative(0.62)).flex_wrap().justify_end()) };
        // For a test: what it is set to.
        let set_to = word(|| r.at().map_or(String::new(), |at| format!("= {}", r.says(&see.get(at), &see))));
        frame(self, &cell, &name, back, off, !options).flex_col().children(set_to).child(line).children(ask).into_any_element()
    }
    fn button(&mut self, cell: &Cell, label: &SharedString, i: usize, b: &Button, see: &See, cx: &mut Context<Self>) -> Option<AnyElement> {
        if b.when.as_ref().is_some_and(|f| !f(see)) { return None }
        let key = id(format!("{}-b{i}", cell.key));
        let (off, asks) = (b.off.as_ref().is_some_and(|f| f(see)), self.sure.as_ref() == Some(&key));
        let says = b.sure.clone().filter(|_| asks).unwrap_or(b.words.clone());
        let (act, sure, cell) = (b.act.clone(), b.sure.is_some(), cell.clone());
        let what: SharedString = if matches!(act, Do::Change(..)) { b.words.clone() } else { label.clone() };
        Some(small(key.clone(), says).when(off, |b| b.opacity(0.45).cursor_default()).when(!off, |b| b.on_click(cx.listener(move |this, _, w, cx| {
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
                div().flex().justify_center().w(woke_ui::look::wide(72.)).child(check(id(format!("{key}-{i}")), is).when(grey, |d| d.opacity(0.4).cursor_default()).when(!grey, |d| d.reach().on_click(move |_, w, cx| set((!is).into(), w, cx))))
            })).into_any_element(),
            Control::Pick { at, picks, side } => {
                let (now, all, set) = (see.get(at), picks(&see), self.sets(cell, at, name, false, cx));
                if !side {
                    let now = all.iter().find(|p| same(&p.0, &now)).map_or(now, |p| p.0.clone());
                    let set = if off { on(|_, _: &mut Window, _: &mut App| {}) } else { set };
                    return Some(choose(key, &now, all, &popups, set).into_any_element())
                }
                let lit = all.iter().position(|p| same(&p.0, &now)).unwrap_or(usize::MAX);
                let parts: Vec<_> = all.iter().enumerate().map(|(i, p)| (i, p.1.clone(), "".into(), !off)).collect();
                segmented_some(key, lit, parts, on(move |i: usize, w, cx| if let Some(p) = all.get(i) { set(p.0.clone(), w, cx) })).into_any_element()
            }
            Control::Cards { at, picks, picture, columns, says } => {
                let (now, set) = (see.get(at), self.sets(cell, at, name, false, cx));
                if options && *columns > 0 {
                    // Each in a bag slot, the picked one lit like an item that is.
                    let all: Vec<_> = picks(&see).into_iter().enumerate().map(|(i, (v, label))| {
                        let (lit, set, art, under) = (same(&v, &now), set.clone(), picture(&v, &see, cx), says.as_ref().map(|f| f(&v)));
                        div().placed(id(format!("{key}-{i}"))).relative().flex().min_w_0().items_center().gap(px(12.)).p(px(8.)).bg(ca(0, 0.55)).border_1().body(MD).line_height(relative(1.3)).cursor_pointer().reach()
                            .map(|d| if lit { d.border_color(c(0xa8834c)).shadow(vec![shadow(0., 0., 0., 1., c(0), true), shadow(0., 0., 14., 0., ca(0xa8834c, 0.35), true)]) } else { d.border_color(c(0x3d3121)).shadow(vec![shadow(0., 0., 0., 1., c(0), true), shadow(0., 2., 5., 0., ca(0, 0.75), true)]).hover(|s| s.border_color(c(0x6b5434))) })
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
                    maybe_number(key, woke_ui::steps::Steps::within(from, to).at(now.as_f64()), placeholder.clone(), 72., on(move |n: Option<f64>, w, cx| match n {
                        None => set(Value::Null, w, cx),
                        Some(n) if n >= from && n <= to => set(woke_options::num(n), w, cx),
                        _ => w.refresh(),
                    }), w, cx)
                } else { number_box(key, woke_ui::steps::Steps::within(from, to).at(now.as_f64().unwrap_or(0.)), 64., on(move |n: f64, w, cx| if n >= from && n <= to { set(woke_options::num(n), w, cx) } else { w.refresh() }), w, cx) };
                div().flex().flex_none().items_center().gap(px(6.)).child(field).when(!unit.is_empty(), |d| d.child(div().text_color(DIM).child(unit))).into_any_element()
            }
            Control::Text { at, placeholder, wrong, whole } => {
                let (now, set) = (see.get(at), self.sets(cell, at, name, true, cx));
                let (bad, width) = (wrong.as_ref().and_then(|f| f(text(&now))), if r.wide { 1000. } else { 260. });
                let set = on(move |t: String, w: &mut Window, cx: &mut App| set(t.into(), w, cx));
                div().flex().flex_col().gap(px(4.)).max_w_full().child(if *whole { whole_text_box(key, text(&now), placeholder.clone(), width, bad.is_some(), set, w, cx) } else { text_box(key, text(&now), placeholder.clone(), width, bad.is_some(), set, w, cx) })
                    .children(bad.map(|b| div().relative().num(SM).text_color(DOWN).children(word(|| b.clone())).child(b))).into_any_element()
            }
            Control::Lines { at, placeholder } => {
                let (now, set) = (see.get(at), self.sets(cell, at, name, true, cx));
                lines_box(key, text(&now), placeholder.clone(), on(move |t: String, w, cx| set(t.into(), w, cx)), w, cx)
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
                    .child(div().flex().child(small(id(format!("{key}-copy")), "Copy").on_click(cx.listener(move |_, _, _, cx| { cx.write_to_clipboard(ClipboardItem::new_string(copy.clone())); cx.emit(Say::Note("Copied".into(), None)) })))).into_any_element()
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
        let mut out = div().flex().flex_wrap().items_center().gap(px(6.)).children(all.into_iter().enumerate().map(|(i, (v, label))| {
            let (lit, set) = (same(&v, now), set.clone());
            chip_button(id(format!("{key}-{i}")), lit).relative().children(word(|| label.clone())).child(label).on_click(move |_, w, cx| if !lit { set(v.clone(), w, cx) })
        }));
        if let Some([chip, like, what]) = own {
            let shown = if typed { SharedString::from(text(now).to_string()) } else { (*chip).into() };
            let k = writing.clone();
            out = out.child(chip_button(id(format!("{key}-type")), typed).relative().children(word(|| shown.clone())).child(shown).tooltip(tip(*what)).on_click(cx.listener(move |this, _, _, cx| { if !this.open.remove(&k) { this.open.insert(k.clone()); } cx.notify() })));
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
                icon_button(id(format!("{key}-{}", if by < 0 { "up" } else { "down" })), if by < 0 { '\u{f062}' } else { '\u{f063}' }, if by < 0 { "Move up" } else { "Move down" }).when(!ok, |b| b.opacity(0.3).cursor_default())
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
                .child(div().w(px(10.)).child(icon(if open { '\u{f0d7}' } else { '\u{f0da}' }, XS).text_color(DIM))).child(div().relative().flex_1().min_w_0().truncate().children(word(|| called.clone())).child(called.clone())).children(buttons)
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
            foot = foot.when(!all.is_empty(), |d| d.child(small(id(format!("{}-copy", cell.key)), "Copy all").tooltip(tip("To the clipboard, to share or keep")).on_click(cx.listener(move |_, _, _, cx| { cx.write_to_clipboard(ClipboardItem::new_string(out_(&all_))); cx.emit(Say::Note("Copied".into(), None)) }))))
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
