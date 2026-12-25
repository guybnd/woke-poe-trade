//! What stands around the lists in every tab: the cues at the foot, how old
//! the numbers are, a read under way, signing in, and the chips.
use super::bits::*;
use crate::feature::{Do, NetWorth};
use crate::rates::HOUR;
use crate::words::{self, Limit};
use gpui::{Animation, AnimationExt as _, AnyElement, App, Div, ElementId, Rgba, ScrollEvent, SharedString, Stateful, Window, div, prelude::*, px, relative};
use std::time::Duration;
use woke_allowance::Way;
use woke_feature::Handle;
use woke_sessions::rates::RateTime;
use woke_ui::parts::bits::{Spot, keys};
use woke_ui::parts::choose::segmented_told;
use woke_ui::parts::fit::first_that_fits;
use woke_ui::parts::look::*;
use woke_ui::parts::number;
use woke_ui::parts::popup::opener;
use woke_ui::parts::reach::ByKey as _;
use woke_ui::parts::states::{chip_button, empty_with, sign};
use woke_ui::parts::table::key_line;
use woke_ui::parts::{On, on};
use woke_ui::places::{Placed as _, word};
use woke_ui::text_input::{show_number, wheel};
use woke_ui::widgets::{button, tip};

/// What the foot says of the list: it shows or hides those rows on a click, or only says it.
#[derive(Clone)]
pub struct Cue { id: &'static str, symbol: char, text: SharedString, says: SharedString, act: Option<(bool, On<()>)> }
pub fn cue(id: &'static str, symbol: char, text: impl Into<SharedString>, says: impl Into<SharedString>, act: Option<(bool, On<()>)>) -> Cue { Cue { id, symbol, text: text.into(), says: says.into(), act } }
impl Cue {
    /// `short`: its sign, and its number where it has one. What it is stands under the mouse then.
    fn draw(&self, short: bool) -> Stateful<Div> {
        let (lit, whole) = (self.act.as_ref().is_some_and(|a| a.0), self.text.clone());
        let text: SharedString = if short { number_of(&self.text).to_string().into() } else { self.text.clone() };
        let says = if short { format!("{whole}\n{}", self.says).into() } else { self.says.clone() };
        let ink = if lit { GOLD } else { DIM };
        div().placed(self.id).flex().flex_none().items_center().gap(px(4.)).body(SM).whitespace_nowrap().text_color(ink).child(icon(self.symbol, px(10.)).text_color(if lit { GOLD } else { FAINT })).children(word(|| whole.clone()))
            .when(!text.is_empty(), |d| d.child(div().when(self.act.is_some(), |d| d.border_b_1().border_dashed().border_color(Rgba { a: 0.6, ..ink })).child(text))).tooltip(tip(says))
            .when_some(self.act.clone(), |d, (_, act)| d.cursor_pointer().reach().hover(|s| s.text_color(FG)).on_click(move |_, w, cx| act((), w, cx)))
    }
}
/// "4 tabs left out" is 4, "3/12 tabs" 3/12, and "Public tabs" nothing.
fn number_of(text: &str) -> &str { text.split(' ').next().filter(|t| t.starts_with(|c: char| c.is_ascii_digit())).unwrap_or("") }
/// Which keys and clicks the foot tells of.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tells { /** What a click on a row does, until you know. */ Clicks, /** `true`: the time window's too. */ Keys(bool) }
impl Tells {
    fn draw(self) -> AnyElement {
        match self {
            Tells::Clicks => div().placed("table-clicks").flex_none().flex().items_center().gap(px(4.)).body(XS).text_color(DIM).whitespace_nowrap().child(keys("Click")).child("a dashed number: your own price ·").child(keys("Right-click")).child("more").into_any_element(),
            Tells::Keys(time) => div().placed("table-keys").flex_none().child(key_line(time).p(px(0.))).into_any_element(),
        }
    }
}
/// The one line at the window's foot: what the list is made of, the keys, the trade site's limit and how old it is.
#[derive(Default)]
pub struct Foot { pub cues: Vec<Cue>, pub tells: Option<Tells>, /** PoE 1's own; PoE 2's have it on every tab. */ pub meter: bool, pub age: Option<Age> }
impl Foot {
    pub fn new(cues: Vec<Cue>, age: Age) -> Foot { Foot { cues, age: Some(age), ..Foot::default() } }
    /// The ways to draw it, the widest first: what it tells, how the meter is, and whether the cues are only their numbers.
    /// The bars get shorter first, then the keys go, then the bars, then words that stand under the mouse too. Clicks are told while they are new to you: all else gives way to them.
    pub fn ways(&self) -> Vec<(Option<Tells>, Way, bool)> {
        use Way::*;
        let mut all = vec![(self.tells, Whole, false), (self.tells, Small, false)];
        match self.tells {
            Some(Tells::Clicks) => all.extend([(self.tells, Numbers, false), (self.tells, Numbers, true)]),
            Some(Tells::Keys(true)) => all.push((Some(Tells::Keys(false)), Small, false)),
            _ => {}
        }
        all.extend([(None, Small, false), (None, Numbers, false), (None, Numbers, true), (None, Least, true)]);
        all
    }
    /// `meters`: one for each of `ways`, or none.
    pub fn draw(self, meters: Vec<AnyElement>) -> Div {
        let mut meters = meters.into_iter();
        let rows = self.ways().into_iter().map(|(tells, way, short)| {
            div().w_full().h_full().flex().items_center().gap(px(10.)).body(SM).text_color(DIM).children(self.cues.iter().map(|c| c.draw(short))).children(tells.map(Tells::draw)).child(div().flex_1())
                .children(meters.next()).children(self.age.as_ref().map(|a| a.draw(way == Way::Least))).into_any_element()
        }).collect();
        div().placed_div("foot").flex_none().h(woke_ui::look::tall(28.)).px(px(PAD)).border_t_1().border_color(LINE).child(div().relative().size_full().child(first_that_fits(rows)))
    }
}
/// How fresh it is: green up to an hour, then amber. And poe.ninja's prices.
pub struct Age { ink: Rgba, read: String, ninja: String, says: String }
pub fn read_age(ui: &Ui, what: &str, at: Option<i64>, reading: bool) -> Age {
    let (now, ninja) = (ui.now, ui.s.prices_at);
    Age {
        ink: if reading { GOLD } else if at.is_none_or(|a| now - a > HOUR) { WARN } else { UP },
        read: if reading { "reading…".into() } else { at.map_or("not read".into(), |a| words::ago(a, now)) },
        ninja: ninja.map_or(String::new(), |n| format!(" · ninja {}", words::ago(n, now))),
        says: format!("{}\n{}", if reading { format!("{what}: reading…") } else { at.map_or(format!("{what} not read yet"), |a| format!("{what} read {}", words::ago_phrase(a, now))) },
            ninja.map_or("poe.ninja prices loading".into(), |n| format!("poe.ninja prices from {}", words::ago_phrase(n, now)))),
    }
}
impl Age {
    fn draw(&self, short: bool) -> Stateful<Div> {
        let (ink, text) = (self.ink, format!("{}{}", self.read, if short { "" } else { &self.ninja }));
        div().placed("read-age").flex().flex_none().items_center().gap(px(4.)).num(XS).text_color(DIM).whitespace_nowrap().child(div().flex_none().size(px(6.)).rounded_full().bg(ink).shadow(vec![shadow(0., 0., 4., 0., ink, false)]))
            .child(icon('\u{f2f1}', px(9.)).text_color(FAINT)).children(word(|| text.clone())).child(text).tooltip(tip(self.says.clone()))
    }
}
/// A read under way: how far, over a lit bar. `thin`: under numbers that are there already.
pub fn progress(label: impl Into<SharedString>, of: Option<(i64, i64)>, note: Option<String>, thin: bool) -> Div {
    let of = of.filter(|o| o.1 > 0);
    let high = px(if thin { 2. } else { 3. });
    let lit = || div().absolute().top_0().h(high).bg(GOLD).shadow(vec![shadow(0., 0., 6., 0., Rgba { a: 0.6, ..GOLD_HI }, false)]);
    let bar = div().relative().w_full().h(high).overflow_hidden().bg(Rgba { a: 0.12, ..GOLD }).child(match of {
        Some((done, all)) => lit().left_0().w(relative((done as f32 / all as f32).clamp(0.04, 1.))).into_any_element(),
        // No count yet: a short lit piece slides across.
        None => lit().w(relative(0.3)).with_animation("slides", Animation::new(Duration::from_millis(1200)).repeat().with_easing(gpui::ease_in_out), |d, t| d.left(relative(-0.3 + 1.3 * t))).into_any_element(),
    });
    let count = |t: String| div().num(XS).text_color(DIM).child(t);
    div().placed_div("reading").flex().flex_none().flex_col().gap(px(4.)).px(px(PAD)).map(|d| if thin { d.pt(px(3.)).border_b_1().border_color(LINE) } else { d.py(px(12.)) })
        .child(div().flex().items_baseline().gap(px(8.)).map(|d| if thin { d.justify_end() } else { d.justify_between() }).child(caps(label)).children(of.map(|(d, a)| count(format!("{d} / {a}")))))
        .children(note.filter(|n| !n.is_empty()).map(count)).child(bar)
}
trait Put { fn placed_div(self, name: &'static str) -> Self; }
impl Put for Div { fn placed_div(self, name: &'static str) -> Div { self.relative().children(woke_ui::places::spot(|| name)) } }

/// What signing in gives and what it risks, with its button.
pub fn sign_in(ui: &Ui, text: &'static str) -> Div {
    let waits = ui.s.signing;
    empty_with(Some(sign('\u{f51e}')), text, vec![]).pb(px(8.))
        .child(div().max_w(px(380.)).body(SM).text_color(DIM).child("It uses a pathofexile.com page GGG doesn't support for tools. Their terms don't allow it. No bans are known, but it can stop working any time. Your login stays in the app and is never shared."))
        .child(button("sign-in").bg(BEVEL_PRIMARY).border_color(FRAME_LIT).text_color(GOLD_HI).when(waits, |d| d.opacity(0.5).cursor_default()).child(if waits { "Waiting for sign-in…" } else { "Sign in" }).when(!waits, |d| d.on_click(ui.tells(|| Do::SignIn))))
}

/// "Hide < 1 div": its words switch it, its number is typed or turned by the
/// wheel, and that switches it on.
pub fn hide_chip(ui: &Ui, of: Limit, w: &mut Window, cx: &mut App) -> Stateful<Div> {
    let (hide, chaos) = (words::Hide::of(&ui.s.set), of == Limit::Chaos);
    let (v, lit, key, on_key) = if chaos { (hide.chaos, hide.chaos_on, "hideBelowChaos", "hideChaosOn") } else { (hide.div, hide.div_on, "hideBelowDiv", "hideDivOn") };
    let idle = lit && hide.floor(ui.money.divine).1.is_some_and(|l| l != of);
    let says = match (idle, chaos) { (true, true) => "The divine limit is higher, so it is the one hiding rows", (true, false) => "The chaos limit is higher, so it is the one hiding rows", _ => "Hide rows worth less in total. Scroll the number or click it to type" };
    let set = { let ui = ui.clone(); on(move |n: f64, _: &mut Window, _: &mut App| if n >= 0. { ui.set(key, whole(n)); ui.set(on_key, true) }) };
    let (turn, flip) = (set.clone(), ui.clone());
    let id = if chaos { "hide-chaos" } else { "hide-div" };
    div().placed(id).flex().flex_none().items_center().gap(px(3.)).px(px(7.)).py(px(1.)).border_1().rounded(px(2.)).num(XS).whitespace_nowrap()
        .map(|d| if lit { d.text_color(FG).border_color(GOLD).bg(Rgba { a: 0.12, ..GOLD }) } else { d.text_color(DIM).border_color(LINE) }).when(idle, |d| d.opacity(0.55).border_dashed())
        .child(div().placed((id, 0usize)).label(SM).cursor_pointer().reach().hover(|s| s.text_color(GOLD_HI)).child("Hide <").on_click(move |_, _, cx| { cx.stop_propagation(); flip.set(on_key, !lit) }))
        .child(div().mb(px(1.)).line_height(px(13.)).border_b_1().border_dashed().border_color(DIM).child(number::shown(SharedString::from(format!("{id}-number")), show_number(v), v, set, w, cx)))
        .child(ui.coin_of(if chaos { ui.money.small_unit() } else { "div" }, 13.))
        .on_scroll(move |e: &ScrollEvent, w, cx| if let Some(up) = wheel::notch(id, e, cx) { turn(words::nudge(v, up, chaos), w, cx) }).tooltip(tip(says))
}
/// A number as JavaScript saves it: 60, not 60.0.
pub fn whole(n: f64) -> serde_json::Value { serde_json::to_value(crate::baseline::Num(n)).unwrap_or_default() }

const TIMES: [(RateTime, &str, &str); 3] = [
    (RateTime::Play, "Play", "Maps and other areas. Hideout, town, AFK and game closed left out.\nEvery per hour in the app uses this."),
    (RateTime::Hub, "+ Hideout", "Hideout and town count too. AFK and game closed left out.\nEvery per hour in the app uses this."),
    (RateTime::All, "All", "All time, AFK and game closed included.\nEvery per hour in the app uses this."),
];
const LOOT: [(bool, &str, &str); 2] = [
    (false, "Loot", "Per hour and today count items that came or went.\nPrice moves on what you held are left out"),
    (true, "+ Inflation", "Per hour and today count price moves on what you held too"),
];
fn times(f: &Handle<NetWorth>, id: &'static str, now: RateTime) -> AnyElement { let f = f.clone(); segmented_told(id, now, &TIMES, on(move |t, _: &mut Window, _: &mut App| f.act(Do::Count(t)))).into_any_element() }
/// Which time every per hour counts, side by side.
pub fn times_pick(ui: &Ui, id: &'static str) -> AnyElement { times(&ui.feature, id, ui.s.hours.time) }
/// Which time and what gains every per hour counts. A pick leaves its menu open.
pub fn counts_chip(ui: &Ui) -> Stateful<Div> {
    let (time, inflation) = (ui.s.hours.time, ui.s.inflation);
    let (t, l) = (TIMES.iter().find(|t| t.0 == time).unwrap_or(&TIMES[0]), LOOT[usize::from(inflation)]);
    let first = |s: &str| s.split('\n').next().unwrap_or_default().to_string();
    let spot = Spot::default();
    let feature = ui.feature.clone();
    let opens = opener(&spot, &ui.popups, "counts".into(), move |_| {
        let Some(s) = feature.state() else { return div().into_any_element() };
        let (a, b) = (feature.clone(), feature.clone());
        let head = |c: char, t: &'static str| div().flex().items_center().gap(px(6.)).label(MD).text_color(GOLD).child(icon(c, XS)).child(t);
        div().placed("counts-menu").flex().flex_col().gap(px(6.)).p(px(8.)).bg(ca(0x0a0806, 0.98)).border_1().border_color(LINE_STRONG).rounded(px(4.)).shadow(vec![shadow(0., 10., 30., 0., ca(0, 0.6), false)])
            .child(head('\u{f017}', "Time counted")).child(times(&a, "counts-time", s.hours.time))
            .child(head('\u{f51e}', "Counts")).child(segmented_told("counts-loot", s.inflation, &LOOT, on(move |i, _: &mut Window, _: &mut App| b.act(Do::Inflation(i))))).into_any_element()
    });
    chip_button("counts", false).relative().child(spot.mark()).child(div().num(XS).child(format!("{} · {}", t.1, l.1))).child(icon('\u{f0d7}', px(9.)).opacity(0.7))
        .tooltip(tip(format!("Per hour counts: {}\n{}.\nClick to change", first(t.2), first(l.2)))).on_click(opens)
}
/// A tab of yours to filter by, with its own colour on top.
pub fn tab_label(id: impl Into<ElementId>, name: impl Into<SharedString>, count: impl IntoElement, colour: Option<Rgba>, lit: bool, public: bool) -> Stateful<Div> {
    let name = name.into();
    div().placed(id).relative().flex().flex_none().items_center().gap(px(5.)).px(px(8.)).pt(px(5.)).pb(px(2.)).body(XS).whitespace_nowrap().bg(if lit { PANEL_3 } else { PANEL_2 }).text_color(if lit { FG } else { DIM })
        .border_1().border_color(if lit { GOLD } else { LINE }).rounded_t(px(2.)).cursor_pointer().reach().hover(|s| s.text_color(FG))
        .child(div().absolute().top_0().left_0().right_0().h(px(3.)).bg(colour.unwrap_or(LINE)))
        .children(public.then(|| icon('\u{f0ac}', px(9.)).text_color(UP))).children(word(|| name.clone())).child(name).child(div().text_color(FAINT).child(count))
}
/// "#ff8800", as a tab's colour is saved.
pub fn colour(hex: &str) -> Option<Rgba> { let h = hex.strip_prefix('#')?; (h.len() == 6).then(|| u32::from_str_radix(h, 16).ok().map(c)).flatten() }
