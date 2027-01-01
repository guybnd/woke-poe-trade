//! The list of past searches beside the price check: pointing at one shows it in the window, a click settles it.
use super::{Entry, Past, day_of, read_all, read_one};
use crate::by_name::in_check::name_tip;
use crate::docs::Shelf;
use crate::edits::Kit;
use crate::related::SIDE_WIDTH;
use gpui::{AnyElement, Context, Entity, EventEmitter, Rgba, Subscription, Task, Window, div, prelude::*, px, relative};
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;
use woke_ui::parts::look::PANEL_2;
use woke_ui::places::Placed as _;
use woke_ui::text_input::{Field, FieldEvent, well};
use woke_ui::theme::*;
use woke_ui::widgets::tip;

/// The mouse going down the list doesn't open each on its way.
const REST: Duration = Duration::from_millis(70);
/// From one line to the next the window doesn't go back in between.
const LEAVE: Duration = Duration::from_millis(120);

pub enum PastEvent {
    /// Pointed at: show it for now.
    Show(Rc<Past>),
    /// Pointed at no longer: back to what was there.
    Leave,
    /// Clicked: it stays.
    Pick(Rc<Past>),
    Close,
}

pub struct PastList {
    kit: Arc<Kit>,
    shelf: Shelf,
    /// Newest first. None while they are read.
    all: Option<Vec<Entry>>,
    find: Entity<Field>,
    /// The one the window is on, by its time.
    picked: Option<f64>,
    over: Option<f64>,
    /// The one shown for now.
    shown: bool,
    /// The last one read: a click right after the hover has it already.
    read: Option<Rc<Past>>,
    /// These can't be opened any more.
    gone: Vec<f64>,
    work: Option<Task<()>>,
    leaving: Option<Task<()>>,
    _heard: Subscription,
}
impl EventEmitter<PastEvent> for PastList {}

impl PastList {
    pub fn new(kit: Arc<Kit>, shelf: Shelf, window: &mut Window, cx: &mut Context<Self>) -> PastList {
        let find = cx.new(|cx| Field::new("Find an item or mod", window, cx));
        let heard = cx.subscribe(&find, |_, _, e: &FieldEvent, cx| if matches!(e, FieldEvent::Changed) { cx.notify() });
        let list = PastList { kit, shelf, all: None, find, picked: None, over: None, shown: false, read: None, gone: vec![], work: None, leaving: None, _heard: heard };
        list.reload(cx);
        list
    }
    /// A search was kept since.
    pub fn reload(&self, cx: &mut Context<Self>) {
        let (shelf, poe2) = (self.shelf.clone(), self.kit.data.is_poe2());
        let read = cx.background_spawn(async move { let mut all = read_all(&shelf, poe2); all.reverse(); all });
        cx.spawn(async move |this, cx| {
            let all = read.await;
            let _ = this.update(cx, |this, cx| { this.all = Some(all); cx.notify() });
        }).detach();
    }
    /// Those that fit what was typed: every word of it in the item's name or its mods.
    fn found(&self, cx: &gpui::App) -> Vec<Entry> {
        let typed = self.find.read(cx).text().to_lowercase();
        self.all.iter().flatten().filter(|e| { let of = format!("{} {} {}", e.name, e.mods, e.league).to_lowercase(); typed.split_whitespace().all(|w| of.contains(w)) }).cloned().collect()
    }
    /// The mouse came onto a line, or left it.
    pub(crate) fn point(&mut self, e: &Entry, on: bool, cx: &mut Context<Self>) {
        if on {
            self.over = Some(e.ts);
            if self.picked == Some(e.ts) { return self.leave(Duration::ZERO, cx) }
            self.leaving = None;
            self.open(e.clone(), false, cx);
        } else if self.over == Some(e.ts) {
            (self.over, self.work) = (None, None);
            self.leave(LEAVE, cx);
        }
        cx.notify();
    }
    fn leave(&mut self, wait: Duration, cx: &mut Context<Self>) {
        if !self.shown { self.work = None; return cx.notify() }
        self.leaving = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(wait).await;
            let _ = this.update(cx, |this, cx| { this.shown = false; cx.emit(PastEvent::Leave); cx.notify() });
        }));
    }
    pub(crate) fn pick(&mut self, e: &Entry, cx: &mut Context<Self>) {
        self.leaving = None;
        self.open(e.clone(), true, cx);
    }
    fn open(&mut self, e: Entry, pick: bool, cx: &mut Context<Self>) {
        if self.gone.contains(&e.ts) { return }
        if let Some(p) = self.read.clone().filter(|p| p.entry.key == e.key && p.entry.ts == e.ts) { self.work = None; return self.opened(p, pick, cx) }
        let (kit, shelf, ts) = (self.kit.clone(), self.shelf.clone(), e.ts);
        self.work = Some(cx.spawn(async move |this, cx| {
            if !pick { cx.background_executor().timer(REST).await }
            let read = cx.background_spawn(async move { read_one(&kit, &shelf, e) }).await;
            let _ = this.update(cx, |this, cx| match read {
                Some(p) => { let p = Rc::new(p); this.read = Some(p.clone()); this.opened(p, pick, cx) }
                None => { this.gone.push(ts); this.leave(Duration::ZERO, cx); cx.notify() }
            });
        }));
    }
    fn opened(&mut self, p: Rc<Past>, pick: bool, cx: &mut Context<Self>) {
        self.shown = !pick;
        if pick { self.picked = Some(p.entry.ts) }
        cx.emit(if pick { PastEvent::Pick(p) } else { PastEvent::Show(p) });
        cx.notify();
    }
    #[cfg(any(test, feature = "sample"))]
    pub(super) fn stands(&mut self, all: Vec<Entry>, picked: Option<f64>) { (self.all, self.picked) = (Some(all), picked) }

    fn line(&self, i: usize, e: &Entry, cx: &mut Context<Self>) -> AnyElement {
        let (on, gone) = (self.picked == Some(e.ts), self.gone.contains(&e.ts));
        let (over, click) = (e.clone(), e.clone());
        let ink: Rgba = match e.rarity.as_str() { "Magic" => MAGIC, "Rare" => RARE, "Unique" => UNIQUE, _ => FG };
        div().placed(("past-line", i)).relative().children(woke_ui::places::word(|| format!("past {} {}", e.name, e.price.as_deref().unwrap_or("")))).flex_none().flex().items_start().gap(px(8.)).px(px(12.)).py(px(5.)).border_b_1().border_color(LINE_SOFT).cursor_pointer()
            .when(on, |d| d.bg(ACCENT_SOFT).shadow(vec![shadow(3., 0., 0., 0., ACCENT, true)])).hover(|s| s.bg(ACCENT_SOFT)).when(gone, |d| d.opacity(0.4).cursor_default().tooltip(tip("This one can't be opened any more")))
            .on_hover(cx.listener(move |this, on: &bool, _, cx| this.point(&over, *on, cx)))
            .on_click(cx.listener(move |this, _, _, cx| this.pick(&click, cx)))
            .child(div().flex_none().w(px(40.)).whitespace_nowrap().text_color(DIM).child(crate::chart::clock(e.ts)))
            .child(div().flex_1().min_w_0().flex().flex_col()
                .child(div().flex().child(div().placed(("past-name", i)).min_w_0().truncate().text_color(ink).tooltip(name_tip(&self.kit.data, e.ref_name.clone())).child(e.name.clone())))
                .when(!e.mods.is_empty(), |d| d.child(div().truncate().text_size(XS).text_color(DIM).child(e.mods.clone()))))
            .child(div().flex_none().whitespace_nowrap().map(|d| match &e.price { Some(p) => d.text_color(GOLD_HI).child(p.clone()), None => d.text_color(FAINT).child("–") }))
            .into_any_element()
    }
}

impl Render for PastList {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let _still = crate::as_the_check();
        let found = self.found(cx);
        let mut rows: Vec<AnyElement> = vec![];
        let mut day = String::new();
        for (i, e) in found.iter().enumerate() {
            let its = day_of(e.ts);
            if its != day {
                rows.push(div().flex_none().px(px(12.)).pt(px(8.)).pb(px(2.)).label(SM).text_color(DIM).child(its.clone()).into_any_element());
                day = its;
            }
            rows.push(self.line(i, e, cx));
        }
        let nothing = match &self.all {
            Some(a) if a.is_empty() => Some("Nothing yet. Every search you make in a price check is kept here, the last 200."),
            Some(_) if found.is_empty() => Some("None of them has that."),
            _ => None,
        };
        let focused = self.find.read(cx).is_focused(window);
        div().placed("past-list").relative().occlude().pt(px(24.)).child(div().flex().flex_col().w(px(SIDE_WIDTH)).max_h(relative(1.)).bg(PANEL_2).border_1().border_color(LINE).rounded(px(2.)).overflow_hidden()
            .shadow(vec![shadow(0., 10., 30., 0., ca(0, 0.55), false)]).num(MD).line_height(relative(1.4)).text_color(FG)
            .child(div().flex_none().flex().items_center().gap(px(8.)).px(px(12.)).py(px(6.)).bg(PANEL_SOLID).border_b_1().border_color(LINE).label(MD).text_color(ACCENT).child("Past Searches").child(div().flex_1())
                .child(div().placed("past-close").flex_none().px(px(4.)).text_color(DIM).cursor_pointer().hover(|s| s.text_color(FG)).tooltip(tip("Close")).child(icon('\u{f00d}', px(12.))).on_click(cx.listener(|_, _, _, cx| cx.emit(PastEvent::Close)))))
            .child(div().flex_none().p(px(8.)).border_b_1().border_color(LINE_SOFT).child(well(focused).placed("past-find").h(px(26.)).px(px(8.)).flex().items_center().child(self.find.clone())))
            .children(nothing.map(|n| div().px(px(12.)).py(px(10.)).text_color(DIM).child(n)))
            .child(div().placed("past-lines").min_h_0().max_h(window.viewport_size().height * 0.7).overflow_y_scroll().flex().flex_col().children(rows)))
    }
}
