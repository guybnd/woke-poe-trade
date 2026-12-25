//! Not in the published crate: a part that opens or shuts under its head glides, with nothing laid out for it.
//!
//! All is drawn as it will be in the end. The first box around the head that got higher or lower is the one that
//! glides: it's seen down to where its foot was and opens from there, what it showed anew comes out of nothing, and what is
//! under it comes from where it was, as does the foot of every box around both. That ends at the first box
//! around them that is as high as before, or that scrolls. In a long list, whose rows all lie in the one box that scrolls,
//! it's the rows after the head that glide, by as much as the list got longer or shorter. (`moves.rs` has how a finished picture is moved.)
use crate::moves::{Group, Groups};
use crate::{App, Bounds, GlobalElementId, Moving, Pixels, ScaledPixels, Window, point, px};
use std::cell::RefCell;
use std::ops::Range;
use std::rc::Rc;
use std::time::Duration;

/// How far out the box may be that changed, and how far out its height is still known.
const NEAR: usize = 4;
const FAR: usize = 12;
/// The level of a list's rows, which have no box of their own.
const ROWS: usize = usize::MAX;

/// What a head knows from one frame to the next.
#[derive(Default)]
struct Was {
    open: bool,
    /// How high the boxes around it are, from the nearest on.
    high: [f32; FAR],
    known: usize,
    /// How high all is that the box around them scrolls.
    all: Option<f32>,
    glide: Option<Glide>,
}
#[derive(Clone)]
struct Glide {
    way: Moving,
    comes: Moving,
    /// The box, and how much higher it got.
    level: usize,
    by: f32,
    /// The box around all that moves with it.
    last: usize,
}
/// A head that was painted, while the boxes around it still are.
pub(crate) struct Head {
    was: Rc<RefCell<Was>>,
    /// Itself: the first box around the mark.
    own: bool,
    /// What had been painted when it was.
    at: usize,
    foot: Pixels,
    level: usize,
    high: [f32; FAR],
    turned: Option<(Duration, fn(f32) -> f32)>,
    found: Option<(Glide, Bounds<Pixels>, Range<usize>)>,
}
/// One that glides, in the finished picture. In the screen's pixels.
pub(crate) struct Fold {
    way: Moving,
    comes: Moving,
    by: f32,
    head: f32,
    /// The box that glides, and what was painted in it.
    is: Bounds<ScaledPixels>,
    inside: Range<usize>,
    rows: bool,
    /// The one around all that moves with it.
    all: Range<usize>,
    seen: Bounds<ScaledPixels>,
}
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Part { New, Inside, Around, Under }

impl Fold {
    pub fn way(&self) -> &Moving {
        &self.way
    }
    /// How a shape there takes part in it.
    pub fn part(&self, index: usize, b: &Bounds<ScaledPixels>, is_box: bool) -> Option<Part> {
        if !self.all.contains(&index) {
            return None;
        }
        let (top, foot) = (b.origin.y.0, b.origin.y.0 + b.size.height.0);
        let (is, is_foot) = (self.is, self.is.origin.y.0 + self.is.size.height.0);
        let (right, is_right) = (b.origin.x.0 + b.size.width.0, is.origin.x.0 + is.size.width.0);
        if is_box && b.origin.x.0 <= is.origin.x.0 + 1. && right >= is_right - 1. && top <= is.origin.y.0 + 1. && foot >= is_foot - 1. {
            return Some(Part::Around);
        }
        let inside = self.inside.contains(&index);
        // By its middle: a row may start a little under the head's foot, and each letter is a shape of its own.
        let middle = (top + foot) / 2.;
        if (inside || self.rows && index >= self.inside.end) && self.by > 0. && top >= self.head - 1. && middle < self.head + self.by {
            return Some(Part::New);
        }
        if inside {
            return (self.by > 0.).then_some(Part::Inside);
        }
        (index >= self.inside.end && top >= is_foot - 1. && b.origin.x.0 < is_right && right > is.origin.x.0).then_some(Part::Under)
    }
    pub fn group(&self, part: Part, outer: u16, groups: &mut Groups) -> u16 {
        let way = |outer| Group::new(self.way.clone(), outer);
        let clipped = |outer| {
            let mut to = self.is;
            // Down to its foot, and nothing else of it.
            to.size.height.0 += to.origin.y.0 + 1e6;
            (to.origin.x.0, to.origin.y.0, to.size.width.0) = (-1e6, -1e6, 2e6);
            way(outer).within(to, self.by)
        };
        match part {
            Part::Around => groups.add(way(outer).low(self.by)),
            Part::Inside => groups.add(clipped(outer)),
            Part::New => {
                let outer = groups.add(clipped(outer));
                groups.add(Group::new(self.comes.clone(), outer))
            }
            Part::Under => groups.add(way(outer).from(-self.by).within(self.seen, 0.)),
        }
    }
}

impl Window {
    /// The box that is painted now is the head of a part that is open or shut. Painted in it, before it ends.
    pub fn fold_head(&mut self, id: &GlobalElementId, bounds: Bounds<Pixels>, open: bool, takes: Duration, ease: fn(f32) -> f32, cx: &App) {
        let still = cx.reduce_motion();
        let (was, new) = self.with_element_state(id, |was: Option<Rc<RefCell<Was>>>, _| {
            let new = was.is_none();
            let was = was.unwrap_or_default();
            ((was.clone(), new), was)
        });
        let turned = {
            let mut was = was.borrow_mut();
            was.glide.take_if(|g| still || g.way.done(cx));
            // On its way already: from where it is now.
            let turned = std::mem::replace(&mut was.open, open) != open && !new && !still;
            if turned && let Some(g) = was.glide.take() {
                let left = g.by * g.way.off(cx);
                match was.high.get_mut(g.level) {
                    Some(high) => *high -= left,
                    None => was.all = was.all.map(|all| all - left),
                }
            }
            turned
        };
        let turned = turned.then_some((takes, ease));
        let at = self.next_frame.scene.len();
        self.fold_heads.push(Head { was, own: true, at, foot: bounds.bottom(), level: 0, high: [0.; FAR], turned, found: None });
    }
    /// A box is about to paint what is in it.
    pub(crate) fn boxes_begin(&self) -> (usize, usize) {
        (self.fold_heads.len(), self.next_frame.scene.len())
    }
    /// It has. `heads` and `begun`: what `boxes_begin` said.
    pub(crate) fn box_ends(&mut self, heads: usize, begun: usize, bounds: Bounds<Pixels>, scrolls: Option<Pixels>) {
        if self.fold_heads.len() <= heads {
            return;
        }
        let (end, scale) = (self.next_frame.scene.len(), self.scale_factor());
        let seen = self.content_mask().bounds;
        let mut at = heads;
        while let Some(head) = self.fold_heads.get_mut(at) {
            if std::mem::take(&mut head.own) {
                at += 1;
                continue;
            }
            let (level, high) = (head.level, f32::from(bounds.size.height));
            head.high[level] = high;
            head.level += 1;
            let mut was = head.was.borrow_mut();
            let by = if level < was.known { high - was.high[level] } else { 0. };
            let mut last = scrolls.is_some() || head.level == FAR;
            let glides = |by: f32, level, takes, ease| Glide { way: Moving::new().slide(point(px(0.), px(-by)), takes, ease), comes: Moving::new().fade(0., 1., takes, crate::evenly), level, by, last: FAR };
            if head.found.is_some() {
                last |= match head.turned { Some(_) => by.abs() < 1., None => was.glide.as_ref().is_some_and(|g| g.last == level) };
            } else if let Some((takes, ease)) = head.turned {
                if level < NEAR && by.abs() >= 1. {
                    let glide = glides(by, level, takes, ease);
                    was.glide = Some(glide.clone());
                    head.found = Some((glide, bounds, begun..end));
                }
            } else if let Some(glide) = was.glide.as_ref().filter(|g| g.level == level) {
                head.found = Some((glide.clone(), bounds, begun..end));
            }
            if !last {
                at += 1;
                continue;
            }
            let all = scrolls.map(f32::from);
            if head.found.is_none() {
                let by = all.zip(was.all).map_or(0., |(all, was)| all - was);
                if let Some((takes, ease)) = head.turned.filter(|_| by.abs() >= 1.) {
                    was.glide = Some(glides(by, ROWS, takes, ease));
                }
                if let Some(glide) = was.glide.as_ref().filter(|g| g.level == ROWS && all.is_some()) {
                    let mut rows = bounds;
                    rows.origin.y = head.foot - px(1.);
                    rows.size.height = px(glide.by.max(0.) + 1.);
                    head.found = Some((glide.clone(), rows, head.at..head.at));
                }
            }
            if all.is_some() {
                was.all = all;
            }
            (was.high, was.known) = (head.high, head.level);
            if head.turned.is_some() && let Some(g) = &mut was.glide {
                g.last = level;
            }
            drop(was);
            let head = self.fold_heads.remove(at);
            let Some((glide, is, inside)) = head.found else { continue };
            let is = is.scale(scale);
            let folds = &mut self.next_frame.scene.folds;
            // Two heads of one box: the first has it.
            if folds.iter().any(|f| f.is == is) {
                continue;
            }
            folds.push(Fold {
                way: glide.way, comes: glide.comes, by: glide.by * scale, head: f32::from(head.foot) * scale,
                is, inside, rows: glide.level == ROWS, all: begun..end, seen: seen.scale(scale),
            });
        }
    }
}
