//! The mouse's cursors, as today's app has them (`--w-cur` in renderer's theme.css, turned on
//! everywhere by postcss-game-cursor.cjs): a dark arrow, a gold one that glows over what can be
//! clicked, the game's arrows to size and drag with. Text, move, help and the corners are Windows'.
//! The hands and the lens stand in for the browser's, which Windows hasn't got.
//!
//! The app hands `draw` to GPUI's Windows side (`vendor/gpui_platform_windows/src/cursors.rs`), so
//! every window has them by GPUI's own words: `cursor_pointer()` is the gold arrow. The gold line
//! round what the mouse is on goes with that word too (`vendor/gpui/src/outline.rs`).
use gpui::{CursorStyle, HitboxBehavior, IntoElement, RenderImage, Styled as _, canvas, px};
use resvg::{tiny_skia, usvg};
use std::sync::{Arc, Mutex};
use woke_base::sync::Anyway as _;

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
/// The gold lens over a price check's line while Ctrl is held. GPUI's word for a left edge.
const LENS: CursorStyle = CursorStyle::ResizeLeft;
/// Two ways across, over a number that is dragged: Ctrl makes no lens of it. GPUI's word for a column's edge.
pub const NUMBER: CursorStyle = CursorStyle::ResizeColumn;
/// The picture last given to `hold`. GPUI's word for a right edge.
const HELD: CursorStyle = CursorStyle::ResizeRight;

/// Laid in what a Ctrl + click searches alone: the lens over all of it while the key is held.
pub fn lens_with_ctrl() -> impl IntoElement {
    canvas(|to, w, _| w.insert_hitbox(to, HitboxBehavior::Normal), |_, over, w, _| w.set_cursor_style_with_ctrl(LENS, &over)).absolute().inset_0()
}

/// The widest picture that can be a cursor, as in a browser.
const WIDEST: u32 = 128;
#[derive(Default)]
struct Hand { /** Whose pictures were held so far: the place in here is a picture's number. */ known: Vec<String>, now: Option<(u32, Arc<RenderImage>)> }
static HAND: Mutex<Hand> = Mutex::new(Hand { known: vec![], now: None });

/// The mouse as this picture, over the whole window, while what this gives is drawn: Windows moves it,
/// so nothing is drawn for it. `name`: always the same for a picture. None: too big for a cursor.
pub fn hold(name: &str, picture: &Arc<RenderImage>) -> Option<impl IntoElement + use<>> {
    let size = picture.size(0);
    let side = size.width.0.max(size.height.0) as u32;
    if side == 0 || side > WIDEST { return None }
    let mut hand = HAND.lock().anyway();
    let n = hand.known.iter().position(|k| k == name).unwrap_or_else(|| { hand.known.push(name.to_owned()); hand.known.len() - 1 });
    hand.now = Some((n as u32 + 1, picture.clone()));
    Some(canvas(|_, _, _| (), |_, _, w, _| w.set_window_cursor_style(HELD)).absolute().size(px(0.)))
}
/// Which picture this kind shows now, by its number: only what is held changes.
pub fn which(style: CursorStyle) -> u32 {
    if style != HELD { return 0 }
    HAND.lock().anyway().now.as_ref().map_or(0, |n| n.0)
}
/// The held picture, its middle the spot that points.
fn held(scale: f32) -> Option<Picture> {
    let picture = HAND.lock().anyway().now.as_ref()?.1.clone();
    let (w, h) = (picture.size(0).width.0 as u32, picture.size(0).height.0 as u32);
    let mut from = tiny_skia::Pixmap::new(w, h)?;
    // GPUI's pictures are blue first.
    for (to, p) in from.pixels_mut().iter_mut().zip(picture.as_bytes(0)?.chunks_exact(4)) { *to = tiny_skia::ColorU8::from_rgba(p[2], p[1], p[0], p[3]).premultiply() }
    let side = (w.max(h) as f32 * scale).round();
    let mut map = tiny_skia::Pixmap::new(side as u32, side as u32)?;
    let scale = side / w.max(h) as f32;
    let at = tiny_skia::Transform::from_scale(scale, scale).post_translate((side - w as f32 * scale) / 2., (side - h as f32 * scale) / 2.);
    map.draw_pixmap(0, 0, from.as_ref(), &tiny_skia::PixmapPaint { quality: tiny_skia::FilterQuality::Bicubic, ..Default::default() }, at, None);
    Some(Picture { side: side as u32, hot: ((side / 2.) as u32, (side / 2.) as u32), rgba: straight(&map) })
}
fn straight(map: &tiny_skia::Pixmap) -> Vec<u8> { map.pixels().iter().flat_map(|p| { let c = p.demultiply(); [c.red(), c.green(), c.blue(), c.alpha()] }).collect() }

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
        LENS => (include_str!("cursors/lens.svg"), (12., 12.)),
        ResizeLeftRight | ResizeColumn => (include_str!("cursors/across.svg"), (16., 16.)),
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
    let scale = if scale.is_finite() { scale.clamp(1., 8.) } else { 1. };
    if style == HELD { return held(scale) }
    let (svg, hot) = drawing(style)?;
    let side = (SIDE * scale).round();
    let tree = usvg::Tree::from_str(svg, &usvg::Options::default()).ok()?;
    let mut map = tiny_skia::Pixmap::new(side as u32, side as u32)?;
    resvg::render(&tree, tiny_skia::Transform::from_scale(side / SIDE, side / SIDE), &mut map.as_mut());
    Some(Picture { side: side as u32, hot: ((hot.0 * scale).round() as u32, (hot.1 * scale).round() as u32), rgba: straight(&map) })
}

#[cfg(test)]
mod tests {
    use super::*;

    const DRAWN: [CursorStyle; 10] = [LENS, CursorStyle::Arrow, CursorStyle::PointingHand, ROW, CursorStyle::ResizeLeftRight, CursorStyle::ResizeUpDown, CursorStyle::OpenHand, CursorStyle::ClosedHand, CLOSER, FARTHER];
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
        let Ok(css) = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../renderer/src/web/woke/price-insight/poe-mode.css")) else { return };
        let svg = css.split_once("html.w-ctrl[data-woke-art]").unwrap().1.split_once("url(\"data:image/svg+xml,").unwrap().1;
        let (svg, rest) = svg.split_once("\")").unwrap();
        assert_eq!(drawing(LENS).unwrap().0.trim_end(), svg.replace("%3C", "<").replace("%3E", ">").replace("%23", "#"));
        assert!(rest.starts_with(" 12 12,"));
    }
}
