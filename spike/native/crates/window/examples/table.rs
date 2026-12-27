//! A price list in a window, off screen: heads that sort, 3,000 rows in two
//! heights, chips, the finder, and what stands in the rows' place. The numbers
//! are made up. `table <out folder>`, on Linux with no display.
#[cfg(not(target_os = "linux"))]
fn main() {}
#[cfg(target_os = "linux")]
fn main() { linux::main() }
#[cfg(target_os = "linux")]
mod stage;
#[cfg(target_os = "linux")]
mod linux {
use super::stage::Run;
use gpui::{prelude::*, *};
use serde_json::json;
use std::path::PathBuf;
use std::rc::Rc;
use woke_ui::parts::item::Named;
use woke_ui::parts::look::*;
use woke_ui::parts::picker::{Found, picker};
use woke_ui::parts::popup::Popups;
use woke_ui::parts::price::price_text;
use woke_ui::parts::search::{found, search};
use woke_ui::parts::states::*;
use woke_ui::parts::table::*;
use woke_ui::parts::{on, spark};
use woke_ui::text_input::{Field, FieldEvent};
use woke_ui::widgets::{button, picture};
use woke_window::{At, Body, Head, Say, Spec, Tall};

struct Price { name: String, under: Option<&'static str>, value: f64, change: Option<f64> }
struct Prices { at: At, focus: FocusHandle, find: Entity<Field>, add: Entity<Field>, table: Table, sort: Sort, all: Vec<Price>, shown: Rc<Vec<(SharedString, Option<&'static str>, f64, Option<f64>)>>, sure: bool, loading: bool, popups: Entity<Popups>, opened: Option<usize> }
impl EventEmitter<Say> for Prices {}
impl Focusable for Prices { fn focus_handle(&self, _: &App) -> FocusHandle { self.focus.clone() } }
impl Body for Prices {
    const KIND: &'static str = "prices";
    fn spec(_: bool) -> Spec { Spec { title: "Prices", picture: Some("/images/divine.png"), width: 520., tall: Tall::Px(460.), least: (320., 240.) } }
    fn head(&mut self, _: &mut Window, _: &mut Context<Self>) -> Head { Head { busy: self.loading, ..Head::default() } }
    fn search_box(&self) -> Option<Entity<Field>> { Some(self.find.clone()) }
    fn key(&mut self, e: &KeyDownEvent, w: &mut Window, cx: &mut Context<Self>) -> bool { self.table.key(e, w, cx) }
}
impl Prices {
    fn new(at: At, w: &mut Window, cx: &mut Context<Self>) -> Self {
        let names = if at.poe2 { ["Divine Orb", "Greater Jeweller's Orb", "Perfect Exalted Orb", "Headhunter", "Omen of Whittling", "Astramentis"] } else { ["Divine Orb", "Mageblood", "Exalted Orb", "Viscera of the Eater", "Screaming Invitation", "Headhunter"] };
        let all = (0..3000).map(|i| Price { name: if i < 6 { names[i].into() } else { format!("{} {}", names[i % 6], i) }, under: (i % 6 == 3).then_some("Leather Belt, with a very long line about what it does that is cut at the end"), value: 9000. / (i + 1) as f64, change: (i % 5 != 4).then(|| (i % 7) as f64 / 20. - 0.13) }).collect();
        let find = cx.new(|cx| Field::new("Filter prices", w, cx));
        cx.subscribe(&find, |p, _, e: &FieldEvent, cx| if matches!(e, FieldEvent::Changed) { p.look(cx) }).detach();
        let add = cx.new(|cx| Field::new("Find an item", w, cx));
        cx.observe(&add, |_, _, cx| cx.notify()).detach();
        let mut p = Prices { at, focus: cx.focus_handle(), find, add, table: Table::new(), sort: Sort { by: "value", down: true }, all, shown: Rc::default(), sure: false, loading: false, popups: cx.new(|_| Popups::alone()), opened: None };
        p.look(cx);
        p
    }
    /// Filters and sorts once, when that changed.
    fn look(&mut self, cx: &mut Context<Self>) {
        let typed = self.find.read(cx).text().to_string();
        let mut all: Vec<&Price> = self.all.iter().filter(|p| found(&p.name, &typed) && (!self.sure || p.change.is_some())).collect();
        let s = self.sort;
        all.sort_by(|a, b| match s.by { "name" => s.order(Some(&a.name), Some(&b.name)), "change" => s.order(a.change, b.change), _ => s.order(Some(a.value), Some(b.value)) });
        self.shown = Rc::new(all.into_iter().map(|p| (p.name.clone().into(), p.under, p.value, p.change)).collect());
        self.table.top();
        cx.notify();
    }
}
impl Render for Prices {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (poe2, me, me2, me3) = (self.at.poe2, cx.entity(), cx.entity(), cx.entity());
        let cols = [Col::new("name", "Name").up_first(), Col::new("value", "Value").wide(84.).right(), Col::new("change", "Last 7 days").wide(130.).right().title("The change over a week")];
        let typed = self.add.read(cx).text().to_string();
        let near: Vec<Found> = if typed.is_empty() { vec![] } else { self.all.iter().filter(|p| found(&p.name, &typed)).take(8).map(|p| Found { of: Named::new(p.name.clone()), price: Some(format!("{:.1} div", p.value).into()) }).collect() };
        let tools = div().flex().flex_none().items_center().gap(px(6.)).p(px(8.)).child(div().flex_1().child(search(&self.find, 0., w, cx)))
            .child(picker("add", &self.add, 150., near, poe2, &self.popups, on(move |i, _, cx| me3.update(cx, |p, _| p.opened = Some(i))), w, cx))
            .child(chip_button("sure", self.sure).child("Skip low confidence").on_click(cx.listener(|p, _, _, cx| { p.sure = !p.sure; p.look(cx) })));
        let list = self.shown.clone();
        let rows = Rows::new(list.len(), {
            let list = list.clone();
            move |l, _, _| {
                let (name, under, value, change) = &list[l.i];
                l.cells([
                    div().flex().min_w_0().items_center().gap(px(8.)).child(picture("/images/divine.png", 20.)).child(div().flex().flex_col().min_w_0().line_height(relative(1.2)).child(div().truncate().child(name.clone())).children(under.map(|u| div().num(XS).text_color(DIM).truncate().child(u)))).into_any_element(),
                    price_text(&format!("{value:.1} div"), 13., poe2).into_any_element(),
                    div().flex().items_center().gap(px(8.)).when(change.is_some(), |d| d.child(div().flex_none().w(px(56.)).h(px(18.)).child(spark::spark(&[1., 2., 1.5, 1. + change.unwrap() * 4.], if change.unwrap() < 0. { DOWN } else { UP })))).child(delta(*change)).into_any_element(),
                ]).into_any_element()
            }
        }).tall(move |i| if list[i].1.is_some() { two_lines() } else { one_line() }).open(on(move |i, _, cx| me.update(cx, |p, _| p.opened = Some(i))));
        let clear = on(move |(), _: &mut Window, cx: &mut App| me2.update(cx, |p, cx| p.find.update(cx, |f, cx| { f.set("", cx); cx.emit(FieldEvent::Changed) })));
        let body = div().relative().flex().flex_col().flex_1().min_h_0().child(tools);
        if self.loading { return body.child(skeleton("load", 9)).child(empty_with(Some(sign('\u{f0ce}')), "No prices yet", vec![button("again").child("Try again").into_any_element()])) }
        body.child(banner(Tone::Error, "poe.ninja didn't answer. These are from 2 hours ago.", vec![button("retry").child("Try again").into_any_element()]))
            .child(heads(&cols, self.sort, on({ let me = cx.entity(); move |s, _, cx: &mut App| me.update(cx, |p, cx| { p.sort = s; p.look(cx) }) })))
            .map(|d| if self.shown.is_empty() { d.child(no_match(self.find.read(cx).text(), None, clear)).child(div().flex_1()) } else { d.child(self.table.rows("prices", &cols, rows, w, cx)) })
            .child(div().flex().flex_none().items_center().justify_between().border_t_1().border_color(LINE_SOFT).pr(px(12.)).py(px(4.)).child(key_line(true)).child(chip(false).child(format!("{}/{}", self.shown.len(), self.all.len()))))
            .child(self.popups.clone())
    }
}

pub fn main() {
    let out = PathBuf::from(std::env::args().nth(1).expect("table <out folder>"));
    for poe2 in [false, true] {
        let mut held = None;
        let entries = vec![json!({ "wmId": 1, "wmType": "prices", "wmWants": "show", "anchor": { "pos": "tl", "x": 20, "y": 10 } })];
        let keep: Rc<std::cell::RefCell<Option<Entity<Prices>>>> = Rc::default();
        let mut r = Run::new(out.clone(), if poe2 { "poe2" } else { "poe1" }, poe2, (900., 640.), entries, |a| { let keep = keep.clone(); a.add(move |at, w, cx| { *keep.borrow_mut() = Some(cx.entity()); Prices::new(at, w, cx) }) });
        r.open(0, None);
        held.replace(keep.borrow().clone().unwrap());
        let me = held.unwrap();
        r.shot("table");
        r.click("sort-name");
        r.key("down"); r.key("down"); r.key("enter");
        r.settle();
        r.with(|_, _, cx| me.read_with(cx, |p, _| { assert_eq!((p.sort.by, p.sort.down, p.table.picked(), p.opened), ("name", false, Some(1), Some(1))) }));
        r.shot("table-picked");
        // "/" and a word; Down leaves the box for the first row; Escape in the box empties it.
        r.key("/");
        for k in ["h", "e", "a", "d"] { r.key(k) }
        r.key("down");
        r.with(|_, w, cx| { assert!(!w.context_stack().iter().any(|c| c.contains("Field"))); me.read_with(cx, |p, _| { assert_eq!((p.table.picked(), p.shown.len()), (Some(0), 500)) }) });
        r.key("/");
        r.key("z");
        r.key("z");
        r.shot("table-none");
        assert!(r.back(1) && !r.back(1));
        r.with(|_, _, cx| me.read_with(cx, |p, _| assert_eq!(p.shown.len(), 3000)));
        r.click("sure");
        r.click("add");
        for k in ["h", "e", "a", "d"] { r.key(k) }
        r.shot("table-finder");
        r.key("down"); r.key("enter");
        r.settle();
        r.with(|_, _, cx| me.update(cx, |p, cx| { assert_eq!(p.opened, Some(1)); p.loading = true; cx.notify() }));
        r.shot("table-loading");
        println!("{}: all steps", r.tag);
        std::mem::forget(r);
    }
    std::process::exit(0);
}
}
