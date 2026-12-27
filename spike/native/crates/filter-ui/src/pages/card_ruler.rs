//! The ruler of one item (LootRuler.vue as CurrencyCard.vue uses it): the steps
//! as wide as their prices, and where the item's pile and one of it land. A
//! needle dragged sets the price bias.
use woke_ui::places::Placed as _;
use crate::edit::Ruler;
use crate::look::*;
use crate::parts::bits::{NONE, css, measured, text_width};
use crate::parts::drag::{Held, follow, part};
use crate::parts::{On, on};
use crate::parts::slider::BIAS;
use crate::price::{Label, Rates};
use crate::scale::{self, Tiled, right_end, spread};
use gpui::{AnyElement, App, Entity, MouseButton, MouseDownEvent, SharedString, Window, canvas, div, pattern_slash, prelude::*, px, relative};
use std::cell::Cell;
use std::rc::Rc;
use woke_loot::currency::STEP_NAMES;
use woke_loot::style::Patch;
use woke_ui::widgets::tip;

/// What a pile of so many counts for at a bias, in chaos.
pub type Worth = Rc<dyn Fn(f64, f64) -> f64>;
pub struct Pile { pub n: f64, pub bright: bool }
pub struct Opts {
    pub id: SharedString,
    pub name: SharedString,
    pub looks: [Patch; 6],
    /// The stack each step starts at, at the price shown now.
    pub from: [Option<f64>; 5],
    pub shown: u8,
    pub faint: bool,
    pub stackable: bool,
    /// It's an average of its uniques.
    pub avg: bool,
    pub rates: Rates,
    pub worth: Worth,
    /// The pile the card follows first. None: its step is set by hand.
    pub piles: Vec<Pile>,
    pub pct: f64,
    /// Where the pile sits with no bias, when it has one.
    pub ghost: Option<f64>,
    pub picture: Rc<dyn Fn(&str, &App) -> AnyElement>,
    pub drag: Option<On<f64>>,
}
/// What a drag began at: the pile, its worth, and the worth under the mouse.
#[derive(Clone, Copy)]
struct Grab { n: f64, worth: f64, at: f64 }

/// The bias in fives that makes a pile worth `target`.
pub fn pct_for(worth: &dyn Fn(f64, f64) -> f64, target: f64, n: f64) -> f64 {
    let (mut lo, mut hi) = (BIAS.min, BIAS.max);
    for _ in 0..30 {
        let mid = (lo + hi) / 2.;
        if worth(mid, n) < target { lo = mid } else { hi = mid }
    }
    (((lo + hi) / 2. / BIAS.step).round() * BIAS.step).clamp(BIAS.min, BIAS.max)
}
/// Which prices under the joins show: none runs into another, and the ones at
/// the step it's on come first (ruler-joins.ts). `boxes`: left, width, first.
pub fn thin(boxes: &[(f32, f32, bool)]) -> Vec<bool> {
    let mut by_x: Vec<usize> = (0..boxes.len()).collect();
    by_x.sort_by(|a, b| boxes[*a].0.total_cmp(&boxes[*b].0));
    let mut kept: Vec<(f32, f32)> = vec![];
    let mut out = vec![false; boxes.len()];
    for i in by_x.iter().filter(|i| boxes[**i].2).chain(by_x.iter().filter(|i| !boxes[**i].2)) {
        let (l, w, first) = boxes[*i];
        if !first && kept.iter().any(|k| l < k.1 + 4. && l + w + 4. > k.0) { continue }
        kept.push((l, l + w));
        out[*i] = true;
    }
    out
}

pub fn view(o: Opts, r: &Ruler, held: &Entity<Held>, window: &mut Window, cx: &mut App) -> AnyElement {
    let (width, sizer) = measured(SharedString::from(format!("{}-width", o.id)), 480., window, cx);
    let grab: Rc<Cell<Option<Grab>>> = window.use_keyed_state(SharedString::from(format!("{}-grab", o.id)), cx, |_, _| Rc::new(Cell::new(None))).read(cx).clone();
    let bounds: Rc<Cell<gpui::Bounds<gpui::Pixels>>> = Rc::default();
    let name = |s: u8| if s == 0 { "Faint" } else { STEP_NAMES[s as usize] };
    let price = |v: f64| o.rates.text(v, Some(&o.name));
    let t: Rc<Tiled> = Rc::new({
        let own = [r.nominal[0].min(r.nominal[1]), r.nominal[1], r.nominal[2], r.nominal[3], r.nominal[4]];
        let least = |s: u8, ghost: bool| f64::from(if !ghost && (1..=4).contains(&s) { 40. } else { 4. } / width.max(1.) * 100.);
        scale::tiles(&r.shown, &own, 0.1f64.min(r.shown[0] / 2.).min(own[0] / 2.), right_end(r.shown[4], 150.), least)
    });
    let is_off = |s: u8| r.off.contains(&s);
    let small = price(r.shown[0]);

    // The prices under the joins, thinned out.
    let texts: Vec<(String, Option<String>)> = t.joins.iter().map(|j| {
        let from = o.from[j.step as usize - 1].filter(|n| o.stackable && !is_off(j.step) && *n > 1.);
        (price(j.value), from.map(|n| format!("{}+", woke_loot::js::num(n))))
    }).collect();
    let near = |a: f64, b: f64| (a - b).abs() < 0.01;
    let boxes: Vec<(f32, f32, bool)> = t.joins.iter().zip(&texts).map(|(j, (text, sub))| {
        let w = text_width(text, NUM, 11., window) + sub.as_ref().map_or(0., |s| 3. + text_width(s, NUM, 11., window));
        let x = (j.x / 100.) as f32 * width;
        let left = if j.x < 6. { x - 2. } else if j.x > 94. { x - w + 2. } else { x - w / 2. };
        (left, w, j.step == o.shown || t.tiles.iter().any(|k| !k.ghost && k.step == o.shown && k.step > 0 && (near(k.a, j.x) || near(k.b, j.x))))
    }).collect();
    let kept = thin(&boxes);
    // A price left out is said by the stretch beside it.
    let dropped = |a: f64, b: f64, s: u8| {
        let at = |x: f64| t.joins.iter().enumerate().find(|(i, j)| !kept[*i] && near(j.x, x)).map(|(i, _)| texts[i].0.clone());
        match (at(a), at(b)) { (None, None) => None, (Some(f), Some(to)) => Some(format!("{}: {f} to {to}", name(s))), (Some(f), _) => Some(format!("{} from {f}", name(s))), (_, Some(to)) => Some(format!("{} up to {to}", name(s))) }
    };

    let wide = |short: bool| -> Vec<(f32, f32)> {
        t.tiles.iter().map(|k| { let n = if short { &name(k.step)[..1] } else { name(k.step) }; (((k.a + k.b) / 200.) as f32 * width, text_width(n, LABEL, 11., window) + n.len() as f32 * 0.3 + 16.) }).collect()
    };
    let (long, short) = (spread(&wide(false), width, 3.), wide(true));
    let fits = long.is_some();
    let lefts = long.unwrap_or_else(|| spread(&short, width, 3.).unwrap_or_else(|| short.iter().map(|w| w.0 - w.1 / 2.).collect()));
    let tags = t.tiles.iter().zip(lefts).enumerate().map(|(i, (k, left))| {
        let (s, look) = (k.step, &o.looks[k.step as usize]);
        let off = k.ghost || if s == 0 { !o.faint } else { is_off(s) };
        let title = if s == 0 { if o.faint { format!("Faint: under Small ({small}), see-through") } else { format!("Under Small ({small}): hidden") } }
            else if k.ghost { if s == 1 || r.nominal[s as usize - 1] < r.shown[0] - 1e-9 { format!("{}: off at this Strictness", name(s)) } else { format!("{}: starts at the same price as the next step", name(s)) } }
            else { format!("{} from {}{}", name(s), price(r.shown[s as usize - 1]), if off { ", turned off" } else { "" }) };
        div().placed(("tag", i)).absolute().top(px(2.)).left(px(left)).px(px(6.)).py(px(1.)).border_1().whitespace_nowrap().line_height(relative(1.2))
            .when(s > 0, |d| d.text_color(look.text.as_ref().map_or(NORMAL, css)).bg(look.background.as_ref().map_or(c(0), css)).border_color(look.border.as_ref().and_then(|b| b.as_ref()).map_or(NONE, css)))
            .when(s == 0, |d| d.text_color(DIM).border_color(NONE)).when(off, |d| d.opacity(0.55).line_through()).when(!k.ghost && s > 0 && s == o.shown, |d| d.shadow(vec![shadow(0., 0., 0., 1., FG, false)]))
            .child(SharedString::from(if fits { name(s).to_string() } else { name(s)[..1].to_string() })).tooltip(tip(title))
    }).collect::<Vec<_>>();
    let lane = t.tiles.iter().enumerate().map(|(i, k)| {
        let look = &o.looks[k.step as usize];
        let d = div().placed(("lane", i)).absolute().top_0().bottom_0().left(relative((k.a / 100.) as f32)).w(relative(((k.b - k.a) / 100.) as f32)).when(k.a > 0., |d| d.border_l_1().border_color(ca(0, 0.7)))
            .when_some(dropped(k.a, k.b, k.step), |d, t| d.tooltip(tip(t)));
        let hatch = |ink: gpui::Rgba| div().absolute().size_full().bg(pattern_slash(ink, 3., 4.));
        let ground = look.background.as_ref().map_or(c(0x2a251e), css);
        if k.step == 0 { d.bg(c(0x15120e)).child(hatch(ca(0xffffff, 0.07))) }
        else if k.ghost || is_off(k.step) {
            let ink = if k.step == 1 { look.border.as_ref().and_then(|b| b.as_ref()).map_or(ca(0, 0.55), css) } else { ca(0, 0.55) };
            d.bg(ground).opacity(0.8).child(hatch(ink))
        } else { d.bg(ground) }
    }).collect::<Vec<_>>();

    let at: Vec<f64> = o.piles.iter().map(|p| t.x((o.worth)(o.pct, p.n))).collect();
    let can_drag = o.drag.is_some();
    let needles = o.piles.iter().zip(&at).map(|(p, x)| {
        let d = div().absolute().left(relative((*x / 100.) as f32));
        if !p.bright { return d.top(px(2.)).bottom(px(2.)).w(px(1.)).bg(ca(0xffffff, 0.5)) }
        let (size, top) = if can_drag { (14., -8.) } else { (8., -4.) };
        d.top(px(-5.)).bottom(px(-5.)).ml(px(-1.)).w(px(2.)).bg(GOLD_HI).shadow(vec![shadow(0., 0., 0., 1., ca(0, 0.6), false)])
            .child(div().absolute().top(px(top)).left(px(1. - size / 2.)).size(px(size)).rounded_full().border_1().border_color(c(0)).bg(vertical(c(0xffe6a8), c(0xb07a2a))))
    }).collect::<Vec<_>>();
    let ghost = o.ghost.map(|v| div().absolute().top_0().bottom_0().left(relative((t.x(v) / 100.) as f32)).w(px(2.)).border_l_2().border_dashed().border_color(ca(0xffffff, 0.5)));

    let track = div().placed("track").relative().h(px(18.)).child({ let b = bounds.clone(); canvas(move |at, _, _| b.set(at), |_, _, _, _| ()).absolute().top_0().left_0().size_full() })
        .child(div().absolute().left_0().right_0().top(px(6.)).h(px(6.)).rounded(px(3.)).overflow_hidden().shadow(vec![shadow(0., 0., 0., 1., c(0), false)]).children(lane)).children(ghost).children(needles)
        .when_some(o.drag.clone(), |d, set| {
            let piles: Vec<(f64, f64)> = o.piles.iter().map(|p| p.n).zip(at.iter().copied()).collect();
            let (t, worth, pct, held, bounds, start) = (t.clone(), o.worth.clone(), o.pct, held.clone(), bounds.clone(), grab.clone());
            let solve = { let (t, worth) = (t.clone(), o.worth.clone()); move |_: usize, k: f64| grab.get().map_or(pct, |g| if g.at > 0. { pct_for(&*worth, g.worth * t.v(k * 100.) / g.at, g.n) } else { pct }) };
            let again = held.clone();
            d.cursor_ew_resize().on_mouse_down(MouseButton::Left, move |e: &MouseDownEvent, _, cx| {
                // The needle nearest the press follows the mouse, from where it is.
                let k = part(bounds.get(), e.position.x) * 100.;
                let Some((n, _)) = piles.iter().copied().min_by(|a, b| (a.1 - k).abs().total_cmp(&(b.1 - k).abs())) else { return };
                start.set(Some(Grab { n, worth: worth(pct, n), at: t.v(k) }));
                held.update(cx, |s, cx| { *s = Held(Some((0, pct))); cx.notify() });
                cx.stop_propagation();
            }).child(follow(again, Rc::new(solve), on(move |(_, v), w, cx| set(v, w, cx))))
        });

    let joins = t.joins.iter().zip(texts).zip(boxes).zip(kept).enumerate().filter(|(_, x)| x.1).map(|(i, (((j, (text, sub)), (left, ..)), _))| {
        let (off, from) = (is_off(j.step), o.from[j.step as usize - 1]);
        let more = if off { ", turned off".into() } else if !o.stackable { String::new() } else { match from { None => ": no stack reaches it".into(), Some(n) if n > 1. => format!(": a stack of {} or more", woke_loot::js::num(n)), _ => ": any stack".into() } };
        div().placed(("join", i)).absolute().top_0().left(px(left)).flex().gap(px(3.)).whitespace_nowrap().text_color(if j.step == o.shown { FG } else if off { FAINT } else { GOLD_HI })
            .child(div().when(off, |d| d.line_through()).child(text.clone())).children(sub.map(|s| div().text_color(FAINT).child(s))).tooltip(tip(format!("{} from {text}{more}", name(j.step))))
    }).collect::<Vec<_>>();

    // Each needle's tag by its own needle: the item and the count, then the price.
    let mut told: Vec<(f32, f32, usize)> = o.piles.iter().zip(&at).enumerate().map(|(i, (p, x))| {
        let v = (o.worth)(o.pct, p.n);
        let w = text_width(&number(&o.rates, v, &o.name), NUM, 11., window) + 41. + if o.stackable { 3. + text_width(&woke_loot::js::num(p.n), NUM, 11., window) } else { 0. } + if o.avg { 24. } else { 0. };
        ((*x / 100.) as f32 * width, w, i)
    }).collect();
    told.sort_by(|a, b| a.0.total_cmp(&b.0));
    let sized: Vec<(f32, f32)> = told.iter().map(|x| (x.0, x.1)).collect();
    let lefts = spread(&sized, width, 6.).unwrap_or_else(|| sized.iter().map(|x| (x.0 - x.1 / 2.).max(0.)).collect());
    let under = told.iter().zip(lefts).map(|((_, _, i), left)| {
        let p = &o.piles[*i];
        let v = (o.worth)(o.pct, p.n);
        let coin = match o.rates.label(v, Some(&o.name)) { Label::C => "Chaos Orb", Label::Ex => "Exalted Orb", Label::Div => "Divine Orb" };
        div().absolute().top_0().left(px(left)).flex().items_center().gap(px(3.)).whitespace_nowrap().text_color(if p.bright { FG } else { DIM })
            .child((o.picture)(&o.name, cx)).when(o.stackable, |d| d.child(woke_loot::js::num(p.n).to_string())).child((o.picture)(coin, cx)).child(number(&o.rates, v, &o.name)).when(o.avg, |d| d.child("avg"))
    }).collect::<Vec<_>>();

    div().placed(o.id.clone()).relative().flex().flex_col().flex_1().min_w(px(200.)).label(XS).child(sizer).child(div().relative().h(px(22.)).children(tags)).child(track)
        .child(div().relative().h(px(16.)).num(XS).children(joins)).when(!o.piles.is_empty(), |d| d.child(div().relative().h(px(16.)).num(XS).children(under))).into_any_element()
}
/// A price without its unit: the coin says it.
fn number(rates: &Rates, v: f64, name: &str) -> String {
    let t = rates.text(v, Some(name));
    ["div", "ex", "c"].iter().find_map(|u| t.strip_suffix(u)).map_or(t.clone(), |s| s.trim_end().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use woke_loot::steps::pile_worth;
    #[test]
    fn a_bias_found_from_a_worth() {
        // Ten of a 2c item, under Decent as a full stack or not.
        for (chaos, full) in [(2., 10.), (0.05, 20.)] {
            let worth = move |pct: f64, n: f64| pile_worth(chaos * pct / 100., full, n, 3.);
            for pct in [20., 65., 100., 180., 300.] { assert_eq!(pct_for(&worth, worth(pct, 5.), 5.), pct) }
            assert_eq!((pct_for(&worth, 0., 5.), pct_for(&worth, 1e9, 5.)), (20., 300.));
        }
    }
    #[test]
    fn prices_keep_apart() {
        assert_eq!(thin(&[(0., 20., false), (10., 20., true), (60., 20., false), (70., 20., false)]), [false, true, true, false]);
    }
}
