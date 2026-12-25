//! What is left of Farming: its old sessions, one of them open with its maps
//! and what dropped, and what each map gave.
use super::history::MAP;
use super::words::{self, Money, NO_PRICE};
use super::{PAD, SessionsWindow};
use crate::feature::Do;
use crate::totals::{Loot, Range, Run, Session, by_map, in_view};
use gpui::{AnyElement, App, Context, Entity, Focusable as _, IntoElement, KeyDownEvent, MouseButton, MouseDownEvent, Rgba, SharedString, Stateful, Subscription, Div, Window, div, prelude::*, px, relative};
use std::sync::Arc;
use woke_base::time::now_ms;
use woke_ui::look::wide;
use woke_ui::parts::item::{self, Named, art, tipped};
use woke_ui::parts::look::*;
use woke_ui::parts::popup::{Entry, item as choice, open_menu};
use woke_ui::parts::profit::{Ask, Profit, said};
use woke_ui::parts::reach::{ByKey as _, hold};
use woke_ui::parts::scrollbar::scrollbar;
use woke_ui::parts::states::{chip_button, empty_with, sign, skeleton};
use woke_ui::parts::table::{Col, Rows, Sort, heads};
use woke_ui::parts::{bits, choose, on};
use woke_ui::places::{Placed as _, word};
use woke_ui::text_input::{Field, FieldEvent, well};
use woke_ui::widgets::{button, item_picture, tip};
use woke_window::Say;

/// A price of your own for one drop, half typed.
pub(super) struct Typing { session: String, run: usize, line: usize, /** What one is worth in chaos. */ unit: f64, word: &'static str, was: String, field: Entity<Field>, _heard: Subscription }

const UNNAMED: &str = "Unnamed";
fn name_of(s: &Session) -> &str { let n = s.strategy.trim(); if n.is_empty() { UNNAMED } else { n } }
fn sign_of(v: Option<f64>) -> Rgba { if v.unwrap_or(0.) >= 0. { UP } else { DOWN } }
fn colour(kind: &str) -> Rgba { if kind == "DivinationCard" { DIVINATION } else if kind.starts_with("Unique") { UNIQUE } else if kind == "SkillGem" { GEM } else { CURRENCY } }
fn named(l: &Loot) -> Named { Named::new(SharedString::from(l.name.clone())).kind((!l.kind.is_empty()).then(|| l.kind.clone())).variant((!l.variant.is_empty()).then(|| l.variant.clone())) }
fn worth(l: &Loot, rate: Option<f64>, money: Money) -> String { l.chaos.map_or(NO_PRICE.into(), |c| format!("{} {}", money.plain(Some(c * l.qty / rate.unwrap_or(1.))), money.unit_word())) }

impl SessionsWindow {
    /// Those in the range, and of the strategy picked.
    fn in_range(&self) -> Vec<Session> {
        let (s, now) = (&self.now.desk, now_ms());
        s.farming.iter().flat_map(|f| f.iter()).filter(|x| in_view(x, s.range, &s.league, now) && self.strategy.as_ref().is_none_or(|n| name_of(x) == n)).cloned().collect()
    }
    fn change(&self, id: &str, how: impl FnOnce(&mut Session) + Send + 'static) { self.of.act(Do::Change(id.into(), Box::new(how))) }
    /// A note with an Undo that changes that session, whichever is open by then.
    fn told(&self, words: impl Into<SharedString>, id: &str, undo: impl Fn(&mut Session) + Clone + Send + 'static, cx: &mut Context<Self>) {
        let (of, id) = (self.of.clone(), id.to_string());
        cx.emit(Say::Note(words.into(), Some(on(move |(), _: &mut Window, _: &mut App| of.act(Do::Change(id.clone(), Box::new(undo.clone())))))));
    }
    fn remove(&mut self, id: &str, cx: &mut Context<Self>) {
        let Some(one) = self.now.desk.farming.as_ref().and_then(|f| f.iter().find(|s| s.id == id)).cloned() else { return };
        if self.open.as_deref() == Some(id) { self.open = None }
        self.of.act(Do::Remove(id.into()));
        let of = self.of.clone();
        cx.emit(Say::Note(format!("Deleted the {} session", words::moment(one.started_at)).into(), Some(on(move |(), _: &mut Window, _: &mut App| of.act(Do::Save(Box::new(one.clone())))))));
        cx.notify();
    }
    pub(super) fn session_key(&mut self, e: &KeyDownEvent, cx: &mut Context<Self>) -> bool {
        if e.keystroke.key != "delete" || e.keystroke.modifiers.modified() { return false }
        let Some(id) = self.sessions.picked().and_then(|i| self.in_range().get(i).map(|s| s.id.clone())) else { return false };
        self.remove(&id, cx);
        true
    }
    fn open_session(&mut self, id: String, cx: &mut Context<Self>) {
        (self.open, self.moving, self.typing) = (Some(id), None, None);
        self.scroll[1].set_offset(Default::default());
        cx.notify();
    }
    fn session_menu(&self, s: &Session, e: &MouseDownEvent, cx: &mut Context<Self>) {
        cx.stop_propagation();
        let act = |f: fn(&mut Self, &str, &mut Context<Self>), arg: String| { let me = cx.entity().downgrade(); on(move |(), _: &mut Window, cx: &mut App| { let _ = me.update(cx, |this, cx| f(this, &arg, cx)); }) };
        let mut all: Vec<Entry> = vec![choice("Open", act(|this, id, cx| this.open_session(id.into(), cx), s.id.clone())).sign('\u{f03a}').keys("Enter").into()];
        if self.strategy.is_none() { all.push(choice(format!("Only \"{}\"", name_of(s)), act(|this, name, cx| { this.strategy = Some(name.into()); this.sessions.top(); cx.notify() }, name_of(s).into())).sign('\u{f0b0}').into()) }
        all.extend([Entry::Line, choice("Remove", act(|this, id, cx| this.remove(id, cx), s.id.clone())).sign('\u{f1f8}').ink(DOWN).keys("Del").into()]);
        open_menu("session-menu", all, e.position, &self.at.popups, cx);
    }

    pub(super) fn old_sessions(&mut self, w: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let s = self.now.clone();
        let Some(all) = &s.desk.farming else { return if s.desk.farming_error.is_empty() { skeleton("sessions-wait", 5).into_any_element() } else { div().into_any_element() } };
        if let Some(one) = self.open.as_ref().and_then(|id| all.iter().find(|x| x.id == *id)) { return self.session(one, all, w, cx) }
        let (money, time, list) = (self.money(), s.desk.time, Arc::new(self.in_range()));
        let only = self.strategy.clone().map(|n| div().flex().flex_none().px(PAD).pt(px(8.)).child(chip_button("only", true).child(n).child(icon('\u{f00d}', XS)).on_click(cx.listener(|this, _, _, cx| { this.strategy = None; this.sessions.top(); cx.notify() }))));
        let page = div().flex().flex_col().flex_1().min_h_0().children(only);
        if list.is_empty() {
            let of = self.of.clone();
            let show = (s.desk.range != Range::All).then(|| button("show-all").reach().child("Show all time").on_click(move |_, _, _| of.act(Do::Range(Range::All))).into_any_element());
            return page.child(empty_with(Some(sign('\u{f1da}')), "No saved sessions in this range.", show.into_iter().collect())).into_any_element()
        }
        let cols = [Col::new("when", "When").wide(104.).plain(), Col::new("strategy", "Strategy").plain(), Col::new("maps", "Maps").wide(36.).right().plain(), Col::new("time", "Time").wide(52.).right().plain(),
            Col::new("profit", money.unit_word()).wide(56.).right().plain(), Col::new("hour", "/ hour").wide(52.).right().plain()];
        let (me, menu, ids) = (cx.entity().downgrade(), cx.entity().downgrade(), list.clone());
        let rows = {
            let list = list.clone();
            Rows::new(list.len(), move |line, _, _| {
                let x = &list[line.i];
                let (profit, menu, one) = (x.profit(money.unit()), menu.clone(), x.clone());
                let old = x.imported.is_some().then(|| div().placed("old").flex_none().text_color(FAINT).child(icon('\u{f187}', XS)).tooltip(tip("From Farming's old history: totals only")));
                line.cells([
                    div().text_color(DIM).num(SM).truncate().child(words::moment(x.started_at)).into_any_element(),
                    div().flex().items_center().gap(px(4.)).min_w_0().body(MD).child(div().min_w_0().truncate().children(word(|| name_of(x))).child(name_of(x).to_string())).children(old).into_any_element(),
                    woke_net::js::num(x.maps).into_any_element(), div().text_color(DIM).child(words::duration(x.duration_ms as f64)).into_any_element(),
                    div().text_color(sign_of(profit)).child(money.plus(profit)).into_any_element(), money.plain(x.per_hour(money.unit(), time)).into_any_element(),
                ]).on_mouse_down(MouseButton::Right, move |e, _, cx| { let _ = menu.update(cx, |this, cx| this.session_menu(&one, e, cx)); }).into_any_element()
            }).open(on(move |i: usize, _: &mut Window, cx: &mut App| if let Some(id) = ids.get(i).map(|s| s.id.clone()) { let _ = me.update(cx, |this, cx| this.open_session(id, cx)); }))
        };
        let of = self.of.clone();
        let export = button("export").reach().child(icon('\u{f6dd}', XS)).child("Export CSV").on_click(move |_, _, _| of.act(Do::Export(list.iter().map(|s| s.id.clone()).collect())));
        page.child(heads(&cols, NO_SORT, on(|_, _, _| {}))).child(self.sessions.rows("old-sessions", &cols, rows, w, cx))
            .child(div().flex().flex_none().items_center().gap(px(8.)).px(PAD).py(px(6.)).child(export).child(div().num(XS).text_color(DIM).children(word(|| s.desk.exported.clone())).child(s.desk.exported.clone()))).into_any_element()
    }

    // ---- one open ----

    fn session(&self, one: &Session, all: &[Session], w: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let money = self.money();
        let profit = one.profit(money.unit());
        let head = div().flex().flex_none().items_center().gap(px(8.)).px(PAD).py(px(6.)).body(MD)
            .child(bits::ghost("back").child(icon('\u{f053}', XS)).child("Sessions").on_click(cx.listener(|this, _, _, cx| { this.keep(cx); (this.open, this.moving) = (None, None); cx.notify() })))
            .child(div().flex().flex_1().min_w_0().child(div().flex_none().child(words::moment(one.started_at))).child(div().min_w_0().truncate().text_color(DIM).child(format!("\u{a0}· {} · {}", name_of(one), words::duration(one.duration_ms as f64)))))
            .child(div().flex().flex_none().num(MD).text_color(sign_of(profit)).child(money.plus(profit)).child(div().text_color(DIM).child(format!("\u{a0}· {}/h", money.plain(one.per_hour(money.unit(), self.now.desk.time))))));
        let none = if one.imported.is_some() { Some("This session came from Farming's old history, so it has totals but no maps.") } else if one.runs.is_empty() { Some("No maps were recorded one by one (maps added by hand or before this update).") } else { None };
        let longest = one.runs.iter().map(|r| r.map_ms + r.other_ms).fold(60_000, i64::max) as f64;
        let runs: Vec<AnyElement> = one.runs.iter().enumerate().map(|(i, r)| self.run(one, i, r, longest, w, cx).into_any_element()).collect();
        let before = (!one.loot.is_empty()).then(|| div().flex().flex_none().flex_wrap().gap_x(px(4.)).px(PAD).py(px(4.)).num(XS).text_color(DIM).child("Before the first map:")
            .children(one.loot.iter().enumerate().map(|(i, l)| item::names(div().placed(("before", i)), named(l), &self.at.popups, Vec::new).child(format!("{}{}{}", l.name, if l.qty > 1. { format!(" ×{}", woke_net::js::num(l.qty)) } else { String::new() }, if i + 1 < one.loot.len() { "," } else { "" })))));
        let mut names: Vec<String> = all.iter().map(|s| s.strategy.trim().to_string()).filter(|n| !n.is_empty()).collect();
        names.sort();
        names.dedup();
        let (me, id, was, gone) = (cx.entity().downgrade(), one.id.clone(), one.strategy.clone(), one.id.clone());
        let rename = choose::adder(format!("rename-{}", one.id), "Another strategy's name", Arc::new(names), &self.at.popups, on(move |name: String, _: &mut Window, cx: &mut App| {
            let (name, was) = (name.trim().to_string(), was.clone());
            if name == was { return }
            let _ = me.update(cx, |this, cx| {
                let to = name.clone();
                this.change(&id, move |s| s.strategy = to);
                this.told(format!("Renamed to {name}"), &id, move |s| s.strategy = was.clone(), cx);
            });
        }), w, cx);
        div().flex().flex_col().flex_1().min_h_0().child(head).children(none.map(|t| div().flex_none().px(PAD).pb(px(6.)).num(XS).text_color(DIM).child(t)))
            .child(div().relative().flex().flex_col().flex_1().min_h_0()
                .child(div().placed("runs").flex().flex_col().flex_1().min_h_0().overflow_y_scroll().track_scroll(&self.scroll[1]).children(runs).children(before))
                .child(scrollbar("runs-bar", &self.scroll[1], w, cx)))
            .child(div().flex().flex_none().items_center().gap(px(8.)).px(PAD).py(px(6.)).border_t_1().border_color(LINE_SOFT).child(div().num(XS).text_color(DIM).child("Strategy")).child(div().w(wide(192.)).child(rename)).child(div().flex_1())
                .child(bits::ghost("remove").child(icon('\u{f1f8}', XS)).child("Remove").tooltip(tip("You can undo")).on_click(cx.listener(move |this, _, _, cx| this.remove(&gone, cx))))).into_any_element()
    }
    fn run(&self, one: &Session, i: usize, r: &Run, longest: f64, w: &mut Window, cx: &mut Context<Self>) -> Stateful<Div> {
        let money = self.money();
        let line = Profit { edits: false, ..Profit::priced(r.excluded, false) };
        let id = SharedString::from(format!("run-{i}"));
        let (me, session, name) = (cx.entity().downgrade(), one.id.clone(), r.name.clone());
        let act = on(move |a: Ask, _: &mut Window, cx: &mut App| if let Ask::Out(out) = a { let _ = me.update(cx, |this, cx| {
            let set = move |s: &mut Session, out: bool| if let Some(r) = s.runs.get_mut(i) { r.excluded = out };
            this.change(&session, move |s| set(s, out));
            if let Some(words) = said(a, &name) { this.told(words, &session, move |s| set(s, !out), cx) }
        }); });
        let value = one.rate(money.unit()).map(|k| one.run_profit(r) / k);
        let bar = |from: i64, long: i64, ink: Rgba| div().absolute().top_0().bottom_0().left(relative((from as f64 / longest) as f32)).w(relative((long as f64 / longest) as f32)).bg(ink);
        let (took, out) = (words::duration(r.map_ms as f64), words::duration(r.other_ms as f64));
        let here = self.moving.filter(|m| m.0 != i).map(|(from, l)| button(SharedString::from(format!("here-{i}"))).reach().child("Move here").on_click(cx.listener(move |this, _, _, cx| {
            this.moving = None;
            if let Some(id) = this.open.clone() { this.change(&id, move |s| s.move_loot(from, l, i)) }
            cx.notify();
        })));
        let held = hold(SharedString::from(format!("run-keys-{i}")), w, cx);
        let (keys, leave, menu, popups) = (act.clone(), act.clone(), act, self.at.popups.clone());
        div().placed(id.clone()).group(id.clone()).flex().flex_none().items_start().gap(px(8.)).px(PAD).py(px(5.)).border_b_1().border_color(LINE_SOFT).hover(|s| s.bg(ACCENT_SOFT)).reach().track_focus(&held)
            .on_key_down(move |e: &KeyDownEvent, w, cx| if held.is_focused(w) && !e.keystroke.modifiers.modified() && let Some(a) = line.key(&e.keystroke.key) { cx.stop_propagation(); keys(a, w, cx) })
            .on_mouse_down(MouseButton::Right, move |e, _, cx| { cx.stop_propagation(); open_menu("run-menu", line.menu(&menu), e.position, &popups, cx) })
            .child(div().flex_none().w(wide(16.)).pt(px(2.)).num(XS).text_color(FAINT).child((i + 1).to_string()))
            .child(div().flex().flex_col().flex_1().min_w_0().gap(px(4.))
                .child(div().flex().items_center().gap(px(8.)).min_w_0().child(div().min_w_0().truncate().body(MD).when(r.excluded, |d| d.line_through().text_color(DIM)).child(r.name.clone()))
                    .child(div().flex_none().num(XS).text_color(FAINT).child(if r.other_ms >= 60_000 { format!("{took} + {out} out") } else { took.clone() }))
                    .when(one.is_big_drop(i), |d| d.child(div().flex_none().px(px(4.)).num(XS).text_color(WARN).border_1().border_color(WARN).rounded(px(2.)).child("big drop"))).children(line.tag()))
                .child(div().placed(("took", i)).relative().h(px(4.)).rounded(px(2.)).overflow_hidden().bg(PANEL_3).child(bar(0, r.map_ms, Rgba { a: 0.75, ..ACCENT })).child(bar(r.map_ms, r.other_ms, FAINT)).tooltip(tip(format!("{took} in the map, {out} elsewhere"))))
                .when(!r.loot.is_empty(), |d| d.child(div().flex().flex_wrap().gap(px(4.)).children(r.loot.iter().enumerate().map(|(j, l)| self.drop(one, i, j, l, w, cx))))))
            .child(div().flex().flex_col().flex_none().items_end().gap(px(4.)).child(div().num(MD).text_color(sign_of(value)).when(r.excluded, |d| d.line_through()).child(money.plus(value)))
                .map(|d| match here {
                    Some(b) => d.child(b),
                    None => d.child(div().invisible().group_hover(id, |s| s.visible()).child(bits::icon_button(("leave", i), if r.excluded { '\u{f0e2}' } else { '\u{f05e}' }, if r.excluded { "Count it again" } else { "Leave out: it stops counting" }).on_click(move |_, w, cx| { cx.stop_propagation(); leave(Ask::Out(!line.out), w, cx) }))),
                }))
    }
    /// A drop: a click takes it to another map, the right button has your price and leave out.
    fn drop(&self, one: &Session, i: usize, j: usize, l: &Loot, w: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let (of, ink) = (named(l), colour(&l.kind));
        let id = SharedString::from(format!("loot-{i}-{j}"));
        let chip = |id: SharedString| div().placed(id).flex().flex_none().items_center().gap(px(3.)).px(px(6.)).py(px(1.)).num(XS).text_color(ink).bg(PANEL_3).border_1().rounded(px(2.)).child(art(&of, 14., '\u{f51e}'));
        if let Some(t) = self.typing.as_ref().filter(|t| t.session == one.id && (t.run, t.line) == (i, j)) {
            return tipped(chip(id), of.clone()).border_color(LINE_STRONG).child(l.name.clone())
                .child(well(true).placed("my-price").w(wide(70.)).h(px(18.)).px(px(4.)).child(t.field.clone()).tooltip(tip(format!("Your price for one, in {}. Enter keeps it, Esc cancels", t.word)))).into_any_element()
        }
        let line = Profit::priced(l.out, l.read.is_some());
        let moving = self.moving == Some((i, j));
        let me = cx.entity().downgrade();
        let act = { let me = me.clone(); on(move |a: Ask, w: &mut Window, cx: &mut App| { let _ = me.update(cx, |this, cx| this.asked(i, j, a, w, cx)); }) };
        let pick = on(move |(), _: &mut Window, cx: &mut App| { let _ = me.update(cx, |this, cx| { this.moving = if this.moving == Some((i, j)) { None } else { Some((i, j)) }; cx.notify() }); });
        let worth = worth(l, one.rate(self.money().unit()), self.money());
        let says = format!("{}. Click to move to another map. Right-click for your price or leave out.", if l.out { format!("Left out ({worth})") } else if line.mine { format!("Your price: {worth}") } else { worth });
        let held = hold(SharedString::from(format!("{id}-keys")), w, cx);
        let (keys, menu, popups, on_it) = (act.clone(), act, self.at.popups.clone(), of.clone());
        let to = pick.clone();
        let chip = chip(id).border_color(if moving { ACCENT } else { bits::NONE }).cursor_pointer().hover(|s| s.border_color(LINE_STRONG)).reach().track_focus(&held)
            .when(line.mine && !l.out, |d| d.child(icon('\u{f08d}', px(9.)).text_color(GOLD)))
            .child(div().when(l.out, |d| d.line_through().text_color(DIM)).child(if l.qty > 1. { format!("{} ×{}", l.name, woke_net::js::num(l.qty)) } else { l.name.clone() }))
            .on_click(move |_, w, cx| { cx.stop_propagation(); pick((), w, cx) })
            // Enter is the click here, so your price has F2.
            .on_key_down(move |e: &KeyDownEvent, w, cx| {
                if !held.is_focused(w) || e.keystroke.modifiers.modified() { return }
                let a = match e.keystroke.key.as_str() { "f2" => Ask::Edit, "delete" => Ask::Out(!line.out), _ => return };
                if line.asks().contains(&a) { cx.stop_propagation(); keys(a, w, cx) }
            })
            .on_mouse_down(MouseButton::Right, move |e: &MouseDownEvent, w, cx| {
                cx.stop_propagation();
                let mut all = line.menu(&menu);
                all.push(choice("Move to another map", to.clone()).sign('\u{f0b2}').keys("Enter").into());
                item::menu(&on_it, all, e.position, &popups, w, cx)
            });
        tipped(chip, of.note(says)).into_any_element()
    }
    fn asked(&mut self, run: usize, line: usize, a: Ask, w: &mut Window, cx: &mut Context<Self>) {
        let Some((id, l)) = self.open.clone().and_then(|id| { let l = self.now.desk.farming.as_ref()?.iter().find(|s| s.id == id)?.runs.get(run)?.loot.get(line)?.clone(); Some((id, l)) }) else { return };
        match a {
            Ask::Edit => self.type_price(id, run, line, &l, w, cx),
            Ask::Reset => self.change(&id, move |s| if let Some(l) = s.runs.get_mut(run).and_then(|r| r.loot.get_mut(line)) { l.set_price(None) }),
            Ask::Out(out) => {
                self.change(&id, move |s| if let Some(l) = s.runs.get_mut(run).and_then(|r| r.loot.get_mut(line)) { l.out = out });
                let Some(words) = said(a, &l.name) else { return };
                // Found again by what it is: it may have gone to another map since.
                self.told(words, &id, move |s| {
                    let same = |x: &Loot| x.kind == l.kind && x.name == l.name && x.variant == l.variant && x.out == out && x.chaos == l.chaos;
                    let at = s.runs.get(run).filter(|r| r.loot.iter().any(same)).map(|_| run).or_else(|| s.runs.iter().position(|r| r.loot.iter().any(same)));
                    if let Some(x) = at.and_then(|r| s.runs[r].loot.iter_mut().find(|x| same(x))) { x.out = !out }
                }, cx);
            }
            Ask::Remove => {}
        }
        cx.notify();
    }
    fn type_price(&mut self, session: String, run: usize, line: usize, l: &Loot, w: &mut Window, cx: &mut Context<Self>) {
        self.keep(cx);
        let (word, unit) = self.money().typed(&l.name);
        let was = l.chaos.filter(|c| *c > 0.).map_or(String::new(), |c| woke_net::js::num(woke_net::js::precision(c / unit, 6)));
        let field = cx.new(|cx| { let mut f = Field::number("", w, cx); f.set(was.clone(), cx); f.select_all_text(cx); f });
        let _heard = cx.subscribe(&field, |this, _, e, cx| if matches!(e, FieldEvent::Submit | FieldEvent::Blur) { this.keep(cx) });
        w.focus(&field.focus_handle(cx), cx);
        self.typing = Some(Typing { session, run, line, unit, word, was, field, _heard });
    }
    /// Takes the price that was typed, when it's another one.
    pub(super) fn keep(&mut self, cx: &mut Context<Self>) {
        let Some(t) = self.typing.take() else { return };
        cx.notify();
        let field = t.field.read(cx);
        let Some(chaos) = field.value().filter(|n| *n >= 0. && field.text().trim() != t.was).map(|n| n * t.unit) else { return };
        let (run, line) = (t.run, t.line);
        self.change(&t.session, move |s| if let Some(l) = s.runs.get_mut(run).and_then(|r| r.loot.get_mut(line)) { l.set_price(Some(chaos)) });
    }

    // ---- what each map gave ----

    pub(super) fn old_maps(&mut self, w: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let s = self.now.clone();
        let Some(all) = &s.desk.farming else { return if s.desk.farming_error.is_empty() { skeleton("maps-wait", 5).into_any_element() } else { div().into_any_element() } };
        let (money, now) = (self.money(), now_ms());
        let tiles = by_map(all.iter().filter(|x| in_view(x, s.desk.range, &s.desk.league, now)), money.unit(), s.desk.time);
        if tiles.is_empty() { return empty_with(Some(item_picture(MAP, 24.)), "No maps in this range. They show here for sessions that recorded them one by one.", vec![]).into_any_element() }
        let cols = [Col::new("map", "Map").plain(), Col::new("runs", "Runs").wide(36.).right().plain(), Col::new("avg", "Avg").wide(56.).right().plain(), Col::new("typical", "Typical").wide(56.).right().plain().title("Median map"),
            Col::new("best", "Best").wide(56.).right().plain(), Col::new("time", "Time").wide(56.).right().plain().beside(|| bits::info("maps-time", "Each map includes its share of hideout time and of loot not tied to a map. Maps you left out are not counted.").into_any_element())];
        let rows = Rows::new(tiles.len(), move |line, _, _| {
            let t = &tiles[line.i];
            line.cells([
                div().flex().items_center().gap(px(4.)).min_w_0().body(MD).child(item_picture(MAP, 16.)).child(div().min_w_0().truncate().children(word(|| t.name.clone())).child(t.name.clone())).into_any_element(),
                div().text_color(DIM).child(t.runs.to_string()).into_any_element(), div().text_color(sign_of(Some(t.per_map))).child(money.plain(Some(t.per_map))).into_any_element(),
                money.plain(Some(t.typical)).into_any_element(), div().text_color(DIM).child(money.plain(Some(t.best))).into_any_element(), div().text_color(DIM).child(format!("{}m", woke_net::js::to_fixed(t.minutes, 1))).into_any_element(),
            ]).into_any_element()
        });
        div().flex().flex_col().flex_1().min_h_0().child(heads(&cols, NO_SORT, on(|_, _, _| {}))).child(self.tiles.rows("old-maps", &cols, rows, w, cx)).into_any_element()
    }
}
/// Its lists keep the order they were saved in.
const NO_SORT: Sort = Sort { by: "", down: true };
