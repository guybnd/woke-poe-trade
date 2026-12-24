//! The first checks' tour: a small card by what it explains, one after another.
use woke_ui::places::Placed as _;
use super::frame::TITLE;
use woke_ui::widgets::key_cap;
use super::{Panel, PanelEvent};
use gpui::{AnyElement, Bounds, Context, PathBuilder, Pixels, anchored, canvas, deferred, div, point, prelude::*, px, relative};
use std::cell::Cell;
use std::rc::Rc;
use woke_price::frame::{Bit, Stop, Tour};
use woke_ui::look;
use woke_ui::theme::*;
use woke_ui::widgets::{button, tip};

#[derive(Default)]
struct Spot {
    /// Where it was drawn this time, and the time before.
    now: Cell<Option<Bounds<Pixels>>>,
    last: Cell<Option<Bounds<Pixels>>>,
}
#[derive(Default)]
pub(crate) struct Guide { run: Option<Tour>, spots: [Rc<Spot>; 3] }

impl Guide {
    pub fn is_up(&self) -> bool { self.run.is_some() }
}

const WIDE: f32 = 260.;

impl Panel {
    pub fn start_tour(&mut self) { self.tour.run = Some(Tour::default()) }
    /// Its last card is up: seen to the end, whatever closes the window.
    pub fn tour_seen(&self) -> bool { self.tour.run.as_ref().is_some_and(|t| t.now == Some(Stop::Listings)) }

    /// Before drawing: what stood where the last time.
    pub(crate) fn tour_turn(&self) {
        for s in &self.tour.spots { s.last.set(s.now.take()) }
    }
    /// Goes in what a card points at, while the tour runs.
    pub(crate) fn mark_spot(&self, stop: Stop) -> Option<AnyElement> {
        self.tour.run.as_ref()?;
        let spot = self.tour.spots[stop as usize].clone();
        Some(canvas(move |b, w, cx| {
            spot.now.set(Some(b));
            if spot.last.get() != Some(b) { w.defer(cx, |w, _| w.refresh()) }
        }, |_, _, _, _| ()).absolute().top_0().left_0().size_full().into_any_element())
    }
    fn shown(&self, stop: Stop) -> Option<Bounds<Pixels>> {
        let frame = self.frame.at.get();
        self.tour.spots[stop as usize].last.get().filter(|b| b.top() < frame.bottom() - px(30.) && b.bottom() > frame.top() + px(TITLE) && b.size.height > px(0.))
    }
    fn end_tour(&mut self, cx: &mut Context<Self>) {
        self.tour.run = None;
        cx.emit(PanelEvent::TourOver);
        cx.notify();
    }
    pub(crate) fn tour_next(&mut self, cx: &mut Context<Self>) {
        let there = Stop::ALL.map(|s| self.shown(s).is_some());
        let on = self.tour.run.as_mut().is_some_and(|t| t.next(|s| there[s as usize]));
        if on { cx.notify() } else { self.end_tour(cx) }
    }

    pub(crate) fn tour_card(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let there = Stop::ALL.map(|s| self.shown(s).is_some());
        let shows = |s: Stop| there[s as usize];
        let run = self.tour.run.as_mut()?;
        run.look(shows);
        let stop = run.now?;
        let (at, of) = run.place(shows);
        let b = self.shown(stop)?;
        let frame = self.frame.at.get();
        // Under it when there is room in the window, else over it.
        let above = stop.above() || b.bottom() + px(118.) > frame.bottom();
        let aim = b.left() + px(40.).min(b.size.width / 2.);
        let x = (aim - px(24.)).min(frame.right() - px(WIDE + 8.)).max(frame.left() + px(8.));
        let arrow = canvas(|_, _, _| (), move |b, _, w, _| {
            let (tip, base) = if above { (b.bottom(), b.top()) } else { (b.top(), b.bottom()) };
            let mut p = PathBuilder::fill();
            p.move_to(point(b.left(), base));
            p.line_to(point(b.center().x, tip));
            p.line_to(point(b.right(), base));
            p.close();
            if let Ok(p) = p.build() { w.paint_path(p, gpui::Hsla::from(ACCENT)) }
        }).w(px(12.)).h(px(6.)).ml(aim - x - px(6.));
        // Words wrap one by one, round the keys between them.
        let words = stop.text(self.data.is_poe2()).into_iter().flat_map(|bit| {
            let (text, colour) = match bit {
                Bit::Key(k) => return vec![key_cap(k).into_any_element()],
                Bit::Text(t) => (t, FG), Bit::Accent(t) => (t, ACCENT), Bit::Dim(t) => (t, DIM), Bit::Up(t) => (t, UP), Bit::Down(t) => (t, DOWN),
            };
            text.split_whitespace().map(|w| div().text_color(colour).child(w.to_string()).into_any_element()).collect()
        });
        let last = !Stop::ALL.iter().any(|s| *s as usize > stop as usize && shows(*s));
        let card = div().placed("tour").occlude().w(px(WIDE)).px(px(10.)).py(px(6.)).bg(PANEL_SOLID).border_1().border_color(ACCENT).shadow(vec![shadow(0., 4., 14., 0., ca(0, 0.55), false)])
            .body(XS).line_height(relative(1.5)).text_color(FG)
            .child(div().flex().items_center().justify_between().gap(px(6.)).label(XS).text_color(ACCENT).child(format!("{at} of {of} \u{b7} {}", stop.title()))
                .child(div().placed("tour-end").px(px(4.)).cursor_pointer().text_color(DIM).hover(|s| s.text_color(FG)).tooltip(tip("End the tour")).child("\u{d7}").on_click(cx.listener(|this, _, _, cx| this.end_tour(cx)))))
            .child(div().mt(px(3.)).mb(px(4.)).flex().flex_wrap().items_center().gap_x(px(3.)).children(words))
            .child(div().flex().justify_end().gap(px(4.))
                .child(div().placed("tour-got").flex().items_center().h(look::tall(22.)).px(px(8.)).label(SM).text_color(DIM).cursor_pointer().hover(|s| s.text_color(FG)).child("Got it").on_click(cx.listener(|this, _, _, cx| this.end_tour(cx))))
                .when(!last, |d| d.child(button("tour-next").h(look::tall(22.)).text_size(SM).child("Next").on_click(cx.listener(|this, _, _, cx| this.tour_next(cx))))));
        let (y, corner) = if above { (b.top() - px(2.), gpui::Anchor::BottomLeft) } else { (b.bottom() + px(2.), gpui::Anchor::TopLeft) };
        let whole = div().flex().flex_col().map(|d| if above { d.child(card).child(arrow) } else { d.child(arrow).child(card) });
        Some(deferred(anchored().position(point(x, y)).anchor(corner).snap_to_window_with_margin(px(4.)).child(whole)).with_priority(8).into_any_element())
    }
}
