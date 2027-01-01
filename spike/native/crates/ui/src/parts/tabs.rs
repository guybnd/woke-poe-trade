//! A window's tabs, as today's WTabs: words on a thin rule, the open one lit,
//! with a short bar under it that glides to the next, and the picked one's page that slides in from its side (motion.ts).
use super::On;
use super::bits::keys;
use super::item::{Named, tipped};
use super::look::*;
use super::moves;
use super::reach::ByKey;
use crate::art::Set;
use crate::places::{Placed as _, word};
use crate::widgets::tip;
use gpui::{App, Bounds, Pixels, Point, Rgba, SharedString, Stateful, Window, canvas, div, fill, linear_color_stop, linear_gradient, point, prelude::*, px, size, AnyElement, Element, ElementId, GlobalElementId, InspectorElementId, LayoutId, Moving};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

const GLIDE: Duration = Duration::from_millis(120);

pub struct Tab<T> { pub value: T, words: SharedString, sign: Option<char>, count: Option<SharedString>, title: Option<SharedString>, keys: Option<SharedString>, quiet: bool, item: Option<Named> }
pub fn tab<T>(value: T, words: impl Into<SharedString>) -> Tab<T> { Tab { value, words: words.into(), sign: None, count: None, title: None, keys: None, quiet: false, item: None } }
impl<T> Tab<T> {
    pub fn sign(mut self, sign: char) -> Self { self.sign = Some(sign); self }
    /// A figure after its words.
    pub fn count(mut self, n: impl ToString) -> Self { self.count = Some(n.to_string().into()); self }
    /// The key that opens it, as key caps after its words.
    pub fn keys(mut self, k: Option<impl Into<SharedString>>) -> Self { self.keys = k.map(Into::into); self }
    /// It's about this one item: its tooltip.
    pub fn item(mut self, of: Named) -> Self { self.item = Some(of); self }
    pub fn title(mut self, t: impl Into<SharedString>) -> Self { self.title = Some(t.into()); self }
    /// One that is only kept for what is old: dimmed until it's picked, behind a line. Put them last.
    pub fn quiet(mut self) -> Self { self.quiet = true; self }
}

/// Bronze and gold, or cold steel with PoE 2's art.
struct Ink { text: Rgba, lit: Rgba, edge: Rgba, glow: Rgba, rule: Rgba }
fn ink(art: Set) -> Ink {
    if art == Set::Poe2 { Ink { text: c(0x8fa3a4), lit: c(0xd8f0ef), edge: c(0x7fa3a4), glow: ca(0x78d2d2, 0.3), rule: c(0x2a3536) } }
    else { Ink { text: c(0xa38d6d), lit: c(0xffe2a0), edge: c(0xb08a4e), glow: ca(0xffbe5a, 0.35), rule: c(0x4a3a22) } }
}

/// Where the bar is, from the row's corner, and where it goes.
#[derive(Clone, Copy, PartialEq)]
struct Bar { x: f32, y: f32, w: f32 }
impl Bar {
    fn of(tab: Bounds<Pixels>, row: Point<Pixels>) -> Bar {
        let at = tab.origin - row;
        Bar { x: f32::from(at.x) - 6., y: f32::from(at.y + tab.size.height) - 1., w: f32::from(tab.size.width) + 12. }
    }
}
/// What a row of tabs knows from one draw to the next: its bar, and the page that is on its way.
#[derive(Default)]
struct Row {
    lit: Cell<Option<usize>>,
    bar: Cell<Option<Bar>>,
    /// The bar's way, and where it began.
    glide: RefCell<Option<(Moving, Bar)>>,
    /// The tab a click asked for, and whether it's to the right of the one that was open.
    asked: Cell<Option<(usize, bool)>>,
    page: RefCell<Option<Moving>>,
}
impl Row {
    fn of(id: &str, w: &mut Window, cx: &mut App) -> Rc<Row> { w.use_keyed_state(SharedString::from(format!("{id}-glide")), cx, |_, _| Rc::<Row>::default()).read(cx).clone() }
    /// The way of the bar to `to`, if it's on one. The first time it's just there, and so it is when its own tab moved or grew.
    fn glide(&self, to: Bar, lit: Option<usize>, cx: &App) -> Option<Moving> {
        let other = self.lit.replace(lit).is_some_and(|was| Some(was) != lit);
        let mut now = self.glide.borrow_mut();
        if let Some(was) = self.bar.replace(Some(to)) && was != to {
            // Another pick on its way: from where it is.
            let at = now.as_ref().map_or(was, |(m, from)| was.off(*from, m.off(cx)));
            *now = (other && !cx.reduce_motion()).then(|| (Moving::new().glide(at.bounds(), to.bounds(), GLIDE, moves::ease), at));
        }
        now.take_if(|(m, _)| m.done(cx) || cx.reduce_motion());
        now.as_ref().map(|(m, _)| m.clone())
    }
}
impl Bar {
    fn bounds(self) -> Bounds<Pixels> { Bounds { origin: point(px(self.x), px(self.y)), size: size(px(self.w), px(2.)) } }
    fn off(self, from: Bar, off: f32) -> Bar { let mix = |a: f32, b: f32| b + (a - b) * off; Bar { x: mix(from.x, self.x), y: mix(from.y, self.y), w: mix(from.w, self.w) } }
}

/// What the tabs called `id` show, drawn by the same view: after a click on another tab it slides in from that tab's
/// side. Not what stays: a window's tools over it, its foot.
pub fn page(id: &str, el: impl IntoElement, w: &mut Window, cx: &mut App) -> Page { Page { row: Row::of(id, w, cx), child: el.into_any_element() } }
/// The same for a page of more than one part.
pub fn pages(id: &str, all: Vec<AnyElement>, w: &mut Window, cx: &mut App) -> Vec<Page> { let row = Row::of(id, w, cx); all.into_iter().map(|child| Page { row: row.clone(), child }).collect() }
/// For tabs drawn in a way of their own: what to tell when one was clicked, and whether it's right of the one that was open.
pub fn turns(id: &str, w: &mut Window, cx: &mut App) -> impl Fn(bool, &App) + Clone + use<> { let row = Row::of(id, w, cx); move |right, cx| *row.page.borrow_mut() = (!cx.reduce_motion()).then(|| moves::page_comes(right)) }
pub struct Page { row: Rc<Row>, child: AnyElement }
impl Element for Page {
    type RequestLayoutState = ();
    type PrepaintState = ();
    fn id(&self) -> Option<ElementId> { None }
    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> { None }
    fn request_layout(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, w: &mut Window, cx: &mut App) -> (LayoutId, ()) { (self.child.request_layout(w, cx), ()) }
    fn prepaint(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, _: Bounds<Pixels>, _: &mut (), w: &mut Window, cx: &mut App) { self.child.prepaint(w, cx); }
    fn paint(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, b: Bounds<Pixels>, _: &mut (), _: &mut (), w: &mut Window, cx: &mut App) {
        let page = { let mut page = self.row.page.borrow_mut(); page.take_if(|m| m.done(cx) || cx.reduce_motion()); page.clone() };
        match page { Some(m) => w.with_moving_within(&m, b, |w| self.child.paint(w, cx)), None => self.child.paint(w, cx) }
    }
}

/// The light under the picked part of a switch, 2 from its sides (controls.css, `.w-seg`): gold with either art, as a tab's is not.
pub(super) fn lit_foot() -> impl IntoElement {
    let ink = ink(Set::Poe1);
    canvas(|_, _, _| (), move |b, _, w, _| draw_bar(Bar { x: 2., y: f32::from(b.size.height) - 2., w: f32::from(b.size.width) - 4. }, b.origin, &ink, w)).absolute().inset_0()
}
pub(super) fn lit_ink() -> Rgba { ink(Set::Poe1).lit }

fn draw_bar(b: Bar, row: Point<Pixels>, ink: &Ink, w: &mut Window) {
    let at = |from: f32, to: f32| Bounds { origin: row + point(px(b.x + b.w * from), px(b.y)), size: size(px(b.w * (to - from)), px(2.)) };
    let clear = |c: Rgba| Rgba { a: 0., ..c };
    w.paint_drop_shadows(at(0.15, 0.85), Default::default(), &[shadow(0., 0., 8., 0., ink.glow, false)]);
    for (from, to, a, z) in [(0., 0.2, clear(ink.edge), ink.edge), (0.2, 0.5, ink.edge, ink.lit), (0.5, 0.8, ink.lit, ink.edge), (0.8, 1., ink.edge, clear(ink.edge))] {
        w.paint_quad(fill(at(from, to), linear_gradient(90., linear_color_stop(a, 0.), linear_color_stop(z, 1.))));
    }
}

/// `art`: `look::art(poe2)`. Too many for the width wrap to another row.
pub fn tabs<T: Clone + PartialEq + 'static>(id: impl Into<SharedString>, now: &T, all: Vec<Tab<T>>, art: Set, pick: On<T>, window: &mut Window, cx: &mut App) -> Stateful<gpui::Div> {
    let id: SharedString = id.into();
    let ink = Rc::new(ink(art));
    let lit_at = all.iter().position(|t| t.value == *now);
    let row = Row::of(&id, window, cx);
    if let Some((_, right)) = row.asked.get().filter(|a| Some(a.0) == lit_at) {
        row.asked.set(None);
        *row.page.borrow_mut() = (!cx.reduce_motion()).then(|| moves::page_comes(right));
    }
    let asks = row.clone();
    let place = Rc::new(Cell::new(None::<Bounds<Pixels>>));
    let bar = {
        let (place, ink) = (place.clone(), ink.clone());
        canvas(|_, _, _| (), move |b, _, w, cx| {
            let Some(tab) = place.get() else { return };
            let bar = Bar::of(tab, b.origin);
            let to = bar.bounds() + b.origin;
            match row.glide(bar, lit_at, cx) { Some(m) => w.with_glide(&m, to, |w| draw_bar(bar, b.origin, &ink, w)), None => draw_bar(bar, b.origin, &ink, w) }
        }).absolute().top_0().left_0().size_full()
    };
    let first_quiet = all.iter().position(|t| t.quiet).filter(|i| *i > 0);
    div().placed(id).relative().flex().flex_none().flex_wrap().items_end().gap_x(px(22.)).gap_y(px(4.)).px(px(8.)).border_b_1().border_color(ink.rule)
        .children(all.into_iter().enumerate().map(|(i, t)| {
            let (lit, pick, value, mark, asks) = (lit_at == Some(i), pick.clone(), t.value, place.clone(), asks.clone());
            let hi = ink.lit;
            div().placed(SharedString::from(format!("tab-{}", t.words))).relative().flex().flex_none().items_baseline().whitespace_nowrap().px(px(2.)).pt(px(4.)).pb(px(7.)).label(MD).spaced(0.05).cursor_pointer().reach()
                .text_color(if lit { hi } else if t.quiet { FAINT } else { ink.text }).hover(move |s| s.text_color(hi))
                .when(first_quiet == Some(i), |d| d.child(div().absolute().left(px(-12.)).top(px(6.)).bottom(px(6.)).w(px(1.)).bg(LINE_STRONG)))
                .when(lit, |d| d.child(canvas(move |b, _, _| mark.set(Some(b)), |_, _, _, _| ()).absolute().top_0().left_0().size_full()))
                .children(t.sign.map(|s| icon(s, XS).mr(px(6.)).opacity(0.8))).children(word(|| t.words.clone())).child(t.words)
                .children(t.count.map(|n| div().ml(px(5.)).text_size(XS).opacity(0.75).child(n)))
                .children(t.keys.map(|k| div().ml(px(7.)).child(keys(&k))))
                .when_some(t.title, |d, t| d.tooltip(tip(t))).when_some(t.item, tipped)
                .on_click(move |_, w, cx| if !lit {
                    asks.asked.set(lit_at.map(|was| (i, i > was)));
                    pick(value.clone(), w, cx)
                })
        }))
        .child(bar)
}
