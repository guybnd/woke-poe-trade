//! A gold line that runs round a box once, clockwise from the middle of its top with a spark at its head, glints as
//! it closes, and stays. It's painted once: its pieces only come to be seen one after another ([`gpui::Moving`]), so
//! nothing is drawn anew for it.
use gpui::{Bounds, BoxShadow, Corners, IntoElement, Moving, Pixels, Rgba, Size, Styled, Window, canvas, fill, point, px, rgba, size};
use std::rc::Rc;
use std::time::Duration;

/// Once round, in seconds, and how long it glints after that.
const LAP: f32 = 0.35;
const GLINT: f32 = 0.42;
/// How long the line behind the spark stays bright, and the spark itself.
const TAIL: f32 = 0.13;
const SPARK: f32 = 0.06;

/// When it has come so far round: a little faster at first.
fn when(part: f32) -> f32 { LAP * (1.35 - (1.35f32 * 1.35 - 1.4 * part).max(0.).sqrt()) / 0.7 }
fn secs(s: f32) -> Duration { Duration::from_secs_f32(s.max(0.004)) }
/// Not seen, and there at the end of its time.
fn late(x: f32) -> f32 { ((x - 0.9) / 0.1).clamp(0., 1.) }
fn dies(x: f32) -> f32 { x.powi(5) }
fn glints(x: f32) -> f32 { let from = LAP / (LAP + GLINT); 1. - (1. - ((x - from) / (1. - from)).clamp(0., 1.)).powi(3) }

/// From so far along its side to so far, both 0 to 1 clockwise.
struct Piece { side: u8, from: f32, to: f32, comes: Moving, tail: Moving, spark: Moving }
pub struct Trace { pieces: Vec<Piece>, closes: Moving, glint: Moving }
impl Trace {
    pub fn round(of: Size<Pixels>) -> Rc<Trace> {
        let (w, h) = (f32::from(of.width).max(1.), f32::from(of.height).max(1.));
        let all = 2. * (w + h);
        let mut pieces = vec![];
        let mut gone = 0.;
        // Half of the top, the other three sides, and the other half of the top.
        for (side, long, from, to) in [(0, w, 0.5, 1.), (1, h, 0., 1.), (2, w, 0., 1.), (3, h, 0., 1.), (0, w, 0., 0.5)] {
            let many = (long * (to - from) / (all / 56.).max(6.)).ceil().max(1.);
            let step = (to - from) / many;
            for i in 0..many as usize {
                let (a, b) = (from + step * i as f32, from + step * (i + 1) as f32);
                let at = when((gone + long * (b - from)) / all);
                let goes = |tail: f32| Moving::new().fade(1., 0., secs(at + tail), dies);
                pieces.push(Piece { side, from: a, to: b, comes: Moving::new().fade(0., 1., secs(at), late), tail: goes(TAIL), spark: goes(SPARK) });
            }
            gone += long * (to - from);
        }
        Rc::new(Trace { pieces, closes: Moving::new().fade(0., 1., secs(LAP), late), glint: Moving::new().fade(1., 0., secs(LAP + GLINT), glints) })
    }
}

/// So much of a side as a box so wide, on whole pixels of the screen. The top and the foot have the corners.
fn part(b: Bounds<Pixels>, side: u8, from: f32, to: f32, wide: f32, scale: f32) -> Bounds<Pixels> {
    let whole = |v: f32| (v * scale).round() / scale;
    let (x, y, w, h) = (f32::from(b.origin.x), f32::from(b.origin.y), f32::from(b.size.width), f32::from(b.size.height));
    let half = wide / 2.;
    let along = side.is_multiple_of(2);
    let (start, long) = if along { (x, w) } else { (y, h) };
    let (from, to) = if side < 2 { (from, to) } else { (1. - to, 1. - from) };
    let out = if along { half } else { -half };
    let end = |f: f32| if f <= 0. { start - out } else if f >= 1. { start + long + out } else { start + long * f };
    let (a, z) = (whole(end(from)), whole(end(to)));
    let line = match side { 0 => y, 1 => x + w, 2 => y + h, _ => x };
    let (c, d) = (whole(line - half), whole(line + half));
    let (o, s) = if along { (point(px(a), px(c)), size(px(z - a), px(d - c))) } else { (point(px(c), px(a)), size(px(d - c), px(z - a))) };
    Bounds { origin: o, size: s }
}

/// Fills the box it goes round. `still`: the line as it stays.
pub fn trace(of: &Rc<Trace>, still: bool) -> impl IntoElement + use<> {
    let of = of.clone();
    canvas(|_, _, _| (), move |b, _, w, cx| {
        let scale = w.scale_factor();
        // A thin line is as thin on every screen: two pixels, or what they are on a bigger one.
        let thin = (1.7 * scale).round().max(1.) / scale;
        let edge = 1f32.max(1. / scale);
        let line = |w: &mut Window, p: &Piece, wide: f32, ink: Rgba| w.paint_quad(fill(part(b, p.side, p.from, p.to, wide, scale), ink));
        let over = still || cx.reduce_motion() || of.glint.done(cx);
        // Each colour all the way round before the next, or a side's shade lies over the gold of the corner before it.
        for (wide, ink) in [(thin + 6. * edge, 0xd9963229), (thin + 2. * edge, 0x0000008c), (thin, 0xc7a25aff)] {
            for p in &of.pieces { if over { line(w, p, wide, rgba(ink)) } else { w.with_moving(&p.comes, |w| line(w, p, wide, rgba(ink))) } }
        }
        if over { return }
        for p in &of.pieces {
            w.with_moving(&p.comes, |w| {
                w.with_moving(&of.glint, |w| line(w, p, thin, rgba(0xffeebe8c)));
                w.with_moving(&p.tail, |w| line(w, p, thin + edge, rgba(0xffe6b4cc)));
                w.with_moving(&p.spark, |w| {
                    let at = part(b, p.side, p.from, p.to, thin, scale);
                    let glow = |ink: u32, blur: f32, spread: f32| BoxShadow { color: rgba(ink).into(), offset: point(px(0.), px(0.)), blur_radius: px(blur), spread_radius: px(spread), inset: false };
                    w.paint_drop_shadows(at, Corners::all(px(3.)), &[glow(0xffc46099, 9., 3.), glow(0xfffae6e6, 3., 1.)]);
                });
            });
        }
        w.with_moving(&of.closes, |w| w.with_moving(&of.glint, |w| for p in &of.pieces { line(w, p, thin + 6. * edge, rgba(0xffb8484d)); line(w, p, thin, rgba(0xffeebe99)) }));
    }).absolute().top_0().left_0().size_full()
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Each piece begins where the last one ended, on the edge of the box, and comes after it.
    #[test]
    fn it_goes_all_the_way_round_without_a_gap() {
        let b = Bounds { origin: point(px(10.), px(20.)), size: size(px(141.), px(70.)) };
        let t = Trace::round(b.size);
        let mut whole = 0.;
        for two in t.pieces.windows(2) {
            assert!(two[0].comes.lasts() < two[1].comes.lasts());
            if two[0].side == two[1].side { assert_eq!(two[0].to, two[1].from) }
        }
        for p in &t.pieces { let r = part(b, p.side, p.from, p.to, 2., 1.); whole += f32::from(r.size.width).max(0.) * f32::from(r.size.height).max(0.) }
        // A line 2 wide: the box a pixel out on every side, without the one a pixel in.
        assert_eq!(whole, 143. * 72. - 139. * 68.);
        assert_eq!(t.pieces.last().map(|p| (p.side, p.to)), Some((0, 0.5)));
    }
}
