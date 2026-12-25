//! "Report an issue", a small pop-up over the page, which can still be used and turned: it
//! never sends anything itself. "Open on GitHub" opens a pre-filled issue in the browser,
//! and Preview shows the same one.
use super::{SettingsWindow, small, told};
use crate::feature::Do;
use gpui::{AnyElement, AppContext as _, Bounds, Context, Div, Entity, Focusable as _, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point, ScrollHandle, SharedString, Window, canvas, div, prelude::*, px};
use serde_json::{Value, json};
use std::cell::Cell;
use std::rc::Rc;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::time::Duration;
use woke_ui::parts::bits::{icon_button, toggle};
use woke_ui::parts::choose::segmented;
use woke_ui::parts::look::*;
use woke_ui::places::Placed as _;
use woke_ui::theme::shadow;
use woke_ui::text_input::{Field, FieldEvent};
use woke_window::Say;

/// While typing goes on, the preview waits.
const SOON: Duration = Duration::from_millis(250);

/// Counts what was asked, for every Settings window there was: an answer outlives the window that asked.
static ASKED: AtomicU32 = AtomicU32::new(0);
fn next() -> u32 { ASKED.fetch_add(1, Relaxed) + 1 }
/// What was typed and not sent: the window goes a while after it's shut, and with a change of games.
#[derive(Default)]
struct Draft { title: String, text: String }
impl gpui::Global for Draft {}

pub(super) struct Report {
    title: Entity<Field>,
    text: Entity<Field>,
    idea: bool,
    info: bool,
    log: bool,
    preview: bool,
    /// The last thing it asked.
    nth: u32,
    sent: Option<u32>,
    /// What the preview shows, and the last ask whose answer isn't for it.
    seen: Value,
    since: u32,
    scroll: ScrollHandle,
    /// Where the cursor in the text was when it was last brought into sight.
    caret: Rc<Cell<usize>>,
    /// How much of the room left over is left of it, and above it: it's never outside the window.
    spot: (f32, f32),
    drag: Option<(Point<Pixels>, (f32, f32))>,
    /// Where the window's ground and it were drawn.
    drawn: Rc<Cell<(Bounds<Pixels>, Bounds<Pixels>)>>,
}
/// The room left over beside and above something, in these shares.
fn gap(share: f32) -> Div { let mut d = div().min_w_0().min_h_0(); d.style().flex_grow = Some(share); d }
impl Report {
    fn form(&self, cx: &gpui::App) -> Value {
        json!({ "kind": if self.idea { "idea" } else { "bug" }, "title": self.title.read(cx).text(), "text": self.text.read(cx).text(), "includeInfo": self.info, "includeLog": self.log })
    }
    fn says(&self) -> (&'static str, &'static str) { if self.idea { ("Your idea in a few words", "What would you like it to do?") } else { ("What went wrong, in a few words", "What happened, and what were you doing?") } }
}

impl SettingsWindow {
    /// What was typed before is still there.
    pub(super) fn open_report(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let r = self.report.get_or_insert_with(|| {
            let (title, text) = (cx.new(|cx| Field::new("", w, cx)), cx.new(|cx| Field::lines("", w, cx)));
            let kept = cx.default_global::<Draft>();
            let (was_title, was_text) = (kept.title.clone(), kept.text.clone());
            title.update(cx, |f, cx| f.set(was_title, cx));
            text.update(cx, |f, cx| f.set(was_text, cx));
            for f in [&title, &text] {
                cx.subscribe(f, |this, _, e, cx| if matches!(e, FieldEvent::Changed) {
                    if let Some(r) = &this.report { let d = Draft { title: r.title.read(cx).text().into(), text: r.text.read(cx).text().into() }; cx.set_global(d) }
                    this.preview_soon(cx);
                    cx.notify()
                }).detach()
            }
            Report { title, text, idea: false, info: true, log: false, preview: false, nth: 0, sent: None, seen: Value::Null, since: 0, scroll: ScrollHandle::new(), caret: Rc::default(), spot: (0.5, 0.25), drag: None, drawn: Rc::default() }
        });
        let f = r.title.read(cx).focus_handle(cx);
        self.reporting = true;
        w.focus(&f, cx);
        cx.notify();
    }
    pub(super) fn shut_report(&mut self, cx: &mut Context<Self>) -> bool {
        if let Some(r) = &mut self.report { (r.preview, r.sent, r.drag, r.seen, r.nth) = (false, None, None, Value::Null, next()); r.since = r.nth }
        cx.notify();
        std::mem::take(&mut self.reporting)
    }
    fn preview_soon(&mut self, cx: &mut Context<Self>) {
        let Some(r) = self.report.as_mut().filter(|r| r.preview) else { return };
        r.nth = next();
        let nth = r.nth;
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(SOON).await;
            let _ = this.update(cx, |this, cx| if let Some(r) = this.report.as_ref().filter(|r| r.preview && r.nth == nth) { this.feature.act(Do::Report { nth, form: r.form(cx), open: false }) });
        }).detach();
    }
    fn send_report(&mut self, cx: &mut Context<Self>) {
        let Some(r) = self.report.as_mut().filter(|r| r.sent.is_none()) else { return };
        r.nth = next();
        r.sent = Some(r.nth);
        let what = Do::Report { nth: r.nth, form: r.form(cx), open: true };
        self.feature.act(what);
        cx.notify();
    }
    /// The answer to the one that was to open.
    pub(super) fn hear_report(&mut self, facts: &Value, cx: &mut Context<Self>) {
        let of = &facts["report"];
        let nth = of["nth"].as_u64().unwrap_or(0) as u32;
        if let Some(r) = self.report.as_mut().filter(|r| r.preview && nth > r.since && r.sent != Some(nth)) { r.seen = of.clone() }
        let Some(r) = self.report.as_mut().filter(|r| r.sent.is_some() && of["nth"].as_u64() == r.sent.map(u64::from)) else { return };
        (r.sent, r.since) = (None, nth);
        if let Some(e) = of["error"].as_str() { return cx.emit(Say::Note(format!("Couldn't open GitHub: {e}").into(), None)) }
        let (title, text) = (r.title.clone(), r.text.clone());
        title.update(cx, |f, cx| f.set("", cx));
        text.update(cx, |f, cx| f.set("", cx));
        cx.set_global(Draft::default());
        self.shut_report(cx);
        cx.emit(Say::Note(if of["issue"]["clipboard"].is_string() { "Opened GitHub in your browser. The log is on your clipboard: paste it into the issue." } else { "Opened GitHub in your browser." }.into(), None));
    }

    fn drag_report(&mut self, to: Point<Pixels>, cx: &mut Context<Self>) {
        let Some(r) = &mut self.report else { return };
        let (Some((from, spot)), (room, card)) = (r.drag, r.drawn.get()) else { return };
        let share = |was: f32, by: Pixels, free: Pixels| if free > px(1.) { (was + by / free).clamp(0., 1.) } else { was };
        r.spot = (share(spot.0, to.x - from.x, room.size.width - card.size.width), share(spot.1, to.y - from.y, room.size.height - card.size.height));
        cx.notify();
    }
    pub(super) fn draw_report(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let Some(r) = &self.report else { return div().into_any_element() };
        let (like, like_text) = r.says();
        let empty = r.title.read(cx).text().trim().is_empty() && r.text.read(cx).text().trim().is_empty();
        let off = empty || r.sent.is_some();
        let boxed = |f: &Entity<Field>, name: &'static str, like: &'static str, tall: bool, cx: &mut Context<Self>| {
            f.update(cx, |f, _| f.set_placeholder(like));
            let to = f.focus_handle(cx);
            div().placed(name).cursor_text().on_mouse_down(gpui::MouseButton::Left, move |_, w, cx| { w.prevent_default(); if !to.is_focused(w) { w.focus(&to, cx) } }).flex().flex_none().w_full().px(px(8.)).py(px(4.)).when(tall, |d| d.min_h(px(80.))).bg(WELL).border_1().border_color(WELL_LINE).rounded(px(2.)).body(MD).child(f.clone())
        };
        let (title, text) = (r.title.clone(), r.text.clone());
        let kind = segmented("report-kind", r.idea, &[(false, "Bug", None, GOLD_HI), (true, "Idea", None, GOLD_HI)], told(cx, |this, idea, _, cx| { if let Some(r) = &mut this.report { r.idea = idea } this.preview_soon(cx); cx.notify() }));
        let switches = div().flex().flex_wrap().gap(px(20.))
            .child(toggle("report-info", r.info, "Include app info", told(cx, |this, on, _, cx| { if let Some(r) = &mut this.report { r.info = on } this.preview_soon(cx); cx.notify() })).tooltip(woke_ui::widgets::tip("Version, Windows, tools on and league")))
            .child(toggle("report-log", r.log, "Include recent log", told(cx, |this, on, _, cx| { if let Some(r) = &mut this.report { r.log = on } this.preview_soon(cx); cx.notify() })).tooltip(woke_ui::widgets::tip("The app's recent log, with your names and folders hidden")));
        let preview = r.preview.then(|| {
            let (of, issue) = (&r.seen, &r.seen["issue"]);
            let t = |k: &str| issue[k].as_str().unwrap_or("").to_string();
            let room = div().flex().flex_none().flex_col().gap(px(6.)).body(MD);
            if let Some(e) = of["error"].as_str() { return room.text_color(DOWN).child(format!("Couldn't build the preview: {e}")) }
            if !issue.is_object() { return room.text_color(DIM).child("…") }
            room.child(div().text_color(DIM).child(format!("Title: {} · Label: {}", t("title"), t("labels"))))
                .when(issue["clipboard"].is_string(), |d| d.child(div().text_color(GOLD).child(format!("The log is too long for a link: the issue gets its last {} of {} lines, and the whole log goes to your clipboard to paste.", issue["logLinesShown"], issue["logLines"]))))
                .child(div().id("report-body").max_h(px(220.)).overflow_y_scroll().p(px(8.)).bg(WELL).border_1().border_color(WELL_LINE).rounded(px(2.)).num(SM).text_color(DIM).child(t("body")))
        });
        let (previews, preview_words) = (r.preview, if r.preview { "Hide preview" } else { "Preview" });
        let foot = div().flex().flex_none().items_center().gap(px(8.))
            .child(small("report-preview", preview_words).on_click(cx.listener(move |this, _, _, cx| { if let Some(r) = &mut this.report { (r.preview, r.seen) = (!previews, Value::Null); r.since = r.nth } this.preview_soon(cx); cx.notify() })))
            .child(div().flex_1())
            .child(small("report-cancel", "Cancel").on_click(cx.listener(|this, _, _, cx| { this.shut_report(cx); })))
            .child(small("report-send", "Open on GitHub").when(off, |b| b.opacity(0.45).cursor_default()).when(!off, |b| b.on_click(cx.listener(|this, _, _, cx| this.send_report(cx)))));
        let head = div().placed("report-head").flex().flex_none().items_center().gap(px(8.)).pl(px(12.)).pr(px(8.)).py(px(8.)).cursor_grab().border_b_1().border_color(LINE)
            .on_mouse_down(MouseButton::Left, cx.listener(|this, e: &MouseDownEvent, _, cx| if let Some(r) = &mut this.report { r.drag = Some((e.position, r.spot)); cx.notify() }))
            .child(icon('\u{f188}', px(14.)).text_color(GOLD)).child(div().flex_1().label(LG).text_color(GOLD_HI).child("Report an issue"))
            .child(div().on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation()).child(icon_button("report-shut", '\u{f00d}', "Close").on_click(cx.listener(|this, _, _, cx| { this.shut_report(cx); }))));
        let form = div().id("report-form").flex().flex_col().min_h_0().overflow_y_scroll().track_scroll(&r.scroll).gap(px(10.)).p(px(12.))
            .child(div().flex().flex_none().child(kind)).child(boxed(&title, "report-title", like, false, cx)).child(boxed(&text, "report-text", like_text, true, cx)).child(switches.flex_none()).children(preview)
            .child(div().flex_none().body(MD).text_color(DIM).child(SharedString::from("Opens a pre-filled issue on GitHub in your browser. You can edit it there before sending. Needs a GitHub account.")));
        let (rooms, cards) = (r.drawn.clone(), r.drawn.clone());
        let (typed, caret, scroll) = (text.clone(), r.caret.clone(), r.scroll.clone());
        let card = div().placed("report").relative().occlude().flex().flex_none().flex_col().w(px(440.)).max_w_full().max_h_full().bg(woke_ui::theme::POPUP).border_1().border_color(FRAME).rounded(px(3.)).shadow(vec![shadow(0., 8., 24., 0., ca(0, 0.7), false)])
            .child(canvas(move |b, _, _| cards.set((cards.get().0, b)), |_, _, _, _| {}).absolute().size_full())
            .child(head).child(form)
            // The text grows with its lines, and the form scrolls: where one types stays in sight.
            .child(canvas(|_, _, _| (), move |_, _, w, cx| {
                let f = typed.read(cx);
                let Some((_, line)) = f.caret().filter(|c| f.is_focused(w) && c.0 != caret.replace(c.0)) else { return };
                let view = scroll.bounds();
                let by = if line.bottom() > view.bottom() - px(12.) { view.bottom() - px(12.) - line.bottom() } else if line.top() < view.top() + px(12.) { view.top() + px(12.) - line.top() } else { return };
                scroll.set_offset(gpui::point(px(0.), scroll.offset().y + by));
                w.on_next_frame(|w, _| w.refresh());
            }).absolute().size_0())
            .child(foot.px(px(12.)).pb(px(12.)));
        // Dragged, it hears the mouse everywhere.
        let ears = r.drag.map(|_| {
            let me = cx.entity();
            canvas(|_, _, _| (), move |_, _, w, _| {
                let it = me.clone();
                let stop = |this: &mut Self, cx: &mut Context<Self>| { if let Some(r) = &mut this.report { r.drag = None } cx.notify() };
                w.on_mouse_event(move |e: &MouseMoveEvent, phase, _, cx| if phase.capture() {
                    let held = e.pressed_button == Some(MouseButton::Left);
                    it.update(cx, |this, cx| if held { this.drag_report(e.position, cx) } else { stop(this, cx) });
                });
                w.on_mouse_event(move |_: &MouseUpEvent, phase, _, cx| if phase.capture() { me.update(cx, stop) });
            }).absolute().size_0()
        });
        let (x, y) = r.spot;
        div().absolute().top_0().left_0().size_full().p(px(12.)).flex()
            .child(canvas(move |b, _, _| rooms.set((b, rooms.get().1)), |_, _, _, _| {}).absolute().top(px(12.)).left(px(12.)).right(px(12.)).bottom(px(12.)))
            .child(gap(x)).child(div().flex().flex_col().flex_none().h_full().max_w_full().child(gap(y)).child(card).child(gap(1. - y))).child(gap(1. - x)).children(ears).into_any_element()
    }
}
