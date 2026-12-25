//! The Price updates tab (PriceReviewTab.vue): how the filter follows prices,
//! what waits for your answer, what moves soon and what moved.
use woke_ui::parts::moves::Folds as _;
use woke_ui::places::Placed as _;
use super::PageCx;
use crate::look::*;
use crate::move_log::{self, Count, Logged, Who, day_of};
use crate::names;
use crate::nav::Tab;
use crate::parts::bits::{NONE, css, ghost, icon_button};
use crate::parts::item::{name_tip, picture};
use crate::parts::label::label;
use crate::parts::on;
use crate::parts::reach::ByKey;
use crate::parts::popup::{Entry, item, menu};
use crate::parts::ruler::step_look;
use crate::parts::spark::spark;
use crate::review::{self, Fold, Item, Items, Line, Lists, Sort, Ticks, day_label, in_text, time_text, until_text};
use crate::store;
use gpui::{AnyElement, AnyView, App, ClickEvent, Context, Div, FocusHandle, KeyDownEvent, MouseButton, MouseDownEvent, Rgba, SharedString, Stateful, Window, div, prelude::*, px};
use std::collections::{HashMap, HashSet};
use std::time::Duration;
use woke_loot::Str;
use woke_loot::cats::Cat;
use woke_loot::currency::STEP_NAMES;
use woke_loot::price_review::{change_text, days_ago, doubt_why, drift_text, kept_drift, move_pct, week_against};
use woke_loot::step_hold::{Answer, Review};
use woke_loot::style::Patch;
use woke_net::prices::past::days_text;
use woke_net::prices::units::ago_phrase;
use woke_ui::widgets::tip;

const MODES: [(&str, &str, &str, &str); 3] = [
    ("off", "Automatic", "Moves an item once its new price has held a day.", "Prices move items by themselves once past the step's line for a day (3 days for a doubtful price)"),
    ("drops", "Ask about drops", "Rises move by themselves. Drops wait for you.", "Rises move by themselves; drops wait here for Apply, Keep or Tomorrow"),
    ("all", "Ask about every move", "Nothing moves until you Apply it.", "Every move waits here for Apply, Keep or Tomorrow"),
];
const TICK_HELP: &str = "Tick moves, then Apply.\n- [[Shift + Click]] a box to tick every row between it and the last one you clicked.\n- The box on each list header ticks every row in that list.\n- Doubtful rows and rows that would hide an item start unticked.\n- Right-click a ticked row to keep the ticked ones or ask about them tomorrow.";

struct LogRow { m: Logged, item: Item, week: Vec<f64>, days: usize }
struct Prices {
    p: PageCx,
    focus: FocusHandle,
    lists: Lists,
    seen: Option<(u64, usize)>,
    turn: usize,
    cat: Option<Cat>,
    shut: HashSet<Fold>,
    ticks: Ticks,
    sort: (Sort, bool),
    /// Said once you've changed how prices update, while the window is open.
    saved: bool,
    now: f64,
    // Recent moves.
    league: String,
    logs: Option<(usize, usize, String)>,
    days: Vec<(String, Count)>,
    open: HashSet<String>,
    rows: HashMap<String, Vec<LogRow>>,
    today: String,
}

pub fn view(p: &PageCx, _: &mut Window, cx: &mut App) -> AnyView {
    let p = p.clone();
    cx.new(|cx| {
        cx.observe(&p.filter, |this: &mut Prices, _, cx| this.read(cx)).detach();
        cx.observe(&p.nav, |this, _, cx| this.read(cx)).detach();
        // "in 40 min" goes on while the tab is open.
        cx.spawn(async move |this, cx| loop {
            cx.background_executor().timer(Duration::from_secs(60)).await;
            if this.update(cx, |this: &mut Prices, cx| { this.now = store::now(); this.read(cx) }).is_err() { return }
        }).detach();
        let mut out = Prices {
            p, focus: cx.focus_handle(), lists: Lists::default(), seen: None, turn: 0, cat: None, shut: [Fold::Later].into(), ticks: Ticks::default(), sort: (Sort::Step, false), saved: false, now: store::now(),
            league: String::new(), logs: None, days: vec![], open: HashSet::new(), rows: HashMap::new(), today: String::new(),
        };
        out.read(cx);
        out
    }).into()
}

fn step_name(s: u8) -> &'static str { STEP_NAMES[s.min(5) as usize] }
fn cat_name(c: Cat) -> &'static str { names::section(c).map_or(c.as_str(), |s| s.name) }
/// A step's look as a small label that reads: where the filter draws pale on
/// pale, the words take the border's colour, or black or white (step-tag.ts).
fn readable(look: &Patch) -> (Rgba, Rgba, Rgba) {
    let lum = |c: [f64; 3]| { let f = |v: f64| { let s = v / 255.; if s <= 0.03928 { s / 12.92 } else { ((s + 0.055) / 1.055).powf(2.4) } }; 0.2126 * f(c[0]) + 0.7152 * f(c[1]) + 0.0722 * f(c[2]) };
    let contrast = |a, b| { let (x, y): (f64, f64) = (lum(a), lum(b)); (x.max(y) + 0.05) / (x.min(y) + 0.05) };
    let bg = look.background.as_ref().map_or([0.; 3], |c| c.rgb());
    let edge = look.border.as_ref().and_then(|b| b.as_ref()).map(|c| c.rgb());
    let mut text = look.text.as_ref().map_or([200.; 3], |c| c.rgb());
    if contrast(text, bg) < 4.5 {
        let (dark, light) = ([20., 14., 8.], [255.; 3]);
        text = edge.filter(|e| contrast(*e, bg) >= 4.5).unwrap_or(if contrast(dark, bg) >= contrast(light, bg) { dark } else { light });
    }
    let ink = |c: [f64; 3]| css(&woke_loot::style::Colour::new(c, 255.));
    (ink(text), ink(bg), edge.map_or(NONE, ink))
}
fn answers<'a>(l: impl IntoIterator<Item = &'a Line>) -> Vec<(Str, f64)> { l.into_iter().map(|l| (l.m.key.clone(), l.m.live)).collect() }

impl Prices {
    fn read(&mut self, cx: &mut Context<Self>) {
        cx.notify();
        if self.p.nav.read(cx).tab != Tab::Prices { return }
        let f = self.p.filter.read(cx);
        let Some(built) = f.built.clone() else { return };
        let (stamp, logs) = (f.stamp(), f.logs);
        let league = f.hold.as_ref().map_or(String::new(), |h| h.league.to_string());
        if self.league != league { (self.league, self.days, self.today) = (league.clone(), vec![], String::new()); self.open.clear(); self.rows.clear() }
        let today = day_of(self.now);
        let want_logs = (logs, stamp.1, today.clone());
        let (fresh, relog) = (self.seen != Some(stamp), self.logs.as_ref() != Some(&want_logs));
        if !fresh && !relog { return }
        (self.seen, self.logs) = (Some(stamp), Some(want_logs));
        self.turn += 1;
        let (turn, book, rates, disk, open, opened) = (self.turn, f.market.book.clone(), f.rates(), f.disk(), self.open.clone(), self.today.clone());
        let work = cx.background_spawn(async move {
            let items = Items::new(&built, book.as_deref(), rates);
            let lists = review::lists(&built, &items);
            let days = if league.is_empty() { vec![] } else { move_log::days(&disk, &league) };
            // Today opens by itself, once.
            let first = opened != today && days.iter().any(|d| d.0 == today);
            let rows: HashMap<String, Vec<LogRow>> = days.iter().filter(|d| open.contains(&d.0) || (first && d.0 == today)).map(|d| (d.0.clone(), rows_of(move_log::day(&disk, &league, &d.0), &items))).collect();
            (lists, days, first.then_some(today), rows)
        });
        cx.spawn(async move |this, cx| {
            let (lists, days, first, rows) = work.await;
            let _ = this.update(cx, |this, cx| {
                if this.turn != turn { return }
                (this.lists, this.days) = (lists, days);
                this.rows.extend(rows);
                if let Some(t) = first { this.open.insert(t.clone()); this.today = t }
                review::sort(&mut this.lists.soon, this.sort.0, this.sort.1);
                // A section whose last item you answered: back to All.
                if !this.lists.waiting.iter().any(|l| Some(l.m.cat) == this.cat) { this.cat = None }
                this.ticks.unanchor();
                cx.notify();
            });
        }).detach();
    }
    fn toggle_day(&mut self, day: &str, cx: &mut Context<Self>) {
        cx.notify();
        if self.open.remove(day) { return }
        self.open.insert(day.into());
        let f = self.p.filter.read(cx);
        let Some(built) = f.built.clone() else { return };
        let (book, rates, disk, league, day) = (f.market.book.clone(), f.rates(), f.disk(), self.league.clone(), day.to_string());
        let work = cx.background_spawn(async move { let r = rows_of(move_log::day(&disk, &league, &day), &Items::new(&built, book.as_deref(), rates)); (league, day, r) });
        cx.spawn(async move |this, cx| {
            let (league, day, rows) = work.await;
            let _ = this.update(cx, |this, cx| if this.league == league { this.rows.insert(day, rows); cx.notify() });
        }).detach();
    }
    fn mode(&self, cx: &App) -> usize { match Review::read(self.p.filter.read(cx).currency().review.as_ref()) { Review::Off => 0, Review::Drops => 1, Review::On => 2 } }
    fn set_mode(&mut self, n: usize, cx: &mut Context<Self>) {
        if self.mode(cx) == n { return }
        self.saved = true;
        self.p.filter.update(cx, |f, cx| f.edit_currency(cx, |c| c.review = match n { 1 => Some("drops".into()), 2 => Some(true.into()), _ => None }));
        cx.notify();
    }
    fn answer(&mut self, list: Vec<(Str, f64)>, how: Answer, soon: bool, cx: &mut Context<Self>) {
        self.ticks.forget(list.iter().map(|m| m.0.clone()));
        self.p.filter.update(cx, |f, cx| f.answer(&list, how, soon, cx));
        cx.notify();
    }
    fn undo(&mut self, cx: &mut Context<Self>) { self.p.filter.update(cx, |f, cx| f.undo_answer(cx)) }
    fn key(&mut self, e: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        let m = &e.keystroke.modifiers;
        if e.keystroke.key != "z" || !m.control || m.shift || m.alt { return }
        self.undo(cx);
        cx.stop_propagation();
    }
    fn listed(&self) -> Vec<&Line> { review::groups(&self.lists.waiting, self.cat).into_iter().flat_map(|g| g.1).collect() }
    fn ticked(&self) -> Vec<(Str, f64)> { answers(self.listed().into_iter().filter(|l| self.ticks.on(l))) }
    fn put_ticks(&mut self, which: Option<Fold>, on: impl Fn(&Line) -> bool, cx: &mut Context<Self>) {
        let groups = review::groups(&self.lists.waiting, self.cat);
        let rows: Vec<&Line> = groups.into_iter().filter(|g| which.is_none_or(|w| w == g.0)).flat_map(|g| g.1).collect();
        self.ticks.put(&rows, on);
        cx.notify();
    }
    fn click(&mut self, key: &Str, shift: bool, cx: &mut Context<Self>) {
        let groups = review::groups(&self.lists.waiting, self.cat);
        let shown: Vec<&Line> = groups.into_iter().filter(|g| !self.shut.contains(&g.0)).flat_map(|g| g.1).collect();
        self.ticks.click(&shown, key, shift);
        cx.notify();
    }
    fn fold(&mut self, f: Fold, cx: &mut Context<Self>) {
        if !self.shut.remove(&f) { self.shut.insert(f); }
        self.ticks.unanchor();
        cx.notify();
    }

    // ---- pieces ----

    fn price(&self, v: f64, cx: &App) -> String { self.p.filter.read(cx).rates().divs(v) }
    fn tag(&self, cat: Cat, step: u8, cx: &App) -> Div {
        let d = div().flex_1().min_w_0().h(px(20.)).flex().items_center().justify_center().border_1().label(px(13.));
        if step == 0 { return d.border_dashed().border_color(LINE_STRONG).text_color(DIM).child("Hidden") }
        let (text, bg, edge) = readable(&step_look(self.p.filter.read(cx), cat, step));
        d.text_color(text).bg(bg).border_color(edge).child(step_name(step))
    }
    /// The full drop labels of a move, on hover.
    fn full(&self, id: SharedString, l: &Line, cx: &App) -> Stateful<Div> {
        let looks = [l.m.from, l.m.to].map(|s| (s, if s == 0 { None } else { Some(step_look(self.p.filter.read(cx), l.m.cat, s)) }));
        let name: SharedString = l.m.name.to_string().into();

        div().placed(id).flex().flex_none().w(px(150.)).items_center().gap(px(4.)).child(self.tag(l.m.cat, l.m.from, cx)).child(arrow()).child(self.tag(l.m.cat, l.m.to, cx))
            .tooltip(move |_, cx| {
                let (looks, name) = (looks.clone(), name.clone());
                cx.new(|_| Labels(looks, name)).into()
            })
    }
    fn named(&self, id: SharedString, name: &str, it: &Item, cx: &App) -> Stateful<Div> {
        div().placed(id).flex().min_w_0().items_center().gap(px(8.)).child(picture(self.p.filter.read(cx), &it.art, 24.))
            .child(div().min_w_0().truncate().body(SM).when(it.unique, |d| d.text_color(UNIQUE)).child(name.to_string()))
            .tooltip(name_tip(&self.p.filter, it.art.to_string(), it.frame, it.note.clone()))
    }
    fn top(&self, key: &str, it: &Item) -> Option<Stateful<Div>> {
        let (name, of) = it.top.as_ref()?;
        let d = div().placed(SharedString::from(format!("top-{key}"))).min_w_0().flex_shrink(1.).truncate().body(XS).text_color(DIM);
        Some(match of { Some(n) => d.child(format!("· average of {n} uniques")), None => d.child(format!("· {name}")).tooltip(name_tip(&self.p.filter, name.to_string(), "unique", None)) })
    }
    /// A tick box: all, some or none.
    fn tick(&self, id: SharedString, some: bool, all: bool) -> Stateful<Div> {
        div().placed(id).flex().flex_none().items_center().justify_center().size(px(16.)).rounded(px(2.)).border_1().cursor_pointer()
            .border_color(if some || all { ACCENT } else { LINE_STRONG }).bg(if all { ACCENT } else { NONE }).hover(|s| s.border_color(ACCENT))
            .when(all, |d| d.text_color(c(0x1a1209)).child(icon('\u{f00c}', px(9.)))).when(some && !all, |d| d.child(div().w(px(8.)).h(px(2.)).bg(c(0xe3b75f))))
    }
    fn head(&self, f: Fold, ink: Rgba, id: &'static str, cx: &mut Context<Self>) -> Stateful<Div> {
        let open = !self.shut.contains(&f);
        band(id.into(), open, ink).on_click(cx.listener(move |this, _, _, cx| this.fold(f, cx)))
    }
    fn week_tip(&self, l: &Line, cx: &App) -> String {
        let w = &l.trust.week;
        let of = l.trust.week_of.as_ref().map_or(String::new(), |n| format!(" of {n}, its top unique"));
        let line = format!("poe.ninja, last {}{of}: {} to {}", days_text(l.trust.days), self.price(w[0], cx), self.price(w[w.len() - 1], cx));
        if !week_against(w, l.m.was, l.m.live) { return line }
        format!("{line}\n{}: Tomorrow asks again with a newer price.", if l.up() { "Higher than your filter's price, but falling this week" } else { "Lower than your filter's price, but rising this week" })
    }
    fn row(&self, g: Fold, l: &Line, cx: &mut Context<Self>) -> AnyElement {
        let (key, m) = (l.m.key.clone(), &l.m);
        let id = |what: &str| SharedString::from(format!("{what}-{key}"));
        let (on_, rise) = (self.ticks.on(l), m.live > m.was);
        let ink = if rise { UP } else { DOWN };
        let one = vec![(key.clone(), m.live)];
        let act = |what: &str, sign: char, title: String, how: Answer| {
            let one = one.clone();
            icon_button(id(what), sign, title).on_click(cx.listener(move |this, _, _, cx| this.answer(one.clone(), how, false, cx)))
        };
        let why = (g == Fold::Second).then(|| {
            let says = format!("{} on poe.ninja\n\nWas {} in your filter.", doubt_why(m, &l.trust), self.price(m.was, cx));
            div().placed(id("why")).flex().flex_none().items_center().justify_center().size(px(16.)).rounded_full().border_1().border_color(WARN).text_color(WARN).body(XS).child("!").tooltip_show_delay(std::time::Duration::ZERO).tooltip(woke_ui::widgets::help_tip(says))
        });
        let week = if l.trust.week.is_empty() { div().placed(id("week")).child(div().body(XS).text_color(FAINT).child("no week")).tooltip(tip("poe.ninja has no 7-day line for it yet: a doubt sign of its own")) } else {
            let w = &l.trust.week;
            div().placed(id("week")).h(px(18.)).child(spark(w, if week_against(w, m.was, m.live) { WARN } else if w[w.len() - 1] >= w[0] { UP } else { DOWN })).tooltip(tip(self.week_tip(l, cx)))
        };
        let pct = move_pct(m.was, m.live);
        let (ticked, right) = (key.clone(), key.clone());
        div().placed(id("move")).relative().flex().flex_none().items_center().gap(px(8.)).min_h(px(32.)).px(px(12.)).border_b_1().border_color(LINE).when(on_, |d| d.bg(ca(0xd9a441, 0.1)).child(div().absolute().left_0().top_0().bottom_0().w(px(3.)).bg(ACCENT)))
            .child(self.tick(id("tick"), false, on_).on_click(cx.listener(move |this, e: &ClickEvent, _, cx| this.click(&ticked, e.modifiers().shift, cx))))
            .child(div().flex().flex_1().min_w_0().items_center().gap(px(6.)).child(self.named(id("name"), &m.name, &l.item, cx)).children(self.top(&key, &l.item)).children(why))
            .child(self.full(id("steps"), l, cx))
            .child(div().flex_none().w(px(72.)).num(SM).flex().justify_end().child(self.price(m.was, cx)))
            .child(arrow().w(px(14.)).flex().justify_center())
            .child(div().flex_none().w(px(72.)).num(SM).text_color(ink).child(self.price(m.live, cx)))
            .child(div().flex_none().w(px(62.)).flex().justify_center().child(div().placed(id("pct")).px(px(6.)).rounded(px(2.)).num(XS).text_color(ink).bg(Rgba { a: 0.12, ..ink }).child(change_text(m.was, m.live))
                .tooltip(tip(format!("{}{}% on the price it counts at", if pct > 0. { "+" } else { "" }, woke_loot::js::num(pct))))))
            .child(week.flex_none().w(px(56.)))
            .child(div().flex().flex_none().gap(px(2.))
                .child(act("later", '\u{f017}', format!("Ask about {} again tomorrow, with the newer price", m.name), Answer::Snooze))
                .child(act("keep", '\u{f023}', format!("Keep {} at {}. It asks again if the price moves it to yet another step.", m.name, step_name(m.from)), Answer::Keep))
                .child(act("apply", '\u{f00c}', format!("Move {} to {}", m.name, step_name(m.to)), Answer::Apply).text_color(ACCENT)))
            .on_mouse_down(MouseButton::Right, cx.listener(move |this, e: &MouseDownEvent, _, cx| this.menu(&right, e, cx))).into_any_element()
    }
    /// A row's own answers and, with two or more ticked, the same for all of them.
    fn menu(&mut self, key: &Str, e: &MouseDownEvent, cx: &mut Context<Self>) {
        let Some(l) = self.lists.waiting.iter().find(|l| l.m.key == *key) else { return };
        let (to, from, live) = (step_name(l.m.to), step_name(l.m.from), self.price(l.m.live, cx));
        let (one, ticked, me, popups) = (answers([l]), self.ticked(), cx.entity(), self.p.popups.clone());
        self.p.popups.update(cx, |p, cx| p.show("price-row", e.position, cx, move |_, _| {
            let line = |text: String, sign: char, list: &Vec<(Str, f64)>, how: Answer| -> Entry {
                let (me, list) = (me.clone(), list.clone());
                item(text, on(move |_, _: &mut Window, cx: &mut App| me.update(cx, |this, cx| this.answer(list.clone(), how, false, cx)))).sign(sign).into()
            };
            let mut out = vec![line(format!("Apply: {to} at {live}"), '\u{f00c}', &one, Answer::Apply), line(format!("Keep it at {from}"), '\u{f023}', &one, Answer::Keep), line("Ask me tomorrow".into(), '\u{f017}', &one, Answer::Snooze)];
            let n = ticked.len();
            if n > 1 {
                out.extend([Entry::Line, Entry::Head(format!("{n} ticked").into()), line(format!("Apply {n}"), '\u{f00c}', &ticked, Answer::Apply), line(format!("Keep {n} where they are"), '\u{f023}', &ticked, Answer::Keep), line(format!("Ask about {n} tomorrow"), '\u{f017}', &ticked, Answer::Snooze)]);
            }
            menu(&popups, out)
        }));
    }
    fn select(&mut self, e: &ClickEvent, cx: &mut Context<Self>) {
        let listed = self.listed();
        let n = |want: fn(&Line) -> bool| listed.iter().filter(|l| want(l)).count();
        let lists: [(&str, char, fn(&Line) -> bool); 3] = [("Going up", '\u{f062}', |l| !l.second && l.up()), ("Going down", '\u{f063}', |l| !l.second && !l.up()), ("Needs a second look", '\u{f002}', |l| l.second)];
        let (yes, no): (fn(&Line) -> bool, fn(&Line) -> bool) = (|_| true, |_| false);
        let mut all = vec![(format!("All · {}", listed.len()), '\u{f560}', yes), ("None".into(), '\u{f0c8}', no)];
        all.extend(lists.into_iter().filter(|x| n(x.2) > 0).map(|(name, sign, want)| (format!("{name} · {}", n(want)), sign, want)));
        let (me, popups) = (cx.entity(), self.p.popups.clone());
        self.p.popups.update(cx, |p, cx| p.toggle("price-select", e.position(), cx, move |_, _| menu(&popups, all.iter().map(|(text, sign, want)| {
            let (me, want) = (me.clone(), *want);
            item(text.clone(), on(move |_, _: &mut Window, cx: &mut App| me.update(cx, |this, cx| this.put_ticks(None, want, cx)))).sign(*sign).into()
        }).collect())));
    }
    fn bar(&self, cx: &mut Context<Self>) -> AnyElement {
        let (listed, waiting) = (self.listed(), self.lists.waiting.len());
        let (n, ticked) = (listed.len(), self.ticks.count(&listed));
        let strong = |t: String| div().flex_none().font_weight(gpui::FontWeight::BOLD).child(t);
        let all = n > 0 && ticked == n;
        let undo = self.p.filter.read(cx).can_undo_answer().is_some();
        let box_ = self.tick("tick-all".into(), ticked > 0, all).tooltip(tip("Tick all or none"));
        div().flex().flex_none().items_center().gap(px(10.)).px(px(12.)).py(px(6.)).bg(PANEL_2).border_b_1().border_color(LINE_STRONG).body(SM)
            .child(if n > 0 { box_.on_click(cx.listener(move |this, _, _, cx| this.put_ticks(None, |_| !all, cx))) } else { box_.opacity(0.45).cursor_default() })
            .child(div().flex().gap(px(4.)).child(strong(if waiting > 0 { waiting.to_string() } else { "Nothing".into() })).child("waiting for you").when(ticked > 0, |d| d.child("·").child(strong(ticked.to_string())).child("ticked")))
            .when(n > 0, |d| d
                .child(div().placed("select").flex().items_center().gap(px(5.)).px(px(8.)).py(px(1.)).border_1().border_color(LINE_STRONG).rounded(px(2.)).body(XS).text_color(ACCENT).cursor_pointer().hover(|s| s.border_color(ACCENT)).child("Select").child(icon('\u{f0d7}', XS)).tooltip(tip("Tick a whole list at once")).on_click(cx.listener(|this, e: &ClickEvent, _, cx| this.select(e, cx))))
                .child(div().placed("tick-help").flex_none().text_color(DIM).hover(|s| s.text_color(ACCENT)).child(icon('\u{f059}', MD)).tooltip_show_delay(std::time::Duration::ZERO).tooltip(woke_ui::widgets::help_tip(TICK_HELP))))
            .child(div().flex_1())
            .when(undo, |d| d.child(ghost("undo-answer").child(icon('\u{f0e2}', XS)).child("Undo").tooltip(tip("Undo your last answer (Ctrl + Z)")).on_click(cx.listener(|this, _, _, cx| this.undo(cx)))))
            .when(n > 0, |d| {
                let b = div().placed("apply-picked").flex().flex_none().items_center().h(woke_ui::look::tall(22.)).px(px(10.)).rounded(px(2.)).border_1().border_color(ACCENT).bg(ACCENT_SOFT).text_color(GOLD_HI).label(SM).child(if ticked > 0 { format!("Apply {ticked}") } else { "Apply".into() }).tooltip(tip("Move the ticked items to today's price"));
                d.child(if ticked > 0 { b.cursor_pointer().on_click(cx.listener(|this, _, _, cx| { let l = this.ticked(); this.answer(l, Answer::Apply, false, cx) })) } else { b.opacity(0.45) })
            }).into_any_element()
    }
    fn chips(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let all = review::sections(&self.lists.waiting);
        if all.len() < 2 { return None }
        let (line, more) = review::chip_line(&all, self.cat);
        let chip = |id: SharedString, lit: bool| div().placed(id).flex().flex_none().items_center().gap(px(5.)).h(woke_ui::look::tall(22.)).px(px(8.)).rounded(px(2.)).border_1().body(SM).cursor_pointer().border_color(if lit { ACCENT } else { CHIP_LINE }).bg(if lit { ACCENT_SOFT } else { CHIP_GROUND }).text_color(if lit { GOLD_HI } else { FG }).hover(|s| s.border_color(ACCENT));
        let rest = (!more.is_empty()).then(|| chip("more".into(), false).child(format!("More {}", more.len())).child(icon('\u{f0d7}', XS)).on_click(cx.listener(move |this, e: &ClickEvent, _, cx| {
            let (me, popups, more) = (cx.entity(), this.p.popups.clone(), more.clone());
            this.p.popups.update(cx, |p, cx| p.toggle("price-more", e.position(), cx, move |_, _| menu(&popups, more.iter().map(|(c, n)| {
                let (me, c) = (me.clone(), *c);
                item(format!("{} · {n}", cat_name(c)), on(move |_, _: &mut Window, cx: &mut App| me.update(cx, |this, cx| { this.cat = Some(c); cx.notify() }))).into()
            }).collect())));
        })));
        Some(div().flex().flex_none().overflow_hidden().gap(px(4.)).px(px(12.)).py(px(6.)).border_b_1().border_color(LINE)
            .child(chip("all".into(), self.cat.is_none()).child(format!("All {}", self.lists.waiting.len())).on_click(cx.listener(|this, _, _, cx| { this.cat = None; cx.notify() })))
            .children(line.into_iter().map(|(c, n)| chip(c.as_str().into(), self.cat == Some(c)).child(format!("{} {n}", cat_name(c))).on_click(cx.listener(move |this, _, _, cx| { this.cat = if this.cat == Some(c) { None } else { Some(c) }; cx.notify() }))))
            .children(rest).into_any_element())
    }
    fn group(&self, f: Fold, rows: Vec<&Line>, cx: &mut Context<Self>) -> AnyElement {
        let (id, name, hint) = match f { Fold::Second => ("second", "Needs a second look", "few listings or a 10x rise: never moves by itself"), Fold::Up => ("up", "Going up", "biggest step jump first"), _ => ("down", "Going down", "read these: a drop can hide an item") };
        let (n, ticked, list) = (rows.len(), self.ticks.count(&rows), answers(rows.iter().copied()));
        let ink = if f == Fold::Second { WARN } else { GOLD_HI };
        let open = !self.shut.contains(&f);
        let all = ticked == n;
        let tick = self.tick("fold-tick".into(), ticked > 0, all).tooltip(tip(format!("Tick or untick every move in {name}"))).on_click(cx.listener(move |this, _, _, cx| { cx.stop_propagation(); this.put_ticks(Some(f), |_| !all, cx) }));
        let act = if f == Fold::Up {
            fold_button("apply-all").child(format!("Apply all {n}")).tooltip(tip("Move every rise in this list to today's price. Drops and doubtful prices stay for you.")).on_click(cx.listener(move |this, _, _, cx| { cx.stop_propagation(); this.answer(list.clone(), Answer::Apply, false, cx) }))
        } else {
            link("keep-all").child("Keep these").tooltip(tip("Keep every item in this list where it is")).on_click(cx.listener(move |this, _, _, cx| { cx.stop_propagation(); this.answer(list.clone(), Answer::Keep, false, cx) }))
        };
        let head = band(id.into(), open, ink).on_click(cx.listener(move |this, _, _, cx| this.fold(f, cx))).child(tick).child(name).child(badge(n, ink)).child(hint_(hint)).child(div().flex_1()).child(act);
        div().flex().flex_col().flex_none().child(head).when(open, |d| d.children(rows.into_iter().map(|l| self.row(f, l, cx)).collect::<Vec<_>>())).into_any_element()
    }
    /// The items you answered: asked again later, or kept.
    fn answered(&self, f: Fold, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (rows, id, name, sign) = if f == Fold::Later { (&self.lists.later, "later", "Asking again later", None) } else { (&self.lists.kept, "kept", "Kept by you", Some('\u{f13e}')) };
        if rows.is_empty() { return None }
        let far = if f == Fold::Kept { review::drifted(rows, self.now) } else { 0 };
        let says = if far > 0 { format!("{} · {far} far from the market", rows.len()) } else { rows.len().to_string() };
        let head = self.head(f, GOLD_HI, id, cx).child(name).child(hint_(says));
        let lines = (!self.shut.contains(&f)).then(|| rows.iter().map(|l| {
            let (m, one) = (&l.m, answers([l]));
            let id = |what: &str| SharedString::from(format!("{what}-{}", m.key));
            let (under, title, button) = if f == Fold::Later { (cat_name(m.cat).to_string(), format!("Ask about {} now", m.name), "Ask now") } else {
                (format!("kept{} at {} · market now {}", m.kept_at.map_or(String::new(), |at| format!(" {}", days_ago(at, self.now))), self.price(m.was, cx), self.price(m.live, cx)), format!("Ask about {} again", m.name), "Let it move")
            };
            let who = div().placed(id("who")).flex().flex_1().min_w_0().items_center().gap(px(8.)).child(picture(self.p.filter.read(cx), &l.item.art, 24.))
                .child(div().flex().flex_col().min_w_0().child(div().truncate().body(SM).when(l.item.unique, |d| d.text_color(UNIQUE)).child(m.name.to_string())).child(div().truncate().body(XS).text_color(FAINT).child(under)))
                .tooltip(name_tip(&self.p.filter, l.item.art.to_string(), l.item.frame, l.item.note.clone()));
            let mid = if f == Fold::Later {
                div().flex().flex_none().items_center().gap(px(10.)).child(div().num(SM).flex().gap(px(4.)).child(self.price(m.was, cx)).child(div().text_color(FAINT).child("· now")).child(self.price(m.live, cx))).child(div().body(XS).text_color(DIM).child(format!("asks again {}", until_text(m.snoozed.unwrap_or_default()))))
            } else {
                let look = if m.from == 0 { div().body(XS).text_color(DIM).child("Hidden") } else { label(m.name.to_string(), &step_look(self.p.filter.read(cx), m.cat, m.from), 0.7, false) };
                div().flex().flex_none().max_w(px(420.)).items_center().gap(px(10.)).child(look).children(kept_drift(m, self.now).map(|r| {
                    let says = drift_text(r);
                    div().placed(id("drift")).flex_none().px(px(5.)).border_1().border_color(Rgba { a: 0.45, ..WARN }).rounded(px(2.)).body(XS).text_color(WARN).child(format!("{} at {says}", step_name(m.from))).tooltip(tip(format!("Still shows as {}, priced at {says}. Let it move to follow the market.", step_name(m.from))))
                }))
            };
            div().flex().flex_none().items_center().gap(px(10.)).px(px(12.)).py(px(3.)).border_b_1().border_color(LINE).child(div().flex_none().w(px(14.))).child(who).child(mid)
                .child(ghost(id("let")).children(sign.map(|s| icon(s, XS))).child(button).tooltip(tip(title)).on_click(cx.listener(move |this, _, _, cx| this.answer(one.clone(), Answer::Unkeep, false, cx))))
        }).collect::<Vec<_>>());
        Some(div().flex().flex_col().flex_none().child(head).children(lines.into_iter().flatten()).into_any_element())
    }
    fn soon(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (rows, undo) = (&self.lists.soon, self.p.filter.read(cx).can_undo_answer() == Some(true));
        if rows.is_empty() && !undo { return None }
        let (n, list) = (rows.len(), answers(rows));
        let head = self.head(Fold::Soon, GOLD_HI, "soon", cx).child("Moving soon").map(|d| if n > 0 { d.child(badge(n, GOLD_HI)).child(hint_("moves by itself if the price holds")) } else { d.child(hint_("all applied")) }).child(div().flex_1())
            .when(undo, |d| d.child(link("undo-soon").flex().items_center().gap(px(4.)).child(icon('\u{f0e2}', XS)).child("Undo").tooltip(tip("Undo your last Apply now (Ctrl + Z)")).on_click(cx.listener(|this, _, _, cx| { cx.stop_propagation(); this.undo(cx) }))))
            .when(n > 0, |d| d.child(fold_button("soon-all").child(format!("Apply all {n} now")).tooltip(tip("Move every item here to today's price now")).on_click(cx.listener(move |this, _, _, cx| { cx.stop_propagation(); this.answer(list.clone(), Answer::Apply, true, cx) }))));
        let open = !self.shut.contains(&Fold::Soon) && n > 0;
        let sorts = open.then(|| {
            let col = |by: Sort, name: &'static str| {
                let sign = (self.sort.0 == by).then(|| icon(if self.sort.1 { '\u{f0d8}' } else { '\u{f0d7}' }, XS));
                div().placed(name).flex().items_center().gap(px(4.)).cursor_pointer().hover(|s| s.text_color(ACCENT)).child(name).children(sign).tooltip(tip(format!("Sort by {}; click again to turn it round", name.to_lowercase())))
                    .on_click(cx.listener(move |this, _, _, cx| { this.sort = (by, this.sort.0 == by && !this.sort.1); review::sort(&mut this.lists.soon, this.sort.0, this.sort.1); cx.notify() }))
            };
            columns(22.).body(XS).text_color(DIM).child(name_col().child(col(Sort::Name, "Item"))).child(step_col().flex().justify_center().child(col(Sort::Step, "Step"))).child(price_col().child(col(Sort::Price, "Price")))
                .child(week_col().child("7 days")).child(end_col().child(col(Sort::When, "Moves"))).child(last_col())
        });
        let lines = open.then(|| rows.iter().map(|l| {
            let (m, one) = (&l.m, answers([l]));
            let id = |what: &str| SharedString::from(format!("soon-{what}-{}", m.key));
            columns(28.).child(name_col().child(self.named(id("name"), &m.name, &l.item, cx))).child(self.full(id("steps"), l, cx)).child(self.old_new(m.was, m.live, m.to > m.from, cx)).child(week_cell(id("week"), &l.trust.week, l.trust.days))
                .child(end_col().child(div().placed(id("when")).num(XS).text_color(WARN).child(in_text(l.at, self.now)).tooltip(tip(format!("Moves {} if poe.ninja's price stays past the step's line{}", until_text(l.at), if m.doubt { " (3 days: few listings or a 10x rise)" } else { "" })))))
                .child(last_col().child(icon_button(id("apply"), '\u{f00c}', format!("Move {} to {} now", m.name, step_name(m.to))).text_color(ACCENT).on_click(cx.listener(move |this, _, _, cx| this.answer(one.clone(), Answer::Apply, true, cx)))))
        }).collect::<Vec<_>>());
        Some(div().flex().flex_col().flex_none().child(head).children(sorts).children(lines.into_iter().flatten()).into_any_element())
    }
    fn old_new(&self, was: f64, live: f64, up: bool, cx: &App) -> Div {
        price_col().num(SM).gap(px(4.)).child(self.price(was, cx)).child(arrow()).child(div().text_color(if up { UP } else { DOWN }).child(self.price(live, cx)))
    }
    fn day(&self, day: &str, n: Count, cx: &mut Context<Self>) -> AnyElement {
        let (open, key) = (self.open.contains(day), day.to_string());
        let counts: Vec<Div> = [(n[0], "up", UP), (n[1], "down", DOWN), (n[2], "kept", DIM)].into_iter().filter(|c| c.0 > 0).enumerate()
            .flat_map(|(i, (n, what, ink))| (i > 0).then(|| div().child("·")).into_iter().chain([div().text_color(ink).child(format!("{n} {what}"))])).collect();
        let head = band(SharedString::from(format!("day-{day}")), open, GOLD_HI).on_click(cx.listener(move |this, _, _, cx| this.toggle_day(&key, cx))).child(day_label(day, self.now)).child(hint_("").flex().gap(px(4.)).children(counts));
        let body = open.then(|| match self.rows.get(day) {
            None => vec![div().px(px(12.)).py(px(8.)).body(XS).text_color(DIM).child("Loading...").into_any_element()],
            Some(rows) => rows.iter().enumerate().map(|(i, r)| {
                let m = &r.m;
                let id = |what: &str| SharedString::from(format!("log-{what}-{day}-{i}"));
                let cat = Cat::ALL.iter().copied().find(|c| c.as_str() == m.c.as_str()).unwrap_or(Cat::Orbs);
                let steps = step_col().flex().items_center().gap(px(4.)).child(self.tag(cat, m.f, cx)).map(|d| if m.w == Who::Kept { d.child(div().flex_1().body(XS).text_color(DIM).child("stayed")) } else { d.child(arrow()).child(self.tag(cat, m.t, cx)) });
                let who = match m.w { Who::Auto => "by itself", Who::You => "you applied", Who::Kept => "you kept it" };
                columns(28.).when(m.w == Who::Kept, |d| d.opacity(0.8)).child(name_col().child(self.named(id("name"), &m.n, &r.item, cx))).child(steps).child(self.old_new(m.a, m.b, m.t > m.f, cx)).child(week_cell(id("week"), &r.week, r.days))
                    .child(end_col().child(div().placed(id("who")).body(XS).text_color(if m.w == Who::Auto { DIM } else { ACCENT }).child(who).tooltip(tip(time_text(m.at))))).child(last_col()).into_any_element()
            }).collect(),
        });
        div().flex().flex_col().flex_none().child(head).children(body.into_iter().flatten()).into_any_element()
    }
}
fn rows_of(list: Vec<Logged>, items: &Items) -> Vec<LogRow> { list.into_iter().map(|m| { let (item, week, days) = items.logged(&m); LogRow { m, item, week, days } }).collect() }

fn arrow() -> Div { div().flex_none().body(XS).text_color(FAINT).child("→") }
fn hint_(t: impl Into<SharedString>) -> Div { div().min_w_0().truncate().body(XS).text_color(DIM).child(t.into()) }
fn badge(n: usize, ink: Rgba) -> Div { div().flex_none().px(px(7.)).rounded(px(9.)).bg(if ink == WARN { WARN } else { GOLD }).text_color(PANEL_SOLID).body(XS).child(n.to_string()) }
/// A list's header: a click folds it.
fn band(id: SharedString, open: bool, ink: Rgba) -> Stateful<Div> {
    div().placed(id).folds(open).flex().flex_none().items_center().gap(px(10.)).px(px(12.)).py(px(6.)).bg(PANEL_2).border_t_1().border_b_1().border_color(LINE_STRONG).label(px(16.)).text_color(ink).cursor_pointer().reach().child(icon(if open { '\u{f078}' } else { '\u{f054}' }, XS))
}
fn fold_button(id: &'static str) -> Stateful<Div> { div().placed(id).flex_none().px(px(12.)).py(px(1.)).border_1().border_color(FRAME_HI).rounded(px(2.)).label(px(13.)).text_color(GOLD_HI).cursor_pointer().hover(|s| s.border_color(ACCENT).text_color(ACCENT)) }
fn link(id: &'static str) -> Stateful<Div> { div().placed(id).flex_none().body(XS).text_color(ACCENT).cursor_pointer().hover(|s| s.underline()) }
fn columns(tall: f32) -> Div { div().flex().flex_none().items_center().gap(px(8.)).min_h(px(tall)).px(px(12.)).border_b_1().border_color(LINE) }
fn name_col() -> Div { div().flex().w(px(300.)).min_w_0() }
fn step_col() -> Div { div().flex_none().w(px(150.)) }
fn price_col() -> Div { div().flex().flex_none().w(px(150.)).items_center().justify_end() }
fn week_col() -> Div { div().flex_1().min_w(px(48.)) }
fn end_col() -> Div { div().flex().flex_none().w(px(76.)).justify_end() }
fn last_col() -> Div { div().flex().flex_none().w(px(24.)).justify_center() }
fn week_cell(id: SharedString, week: &[f64], days: usize) -> Div {
    week_col().when(week.len() > 1, |d| d.child(div().placed(id).w_full().h(px(16.)).child(spark(week, if week[week.len() - 1] >= week[0] { UP } else { DOWN })).tooltip(tip(format!("poe.ninja, last {}", days_text(days))))))
}
/// The labels as they drop, for a move's hover.
struct Labels([(u8, Option<Patch>); 2], SharedString);
impl Render for Labels {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let [a, b] = &self.0;
        let one = |x: &(u8, Option<Patch>)| match &x.1 { Some(p) => label(self.1.clone(), p, 0.7, false).flex_none(), None => div().body(XS).text_color(DIM).child("Hidden") };
        div().flex().items_center().gap(px(6.)).px(px(8.)).py(px(5.)).bg(PANEL_2).border_1().border_color(LINE_STRONG).child(one(a)).child(arrow()).child(one(b))
    }
}

impl Render for Prices {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mode = self.mode(cx);
        let at = self.p.filter.read(cx).market.at;
        let from = at.map_or("waiting for prices".to_string(), |at| format!("prices from {}", ago_phrase(Some(at), self.now.max(at))));
        let head = div().flex().flex_none().items_center().gap(px(12.)).px(px(12.)).pt(px(10.)).pb(px(8.)).border_b_1().border_color(LINE).child(div().label(px(15.)).text_color(GOLD).child("How your filter follows poe.ninja prices"))
            .when(self.saved, |d| d.child(hint_("Saved"))).child(div().flex_1()).child(hint_(from).digits());
        let modes = div().flex().flex_none().gap(px(6.)).px(px(12.)).py(px(8.)).border_b_1().border_color(LINE).children(MODES.iter().enumerate().map(|(i, (id, name, hint, title))| {
            let lit = i == mode;
            div().placed(*id).flex().flex_1().min_w_0().flex_col().gap(px(2.)).px(px(8.)).py(px(5.)).border_1().rounded(px(2.)).cursor_pointer().border_color(if lit { ACCENT } else { LINE_STRONG }).bg(if lit { ACCENT_SOFT } else { CHIP_GROUND }).hover(|s| s.border_color(FRAME_HI))
                .child(div().label(px(14.)).text_color(if lit { GOLD_HI } else { GOLD }).child(*name)).child(div().body(XS).text_color(DIM).child(*hint)).tooltip(tip(*title)).on_click(cx.listener(move |this, _, _, cx| this.set_mode(i, cx)))
        }));
        let note = |t: &'static str| div().flex_none().px(px(12.)).py(px(8.)).body(SM).text_color(DIM).child(t);
        let asks = mode > 0;
        let bar = asks.then(|| self.bar(cx));
        let chips = if asks { self.chips(cx) } else { None };
        let none = (asks && self.lists.waiting.is_empty()).then(|| note("Nothing is waiting for you. A price that would change the step an item shows at shows up here, and the item stays where it is until you answer."));
        let mut lists: Vec<AnyElement> = vec![];
        if asks {
            for (f, rows) in review::groups(&self.lists.waiting, self.cat) { lists.push(self.group(f, rows, cx)) }
            for f in [Fold::Later, Fold::Kept] { lists.extend(self.answered(f, cx)) }
        }
        lists.extend(self.soon(cx));
        let empty = self.days.is_empty().then(|| note("No moves logged yet. From now on, each item that moves to another step by its price, and each one you keep, is listed here by day."));
        let days: Vec<AnyElement> = self.days.iter().map(|(d, n)| self.day(d, *n, cx)).collect();
        div().placed("prices").track_focus(&self.focus).on_key_down(cx.listener(Self::key)).size_full().flex().flex_col().body(MD).child(head).child(modes).children(bar).children(chips)
            .child(div().placed("price-lists").flex_1().min_h_0().overflow_y_scroll().flex().flex_col().children(none).children(lists)
                .child(div().flex_none().px(px(12.)).pt(px(10.)).pb(px(4.)).label(px(15.)).text_color(GOLD).child("Recent moves")).children(empty).children(days))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use woke_loot::style::Colour;
    #[test]
    fn a_pale_step_reads_by_its_border() {
        let of = |t: [f64; 3], b: [f64; 3]| readable(&Patch { text: Some(Colour::new(t, 255.)), background: Some(Colour::new([255.; 3], 255.)), border: Some(Some(Colour::new(b, 255.))), ..Patch::default() }).0;
        assert_eq!(of([255., 220., 200.], [160., 0., 0.]), css(&Colour::new([160., 0., 0.], 255.)));
        assert_eq!(of([255., 220., 200.], [255., 250., 0.]), css(&Colour::new([20., 14., 8.], 255.)));
        assert_eq!(of([10., 10., 10.], [255., 0., 0.]), css(&Colour::new([10., 10., 10.], 255.)));
    }
}
