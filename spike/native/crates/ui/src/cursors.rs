//! The mouse's cursors, as today's app has them (`--w-cur` in renderer's theme.css, turned on
//! everywhere by postcss-game-cursor.cjs): a dark arrow, a gold one that glows over what can be
//! clicked, the game's arrows to size and drag with. Text, move, help and the corners are Windows'.
//! The hands and the lens stand in for the browser's, which Windows hasn't got.
//!
//! The app hands `draw` to GPUI's Windows side (`vendor/gpui_platform_windows/src/cursors.rs`), so
//! every window has them by GPUI's own words: `cursor_pointer()` is the gold arrow. The gold line
//! round what the mouse is on goes with that word too (`vendor/gpui/src/outline.rs`).
use gpui::CursorStyle;
use resvg::{tiny_skia, usvg};

/// The gold arrow without the line round it: a whole row of a list, a tick, a picture. Today only
/// what is a button there has the line. GPUI's word for a link being dragged, which we never do.
pub const ROW: CursorStyle = CursorStyle::DragLink;
/// Windows' four arrows, for what is moved by it. GPUI's word for a copy being dragged.
pub const MOVE: CursorStyle = CursorStyle::DragCopy;
/// Windows' arrow with a "?", over what only explains itself. GPUI's word for a menu.
pub const HELP: CursorStyle = CursorStyle::ContextualMenu;
/// A lens with a plus: a click shows it bigger. GPUI's word for text from top to bottom.
pub const CLOSER: CursorStyle = CursorStyle::IBeamCursorForVerticalLayout;
/// The same with a minus. GPUI's word for a place nothing can be dropped on.
pub const FARTHER: CursorStyle = CursorStyle::OperationNotAllowed;

/// One drawn: `side` pixels wide and high, `hot` the one that points, straight alpha.
pub struct Picture { pub side: u32, pub hot: (u32, u32), pub rgba: Vec<u8> }

/// How wide they are at 100 %.
const SIDE: f32 = 32.;

/// Its drawing and the spot that points, at 100 %. None: Windows' own.
fn drawing(style: CursorStyle) -> Option<(&'static str, (f32, f32))> {
    use CursorStyle::*;
    Some(match style {
        Arrow => (include_str!("cursors/arrow.svg"), (2., 2.)),
        PointingHand | ROW => (include_str!("cursors/hand.svg"), (4., 4.)),
        ResizeLeft | ResizeRight | ResizeLeftRight | ResizeColumn => (include_str!("cursors/across.svg"), (16., 16.)),
        ResizeUp | ResizeDown | ResizeUpDown | ResizeRow => (include_str!("cursors/down.svg"), (16., 16.)),
        OpenHand => (include_str!("cursors/open.svg"), (16., 16.)),
        ClosedHand => (include_str!("cursors/closed.svg"), (16., 16.)),
        CLOSER => (include_str!("cursors/closer.svg"), (14., 14.)),
        FARTHER => (include_str!("cursors/farther.svg"), (14., 14.)),
        _ => return None,
    })
}
/// At a display's scale, 1.5 for 150 %: drawn at that size, not stretched to it.
pub fn draw(style: CursorStyle, scale: f32) -> Option<Picture> {
    let (svg, hot) = drawing(style)?;
    let scale = if scale.is_finite() { scale.clamp(1., 8.) } else { 1. };
    let side = (SIDE * scale).round();
    let tree = usvg::Tree::from_str(svg, &usvg::Options::default()).ok()?;
    let mut map = tiny_skia::Pixmap::new(side as u32, side as u32)?;
    resvg::render(&tree, tiny_skia::Transform::from_scale(side / SIDE, side / SIDE), &mut map.as_mut());
    let rgba = map.pixels().iter().flat_map(|p| { let c = p.demultiply(); [c.red(), c.green(), c.blue(), c.alpha()] }).collect();
    Some(Picture { side: side as u32, hot: ((hot.0 * scale).round() as u32, (hot.1 * scale).round() as u32), rgba })
}

#[cfg(test)]
mod tests {
    use super::*;

    const DRAWN: [CursorStyle; 9] = [CursorStyle::Arrow, CursorStyle::PointingHand, ROW, CursorStyle::ResizeLeftRight, CursorStyle::ResizeUpDown, CursorStyle::OpenHand, CursorStyle::ClosedHand, CLOSER, FARTHER];
    const SCALES: [f32; 7] = [1., 1.25, 1.5, 1.75, 2., 2.5, 3.];

    #[test]
    fn each_is_drawn_at_the_size_of_the_display() {
        for style in DRAWN { for scale in SCALES {
            let p = draw(style, scale).unwrap();
            assert_eq!(p.side, (32. * scale) as u32, "{style:?} at {scale}");
            assert_eq!(p.rgba.len(), (p.side * p.side * 4) as usize);
            let alpha = |x: u32, y: u32| p.rgba[((y * p.side + x) * 4 + 3) as usize];
            // What points is part of the drawing, and it fills a good part of its square.
            let lit = p.rgba.chunks(4).filter(|c| c[3] > 200).count() as f32 / (p.side * p.side) as f32;
            assert!(alpha(p.hot.0, p.hot.1) > 100, "{style:?} at {scale}: points with nothing");
            assert!((0.12..0.6).contains(&lit), "{style:?} at {scale}: {lit} of it drawn");
        } }
    }
    /// The colours of each, by its middle: none is Windows' white arrow, and the two arrows differ.
    #[test]
    fn dark_over_nothing_and_gold_over_what_can_be_clicked() {
        let at = |style, x: u32, y: u32| { let p = draw(style, 1.).unwrap(); let i = ((y * p.side + x) * 4) as usize; (p.rgba[i], p.rgba[i + 1], p.rgba[i + 2], p.rgba[i + 3]) };
        let (r, g, b, a) = at(CursorStyle::Arrow, 9, 17);
        assert!(a == 255 && r < 90 && g < 90 && b < 90, "{:?}", (r, g, b, a));
        let (r, g, b, a) = at(CursorStyle::PointingHand, 11, 19);
        assert!(a == 255 && r > 180 && g > 130 && b < 170, "{:?}", (r, g, b, a));
        let glow = at(CursorStyle::PointingHand, 1, 10);
        assert!(glow.3 > 0 && glow.3 < 200 && glow.0 > 200, "no glow: {glow:?}");
        let (r, g, b, _) = at(CursorStyle::ResizeLeftRight, 16, 16);
        assert_eq!((r, g, b), (0xc9, 0xa4, 0x5a));
    }
    #[test]
    fn text_move_help_and_the_corners_are_windows_own() {
        for style in [CursorStyle::IBeam, MOVE, HELP, CursorStyle::Crosshair, CursorStyle::ResizeUpLeftDownRight, CursorStyle::ResizeUpRightDownLeft] {
            assert!(draw(style, 1.).is_none(), "{style:?}");
        }
    }
    /// The same drawings as today's app, to the letter, while its source is beside this one.
    #[test]
    fn they_are_todays() {
        let Ok(css) = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../renderer/src/web/woke/ui/theme.css")) else { return };
        for (name, style) in [("--w-cur", CursorStyle::Arrow), ("--w-cur-hand", CursorStyle::PointingHand), ("--w-cur-ew", CursorStyle::ResizeLeftRight), ("--w-cur-ns", CursorStyle::ResizeUpDown)] {
            let line = css.lines().find_map(|l| l.trim().strip_prefix(name)?.strip_prefix(": url(\"data:image/svg+xml,")).unwrap();
            let (svg, rest) = line.split_once("\")").unwrap();
            let svg = svg.replace("%3C", "<").replace("%3E", ">").replace("%23", "#").replace("%25", "%");
            let (ours, hot) = drawing(style).unwrap();
            assert_eq!(ours.trim_end(), svg, "{name}");
            assert!(rest.trim_start().starts_with(&format!("{} {},", hot.0, hot.1)), "{name}: {rest}");
        }
    }
}
