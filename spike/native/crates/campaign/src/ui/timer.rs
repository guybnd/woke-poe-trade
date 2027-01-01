//! The run timer's window: the run you're on by act, its timeline, and past runs.
use woke_ui::parts::moves::Folds as _;
use super::review::{Looked, View, review};
use super::*;
use crate::feature::{Do, Found, Levelling, Looking, Shown, TIMER, Times};
use crate::runs::{RowState, Run};
use crate::timer::{Look, grouped};
use gpui::{AnyElement, ClickEvent, Context, EventEmitter, FocusHandle, Focusable, MouseButton, MouseDownEvent, Task};
use serde_json::{Value, json};
use std::sync::Arc;
use std::time::Duration;
use woke_feature::Handle;
use woke_settings::Game;
use woke_ui::parts::bits::{empty, icon_button};
use woke_ui::parts::blocks::At as BlockAt;
use woke_ui::parts::popup::{Entry, click_menu, item, open_menu};
use woke_ui::parts::tabs::{page, tab, tabs};
use woke_ui::widgets::{Act, tip_acts};
use woke_window::{At, Body, Head, Say, Spec, Tall};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tab { Splits, Timeline, Past }

const ROUGH: &str = "Timed before town and AFK time were kept: this still has them in";
const SPLIT: f32 = 58.;
const TOTAL: f32 = 70.;

pub struct TimerWindow {
    runs: Handle<Levelling>,
    at: At,
    focus: FocusHandle,
    tab: Tab,
    /// The past run that is looked at.
    past: Option<i64>,
    view: View,
    lit: Option<BlockAt>,
    seen: bool,
    /// Whose timeline the feature was last asked for, and which start of it.
    asked: (i64, Option<i64>),
    /// The next second.
    beat: Option<Task<()>>,
}
impl EventEmitter<Say> for TimerWindow {}
impl Focusable for TimerWindow { fn focus_handle(&self, _: &App) -> FocusHandle { self.focus.clone() } }
impl Body for TimerWindow {
    const KIND: &'static str = TIMER;
    fn spec(_: bool) -> Spec { Spec { title: "Run Timer", width: 336. * widened(), tall: Tall::Fits(0.6), least: (300. * widened(), 220.), ..Spec::default() } }
    fn first(_: bool) -> Value { json!({ "wmTitle": "Run timer", "anchor": { "pos": "tc", "x": 50, "y": 1 }, "autoStart": true, "charName": "", "subSplits": true, "hotkeyPause": null, "hotkeySplits": null }) }
    fn head(&mut self, _: &mut Window, cx: &mut Context<Self>) -> Head {
        let Some(s) = self.now() else { return Head::default() };
        let Some(t) = &s.timer else { return Head::default() };
        let run = t.st.run.as_ref();
        let title = self.looked_back(t).or(run).map(|r| if r.char_name.is_empty() { "Unnamed Run".into() } else { SharedString::from(r.char_name.clone()) });
        let buttons = match run.filter(|r| !r.finished) {
            None => vec![self.button("start", '\u{f04b}', "Start a run now", || Do::Start)],
            Some(r) => vec![
                if r.going() { self.button("pause", '\u{f04c}', "Pause", || Do::Pause) } else { self.button("pause", '\u{f04b}', "Resume", || Do::Pause) },
                self.button("end", '\u{f11e}', t.rules.end_title(), || Do::End),
            ],
        };
        let _ = cx;
        Head { title, buttons, ..Head::default() }
    }
    fn go(&mut self, to: &Value, _: &mut Window, cx: &mut Context<Self>) {
        self.past = None;
        self.tab = match to["tab"].as_str() {
            Some("history") => Tab::Past,
            Some("timeline") => if self.now().is_some_and(|s| s.timer.as_ref().is_some_and(|t| t.st.run.is_some())) { Tab::Timeline } else { Tab::Past },
            // The switches for town and AFK time are at the top of it.
            _ => Tab::Splits,
        };
        self.look(cx);
    }
    fn shown(&mut self, on: bool, cx: &mut Context<Self>) { self.seen = on; self.beat = None; self.look(cx); cx.notify() }
    fn back_out(&mut self, _: &mut Window, cx: &mut Context<Self>) -> bool { let was = self.past.take().is_some(); if was { self.look(cx); cx.notify() } was }
}

impl TimerWindow {
    pub fn new(runs: Handle<Levelling>, at: At, _: &mut Window, cx: &mut Context<Self>) -> TimerWindow {
        woke_window::follow(&runs, cx);
        TimerWindow { runs, at, focus: cx.focus_handle(), tab: Tab::Splits, past: None, view: View::Zones, lit: None, seen: false, asked: (0, None), beat: None }
    }
    /// Its game's: for a moment after the other was started it's still that one's.
    fn now(&self) -> Option<Arc<Shown>> { self.runs.state().filter(|s| (s.game == Game::Poe2) == self.at.poe2) }
    fn looked_back<'a>(&self, t: &'a Times) -> Option<&'a Run> { let id = self.past.filter(|_| self.tab == Tab::Past)?; t.st.history.iter().find(|r| r.id == id) }
    /// The feature reads the timeline that is shown here, and no other.
    fn look(&mut self, cx: &mut Context<Self>) {
        let now = self.now();
        let since = now.as_ref().map_or(self.asked.0, |s| s.since);
        let of = now.filter(|_| self.seen).and_then(|s| {
            let t = s.timer.as_ref()?;
            match self.tab { Tab::Splits => None, Tab::Timeline => t.st.run.as_ref().map(|r| r.id), Tab::Past => self.looked_back(t).map(|r| r.id) }
        });
        if (since, of) == self.asked { return }
        if of != self.asked.1 { self.lit = None }
        self.asked = (since, of);
        self.runs.act(Do::Look(of));
        cx.notify();
    }
    /// It draws itself at the next second of a run that goes on.
    fn beats(&mut self, run: Option<&Run>, now: i64, cx: &mut Context<Self>) {
        self.beat = run.filter(|r| self.seen && r.going()).map(|r| {
            let rest = 1000 - r.elapsed(now).rem_euclid(1000);
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(Duration::from_millis(rest as u64 + 5)).await;
                let _ = this.update(cx, |_, cx| cx.notify());
            })
        });
    }
    fn ask(&self, what: impl Fn() -> Do + 'static) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static { let runs = self.runs.clone(); move |_, _, _| runs.act(what()) }
    fn button(&self, id: &'static str, sign: char, title: &'static str, what: impl Fn() -> Do + 'static) -> AnyElement { icon_button(id, sign, title).on_click(self.ask(what)).into_any_element() }

    // ---- what is in it ----

    /// Time left out of every time here. Lit: counted.
    fn counted(&self, t: &Times) -> AnyElement {
        let leave = t.st.leave();
        let one = |id: &'static str, counts: bool, name: &'static str, title: &'static str, what: fn() -> Do| chip(id, counts).when(!counts, |d| d.line_through().opacity(0.55)).child(icon(if counts { '\u{f00c}' } else { '\u{f05e}' }, px(10.))).child(name).tooltip(tip(title)).on_click(self.ask(what));
        div().flex().flex_col().flex_none().px(px(PAD)).pt(px(7.)).gap(px(3.))
            .child(div().placed("leave-out").flex().items_center().gap(px(5.)).body(MD).text_color(FAINT).child("Count")
                .child(one("town", !leave.town, "Town & Hideout", if leave.town { "Town and hideout time is left out\n[[Click]] to count it" } else { "Counted\n[[Click]] to leave town and hideout time out of these times" }, || Do::CountTown))
                .child(one("afk", !leave.afk, "AFK", if leave.afk { "AFK time is left out\n[[Click]] to count it" } else { "Counted\n[[Click]] to leave AFK time out of these times" }, || Do::CountAfk)))
            .into_any_element()
    }
    fn splits(&self, t: &Times, l: &Look) -> Vec<AnyElement> {
        let leave = t.st.leave();
        let words = match (leave.town, leave.afk) { (true, true) => "Run time, no town or AFK", (true, _) => "Run time out of town", (_, true) => "Run Time, Not AFK", _ => "Run Time" };
        let who = t.st.run.as_ref().filter(|r| !r.class_name.is_empty()).map(|r| format!("{} {}", r.class_name, r.level.map_or(String::new(), |l| l.to_string())));
        let small = || div().flex().items_center().gap(px(2.)).body(MD).text_color(FAINT);
        let big = || div().num(XL).font_weight(gpui::FontWeight::MEDIUM).whitespace_nowrap();
        let going = t.st.run.as_ref();
        let paused = going.is_some_and(|r| !r.finished && !r.going());
        let hero = div().flex().flex_none().items_end().justify_between().gap(px(8.)).px(px(PAD)).py(px(8.)).border_b_1().border_color(LINE)
            .child(div().flex().flex_col().min_w_0().child(small().child(words).children(rough("run-rough", l.run_rough, ROUGH)))
                .child(div().flex().items_center().gap(px(8.)).child(big().placed("total").when(paused, |d| d.opacity(0.5)).relative().children(woke_ui::places::word(|| clock(l.total))).child(clock(l.total)))
                    .when(paused, |d| d.child(div().placed("paused").flex_none().text_color(WARN).child(icon('\u{f04c}', px(10.))).tooltip(tip("Paused"))))
                    .children(who.map(|w| div().min_w_0().truncate().body(MD).text_color(DIM).child(w)))))
            .child(div().flex().flex_col().flex_none().items_end().child(small().child(format!("vs {}", raced(l))).children(rough("cmp-rough", l.cmp_rough, ROUGH)))
                .child(big().text_color(tone(l.delta)).child(l.delta.map_or(NONE.into(), delta))));
        let heads = head().child(first().child("Act")).child(div().id("split-head").child(cell(SPLIT).child("Split")).tooltip(tip("Time spent in this act"))).child(cell(TOTAL).child("Total")).child(cell(GAP).num(MD).child("±"));
        let mut out = vec![hero.into_any_element(), heads.into_any_element()];
        for (i, r) in l.rows.iter().enumerate() {
            let label = t.rules.label(r.act);
            let after = match r.state { RowState::Current => Some("now".into()), RowState::Done => r.level.map(|l| format!("lv {l}")), RowState::Todo => None };
            let segment = div().id(("split", i)).when(r.gold, |d| d.text_color(WARN).tooltip(tip(format!("Your best {label}")))).when(!r.gold && r.state == RowState::Done, |d| d.text_color(DIM))
                .child(cell(SPLIT).gap(px(3.)).num(MD).when(r.gold, |d| d.child(crown())).child(r.segment.map_or(String::new(), clock)));
            let total = number(TOTAL, r.total.or(r.cmp_total).map_or(String::new(), clock)).when(r.state != RowState::Done, |d| d.text_color(FAINT));
            out.push(row(("act", i)).when(r.state == RowState::Current, here).when(r.state == RowState::Todo, |d| d.text_color(FAINT))
                .child(first().child(label).children(after.map(|a| div().flex_none().text_color(FAINT).child(a)))).child(segment).child(total).child(gap(GAP, r.delta, "")).into_any_element());
            if !t.bosses { continue }
            out.extend(r.marks.iter().enumerate().map(|(k, m)| {
                row(("boss", i * 100 + k)).min_h(tall(22.)).num(SM).text_color(if m.total.is_none() { FAINT } else { DIM })
                    .child(first().pl(px(14.)).body(SM).child(m.label)).child(cell(SPLIT)).child(number(TOTAL, m.total.or(m.cmp_total).map_or(String::new(), clock)).num(SM)).child(gap(GAP, m.delta, "").num(SM)).into_any_element()
            }));
        }
        out
    }
    fn timeline(&self, t: &Times, run: &Run, cmp: Option<&Run>, beside: String, now: i64, cx: &mut Context<Self>) -> Vec<AnyElement> {
        // Until it's found, or when what was found is still another run's.
        let looking: Option<&Looking> = t.looking.as_ref().filter(|l| l.run == run.id);
        let me = cx.entity();
        review(&Looked {
            rules: t.rules, run, mine: looking.map_or(&Found::Loading, |l| &l.mine),
            cmp: cmp.map(|c| (c, looking.and_then(|l| l.cmp.as_ref()).filter(|f| f.0 == c.id).map(|f| &f.1))),
            beside, leave: t.st.leave(),
            now: (!run.finished).then(|| run.elapsed(now)), area: run.area_id.as_deref().filter(|_| !run.finished),
            view: self.view, lit: self.lit, point_at: tell(&me, |s: &mut Self, at, _| s.lit = at), set_view: tell(&me, |s: &mut Self, v, _| s.view = v),
        })
    }
    fn past(&self, t: &Times, l: &Look, cx: &mut Context<Self>) -> Vec<AnyElement> {
        if t.st.history.is_empty() { return vec![nothing('\u{f2f2}', "Finished and abandoned runs show here.").into_any_element()] }
        let mut out = vec![head().child(first().child("Character")).child(cell(TOTAL).child("Time")).child(cell(50.).child("Date")).child(cell(20.)).into_any_element()];
        let (done, quit) = grouped(&t.st.history, t.rules);
        out.extend(done.iter().map(|r| self.past_row(r, t, l, cx)));
        if quit.is_empty() { return out }
        let open = self.now().is_some_and(|s| s.quits);
        let sign = if open { '\u{f078}' } else { '\u{f054}' };
        out.push(row("quits").folds(open).cursor_pointer().reach().text_color(DIM).gap(px(6.)).child(div().w(px(10.)).child(icon(sign, px(9.)))).child(format!("Quit Early ({})", quit.len())).on_click(cx.listener(move |s, _, _, _| s.runs.act(Do::Quits(!open)))).into_any_element());
        if open { out.extend(quit.iter().map(|r| self.past_row(r, t, l, cx))) }
        out
    }
    fn past_row(&self, r: &Run, t: &Times, l: &Look, cx: &mut Context<Self>) -> AnyElement {
        let (id, whole) = (r.id, t.rules.complete(r));
        let (best, racing) = (l.best.is_some_and(|b| b.0 == id), l.cmp.as_ref().is_some_and(|c| c.id == id));
        let shown = l.shown.history.iter().find(|s| s.id == id).unwrap_or(r);
        let ms = t.rules.total(shown).unwrap_or(if shown.splits.is_empty() { shown.elapsed_ms } else { shown.last_total() });
        let is_rough = r.is_rough(t.st.leave());
        let name: SharedString = if r.char_name.is_empty() { "Unknown".into() } else { r.char_name.clone().into() };
        let after = r.level.filter(|_| whole).map(|l| div().flex_none().text_color(FAINT).child(format!("lv {l}")));
        let who = if r.class_name.is_empty() { "Open This Run's Timeline".into() } else { format!("{} {}. Open this run's timeline", r.class_name, r.level.map_or(String::new(), |l| l.to_string())) };
        let quit_in = (!whole).then(|| tag("quit-in", false).child(t.rules.label(r.act)).tooltip(tip(format!("Quit in {}", t.rules.label(r.act)))));
        let mark = if best { Some(div().placed("best").flex_none().child(crown()).tooltip(tip("Personal best")).into_any_element()) } else if racing { Some(flag(XS).tooltip(tip("Racing this run")).into_any_element()) } else { None };
        let menu = { let me = cx.entity(); move |click, at, cx: &mut App| me.update(cx, |s, cx| s.row_menu(id, whole && !racing, click, at, cx)) };
        let more = menu.clone();
        let line = SharedString::from(format!("run-{id}"));
        row(line.clone()).group(line.clone()).when(racing, here).cursor(woke_ui::cursors::ROW).reach()
            .tooltip(tip_acts(who, vec![(Act::Click, "Timeline".into()), (Act::Right, "More".into())], None))
            .child(first().child(div().flex_none().max_w(px(150.)).truncate().when(!whole, |d| d.text_color(FAINT)).child(name)).children(quit_in).children(after).children(mark))
            .child(cell(TOTAL).gap(px(2.)).num(MD).text_color(if !whole { FAINT } else if best { WARN } else { FG }).children(rough("rough", is_rough, ROUGH)).child(clock(ms)))
            .child(number(50., date(r.started_at)).text_color(DIM))
            // Its place is kept, so nothing moves when it shows.
            .child(icon_button("more", '\u{f141}', "More").invisible().group_hover(line, |s| s.visible()).on_click(move |e: &ClickEvent, _, cx| { cx.stop_propagation(); more(true, e.position(), cx) }))
            .on_mouse_down(MouseButton::Right, move |e: &MouseDownEvent, _, cx| { cx.stop_propagation(); menu(false, e.position, cx) })
            .on_click(cx.listener(move |s, _, _, cx| { s.past = Some(id); s.look(cx); cx.notify() })).into_any_element()
    }
    fn row_menu(&self, id: i64, can_race: bool, click: bool, at: gpui::Point<gpui::Pixels>, cx: &mut Context<Self>) {
        let me = cx.entity();
        let act = |f: fn(&mut Self, i64, &mut Context<Self>)| tell(&me, move |s: &mut Self, (), cx| f(s, id, cx));
        let mut all: Vec<Entry> = vec![item("Open Its Timeline", act(|s, id, cx| { s.past = Some(id); s.look(cx) })).sign('\u{f4d7}').into()];
        if can_race { all.push(item("Race This Run", act(|s, id, _| s.runs.act(Do::Race(id)))).sign('\u{f11e}').into()) }
        all.push(item("Remove", act(|s, id, cx| {
            s.runs.act(Do::Remove(id));
            let runs = s.runs.clone();
            cx.emit(Say::Note("Run deleted".into(), Some(on(move |(), _: &mut Window, _: &mut App| runs.act(Do::Undo)))));
        })).sign('\u{f1f8}').ink(DOWN).title("You can undo.").into());
        if click { click_menu(format!("run-menu-{id}"), all, at, &self.at.popups, cx) } else { open_menu("run-menu", all, at, &self.at.popups, cx) }
    }
    fn foot(&self, t: &Times, l: &Look, cx: &mut Context<Self>) -> Option<Div> {
        let foot = div().flex().flex_none().items_center().gap(px(12.)).min_h(tall(28.)).px(px(PAD)).border_t_1().border_color(WELL_LINE).num(SM).text_color(DIM).whitespace_nowrap();
        if let Some(r) = self.looked_back(t) {
            let id = r.id;
            let back = link("back", "").num(SM).flex().items_center().gap(px(4.)).child(icon('\u{f053}', px(9.))).child("Runs").on_click(cx.listener(|s, _, _, cx| { s.past = None; s.look(cx); cx.notify() }));
            let state = if l.best.is_some_and(|b| b.0 == id) { Some(seal().into_any_element()) }
                else if l.cmp.as_ref().is_some_and(|c| c.id == id) { Some(div().placed("racing").flex().items_center().gap(px(4.)).child(flag(XS)).child("Racing").tooltip(tip("Racing this run")).into_any_element()) }
                else if t.rules.complete(r) { Some(link("race", "Race This Run").on_click(self.ask(move || Do::Race(id))).into_any_element()) }
                else { None };
            return Some(foot.child(back).child(div().flex_1()).children(state))
        }
        let picked = l.cmp.as_ref().is_some_and(|c| t.st.compare_to == Some(c.id) && l.best.is_none_or(|b| b.0 != c.id));
        if l.best.is_none() && l.sum_of_best.is_none() && !picked { return None }
        let best_rough = l.best.is_some_and(|b| t.st.history.iter().any(|r| r.id == b.0 && r.is_rough(t.st.leave())));
        Some(foot
            .children(l.best.map(|b| div().flex().items_center().gap(px(4.)).child(crown()).child("PB").children(rough("best-rough", best_rough, ROUGH)).child(div().num(SM).child(clock(b.1)))))
            .children(l.sum_of_best.map(|ms| div().placed("sum-of-best").flex().items_center().gap(px(4.)).child("Sum of Best").child(div().num(SM).child(clock(ms))).tooltip(tip("Your best time of every act, together"))))
            .when(picked, |d| d.child(div().flex_1()).child(link("race-best", "Race PB Instead").on_click(self.ask(|| Do::RaceBest)))))
    }
}
fn crown() -> Div { icon('\u{f521}', px(9.)).text_color(WARN) }
fn flag(size: gpui::Pixels) -> Stateful<Div> { div().placed("flag").flex_none().text_color(INFO).child(icon('\u{f11e}', size)) }
fn seal() -> Stateful<Div> { div().placed("best").flex_none().px(px(5.)).num(XS).text_color(WARN).border_1().border_color(FRAME_HI).rounded(px(2.)).child("PB").tooltip(tip("Personal best")) }
/// What the run is held against.
fn raced(l: &Look) -> String { match &l.cmp { Some(c) if l.best.is_none_or(|b| b.0 != c.id) => date(c.started_at), _ => "PB".into() } }

impl Render for TimerWindow {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Back to the list from a past run. It keeps the button with none open too, as today.
        let body = div().flex().flex_col().flex_1().min_h_0().on_mouse_down(gpui::MouseButton::Navigate(gpui::NavigationDirection::Back), cx.listener(|this, _, w, cx| { cx.stop_propagation(); this.back_out(w, cx); }));
        let state = self.now();
        let Some(t) = state.as_ref().and_then(|s| s.timer.as_ref()) else { return body.child(empty("One moment…")) };
        let now = woke_base::time::now_ms();
        let run = t.st.run.as_ref();
        // Its run ended in its first minute, and is gone.
        if run.is_none() && self.tab == Tab::Timeline { self.tab = Tab::Splits }
        self.look(cx);
        self.beats(run, now, cx);
        let l = Look::of(&t.st, t.rules, now);
        let mut names = vec![tab(Tab::Splits, "Splits")];
        if run.is_some() { names.push(tab(Tab::Timeline, "Timeline")) }
        names.push(tab(Tab::Past, "Past Runs").count(t.st.history.len()));
        let pick = tell(&cx.entity(), |s: &mut Self, v, cx| { s.tab = v; s.past = None; s.look(cx) });
        let row = tabs("tabs", &self.tab, names, woke_ui::look::art(self.at.poe2), pick, w, cx);
        let past = self.looked_back(t);
        let raw = |id: i64| t.st.history.iter().find(|r| r.id == id);
        let (place, inside) = match (self.tab, past, run) {
            (Tab::Timeline, _, Some(r)) => ("timeline".into(), self.timeline(t, r, l.cmp.as_ref().and_then(|c| raw(c.id)), raced(&l), now, cx)),
            (Tab::Past, Some(r), _) => {
                let cmp = t.rules.racing_but(&t.st, Some(r.id));
                let beside = cmp.map_or(String::new(), |c| if l.best.is_some_and(|b| b.0 == c.id) { "PB".into() } else if c.char_name.is_empty() { date(c.started_at) } else { c.char_name.clone() });
                (format!("past-{}", r.id), self.timeline(t, r, cmp, beside, now, cx))
            }
            (Tab::Past, None, _) => ("past".into(), self.past(t, &l, cx)),
            _ => ("splits".into(), self.splits(t, &l)),
        };
        let counts = self.tab != Tab::Past || past.is_some();
        body.child(row).children(counts.then(|| page("tabs", self.counted(t), w, cx)))
            // Each keeps its own place when you come back to it.
            .child(page("tabs", div().id(SharedString::from(place)).flex().flex_col().flex_1().min_h_0().overflow_y_scroll().children(inside), w, cx))
            .children(self.foot(t, &l, cx))
    }
}
