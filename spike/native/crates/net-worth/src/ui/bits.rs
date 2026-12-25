//! What every part of the window draws with: money, hovers with bold words,
//! folding heads, the edges you drag, and the box for a price of your own.
use super::NetWorthWindow;
use crate::feature::{Do, NetWorth, State};
use crate::words::{self, Money};
use gpui::{AnyElement, AnyView, App, Context, CursorStyle, Focusable as _, Div, DispatchPhase, ElementId, Entity, FontWeight, HighlightStyle, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Render, Rgba, SharedString, Stateful, StyledText, Subscription, WeakEntity, Window, canvas, div, prelude::*, px};
use serde_json::Value;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use woke_feature::Handle;
use woke_net::prices::units::format_amount;
use woke_ui::parts::item::Named;
use woke_ui::parts::look::*;
use woke_ui::parts::popup::Popups;
use woke_ui::parts::price::{coin_file, is_price};
use woke_ui::parts::reach::ByKey as _;
use woke_ui::parts::{On, on};
use woke_ui::places::{Placed as _, word};
use woke_ui::text_input::{Field, FieldEvent, well};
use woke_ui::widgets::{item_picture, picture, tip, tip_frame};

/// The room at a row's ends.
pub const PAD: f32 = 12.;

/// What a part draws from, and how it answers.
#[derive(Clone)]
pub struct Ui {
    pub s: Arc<State>,
    pub money: Money,
    pub poe2: bool,
    pub now: i64,
    pub popups: Entity<Popups>,
    pub me: WeakEntity<NetWorthWindow>,
    pub feature: Handle<NetWorth>,
}
impl Ui {
    pub fn act(&self, what: Do) { self.feature.act(what) }
    pub fn set(&self, key: &'static str, v: impl Into<Value>) { self.act(Do::Set(key, v.into())) }
    /// Changes the window.
    pub fn does<T: 'static>(&self, f: impl Fn(&mut NetWorthWindow, T, &mut Window, &mut Context<NetWorthWindow>) + 'static) -> On<T> {
        let me = self.me.clone();
        on(move |v, w: &mut Window, cx: &mut App| { let _ = me.update(cx, |this, cx| { f(this, v, w, cx); cx.notify() }); })
    }
    /// The same, for `on_click`.
    pub fn click(&self, f: impl Fn(&mut NetWorthWindow, &mut Window, &mut Context<NetWorthWindow>) + 'static) -> impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static {
        let go = self.does(move |this, (), w, cx| f(this, w, cx));
        move |_, w, cx| { cx.stop_propagation(); go((), w, cx) }
    }
    /// Tells the feature, for `on_click`.
    pub fn tells(&self, what: impl Fn() -> Do + 'static) -> impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static {
        let f = self.feature.clone();
        move |_, _, cx| { cx.stop_propagation(); f.act(what()) }
    }

    pub fn coin_of(&self, unit: &str, size: f32) -> AnyElement { picture(coin_file(unit, self.poe2), size) }
    pub fn coin(&self, size: f32) -> AnyElement { self.coin_of(self.money.coin(), size) }
    /// Words and the coin they're in.
    pub fn with_coin(&self, text: impl Into<SharedString>, size: f32) -> Div { self.with_coin_of(text, self.money.coin(), size) }
    pub fn with_coin_of(&self, text: impl Into<SharedString>, unit: &str, size: f32) -> Div {
        let text: SharedString = text.into();
        div().flex().flex_none().items_center().gap(px(2.)).digits().whitespace_nowrap().children(word(|| text.clone())).child(text).child(self.coin_of(unit, size)).map(is_price)
    }
    /// "12.4" and its coin.
    pub fn sum(&self, chaos: f64, size: f32) -> Div { self.with_coin(self.money.text(chaos), size) }
    /// "+1.2"; PoE 2's are smaller: under one of the unit it takes a digit more there.
    pub fn signed(&self, chaos: f64) -> String {
        if !self.poe2 { return self.money.signed(chaos) }
        words::signed_by(self.money.of(chaos), |x| if x >= 100. { format_amount(x) } else { woke_net::js::to_fixed(x, if x >= 1. { 1 } else { 2 }) })
    }
    /// "+1.2" and its coin.
    pub fn change(&self, chaos: f64, size: f32) -> Div { self.with_coin(self.signed(chaos), size) }
    /// "+1.2 d", for a sentence.
    pub fn said(&self, chaos: f64) -> String { format!("{} {}", self.signed(chaos), self.money.unit()) }
    pub fn amount(&self, chaos: f64) -> String { format!("{} {}", self.money.text(chaos), self.money.unit()) }
}
/// Words are in the game's font, numbers in Inter, as in today's app: a number among words takes this,
/// and keeps their size.
pub trait Digits: Styled + Sized {
    fn digits(self) -> Self { self.font_family(woke_ui::theme::NUM).font_features(gpui::FontFeatures(Arc::new(vec![("tnum".into(), 1)]))) }
}
impl<T: Styled> Digits for T {}
/// Up in green, down in red; nothing to speak of: as the text is.
pub fn tone(n: Option<f64>) -> Rgba { match n { Some(n) if n > 0. => UP, Some(n) if n < 0. => DOWN, _ => FG } }

/// Small caps that name a number or a part.
pub fn caps(text: impl Into<SharedString>) -> Div { div().label(SM).text_color(DIM).whitespace_nowrap().child(text.into()) }
/// Words with something on hover, that open what they name.
pub fn link(id: impl Into<ElementId>, ink: Rgba) -> Stateful<Div> { div().placed(id).flex().flex_none().items_center().gap(px(4.)).body(SM).text_color(ink).whitespace_nowrap().cursor_pointer().reach().hover(|s| s.underline()) }
/// Small underlined words to click.
pub fn small_link(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Stateful<Div> { div().placed(id).flex_none().body(XS).text_color(DIM).underline().cursor_pointer().reach().hover(|s| s.text_color(FG)).child(text.into()) }
/// A part's name with a caret: a click folds it.
pub fn fold(id: impl Into<ElementId>, open: bool, text: Option<AnyElement>, title: Option<&'static str>, set: On<()>) -> Stateful<Div> {
    div().placed(id).flex().flex_none().items_center().gap(px(5.)).min_w(px(14.)).cursor_pointer().reach().text_color(DIM).hover(|s| s.text_color(FG))
        .child(div().flex_none().w(px(8.)).child(icon(if open { '\u{f078}' } else { '\u{f054}' }, px(8.)))).children(text).when_some(title, |d, t| d.tooltip(tip(t))).on_click(move |_, w, cx| { cx.stop_propagation(); set((), w, cx) })
}
/// What the picture of a row is, or its room.
pub fn art(url: &str, size: f32) -> AnyElement { if url.is_empty() { div().flex_none().size(px(size)).into_any_element() } else { item_picture(url, size) } }

// ---- a hover with bold words ----

struct Help(SharedString);
impl Render for Help {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        tip_frame().max_w(px(340.)).relative().children(word(|| woke_ui::parts::bits::words(&self.0))).flex().flex_col().gap(px(2.)).children(self.0.split('\n').filter(|l| !l.is_empty()).map(|l| {
            let (dot, l) = l.strip_prefix("- ").map_or((false, l), |l| (true, l));
            div().flex().gap(px(6.)).children(dot.then(|| div().flex_none().text_color(DIM).child("•"))).child(div().flex_1().min_w_0().child(bold(l)))
        }))
    }
}
/// Text whose `**words**` are bold.
pub fn bold(text: &str) -> StyledText {
    let (mut out, mut marks) = (String::new(), vec![]);
    for (i, part) in text.split("**").enumerate() {
        let from = out.len();
        out.push_str(part);
        if i % 2 == 1 { marks.push((from..out.len(), HighlightStyle { font_weight: Some(FontWeight::BOLD), color: Some(GOLD_HI.into()), ..HighlightStyle::default() })) }
    }
    StyledText::new(out).with_highlights(marks)
}
/// For `.tooltip(..)` with no wait, a help mark's card: a lead line, then lines that start with "- ", with `**bold**` words.
pub fn help(text: impl Into<SharedString>) -> impl Fn(&mut Window, &mut App) -> AnyView {
    let text = text.into();
    move |_, cx| { gpui::tooltip_is(gpui::TipKind::Help); cx.new(|_| Help(text.clone())).into() }
}
/// A lead line and what there is to say under it.
pub fn list(lead: String, more: impl IntoIterator<Item = String>) -> String { more.into_iter().filter(|l| !l.is_empty()).fold(lead, |all, l| format!("{all}\n- {l}")) }

// ---- kept until what it was made from changes ----

/// The same one, not one that is equal.
#[derive(Clone, Default)]
pub struct Same<T>(pub Arc<T>);
impl<T> PartialEq for Same<T> { fn eq(&self, o: &Same<T>) -> bool { Arc::ptr_eq(&self.0, &o.0) } }
type Made<K, V> = Option<(K, Rc<V>)>;
pub struct Memo<K, V>(RefCell<Made<K, V>>);
impl<K, V> Default for Memo<K, V> { fn default() -> Self { Memo(RefCell::new(None)) } }
impl<K: PartialEq, V> Memo<K, V> {
    pub fn get(&self, key: K, make: impl FnOnce() -> V) -> Rc<V> {
        if let Some((k, v)) = &*self.0.borrow() && *k == key { return v.clone() }
        let v = Rc::new(make());
        *self.0.borrow_mut() = Some((key, v.clone()));
        v
    }
}

// ---- edges you drag ----

/// An edge, held. `from`: where the mouse took it; `wide`: the room it moves in.
#[derive(Clone, Copy, Debug)]
pub struct Grab { pub what: Edge, pub from: f32, pub wide: f32, pub was: crate::words::Layout }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edge { Chart, Half, Cols, Middle }
impl Edge {
    fn upright(self) -> bool { matches!(self, Edge::Half | Edge::Cols) }
    fn says(self) -> &'static str { match self { Edge::Chart => "Drag to change the chart's height · double-click to reset", Edge::Middle => "Drag to change this row's height · double-click to fit", _ => "Drag to resize · double-click to reset" } }
}
/// Its handle, over the edge: put it where the edge is, in what is `relative`.
/// `room`: how wide that is, or how high the part is now.
pub fn handle(ui: &Ui, what: Edge, room: Rc<std::cell::Cell<f32>>) -> Stateful<Div> {
    let name = match what { Edge::Chart => "drag-chart", Edge::Half => "drag-half", Edge::Cols => "drag-cols", Edge::Middle => "drag-middle" };
    let (take, back) = (ui.does(move |v, at: (f32, f32), _, _| v.take(what, at.0, at.1)), ui.does(move |v, (), _, _| v.reset(what)));
    let d = div().placed(name).absolute().group(name).cursor(if what.upright() { CursorStyle::ResizeLeftRight } else { CursorStyle::ResizeUpDown });
    let line = div().rounded_full().group_hover(name, |s| s.bg(FRAME_HI));
    let d = if what.upright() { d.top_0().bottom_0().w(px(8.)).ml(px(-4.)).flex().justify_center().child(line.w(px(2.)).h_full()) } else { d.left_0().right_0().h(px(8.)).mt(px(-4.)).flex().items_center().child(line.h(px(2.)).w_full()) };
    d.tooltip(tip(what.says())).on_mouse_down(MouseButton::Left, move |e: &MouseDownEvent, w, cx| {
        cx.stop_propagation();
        if e.click_count == 2 { return back((), w, cx) }
        take((f32::from(if what.upright() { e.position.x } else { e.position.y }), room.get()), w, cx)
    })
}
/// While an edge is held, all the mouse does goes to it.
pub fn follow(ui: &Ui, held: Option<Grab>) -> Option<impl IntoElement> {
    let g = held?;
    let (to, done) = (ui.does(|v, at: f32, _, _| v.drag(at)), ui.does(|v, (), _, _| v.let_go()));
    Some(canvas(|_, _, _| (), move |_, _, w, _| {
        w.on_mouse_event(move |e: &MouseMoveEvent, phase, w, cx| if phase == DispatchPhase::Capture { cx.stop_propagation(); to(f32::from(if g.what.upright() { e.position.x } else { e.position.y }), w, cx) });
        w.on_mouse_event(move |_: &MouseUpEvent, phase, w, cx| if phase == DispatchPhase::Capture { cx.stop_propagation(); done((), w, cx) });
    }).absolute().size_0())
}
/// How big something was drawn, to drag its edge from.
pub fn sized(at: &Rc<std::cell::Cell<f32>>, wide: bool) -> impl IntoElement {
    let at = at.clone();
    canvas(move |b, _, _| at.set(f32::from(if wide { b.size.width } else { b.size.height })), |_, _, _, _| ()).absolute().top_0().left_0().size_full()
}

// ---- a price of your own ----

/// The one box open in the window. `id`: the row it's in.
pub struct Edit { pub id: SharedString, pub key: String, pub field: Entity<Field>, /** In divines, not the small unit. */ pub div: bool, /** What it opened with. */ pub was: String, pub chaos: Option<f64>, /** Leaving it saves. */ pub keeps: bool, pub mine: bool, _heard: Subscription }
/// The row a box is opened in. `chaos`: for one, now.
#[derive(Clone)]
pub struct Priced { pub id: SharedString, pub key: String, pub chaos: Option<f64>, pub mine: bool, pub div: bool, pub keeps: bool }
impl NetWorthWindow {
    pub(super) fn edit(&mut self, p: Priced, w: &mut Window, cx: &mut Context<Self>) {
        let was = self.typed(p.chaos, p.div);
        let field = cx.new(|cx| { let mut f = Field::number("", w, cx).steps(woke_ui::steps::Steps::price()); f.set(was.clone(), cx); f.select_all_text(cx); f });
        w.focus(&field.focus_handle(cx), cx);
        let heard = cx.subscribe_in(&field, w, |v, f, e: &FieldEvent, _, cx| match e {
            FieldEvent::Submit => v.edited(true, cx),
            // The unit's button takes the keyboard for a moment.
            FieldEvent::Blur => if v.edit.as_ref().is_some_and(|e| e.field == *f) { let save = v.edit.as_ref().is_some_and(|e| e.keeps); v.edited(save, cx) },
            _ => {}
        });
        self.edit = Some(Edit { id: p.id, key: p.key, field, div: p.div, was, chaos: p.chaos, keeps: p.keeps, mine: p.mine, _heard: heard });
        cx.notify();
    }
    fn rate(&self, div: bool) -> f64 { let m = self.money(); if div { m.divine.unwrap_or(1.) } else { m.exalt.filter(|e| *e != 0.).unwrap_or(1.) } }
    fn typed(&self, chaos: Option<f64>, div: bool) -> String { chaos.map_or(String::new(), |c| crate::words::typed_text(c / self.rate(div), div)) }
    /// Saves what was typed, or lets it be. Unchanged text on a price that isn't yours says nothing.
    pub(super) fn edited(&mut self, save: bool, cx: &mut Context<Self>) {
        let Some(e) = self.edit.take() else { return };
        cx.notify();
        let f = e.field.read(cx);
        if !save || !e.mine && f.text().trim() == e.was { return }
        if let Some(n) = f.value().filter(|n| *n >= 0.) { self.feature.act(Do::Price { key: e.key, chaos: Some(n * self.rate(e.div)) }) }
    }
    /// The other unit: an untouched box starts again from the price.
    fn flip(&mut self, cx: &mut Context<Self>) {
        let Some(e) = &self.edit else { return };
        let (div, f) = (!e.div, e.field.clone());
        let text = if f.read(cx).text().trim() == e.was { self.typed(e.chaos, div) } else { let n = f.read(cx).value(); self.typed(n.map(|n| n * self.rate(e.div)), div) };
        let untouched = f.read(cx).text().trim() == e.was;
        f.update(cx, |f, cx| f.set(text.clone(), cx));
        if let Some(e) = &mut self.edit { e.div = div; if untouched { e.was = text } }
    }
}
/// The box, in place of the price it changes. None: it isn't open there.
pub fn edit_box(ui: &Ui, open: Option<&(SharedString, Entity<Field>, bool)>, id: &str) -> Option<AnyElement> {
    let (_, field, in_div) = open.filter(|e| *e.0 == *id)?;
    let unit = if *in_div { "div" } else { ui.money.small_unit() };
    let flip = ui.does(|v, (), _, cx| v.flip(cx));
    Some(well(true).id("price-box").flex().flex_none().items_center().h(px(20.)).w(px(84.)).pl(px(5.)).on_click(|_, _, cx| cx.stop_propagation()).child(div().flex_1().min_w_0().child(field.clone()))
        .child(div().placed("price-unit").flex_none().px(px(3.)).cursor_pointer().child(ui.coin_of(unit, 13.))
            // Before the box loses the keyboard.
            .when(ui.money.divine.is_some(), |d| d.on_mouse_down(MouseButton::Left, move |_, w, cx| { cx.stop_propagation(); w.prevent_default(); flip((), w, cx) }).tooltip(tip("Click for the other unit"))))
        .into_any_element())
}

/// What an item's tooltip and menu go by: a held one's own name and kind, one that is gone its name without what the row adds.
pub fn named(name: &str, frame: i64, variant: Option<&String>) -> Named {
    let kind = match frame { 3 | 9 | 10 => Some("Unique"), 4 => Some("SkillGem"), 6 => Some("DivinationCard"), _ => None };
    Named::new(name.to_string()).kind(kind).variant(variant.cloned())
}
pub fn ink_of(frame: i64) -> Rgba { match frame { 1 => MAGIC, 2 => RARE, 3 | 9 | 10 => UNIQUE, 4 => GEM, 5 => CURRENCY, 6 => DIVINATION, _ => FG } }
