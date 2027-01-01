//! A line of the item with its numbers: a box at each end of what is asked for, which are the handles of the range between
//! them. The range is the mod's own roll, and on a rare every tier it has, from the worst to the best. With Alt each of
//! those can be pressed. And what Alt adds beside the item, and the card of a tier.
use super::frame::felt;
use super::item_tip::text::{Face, LINE_FACE, Rich, Span, brighter, lay, span};
use super::motion::Fill;
use super::numbers::{End2, Num};
use super::tooltip::{Grab, LineId, Marked as _, Pop};
use super::tooltip_line::{TipRow, num_width};
use super::{Drag, Panel, PanelEvent};
use gpui::{AnyElement, AnyView, Bounds, ContentMask, Context, MouseButton, MouseDownEvent, Moving, PathBuilder, Pixels, Rgba, Window, anchored, canvas, deferred, div, point, prelude::*, px, relative, size};
use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;
use woke_core::parser::item::ItemRarity;
use woke_core::parser::modifiers::ModifierType;
use woke_price::look::roll::{Kind, More, Roll, Seg};
use woke_price::look::slider::End;
use woke_price::*;
use woke_ui::text_input::{show_number, wheel};
use woke_ui::theme::*;
use woke_ui::widgets::tip;

/// Of a box from the item's edge: the light of a picked line has 3 px there.
const EDGE: f32 = 4.;
const BOX: f32 = 34.;
const HIGH: f32 = 18.;
/// The range's own row.
const RAIL: f32 = 21.;
/// How far what Alt adds reaches out of the item.
pub(crate) const WING: f32 = 46.;
/// More than any tier rolls: by a Vaal Orb or a catalyst.
const PAST: Rgba = c(0xa67fe0);
const PAST_HI: Rgba = c(0xcfabff);
const UNSET: Rgba = c(0x6f675a);
const OFF: Rgba = c(0x8a7f69);
/// "(155-169)" in a line.
pub(crate) const RANGE_INK: Rgba = c(0x7d7565);
/// How far the mouse may drift while the wheel turns a box that moves.
const STAYS: f32 = 8.;
/// The card of a tier stays so long after the mouse left it.
const LEAVES: Duration = Duration::from_millis(220);

/// The card of a mod's tiers and tags.
pub(crate) struct Card { row: RowId, tiers: Option<AnyView>, at: Bounds<Pixels>, /** The mouse is on its tier, on the card. */ on: [bool; 2], /** Alt was held as it came. */ alt: bool }

/// How wide the boxes of an item's lines are, all the same.
pub(crate) fn box_width(rows: &[&TipRow], w: &Window) -> f32 {
    rows.iter().filter_map(|r| r.nums).flatten().flatten().map(|v| (num_width(&show_number(v), 12.5, w) + 9.).ceil()).fold(BOX, f32::max)
}

/// The words between `left` and `right`, in the item's middle where they fit there.
fn seat(words: &[Span], more: f32, left: f32, right: f32, wide: f32, high: f32, w: &Window) -> (Rc<Rich>, f32) {
    let sized = |size: f32, most: f32| {
        let lead = high * gpui::text_scale() / size;
        let spans: Vec<Span> = words.iter().map(|s| { let size = s.face.size * size / LINE_FACE.size; Span { face: Face { size, lead: high * gpui::text_scale() / size, ..s.face }, ..s.clone() } }).collect();
        lay(&spans, Face { size, lead, ..LINE_FACE }, most, false, w)
    };
    let one = high * gpui::text_scale() * 1.5;
    let room = (right - left - more).max(100.);
    let text = [15., 14.5, 14., 13.5, 13.].into_iter().map(|s| sized(s, room)).find(|t| t.h < one).unwrap_or_else(|| {
        let whole = [15., 14., 13.].into_iter().map(|s| (s, sized(s, room))).find(|t| t.1.h < 2. * one || t.0 == 13.).unwrap();
        // As even as its lines get.
        let (size, mut best) = whole;
        let mut most = room - 14.;
        while most > room * 0.5 { let t = sized(size, most); if t.h > best.h { break } best = t; most -= 14. }
        best
    });
    let x = ((wide - text.w - more) / 2.).min(right - text.w - more).max(left);
    (Rc::new(text), x)
}

impl Panel {
    /// The range of a line.
    pub(crate) fn roll_of(&self, id: LineId, r: &look::reach::Reach) -> Roll {
        let jewel = self.item.category.as_ref().is_some_and(|c| c.is_jewellery());
        let all = self.scale_of(id, r).or_else(|| self.tiers_of(id, r).filter(|_| self.tooltip.tier_line == Some(id)));
        let mut roll = all.unwrap_or_else(|| Roll::of(r, if jewel { &[30., 60.] } else { &[20.] }));
        roll.asked = self.tooltip.tier_asked.get(&id).copied();
        roll
    }
    /// The bar of a rare's mod is every tier.
    fn scale_of(&self, id: LineId, r: &look::reach::Reach) -> Option<Roll> {
        if self.item.rarity == Some(ItemRarity::Unique) { return None }
        Roll::scale(r, &self.past_best(id, r)?)
    }
    /// The range over every tier of a mod, and what is past the best one.
    pub(crate) fn tiers_of(&self, id: LineId, r: &look::reach::Reach) -> Option<Roll> { Roll::tiered(r, &self.past_best(id, r)?) }
    /// What there is past the best tier of a mod.
    fn past_best(&self, id: LineId, r: &look::reach::Reach) -> Option<Vec<More>> {
        let row = match id {
            LineId::Row(row) => row,
            // One you added has its tiers, and nothing of this item's to raise it.
            LineId::Added(_) => return Some(vec![]),
            _ => return None,
        };
        let f = self.row(row)?;
        let jewel = self.item.category.as_ref().is_some_and(|c| c.is_jewellery());
        // Only a mod of the item's own can be corrupted or catalysed past its roll: one mod, though PoE 2 searches life
        // and mana as a total of just that.
        let real = f.sources.len() == 1 && f.sources.iter().all(|s| matches!(s.modifier.info.kind, ModifierType::Explicit | ModifierType::Fractured));
        // Better tiers nobody has the numbers of: then what comes after the best one isn't next to this one.
        let real = real && (self.item.rarity == Some(ItemRarity::Unique) || r.tiers.len() > 1 || f.sources.iter().all(|s| s.modifier.info.tier == Some(1.)));
        let mut more = vec![];
        if real && self.data.is_poe2() { more.push(More::Vaal) }
        if real && jewel { more.extend([More::Quality(30.), More::Quality(60.)]) }
        Some(more)
    }
    /// A tier is asked for: that one or better. The box of the other end says where the tier ends, and asks for it only if
    /// it asked for something before.
    pub(crate) fn ask_tier(&mut self, id: LineId, from: f64, to: f64, cx: &mut Context<Self>) {
        if let LineId::Row(row) = id && self.row(row).is_some_and(|f| f.disabled) { self.tip_click(row, false, cx) }
        let reach = self.reach_of(id);
        let was = reach.as_ref().map(|r| self.roll_of(id, r));
        let now = [End2::Min, End2::Max].map(|e| self.number(id.number(e)));
        let said = [(End2::Min, now[0], now[1], from), (End2::Max, now[1], now[0], to)].map(|(e, v, other, or)| (id.number(e), v.or(was.as_ref().map(|r| r.says(e.into(), other))).unwrap_or(or)));
        self.tooltip.motion.presses(said, cx);
        self.tooltip.tier_asked.insert(id, (from, to));
        let low = reach.is_some_and(|r| r.is_low());
        // The one in the way goes first.
        for end in [End2::Min, End2::Max] { self.set_number(id.number(end), None, cx) }
        if !low || now[0].is_some() { self.set_number(id.number(End2::Min), Some(from), cx) }
        if low || now[1].is_some() { self.set_number(id.number(End2::Max), Some(to), cx) }
        cx.notify();
    }
    /// The handle a press there would move lights up.
    fn half_at(&mut self, id: LineId, exact: bool, at: gpui::Point<Pixels>, cx: &mut Context<Self>) {
        if self.drag.is_some() { return }
        let end = if exact || id == LineId::Head(Num::RequiredLevel) { None } else { Some(if self.on_right(at) { End::Max } else { End::Min }) };
        if std::mem::replace(&mut self.tooltip.half, end) != end { cx.notify() }
    }

    pub(crate) fn drawn_line(&mut self, mut row: TipRow, wide: f32, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let (id, line_high) = (row.id, self.line_high());
        let bw = self.tooltip.box_wide;
        let pointed = matches!((id, self.tooltip.hover), (Some(LineId::Row(a)), Some(b)) if a == b);
        let held = match self.drag { Some(Drag::Along { id: d, end, moved: true, .. }) if Some(d) == id => Some(end), _ => None };
        let lit = pointed || held.is_some() || !self.dragged() && id.is_some() && self.tooltip.at == id;
        let numbers = row.shows_numbers();
        let boxes = row.nums.is_some() && !row.not;
        // What a line that is off could ask for, as its boxes come up.
        if row.reach.is_none() && boxes && lit && let Some(id) = id { row.reach = self.reach_of(id) }
        let roll = row.reach.as_ref().zip(id).map(|(r, id)| Rc::new(self.roll_of(id, r)));
        let bar = roll.clone().filter(|r| numbers && (row.after.is_none() || row.rolled) && r.hi > r.lo);
        let scale = bar.as_ref().is_some_and(|r| r.scale);
        // With Alt the bar of the picked line under the mouse is every tier, each to press. Its words stay, and a line that
        // is off has no bar.
        let all = bar.as_ref().filter(|_| lit && boxes && !row.exact && self.alt_held(window)).and_then(|r| if scale { Some(r.clone()) } else { self.tiers_of(id?, row.reach.as_ref()?).map(Rc::new) });
        if all.is_some() { self.tooltip.tier_line = id }
        let roll = if all.is_some() && !scale { row.reach.as_ref().zip(id).map(|(r, id)| Rc::new(self.roll_of(id, r))) } else { roll };
        let all = all.and(roll.clone());
        // The mods' own words have theirs already.
        if let Some(r) = row.ranges.take() { row.words.push(span(format!(" ({r})"), LINE_FACE, RANGE_INK)) }

        // Picked or not, the words stay where they are: the boxes always have their room.
        let side = if row.nums.is_some() { EDGE + bw + 6. } else { 8. };
        let tags = std::mem::take(&mut row.tags);
        let left = side + tags.iter().map(|t| t.0 + 5.).sum::<f32>();
        // What stands at the right edge, clear of the boxes where they are on the words' own row.
        let chips = row.chips.take();
        let chips_end = wide - if numbers && bar.is_none() { side } else { 8. };
        let right = chips.as_ref().map_or(wide - side, |c| chips_end - c.0);
        let more = row.after.as_ref().map_or(0., |a| a.0);
        let glow = (row.on && !row.not && !row.head).then(|| {
            let ink = if row.any { ca(0x3f8f88, 0.05) } else { ca(0xffc85a, 0.035) };
            let words: Vec<Span> = row.words.iter().map(|s| Span { color: ink.into(), under: None, say: None, ..s.clone() }).collect();
            for s in &mut row.words { s.color = if s.color == gpui::Hsla::from(RANGE_INK) { c(0xa89c82).into() } else { brighter(s.color) } }
            seat(&words, more, left, right, wide, line_high, window).0
        });
        let (text, x) = seat(&row.words, more, left, right, wide, line_high, window);
        let words_high = text.h.max(line_high);
        let own_row = bar.is_some();
        let high = words_high + if own_row { RAIL } else { 0. };

        let fill = if row.not { Some(Fill::Not) } else if row.on && row.any { Some(Fill::Any) } else if row.on && !row.head { Some(Fill::Wanted) } else { None };
        let will = match id { Some(LineId::Row(r)) => self.will_be(r), _ => None };
        let name = row.name();
        let line = div().map(|d| if id.is_some() { d.marked(name) } else { d.id(("tip-fixed", (text.w * 64.) as usize)) }).relative().w(px(wide)).h(px(high))
            .when(row.head, |d| d.bg(if row.not { ca(0x8a3a30, 0.16) } else { ca(0xd4a64a, 0.09) }))
            .when_some(id.filter(|_| !row.head), |d, id| d.cursor(woke_ui::cursors::ROW).child(self.tooltip.motion.points(id, ca(0xd4a64a, 0.10), lit)))
            .child(self.tooltip.motion.fill(id, fill))
            .when(row.part && !row.on && !row.not, |d| d.child(div().absolute().left_0().top_0().bottom_0().w(px(2.)).bg(c(0x3f8f88))))
            .when_some(will, |d, to| d.opacity(if to { 1. } else { 0.6 }).when(to, |d| d.bg(ca(0xd4a64a, 0.16))));

        // The range between the boxes, and where its two ends are.
        let ride = bw + 6.;
        // On a scale the boxes stand round what is asked for, so there is room for one past each end.
        let inset = if scale { EDGE - 1. + ride } else { EDGE - 1. + ride / 2. };
        let track = wide - 2. * inset;
        let [min, max] = row.nums.unwrap_or_default();
        let ends = bar.as_ref().map(|r| {
            let k = |v: Option<f64>, other: Option<f64>, end: End| r.stands(v, other, f64::from(track), end).clamp(0., 1.) as f32;
            if row.exact { let k = k(min, None, End::Min); [k, k] } else { [k(min, max, End::Min), k(max, min, End::Max)] }
        });
        // Asked past what this item can roll, nothing on the line is a match.
        let none = bar.as_ref().is_some_and(|r| min.is_some_and(|v| v > r.hi) || max.is_some_and(|v| v < r.lo));
        let y = (words_high - text.h) / 2.;
        let words = div().absolute().left(px(x)).top(px(y)).marked((if matches!(id, Some(LineId::Row(_))) { "words" } else { "own-words" }, name.1)).w(px(text.w)).h(px(text.h))
            .children(glow.map(|g| div().absolute().top_0().left_0().child(g.draw_glow()))).child(text.draw());
        // What its words say on hover is the tiers too.
        let words = if all.is_some() { words } else { self.says(words, &row) };
        let mut at = side;
        let tags = tags.into_iter().map(|(w, tag)| { let left = at; at += w + 5.; div().absolute().left(px(left)).top(px((words_high - line_high) / 2.)).h(px(line_high)).flex().items_center().child(tag) }).collect::<Vec<_>>();
        let after = row.after.take().map(|(_, art)| div().absolute().left(px(x + text.w)).top(px(y)).child(art));
        let before = row.before.take().map(|(w, art)| div().absolute().left(px(x - w - 6.)).top(px((words_high - line_high) / 2.)).h(px(line_high)).flex().items_center().child(art));
        let wing = row.wing.take().map(|w| self.out_of_item(1, w));
        // Its x is at the left then.
        let x_left = chips.is_some();
        let chips = chips.map(|(w, art)| div().absolute().left(px(chips_end - w)).top(px((words_high - line_high) / 2.)).child(art));
        let mut line = line.child(words).children(chips).children(before).children(after).children(tags).children(wing);

        let Some(id) = id else { return line.into_any_element() };
        // Where a press goes, unless a box or a handle of the other end is under the mouse.
        let half = held.or(self.tooltip.half.filter(|_| lit)).or_else(|| (lit && row.exact).then_some(End::Min));
        // Where the numbers are the handles, a line that is off has none: its words say them.
        let bare = !numbers && held.is_none();
        // The x keeps well clear of the box and of the handle beside it, and lies under both: a press on a number never
        // takes the mod away.
        let away = 16. + if own_row || bare || row.nums.is_none() { 4. } else { EDGE + bw + 14. };
        line = line.child(self.remove_mark(id, lit, if x_left { 6. } else { wide - away }, cx));
        if let Some(all) = &all {
            // Of a scale it is the same bar, so nothing on it moves.
            let from = if scale { inset } else { EDGE + bw + 8. };
            line = line.child(self.tier_strip(id, all, [min, max], row.value, wide - 2. * from, window, cx).absolute().left(px(from)).bottom_0());
        }
        if let (Some(r), Some(ends)) = (&bar, ends.filter(|_| all.is_none())) {
            line = line.children(self.range_track(id, r, ends, none, &row, (inset, track)));
        }
        if boxes && bare {
            let spots = self.tooltip.spots.clone();
            line = line.child(canvas(move |b, _, _| { spots.borrow_mut().insert(Pop::Number(id), b); }, |_, _, _, _| ()).absolute().top_0().left_0().size_full());
        }
        if boxes && !bare && (numbers || lit || min.or(max).is_some()) {
            // Of one number that is as much as it asks for there is just that.
            let lone = matches!(id, LineId::Head(Num::RequiredLevel | Num::Uses));
            let room: Rc<Cell<Bounds<Pixels>>> = Rc::default();
            line = line.child(canvas({ let room = room.clone(); move |b, _, _| room.set(b) }, |_, _, _, _| ()).absolute().top_0().left_0().size_full());
            for (end, v) in [(End2::Min, min), (End2::Max, max)] {
                if row.exact && end == End2::Max || lone && v.is_none() || !numbers && !lit && v.is_none() { continue }
                let rides = own_row && (all.is_none() || scale);
                let wide_box = if rides { ride } else { bw };
                let mut from = if end == End2::Min { EDGE } else { wide - EDGE - bw };
                if let Some([a, b]) = ends.filter(|_| rides && scale && !row.exact) {
                    // Round what is asked for, so that tier shows between them.
                    from = EDGE - 1. + if end == End2::Min { track * a } else { ride + track * b };
                } else if let Some([a, b]) = ends.filter(|_| rides) {
                    // Too close to stand beside each other they make room.
                    let (mut a, mut b) = (track * a, track * b);
                    if !row.exact && b - a < ride + 2. { let mid = ((a + b) / 2.).clamp(ride / 2. + 1., track - ride / 2. - 1.); (a, b) = (mid - ride / 2. - 1., mid + ride / 2. + 1.) }
                    from = EDGE - 1. + if end == End2::Min { a } else { b };
                }
                let top = if own_row { high - RAIL + 0.5 } else { (words_high - HIGH) / 2. };
                let other = if end == End2::Min { max } else { min };
                // While each tier can be pressed a box still stands on one or two of them: it is pressed for the one under it.
                let under = all.as_ref().filter(|_| scale).and_then(|r| { let k = f64::from((from + ride / 2. - inset) / track); r.segs.iter().find(|s| k >= s.x.0 && k < s.x.1) });
                if let Some(s) = under { self.tooltip.under_box.push((id, end, (s.from, s.to))) }
                let under = under.map(|s| format!("{}: {}\u{2013}{}", s.label, show_number(s.from), show_number(s.to)));
                let el = self.range_box(id, end, [v, other], roll.as_deref(), BoxLook { on: numbers, lit, half: half == Some(end.into()) || self.tooltip.wheel_on.is_some_and(|w| (w.0, w.1) == (id, end)), rides, exact: row.exact, wide: wide_box, under }, window, cx);
                let el = div().absolute().left(px(from)).top(px(top)).child(el);
                // As the numbers of a tier come in, or the wheel turns one: the box glides there. On a
                // bar of just one tier it stands at the side while the others show.
                let at = gpui::SharedString::from(format!("{id:?} {end:?} box{}", if rides { " rides" } else { "" }));
                line = line.child(self.tooltip.motion.shifts(at, room.clone(), self.drag.is_some() || !rides, el));
            }
        }
        let slides = numbers && row.reach.is_some();
        let exact = row.exact;
        let line = line.on_mouse_move(cx.listener(move |this, e: &gpui::MouseMoveEvent, _, cx| if slides { this.half_at(id, exact, e.position, cx) }));
        self.line_acts(line, id, slides, exact, cx).child(woke_ui::cursors::lens_with_ctrl()).into_any_element()
    }

    /// The range itself, what of it is asked for, this item's roll, and a handle at each end.
    fn range_track(&self, id: LineId, r: &Roll, [from, to]: [f32; 2], none: bool, row: &TipRow, (inset, wide): (f32, f32)) -> Vec<AnyElement> {
        let (motion, still) = (self.tooltip.motion.clone(), self.drag.is_some());
        let name = gpui::SharedString::from(format!("{id:?} range"));
        let [min, max] = row.nums.unwrap_or_default();
        let mut rail = div().absolute().left(px(inset)).w(px(wide)).bottom_0().h(px(RAIL))
            .child(canvas({ let bars = self.tooltip.bars.clone(); move |b, _, _| { bars.borrow_mut().insert(id, b); } }, |_, _, _, _| ()).absolute().top_0().left_0().size_full());
        if r.scale {
            // Each tier a piece of the bar, this item's own the high one. What is asked for is gold; what else is a match, past
            // an end that asks for nothing, is a fainter gold.
            let ink = |s: &Seg| if s.mine { c(0x8a6d38) } else { c(0x4a3d26) };
            let more = [if min.is_none() { 0. } else { from }, if max.is_none() { 1. } else { to }].map(f64::from);
            rail = rail.children(r.segs.iter().map(|s| { let tall = if s.mine { 9. } else { 5. }; div().absolute().left(relative(s.x.0 as f32)).w(relative((s.x.1 - s.x.0) as f32)).bottom(px(10. - tall / 2.)).h(px(tall)).px(px(1.)).child(div().size_full().rounded(px(1.)).bg(ink(s))) }))
                .child(div().absolute().left_0().right_0().bottom(px(8.5)).h(px(3.)).child(motion.stretch_in((name.clone(), 4usize), more[0], more[1], still, ca(0xd4a64a, 0.35))))
                .child(div().absolute().left_0().right_0().bottom(px(8.5)).h(px(3.)).child(motion.stretch((name.clone(), 2usize), f64::from(from), f64::from(to), still)))
                // Where one tier ends and the next begins still shows through that.
                .children(r.segs.iter().skip(1).map(|s| div().absolute().left(relative(s.x.0 as f32)).ml(px(-1.)).w(px(2.)).bottom(px(7.)).h(px(6.)).bg(c(0x15110a))));
        } else {
            let to = if none { from } else { to };
            rail = rail.child(div().absolute().left_0().right_0().bottom(px(8.5)).h(px(3.)).rounded(px(1.)).bg(c(0x4a3d26))
                .child(motion.stretch((name.clone(), 2usize), f64::from(from), f64::from(to), still)));
        }
        if let Some(v) = row.value {
            let k = r.at(v, f64::from(wide), End::Min).clamp(0., 1.) as f32;
            rail = rail.child(div().absolute().left(relative(k)).ml(px(-4.)).bottom(px(12.5)).child(mark()));
        }
        vec![rail.into_any_element()]
    }

    /// Every tier of a mod side by side, this item's own marked: a press asks for one.
    #[allow(clippy::too_many_arguments)]
    fn tier_strip(&self, id: LineId, r: &Roll, [min, max]: [Option<f64>; 2], value: Option<f64>, wide: f32, w: &Window, cx: &mut Context<Self>) -> gpui::Div {
        let of = |s: &Seg| (s.x.1 - s.x.0) as f32 * wide;
        let whole = |s: &Seg| if s.to > s.from { format!("{}\u{2013}{}", show_number(s.from), show_number(s.to)) } else { show_number(s.from) };
        let unique = self.item.rarity == Some(ItemRarity::Unique);
        let bars = self.tooltip.bars.clone();
        let mut out = div().w(px(wide)).h(px(RAIL)).child(canvas(move |b, _, _| { bars.borrow_mut().insert(id, b); }, |_, _, _, _| ()).absolute().size_full());
        // What is asked for runs along behind them all.
        let [a, b] = [(min, max, End::Min), (max, min, End::Max)].map(|(v, other, end)| r.stands(v, other, f64::from(wide), end).clamp(0., 1.));
        // The empty end of a tier that was pressed is where that ends, though all past it is a match too.
        let ends = [(min, max, End::Min, a), (max, min, End::Max, b)].map(|(v, other, end, k)| if v.is_none() { r.at(r.says(end, other), f64::from(wide), end).clamp(0., 1.) } else { k });
        let more = [if min.is_none() { 0. } else { a }, if max.is_none() { 1. } else { b }];
        let still = self.drag.is_some();
        let motion = &self.tooltip.motion;
        out = out.child(div().absolute().left_0().right_0().top(px(2.)).h(px(RAIL - 4.)).child(motion.stretch_in(gpui::SharedString::from(format!("{id:?} tiers more")), more[0], more[1], still, ca(0xd4a64a, 0.12)))
            .child(motion.stretch_in(gpui::SharedString::from(format!("{id:?} tiers")), ends[0], ends[1], still, ca(0xd4a64a, 0.34))));
        for s in &r.segs {
            let asked = min.is_none_or(|v| v <= s.to) && max.is_none_or(|v| v >= s.from);
            let base = match s.kind { Kind::Quality | Kind::Vaal => PAST_HI, _ => GOLD };
            let ink = if s.mine { GOLD_HI } else if asked { base } else { Rgba { a: 0.6, ..base } };
            let help = match s.kind {
                Kind::Quality => format!("{}: with {}% catalyst quality", whole(s), &s.label[1..]),
                Kind::Vaal if unique => format!("{}: past its best roll, by a Vaal Orb", whole(s)),
                Kind::Vaal => format!("{}: past the best tier, by a Volatile Vaal Orb or sanctifying", whole(s)),
                _ => format!("{}: {}", s.label, whole(s)),
            };
            let name = |size: f32| div().num(px(size)).semibold().text_color(ink).child(s.label.clone());
            let cell = div().marked(gpui::SharedString::from(format!("{id:?} tier {}", s.label))).absolute().top_0().bottom_0().left(px(s.x.0 as f32 * wide)).w(px(of(s))).whitespace_nowrap().cursor_pointer().group("tier");
            let framed = |d: gpui::Div| d.rounded(px(2.)).border_1().border_color(if s.mine { ACCENT } else { gpui::transparent_black().into() }).group_hover("tier", |s| s.border_color(FRAME_LIT));
            let cell = cell.child(framed(div()).absolute().left(px(1.)).right(px(1.)).top(px(2.)).bottom(px(2.)).flex().items_center().justify_center()
                .bg(Rgba { a: 0.10, ..base }).child(name(if num_width(&s.label, 10.5, w) + 7. <= of(s) { 10.5 } else { 9.5 })));
            let (from, to) = (s.from, s.to);
            out = out.child(cell.tooltip(tip(help)).on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_click(cx.listener(move |this, _, _, cx| { cx.stop_propagation(); this.ask_tier(id, from, to, cx) })));
        }
        // This item's roll.
        let k = value.map(|v| r.at(v, f64::from(wide), End::Min).clamp(0., 1.) as f32 * wide);
        out.children(k.map(|x| div().absolute().left(px(x - 4.)).top(px(-2.)).child(mark())))
    }

    #[allow(clippy::too_many_arguments)]
    fn range_box(&mut self, id: LineId, end: End2, [v, other]: [Option<f64>; 2], roll: Option<&Roll>, by: BoxLook, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let to = id.number(end);
        let top = roll.map(|r| r.says(end.into(), other));
        let field = self.number_box(to, "", window, cx);
        let past = v.zip(roll).is_some_and(|(v, r)| r.beyond(v));
        let ink = if !by.on { OFF } else if past { PAST_HI } else { GOLD_HI };
        // Nothing asked for: the best roll there is, faint, and a press asks for it.
        let says = top.map_or(if end == End2::Min { "min".into() } else { "max".into() }, show_number);
        field.update(cx, |f, _| { f.set_colour(ink); f.set_align(gpui::TextAlign::Center); f.set_placeholder(says); f.hint = UNSET.into() });
        let tick = self.tooltip.motion.number(to, v.or(top), self.drag.is_some() || field.read(cx).is_focused(window), window, cx);
        if tick.is_some() { field.update(cx, |f, _| { f.set_colour(gpui::transparent_black()); f.hint = gpui::transparent_black().into() }) }
        let edge = if by.on && by.half { FRAME_LIT } else if by.rides && past { PAST } else if by.rides && v.is_some() { ACCENT } else if past { c(0x7a5cab) } else if v.is_some() { FRAME } else { c(0x4a3d29) };
        let framed = by.on || by.lit;
        let (cells, spots) = (self.tooltip.cells.clone(), self.tooltip.spots.clone());
        let unset = v.is_none();
        let clears = v.is_some() && !matches!(to, super::numbers::NumberBox::Head(_, false));
        div().marked(gpui::SharedString::from(format!("{id:?} {end:?}"))).relative().w(px(by.wide)).h(px(if by.rides { HIGH + 2. } else { HIGH })).px(px(2.)).flex().items_center().rounded(px(2.)).border_1().num(px(12.5)).semibold()
            .map(|d| if framed { d.border_color(edge).bg(c(0x050403)) } else { d.border_color(gpui::transparent_black()) }).when(by.rides, |d| d.border_l_3().border_r_3()).hover(|s| s.border_color(FRAME_LIT))
            .child(field).children(tick.map(|v| div().absolute().inset_0().flex().items_center().justify_center().text_color(if unset { UNSET } else { ink }).child(show_number(v))))
            .when(by.exact, |d| d.child(div().absolute().left(px(3.)).text_color(FRAME_HI).num(px(10.)).child("=")))
            .child(canvas(move |b, _, _| { cells.borrow_mut().push((id, b)); if v.is_some() || end == End2::Min { spots.borrow_mut().insert(Pop::Number(id), b); } }, |_, _, _, _| ()).absolute().size_full())
            .child(div().absolute().inset_0().cursor(woke_ui::cursors::NUMBER)
                .on_mouse_down(MouseButton::Left, cx.listener(move |this, e: &MouseDownEvent, _, cx| { cx.stop_propagation(); this.grab_line(id, Grab::Number(end), end.into(), e, None, cx) }))
                // A right click asks for nothing here any more.
                .when(clears, |d| d.on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation()).on_mouse_up(MouseButton::Right, cx.listener(move |this, _, _, cx| { cx.stop_propagation(); this.set_number(to, None, cx) }))))
            .when_some(by.under, |d, t| d.tooltip(tip(t)))
            .on_click(|_, _, cx| cx.stop_propagation())
            .on_scroll(cx.listener(move |this, e: &gpui::ScrollEvent, _, cx| this.wheel_box(id, end, e, cx))).into_any_element()
    }
    /// The wheel over a box: an empty one first asks for the number it says.
    fn wheel_box(&mut self, id: LineId, end: End2, e: &gpui::ScrollEvent, cx: &mut Context<Self>) {
        if e.modifiers.control { return }
        let to = id.number(end);
        // While a list scrolls past under the mouse the wheel is the list's.
        let head = matches!(to, super::numbers::NumberBox::Head(..));
        let turned = if head { None } else { wheel::notch(to, e, cx) };
        if !head && turned.is_none() { return }
        if self.tooltip.wheel_on.is_none_or(|w| (w.0, w.1) != (id, end)) { self.tooltip.wheel_on = Some((id, end, e.position)) }
        if self.cement_at(id, end, cx) { return }
        match turned { Some(up) => self.step(to, up, cx), None => self.wheel(to, e, cx) }
    }
    /// A box that is a handle slides away as the wheel turns it. The wheel stays with it till the mouse has moved off.
    pub(crate) fn wheel_stays(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let this = cx.entity();
        canvas(|_, _, _| (), move |_, _, w, _| {
            let near = |a: gpui::Point<Pixels>, b: gpui::Point<Pixels>| f32::from(a.x - b.x).hypot(f32::from(a.y - b.y)) <= STAYS;
            let panel = this.clone();
            w.on_mouse_event(move |e: &gpui::ScrollEvent, phase, _, cx| {
                let Some((id, end, at)) = panel.read(cx).tooltip.wheel_on.filter(|_| phase.capture() && !e.modifiers.control) else { return };
                if !near(at, e.position) { return }
                cx.stop_propagation();
                panel.update(cx, |p, cx| p.wheel_box(id, end, e, cx));
            });
            w.on_mouse_event(move |e: &gpui::MouseMoveEvent, phase, _, cx| {
                if phase.capture() && this.read(cx).tooltip.wheel_on.is_some_and(|w| !near(w.2, e.position)) { this.update(cx, |p, cx| { p.tooltip.wheel_on = None; cx.notify() }) }
            });
        }).absolute().size_0()
    }
    /// The faint number of an empty box is asked for.
    fn cement(&mut self, id: LineId, end: End2, v: f64, cx: &mut Context<Self>) { self.push_number(id, end.into(), Some(v), cx) }
    /// A press on an empty box. False: it isn't one, or nobody knows what it could be.
    pub(crate) fn cement_at(&mut self, id: LineId, end: End2, cx: &mut Context<Self>) -> bool {
        if self.number(id.number(end)).is_some() { return false }
        let Some(r) = self.reach_of(id) else { return false };
        let v = self.roll_of(id, &r).says(end.into(), self.number(id.number(if end == End2::Min { End2::Max } else { End2::Min })));
        self.cement(id, end, v, cx);
        true
    }

    // ---- the tiers, out of the item's side: with Alt, or always ----

    /// Where the item is. Before its first drawing it is where the window will be, so nothing moves after it.
    fn item_stands(&self) -> Bounds<Pixels> { Some(self.tooltip.item_at.get()).filter(|b| b.size.width > px(0.)).unwrap_or_else(|| self.frame.at.get()) }
    /// The side of the item with room beside the window. None: they stand in the lines, at the left.
    fn wing(&self, w: &Window) -> Option<bool> {
        let at = self.item_stands();
        if at.size.width <= px(0.) { return None }
        if at.left() >= px(WING + 4.) { Some(true) } else if w.viewport_size().width - at.right() >= px(WING + 4.) { Some(false) } else { None }
    }
    pub(crate) fn has_wing(&self, alt: bool, w: &Window) -> bool { self.says_tiers(alt) && self.wing(w).is_some() }
    /// Draws this beside the item, as high as what it is put in.
    pub(crate) fn out_of_item(&self, over: usize, el: AnyElement) -> impl IntoElement + use<> {
        let (item, reach) = (self.tooltip.item_at.clone(), self.frame.reach());
        canvas(move |b, w, cx| {
            let at = item.get();
            let left = at.left() >= px(WING + 4.);
            let mut whole = div().relative().size_full().child(felt(&reach)).child(el).into_any_element();
            whole.layout_as_root(size(px(WING), b.size.height).map(gpui::AvailableSpace::Definite), w, cx);
            let x = if left { at.left() - px(WING) } else { at.right() };
            let seen = w.content_mask().bounds;
            let mask = ContentMask { bounds: Bounds::new(point(x, seen.top()), size(px(WING), seen.size.height)) };
            w.defer_draw(whole, point(x, b.top()), over, Some(mask));
        }, |_, _, _, _| ()).absolute().top_0().left_0().size_full()
    }
    /// With Alt it slides out from under the item's edge. Always there, it never moves.
    fn slides_out(&self, id: impl Into<gpui::ElementId>, el: impl IntoElement) -> AnyElement {
        if self.kit.player().tiers_always { return el.into_any_element() }
        let how: fn() -> Moving = if self.item_stands().left() >= px(WING + 4.) { || out(WING) } else { || out(-WING) };
        self.tooltip.motion.came(id, how, el)
    }
    /// The outline of the prefixes or the suffixes, out to their tiers.
    pub(crate) fn wing_box(&self, ink: Rgba) -> impl IntoElement + use<> {
        let left = self.item_stands().left() >= px(WING + 4.);
        let edge = Rgba { a: 0.6, ..ink };
        let el = div().size_full().bg(ca(0x0a0807, 0.96)).border_t_1().border_b_1().border_color(edge).map(|d| if left { d.border_l_1().rounded_l(px(4.)) } else { d.border_r_1().rounded_r(px(4.)) });
        self.out_of_item(0, self.slides_out(gpui::SharedString::from(format!("wing {:?}", ink.r)), el))
    }
    /// A line's tier there.
    pub(crate) fn wing_tier(&self, id: RowId, words: String, ink: Rgba, top: bool, alone: bool, cx: &mut Context<Self>) -> AnyElement {
        let el = div().size_full().flex().items_center().justify_center().when(alone, |d| d.bg(ca(0x0a0807, 0.96)))
            .child(self.on_tier(id, div().marked(("tip-tier", id.0 as usize)), cx).h(px(self.line_high())).w_full().flex().items_center().justify_center().gap(px(4.)).num(px(12.)).semibold().text_color(ink).cursor_pointer().hover(|s| s.text_color(GOLD_HI)).child(words).when(top, |d| d.child(div().size(px(4.)).rounded_full().bg(GOLD_HI))));
        self.slides_out(("wing tier", id.0 as usize), el)
    }

    // ---- the card of a tier ----

    /// What says a tier: the mouse on it brings the card, a click its number's box.
    pub(crate) fn on_tier(&self, id: RowId, d: gpui::Stateful<gpui::Div>, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        let at: Rc<Cell<Bounds<Pixels>>> = Rc::default();
        let spot = at.clone();
        d.relative().child(canvas(move |b, _, _| spot.set(b), |_, _, _, _| ()).absolute().top_0().left_0().size_full())
            .on_hover(cx.listener(move |this, on: &bool, w, cx| this.over_tier(id, at.get(), *on, w, cx)))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(cx.listener(move |this, _, w, cx| {
                cx.stop_propagation();
                if this.row(id).is_some_and(|f| f.disabled) { this.tip_click(id, false, cx) }
                this.tooltip.card = None;
                // A mod without a number has no box to open.
                if this.row(id).is_some_and(|f| f.roll.is_some()) { this.open_pop(Pop::Number(LineId::Row(id)), w, cx) }
            }))
    }
    pub(crate) fn over_tier(&mut self, id: RowId, at: Bounds<Pixels>, on: bool, w: &mut Window, cx: &mut Context<Self>) {
        if on && self.tooltip.card.as_ref().is_none_or(|c| c.row != id) {
            let tiers = self.row(id).cloned().and_then(|f| self.tiers_view(&f, w, cx));
            self.tooltip.card = Some(Card { row: id, tiers, at, on: [true, false], alt: self.alt_held(w) });
            return cx.notify();
        }
        self.on_card(id, 0, on, cx);
    }
    fn on_card(&mut self, id: RowId, which: usize, on: bool, cx: &mut Context<Self>) {
        let Some(c) = self.tooltip.card.as_mut().filter(|c| c.row == id) else { return };
        c.on[which] = on;
        if c.on != [false, false] { return }
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(LEAVES).await;
            let _ = this.update(cx, |this, cx| if this.tooltip.card.as_ref().is_some_and(|c| c.on == [false, false]) { this.tooltip.card = None; cx.notify() });
        }).detach();
    }
    /// What the game counts a mod as: "Damage", "Fire".
    fn mod_tags(&self, id: RowId) -> Vec<String> {
        let mut out: Vec<String> = vec![];
        for t in self.row(id).into_iter().flat_map(|f| &f.sources).flat_map(|s| &s.modifier.info.tags) { if !out.contains(t) { out.push(t.clone()) } }
        out
    }
    pub(crate) fn card_layer(&mut self, alt: bool, cx: &mut Context<Self>) -> Option<AnyElement> {
        // Where the tiers come with Alt, the one it came from is gone: only the mouse on the card keeps it.
        if !self.kit.player().tiers_always && self.tooltip.card.as_ref().is_some_and(|c| c.alt != alt && !c.on[1]) { self.tooltip.card = None }
        let (id, tiers, at) = self.tooltip.card.as_ref().map(|c| (c.row, c.tiers.clone(), c.at))?;
        let tags = self.mod_tags(id);
        if tiers.is_none() && tags.is_empty() { return None }
        let crafts = self.can_craft();
        let chips = tags.into_iter().map(|t| {
            let chip = div().marked(gpui::SharedString::from(format!("tag-{t}"))).h(px(20.)).px(px(7.)).flex().items_center().rounded(px(2.)).border_1().border_color(FRAME).bg(WELL).num(px(11.5)).text_color(GOLD).child(t.clone());
            if !crafts { return chip }
            chip.cursor_pointer().hover(|s| s.border_color(FRAME_LIT).text_color(GOLD_HI)).tooltip(tip(format!("Show {t} mods in Craft")))
                .on_click(cx.listener(move |this, e: &gpui::ClickEvent, _, cx| { cx.stop_propagation(); this.tooltip.card = None; cx.emit(PanelEvent::Craft { text: this.item.raw_text.clone(), at: e.position(), tag: Some(t.clone()) }) }))
        }).collect::<Vec<_>>();
        let body = div().marked("tier-card").occlude().flex().flex_col().items_center().bg(c(0x0a0807)).border_1().border_color(FRAME_HI).shadow(vec![shadow(0., 8., 24., 0., c(0), false)])
            .on_hover(cx.listener(move |this, on: &bool, _, cx| this.on_card(id, 1, *on, cx))).children(tiers)
            .when(!chips.is_empty(), |d| d.child(div().w_full().px(px(8.)).py(px(7.)).flex().flex_wrap().items_center().justify_center().gap(px(4.)).border_t_1().border_color(CHIP_LINE).children(chips)));
        Some(deferred(anchored().position(point(at.left(), at.bottom() - px(1.))).snap_to_window_with_margin(px(4.)).child(self.frame.reaches(self.tooltip.motion.came(("tier card", id.0 as usize), woke_ui::parts::moves::opens, body)))).with_priority(11).into_any_element())
    }
}
/// How a box is drawn: of a picked line, under the mouse, the one a press would move, as a handle itself.
struct BoxLook { on: bool, lit: bool, half: bool, rides: bool, exact: bool, wide: f32, /** What a press on it asks for instead. */ under: Option<String> }

fn out(by: f32) -> Moving { let takes = Duration::from_millis(170); Moving::new().slide(point(px(by), px(0.)), takes, woke_ui::parts::moves::ease).fade(0.2, 1., takes, gpui::evenly) }
/// This item's roll: a small white arrow at the bar.
fn mark() -> impl IntoElement {
    canvas(|_, _, _| (), move |b, _, w, _| {
        let (tip, foot) = (b.bottom(), b.top());
        let mut p = PathBuilder::fill();
        p.move_to(point(b.center().x, tip));
        p.line_to(point(b.right(), foot));
        p.line_to(point(b.left(), foot));
        p.close();
        if let Ok(p) = p.build() { w.paint_path(p, gpui::Hsla::from(c(0xfff6dc))) }
    }).w(px(8.)).h(px(5.))
}
