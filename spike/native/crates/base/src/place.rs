//! Where a window stands on the screen, and how far the mouse may take it.
//! Lengths are pixels of the screen it is on.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Screen { pub w: f64, pub h: f64 }
/// A window as it stands, or stood when a drag began.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Start { pub left: f64, pub top: f64, pub width: f64, pub height: f64 }

/// A drag moves a window once the mouse has gone this far.
pub const DRAG_FROM: f64 = 4.;

pub fn between(v: f64, lo: f64, hi: f64) -> f64 { v.min(hi).max(lo) }

/// How far a drag can take a window: a big one may hang off the screen, with
/// enough of it left to catch.
pub fn clamp_drag(start: Start, dx: f64, dy: f64, screen: Screen) -> (f64, f64) {
    const BIG: f64 = 0.5;
    const KEEP: f64 = 160.;
    let axis = |from: f64, size: f64, screen: f64, d: f64| {
        let room = screen - (from + size);
        let most = if size > screen * BIG { room.max(screen - KEEP - from).max(0.) } else { room.max(0.) };
        between(d, -from, most)
    };
    (axis(start.left, start.width, screen.w, dx), axis(start.top, start.height, screen.h, dy))
}

/// The edges a drag holds: -1 the left or top one, 1 the right or bottom one, 0 neither.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Sides { pub x: i8, pub y: i8 }

/// Sized by those edges; the ones across stay where they are.
pub fn stretched(s: Start, by: Sides, d: (f64, f64), least: (f64, f64), screen: Screen) -> Start {
    let axis = |side: i8, from: f64, long: f64, d: f64, least: f64, screen: f64| {
        if side == 0 { return (from, long) }
        let room = if side < 0 { from + long } else { screen - from };
        let to = (long + d * f64::from(side)).max(least.min(room)).min(room).round();
        (if side < 0 { from + long - to } else { from }, to)
    };
    let (left, width) = axis(by.x, s.left, s.width, d.0, least.0, screen.w);
    let (top, height) = axis(by.y, s.top, s.height, d.1, least.1, screen.h);
    Start { left, top, width, height }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_edge_across_stays() {
        const S: Screen = Screen { w: 2000., h: 1000. };
        let of = |x, y, dx, dy| { let p = stretched(Start { left: 500., top: 100., width: 1000., height: 800. }, Sides { x, y }, (dx, dy), (760., 420.), S); (p.left, p.top, p.width, p.height) };
        assert_eq!(of(-1, 0, -100., 50.), (400., 100., 1100., 800.));
        assert_eq!(of(0, -1, 9., 30.), (500., 130., 1000., 770.));
        assert_eq!(of(1, 1, 100., 9000.), (500., 100., 1100., 900.));
        // The least size and the screen's edge stop it.
        assert_eq!(of(-1, -1, 9000., 9000.), (740., 480., 760., 420.));
        assert_eq!(of(-1, -1, -9000., -9000.), (0., 0., 1500., 900.));
    }
}
