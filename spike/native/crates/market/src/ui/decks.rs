//! The Stacked decks window and its icon over the game (WidgetStackedDecks.vue,
//! DeckSummary.vue, DeckHistory.vue). PoE 1 only.
use woke_ui::parts::moves::Folds as _;
use super::*;
use crate::deck_tool::{Decks, Do, Files, KIND, Now, Opened, Place, Shown, View};
use crate::decks::{Own, Past, Row, Summary, signed};
use futures::StreamExt as _;
use gpui::{Bounds, Context, Entity, EventEmitter, FocusHandle, Focusable, KeyDownEvent, MouseButton, Pixels, Render, ScrollHandle, Subscription, Window, canvas, point};
use serde_json::{Value, json};
use std::sync::Arc;
use woke_dock::play::look::{Choice, Look};
use woke_dock::play::{Id, Ink, PlayEvent, Tool, World};
use woke_feature::Handle;
use woke_net::js;
use woke_net::prices::units::Show;
use woke_panel::chart::{clock, local};
use woke_ui::parts::bits::{ghost, info};
use woke_ui::parts::choose::segmented;
use woke_ui::parts::draw::stroke;
use woke_ui::parts::item::{self, Named, names, tipped};
use woke_ui::parts::popup::Popups;
use woke_ui::parts::profit::{Ask, Profit, said};
use woke_ui::parts::reach::ByKey as _;
use woke_ui::parts::states::{empty_with, sign as big_sign, skeleton};
use woke_ui::parts::table::{Col, Rows, Sort, Table, one_line};
use woke_ui::parts::tabs::{pages, tab, tabs};
use woke_ui::parts::tiles::{Tile, cells};
use woke_ui::parts::{On, on};
use woke_ui::text_input::{Field, FieldEvent, well};
use woke_ui::widgets::{Act, button, tip_acts};
use woke_window::{Age, At, Body, Head, Say, Spec, Tall};

const ART: &str = "https://web.poecdn.com/gen/image/WzI1LDE0LHsiZiI6IjJESXRlbXMvRGl2aW5hdGlvbi9EZWNrIiwic2NhbGUiOjF9XQ/8e83aea79a/Deck.png";
const CARD: char = '\u{f24d}';
/// Cards in the icon's card; the rest are counted.
const IN_CARD: usize = 8;

fn card(name: &str) -> Named { Named::new(name.to_string()).kind(Some("DivinationCard")) }
fn caret(open: bool) -> Div { icon(if open { '\u{f078}' } else { '\u{f054}' }, px(9.)) }
fn deck_art() -> AnyElement { item::art(&Named::new("Stacked Deck"), 28., CARD) }
/// The mark of a line that folds (WFoldCaret).
fn fold(open: bool) -> Div { caret(open).text_color(DIM) }
fn tone(n: Option<f64>) -> Rgba { match n { None => FG, Some(n) if n >= 0. => UP, _ => DOWN } }
fn text(t: &str, size: gpui::Pixels) -> Div { window_price(t, f32::from(size), false).children(word(|| t.to_string())) }
fn result(n: Option<f64>, rates: &Rates) -> String { n.map_or("—".into(), |n| signed(n, |c| rates.price(c))) }
/// "Thu 25 Dec 14:05".
fn when(at: i64) -> String {
    let days = (local(at as f64) / 86_400_000.).floor() as i64;
    let (_, m, d) = woke_base::time::civil_from_days(days);
    format!("{} {d} {} {}", ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"][(days + 4).rem_euclid(7) as usize], ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"][m as usize - 1], clock(at as f64))
}
fn lasted(ms: i64) -> String { let m = (ms.max(0) + 30_000) / 60_000; if m < 60 { format!("{m}m") } else { format!("{}h {:02}m", m / 60, m % 60) } }

// ---- a session's numbers, in the window and in the icon's card ----

fn stats(s: &Summary, rates: &Rates, popups: &Entity<Popups>) -> AnyElement {
    let t = &s.totals;
    let value = |n: Option<f64>, ink: Rgba| n.map_or_else(|| div().child("—"), |n| text(&rates.price(n), MD)).text_color(ink);
    let all = vec![Tile::new("Result", text(&result(t.result, rates), LG).semibold()).ink(tone(t.result)).big(), Tile::new("Opened", js::locale(t.decks as f64)), Tile::new("Spent", value(t.spent, FG)), Tile::new("Got", value(Some(t.got), FG))];
    div().flex().flex_none().flex_col().gap(px(3.)).child(cells("stats", all)).children(t.top.as_ref().map(|top| {
        div().flex().items_center().gap(px(4.)).body(XS).child(div().text_color(DIM).child("without")).child(names(div().placed("top-card").flex_none(), card(&top.name), popups, Vec::new).child(item::art(&card(&top.name), 16., CARD)))
            .child(div().placed("without-top").child(text(&result(t.without_top, rates), XS)).text_color(tone(t.without_top)).tooltip(tip(format!("The result without one {}", top.name))))
    })).into_any_element()
}
fn chips(s: &Summary) -> Option<AnyElement> {
    let note = |id: &'static str, mark: char, n: i64, words: &'static str, says: &str| chip(false).placed(id).num(XS).child(icon(mark, px(9.))).child(format!("{n} {words}")).tooltip(tip(says.to_string())).into_any_element();
    let mut l = vec![];
    if s.deck.is_none() { l.push(chip(false).placed("deck-wait").body(XS).text_color(WARN).border_color(Rgba { a: 0.45, ..WARN }).bg(Rgba { a: 0.1, ..WARN }).child(icon('\u{f017}', px(9.))).child("deck price waits").tooltip(tip("No Stacked Deck price yet: Spent and Result wait for poe.ninja.")).into_any_element()) }
    l.extend(s.unlisted.as_ref().map(|(n, says)| note("unlisted", '\u{f068}', *n, "unlisted = 0", says)));
    l.extend(s.held.as_ref().map(|(n, says)| note("held", '\u{f28b}', *n, "held", says)));
    (!l.is_empty()).then(|| div().flex().flex_none().flex_wrap().gap(px(4.)).children(l).into_any_element())
}
/// The result after each deck, with a dashed line where it breaks even.
fn chart(values: &[f64]) -> Option<AnyElement> {
    let last = *values.last().filter(|_| values.len() > 1)?;
    let v = values.to_vec();
    Some(canvas(|_, _, _| (), move |b: Bounds<Pixels>, _, w, _| {
        let (lo, hi) = v.iter().fold((0f64, 0f64), |(l, h), x| (l.min(*x), h.max(*x)));
        let span = if hi > lo { hi - lo } else { 1. };
        let y = |n: f64| b.bottom() - px(3.) - (b.size.height - px(6.)) * ((n - lo) / span) as f32;
        stroke(w, &[point(b.left(), y(0.)), point(b.right(), y(0.))], 1., &[3., 3.], LINE_STRONG);
        let at: Vec<_> = v.iter().enumerate().map(|(i, n)| point(b.left() + b.size.width * (i as f32 / (v.len() - 1) as f32), y(*n))).collect();
        stroke(w, &at, 1.5, &[], if last >= 0. { UP } else { DOWN });
    }).flex_none().w_full().h(px(44.)).into_any_element())
}
/// From unlucky to lucky, with what was to be expected in the middle.
fn luck(s: &Summary, rates: &Rates) -> Option<AnyElement> {
    let l = s.luck?;
    let expected = || div().flex_none().w(px(2.)).h(px(10.)).bg(DIM);
    let got = |good: bool| div().flex_none().size(px(8.)).rounded_full().bg(if good { UP } else { DOWN });
    let gauge = l.rank().map(|(rank, lucky)| {
        let at = l.below.unwrap_or(0.5) as f32;
        let half = |from: Rgba, to: Rgba| div().flex_1().h_full().bg(gpui::linear_gradient(90., gpui::linear_color_stop(from, 0.), gpui::linear_color_stop(to, 1.)));
        div().placed("luck").flex().items_center().gap(px(8.)).child(div().label(SM).text_color(DIM).child("Luck"))
            .child(div().relative().flex_1().min_w(px(64.)).h(px(10.)).flex().items_center()
                .child(div().flex().w_full().h(px(6.)).rounded(px(3.)).overflow_hidden().child(half(Rgba { a: 0.35, ..DOWN }, LINE)).child(half(LINE, Rgba { a: 0.35, ..UP })))
                .child(expected().absolute().top_0().left(gpui::relative(0.5)).ml(px(-1.))).child(got(lucky).absolute().top(px(1.)).left(gpui::relative(at)).ml(px(-4.))))
            .child(div().num(SM).text_color(if lucky { UP } else { DOWN }).child(rank)).tooltip(tip(l.text().unwrap_or_default()))
    });
    let good = l.got >= l.expected;
    let legend = div().flex().flex_wrap().items_center().gap_x(px(12.)).body(XS).text_color(DIM)
        .child(div().flex().items_center().gap(px(5.)).child(expected()).child("expected").child(text(&rates.price(l.expected), XS).text_color(FG)))
        .child(div().flex().items_center().gap(px(5.)).child(got(good)).child("got").child(text(&rates.price(l.got), XS).text_color(if good { UP } else { DOWN })).child("a deck"))
        .child(info("luck-how", &l.how()));
    Some(div().flex().flex_none().flex_col().gap(px(3.)).children(gauge).child(legend).into_any_element())
}
/// A card's cells: `end` is its number, `acts` what comes up over its name.
fn cells_of(d: Stateful<Div>, r: &Row, cheap: bool, acts: Div, end: AnyElement) -> Stateful<Div> {
    let of = card(&r.name);
    let faded = |d: Div| d.when(r.out, |d| d.opacity(0.5));
    d.min_h(woke_ui::look::tall(22.)).gap(px(6.)).body(MD).text_color(if cheap { FAINT } else { FG }).child(faded(div().flex_none()).child(item::art(&of, 16., CARD)))
        .child(div().relative().flex().flex_1().min_w_0().h_full().items_center().gap(px(6.)).child(faded(div().min_w_0()).child(tipped(div().id("name").min_w_0().truncate(), of).children(word(|| r.name.to_string())).child(r.name.to_string()))).children(Profit::priced(r.out, r.mine).tag()).child(acts))
        .child(div().flex_none().when(!cheap, |d| d.text_color(DIM)).digits().child(format!("×{}", r.qty)))
        .child(div().flex().flex_none().items_center().justify_end().gap(px(3.)).w(woke_ui::look::wide(72.)).child(end))
}
fn worth(r: &Row, rates: &Rates) -> Div { if r.each.is_some() { text(&rates.price(r.total), MD) } else { div().children(word(|| "—")).child("—") } }
fn paused(s: &Summary, r: &Row) -> Option<Div> { s.hints.get(&r.name).is_some_and(|h| h.1).then(|| icon('\u{f28b}', px(10.)).text_color(DIM)) }
fn hint(d: Stateful<Div>, s: &Summary, r: &Row) -> Stateful<Div> { match s.hints.get(&r.name) { Some((says, _)) => d.tooltip(tip(says.to_string())), None => d } }

// ---- the window ----

/// Its window, or the past sessions alone as Sessions' tab (`in_sessions`).
pub struct DecksWindow {
    at: At,
    place: Place,
    feature: Handle<Decks>,
    focus: FocusHandle,
    past: bool,
    table: Table,
    scroll: ScrollHandle,
    /// The price being typed: of which session, which card, and what was in the box.
    typing: Option<(Arc<str>, Arc<str>, String, Entity<Field>, Subscription)>,
    /// The session last seen: a new one brings the window back to it.
    session: Option<Arc<str>>,
    noted: u32,
}
impl EventEmitter<Say> for DecksWindow {}
impl Focusable for DecksWindow { fn focus_handle(&self, _: &App) -> FocusHandle { self.focus.clone() } }
impl DecksWindow {
    pub fn new(at: At, feature: Handle<Decks>, _: &mut Window, cx: &mut Context<Self>) -> DecksWindow {
        DecksWindow::made(at, Place::Window, feature, cx.focus_handle(), cx)
    }
    /// Sessions' "Stacked decks" tab. `focus`: that window's own. What it lists is asked for with `lists`.
    pub fn in_sessions(at: At, feature: Handle<Decks>, focus: FocusHandle, cx: &mut Context<Self>) -> DecksWindow { DecksWindow { past: true, ..DecksWindow::made(at, Place::Sessions, feature, focus, cx) } }
    fn made(at: At, place: Place, feature: Handle<Decks>, focus: FocusHandle, cx: &mut Context<Self>) -> DecksWindow {
        let mut rings = feature.watch();
        cx.spawn(async move |this, cx| while rings.next().await.is_some() { if this.update(cx, |this, cx| this.heard(cx)).is_err() { break } }).detach();
        let now = feature.state();
        DecksWindow { at, place, focus, past: false, table: Table::new(), scroll: ScrollHandle::new(), typing: None, session: now.as_ref().and_then(|s| Some(s.now.as_ref()?.id.clone())), noted: now.and_then(|s| Some(s.note.as_ref()?.0)).unwrap_or(0), feature }
    }
    fn state(&self) -> Option<Arc<Shown>> { self.feature.state().filter(|s| !s.poe2 && !self.at.poe2) }
    /// Which ones Sessions' tab lists. None: it's out of sight, and what is half typed counts.
    pub fn lists(&mut self, view: Option<View>, w: &mut Window, cx: &mut Context<Self>) {
        if self.state().is_none_or(|s| s.view == view) { return }
        if view.is_none() { self.typed(true, w, cx); }
        self.feature.act(Do::Tab(view));
    }
    fn show(&self, id: Option<Arc<str>>) { self.feature.act(Do::Open(self.place, id)) }
    fn shelf<'a>(&self, s: &'a Shown) -> (Option<&'a Arc<Past>>, Option<&'a Opened>) { match self.place { Place::Window => (s.past.as_ref(), s.open.as_ref()), Place::Sessions => (s.tab.past.as_ref(), s.tab.open.as_ref()) } }
    fn heard(&mut self, cx: &mut Context<Self>) {
        cx.notify();
        let Some(s) = self.state() else { return };
        // The tab says what went wrong only while it's looked at.
        if self.place == Place::Sessions && s.view.is_none() { self.noted = s.note.as_ref().map_or(self.noted, |n| n.0); return }
        let id = s.now.as_ref().map(|n| n.id.clone());
        if id.is_some() && id != self.session && self.place == Place::Window { self.turn(false, cx) }
        self.session = id;
        if let Some((n, says)) = s.note.as_ref().filter(|n| n.0 > self.noted) { self.noted = *n; cx.emit(Say::Note(says.clone().into(), None)) }
    }
    /// To the other tab.
    fn turn(&mut self, past: bool, cx: &mut Context<Self>) {
        if self.past == past { return }
        self.past = past;
        self.typing = None;
        self.table.top();
        self.scroll.set_offset(point(px(0.), px(0.)));
        self.feature.act(Do::Past(past));
        cx.notify();
    }
    fn act(&self, what: Do) -> impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static { let f = self.feature.clone(); move |_, _, _| f.act(what.clone()) }

    // ---- a card's own price, and left out ----

    fn type_price(&mut self, id: &Arc<str>, r: &Row, w: &mut Window, cx: &mut Context<Self>) {
        let was = typed_as(r);
        let field = cx.new(|cx| { let mut f = Field::number("price", w, cx).steps(woke_ui::steps::Steps::price()); f.set(was.clone(), cx); f.select_all_text(cx); f });
        w.focus(&field.read(cx).focus_handle(cx), cx);
        let heard = cx.subscribe_in(&field, w, |this, _, e: &FieldEvent, w, cx| if matches!(e, FieldEvent::Submit | FieldEvent::Blur) { this.typed(true, w, cx); });
        self.typing = Some((id.clone(), r.name.clone(), was, field, heard));
        cx.notify();
    }
    fn typed(&mut self, keep: bool, w: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some((id, name, was, field, _)) = self.typing.take() else { return false };
        let now = field.read(cx).text().trim().to_string();
        if keep && now != was && let Some(n) = read(&now) { self.feature.act(Do::Price(id, name, Some(n))) }
        if field.read(cx).is_focused(w) { w.focus(&self.focus, cx) }
        cx.notify();
        true
    }
    fn asked(&mut self, a: Ask, id: &Arc<str>, r: &Row, w: &mut Window, cx: &mut Context<Self>) {
        match a {
            Ask::Edit => self.type_price(id, r, w, cx),
            Ask::Reset => self.feature.act(Do::Price(id.clone(), r.name.clone(), None)),
            Ask::Out(out) => {
                self.feature.act(Do::Out(id.clone(), r.name.clone(), out));
                let (f, id, name) = (self.feature.clone(), id.clone(), r.name.clone());
                if let Some(says) = said(a, &r.name) { cx.emit(Say::Note(says, Some(on(move |(), _: &mut Window, _: &mut App| f.act(Do::Out(id.clone(), name.clone(), !out)))))) }
            }
            Ask::Remove => (),
        }
    }
    fn row(&self, id: &Arc<str>, r: &Row, s: &Summary, rates: &Rates, cheap: bool, w: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let line = Profit::priced(r.out, r.mine);
        let (me, session, row) = (cx.weak_entity(), id.clone(), r.clone());
        let act: On<Ask> = on(move |a, w: &mut Window, cx: &mut App| { let _ = me.update(cx, |this, cx| this.asked(a, &session, &row, w, cx)); });
        let (key, popups): (SharedString, _) = (format!("card-{}", r.name).into(), &self.at.popups);
        let end = match self.typing.as_ref().filter(|t| t.0 == *id && t.1 == r.name) {
            Some(t) => well(true).placed("price-box").w(woke_ui::look::wide(70.)).h(woke_ui::look::tall(20.)).px(px(4.)).child(t.3.clone()).tooltip(tip("Your price for one, in chaos. Enter keeps it, Esc cancels")).into_any_element(),
            None => div().flex().items_center().gap(px(3.)).children(paused(s, r)).child(hint(line.number("price", worth(r, rates), &act), s, r)).into_any_element(),
        };
        cells_of(line.row(key.clone(), card(&r.name), popups, &act, w, cx), r, cheap, line.acts(key, card(&r.name), popups, &act), end).into_any_element()
    }
    /// One session, whichever it is.
    fn session(&self, id: &Arc<str>, s: &Summary, rates: &Rates, shown: &Shown, switch: bool, w: &mut Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let f = self.feature.clone();
        let switch = (switch && shown.filter.under > 0.).then(|| div().flex().flex_none().flex_wrap().items_center().gap(px(8.)).body(SM).child(div().flex().gap(px(4.)).text_color(DIM).child("Under").child(text(&rates.format(shown.filter.under, Show::Chaos, false), SM)))
            .child(segmented("count-cheap", shown.filter.count, &[(true, "Hidden, counted", None, ACCENT), (false, "Not counted", None, ACCENT)], on(move |v, _: &mut Window, _: &mut App| f.act(Do::Count(v))))).into_any_element());
        let t = &s.totals;
        let mut rows: Vec<AnyElement> = t.rows.iter().map(|r| self.row(id, r, s, rates, false, w, cx)).collect();
        if !t.cheap.is_empty() {
            let open = shown.cheap;
            let f = self.feature.clone();
            rows.push(div().placed("cheap").folds(open).flex().flex_none().items_center().gap(px(6.)).min_h(woke_ui::look::tall(22.)).mt(px(2.)).border_t_1().border_dashed().border_color(LINE).body(MD).text_color(DIM).cursor_pointer().reach().hover(|d| d.text_color(FG).bg(LINE_SOFT))
                .child(div().flex_none().w(px(16.)).flex().justify_center().child(fold(open))).child(div().flex_1().min_w_0().truncate().child(shown.filter.line(t, rates))).child(text(&rates.price(t.cheap_chaos), MD))
                .tooltip(tip_acts(shown.filter.title(), vec![(Act::Click, if open { "Fold" } else { "Show the cards" }.into())], None)).on_click(move |_, _, _| f.act(Do::Cheap(!open))).into_any_element());
            if open { rows.extend(t.cheap.iter().map(|r| self.row(id, r, s, rates, true, w, cx))) }
        }
        [Some(stats(s, rates, &self.at.popups)), chips(s), switch, chart(&s.chart), luck(s, rates), Some(div().flex().flex_none().flex_col().children(rows).into_any_element())].into_iter().flatten().collect()
    }
    fn now(&self, n: &Now, s: &Shown, w: &mut Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let (f, had) = (self.feature.clone(), n.decks > 0);
        let head = div().flex().flex_none().items_center().gap(px(8.)).child(div().body(MD).text_color(GOLD).child("This session")).child(div().flex_1().body(XS).text_color(DIM).child(format!("since {}", clock(n.started_at as f64))))
            .child(ghost("new-session").child(icon('\u{f01e}', XS)).child("New session").on_click(cx.listener(move |_, _, _, cx| { f.act(Do::New); if had { cx.emit(Say::Note("Saved. The next card starts a new session.".into(), None)) } })));
        let mut all = vec![head.into_any_element()];
        if let Some(sum) = &n.summary { all.extend(self.session(&n.id, sum, &n.rates, s, true, w, cx)) }
        all
    }
    fn none(&self, s: &Shown, cx: &mut Context<Self>) -> AnyElement {
        let how = div().placed("how").flex().items_center().justify_center().gap(px(4.)).body(XS).text_color(FAINT).child(icon('\u{f5fd}', XS)).child("open a deck in game").child(icon('\u{f30b}', XS)).child(outline_icon('\u{f017}', XS)).child("15 min quiet ends it")
            .tooltip(tip("Open a Stacked Deck in game to start a session. It ends after 15 minutes without a card."));
        let past = (s.saved > 0).then(|| button("to-past").child(icon('\u{f1da}', XS)).child("Past sessions").on_click(cx.listener(|this, _, _, cx| this.turn(true, cx))).into_any_element());
        div().placed("no-session").flex().flex_col().child(empty_with(Some(deck_art()), "No session running", std::iter::once(how.into_any_element()).chain(past).collect())).into_any_element()
    }

    // ---- past sessions ----

    fn remove(&mut self, id: &Arc<str>, cx: &mut Context<Self>) {
        self.feature.act(Do::Remove(id.clone()));
        let (f, id) = (self.feature.clone(), id.clone());
        cx.emit(Say::Note("Deck session deleted".into(), Some(on(move |(), _: &mut Window, _: &mut App| f.act(Do::Back(id.clone()))))));
    }
    fn list(&self, p: &Arc<Past>, s: &Shown, w: &mut Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let n = p.rows.len();
        let totals = div().flex().flex_none().items_center().justify_between().px(px(PAD)).pt(px(8.)).num(MD).child(div().body(MD).text_color(DIM).child(format!("{n} {} · {} decks", if n == 1 { "session" } else { "sessions" }, js::locale(p.decks as f64)))).child(text(&p.text, MD).semibold().text_color(tone(p.result)));
        let in_div = self.place == Place::Sessions && s.view.as_ref().is_some_and(|v| v.div);
        let cols = [Col::new("when", "When").wide(118.).plain(), Col::new("decks", "Decks").wide(46.).right().plain(), Col::new("best", "Best card").plain(), Col::new("result", "").wide(76.).right().plain().beside(move || if in_div { sign("in-div", "divine.png", 14., "In divines") } else { sign("in-chaos", "chaos.png", 14., "In chaos") }.into_any_element())];
        let (list, popups, me) = (p.clone(), self.at.popups.clone(), cx.weak_entity());
        let (ids, keys) = (p.clone(), p.clone());
        let rows = Rows::new(n, move |l, _, _| {
            let r = &list.rows[l.i];
            let best = match &r.best {
                Some(b) => names(div().placed("best").flex().items_center().gap(px(4.)).min_w_0(), card(b), &popups, Vec::new).child(item::art(&card(b), 16., CARD)).child(div().min_w_0().truncate().body(MD).child(b.to_string())).into_any_element(),
                None => div().text_color(DIM).child("—").into_any_element(),
            };
            let ink = tone(r.result);
            let gain = div().relative().size_full().flex().items_center().justify_end().text_color(ink).when(r.result.is_some(), |d| d.child(div().absolute().right_0().top(px(3.)).bottom(px(3.)).w(gpui::relative(r.bar as f32 / 100.)).rounded(px(2.)).bg(Rgba { a: 0.22, ..ink }))).child(div().relative().child(text(&r.text, MD)));
            l.cells([div().truncate().body(MD).text_color(DIM).child(when(r.started_at)).into_any_element(), div().child(js::locale(r.decks as f64)).into_any_element(), best, gain.into_any_element()]).tooltip(tip_acts("Saved session", vec![(Act::Click, "Open".into())], Some("Delete".into()))).into_any_element()
        }).key(move |i| keys.rows[i].id.to_string().into()).open(on(move |i: usize, _: &mut Window, cx: &mut App| { let _ = me.update(cx, |this, _| { this.show(Some(ids.rows[i].id.clone())); this.table.top(); this.scroll.set_offset(point(px(0.), px(0.))) }); }));
        // As high as its rows, and scrolled where there is no room for them.
        let body = div().flex().flex_col().flex_shrink(1.).min_h_0().h(one_line() * n as f32).child(self.table.rows("sessions", &cols, rows, w, cx));
        let mut all = vec![totals.into_any_element(), self.table.heads(&cols, Sort { by: "", down: true }, on(|_, _: &mut Window, _: &mut App| ())).into_any_element(), body.into_any_element()];
        all.extend(s.own.map(|o| average(&o, s).into_any_element()));
        all
    }
    fn opened(&self, o: &Opened, s: &Shown, w: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let id = o.id.clone();
        let head = div().flex().flex_none().items_center().gap(px(8.)).child(ghost("back").child(icon('\u{f053}', XS)).child("Sessions").on_click(self.act(Do::Open(self.place, None))))
            .child(div().flex().flex_1().min_w_0().body(MD).child(div().semibold().whitespace_nowrap().child(when(o.started_at))).child(div().text_color(DIM).truncate().child(format!(" · {}", lasted(o.ended_at - o.started_at)))))
            .child(ghost("remove").child(icon('\u{f1f8}', XS)).child("Remove").tooltip(tip("Remove this session. You can undo")).on_click(cx.listener(move |this, _, _, cx| this.remove(&id, cx))));
        let mut all = vec![head.into_any_element()];
        all.extend(self.session(&o.id, &o.summary, &o.rates, s, false, w, cx));
        all.push(div().flex_none().body(XS).text_color(FAINT).child("At the prices when the session ended.").into_any_element());
        self.page("opened", all)
    }
    /// A page that scrolls as one.
    fn page(&self, id: &'static str, parts: Vec<AnyElement>) -> AnyElement {
        div().relative().flex().flex_col().flex_auto().min_h_0().child(div().placed(id).flex().flex_col().flex_auto().min_h_0().overflow_y_scroll().track_scroll(&self.scroll).gap(px(8.)).px(px(PAD)).py(px(8.)).children(parts)).into_any_element()
    }
    fn history(&self, s: &Shown, w: &mut Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        if let Files::Failed(e) = &s.files {
            return vec![div().placed("past-error").flex().flex_col().child(empty_with(Some(big_sign('\u{f071}')), "Couldn't read your sessions", vec![button("read-again").child(icon('\u{f01e}', XS)).child("Try again").on_click(self.act(Do::Read)).into_any_element()])).tooltip(tip(format!("Couldn't read your deck sessions: {e}"))).into_any_element()]
        }
        if s.files == Files::Reading { return vec![skeleton("past", 4).into_any_element()] }
        let (past, open) = self.shelf(s);
        if let Some(o) = open { return vec![self.opened(o, s, w, cx)] }
        let Some(p) = past else { return vec![skeleton("past", 4).into_any_element()] };
        if p.rows.is_empty() {
            let how = div().placed("how").flex().items_center().gap(px(4.)).body(XS).text_color(FAINT).child(outline_icon('\u{f017}', XS)).child("saved when a session ends").tooltip(tip("Stacked Deck sessions show here once one ends: 15 minutes after its last card, or with New session."));
            return vec![div().placed("no-past").flex().flex_col().child(empty_with(Some(deck_art()), "No saved sessions yet", vec![how.into_any_element()])).into_any_element()]
        }
        self.list(p, s, w, cx)
    }
}
fn average(o: &Own, s: &Shown) -> Stateful<Div> {
    let n = |c: f64| text(&s.rates.price(c), SM).num(SM).text_color(FG);
    div().placed("own-average").flex().flex_none().items_center().gap(px(6.)).px(px(PAD)).py(px(8.)).body(SM).text_color(DIM)
        .child(div().flex().flex_1().flex_wrap().gap_x(px(4.)).child("Your decks give").child(n(o.each)).child("each,").child(n(o.trimmed)).child("without your luckiest 1%").children(s.deck.map(|d| div().flex().gap(px(4.)).child("· a deck sells for").child(n(d))))).child(info("own-how", &o.how()))
}
impl Body for DecksWindow {
    const KIND: &'static str = KIND;
    fn spec(_: bool) -> Spec { Spec { title: "Stacked decks", picture: Some(ART), width: 416., tall: Tall::Fits(0.75), least: (340., 200.) } }
    fn first(_: bool) -> Value { json!({ "wmTitle": "Stacked decks", "anchor": { "pos": "tl", "x": 10, "y": 12 }, "hitPopup": true, "hitSound": false, "hitDiv": 1, "session": null, "seenUntil": null, "seenLines": [], "cheapUnder": 2, "countCheap": true }) }
    fn head(&mut self, _: &mut Window, _: &mut Context<Self>) -> Head { Head { updated: self.state().and_then(|s| s.at).map(|t| (t as i64, Age { fresh: 40, old: 180 })), keys: if self.past { vec![("Mouse back", "Back"), ("Delete", "Removes the picked session")] } else { vec![] }, ..Head::default() } }
    fn go(&mut self, to: &Value, _: &mut Window, cx: &mut Context<Self>) { match to["tab"].as_str() { Some("past") => self.turn(true, cx), Some("session") => self.turn(false, cx), _ => () } }
    fn shown(&mut self, seen: bool, _: &mut Context<Self>) { self.feature.act(Do::Look(seen)) }
    fn back_out(&mut self, w: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.typed(false, w, cx) { return true }
        let open = self.past && self.state().is_some_and(|s| self.shelf(&s).1.is_some());
        if open { self.show(None) }
        open
    }
    fn key(&mut self, e: &KeyDownEvent, w: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(s) = self.state().filter(|s| self.past && self.shelf(s).1.is_none()) else { return false };
        if e.keystroke.key == "delete" && !e.keystroke.modifiers.modified() && let Some(r) = self.shelf(&s).0.zip(self.table.picked_key()).and_then(|(p, k)| p.rows.iter().find(|r| *r.id == *k)) { self.remove(&r.id, cx); return true }
        self.table.key(e, w, cx)
    }
}
impl Render for DecksWindow {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let root = div().flex().flex_col().flex_auto().min_h_0().body(MD);
        let Some(s) = self.state() else { return root };
        let root = root.on_mouse_down(MouseButton::Navigate(gpui::NavigationDirection::Back), cx.listener(|this, _, w, cx| if this.back_out(w, cx) { cx.stop_propagation() }));
        if self.place == Place::Sessions { return root.children(self.history(&s, w, cx)) }
        let me = cx.weak_entity();
        let pick = on(move |past: bool, _: &mut Window, cx: &mut App| { let _ = me.update(cx, |this, cx| this.turn(past, cx)); });
        let bar = div().flex_none().px(px(8.)).pt(px(8.)).child(tabs("deck-tabs", &self.past, vec![tab(false, "Session"), tab(true, "Past sessions").count(s.saved)], woke_ui::look::art(false), pick, w, cx));
        root.child(bar)
            .children({
                let all = if self.past { self.history(&s, w, cx).into_iter().map(IntoElement::into_any_element).collect() } else { match &s.now { Some(n) => { let all = self.now(n, &s, w, cx); vec![self.page("session", all).into_any_element()] } None => vec![self.none(&s, cx).into_any_element()] } };
                pages("deck-tabs", all, w, cx)
            })
    }
}

// ---- its icon ----

/// A card's price as its box starts with it, in chaos.
fn typed_as(r: &Row) -> String { r.each.filter(|e| *e > 0.).map(|e| js::num(js::fixed(e, (5. - e.log10().floor()).clamp(0., 12.) as usize))).unwrap_or_default() }
/// What was typed. Emptied, or no number: nothing changes.
fn read(typed: &str) -> Option<f64> { typed.parse().ok().filter(|n: &f64| n.is_finite() && *n >= 0.) }

/// A card of a session, in one word.
const IN: char = '\n';
fn of_session(id: &str, name: &str) -> String { format!("{id}{IN}{name}") }

/// Over the game while a session runs, with how many decks.
pub struct DecksIcon(pub Handle<Decks>);
impl DecksIcon { fn state(&self, w: &World) -> Option<Arc<Shown>> { self.0.state().filter(|s| !s.poe2 && !w.poe2()) } }
impl Tool for DecksIcon {
    fn id(&self) -> Id { "stacked-decks" }
    fn look(&self, w: &World) -> Look {
        let s = self.state(w);
        let now = s.as_ref().and_then(|s| s.now.as_ref());
        let mut menu = vec![Choice::new("New session", "fas fa-redo", "new"), Choice::new("Open in window", "fas fa-up-right-from-square", "window")];
        if s.as_ref().is_some_and(|s| s.popup) { menu.push(Choice::new("Place the big-hit popup", "fas fa-grip-vertical", "place")) }
        Look { wm_id: Some(w.window(KIND)), badge: now.map(|n| n.decks.to_string()), glow: now.is_some_and(|n| n.glow), card_width: 352., menu, ..Look::of(w.facts, self.id(), "Stacked decks", now.is_some()) }
    }
    fn card(&self, w: &World, ink: &Ink) -> AnyElement {
        let Some((n, sum)) = self.state(w).and_then(|s| Some((s.now.clone()?, s))).and_then(|(n, s)| Some((n.summary.clone()?, (n, s)))).map(|(sum, n)| (n, sum)) else { return div().into_any_element() };
        let ((n, s), t) = (n, &sum.totals);
        let row = |r: &Row, cheap: bool| {
            let id: SharedString = format!("card-{}", r.name).into();
            let act = div().absolute().right_0().top_0().bottom_0().flex().items_center().invisible().group_hover(id.clone(), |d| d.visible()).child(
                ink.does(div().px(px(5.)).py(px(3.)).rounded(px(2.)).bg(PANEL_SOLID).text_color(DIM), "leave", if r.out { "back" } else { "out" }, &of_session(&n.id, &r.name)).hover(|d| d.text_color(GOLD)).child(icon(if r.out { '\u{f0e2}' } else { '\u{f05e}' }, XS)).tooltip(tip(if r.out { "Count it again" } else { "Leave out: it stops counting" })));
            let (name, line) = (format!("price:{}", of_session(&n.id, &r.name)), Profit::priced(r.out, r.mine));
            let opens = Arc::new(ink.types(&name, &typed_as(r)));
            // Its menu, as in the window.
            let menu: On<Ask> = { let (opens, f, session, of) = (opens.clone(), self.0.clone(), n.id.clone(), r.name.clone()); let (out, back) = (ink.tells("out", &of_session(&n.id, &r.name)), ink.tells("back", &of_session(&n.id, &r.name))); on(move |a, w: &mut Window, cx: &mut App| match a {
                Ask::Edit => opens(w, cx),
                Ask::Reset => f.act(Do::Price(session.clone(), of.clone(), None)),
                Ask::Out(yes) => if yes { out(cx) } else { back(cx) },
                Ask::Remove => (),
            }) };
            let (popups, of) = (ink.popups().clone(), card(&r.name));
            let end = match ink.box_of(&name) {
                Some(f) => well(true).placed("price-box").w(woke_ui::look::wide(70.)).h(woke_ui::look::tall(20.)).px(px(4.)).child(f).into_any_element(),
                None => div().flex().items_center().gap(px(3.)).children(paused(&sum, r)).child(hint(line.number(SharedString::from(format!("price {}", r.name)), worth(r, &n.rates), &on(move |_, w: &mut Window, cx: &mut App| opens(w, cx))), &sum, r)).into_any_element(),
            };
            cells_of(div().placed(id.clone()).group(id).relative().flex().flex_none().items_center(), r, cheap, act, end)
                .on_mouse_down(gpui::MouseButton::Right, move |e: &gpui::MouseDownEvent, w, cx| { cx.stop_propagation(); item::menu(&of, line.menu(&menu), e.position, &popups, w, cx) }).into_any_element()
        };
        let more = t.rows.len().saturating_sub(IN_CARD);
        div().flex().flex_col().gap(px(6.)).px(px(PAD)).pt(px(6.)).child(stats(&sum, &n.rates, ink.popups())).children(chips(&sum)).children(chart(&sum.chart))
            .child(div().flex().flex_none().flex_col().children(t.rows.iter().take(IN_CARD).map(|r| row(r, false))).when(more > 0, |d| d.child(div().pt(px(2.)).body(XS).text_color(FAINT).child(format!("and {more} more cards"))))
                .when(!t.cheap.is_empty(), |d| d.child(ink.does(div().flex().flex_none().items_center().gap(px(6.)).min_h(woke_ui::look::tall(22.)).border_t_1().border_dashed().border_color(LINE).body(MD).text_color(DIM), "cheap", "cheap", if s.cheap { "" } else { "1" }).folds(s.cheap).hover(|d| d.text_color(FG).bg(LINE_SOFT))
                    .child(div().flex_none().w(px(16.)).flex().justify_center().child(fold(s.cheap))).child(div().flex_1().min_w_0().truncate().child(s.filter.line(t, &n.rates))).child(text(&n.rates.price(t.cheap_chaos), MD))
                    .tooltip(tip_acts(s.filter.title(), vec![(Act::Click, if s.cheap { "Fold" } else { "Show the cards" }.into())], None))))
                .when(s.cheap, |d| d.children(t.cheap.iter().map(|r| row(r, true)))))
            .child(ink.does(div().flex().items_center().justify_center().gap(px(6.)).h(px(30.)).mx(px(-PAD)).border_t_1().border_color(LINE).body(MD).text_color(DIM), "new", "new", "").hover(|d| d.text_color(FG).bg(LINE_SOFT)).child(icon('\u{f01e}', XS)).child("New session")).into_any_element()
    }
    fn act(&mut self, act: &str, arg: &str, w: &mut World) {
        let now = self.state(w).and_then(|s| s.now.as_ref().map(|n| n.id.clone()));
        match act {
            "new" => {
                if now.is_some() { w.note("stacked-decks", "Saved. The next card starts a new session.", None) }
                self.0.act(Do::New)
            }
            "out" | "back" => if let Some((id, name)) = arg.split_once(IN) {
                let out = act == "out";
                self.0.act(Do::Out(id.into(), name.into(), out));
                if let Some(says) = said(Ask::Out(out), name) { w.note("stacked-decks", &says, Some((if out { "undo-out" } else { "undo-back" }, arg))) }
            },
            "undo-out" | "undo-back" => if let Some((id, name)) = arg.split_once(IN) { self.0.act(Do::Out(id.into(), name.into(), act == "undo-back")) },
            "cheap" => self.0.act(Do::Cheap(!arg.is_empty())),
            // Of the session it was typed for, also when that one ended meanwhile.
            _ if act.starts_with("price:") => if let (Some((id, name)), Some(n)) = (act[6..].split_once(IN), read(arg)) { self.0.act(Do::Price(id.into(), name.into(), Some(n))) },
            "place" => { self.0.act(Do::Place(true)); w.say(PlayEvent::Overlay) }
            "window" => w.say(PlayEvent::Open(w.window(KIND))),
            _ => (),
        }
    }
    fn opened(&mut self, on: bool, _: &mut World) { self.0.act(Do::Card(on)) }
    /// The sample is there to be put in its place, and gone with the overlay.
    fn overlay(&mut self, on: bool, _: &mut World) { if !on { self.0.act(Do::Place(false)) } }
}
