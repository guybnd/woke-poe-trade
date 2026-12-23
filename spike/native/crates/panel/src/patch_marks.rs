//! Game patches on the price chart: which fall in its time, and which get
//! their version written beside the line (today's shared/patch-marks.ts and
//! placeLabels in price-insight/history.ts).
use serde::Deserialize;
use woke_net::js::date_parse;

#[derive(Deserialize)]
struct Patch { v: String, at: String, #[serde(default)] title: Option<String> }
/// `league/patches.json`.
#[derive(Deserialize)]
pub(crate) struct Patches { #[serde(default)] poe1: Vec<Patch>, #[serde(default)] poe2: Vec<Patch> }

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Mark { pub at: f64, pub label: String, pub title: String }

impl Patches {
    /// Inside the range, first to last. One on the axis itself says nothing.
    pub fn within(&self, poe2: bool, from: f64, to: f64) -> Vec<Mark> {
        let list = if poe2 { &self.poe2 } else { &self.poe1 };
        let mut out: Vec<Mark> = list.iter().filter_map(|p| {
            let at = date_parse(&p.at).filter(|at| *at > from && *at <= to)?;
            Some(Mark { at, label: p.v.clone(), title: p.title.clone().filter(|t| !t.is_empty()).unwrap_or_else(|| format!("{} Patch Notes", p.v)) })
        }).collect();
        out.sort_by(|a, b| a.at.total_cmp(&b.at));
        out
    }
}

type Line = Vec<(f32, f32)>;
/// Inter at the chart's 11.
const LETTER: f32 = 6.;
const HIGH: f32 = 13.;
const PAD: f32 = 3.;
/// How close a label may come to a drawn line's middle.
const CLEAR: f32 = 3.;
const GAP: f32 = 4.;

#[derive(Clone, Copy)]
struct Box { x1: f32, x2: f32, y1: f32 }

/// Points along a line every half unit, near x1 to x2.
fn along(line: &Line, x1: f32, x2: f32, pad: f32) -> impl Iterator<Item = (f32, f32)> + '_ {
    line.windows(2).filter(move |w| w[0].0.max(w[1].0) >= x1 - pad && w[0].0.min(w[1].0) <= x2 + pad).flat_map(|w| {
        let ((ax, ay), (bx, by)) = (w[0], w[1]);
        let steps = ((bx - ax).hypot(by - ay) * 2.).ceil().max(1.) as usize;
        (0..=steps).map(move |s| { let k = s as f32 / steps as f32; (ax + (bx - ax) * k, ay + (by - ay) * k) })
    })
}
fn clear_of(b: Box, line: &Line) -> bool {
    along(line, b.x1, b.x2, 20.).all(|(x, y)| (b.x1 - x).max(0.).max(x - b.x2).hypot((b.y1 - y).max(0.).max(y - b.y1 - HIGH)) >= CLEAR)
}
/// The top of a label in the middle of the widest band the lines leave.
fn middle(lines: &[&Line], x1: f32, x2: f32, top: f32, bottom: f32) -> Option<f32> {
    let mut taken: Vec<(f32, f32)> = lines.iter().filter_map(|l| {
        let (lo, hi) = along(l, x1, x2, CLEAR).fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), p| (lo.min(p.1), hi.max(p.1)));
        (hi >= lo).then_some((lo - CLEAR, hi + CLEAR))
    }).collect();
    taken.sort_by(|a, b| a.0.total_cmp(&b.0));
    taken.push((bottom, bottom));
    let (mut best, mut from): (Option<(f32, f32)>, f32) = (None, top);
    for (a, b) in taken {
        let to = a.min(bottom);
        if to - from >= HIGH && best.is_none_or(|(x, y)| to - from > y - x) { best = Some((from, to)) }
        from = from.max(b);
    }
    best.map(|(a, b)| (a + b - HIGH) / 2.)
}

/// Where each label goes: its left and top, or none when only the hover has
/// room for it. `marks`: x and letters. Last league's line (`soft`) gives way
/// when nothing is clear of both; the price line never does.
pub(crate) fn place(marks: &[(f32, usize)], (left, right): (f32, f32), (top, bottom): (f32, f32), price: &Line, soft: &Line) -> Vec<Option<(f32, f32)>> {
    let mut taken: Vec<Box> = vec![];
    let passes: Vec<Vec<&Line>> = if soft.len() > 1 { vec![vec![price, soft], vec![price]] } else { vec![vec![price]] };
    marks.iter().map(|&(x, letters)| {
        let w = letters as f32 * LETTER;
        let flip = x + PAD + w > right;
        let pick = passes.iter().find_map(|lines| [flip, !flip].into_iter().find_map(|flip| {
            let x1 = if flip { x - PAD - w } else { x + PAD };
            let x2 = x1 + w;
            if x1 < left || x2 > right { return None }
            [Some(top), Some(bottom - HIGH), middle(lines, x1, x2, top, bottom)].into_iter().flatten().map(|y1| Box { x1, x2, y1 }).find(|b| {
                taken.iter().all(|t| b.x2 + GAP <= t.x1 || b.x1 >= t.x2 + GAP || b.y1 + HIGH <= t.y1 || b.y1 >= t.y1 + HIGH) && lines.iter().all(|l| clear_of(*b, l))
            })
        }));
        taken.extend(pick);
        pick.map(|b| (b.x1, b.y1))
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_patches_inside_the_range() {
        let p: Patches = serde_json::from_str(r#"{"about":"x","poe1":[{"v":"3.30.0b","at":"2026-12-02T00:00:00Z"},{"v":"3.30.0","at":"2026-12-01T00:00:00Z","title":"3.30.0 Notes"}]}"#).unwrap();
        let at = |s: &str| date_parse(s).unwrap();
        let all = p.within(false, at("2026-11-30T00:00:00Z"), at("2026-12-03T00:00:00Z"));
        assert_eq!(all.iter().map(|m| (m.label.as_str(), m.title.as_str())).collect::<Vec<_>>(), [("3.30.0", "3.30.0 Notes"), ("3.30.0b", "3.30.0b Patch Notes")]);
        assert_eq!(p.within(false, at("2026-12-01T00:00:00Z"), at("2026-12-03T00:00:00Z")).len(), 1);
        assert!(p.within(true, 0., f64::MAX).is_empty());
    }
    #[test]
    fn labels_keep_off_the_price_line() {
        let flat = |y: f32| vec![(34., y), (394., y)];
        let room = ((34., 394.), (6., 72.));
        // Along the top, at the right of its line; at the left near the edge.
        assert_eq!(place(&[(100., 6), (390., 6)], room.0, room.1, &flat(60.), &vec![]), [Some((103., 6.)), Some((351., 6.))]);
        // A price peak there: along the bottom.
        assert_eq!(place(&[(100., 6)], room.0, room.1, &flat(10.), &vec![]), [Some((103., 59.))]);
        // Two too close: the second goes under the first.
        assert_eq!(place(&[(100., 6), (110., 6)], room.0, room.1, &flat(40.), &vec![]), [Some((103., 6.)), Some((113., 59.))]);
    }
    #[test]
    fn last_leagues_line_gives_way() {
        let (price, soft) = (vec![(34., 40.), (394., 40.)], vec![(34., 12.), (200., 66.), (394., 12.)]);
        assert!(place(&[(150., 6)], (34., 394.), (6., 72.), &price, &soft)[0].is_some());
    }
}
