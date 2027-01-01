//! The trade allowance: the bar under a check once half of it is used, its
//! hover card with who used it, and the line under a "Retry after" error. And
//! the meter Net worth has at its foot: both kinds, always, with the same card.
use woke_ui::look::wide;
use woke_ui::places::Placed as _;
use gpui::{AnyElement, App, Bounds, Context, Div, FocusHandle, PathBuilder, Pixels, Rgba, SharedString, Stateful, Task, Window, anchored, canvas, deferred, div, fill, point, prelude::*, px, relative, size};
use serde_json::{Value, json};
use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;
use woke_net::Client;
use woke_net::trade::allowance::{Card, Span, Kind, Level, Sync, Tool, Traffic, TypeRow, period_label, short_wait, wait_label, level_of, meter_line};
use woke_ui::look;
use woke_ui::theme::*;
use woke_ui::widgets::{bar_button, tip};

/// Asks the app one of its own calls ("trade-allowance"). None: nobody answers it.
/// Called off the drawing thread.
pub type Ask = Arc<dyn Fn(&str, &Value) -> Option<Value> + Send + std::marker::Sync>;
/// Takes back what a note at the foot says.
pub type Undo = Rc<dyn Fn(&mut App)>;

/// A window that shows it.
pub trait Metered: Render + Sized {
    fn meter(&mut self) -> &mut Meter;
    /// Who asks the trade site for all of the app; none before there is one.
    fn client(&self) -> Option<Client>;
    fn poe2(&self) -> bool;
    /// A short note at its foot, with a way back.
    fn told(&mut self, words: &'static str, undo: Undo, cx: &mut Context<Self>);
    /// The app did what a button of the card asked for.
    fn done(&mut self, _: &mut Context<Self>) {}
}

#[derive(Default)]
pub struct Meter {
    ask: Option<Ask>,
    /// Every tool's calls, and when our own last ones were as it was read.
    all: Option<(Traffic, Own)>,
    /// Whether the stash sync is on, asked once.
    syncs: Option<bool>,
    /// The next reading, and our own last answers as it was planned.
    tick: Option<(Task<()>, Own)>,
    at: Rc<Cell<Bounds<Pixels>>>,
    open: bool,
    /// The card about to come or go, until the mouse changes its mind.
    turn: Option<Task<()>>,
    on_bar: bool,
    on_card: bool,
    /// The meter's rows: the one the card is of, where each is, and the keyboard's hold on them and on the card.
    row: Option<Kind>,
    rows: [Rc<Cell<Bounds<Pixels>>>; 2],
    keys: [Option<FocusHandle>; 3],
}
/// When this app's last search and read were answered.
type Own = [Option<f64>; 2];
fn own(client: Option<&Client>) -> Own { let Some(a) = client.map(Client::allowance) else { return [None; 2] }; [a.search, a.fetch].map(|u| u.map(|u| u.read_at)) }

impl Meter {
    pub fn ask_with(&mut self, ask: Ask) { self.ask = Some(ask) }
    pub fn asks(&self) -> Option<Ask> { self.ask.clone() }
    pub fn show(&mut self) { self.open = true }
    /// Every tool's count, unless a check has been answered since it was read.
    fn now(&self, client: Option<&Client>) -> Traffic {
        match &self.all { Some((all, seen)) if *seen == own(client) => all.clone(), _ => client.map(Client::traffic).unwrap_or_default() }
    }
}

/// Runs off the drawing thread. `syncs`: known from an earlier time.
fn read(ask: &Ask, poe2: bool, syncs: Option<bool>) -> Option<(Traffic, bool)> {
    let mut all = Traffic::from(&ask("trade-allowance", &Value::Null)?);
    let on = poe2 && syncs.unwrap_or_else(|| ask("poe2-stash", &json!({})).is_some_and(|a| a["off"] != json!(true)));
    if on {
        let kinds = ask("poe2-sync-exclusions", &json!({})).unwrap_or_default();
        let list = |k: &str| kinds[k].as_array().cloned().unwrap_or_default();
        let word = |v: &Value| v.as_str().unwrap_or_default().to_string();
        let end = ask("poe2-stash-sync-pause", &json!({})).and_then(|a| a["pausedUntil"].as_f64());
        all.sync = Some(Sync {
            paused_for: end.map_or(0., |end| (end - all.now()).max(0.)),
            excluded: list("excluded").iter().map(word).collect(),
            labels: list("options").iter().map(|o| (word(&o["key"]), word(&o["label"]))).collect(),
        });
    }
    Some((all, on))
}

/// Asks the app something, then reads everything again. `wait`: how long before that.
fn refresh<T: Metered>(this: &mut T, wait: Duration, first: Option<(&'static str, Value)>, cx: &mut Context<T>) {
    let (client, poe2) = (this.client(), this.poe2());
    let (ask, syncs) = (this.meter().ask.clone(), this.meter().syncs);
    let planned = own(client.as_ref());
    let does = first.is_some();
    let task = cx.spawn(async move |this, cx| {
        if !does { cx.background_executor().timer(wait).await }
        let seen = own(client.as_ref());
        let got = match ask {
            Some(ask) => cx.background_spawn(async move {
                if let Some((op, args)) = first { ask(op, &args); }
                read(&ask, poe2, syncs)
            }).await,
            None => None,
        };
        let _ = this.update(cx, |this: &mut T, cx| {
            let m = this.meter();
            m.tick = None;
            if let Some((all, on)) = got { (m.all, m.syncs) = (Some((all, seen)), Some(on)) }
            if does { this.done(cx) }
            cx.notify();
        });
    });
    this.meter().tick = Some((task, planned));
}

fn tone(level: Level) -> Rgba { match level { Level::Ok => DIM, Level::Warn => WARN, Level::Bad => DOWN } }
fn mix(tone: Rgba, a: f32) -> Rgba { Rgba { a, ..tone } }
fn track(share: f64, high: f32, fill: Rgba) -> Div {
    div().h(px(high)).flex_1().min_w(px(48.)).bg(LINE).rounded(px(2.)).overflow_hidden().child(div().h_full().w(relative(share.clamp(0., 1.) as f32)).bg(fill))
}

/// The card comes once the mouse has rested on the bar: on its way to a button it only passes over.
const REST: Duration = Duration::from_millis(400);
/// The mouse has a moment to get from the bar to the card's buttons.
const LEAVE: Duration = Duration::from_millis(250);

fn hovered<T: Metered>(this: &mut T, cx: &mut Context<T>) {
    let m = this.meter();
    let on = m.on_bar || m.on_card;
    if on == m.open { m.turn = None; return cx.notify() }
    m.turn = Some(cx.spawn(async move |this, cx| {
        cx.background_executor().timer(if on { REST } else { LEAVE }).await;
        let _ = this.update(cx, |this: &mut T, cx| { this.meter().open = on; cx.notify() });
    }));
}

/// Under the check, once half of the trade site's allowance is used.
pub fn bar<T: Metered>(this: &mut T, cx: &mut Context<T>) -> Option<AnyElement> {
    let client = this.client()?;
    let all = watched(this, cx);
    let (kind, share, level, words) = all.uses.bar()?;
    let poe2 = this.poe2();
    let m = this.meter();
    let at = m.at.clone();
    let card = m.open.then(|| all.card(kind)).flatten().map(|c| over(m.at.get().origin + point(px(10.), px(-6.)), card(&c, all.sync.as_ref(), Some(&client), poe2, cx), cx));
    Some(div().placed("allowance").debug_selector(|| "allowance".into()).relative().flex_none().flex().items_center().gap(px(8.)).px(px(10.)).pt(px(2.)).pb(px(3.)).border_t_1().border_color(LINE).num(XS)
        .child(canvas(move |b, _, _| at.set(b), |_, _, _, _| ()).absolute().top_0().left_0().size_full())
        .on_hover(cx.listener(|this, on: &bool, _, cx| { this.meter().on_bar = *on; hovered(this, cx) }))
        .child(div().label(MD).text_color(DIM).whitespace_nowrap().child("Trade allowance")).child(track(share, 4., tone(level)))
        .child(div().whitespace_nowrap().text_color(tone(level)).relative().children(woke_ui::places::word(|| format!("allowance {words}"))).child(words.clone())).children(card).into_any_element())
}

/// The card, its foot at `at`. The mouse on it keeps it.
fn over<T: Metered>(at: gpui::Point<Pixels>, body: Div, cx: &mut Context<T>) -> gpui::Deferred {
    let body = body.placed("allowance-card").debug_selector(|| "allowance-card".into()).occlude().on_hover(cx.listener(|this, on: &bool, _, cx| { this.meter().on_card = *on; hovered(this, cx) }));
    deferred(anchored().position(at).anchor(gpui::Anchor::BottomLeft).snap_to_window_with_margin(px(8.)).child(body)).with_priority(9)
}

/// Counts run out by themselves, and other tools use it too: looked at every 5 seconds while drawn.
/// Not in the first drawing: every tool's count comes a moment after it.
/// A check answered since is read soon too.
fn watched<T: Metered>(this: &mut T, cx: &mut Context<T>) -> Traffic {
    let client = this.client();
    let is = own(client.as_ref());
    let m = this.meter();
    if m.tick.as_ref().is_none_or(|t| t.1 != is) {
        let known = m.ask.is_none() || m.all.as_ref().is_some_and(|a| a.1 == is);
        refresh(this, Duration::from_millis(if known { 5000 } else { 300 }), None, cx);
    }
    this.meter().now(client.as_ref())
}

/// How much of a row the meter takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way { /** Names, bars and numbers. */ Whole, /** A sign for each name, and a short bar. */ Small, /** Without the bars. */ Numbers, /** Without over how long. */ Least }
/// Both kinds, always, in a row: how much of each is used, once for each of these ways, and the card of the one the mouse or the keyboard is on.
pub fn meter<T: Metered>(this: &mut T, ways: &[Way], w: &Window, cx: &mut Context<T>) -> (Vec<AnyElement>, Option<AnyElement>) {
    let (all, client, poe2) = (watched(this, cx), this.client(), this.poe2());
    let m = this.meter();
    let keys = [0, 1, 2].map(|i| m.keys[i].get_or_insert_with(|| if i < 2 { cx.focus_handle().tab_index(0).tab_stop(true) } else { cx.focus_handle() }).clone());
    let held = w.last_input_was_keyboard().then(|| Kind::ALL.into_iter().find(|k| keys[*k as usize].is_focused(w)).or(m.row.filter(|_| keys[2].contains_focused(w, cx)))).flatten();
    if held.is_some() { m.row = held }
    let on = held.or(m.row.filter(|_| m.open));
    let open = on.and_then(|k| Some((k, all.card(k)?))).map(|(k, c)| over(m.rows[k as usize].get().origin - point(px(0.), px(4.)), card(&c, all.sync.as_ref(), client.as_ref(), poe2, cx).track_focus(&keys[2]), cx));
    let rows = m.rows.clone();
    let row = |k: Kind, way: Way, cx: &mut Context<T>| {
        let (u, at) = (all.uses.of(k), rows[k as usize].clone());
        let locked = u.is_some_and(|u| u.blocked_for > 0.);
        let share = if locked { 1. } else { u.and_then(|u| u.fullest).map_or(0., |w| w.share()) };
        let words = match u { _ if locked => "Locked".into(), Some(u) => meter_line(u.fullest), None => "none yet".into() };
        let words = if way == Way::Least { words.split(" \u{b7} ").next().unwrap_or_default().to_string() } else { words };
        let level = level_of(share);
        div().placed(["allowance-search", "allowance-fetch"][k as usize]).relative().flex().flex_none().items_center().gap(px(if way == Way::Whole { 6. } else { 3. })).track_focus(&keys[k as usize]).focus_visible(|s| s.shadow(vec![shadow(0., 0., 0., 1., ACCENT, false)]))
            .child(canvas(move |b, _, _| at.set(b), |_, _, _, _| ()).absolute().top_0().left_0().size_full())
            .on_hover(cx.listener(move |this, on: &bool, _, cx| {
                let m = this.meter();
                // From one row to the other, whichever of the two is told first.
                if *on { (m.on_bar, m.row) = (true, Some(k)) } else if m.row == Some(k) { m.on_bar = false }
                hovered(this, cx)
            }))
            .map(|d| if way == Way::Whole { d.child(div().flex_none().label(XS).text_color(DIM).whitespace_nowrap().child(k.label())).child(track(share, 4., tone(level)).flex_none().w(px(48.))) }
                else { d.child(icon(['\u{f002}', '\u{f03a}'][k as usize], px(9.)).text_color(DIM)).when(way == Way::Small, |d| d.child(track(share, 4., tone(level)).flex_none().w(px(20.)).min_w_0())) })
            .child(div().relative().digits().whitespace_nowrap().text_color(tone(level)).children(woke_ui::places::word(|| format!("{} {words}", k.label()))).child(words.clone()))
    };
    let all = ways.iter().map(|way| div().placed("trade-allowance").flex_none().flex().items_center().gap(px(10.)).body(XS).children(Kind::ALL.map(|k| row(k, *way, cx))).into_any_element()).collect();
    (all, open.map(IntoElement::into_any_element))
}

fn ring(share: f64, tone: Rgba) -> impl IntoElement {
    canvas(|_, _, _| (), move |b, _, w, _| {
        let (mid, r) = (b.center(), b.size.width * 0.375);
        for (share, colour) in [(1., LINE), (share.clamp(0., 1.), tone)] {
            let steps = (share * 48.).ceil() as usize;
            if steps == 0 { continue }
            let mut p = PathBuilder::stroke(b.size.width * 0.15);
            for i in 0..=steps {
                let turn = (i as f64 / steps as f64 * share * std::f64::consts::TAU - std::f64::consts::FRAC_PI_2) as f32;
                let to = point(mid.x + r * turn.cos(), mid.y + r * turn.sin());
                if i == 0 { p.move_to(to) } else { p.line_to(to) }
            }
            if let Ok(p) = p.build() { w.paint_path(p, gpui::Hsla::from(colour)) }
        }
    }).size(px(18.)).flex_none()
}

fn type_colour(t: &TypeRow) -> Rgba {
    if t.tool == Tool::StashSync { return match t.key.as_str() { "gem" => GEM, "card" => DIVINATION, "currency" => CURRENCY, _ => FG } }
    match t.key.as_str() {
        a if a.starts_with('=') => UNIQUE,
        a if a.starts_with("Rare ") => RARE,
        a if a.starts_with("Magic ") => MAGIC,
        "Skill gems" => GEM,
        "Divination cards" => DIVINATION,
        "Currency" => CURRENCY,
        _ => FG,
    }
}

fn small_button(id: SharedString, words: String) -> Stateful<Div> { bar_button(id).h(look::tall(20.)).label(XS).child(words) }
/// A small button that asks the app something.
fn act<T: Metered>(id: impl Into<SharedString>, words: String, op: &'static str, args: Value, cx: &mut Context<T>) -> Stateful<Div> {
    small_button(id.into(), words)
        .on_click(cx.listener(move |this, _, _, cx| { cx.stop_propagation(); refresh(this, Duration::ZERO, Some((op, args.clone())), cx) }))
}
fn pause<T: Metered>(id: &'static str, words: &str, minutes: u32, cx: &mut Context<T>) -> Stateful<Div> {
    act(id, words.into(), "poe2-stash-sync-pause", json!({ "minutes": minutes }), cx)
}
fn exclude<T: Metered>(this: &mut T, key: &str, cx: &mut Context<T>) {
    let set = |key: &str, excluded: bool| Some(("poe2-sync-exclusions", json!({ "category": key, "excluded": excluded })));
    refresh(this, Duration::ZERO, set(key, true), cx);
    let (me, key) = (cx.weak_entity(), key.to_string());
    this.told("Left out of the stash sync", Rc::new(move |cx| { let _ = me.update(cx, |this: &mut T, cx| refresh(this, Duration::ZERO, set(&key, false), cx)); }), cx);
}
fn leave_out_button<T: Metered>(id: String, words: String, key: &str, name: &str, cx: &mut Context<T>) -> Stateful<Div> {
    let key = key.to_string();
    small_button(id.into(), words).on_click(cx.listener(move |this, _, _, cx| { cx.stop_propagation(); exclude(this, &key, cx) }))
        .tooltip(tip(format!("Leave {name} out of the stash sync from its next read. Undo in Settings.")))
}

/// "55 of 60 left · 5 min": of each of the site's rules that was used and lasts a minute or more. The
/// shorter ones are over before you've read them. `shown`: the one the card's head tells of already.
fn still_left(rules: &[(usize, f64, f64)], shown: Option<&Span>) -> Vec<String> {
    let num = woke_net::client::number_text;
    rules.iter().filter(|(used, max, sec)| *used > 0 && *sec >= 60. && shown.is_none_or(|w| w.max != *max))
        .map(|(used, max, sec)| format!("{} of {} left \u{b7} {}", num((max - *used as f64).max(0.)), num(*max), period_label(*sec))).collect()
}

/// The lit marks at a card's four corners (game-look.css .w-corners).
fn corners() -> impl IntoElement {
    canvas(|_, _, _| (), |b, _, w, _| {
        let (long, thin) = (px(10.), px(2.));
        for (x, y) in [(b.left(), b.top()), (b.right(), b.top()), (b.left(), b.bottom()), (b.right(), b.bottom())] {
            for (wide, high) in [(long, thin), (thin, long)] {
                let at = point(if x == b.left() { x } else { x - wide }, if y == b.top() { y } else { y - high });
                w.paint_quad(fill(Bounds::new(at, size(wide, high)), FRAME_HI));
            }
        }
    }).absolute().inset_0()
}

/// Which window is fullest, and what used it. `sync`: the stash sync, while it is on.
fn card<T: Metered>(card: &Card, sync: Option<&Sync>, client: Option<&Client>, poe2: bool, cx: &mut Context<T>) -> Div {
    let (tone, period) = (tone(card.level), period_label(card.window.period));
    let share = if card.blocked_for > 0. { 1. } else { card.window.share() };
    let paused = sync.map_or(0., |s| s.paused_for);
    let number = |n: usize| div().w(wide(23.)).flex_none().flex().justify_end().num(SM).child(n.to_string());
    let sub = |s: String| div().mt(px(4.)).label(MD).text_color(DIM).child(s);
    let fill = |t: Tool| if t == Tool::StashSync { INFO } else { ACCENT };
    let chip = |tone: Rgba, sign: char, words: String| div().flex().items_center().gap(px(4.)).px(px(7.)).h(look::tall(20.)).min_w_0().text_size(XS).text_color(tone)
        .border_1().border_color(mix(tone, 0.45)).bg(mix(tone, 0.1)).rounded(px(2.)).child(icon(sign, px(10.))).child(div().min_w_0().truncate().child(words));
    let most = card.types.iter().map(|t| t.n).max().unwrap_or(1).max(1);
    let top = card.tools.iter().map(|t| t.1).max().unwrap_or(1).max(1);
    let synced = card.tools.iter().any(|t| t.0 == Tool::StashSync && t.1 > 0);
    let in_tip = sync.is_some() && paused <= 0. && card.tips.iter().any(|t| t.sync);
    let num = woke_net::client::number_text;
    let types: Vec<_> = card.types.iter().map(|t| {
        let end = if t.can_exclude { leave_out_button(format!("exclude-{}", t.key), "Exclude".into(), &t.key, &t.label.to_lowercase(), cx).into_any_element() } else if t.excluded && sync.is_some() {
            act(format!("include-{}", t.key), "Undo".into(), "poe2-sync-exclusions", json!({ "category": t.key, "excluded": false }), cx).tooltip(tip("Left out of the stash sync. Undo reads it again.")).into_any_element()
        } else {
            div().text_size(XS).text_color(DIM).child(if t.tool == Tool::PriceCheck { "price check" } else { "" }).into_any_element()
        };
        div().flex().items_center().gap(px(6.)).child(div().w(wide(104.)).flex_none().truncate().text_color(type_colour(t)).child(t.label.clone()))
            .child(track(t.n as f64 / most as f64, 5., fill(t.tool))).child(number(t.n)).child(div().min_w(wide(66.)).flex_none().flex().justify_end().child(end))
    }).collect();
    let tips: Vec<_> = card.tips.iter().enumerate().map(|(i, t)| {
        // What it says whole; its buttons go under it when both don't fit.
        let row = div().mt(px(2.)).flex().flex_wrap().items_center().gap(px(6.))
            .child(chip(WARN, if t.sync { '\u{f2f1}' } else { '\u{f071}' }, t.short.clone()).placed(("allowance-tip", i)).tooltip(tip(t.line.clone())));
        if !t.sync || sync.is_none() { return row }
        row.child(div().flex_grow(1.).flex().justify_end().gap(px(6.))
            .children(t.exclude.as_ref().map(|(key, name)| leave_out_button("exclude-top".into(), format!("Exclude {name}"), key, name, cx)))
            .when(paused <= 0., |d| d.child(pause("pause-tip", "Pause 1 h", 60, cx).tooltip(tip("Pause the stash sync for an hour")))))
    }).collect();
    let acts = (sync.is_some() && (synced || paused > 0.) && !in_tip).then(|| {
        let row = div().mt(px(2.)).flex().items_center().gap(px(6.));
        if paused <= 0. { return row.child(pause("pause-sync", "Pause Sync 1 h", 60, cx)) }
        row.child(div().text_color(DIM).child(format!("Stash sync paused for {}", wait_label(paused)))).child(pause("resume-sync", "Resume", 0, cx))
    });
    let left: Vec<_> = client.map(Client::rules).into_iter().flatten().filter_map(|(label, rules, waiting)| {
        let says = still_left(&rules, (label == card.kind.label()).then_some(&card.window));
        if says.is_empty() && waiting == 0 { return None }
        Some(div().flex().gap(px(6.)).text_size(XS).child(div().w(wide(69.)).flex_none().text_color(if waiting > 0 { WARN } else { DIM }).child(label))
            .child(div().placed(SharedString::from(format!("allowance-left {label}"))).flex().flex_col().flex_1().min_w_0().num(XS).children(says))
            .when(waiting > 0, |d| d.child(div().flex_none().text_color(WARN).relative().children(woke_ui::places::word(|| format!("{waiting} waiting"))).child(format!("{waiting} waiting")))))
    }).collect();
    div().min_w(wide(219.)).max_w(wide(320.)).w(wide(300.)).px(px(10.)).py(px(8.)).flex().flex_col().gap(px(4.)).body(SM).text_color(FG)
        .bg(Rgba { a: 1., ..TIP_BG }).border_1().border_color(LINE).rounded(px(2.)).shadow(vec![shadow(0., 10., 30., 0., ca(0, 0.6), false)])
        .child(div().flex().items_center().gap(px(6.)).pb(px(4.)).mb(px(2.)).border_b_1().border_color(LINE).child(ring(share, tone))
            .child(div().label(SM).child(card.kind.label())).child(div().num(SM).bold().relative().children(woke_ui::places::word(|| format!("used {}/{}", num(card.window.hits), num(card.window.max)))).text_color(if card.level == Level::Ok { FG } else { tone }).child(format!("{}/{}", num(card.window.hits), num(card.window.max))))
            .child(div().text_color(DIM).child(format!("in {period}"))).child(div().flex_1())
            .when(card.blocked_for <= 0. && card.clears_in > 0., |d| d.child(div().flex().items_center().gap(px(3.)).placed("allowance-clears").num(XS).text_color(DIM).tooltip(tip(format!("The {period} window clears within {}.", wait_label(card.clears_in)))).child(icon('\u{f017}', px(10.))).child(short_wait(card.clears_in))))
            .child(div().text_size(XS).text_color(DIM).child(if poe2 { "PoE 2" } else { "PoE 1" })))
        .children(card.tools.iter().map(|(t, n)| {
            let sign = ['\u{f688}', '\u{f2f1}', '\u{f00a}'][*t as usize];
            let words = if *t == Tool::StashSync && paused > 0. { "Stash sync \u{b7} paused" } else { t.label() };
            div().flex().items_center().gap(px(6.)).child(div().w(wide(12.)).flex_none().text_color(DIM).child(icon(sign, px(11.)))).child(div().min_w(wide(80.)).flex_none().child(words))
                .child(track(*n as f64 / top as f64, 5., fill(*t))).child(number(*n))
        }))
        .when(!types.is_empty(), |d| d.child(sub(format!("{} by item type", card.kind.label()))).children(types))
        .when(card.blocked_for > 0., |d| d.child(div().mt(px(2.)).flex().child(chip(DOWN, '\u{f023}', format!("locked {}", short_wait(card.blocked_for))).placed("allowance-locked").tooltip(tip(format!("Locked by the trade site for {}.", wait_label(card.blocked_for)))))))
        .children(tips).children(acts)
        .when(!left.is_empty(), |d| d.child(sub("Still left".into())).children(left))
        .child(corners())
}

/// Under the price check's "Retry after" error: which limit ran out and which
/// tools filled it, with Pause sync when the stash sync helped.
pub fn why<T: Metered>(meter: &Meter, client: Option<&Client>, cx: &mut Context<T>) -> Option<Div> {
    let all = meter.now(Some(client?));
    let (line, synced) = all.why()?;
    let sync = all.sync.as_ref();
    let paused = sync.is_some_and(|s| s.paused_for > 0.);
    Some(div().flex().flex_wrap().items_center().gap(px(6.)).child(line)
        .when(paused, |d| d.child(div().text_color(DIM).child("Stash sync paused.")))
        .when(sync.is_some() && !paused && synced > 0, |d| d.child(pause("pause-why", "Pause Sync 1 h", 60, cx))))
}

// For the tests of the windows that have one.
impl Meter { pub fn traffic(&self, client: &Client) -> Traffic { self.now(Some(client)) } }
pub fn leave_out<T: Metered>(this: &mut T, key: &str, cx: &mut Context<T>) { exclude(this, key, cx) }
pub fn ask_app<T: Metered>(this: &mut T, op: &'static str, args: Value, cx: &mut Context<T>) { refresh(this, Duration::ZERO, Some((op, args)), cx) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn what_is_left_is_told_in_minutes() {
        // As the site gave them, with the seconds of grace the app adds.
        let rules = [(0, 3., 7.), (1, 15., 14.), (0, 15., 62.), (5, 60., 302.), (39, 600., 10802.)];
        assert_eq!(still_left(&rules, None), ["55 of 60 left \u{b7} 5 min", "561 of 600 left \u{b7} 3 h"]);
        assert_eq!(still_left(&[(9, 6., 302.)], None), ["0 of 6 left \u{b7} 5 min"]);
        assert!(still_left(&[(0, 1., 5.)], None).is_empty(), "nothing used, nothing said");
    }
}
