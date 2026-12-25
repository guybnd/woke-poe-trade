//! The card over every Loot page: Strictness, the palette, and the steps all
//! pages follow (CurrencyTab.vue's All loot, StrictnessSlider.vue).
use woke_ui::parts::moves::Folds as _;
use woke_ui::places::Placed as _;
use crate::edit::Scope;
use crate::level::SHORT;
use crate::nav::Loot;
use crate::pages::PageCx;
use crate::parts::bits::{NAME, icon_button};
use crate::parts::drag::{Held, follow, held};
use crate::parts::on;
use crate::parts::reach::{ByKey, hold};
use crate::parts::ruler::{RulerOpts, first_cat, ruler};
use gpui::{AnyElement, App, MouseButton, Window, div, prelude::*, px};
use std::rc::Rc;
use woke_loot::LEVEL_NAMES;
use woke_loot::cats::Kind;
use woke_loot::currency::{STEP_NAMES, slot_mult};
use woke_loot::js;
use woke_loot::tuning::TuningId;
use crate::look::*;
use woke_ui::widgets::tip;

const NOTCH: f32 = 54.4;
/// The Strictness ladder and what stands beside it. `tune`: with the tuning switch.
pub fn strictness(p: &PageCx, tune: bool, window: &mut Window, cx: &mut App) -> AnyElement {
    let state = held("strictness", window, cx);
    let keys = hold("strictness-keys", window, cx);
    let f = p.filter.read(cx);
    let c = f.currency();
    let start = f.market.start;
    let level = f.level();
    let now = state.read(cx).value(0).map_or(level, |v| v as usize);
    let says = f.ctx().map(|cx| {
        let n = start.map_or(now, |s| now.min(s.0));
        let slot = format!("Loot shows from {} a slot", f.rates().text(c.line * slot_mult(&cx, n), None));
        let w = &f.cfg.presets.weights;
        if !w.on { return slot }
        let line = js::round(10. * js::log2(woke_loot::weight_settings::line_of(&cx, w, n)));
        format!("{slot}; Gear line {}{}", if line > 0. { "+" } else { "" }, js::num(line))
    }).unwrap_or_default();
    let capped = |i: usize| start.is_some_and(|s| i > s.0);
    // The dots keep their size, the names under them grow with the text.
    let notch = NOTCH * (1. + woke_ui::look::widened()) / 2.;
    let high = px(16.) + woke_ui::look::tall(18.);
    let notches = (0..7).map(|i| {
        let dot = if i == now { diamond(12., c_(0xffd27a), c_(0xfff2c8), true) }
            else if i < now { diamond(9., c_(0x8a6a3a), ACCENT, false) }
            else { diamond(9., c_(0x241c12), c_(0x6b5a40), false) };
        div().w(px(notch)).h(high).flex().flex_col().items_center().justify_between().when(capped(i), |d| d.opacity(0.5)).child(dot)
            .child(if i == now { div().label(SM).text_color(ACCENT).whitespace_nowrap().child(LEVEL_NAMES[i]) }
                else { div().flex().items_center().gap(px(3.)).label(XS).text_color(FAINT).when(capped(i), |d| d.child(icon('\u{f023}', px(8.)))).child(SHORT[i]) })
    });
    let filter = p.filter.clone();
    let step = { let f = filter.clone(); on(move |d: f64, _: &mut Window, cx: &mut App| { let to = (level as f64 + d).clamp(0., 6.) as usize; if to != level { f.update(cx, |f, cx| f.set_level(to, cx)) } }) };
    let press = { let (state, keys) = (state.clone(), keys.clone()); move |_: &gpui::MouseDownEvent, w: &mut Window, cx: &mut App| { w.focus(&keys, cx); state.update(cx, |s, cx| { *s = Held(Some((0, now as f64))); cx.notify() }); cx.stop_propagation() } };
    // Pressed notch by notch: each is its own target, a drag goes on from there.
    let targets = (0..7).map(|i| { let (state, keys) = (state.clone(), keys.clone()); div().w(px(notch)).h_full().on_mouse_down(MouseButton::Left, move |_, w, cx| { w.focus(&keys, cx); state.update(cx, |s, cx| { *s = Held(Some((0, i as f64))); cx.notify() }); cx.stop_propagation() }) });
    let ladder = div().placed("ladder").relative().flex_none().w(px(notch * 7.)).h(high).cursor(woke_ui::cursors::ROW).grip(&keys, step).tooltip(tip(says)).on_mouse_down(MouseButton::Left, press)
        .child(div().absolute().left(px(notch / 2.)).right(px(notch / 2.)).top(px(7.)).h(px(2.)).bg(c_(0x3a2e1f)))
        .child(div().absolute().top_0().left_0().flex().children(notches))
        .child(div().absolute().top_0().left_0().size_full().flex().children(targets))
        .child(follow(state, Rc::new(|_, k| (k * 7.).floor().min(6.)), on(move |(_, v), _, cx| if v as usize != level { filter.update(cx, |f, cx| f.set_level(v as usize, cx)) })));
    let tuning = c.tuning_id();
    let tunes = tune.then(|| div().flex().flex_none().border_1().border_color(c_(0x4a3c26)).rounded(px(10.)).overflow_hidden().children([
        (TuningId::Std, "Standard", "Standard: each Strictness level shows about what NeverSink's filter does"),
        (TuningId::Woke, "Woke tuned", "Woke tuned: currency stays through Strict (PoE 2: from 0.2 ex); cheap cards, cheap uniques and plain rares go from Strict; campaign gear goes sooner"),
    ].map(|(t, name, says)| {
        let (lit, f) = (tuning == t, p.filter.clone());
        div().placed(name).px(px(8.)).py(px(1.)).body(XS).cursor_pointer().whitespace_nowrap().text_color(if lit { ACCENT } else { c_(0xa8987a) }).when(lit, |d| d.bg(ca(0xc8a565, 0.18))).when(t == TuningId::Woke, |d| d.border_l_1().border_color(c_(0x4a3c26)))
            .child(name).tooltip(tip(says)).on_click(move |_, _, cx| f.update(cx, |f, cx| f.edit_currency(cx, |c| c.tuning = (t != TuningId::default()).then_some(t))))
    })));
    // An older version's strictness by hand, beside the levels.
    let by_hand = c.mult.is_some().then(|| {
        let f = p.filter.clone();
        crate::parts::bits::ghost("default-level").child(icon('\u{f0e2}', XS)).child("Default").tooltip(tip(format!("Back to the filter's strictness, {} now", LEVEL_NAMES[f.read(cx).cfg.level.min(6)])))
            .on_click(move |_, _, cx| f.update(cx, |f, cx| f.edit_currency(cx, |c| c.mult = None)))
    });
    let league = start.map(|(cap, days)| {
        let f = p.filter.clone();
        div().placed("league").flex().flex_none().items_center().gap(px(4.)).px(px(8.)).py(px(1.)).rounded(px(10.)).border_1().border_color(c_(0x6fbf7a)).body(XS).text_color(c_(0x8fd49a)).cursor_pointer().whitespace_nowrap()
            .child(icon('\u{f024}', XS)).child(format!("League start · {days}d"))
            .tooltip(tip(format!("League start: all currency and fragments show, Strictness at most {}, until prices settle. Click to turn off for this league", LEVEL_NAMES[cap])))
            .on_click(move |_, _, cx| f.update(cx, |f, cx| f.start_off(cx)))
    });
    let mine = f.by_hand();
    let hand = (mine > 0).then(|| {
        let nav = p.nav.clone();
        div().placed("by-hand").flex().flex_none().items_center().gap(px(4.)).px(px(8.)).py(px(1.)).rounded(px(10.)).border_1().border_color(ACCENT).body(XS).text_color(ACCENT).cursor_pointer()
            .child(icon('\u{f007}', XS)).child(mine.to_string())
            .tooltip(tip(format!("Set by hand: {mine} {} Strictness doesn't move (a step, Always or hidden). Click to list them", if mine == 1 { "row or section" } else { "rows and sections" })))
            .on_click(move |_, _, cx| nav.update(cx, |n, cx| n.go(crate::nav::Tab::Loot, Some(Loot::AlwaysOn), cx)))
    });
    let (maps, fold) = crate::ladder::maps(p, window, cx);
    div().flex().flex_wrap().items_center().gap(px(8.)).child(div().label(SM).text_color(NAME).child("Strictness")).child(ladder).children(tunes).children(by_hand).children(league).child(maps).children(hand).children(fold).into_any_element()
}
/// A mark of the ladder: a square on its point, `size` wide before it's turned.
fn diamond(size: f32, ground: gpui::Rgba, line: gpui::Rgba, lit: bool) -> gpui::Div {
    div().flex_none().size(px(16.)).child(gpui::canvas(|_, _, _| (), move |b, _, w, _| {
        let at = b.center();
        let mut turned = |half: f32, ink: gpui::Rgba| {
            let half = px(half * std::f32::consts::SQRT_2);
            let mut p = gpui::PathBuilder::fill();
            p.move_to(gpui::point(at.x, at.y - half));
            p.line_to(gpui::point(at.x + half, at.y));
            p.line_to(gpui::point(at.x, at.y + half));
            p.line_to(gpui::point(at.x - half, at.y));
            p.close();
            if let Ok(p) = p.build() { w.paint_path(p, ink) }
        };
        // Its glow, softer outwards.
        if lit { for (more, a) in [(4., 0.10), (3., 0.12), (2., 0.16), (1., 0.24)] { turned(size / 2. + more, gpui::Rgba { a, ..ACCENT }) } }
        turned(size / 2., line);
        turned(size / 2. - 1., ground);
    }).size_full())
}
fn c_(hex: u32) -> gpui::Rgba { c(hex) }

pub fn all_loot(p: &PageCx, window: &mut Window, cx: &mut App) -> AnyElement {
    let f = p.filter.read(cx);
    let is_open = f.is_open("all-loot");
    let c = f.currency();
    let cat = first_cat(Kind::Currency, f.poe2());
    let vivid = c.vivid();
    let customs: usize = { let mut keys: Vec<&str> = c.rulers.keys().map(|k| k.as_str()).chain(c.off_by.keys().map(|k| k.as_str()).filter(|k| *k != "all")).collect(); keys.sort(); keys.dedup(); keys.len() };
    let starts = f.eff().map(|e| { let r = crate::edit::Ruler::new(&e, Scope::All); let rates = f.rates(); (1..=5).map(|s| format!("{} {}", STEP_NAMES[s], rates.text(r.shown[s - 1], None))).collect::<Vec<_>>().join(", ") }).unwrap_or_default();
    let title = format!("All loot: every page and section, unless it has custom steps{}. Steps start at {starts}. Click to {} the step prices", if customs > 0 { format!(" ({customs} have)") } else { String::new() }, if is_open { "fold" } else { "open" });
    let fold = p.filter.clone();
    let filter = p.filter.clone();
    let row = div().flex().flex_wrap().items_center().gap(px(10.))
        .child(div().placed("all").folds(is_open).relative().child(crate::tour::mark("all-open")).flex().flex_none().items_center().gap(px(6.)).cursor_pointer().child(icon(if is_open { '\u{f078}' } else { '\u{f054}' }, px(9.)).text_color(DIM)).child(div().body(MD).bold().text_color(FG).child("All loot"))
            .reach().tooltip(tip(title)).on_click(move |_, _, cx| fold.update(cx, |f, cx| f.fold("all-loot", cx))))
        .child(strictness(p, true, window, cx)).child(div().flex_1())
        .child(icon_button("palette", '\u{f53f}', if vivid { "Palette: Colourful. Each section its own colours and map icon colour" } else { "Palette: Classic. One ladder and one map icon per class, like the in-game filters players know; each section only colours the edge" })
            .when(vivid, |d| d.text_color(ACCENT)).on_click(move |_, _, cx| filter.update(cx, |f, cx| f.edit_currency(cx, |c| c.palette = if c.vivid() { None } else { Some("vivid".into()) }))))
        .when(customs > 0, |d| d.child(div().placed("customs").flex().flex_none().items_center().gap(px(4.)).body(XS).text_color(ACCENT).child(icon('\u{f1de}', XS)).child(customs.to_string())
            .tooltip(tip(format!("Custom steps: {customs} {} not on All loot's steps. Strictness still moves them. Click to list", if customs == 1 { "page or section" } else { "pages and sections" })))
            .cursor_pointer().on_click({ let nav = p.nav.clone(); move |_, _, cx| nav.update(cx, |n, cx| n.go(crate::nav::Tab::Loot, Some(Loot::AlwaysOn), cx)) })));
    let steps = is_open.then(|| div().relative().child(crate::tour::mark("all-steps")).child(ruler("all-steps", &p.filter, &p.popups, RulerOpts { scope: Scope::All, cat, name: None, samples: Default::default(), built_in: "Built-in".into(), others: vec![] }, window, cx)));
    div().relative().child(crate::tour::mark("all")).flex_none().mx(px(6.)).mt(px(6.)).flex().flex_col().gap(px(6.)).px(px(10.)).py(px(5.)).border_1().border_color(ACCENT).rounded(px(2.)).bg(PANEL).child(row).children(steps).into_any_element()
}
