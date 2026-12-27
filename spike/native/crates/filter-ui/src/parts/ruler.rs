//! The step ruler (StepRuler.vue on LootRuler.vue): a stretch and a name for
//! each step, gold handles on the prices between them, and what each does.
use woke_ui::places::Placed as _;
use super::bits::{NONE, Spot, css, measured, text_width};
use super::drag::{Held, follow, held};
use super::label::SIZE;
use super::number::lined;
use super::popup::Popups;
use super::step_pop::step_pop;
use super::reach::{ByKey, hold};
use super::on;
use crate::edit::{Do, Ruler, Scope};
use crate::model::Filter;
use crate::price::{self, Label, Rates};
use crate::scale::{self, Tiled, right_end, spread};
use gpui::{AnyElement, App, Entity, MouseButton, MouseDownEvent, SharedString, Window, div, pattern_slash, prelude::*, px, relative};
use std::rc::Rc;
use woke_loot::LEVEL_NAMES;
use woke_loot::cats::{Cat, Kind};
use woke_loot::currency::STEP_NAMES;
use woke_loot::look::{cat_colour, faint, full};
use woke_loot::style::{Colour, Patch};
use crate::look::*;
use woke_ui::widgets::tip;

/// What a ruler is told besides whose it is; the rest it reads from the filter.
#[derive(Clone)]
pub struct RulerOpts {
    pub scope: Scope,
    /// The section whose colours the steps wear.
    pub cat: Cat,
    /// "Currency": in front of every hint, or none.
    pub name: Option<SharedString>,
    /// An item on each step, for the names' hints and the popover's sample.
    pub samples: [Option<SharedString>; 6],
    /// What the prices are without a change here: "Built-in", "All loot's".
    pub built_in: SharedString,
    /// Other sections to show the popover's step in.
    pub others: Vec<Cat>,
}
/// The first section of a page, whose colours stand for all of it.
pub fn first_cat(kind: Kind, poe2: bool) -> Cat {
    Cat::ALL.iter().copied().find(|c| c.kind() == kind && c.as_str().ends_with('2') == poe2).unwrap_or(if poe2 { Cat::Orbs2 } else { Cat::Orbs })
}

/// How a step looks; Faint as solid as the others, so its name reads.
pub fn step_look(f: &Filter, cat: Cat, step: u8) -> Patch {
    let c = f.currency();
    if step > 0 { return full(step, cat, c, None, None, false) }
    let small = full(1, cat, c, None, None, false).font_size;
    let p = faint(cat_colour(cat, c).rgb);
    let ink = p.text.map(|t| t.rgb());
    Patch { font_size: small, text: ink.map(|i| Colour::new(i, 255.)), border: ink.map(|i| Some(Colour::new(i, 140.))), background: Some(Colour::new(cat_colour(cat, c).rgb, 40.)), ..p }
}

#[derive(Clone, Copy)]
struct Unit { rates: Rates, gold: bool }
impl Unit {
    fn round(&self, v: f64) -> f64 { if self.gold { v.round().max(1.) } else { price::round(v) } }
    fn text(&self, v: f64) -> String {
        if self.gold { if v >= 1000. { format!("{}k", woke_loot::js::num(woke_loot::js::precision(v / 1000., 2))) } else { woke_loot::js::num(self.round(v)).to_string() } } else { self.rates.ruler_text(v) }
    }
    /// The number to type over, and a typed one back to chaos.
    fn typed(&self, v: f64) -> (f64, Label) { if self.gold { (self.round(v), Label::C) } else { self.rates.ruler(v) } }
}

/// Needs 480px of width to be read. Changes go straight to the filter.
pub fn ruler(id: impl Into<SharedString>, filter: &Entity<Filter>, popups: &Entity<Popups>, o: RulerOpts, window: &mut Window, cx: &mut App) -> AnyElement {
    let id = id.into();
    let act = { let (f, scope) = (filter.clone(), o.scope); on(move |d: Do, _, cx: &mut App| f.update(cx, |f, cx| f.ruler_do(scope, d, cx))) };
    let (width, sizer) = measured(SharedString::from(format!("{id}-width")), 544., window, cx);
    let state = held(SharedString::from(format!("{id}-drag")), window, cx);
    let f = filter.read(cx);
    let Some(eff) = f.eff() else { return div().h(px(60.)).into_any_element() };
    let r = Ruler::new(&eff, o.scope);
    let unit = Unit { rates: f.rates(), gold: r.is_gold() };
    let (faint_on, level) = (f.currency().faint.on, LEVEL_NAMES[eff.level]);
    let looks: [Patch; 6] = std::array::from_fn(|s| step_look(f, o.cat, s as u8));
    let head = o.name.as_ref().map(|n| format!("{n}: ")).unwrap_or_default();

    let t = Rc::new(tiles(&r, width, unit, window));
    let is_off = |s: u8| if s == 0 { !faint_on } else { r.off.contains(&s) };
    let name = |s: u8| if s == 0 { "Faint" } else { STEP_NAMES[s as usize] };
    let under = |s: u8| if r.is_gold() { s == 1 && r.gold_squeezed } else { r.nominal[s as usize - 1] < r.shown[0] - 1e-9 };
    let ghost_title = |s: u8| if under(s) { format!("{}: off at {level}", name(s)) } else { format!("{}: starts at the same price as the next step", name(s)) };

    // The names, each over the middle of its stretch.
    let eye = |s: u8, ghost: bool| ghost || (1..=4).contains(&s);
    let wide = |short: bool| -> Vec<(f32, f32)> {
        t.tiles.iter().map(|t| {
            let n = if short { &name(t.step)[..1] } else { name(t.step) };
            (((t.a + t.b) / 200.) as f32 * width, text_width(n, LABEL, 11., window) + n.len() as f32 * 0.3 + if eye(t.step, t.ghost) { 15. } else { 0. } + 16.)
        }).collect()
    };
    let (long, short) = (spread(&wide(false), width, 3.), wide(true));
    let fits = long.is_some();
    let lefts = long.unwrap_or_else(|| spread(&short, width, 3.).unwrap_or_else(|| short.iter().map(|w| w.0 - w.1 / 2.).collect()));
    let tags = t.tiles.iter().zip(lefts).enumerate().map(|(i, (tile, left))| {
        let (s, ghost) = (tile.step, tile.ghost);
        let off = ghost || (s > 0 && is_off(s));
        let look = &looks[s as usize];
        let spot = Spot::default();
        let title = if ghost { ghost_title(s) } else if s == 0 { format!("Faint: piles under the line, small and see-through{}", if faint_on { "" } else { " (off)" }) } else {
            format!("{}{}{}", name(s), o.samples[s as usize].as_ref().map(|x| format!(", e.g. {x}")).unwrap_or_default(), if off { " (off)" } else { "" })
        };
        let key = SharedString::from(format!("{id}-step-{s}"));
        let open = popups.read(cx).is_open(&key);
        let words = div().placed("name").child(SharedString::from(if fits { name(s).to_string() } else { name(s)[..1].to_string() })).tooltip(tip(title)).when(off || (s == 0 && !faint_on), |d| d.line_through())
            .when(!ghost, |d| {
                let (popups, filter, spot, o) = (popups.clone(), filter.clone(), spot.clone(), o.clone());
                d.cursor_pointer().hover(|s| s.underline()).on_click(move |_, _, cx| {
                    let (filter, inner, o) = (filter.clone(), popups.clone(), o.clone());
                    popups.update(cx, |p, cx| p.toggle(key.clone(), spot.under(), cx, move |w, cx| step_pop(&filter, &inner, &o, s, w, cx)));
                })
            });
        let eye = eye(s, ghost).then(|| {
            let what = if ghost {
                if r.off.contains(&s) { Some(Do::Toggle(s)) } else if r.is_gold() && under(s) { Some(Do::GoldSmall(true)) } else if !r.is_gold() && under(s) { Some(Do::Start(0, r.nominal[s as usize - 1])) } else { None }
            } else { Some(eye_does(&r, s)) };
            let title = if ghost { format!("{} · click to turn on", ghost_title(s)) } else if off { format!("{}: off · click to turn on", name(s)) } else { format!("{}: on · click to turn off", name(s)) };
            let act = act.clone();
            div().placed("eye").flex().flex_none().items_center().justify_center().size(px(12.)).cursor_pointer().hover(|s| s.text_color(GOLD_HI)).tooltip(tip(format!("{head}{title}")))
                .child(icon(if off { '\u{f070}' } else { '\u{f06e}' }, px(9.))).when_some(what, |d, what| d.on_click(move |_, w, cx| { cx.stop_propagation(); act(what.clone(), w, cx) }))
        });
        div().placed(("tag", i)).absolute().top(px(2.)).left(px(left)).flex().items_center().gap(px(3.)).px(px(6.)).py(px(1.)).border_1().whitespace_nowrap().line_height(relative(1.2))
            .text_color(look.text.as_ref().map_or(NORMAL, css)).bg(look.background.as_ref().map_or(c(0), css)).border_color(look.border.as_ref().and_then(|b| b.as_ref()).map_or(NONE, css))
            .when(off, |d| d.opacity(0.55)).when(open, |d| d.shadow(vec![shadow(0., 0., 0., 1., FG, false)]))
            .child(spot.mark()).children(eye).child(words)
    }).collect::<Vec<_>>();

    // The track, its handles and the prices under them.
    let lane = t.tiles.iter().map(|tile| {
        let look = &looks[tile.step as usize];
        let d = div().absolute().top_0().bottom_0().left(relative((tile.a / 100.) as f32)).w(relative(((tile.b - tile.a) / 100.) as f32)).when(tile.a > 0., |d| d.border_l_1().border_color(ca(0, 0.7)));
        let hatch = |ink: gpui::Rgba| div().absolute().size_full().bg(pattern_slash(ink, 3., 4.));
        let ground = look.background.as_ref().map_or(c(0x2a251e), css);
        if tile.step == 0 { d.bg(c(0x15120e)).child(hatch(ca(0xffffff, 0.07))) }
        else if tile.ghost || r.off.contains(&tile.step) {
            let ink = if tile.step == 1 { look.border.as_ref().and_then(|b| b.as_ref()).map_or(ca(0, 0.55), css) } else { ca(0, 0.55) };
            d.bg(ground).opacity(0.8).child(hatch(ink))
        } else { d.bg(ground) }
    });
    let held_now = *state.read(cx);
    let at = |i: usize, x: f64| held_now.value(i).map_or(x, |v| t.x(v));
    let step_at = |i: usize| t.joins.iter().find(|j| j.handle == i).map_or(i as u8 + 1, |j| j.step);
    let handles = t.joins.iter().filter(|j| j.handle == 0 || !is_off(j.step)).map(|j| {
        let (state, i, v) = (state.clone(), j.handle, j.value);
        let lit = held_now.value(i).is_some();
        let (from, to) = if lit { (c(0xffe0a0), c(0xc08a3a)) } else { (c(0xe8c27a), c(0x9a6a2a)) };
        let keys = hold(SharedString::from(format!("{id}-keys-{i}")), window, cx);
        let step = { let (act, all) = (act.clone(), r.shown); on(move |d: f64, w: &mut Window, cx: &mut App| { let n = nudge(&all, i, v, d, unit); if n != v { act(Do::Start(i, n), w, cx) } }) };
        div().placed(("handle", i)).absolute().top(px(2.)).left(relative((at(i, j.x) / 100.) as f32)).ml(px(-5.)).w(px(10.)).h(px(14.)).bg(vertical(from, to)).border_1().border_color(c(0)).rounded(px(2.)).cursor_ew_resize().grip(&keys, step)
            .hover(|s| s.bg(vertical(c(0xffe0a0), c(0xc08a3a))).border_color(ACCENT))
            .tooltip(tip(format!("{head}{} from {}", name(step_at(i)), unit.text(held_now.value(i).unwrap_or(v)))))
            .on_mouse_down(MouseButton::Left, move |_: &MouseDownEvent, w, cx| { w.focus(&keys, cx); state.update(cx, |s, cx| { *s = Held(Some((i, v))); cx.notify() }); cx.stop_propagation() })
    }).collect::<Vec<_>>();
    let prices = t.joins.iter().map(|j| (j.handle, j.value, at(j.handle, j.x), is_off(j.step))).collect::<Vec<_>>();
    let drag = {
        let (t, shown) = (t.clone(), r.shown);
        follow(state.clone(), Rc::new(move |i, k| clamp_at(&shown, i, unit.round(t.v(k * 100.)), unit.gold)), { let act = act.clone(); on(move |(i, v), w, cx| if v != shown[i] { act(Do::Start(i, v), w, cx) }) })
    };
    let joins = prices.into_iter().map(|(i, v, x, off)| {
        let v = held_now.value(i).unwrap_or(v);
        let (n, label) = unit.typed(v);
        let act = act.clone();
        let w = text_width(&unit.text(v), NUM, 11., window);
        let left = ((x / 100.) as f32 * width - w / 2.).clamp(-2., (width - w + 2.).max(0.));
        div().absolute().top_0().left(px(left)).whitespace_nowrap().text_color(if off { DIM } else { GOLD_HI })
            .child(lined(format!("{id}-price-{i}"), unit.text(v), n, on(move |n: f64, w, cx| act(Do::Start(i, if unit.gold { n } else { unit.rates.from(n, label) }), w, cx)), window, cx))
    }).collect::<Vec<_>>();
    div().placed(id).flex().flex_col().flex_1().min_w(px(200.)).px(px(10.)).pb(px(2.)).child(
        div().relative().flex().flex_col().label(XS).child(sizer)
            .child(div().relative().h(px(22.)).children(tags))
            .child(div().relative().h(px(18.)).child(div().absolute().left_0().right_0().top(px(6.)).h(px(6.)).rounded(px(3.)).overflow_hidden().shadow(vec![shadow(0., 0., 0., 1., c(0), false)]).children(lane)).child(drag).children(handles))
            .child(div().relative().h(px(16.)).num(XS).children(joins))).into_any_element()
}

/// The eye on the ruler and the popover's switch are one: what a click does.
pub fn eye_does(r: &Ruler, s: u8) -> Do {
    if r.is_gold() && s == 1 && r.gold_small && r.gold_squeezed { Do::GoldSmall(false) } else if r.by_you[s as usize] { Do::Strictness } else { Do::Toggle(s) }
}
fn tiles(r: &Ruler, width: f32, unit: Unit, window: &Window) -> Tiled {
    let gold = r.is_gold();
    let lo = if gold { 1f64.min(r.shown[0] / 2.) } else { 0.1f64.min(r.shown[0] / 2.).min(r.nominal[0] / 2.) };
    let hi = right_end(r.shown[4], if gold { 1e5 } else { 150. });
    let least = |s: u8, ghost: bool| {
        let need = if !ghost && (1..=4).contains(&s) { text_width(&unit.text(r.shown[s as usize - 1]), NUM, 11., window) + 12. } else { 4. };
        f64::from(need / width.max(1.) * 100.)
    };
    scale::tiles(&r.shown, if gold { &r.shown } else { &r.nominal }, lo, hi, least)
}
/// One arrow key: a tenth more or less, and at least the smallest price.
fn nudge(shown: &[f64; 5], i: usize, v: f64, d: f64, unit: Unit) -> f64 {
    let least = if unit.gold { 1. } else { 0.01 };
    clamp_at(shown, i, unit.round(if d > 0. { (v * 1.1).max(v + least) } else { (v / 1.1).min(v - least) }), unit.gold)
}
/// Between the nearest different prices beside it.
fn clamp_at(shown: &[f64; 5], i: usize, v: f64, gold: bool) -> f64 {
    let at = shown[i];
    let lo = shown[..i].iter().rev().find(|x| **x < at - 1e-9).copied().unwrap_or(if gold { 1. } else { 0.01 });
    let hi = shown[i + 1..].iter().find(|x| **x > at + 1e-9).copied().unwrap_or(if gold { 1e7 } else { 1e6 });
    v.clamp(lo, hi)
}
/// A step's label size, for the popover.
pub fn size_of(p: &Patch) -> f64 { p.font_size.unwrap_or(SIZE) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_handle_stays_between_its_neighbours() {
        let s = [1., 1., 3., 10., 60.];
        assert_eq!(clamp_at(&s, 2, 50., false), 10.);
        assert_eq!(clamp_at(&s, 1, 0.001, false), 0.01);
        assert_eq!(clamp_at(&s, 4, 1e9, true), 1e7);
    }
    #[test]
    fn an_arrow_moves_a_handle_a_tenth() {
        let (chaos, gold) = (Unit { rates: Rates::default(), gold: false }, Unit { rates: Rates::default(), gold: true });
        let s = [0.02, 1., 3., 10., 60.];
        assert_eq!(nudge(&s, 3, 10., 1., chaos), 11.);
        assert!(nudge(&s, 0, 0.02, 1., chaos) > 0.02 && nudge(&s, 0, 0.02, -1., chaos) < 0.02);
        assert_eq!(nudge(&[1., 5., 9., 10., 60.], 2, 9., 1., gold), 10.);
        assert_eq!(nudge(&[1., 5., 9., 10., 60.], 0, 1., -1., gold), 1.);
    }
}
