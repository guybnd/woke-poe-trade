//! What a click opens over the tooltip look: a number's slider, rolls and tiers, and the rarity to search.
use super::Panel;
use super::numbers::End2;
use super::tooltip::{Grab, LineId, Pop};
use super::tooltip_line::marks;
use gpui::{AnyElement, Bounds, Context, MouseButton, MouseDownEvent, Pixels, Window, anchored, canvas, deferred, div, point, prelude::*, px, relative};
use std::cell::Cell;
use std::rc::Rc;
use woke_price::actions::rarity::{self, Step};
use woke_price::actions::rolls::{self, RollPreset};
use woke_price::look::reach::Reach;
use woke_price::look::slider::End;
use woke_ui::beside::Beside as _;
use super::tooltip::Marked as _;
use woke_ui::text_input::show_number;
use woke_ui::theme::*;
use woke_ui::widgets::tip;

const WIDE: f32 = 330.;
const TILE_GAP: f32 = 4.;

/// Which tiers stand in which row: as few rows as their words fit in, and none more than one tile longer than another.
fn tile_rows(tiers: usize, longest: usize) -> Vec<std::ops::Range<usize>> {
    let wide = (longest as f32 * 6.5 + 10.).max(34.);
    let most = (((WIDE - 22. + TILE_GAP) / (wide + TILE_GAP)) as usize).max(1);
    let rows = tiers.div_ceil(most);
    (0..rows).map(|i| i * tiers / rows..(i + 1) * tiers / rows).collect()
}

pub(crate) fn button(id: impl Into<gpui::ElementId>, on: bool) -> gpui::Stateful<gpui::Div> {
    div().marked(id).flex_none().px(px(10.)).py(px(3.)).label(MD).line_height(px(16.)).rounded(px(2.)).border_1().cursor_pointer()
        .map(|d| if on { d.bg(c(0x553c18)).border_color(FRAME_LIT).text_color(GOLD_HI) } else { d.bg(c(0x201b15)).border_color(FRAME).text_color(GOLD).hover(|s| s.border_color(FRAME_LIT).text_color(GOLD_HI)) })
}

impl Panel {
    pub(crate) fn pop_layer(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let pop = self.tooltip.pop?;
        let spot = self.tooltip.spots.borrow().get(&pop).copied()?;
        let item = self.tooltip.item_at.get();
        let (body, wide) = match pop {
            Pop::Number(id) => (self.number_pop(id, window, cx)?, WIDE),
            Pop::Rarity => (self.rarity_pop(cx), 110.),
            Pop::Ticks => (self.ticks_pop(cx), 290.),
            Pop::Farms => (self.farms_pop(cx), 190.),
            Pop::Tablets => (self.tablets_pop(cx), 170.),
            Pop::Bases => (self.bases_pop(cx), 310.),
            Pop::Kind(g) => (self.group_kinds(g, cx), 250.),
            Pop::Socket(ring) => (self.socket_pop(ring, cx), 340.),
            Pop::Stop(what, _) => (self.stop_pop(what, cx), 118.),
            // It stands in the page, under the bar.
            Pop::Add => return None,
        };
        let x = match pop { Pop::Number(_) => item.right() - px(wide + 6.), Pop::Farms => spot.right() - px(wide), Pop::Stop(..) | Pop::Socket(_) => spot.left().min(item.right() - px(wide + 6.)), _ => spot.left() };
        let at = self.tooltip.pop_at.clone();
        Some(deferred(anchored().position(point(x, spot.bottom() + px(4.))).snap_to_window_with_margin(px(4.)).child(self.frame.reaches(self.tooltip.motion.came(gpui::SharedString::from(format!("{pop:?} comes")), woke_ui::parts::moves::opens,
            div().marked("tip-pop").relative().occlude().w(px(wide)).bg(c(0x0a0807)).border_1().border_color(FRAME_HI).shadow(vec![shadow(0., 8., 24., 0., c(0), false)]).num(px(12.5)).text_color(FG)
                .child(canvas(move |b, _, _| at.set(b), |_, _, _, _| ()).absolute().size_full())
                .child(body).shuts_beside(cx, |this, _| !this.has_menu() && this.tooltip.pop.take().is_some()))))).with_priority(9).into_any_element())
    }

    fn number_pop(&mut self, id: LineId, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let reach = self.reach_of(id);
        let (min, max) = (self.number(id.number(End2::Min)), self.number(id.number(End2::Max)));
        let just = matches!(id, LineId::Head(n) if self.is_just(n));
        let max = if just { min } else { max };
        let row = match id { LineId::Row(r) => self.row(r).cloned(), _ => None };
        let value = row.as_ref().and_then(|f| f.roll.as_ref()).map(|r| r.value);
        let picks = row.as_ref().filter(|f| rolls::can_pick(f)).map(|f| { let id = f.id; (id, rolls::picked(f)) });
        // The box of the end that asks for nothing, which with Alt isn't on the line.
        let other = (self.alt_held(window) && min.is_some() != max.is_some()).then(|| if min.is_none() { End2::Min } else { End2::Max }).map(|end| {
            let b = self.box_of(id.number(end), if end == End2::Min { "min" } else { "max" }, GOLD_HI, window, cx);
            div().marked("tip-other").w(px(58.)).h(px(22.)).px(px(5.)).flex().items_center().semibold().bg(WELL).border_1().border_color(FRAME).rounded(px(2.)).child(b.w_full())
        });
        let has_row = picks.is_some() || other.is_some();
        let rolls = picks.map(|(row, now)| [(RollPreset::Any, "Any"), (RollPreset::Near, "Mine"), (RollPreset::Top, "Top")].into_iter().map(|(p, word)| button(word, now == Some(p)).child(word)
            .on_click(cx.listener(move |this, _, _, cx| this.roll_one(row, p, cx))).into_any_element()).collect::<Vec<_>>()).unwrap_or_default();
        let lit = reach.as_ref().and_then(|r| r.tier_of([min, max]));
        // The slider's way round: the lowest numbers on the left. Each row is as wide as the slider.
        let tiers = reach.as_ref().filter(|r| r.tiers.len() > 1).map(|r| {
            let mut tiers: Vec<_> = r.tiers.iter().map(|t| (*t, if t.max > t.min { format!("{}\u{2013}{}", show_number(t.min), show_number(t.max)) } else { show_number(t.min) })).collect();
            tiers.sort_by(|(a, _), (b, _)| a.min.total_cmp(&b.min).then(a.max.total_cmp(&b.max)));
            let longest = tiers.iter().map(|t| t.1.chars().count()).max().unwrap_or(0);
            div().flex().flex_col().gap(px(TILE_GAP)).children(tile_rows(tiers.len(), longest).into_iter().map(|row| div().flex().gap(px(TILE_GAP)).children(tiers[row].iter().map(|(t, words)| {
                let (from, to) = (t.min, t.max);
                button(("tip-tier-pick", t.tier), lit == Some(t.tier)).flex_1().min_w_0().px(px(0.)).num(SM).line_height(px(13.)).whitespace_nowrap().flex().flex_col().items_center().child(format!("T{}", t.tier))
                    .child(div().num(px(10.5)).text_color(DIM).child(words.clone()))
                    .on_click(cx.listener(move |this, _, _, cx| this.ask_tier(id, from, to, cx)))
            }))))
        });
        let slider = reach.filter(|r| r.hi > r.lo).map(|r| self.pop_slider(id, r, [min, max], value, cx));
        if slider.is_none() && !has_row { return None }
        Some(div().p(px(10.)).flex().flex_col().gap(px(8.)).children(slider)
            .when(has_row, |d| d.child(div().flex().items_center().gap(px(8.)).children(rolls).child(div().flex_1()).children(other)))
            .children(tiers).into_any_element())
    }

    /// One slider with two handles: a press takes the nearer one.
    fn pop_slider(&mut self, id: LineId, r: Reach, nums: [Option<f64>; 2], value: Option<f64>, cx: &mut Context<Self>) -> AnyElement {
        let track: Rc<Cell<Bounds<Pixels>>> = Rc::default();
        let (lo, hi) = (nums[0].map_or(0., |v| r.at(v)), nums[1].map_or(1., |v| r.at(v)));
        let nearer = move |x: Pixels, t: Bounds<Pixels>| {
            let k = f64::from(f32::from(x - t.left()) / f32::from(t.size.width).max(1.));
            if lo == hi { if k > lo { End::Max } else { End::Min } } else if (k - hi).abs() < (k - lo).abs() { End::Max } else { End::Min }
        };
        let press = { let track = track.clone(); move |this: &mut Panel, e: &MouseDownEvent, _: &mut Window, cx: &mut Context<Panel>| {
            let t = track.get();
            this.grab_line(id, Grab::Slider, nearer(e.position.x, t), e, Some(t), cx);
            cx.stop_propagation();
        } };
        let wheel = { let (track, r) = (track.clone(), r.clone()); move |this: &mut Panel, e: &gpui::ScrollWheelEvent, _: &mut Window, cx: &mut Context<Panel>| {
            cx.stop_propagation();
            let y = match e.delta { gpui::ScrollDelta::Lines(l) => l.y, gpui::ScrollDelta::Pixels(p) => p.y.into() };
            if y != 0. { this.wheel_slider(id, &r, nearer(e.position.x, track.get()), y > 0., cx) }
        } };
        let (motion, held) = (self.tooltip.motion.clone(), self.drag.is_some());
        let (rail, shown) = (track.clone(), gpui::SharedString::from(format!("{id:?}")));
        let handle = |which: usize, k: f64| motion.shifts((shown.clone(), which), rail.clone(), held, div().absolute().top(px(-7.)).h(px(18.)).w(px(10.)).ml(px(-5.)).left(relative(k as f32)).rounded(px(2.)).bg(c(0x2a2114)).border_1().border_color(GOLD_HI).hover(|s| s.bg(c(0x553c18))));
        let ends = |v: f64| div().flex_none().text_color(DIM).child(show_number(v));
        div().marked("tip-slider").flex().items_center().gap(px(10.)).h(px(24.)).cursor_pointer().on_mouse_down(MouseButton::Left, cx.listener(press)).on_scroll_wheel(cx.listener(wheel))
            .child(ends(r.lo))
            .child(div().marked("tip-track").relative().flex_1().h(px(4.)).bg(c(0x2a2114)).rounded(px(2.)).child(canvas(move |b, _, _| track.set(b), |_, _, _, _| ()).absolute().size_full())
                .children(marks(&r, value, 4., motion.stretch(gpui::SharedString::from(format!("{id:?} asked")), lo, hi, held))).child(handle(0, lo)).child(handle(1, hi)))
            .child(ends(r.hi)).into_any_element()
    }

    /// One notch over a handle, from where it stands: an end that asks for nothing is at the slider's own.
    fn wheel_slider(&mut self, id: LineId, r: &Reach, end: End, up: bool, cx: &mut Context<Self>) {
        let now = self.number(id.number(end.into()));
        if now.is_none() && up == (end == End::Max) { return }
        let from = if end == End::Min { r.lo } else { r.hi };
        if let Some(next) = r.wheel(Some(now.unwrap_or(from)), from, r.step, up) { self.push_number(id, end, Some(next), cx) }
    }

    /// What a group can be.
    fn group_kinds(&mut self, group: u32, cx: &mut Context<Self>) -> AnyElement {
        let now = self.preset().filters.added_groups.iter().find(|g| g.id == group).map(|g| g.kind);
        div().p(px(4.)).flex().flex_col().children(woke_price::add::GROUP_TYPES.iter().map(|&(kind, name, hint, help)| {
            div().marked(gpui::SharedString::from(format!("type-{name}"))).px(px(8.)).py(px(4.)).flex().justify_between().gap(px(12.)).label(px(14.)).line_height(px(18.)).whitespace_nowrap().cursor_pointer().text_color(FG).hover(|h| h.bg(ACCENT_SOFT)).when(now == Some(kind), |d| d.bg(ca(0xd4a64a, 0.18)))
                .child(name).child(div().num(px(11.5)).text_color(DIM).child(hint)).tooltip(tip(help))
                .on_click(cx.listener(move |this, _, w, cx| { this.shut_pop(w, cx); let f = &mut this.preset_mut().filters; woke_price::add::set_type(f, group, kind); woke_price::add::numbers_follow(f, group); this.changed(cx) }))
        })).into_any_element()
    }
    fn rarity_pop(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let now = self.preset().filters.rarity.as_ref().map_or(Step::Any, Step::of);
        let steps = rarity::steps(self.item.category.as_ref());
        // Any is the word itself, pressed off.
        div().p(px(4.)).flex().flex_col().children(steps.iter().filter(|s| **s != Step::Any).map(|s| {
            let (s, ink) = (*s, match s { Step::Any => FG, Step::Normal => NORMAL, Step::Magic => MAGIC, Step::Rare => RARE });
            let clash = rarity::clash(s, self.stats());
            div().marked(s.label()).px(px(8.)).py(px(4.)).label(px(14.)).line_height(px(18.)).cursor_pointer().text_color(ink).hover(|h| h.bg(ACCENT_SOFT)).when(s == now, |d| d.bg(ca(0xd4a64a, 0.18)))
                .child(s.label()).when_some(clash, |d, c| d.tooltip(tip(c)))
                .on_click(cx.listener(move |this, _, w, cx| { this.shut_pop(w, cx); this.to_rarity(s, cx) }))
        })).into_any_element()
    }
}
