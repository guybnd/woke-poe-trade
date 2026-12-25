//! "Report an issue", in place of the page: it never sends anything itself. "Open on
//! GitHub" opens a pre-filled issue in the browser, and Preview shows the same one.
use super::{SettingsWindow, small, told};
use crate::feature::Do;
use gpui::{AnyElement, AppContext as _, Context, Entity, Focusable as _, SharedString, Window, div, prelude::*, px};
use serde_json::{Value, json};
use std::time::Duration;
use woke_ui::parts::bits::{icon_button, toggle};
use woke_ui::parts::choose::segmented;
use woke_ui::parts::look::*;
use woke_ui::places::Placed as _;
use woke_ui::text_input::{Field, FieldEvent};
use woke_window::Say;

/// While typing goes on, the preview waits.
const SOON: Duration = Duration::from_millis(250);

pub(super) struct Report {
    title: Entity<Field>,
    text: Entity<Field>,
    idea: bool,
    info: bool,
    log: bool,
    preview: bool,
    /// Counts what was asked: only the last one's answer is shown.
    nth: u32,
    sent: Option<u32>,
}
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
            for f in [&title, &text] { cx.subscribe(f, |this, _, e, cx| if matches!(e, FieldEvent::Changed) { this.preview_soon(cx); cx.notify() }).detach() }
            Report { title, text, idea: false, info: true, log: false, preview: false, nth: 0, sent: None }
        });
        let f = r.title.read(cx).focus_handle(cx);
        self.reporting = true;
        self.scroll.set_offset(Default::default());
        w.focus(&f, cx);
        cx.notify();
    }
    pub(super) fn shut_report(&mut self, cx: &mut Context<Self>) -> bool {
        if let Some(r) = &mut self.report { (r.preview, r.sent) = (false, None); r.nth += 1 }
        cx.notify();
        std::mem::take(&mut self.reporting)
    }
    fn preview_soon(&mut self, cx: &mut Context<Self>) {
        let Some(r) = self.report.as_mut().filter(|r| r.preview) else { return };
        r.nth += 1;
        let nth = r.nth;
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(SOON).await;
            let _ = this.update(cx, |this, cx| if let Some(r) = this.report.as_ref().filter(|r| r.preview && r.nth == nth) { this.feature.act(Do::Report { nth, form: r.form(cx), open: false }) });
        }).detach();
    }
    fn send_report(&mut self, cx: &mut Context<Self>) {
        let Some(r) = self.report.as_mut().filter(|r| r.sent.is_none()) else { return };
        r.nth += 1;
        r.sent = Some(r.nth);
        let what = Do::Report { nth: r.nth, form: r.form(cx), open: true };
        self.feature.act(what);
        cx.notify();
    }
    /// The answer to the one that was to open.
    pub(super) fn hear_report(&mut self, facts: &Value, cx: &mut Context<Self>) {
        let of = &facts["report"];
        let Some(r) = self.report.as_mut().filter(|r| r.sent.is_some() && of["nth"].as_u64() == r.sent.map(u64::from)) else { return };
        r.sent = None;
        if let Some(e) = of["error"].as_str() { return cx.emit(Say::Note(format!("Couldn't open GitHub: {e}").into(), None)) }
        let (title, text) = (r.title.clone(), r.text.clone());
        title.update(cx, |f, cx| f.set("", cx));
        text.update(cx, |f, cx| f.set("", cx));
        self.shut_report(cx);
        cx.emit(Say::Note(if of["issue"]["clipboard"].is_string() { "Opened GitHub in your browser. The log is on your clipboard: paste it into the issue." } else { "Opened GitHub in your browser." }.into(), None));
    }

    pub(super) fn draw_report(&mut self, facts: &Value, cx: &mut Context<Self>) -> AnyElement {
        let Some(r) = &self.report else { return div().into_any_element() };
        let (like, like_text) = r.says();
        let empty = r.title.read(cx).text().trim().is_empty() && r.text.read(cx).text().trim().is_empty();
        let off = empty || r.sent.is_some();
        let boxed = |f: &Entity<Field>, name: &'static str, like: &'static str, tall: bool, cx: &mut Context<Self>| {
            f.update(cx, |f, _| f.set_placeholder(like));
            let to = f.focus_handle(cx);
            div().placed(name).cursor_text().on_mouse_down(gpui::MouseButton::Left, move |_, w, cx| { w.prevent_default(); if !to.is_focused(w) { w.focus(&to, cx) } }).flex().flex_none().w_full().px(px(8.)).py(px(4.)).when(tall, |d| d.min_h(px(120.))).bg(WELL).border_1().border_color(WELL_LINE).rounded(px(2.)).body(MD).child(f.clone())
        };
        let (title, text) = (r.title.clone(), r.text.clone());
        let kind = segmented("report-kind", r.idea, &[(false, "Bug", None, GOLD_HI), (true, "Idea", None, GOLD_HI)], told(cx, |this, idea, _, cx| { if let Some(r) = &mut this.report { r.idea = idea } this.preview_soon(cx); cx.notify() }));
        let switches = div().flex().flex_wrap().gap(px(20.))
            .child(toggle("report-info", r.info, "Include app info", told(cx, |this, on, _, cx| { if let Some(r) = &mut this.report { r.info = on } this.preview_soon(cx); cx.notify() })).tooltip(woke_ui::widgets::tip("Version, Windows, tools on and league")))
            .child(toggle("report-log", r.log, "Include recent log", told(cx, |this, on, _, cx| { if let Some(r) = &mut this.report { r.log = on } this.preview_soon(cx); cx.notify() })).tooltip(woke_ui::widgets::tip("The app's recent log, with your names and folders hidden")));
        let preview = r.preview.then(|| {
            let (of, issue) = (&facts["report"], &facts["report"]["issue"]);
            let t = |k: &str| issue[k].as_str().unwrap_or("").to_string();
            let room = div().flex().flex_none().flex_col().gap(px(6.)).body(MD);
            if let Some(e) = of["error"].as_str() { return room.text_color(DOWN).child(format!("Couldn't build the preview: {e}")) }
            if !issue.is_object() { return room.text_color(DIM).child("…") }
            room.child(div().text_color(DIM).child(format!("Title: {} · Label: {}", t("title"), t("labels"))))
                .when(issue["clipboard"].is_string(), |d| d.child(div().text_color(GOLD).child(format!("The log is too long for a link: the issue gets its last {} of {} lines, and the whole log goes to your clipboard to paste.", issue["logLinesShown"], issue["logLines"]))))
                .child(div().id("report-body").max_h(px(260.)).overflow_y_scroll().p(px(8.)).bg(WELL).border_1().border_color(WELL_LINE).rounded(px(2.)).num(SM).text_color(DIM).child(t("body")))
        });
        let (previews, preview_words) = (r.preview, if r.preview { "Hide preview" } else { "Preview" });
        let foot = div().flex().flex_none().items_center().gap(px(8.))
            .child(small("report-preview", preview_words).on_click(cx.listener(move |this, _, _, cx| { if let Some(r) = &mut this.report { r.preview = !previews } this.preview_soon(cx); cx.notify() })))
            .child(div().flex_1())
            .child(small("report-cancel", "Cancel").on_click(cx.listener(|this, _, _, cx| { this.shut_report(cx); })))
            .child(small("report-send", "Open on GitHub").when(off, |b| b.opacity(0.45)).when(!off, |b| b.on_click(cx.listener(|this, _, _, cx| this.send_report(cx)))));
        div().flex().flex_none().flex_col().gap(px(12.)).max_w(px(640.))
            .child(div().flex().flex_none().items_center().gap(px(10.)).pb(px(10.)).border_b_1().border_color(LINE).child(icon('\u{f188}', px(18.)).text_color(GOLD)).child(div().flex_1().label(px(20.)).text_color(c(0xe3c48d)).child("Report an issue"))
                .child(icon_button("report-shut", '\u{f00d}', "Close").on_click(cx.listener(|this, _, _, cx| { this.shut_report(cx); }))))
            .child(div().flex().child(kind)).child(boxed(&title, "report-title", like, false, cx)).child(boxed(&text, "report-text", like_text, true, cx)).child(switches).children(preview)
            .child(div().body(MD).text_color(DIM).child(SharedString::from("Opens a pre-filled issue on GitHub in your browser. You can edit it there before sending. Needs a GitHub account."))).child(foot).into_any_element()
    }
}
