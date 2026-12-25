//! The Challenges window: the list with your progress, and the guide's page
//! beside it. What was read and what your profile said are the feature's; the
//! window has the guide's page and the filter.
mod dock;

pub use dock::ChallengesIcon;

use crate::KIND;
use crate::feature::{Challenges, Do, LIST, Problem, State, first};
use crate::pages::{READ_GUIDE, READ_PROFILE, scroll_to, skin, tick, toggle, told};
use crate::progress::{Row, reward_tip, rewards};
use futures::StreamExt;
use gpui::{AnyElement, App, ClickEvent, Context, Div, Entity, EventEmitter, FocusHandle, Focusable, IntoElement, PathBuilder, Pixels, Render, ScrollHandle, SharedString, Subscription, Window, canvas, div, point, prelude::*, px, relative};
use serde_json::Value;
use std::sync::Arc;
use std::time::Duration;
use woke_base::text::trim;
use woke_feature::Handle;
use woke_pages::sites::styles;
use woke_ui::parts::bits::icon_button;
use woke_ui::parts::look::*;
use woke_ui::parts::on;
use woke_ui::parts::reach::ByKey as _;
use woke_ui::parts::scrollbar::scrollbar;
use woke_ui::parts::search::search;
use woke_ui::parts::states::{Tone, banner, chip_button, no_match, skeleton};
use woke_ui::places::Placed as _;
use woke_ui::text_input::{Field, FieldEvent};
use woke_ui::widgets::{button, tip, whole};
use woke_window::site::{self, News, Site, SiteEvent, Wish};
use woke_window::{At, Beside, Body, Head, Say, Spec, Tall};

/// With the guide, so much of the game's window.
const WIDE: f32 = 0.7;
const TALL: f32 = 0.85;
/// The guide's ticks can change on its page too.
const LOOKS: Duration = Duration::from_millis(1500);
const PROFILE_LOOKS: Duration = Duration::from_secs(1);

/// Your profile's page goes by the feature's state: one line in `sites` of crates/app/src/features.rs.
pub fn led(of: &Handle<Challenges>, cx: &mut App) {
    fn wish(s: &State) -> Option<Wish> { s.reads.as_ref().map(|(url, visit)| Wish { url: url.clone(), visit: *visit, reads: Some((READ_PROFILE, PROFILE_LOOKS)) }) }
    fn tell(visit: u32, news: News) -> Option<Do> { Some(Do::Profile(visit, match news { News::Read(v) => Some(v), News::Over => None })) }
    site::led_by(KIND, of, wish, tell, cx)
}

pub struct ChallengesWindow {
    of: Handle<Challenges>,
    focus: FocusHandle,
    guide: Entity<Site>,
    /// The address it was sent to.
    sent: String,
    filter: Entity<Field>,
    /// Ticks on their way into the page.
    ticking: Option<u32>,
    scroll: ScrollHandle,
    seen: bool,
    _heard: [Subscription; 3],
}
impl EventEmitter<Say> for ChallengesWindow {}
impl Focusable for ChallengesWindow { fn focus_handle(&self, _: &App) -> FocusHandle { self.focus.clone() } }

impl ChallengesWindow {
    pub fn new(of: Handle<Challenges>, _: At, w: &mut Window, cx: &mut Context<Self>) -> ChallengesWindow {
        let mut rings = of.watch();
        cx.spawn(async move |this, cx| while rings.next().await.is_some() { if this.update(cx, |this, cx| { this.ticks(cx); cx.notify() }).is_err() { break } }).detach();
        let filter = cx.new(|cx| Field::new("Filter challenges", w, cx));
        let guide = Site::new(KIND, cx);
        let _heard = [cx.subscribe(&filter, |_, _, e, cx| if matches!(e, FieldEvent::Changed) { cx.notify() }), cx.observe(&guide, |_, _, cx| cx.notify()), cx.subscribe(&guide, |this, _, e, cx| this.hear(e, cx))];
        ChallengesWindow { of, focus: cx.focus_handle(), guide, sent: String::new(), filter, ticking: None, scroll: ScrollHandle::new(), seen: false, _heard }
    }
    fn state(&self) -> Arc<State> { self.of.state().unwrap_or_default() }
    fn hear(&mut self, e: &SiteEvent, cx: &mut Context<Self>) {
        match e {
            SiteEvent::Ready => {
                // The site's look stays out; its words and tick buttons stay in.
                let css = styles(&skin(&hex(PANEL_2)));
                self.guide.update(cx, |s, cx| s.run(css, cx)).detach();
                // Loaded again it's where you were. It's read a moment later: by then it has put its ticks back.
                if let Some(at) = self.state().here.clone() { self.guide.update(cx, |s, cx| s.run(scroll_to(&at), cx)).detach() }
            }
            SiteEvent::Read(v) => self.read(v, cx),
            // Its browser ended: it comes back by itself, the reading doesn't.
            SiteEvent::Over => self.reads(cx),
            SiteEvent::Failed | SiteEvent::Used | SiteEvent::Key(_) => {}
        }
    }
    fn reads(&self, cx: &mut Context<Self>) { let on = self.seen; self.guide.update(cx, |s, cx| s.read(on.then_some((READ_GUIDE, LOOKS)), cx)) }
    fn read(&mut self, answer: &Value, cx: &mut Context<Self>) {
        let Some(rows) = told(answer).filter(|r| !r.is_empty()) else { return };
        self.of.act(Do::Guide(rows));
        self.ticks(cx)
    }
    /// The page was just read, or is soon: one that isn't there answers so, and the next read tries again.
    fn ticks(&mut self, cx: &mut Context<Self>) {
        if !self.seen { return }
        let Some((n, all)) = self.state().ticks.clone().filter(|t| self.ticking != Some(t.0)) else { return };
        self.ticking = Some(n);
        let code = all.iter().map(|n| tick(*n)).collect::<Vec<_>>().join(";\n");
        self.runs(code, move |this, done| { this.ticking = None; if done { this.of.act(Do::Ticked(n)) } }, cx)
    }
    /// Now, not at the next turn.
    fn look(&mut self, cx: &mut Context<Self>) {
        let said = self.guide.update(cx, |s, cx| s.run(READ_GUIDE, cx));
        cx.spawn(async move |this, cx| if let Ok(v) = said.await { let _ = this.update(cx, |this, cx| this.read(&v, cx)); }).detach()
    }
    /// Runs it on the guide's page, and then reads that.
    fn runs(&mut self, code: String, then: impl FnOnce(&mut Self, bool) + 'static, cx: &mut Context<Self>) {
        let said = self.guide.update(cx, |s, cx| s.run(code, cx));
        cx.spawn(async move |this, cx| { let done = said.await.is_ok(); let _ = this.update(cx, |this, cx| { then(this, done); if done { this.look(cx) } }); }).detach()
    }
    fn go_to(&mut self, anchor: String, cx: &mut Context<Self>) {
        if anchor.is_empty() { return }
        self.guide.update(cx, |s, cx| s.run(scroll_to(&anchor), cx)).detach();
        self.of.act(Do::Here(anchor));
    }
    fn problem(&self, s: &State) -> Option<AnyElement> {
        let p = s.problem.as_ref()?;
        let (words, more) = match p {
            Problem::NoAccount => ("Set your account name in Settings under Challenge guide to sync. Manual ticks still work.".to_string(), None),
            Problem::Nobody(who) => (format!("No profile found for {who}. Check the account name in Settings."), None),
            Problem::Private => ("Profile challenges may be private".into(), Some("No challenges visible on your profile. It may be private: public profiles are needed to sync.")),
            Problem::Failed => ("Couldn't read your profile".into(), None),
            Problem::Other => ("Your profile's challenges don't match this guide. It may be for another league.".into(), None),
        };
        let (again, privacy) = (self.of.clone(), self.of.clone());
        let mut ends = vec![];
        if *p != Problem::NoAccount { ends.push(button("again").reach().gap(px(5.)).child(icon('\u{f01e}', XS)).child("Try again").on_click(move |_, _, _| again.act(Do::Sync)).into_any_element()) }
        if *p == Problem::Private { ends.push(icon_button("privacy", '\u{f35d}', "Open your privacy settings on pathofexile.com").on_click(move |_, _, _| privacy.act(Do::Privacy)).into_any_element()) }
        Some(banner(Tone::Warn, words, vec![]).flex_wrap().placed("problem").when_some(more, |d, m| d.tooltip(tip(m))).children((!ends.is_empty()).then(|| div().flex().flex_none().items_center().gap(px(6.)).ml_auto().children(ends))).into_any_element())
    }
    fn row(&self, r: &Row, here: bool, next: bool, cx: &mut Context<Self>) -> AnyElement {
        let (n, part, anchor) = (r.n, r.part(), r.anchor.clone());
        let sign = if next { diamond(px(9.)).into_any_element() } else if r.done { icon('\u{f00c}', XS).text_color(ACCENT).into_any_element() } else { outline_icon('\u{f111}', XS).text_color(DIM).into_any_element() };
        let tick = div().placed(SharedString::from(format!("tick-{n}"))).flex().flex_none().items_center().justify_center().w(px(20.)).h(px(20.)).rounded(px(2.)).cursor_pointer().reach().hover(|s| s.bg(PANEL_2)).child(sign)
            .tooltip(tip(if r.done { "Mark as not done" } else { "Mark as done" }))
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| { cx.stop_propagation(); this.runs(toggle(n), |_, _| {}, cx) }));
        div().placed(SharedString::from(format!("challenge-{n}"))).relative().flex().flex_none().items_center().gap(px(6.)).pl(px(6.)).pr(px(12.)).pt(px(2.)).pb(px(if part.is_some() { 6. } else { 2. })).num(MD).cursor_pointer().reach()
            .text_color(if r.done { DIM } else { FG }).when(here || next, |d| d.bg(ACCENT_SOFT)).when(!here && !next, |d| d.hover(|s| s.bg(PANEL_3)))
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.go_to(anchor.clone(), cx)))
            .children(next.then(|| div().placed("next").absolute().left_0().top_0().bottom_0().w(px(2.)).bg(ACCENT)))
            .child(tick).child(whole(SharedString::from(format!("name-{n}")), format!("{n} {}", r.name)).flex_1())
            .children(r.have.zip(r.need).filter(|_| !r.done).map(|(have, need)| div().flex_none().num(XS).text_color(if part.is_some() { FG } else { DIM }).child(format!("{have}/{need}"))))
            .children(part.map(|p| div().absolute().left(px(6.)).right(px(8.)).bottom(px(1.)).h(px(3.)).child(div().h_full().w(relative(p as f32)).rounded(px(2.)).bg(ACCENT))))
            .into_any_element()
    }
    fn rows(&self, s: &State, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let all = &s.merged.rows;
        if all.is_empty() { return vec![skeleton("challenges", 8).into_any_element()] }
        let typed = self.filter.read(cx).text().to_string();
        let next = all.iter().find(|r| !r.done);
        let mut list: Vec<&Row> = all.iter().filter(|r| r.found(&typed) && !(s.hide_done && r.done)).collect();
        // The next one leads the list.
        if let Some(i) = next.and_then(|n| list.iter().position(|r| std::ptr::eq(*r, n))) { list[..=i].rotate_right(1) }
        if !list.is_empty() { return list.into_iter().map(|r| self.row(r, s.here.as_ref() == Some(&r.anchor), next.is_some_and(|n| std::ptr::eq(n, r)), cx)).collect() }
        if !trim(&typed).is_empty() && !all.iter().any(|r| r.found(&typed)) {
            let me = cx.weak_entity();
            return vec![no_match(&typed, None, on(move |(), _: &mut Window, cx: &mut App| { let _ = me.update(cx, |this, cx| this.filter.update(cx, |f, cx| f.set(String::new(), cx))); })).into_any_element()]
        }
        vec![div().placed("all-hidden").px(px(12.)).py(px(6.)).num(SM).text_color(DIM).child("The matches are done (hidden).").into_any_element()]
    }
}

fn hex(c: gpui::Rgba) -> String { let b = |v: f32| (v * 255.).round() as u8; format!("#{:02x}{:02x}{:02x}", b(c.r), b(c.g), b(c.b)) }
fn diamond(size: Pixels) -> Div {
    div().flex_none().size(size).child(canvas(|_, _, _| (), |b, _, w, _| {
        let (c, r) = (b.center(), b.size.width / 2.);
        let mut p = PathBuilder::fill();
        p.move_to(point(c.x, c.y - r));
        for to in [point(c.x + r, c.y), point(c.x, c.y + r), point(c.x - r, c.y)] { p.line_to(to) }
        if let Ok(p) = p.build() { w.paint_path(p, ACCENT) }
    }).size_full())
}
/// How many are done, with a mark at each reward.
fn bar(done: usize, total: usize) -> AnyElement {
    let at = |n: usize| relative(n as f32 / total as f32);
    div().placed("progress").flex().flex_none().items_center().gap(px(6.)).num(XS).text_color(FG).whitespace_nowrap().child(done.to_string())
        .child(div().relative().w(px(96.)).h(px(4.)).child(div().id("done").absolute().top(px(-4.)).left_0().w_full().h(px(12.)).tooltip(tip(format!("{done} of {total} done"))))
            .child(div().absolute().size_full().rounded(px(2.)).bg(PANEL_3)).child(div().absolute().left_0().top_0().bottom_0().w(at(done)).rounded(px(2.)).bg(ACCENT))
            .children(rewards(total).into_iter().map(|n| div().placed(SharedString::from(format!("reward-{n}"))).absolute().left(at(n)).top(px(-4.)).ml(px(-3.)).w(px(7.)).h(px(12.)).flex().justify_center().items_center()
                .child(div().w(px(1.)).h(px(8.)).bg(if done >= n { PANEL_2 } else { FAINT })).tooltip(tip(reward_tip(n, done))))))
        .child(div().text_color(FAINT).child(total.to_string())).into_any_element()
}

impl Body for ChallengesWindow {
    const KIND: &'static str = KIND;
    fn spec(_: bool) -> Spec { Spec { title: "Challenges", picture: Some("/images/art/ez-myrae-tome.png"), width: LIST, tall: Tall::Share(TALL), least: (220., 260.) } }
    fn first(_: bool) -> Value { first() }
    fn head(&mut self, _: &mut Window, _: &mut Context<Self>) -> Head {
        let s = self.state();
        let (sync, out) = (self.of.clone(), self.of.clone());
        let says = match s.synced { Some(at) => { let (h, m) = woke_clock::time_of_day(at); format!("Sync from your profile (last {h:02}:{m:02})") } None => "Sync from your profile".into() };
        let rows = &s.merged.rows;
        let mut buttons = vec![];
        if !rows.is_empty() { buttons.push(bar(rows.iter().filter(|r| r.done).count(), rows.len())) }
        buttons.push(icon_button("sync", '\u{f2f1}', says).when(s.reads.is_some(), |d| d.opacity(0.35)).on_click(move |_, _, _| sync.act(Do::Sync)).into_any_element());
        buttons.push(icon_button("browser", '\u{f35d}', "Open in your browser").on_click(move |_, _, _| out.act(Do::Browser)).into_any_element());
        Head { title: s.title.clone().map(Into::into), busy: s.reads.is_some(), hotkey: s.hotkey.clone(), keys: vec![("/", "Filter")], buttons, ..Head::default() }
    }
    fn beside(&mut self, w: &mut Window, cx: &mut Context<Self>) -> Option<Beside> {
        let s = self.state();
        if s.guide.is_empty() { return None }
        if s.guide != self.sent { self.sent = s.guide.clone(); self.guide.update(cx, |p, cx| p.go(s.guide.clone(), cx)) }
        let screen = w.viewport_size();
        let list = LIST * woke_ui::look::now().panel_zoom(f32::from(screen.height)) / f32::from(screen.width).max(1.);
        Some(Beside { width: (WIDE - list).max(0.3), tall: TALL, view: div().flex_1().min_h_0().child(site::pane(&self.guide, cx)).into_any_element() })
    }
    fn shown(&mut self, on: bool, cx: &mut Context<Self>) {
        self.seen = on;
        self.reads(cx);
        if on { self.of.act(Do::Opened) }
    }
    fn search_box(&self) -> Option<Entity<Field>> { Some(self.filter.clone()) }
}

impl Render for ChallengesWindow {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let s = self.state();
        let done = s.merged.rows.iter().filter(|r| r.done).count();
        let rows = self.rows(&s, cx);
        div().flex().flex_col().flex_1().min_h_0().children(self.problem(&s))
            .child(div().flex().flex_none().items_center().gap(px(4.)).p(px(6.)).child(div().flex_1().min_w_0().child(search(&self.filter, 0., w, cx)))
                .child(chip_button("hide-done", s.hide_done).child(icon('\u{f00c}', XS)).child(format!("Done {done}")).tooltip(tip(if s.hide_done { "Show finished" } else { "Hide finished" })).on_click({ let (of, on) = (self.of.clone(), !s.hide_done); move |_, _, _| of.act(Do::HideDone(on)) })))
            .child(div().relative().flex().flex_col().flex_1().min_h_0()
                .child(div().placed("list").flex().flex_col().flex_1().min_h_0().overflow_y_scroll().track_scroll(&self.scroll).children(rows)).child(scrollbar("list-bar", &self.scroll, w, cx)))
            .child(div().flex_none().px(px(8.)).py(px(4.)).num(XS).text_color(DIM).child("Guide by CraniumCarnage"))
    }
}
