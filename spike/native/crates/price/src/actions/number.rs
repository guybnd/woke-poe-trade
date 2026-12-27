//! Number boxes: the mouse wheel, dragging sideways, and the limits of the
//! chips over the list.

use crate::filters::types::*;
use crate::look::slider::End;
use woke_core::js;

/// `toFixed` and back.
fn to_places(n: f64, places: usize) -> f64 {
    format!("{n:.places$}").parse().unwrap_or(n)
}
fn places(n: f64) -> usize {
    n.to_string().split_once('.').map_or(0, |(_, part)| part.len())
}

/// A box the wheel is over.
#[derive(Debug, Clone, Copy, Default)]
pub struct WheelBox {
    pub value: Option<f64>,
    /// `None` has no grid: a notch adds or takes one from whatever is there.
    pub step: Option<f64>,
    pub min: Option<f64>,
    pub max: Option<f64>,
    /// Where an empty box starts.
    pub from: Option<f64>,
}

/// The value one notch up or down; `None` when it stays put.
pub fn wheel(b: &WheelBox, up: bool) -> Option<f64> {
    let size = b.step.filter(|s| *s > 0.0).unwrap_or(1.0);
    let clamp = |n: f64| js::min(b.max.unwrap_or(f64::INFINITY), js::max(b.min.unwrap_or(f64::NEG_INFINITY), n));
    let Some(now) = b.value else {
        // From the bound it moves away from, without a start of its own.
        let start = if up { b.min } else { b.max.or(b.min) };
        return Some(clamp(b.from.or(start).unwrap_or(0.0)));
    };
    // Already past the bound it moves towards: a typed value is left alone.
    if up && b.max.is_some_and(|m| now >= m) || !up && b.min.is_some_and(|m| now <= m) { return None }
    // With no min, a box at 0 or above never wheels below 0.
    if !up && b.min.is_none() && now >= 0.0 && now - size < 0.0 { return (now != 0.0).then_some(0.0) }

    // Lands on the step grid counted from the min, so 0.01 steps never drift.
    let base = if b.step.is_none() { now } else { b.min.unwrap_or(0.0) };
    let k = (now - base) / size;
    let on_grid = (k - js::round(k)).abs() < 1e-9;
    let next = match (on_grid, up) {
        (true, true) => js::round(k) + 1.0,
        (true, false) => js::round(k) - 1.0,
        (false, true) => k.ceil(),
        (false, false) => k.floor(),
    };
    let next = clamp(to_places(base + next * size, places(size).max(places(base)).max(places(now))));
    (next != now).then_some(next)
}

/// One notch over a row's min or max box: also ticks the row. `top` is
/// [`super::Panel::wheel_top`]: the wheel runs past this copy's tier to the mod's best.
pub fn wheel_row(f: &mut StatFilter, end: End, up: bool, top: Option<f64>) -> bool {
    let Some(r) = &mut f.roll else { return false };
    let is_min = end == End::Min;
    let next = wheel(&WheelBox {
        value: if is_min { r.min } else { r.max },
        step: Some(if r.dp { 0.01 } else { 1.0 }),
        min: r.bounds.map(|b| b.min),
        max: top.or(r.bounds.map(|b| b.max)),
        from: Some(if is_min { r.default.min } else { r.default.max }),
    }, up);
    let Some(next) = next else { return false };
    *(if is_min { &mut r.min } else { &mut r.max }) = Some(next);
    f.disabled = false;
    true
}

/// A click into a row's box: an empty one gets its default, and the row is ticked.
pub fn focus_row(f: &mut StatFilter, end: End) {
    if let Some(r) = &mut f.roll {
        match end {
            End::Min => r.min = r.min.or(Some(r.default.min)),
            End::Max => r.max = r.max.or(Some(r.default.max)),
        }
    }
    f.disabled = false;
}

const DRAG_START_PX: f64 = 3.0;
pub const DRAG_STEP_PX: f64 = 8.0;

/// A press on a number that may turn into a drag. One that never moved types in
/// the box instead (`moved` stays false).
#[derive(Debug, Clone, Copy, Default)]
pub struct Drag { applied: f64, pub moved: bool }
impl Drag {
    /// How many steps from the press, `dx` pixels away from it; `None` when
    /// nothing changed since the last call.
    pub fn steps(&mut self, dx: f64) -> Option<f64> { self.steps_of(dx, DRAG_STEP_PX) }
    /// The same with a step every `px` pixels: more for a number with few values.
    pub fn steps_of(&mut self, dx: f64, px: f64) -> Option<f64> {
        self.moved |= dx.abs() >= DRAG_START_PX;
        let steps = (dx / px).trunc();
        if !self.moved || steps == self.applied { return None }
        self.applied = steps;
        Some(steps)
    }
}

/// Dragging a row's min box: its number when pressed.
pub fn drag_start(f: &StatFilter) -> Option<f64> {
    f.roll.as_ref().map(|r| r.min.unwrap_or(r.value))
}
/// `steps` away from `start`: never over the max box, and ticks the row.
pub fn drag_row(f: &mut StatFilter, start: f64, steps: f64) {
    let Some(r) = &mut f.roll else { return };
    let wide = r.bounds.is_some_and(|b| b.max - b.min > 50.0);
    let step = if r.dp { 0.1 } else if wide { 5.0 } else { 1.0 };
    let v = to_places(start + steps * step, places(step));
    r.min = Some(r.max.map_or(v, |max| js::min(v, max)));
    f.disabled = false;
}

/// The highest value the game has for a chip.
pub mod limit {
    pub const LINKS: f64 = 6.0;
    pub const SOCKETS: f64 = 6.0;
    pub const USES: f64 = 20.0;
    pub const MAP_TIER: f64 = 17.0;
    pub const WAYSTONE_TIER: f64 = 16.0;
    pub const AREA_LEVEL: f64 = 86.0;
    pub const ITEM_LEVEL: f64 = 100.0;
    pub const REQUIRED_LEVEL: f64 = 100.0;
    pub const GEM_LEVEL: f64 = 21.0;
    pub const QUALITY: f64 = 30.0;
}

/// A chip's ceiling. Ask once, when the check opens, and keep it: the item in
/// hand always fits, and lowering a value over the limit must not lose the way back.
pub fn ceiling(limit: Option<f64>, f: &FilterNumeric) -> f64 {
    limit.map_or(f64::INFINITY, |l| js::max(l, js::max(f.value, f.max.unwrap_or(0.0))))
}
/// Typed into a chip's box.
pub fn set_chip(f: &mut FilterNumeric, end: End, v: Option<f64>, ceiling: f64) {
    let v = v.map(|v| js::min(js::max(v, 0.0), ceiling));
    match end { End::Min => f.value = v.unwrap_or(0.0), End::Max => f.max = v }
}
/// The arrows, the wheel or a drag on a chip: a changed value also switches it on.
pub fn nudge_chip(f: &mut FilterNumeric, end: End, by: f64, ceiling: f64) {
    let before = (f.value, f.max);
    match end {
        // An empty max is no limit, and going down from there isn't asking for one.
        End::Max if f.max.is_none() && by < 0.0 => return,
        End::Max => set_chip(f, end, Some(js::max(f.max.unwrap_or(f.value) + by, f.value)), ceiling),
        End::Min => {
            let next = js::max(f.value + by, 0.0);
            set_chip(f, end, Some(f.max.map_or(next, |max| js::min(next, max))), ceiling);
        }
    }
    if before != (f.value, f.max) { f.disabled = false }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(value: f64) -> WheelBox {
        WheelBox { value: Some(value), step: Some(1.0), ..WheelBox::default() }
    }

    #[test]
    fn wheels_like_todays_boxes() {
        assert_eq!(wheel(&at(5.0), true), Some(6.0));
        assert_eq!(wheel(&at(0.5), false), Some(0.0));
        assert_eq!(wheel(&at(0.0), false), None);
        assert_eq!(wheel(&at(-3.0), false), Some(-4.0));
        assert_eq!(wheel(&WheelBox { max: Some(5.0), ..at(5.0) }, true), None);
        let fine = WheelBox { value: Some(0.29), step: Some(0.01), min: Some(0.1), max: Some(0.3), from: None };
        assert_eq!(wheel(&fine, true), Some(0.3));
        assert_eq!(wheel(&WheelBox { value: None, from: Some(7.0), ..at(0.0) }, false), Some(7.0));
        // Off the grid counted from the min: the next line on it.
        assert_eq!(wheel(&WheelBox { min: Some(1.0), ..at(2.5) }, true), Some(3.0));
    }

    #[test]
    fn drags_from_three_pixels() {
        let mut d = Drag::default();
        assert_eq!((d.steps(2.0), d.moved), (None, false));
        assert_eq!((d.steps(7.0), d.moved), (None, true));
        assert_eq!([d.steps(17.0), d.steps(18.0), d.steps(-9.0)], [Some(2.0), None, Some(-1.0)]);
    }

    #[test]
    fn chips_stop_at_their_ceiling() {
        let mut f = FilterNumeric { value: 32.0, max: None, disabled: true, suggested: false };
        let top = ceiling(Some(limit::QUALITY), &f);
        nudge_chip(&mut f, End::Min, 1.0, top);
        assert_eq!((f.value, f.disabled), (32.0, true));
        nudge_chip(&mut f, End::Min, -1.0, top);
        assert_eq!((f.value, f.disabled), (31.0, false));
        nudge_chip(&mut f, End::Max, -1.0, top);
        assert_eq!(f.max, None);
    }
}
