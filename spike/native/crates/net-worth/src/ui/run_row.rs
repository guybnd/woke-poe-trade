//! A row of a run: how many of what, and what they come to. Click either
//! number to change it; the box for that opens under the row.
use super::NetWorthWindow;
use super::bits::*;
use super::sold::Known;
use crate::feature::Do;
use crate::run_edits::{Change, What};
use crate::words;
use gpui::{AnyElement, App, Context, Entity, Focusable as _, Rgba, SharedString, Subscription, Window, div, prelude::*, px};
use std::rc::Rc;
use woke_net::js;
use woke_net::prices::units::format_amount;
use woke_ui::parts::On;
use woke_ui::parts::bits::ghost;
use woke_ui::parts::choose::segmented;
use woke_ui::parts::item;
use woke_ui::parts::look::*;
use woke_ui::parts::profit::{self, Ask, Profit};
use woke_ui::places::{Placed as _, word};
use woke_ui::text_input::{Field, FieldEvent, well};
use woke_ui::widgets::{button, tip};

/// How a row's number counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sign { In, Out, None }
impl Sign {
    pub fn text(self) -> &'static str { match self { Sign::In => "+", Sign::Out => "−", Sign::None => "" } }
    fn ink(self) -> Rgba { match self { Sign::In => UP, Sign::Out => DOWN, Sign::None => FG } }
}
pub struct Row {
    pub id: SharedString,
    pub icon: String,
    pub name: String,
    pub of: Known,
    pub count: Option<f64>,
    /// In chaos. None: no price.
    pub chaos: Option<f64>,
    /// What one is worth, where that isn't its number over how many.
    pub each: Option<f64>,
    pub sign: Sign,
    pub sub: Option<String>,
    pub beside: Vec<AnyElement>,
    /// Only of a cost: how many you bought, if you said.
    pub bought: Option<Option<f64>>,
    /// How it stands. One that can't be changed at all is only read.
    pub p: Profit,
    pub what: Option<What>,
    /// Added to a count you type: what the row doesn't show of it.
    pub more: f64,
    /// Crossed out, counted nowhere.
    pub struck: bool,
    /// Said beside another row.
    pub faint: bool,
}
impl Row {
    pub fn new(id: String, icon: &str, name: &str, of: Known, sign: Sign) -> Row {
        Row { id: id.into(), icon: icon.into(), name: name.into(), of, count: None, chaos: None, each: None, sign, sub: None, beside: vec![], bought: None, p: Profit { edits: false, leaves: false, removes: false, ..Profit::read(false, false) }, what: None, more: 0., struck: false, faint: false }
    }
    pub fn is(self, count: f64, chaos: Option<f64>) -> Row { Row { of: self.of.count(count), count: Some(count), chaos, ..self } }
    pub fn sub(self, text: impl Into<String>) -> Row { Row { sub: Some(text.into()), ..self } }
    /// Can be changed: how many, the price, and left out.
    pub fn edits(self, what: What, out: bool, mine: bool) -> Row { Row { what: Some(what), p: Profit { removes: false, ..Profit::read(out, mine) }, ..self } }
}

// ---- the box under a row ----

/// The one open. What it opened with is what isn't saved.
pub struct Editor { id: SharedString, run: String, what: What, more: f64, count: Entity<Field>, each: Entity<Field>, bought: Option<Entity<Field>>, div: bool, was: (String, String, String), chaos: f64, _heard: Vec<Subscription> }
/// What a box opens with: at most four digits after the point.
fn four(n: f64) -> String { js::num(js::round(n * 10_000.) / 10_000.) }
#[derive(Clone)]
struct Opens { id: SharedString, run: String, what: What, count: f64, each: f64, more: f64, bought: Option<Option<f64>> }
impl NetWorthWindow {
    fn edit_run_row(&mut self, o: Opens, price: bool, w: &mut Window, cx: &mut Context<Self>) {
        // Open there already: what you typed stays.
        if let Some(e) = self.runs.edit.as_ref().filter(|e| e.id == o.id) { let f = if price { &e.each } else { &e.count }; return w.focus(&f.focus_handle(cx), cx) }
        let divine = self.money().divine;
        let div = divine.is_some_and(|d| o.each >= d);
        let was = (js::num(o.count), four(if div { o.each / divine.unwrap_or(1.) } else { o.each }), o.bought.flatten().map_or(String::new(), js::num));
        let mut heard = vec![];
        let mut field = |text: &str, steps: woke_ui::steps::Steps, cx: &mut Context<Self>| {
            let f = cx.new(|cx| { let mut f = Field::number("", w, cx).steps(steps); f.set(text.to_string(), cx); f });
            heard.push(cx.subscribe(&f, |v, _, e: &FieldEvent, cx| if matches!(e, FieldEvent::Submit) { v.save_run_row(cx) }));
            f
        };
        let (count, each, bought) = (field(&was.0, woke_ui::steps::Steps::price(), cx), field(&was.1, woke_ui::steps::Steps::price(), cx), o.bought.is_some().then(|| field(&was.2, woke_ui::steps::Steps::from(0.), cx)));
        let first = if price { &each } else { &count };
        first.update(cx, |f, cx| f.select_all_text(cx));
        w.focus(&first.focus_handle(cx), cx);
        self.runs.edit = Some(Editor { id: o.id, run: o.run, what: o.what, more: o.more, count, each, bought, div, was, chaos: o.each, _heard: heard });
        cx.notify();
    }
    /// Only what you changed is saved, and an emptied box is no zero.
    fn save_run_row(&mut self, cx: &mut Context<Self>) {
        let Some(e) = &self.runs.edit else { return };
        let read = |f: &Entity<Field>| { let f = f.read(cx); (f.value().filter(|n| *n >= 0.), f.text().trim().to_string()) };
        let ((Some(n), n_text), (Some(each), each_text)) = (read(&e.count), read(&e.each)) else { return };
        let rate = if e.div { self.money().divine.unwrap_or(1.) } else { 1. };
        let count = (n_text != e.was.0).then_some(n + e.more);
        let each = (each_text != e.was.1).then_some(each * rate);
        let bought = e.bought.as_ref().map(read).filter(|b| b.1 != e.was.2).map(|b| b.0.map(js::round));
        let Some(e) = self.runs.edit.take() else { return };
        cx.notify();
        if count.is_some() || each.is_some() || bought.is_some() { self.feature.act(Do::Edit { id: e.run, keep: false, with: { let (what, c) = (e.what, Change::Set { count, each, bought }); Box::new(move |r| what.change(r, c)) } }) }
    }
    /// The other unit. An untouched price starts again from what it was.
    fn flip_run_row(&mut self, div: bool, cx: &mut Context<Self>) {
        let Some(divine) = self.money().divine else { return };
        let Some(e) = self.runs.edit.as_mut().filter(|e| e.div != div) else { return };
        let (rate, to) = if div { (1., divine) } else { (divine, 1.) };
        let f = e.each.read(cx);
        let same = f.text().trim() == e.was.1;
        let text = if same { four(e.chaos / to) } else { four(f.value().unwrap_or(0.) * rate / to) };
        e.each.update(cx, |f, cx| f.set(text.clone(), cx));
        e.div = div;
        // As it opened, in this unit.
        e.was.1 = four(e.chaos / to);
    }
    /// Leaves one out, or takes it away, and says so with what does it back.
    pub(super) fn change_run(&mut self, run: &str, what: &What, a: Ask, name: &str) {
        let c = match a { Ask::Edit => return, Ask::Reset => Change::Reset, Ask::Out(on) => Change::Out(on), Ask::Remove => Change::Remove };
        let Some(s) = self.state() else { return };
        let Some(r) = s.runs.find(run) else { return };
        let edit = |with| Do::Edit { id: run.into(), keep: false, with };
        let back = what.back(r, c);
        let what = what.clone();
        if a == Ask::Out(true) { woke_ui::tips::retire("line-item-clicks") }
        self.feature.act(edit(Box::new(move |r| what.change(r, c))));
        if let Some(text) = profit::said(a, name) { self.feature.act(Do::Say(text.to_string(), back.map(|b| Box::new(edit(b))))) }
    }
}
fn editor(ui: &Ui, e: &Editor, w: &mut Window, cx: &mut App) -> AnyElement {
    let field = |label: &'static str, f: &Entity<Field>, unit: Option<AnyElement>| div().flex().flex_col().gap(px(1.)).child(div().body(SM).text_color(DIM).child(label))
        .child(div().flex().items_center().gap(px(4.)).child(well(f.read(cx).is_focused(w)).id(label).flex().items_center().w(px(74.)).h(woke_ui::look::tall(22.)).px(px(5.)).on_click(|_, _, cx| cx.stop_propagation()).child(div().flex_1().min_w_0().child(f.clone()))).children(unit));
    let unit = if ui.money.divine.is_some() { segmented("price-in", e.div, &[(false, "c", None, GOLD_HI), (true, "div", None, GOLD_HI)], ui.does(|v, d: bool, _, cx| v.flip_run_row(d, cx))).into_any_element() } else { div().num(XS).text_color(DIM).child("c").into_any_element() };
    let _ = &cx;
    div().placed("run-editor").flex().flex_wrap().items_end().gap_x(px(10.)).gap_y(px(4.)).pl(px(24.)).pt(px(4.)).pb(px(6.)).border_b_1().border_color(LINE)
        .child(field("How Many", &e.count, None)).child(field("Price Each", &e.each, Some(unit))).children(e.bought.as_ref().map(|b| field("Bought (Optional)", b, None))).child(div().flex_1())
        .child(div().flex().gap(px(4.)).child(button("save-row").child("Save").on_click(ui.click(|v, _, cx| v.save_run_row(cx)))).child(ghost("cancel-row").child("Cancel").on_click(ui.click(|v, _, _| v.runs.edit = None))))
        .into_any_element()
}

/// `run`: whose it is. As wide as its parent.
pub fn row(ui: &Ui, open: Option<&Editor>, run: &str, r: Row, w: &mut Window, cx: &mut App) -> AnyElement {
    let (p, out) = (r.p, r.p.out || r.struck);
    let count = r.count.unwrap_or(1.);
    let opens = r.what.clone().map(|what| Opens { id: r.id.clone(), run: run.into(), what, count, each: r.each.unwrap_or_else(|| r.chaos.filter(|_| count > 0.).map_or(0., |c| c / count)), more: r.more, bought: r.bought });
    let act = |price: bool| -> On<Ask> {
        let (opens, name) = (opens.clone(), r.name.clone());
        ui.does(move |v, a: Ask, w, cx| if let Some(o) = &opens { if a == Ask::Edit { v.edit_run_row(o.clone(), price, w, cx) } else { v.change_run(&o.run, &o.what, a, &name) } })
    };
    let asks = act(false);
    let words = SharedString::from(r.name.clone());
    let shown = r.chaos.map_or("—".to_string(), |c| format!("{}{}", r.sign.text(), ui.money.text(c)));
    let value = match r.chaos { Some(_) => ui.with_coin(shown, 12.), None => div().child(shown) }.when(!out && !p.mine, |d| d.text_color(r.sign.ink()));
    let title = r.chaos.map_or("No price\n[[Click]] to set one".into(), |c| format!("{}{}", ui.money.raw(c), if p.mine { ". Your count or price" } else { "" }));
    let plain = |d: gpui::Div| d.when(r.struck, |d| d.line_through().text_color(DIM));
    let many = r.count.filter(|c| *c != 1.).map(|c| div().flex().flex_none().items_center().child(p.number("count", plain(div()).child(format_amount(c)), &asks)).child("\u{a0}×\u{a0}"));
    let name = r.of.tipped(div().placed("name").min_w_0().truncate().when(out, |d| d.line_through().text_color(DIM))).children(word(|| words.clone())).child(words);
    let base = if r.what.is_some() { p.row(r.id.clone(), r.of.named().clone(), &ui.popups, &asks, w, cx) } else { let (of, pop) = (r.of.named().clone(), ui.popups.clone()); div().placed(r.id.clone()).group(r.id.clone()).relative().flex().flex_none().items_center().on_mouse_down(gpui::MouseButton::Right, move |e: &gpui::MouseDownEvent, w, cx| { cx.stop_propagation(); item::menu(&of, vec![], e.position, &pop, w, cx) }) };
    let line = base.gap(px(6.)).min_h(px(22.)).body(SM).when(r.faint, |d| d.opacity(0.75))
        .child(div().flex_none().when(out, |d| d.opacity(0.5)).child(art(&r.icon, 18.)))
        .child(div().relative().flex().flex_1().min_w_0().items_center().gap(px(6.)).child(div().flex().min_w_0().items_center().children(many).child(name)).children(p.tag())
            .children(r.sub.filter(|_| !p.out).map(|s| div().flex_none().body(SM).text_color(DIM).child(s))).children(r.beside).children(r.what.is_some().then(|| p.acts(r.id.clone(), r.of.named().clone(), &ui.popups, &asks))))
        .child(p.number("value", value, &act(true)).when(r.struck, |d| d.line_through().text_color(DIM)).tooltip(tip(title)));
    match open.filter(|e| e.id == r.id) { Some(e) => div().flex().flex_col().flex_none().child(line).child(editor(ui, e, w, cx)).into_any_element(), None => line.into_any_element() }
}

// ---- a box in place of a word ----

/// A run's name, or a drop's price: Enter or leaving it saves.
pub struct Typed { pub id: SharedString, pub field: Entity<Field>, was: String, done: Rc<dyn Fn(&NetWorthWindow, &str)>, _heard: Subscription }
impl NetWorthWindow {
    pub(super) fn type_over(&mut self, id: impl Into<SharedString>, was: String, number: bool, done: impl Fn(&NetWorthWindow, &str) + 'static, w: &mut Window, cx: &mut Context<Self>) {
        let field = cx.new(|cx| { let mut f = if number { Field::number("", w, cx).steps(woke_ui::steps::Steps::price()) } else { Field::new("", w, cx) }; f.set(was.clone(), cx); f.select_all_text(cx); f });
        w.focus(&field.focus_handle(cx), cx);
        let heard = cx.subscribe(&field, |v, f, e: &FieldEvent, cx| if matches!(e, FieldEvent::Submit | FieldEvent::Blur) && v.runs.typed.as_ref().is_some_and(|t| t.field == f) { v.typed_over(cx) });
        self.typed_over(cx);
        self.runs.typed = Some(Typed { id: id.into(), field, was, done: Rc::new(done), _heard: heard });
        cx.notify();
    }
    /// Unchanged or emptied, nothing changes.
    pub(super) fn typed_over(&mut self, cx: &mut Context<Self>) {
        let Some(t) = self.runs.typed.take() else { return };
        cx.notify();
        let text = woke_base::text::trim(t.field.read(cx).text()).to_string();
        if !text.is_empty() && text != t.was { (t.done)(self, &text) }
    }
}
/// The box, where it's open for this.
pub fn typed_box(open: Option<&Typed>, id: &str, width: f32) -> Option<AnyElement> {
    let t = open.filter(|t| *t.id == *id)?;
    Some(well(true).id("type-over").flex().flex_none().items_center().h(px(20.)).w(px(width)).px(px(5.)).on_click(|_, _, cx| cx.stop_propagation()).child(div().flex_1().min_w_0().child(t.field.clone())).into_any_element())
}
/// "+0.42", with the digits an amount has.
pub fn exact(ui: &Ui, chaos: f64) -> String { words::signed_by(chaos, |c| ui.money.text(c)) }
