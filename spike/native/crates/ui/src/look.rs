//! What the player picked in Settings › Look, as the native windows wear it.
//!
//! Today's page keeps these in its own storage under "woke.…" (ui/ui-size.ts,
//! scale.ts, text-scale.ts, panel-opacity.ts, density.ts, app-colors.ts, ui-art.ts). The
//! app hands every value over as it is there; what can't be read counts as the
//! default, as on the page.
use crate::art::Set;
use crate::parts::look::{PANEL_2, PANEL_3};
use crate::theme::*;
use gpui::{App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, IntoElement, LayoutId, MouseMoveEvent, Palette, Pixels, RenderImage, Rgba, Styled as _, Window, Zoomed, recolored, zoomed};
use serde_json::Value;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use woke_base::num::half_up;

/// Everything, in percent.
pub const UI_SIZE: &str = "woke.uiSize";
/// The page's names for what is read here.
pub const KEYS: [&str; 9] = [UI_SIZE, "woke.uiScale", "woke.textScale", "woke.panelOpacity", "woke.panelSolidOnHover", "woke.density", "woke.appColors", ART[0], ART[1]];
/// The window art of each game, picked apart.
pub const ART: [&str; 2] = ["woke.uiArt", "woke.uiArt.poe2"];

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Colors { pub accent: Rgba, pub panel: Rgba, pub fg: Rgba }

#[derive(Clone, PartialEq, Debug)]
pub struct Look {
    /// Everything, in percent.
    pub ui_size: f32,
    /// The toolkit's panels; none follows the game window's height.
    pub panel_size: Option<f32>,
    pub text: f32,
    pub opacity: f32,
    pub solid_on_hover: bool,
    pub compact: bool,
    /// The dock's own.
    pub colors: Option<Colors>,
    /// The window art in PoE 1 and in PoE 2.
    pub art: [Set; 2],
}
impl Default for Look {
    fn default() -> Self { Look { ui_size: 100., panel_size: None, text: 100., opacity: 100., solid_on_hover: true, compact: false, colors: None, art: [Set::Poe1, Set::Poe2] } }
}

/// As JavaScript's Number() reads what these settings hold.
fn number(v: Option<&str>) -> Option<f64> {
    let v = v.filter(|v| !v.is_empty())?.trim();
    if v.is_empty() { return Some(0.) }
    v.parse::<f64>().ok().filter(|n| n.is_finite() && !v.to_ascii_lowercase().contains("inf"))
}
fn between(n: Option<f64>, least: f64, most: f64, step: f64, usual: f32) -> f32 { n.map_or(usual, |n| (half_up(n / step) * step).clamp(least, most) as f32) }

fn hex(v: &Value) -> Option<Rgba> {
    let h = v.as_str()?.strip_prefix('#').filter(|h| h.len() == 6 && h.bytes().all(|b| b.is_ascii_hexdigit()))?;
    u32::from_str_radix(h, 16).ok().map(c)
}
fn colors(v: Option<&str>) -> Option<Colors> {
    let v: Value = serde_json::from_str(v?).ok()?;
    Some(Colors { accent: hex(&v["accent"])?, panel: hex(&v["panel"])?, fg: hex(&v["fg"])? })
}

impl Look {
    /// `get`: what the page has under one of `KEYS`.
    pub fn read<'a>(get: impl Fn(&str) -> Option<&'a str>) -> Look {
        let n = |k: &str| number(get(k));
        Look {
            ui_size: between(n("woke.uiSize"), 70., 160., 5., 100.),
            panel_size: get("woke.uiScale").filter(|v| *v != "auto").and_then(|_| n("woke.uiScale")).map(|n| between(Some(n), 70., 160., 1., 100.)),
            text: between(n("woke.textScale"), 70., 150., 1., 100.),
            opacity: between(n("woke.panelOpacity"), 30., 100., 1., 100.),
            solid_on_hover: get("woke.panelSolidOnHover") != Some("0"),
            compact: get("woke.density") == Some("compact"),
            colors: colors(get("woke.appColors")),
            art: [(ART[0], Set::Poe1), (ART[1], Set::Poe2)].map(|(k, own)| match get(k) { Some("poe1") => Set::Poe1, Some("poe2") => Set::Poe2, _ => own }),
        }
    }
    /// For pictures: "woke.textScale=150 woke.density=compact", in `LOOK_SET`.
    pub fn from_env() -> Look {
        let set = std::env::var("LOOK_SET").unwrap_or_default();
        let all: Vec<(&str, &str)> = set.split_whitespace().filter_map(|w| w.split_once('=')).collect();
        Look::read(|k| all.iter().find(|a| a.0 == k).map(|a| a.1))
    }
    /// For pictures: what stands for the game behind a window, `LOOK_BEHIND` or `usual`.
    pub fn behind(usual: u32) -> Rgba { c(std::env::var("LOOK_BEHIND").ok().and_then(|s| u32::from_str_radix(&s, 16).ok()).unwrap_or(usual)) }
    /// How big the price check, its lists and the small cards are. `font`: the
    /// settings' "fontSize", which is "Price check window size".
    pub fn check_zoom(&self, font: f64) -> f32 {
        let font = if (10. ..=32.).contains(&font) { font as f32 } else { 16. };
        self.ui_size / 100. * font / 16.
    }
    /// The instant card and the circle on the checked item: UI size alone.
    pub fn ui_zoom(&self) -> f32 { self.ui_size / 100. }
    /// The icons over the game, the loot filter and its item card. Not the dock: today's toolbar has sizes of its own (tab-bar/TabBar.vue RAIL_ZOOM) and no data-w-panel. `height`: the game window's, in its own pixels.
    pub fn panel_zoom(&self, height: f32) -> f32 {
        let auto = || (half_up(f64::from(height) / 1080. * 100. / 5.) * 5.).clamp(70., 160.) as f32;
        self.panel_size.unwrap_or_else(auto) * self.ui_size / 10_000.
    }
    /// A table row's and a control's height, before the text size.
    pub fn row(&self) -> f32 { if self.compact { 24. } else { 28. } }
}

thread_local! { static NOW: RefCell<(Look, Option<Rc<Palette>>, Option<Rc<Palette>>)> = RefCell::default(); }

/// The look in use, on the drawing thread.
pub fn now() -> Look { NOW.with_borrow(|n| n.0.clone()) }
/// The art this game's windows wear.
pub fn art(poe2: bool) -> Set { NOW.with_borrow(|n| n.0.art[usize::from(poe2)]) }
thread_local! { static POE2: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
/// The game that is drawn for from here on. Who draws a whole window or the overlay says it first.
pub fn draws(poe2: bool) { POE2.set(poe2) }
/// The art of what is being drawn now, for a part that isn't told its game.
pub fn worn() -> Set { art(POE2.get()) }
/// A new pick of it, shown at once.
pub fn set_art(poe2: bool, art: Set, cx: &mut App) {
    let mut look = now();
    look.art[usize::from(poe2)] = art;
    set(look, cx);
}
/// The height of a table row, and of what stands in a window's toolbar (buttons, boxes, chips, switches
/// alike): "Row density" and the text size.
pub fn row_height() -> Pixels { NOW.with_borrow(|n| gpui::px(n.0.row() * n.0.text / 100.)) }

/// A box as high as its one line of text needs: `height` at the usual text size.
/// Text grows by itself; a box with a height of its own has to be told.
pub fn tall(height: f32) -> Pixels { gpui::px(height * gpui::text_scale()) }

/// A box as wide as its words need: `width` at the usual text size and below.
pub fn wide(width: f32) -> Pixels { gpui::px(width * widened()) }

/// How much wider than usual a column of words is.
pub fn widened() -> f32 { gpui::text_scale().max(1.) }

/// Every window is drawn anew with it.
pub fn set(look: Look, cx: &mut App) {
    if now() == look { return }
    gpui::set_text_scale(look.text / 100.);
    let fade = look.opacity / 100.;
    let see = (fade < 1.).then(|| Rc::new(Palette::new(surfaces(fade))));
    // Its own colours fade too.
    let frame = look.colors.map(|c| Rc::new(Palette::new(frame_colors(c, fade))));
    NOW.set((look, see, frame));
    cx.refresh_windows();
}

/// The shade on a window's floor, behind its words.
pub const VEIL: Rgba = ca(0x0a0806, 0.55);
/// The grounds that let the game through: --w-panel, --w-panel-2,
/// --w-panel-solid and their shades in the price check (theme.css, "Panel
/// opacity"). Wells, buttons, lines and text stay, and what opens over a window (`POPUP`).
const SURFACES: [Rgba; 7] = [VEIL, ca(0x0a0806, 0.96), PANEL_SOLID, c(0x1d1a16), c(0x1a1713), c(0x0f0d0a), ca(0x0a0806, 0.9)];
fn see_through(c: Rgba, a: f32) -> Rgba { Rgba { a: c.a * a, ..c } }
fn surfaces(fade: f32) -> Vec<(Rgba, Rgba)> { SURFACES.iter().map(|c| (*c, see_through(*c, fade))).collect() }

/// CSS's color-mix in sRGB, of two colours one can't see through.
pub fn mix(a: Rgba, pct: f32, b: Rgba) -> Rgba {
    let f = |a: f32, b: f32| a * pct / 100. + b * (1. - pct / 100.);
    Rgba { r: f(a.r, b.r), g: f(a.g, b.g), b: f(a.b, b.b), a: 1. }
}
/// ui/frame-colors.ts: today's names, by the colours the dock is written in.
fn frame_colors(own: Colors, fade: f32) -> Vec<(Rgba, Rgba)> {
    let (white, black) = (c(0xffffff), c(0));
    let Colors { accent, panel, fg } = own;
    let faded = |of: Rgba, pct: f32| see_through(of, pct / 100.);
    vec![
        (ACCENT, accent), (ACCENT_SOFT, faded(accent, 12.)), (LINE, faded(accent, 16.)), (LINE_SOFT, faded(accent, 7.)), (LINE_STRONG, faded(accent, 38.)),
        (ca(0x0a0806, 0.96), faded(panel, 94. * fade)), (PANEL_SOLID, faded(panel, 100. * fade)), (c(0x1d1a16), see_through(mix(panel, 92., white), fade)), (c(0x29241d), mix(panel, 85., white)),
        (FG, fg), (DIM, mix(fg, 65., panel)), (FAINT, mix(fg, 42., panel)),
        (FRAME, mix(accent, 45., panel)), (FRAME_HI, mix(accent, 75., panel)), (FRAME_LIT, mix(accent, 90., panel)),
        (GOLD, mix(accent, 45., fg)), (GOLD_HI, mix(accent, 65., white)), (BEVEL, mix(panel, 93., white)), (BEVEL_PRIMARY, mix(accent, 38., panel)),
        (PRESSED, mix(panel, 85., black)), (WELL, mix(panel, 55., black)), (WELL_LINE, mix(accent, 22., panel)),
        (CHIP_LINE, mix(accent, 30., panel)), (CHIP_GROUND, mix(panel, 80., black)), (CHIP_ON, mix(accent, 12., panel)),
        (GOLD_FADE, mix(accent, 55., panel)), (ROW_FADE, faded(accent, 30.)),
    ]
}

/// A window of the app at its size, letting the game through as picked.
pub fn window(zoom: f32, child: impl IntoElement) -> Surface { Surface { zoom, frame: false, panel: false, check: false, child: None, make: Some(child.into_any_element()), parts: 0..0 } }
/// A tool's window: quiet words are lighter on its stone floor than elsewhere, and what scrolls in it has the game's bar (poe-content.css).
pub fn panel(zoom: f32, child: impl IntoElement) -> Surface { Surface { panel: true, ..window(zoom, barred(child)) } }
/// The same for the app's own window, Settings: the player's own colours are its too.
pub fn own_panel(zoom: f32, child: impl IntoElement) -> Surface { Surface { frame: true, ..panel(zoom, child) } }
/// The price check and the lists beside it: stronger words and lines than elsewhere, as it's read in a hurry over the game (theme.css, "Warm stone").
pub fn check(zoom: f32, child: impl IntoElement) -> Surface { Surface { check: true, ..window(zoom, barred(child)) } }
/// The same for the dock, which also wears the player's own colours.
pub fn frame(zoom: f32, child: impl IntoElement) -> Surface { Surface { frame: true, ..window(zoom, child) } }

pub struct Surface { zoom: f32, frame: bool, panel: bool, check: bool, make: Option<gpui::AnyElement>, child: Option<Zoomed>, parts: std::ops::Range<usize> }
/// Dim and faint words in a window.
const QUIET: [(Rgba, Rgba); 2] = [(DIM, c(0xbcae95)), (FAINT, c(0x8d7e67))];
/// The price check's words, for a colour that is mixed with them.
pub const CHECK_FG: Rgba = c(0xf2ebde);
/// How strong the accent and the two trend colours are drawn as a ground, a line or a glow.
const TINTS: [f32; 11] = [0.04, 0.1, 0.12, 0.14, 0.3, 0.35, 0.45, 0.55, 0.6, 0.7, 0.75];
/// The colours the price check has of its own, by the ones it is written in.
fn check_colors(fade: f32) -> Vec<(Rgba, Rgba)> {
    let faded = |of: Rgba, a: f32| Rgba { a, ..of };
    let strong = [(ACCENT, c(0xe3b75f)), (FG, CHECK_FG), (DIM, c(0xbdb3a3)), (FAINT, c(0x958a7a)), (UP, c(0x7fcf90)), (DOWN, c(0xef8474))];
    let mut all = vec![
        (ACCENT_SOFT, ca(0xe3b75f, 0.14)), (LINE, c(0x40372a)), (LINE_SOFT, c(0x2b251c)), (LINE_STRONG, c(0x5a4c39)),
        (PANEL_SOLID, see_through(c(0x0f0d0a), fade)), (PANEL_2, see_through(c(0x1a1713), fade)), (PANEL_3, c(0x27221b)), (c(0x7fb2e5), c(0x93c1e4)),
        // What the parts shared with the tools' windows call dim and faint.
        (crate::parts::look::DIM, c(0xbdb3a3)), (crate::parts::look::FAINT, c(0x958a7a)),
    ];
    all.extend(strong);
    all.extend(strong.into_iter().flat_map(|(of, to)| TINTS.map(|a| (faded(of, a), faded(to, a)))).filter(|(of, _)| *of != ACCENT_SOFT));
    if fade < 1. { all.extend(surfaces(fade).into_iter().filter(|(of, _)| ![PANEL_SOLID, PANEL_2].contains(of))) }
    all
}
thread_local! { static CHECK: RefCell<Option<(f32, Rc<Palette>)>> = const { RefCell::new(None) }; }
thread_local! { /** A window's colours, by how much of the game they let through. */ static PANEL: RefCell<Option<(f32, Rc<Palette>)>> = const { RefCell::new(None) }; }

/// `child` with the game's bar on what scrolls in it, for what is a window but not drawn with [`panel`]: the price check, the search.
pub fn barred(child: impl IntoElement) -> gpui::Barred { gpui::with_scroll_bars(Rc::new(GameBars), child) }
/// The same with today's bar of a menu over a window, a dent with the thumb pressed in.
pub fn dented(child: impl IntoElement) -> gpui::Barred { gpui::with_scroll_bars(Rc::new(Dents), child) }
/// How wide a scroll bar is in a window, for what stands over a list and lines up with it.
pub const BAR: Pixels = gpui::px(14.);
/// The game's scroll bar: a worn track, and a thumb that lights up under the mouse.
struct GameBars;
impl gpui::ScrollBars for GameBars {
    fn width(&self) -> Pixels { BAR }
    fn paint(&self, bar: Bounds<Pixels>, thumb: Bounds<Pixels>, lit: bool, w: &mut Window) {
        let set = worn();
        if let Some(img) = set.get("scroll-track") { crate::art::column(w, &img, bar) }
        let piece = |name: &str| set.get(&format!("scroll-thumb-{name}{}", if lit { "-lit" } else { "" }));
        if let (Some(top), Some(mid), Some(foot)) = (piece("top"), piece("mid"), piece("bot")) { w.with_thumb(|w| crate::art::thumb(w, [&top, &mid, &foot], thumb)) }
    }
}
/// The bar of what isn't in a window (App.vue).
struct Dents;
impl gpui::ScrollBars for Dents {
    fn width(&self) -> Pixels { BAR }
    fn paint(&self, bar: Bounds<Pixels>, thumb: Bounds<Pixels>, _: bool, w: &mut Window) {
        let dent = |b, dark, w: &mut Window| w.paint_inset_shadows(b, gpui::Corners::default(), &[shadow(0., 0., 6., 0., ca(0, dark), true)]);
        dent(bar, 0.3, w);
        w.with_thumb(|w| dent(thumb, 0.5, w));
    }
}
impl Surface {
    fn palette(&self, solid: bool) -> Option<Rc<Palette>> {
        if self.check { return Some(CHECK.with_borrow_mut(|had| {
            let fade = if solid { 1. } else { now().opacity / 100. };
            // Tooltips belong to no window: they keep the usual colours.
            if had.as_ref().is_none_or(|h| h.0 != fade) { *had = Some((fade, Rc::new(Palette::new(check_colors(fade)).not_in_tooltips()))) }
            had.as_ref().expect("made").1.clone()
        })) }
        if self.panel { return Some(PANEL.with_borrow_mut(|had| {
            let fade = if solid { 1. } else { now().opacity / 100. };
            // Quiet words keep the shade they have on the stone, as poe-content.css has it.
            if self.frame && let Some(own) = now().colors {
                let mine = frame_colors(own, fade).into_iter().filter(|c| !QUIET.iter().any(|q| q.0 == c.0));
                // Tooltips hang over the window and keep the usual colours, as today.
                return Rc::new(Palette::new(QUIET.into_iter().chain(mine).chain((fade < 1.).then_some((VEIL, see_through(VEIL, fade))))).not_in_tooltips())
            }
            if had.as_ref().is_none_or(|h| h.0 != fade) { *had = Some((fade, Rc::new(Palette::new(QUIET.into_iter().chain(if fade < 1. { surfaces(fade) } else { vec![] }))))) }
            had.as_ref().expect("made").1.clone()
        })) }
        NOW.with_borrow(|(look, see, frame)| match (self.frame, look.colors, frame) {
            // Solid under the mouse, in its own colours.
            (true, Some(own), Some(_)) if solid && look.opacity < 100. => Some(Rc::new(Palette::new(frame_colors(own, 1.)))),
            (true, Some(_), Some(f)) => Some(f.clone()),
            _ => see.clone().filter(|_| !solid),
        })
    }
}
impl Element for Surface {
    type RequestLayoutState = ();
    type PrepaintState = ();
    fn id(&self) -> Option<ElementId> { None }
    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> { None }
    fn request_layout(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, w: &mut Window, cx: &mut App) -> (LayoutId, ()) {
        let mut child = recolored(None, zoomed(self.zoom, self.make.take().expect("laid out once")));
        let id = child.request_layout(None, None, w, cx).0;
        self.child = Some(child);
        (id, ())
    }
    fn prepaint(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, b: Bounds<Pixels>, _: &mut (), w: &mut Window, cx: &mut App) {
        let palette = self.palette(false);
        let child = self.child.as_mut().expect("laid out");
        child.set_palette(palette);
        let from = w.felt_parts();
        child.prepaint(None, None, b, &mut (), w, cx);
        self.parts = from..w.felt_parts();
    }
    fn paint(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, b: Bounds<Pixels>, _: &mut (), _: &mut (), w: &mut Window, cx: &mut App) {
        let look = now();
        // The dock's layer is the whole screen: only what feels the mouse counts as the panel.
        let ears = look.opacity < 100. && look.solid_on_hover;
        let solid = ears && w.mouse_over_parts(self.parts.clone(), false);
        let palette = self.palette(solid);
        let child = self.child.as_mut().expect("laid out");
        child.set_palette(palette);
        child.paint(None, None, b, &mut (), &mut (), w, cx);
        if !ears { return }
        let parts = self.parts.clone();
        w.on_mouse_event(move |_: &MouseMoveEvent, phase, w, _| if phase.capture() && w.mouse_over_parts(parts.clone(), true) != solid { w.refresh() });
    }
}

/// How strong "Darken the game" is, 0 to 1: its colour's own alpha (ui/see-through.ts).
pub fn darkness(css: &str) -> f32 {
    let css = css.trim().to_ascii_lowercase();
    if css.is_empty() || css == "transparent" { return 0. }
    let Some(inner) = css.strip_prefix("rgba(").or(css.strip_prefix("rgb(")).and_then(|v| v.strip_suffix(')')) else { return 1. };
    let parts: Vec<&str> = inner.split([' ', ',', '/']).filter(|p| !p.is_empty()).collect();
    let Some(a) = parts.get(3) else { return 1. };
    let a = match a.strip_suffix('%') { Some(p) => p.parse::<f64>().map(|p| p / 100.), None => a.parse() };
    a.map_or(1., |a| (half_up(a.clamp(0., 1.) * 100.) / 100.) as f32)
}
/// Where the darkened game is clear and how dark its edges are; none at 0.
fn stops(strength: f32) -> Option<[(f32, f32); 3]> {
    let shade = |a: f32| (half_up(f64::from(a) * 1000.) as f32 / 1000.).min(0.9);
    (strength > 0.).then(|| [(0.34, 0.), (0.68, shade(strength * 2.1)), (1., shade(strength * 4.1))])
}
/// The shade at a place, both from 0 to 1: clear around the middle, where the character is.
fn shade_at(stops: &[(f32, f32); 3], x: f32, y: f32) -> f32 {
    let t = ((x - 0.5) / 0.72).hypot((y - 0.52) / 0.72);
    let between = |a: (f32, f32), b: (f32, f32)| a.1 + (b.1 - a.1) * ((t - a.0) / (b.0 - a.0)).clamp(0., 1.);
    if t < stops[1].0 { between(stops[0], stops[1]) } else { between(stops[1], stops[2]) }
}

thread_local! { static SHADE: RefCell<Option<(f32, Arc<RenderImage>)>> = const { RefCell::new(None) }; }
/// The darkened game behind open windows, over all of its parent.
pub fn backdrop(strength: f32) -> Option<impl IntoElement> {
    const SIDE: u32 = 256;
    let stops = stops(strength)?;
    let picture = SHADE.with_borrow_mut(|kept| {
        if kept.as_ref().is_none_or(|k| k.0 != strength) {
            let at = |n: u32| (n as f32 + 0.5) / SIDE as f32;
            let pixels = image::RgbaImage::from_fn(SIDE, SIDE, |x, y| image::Rgba([0, 0, 0, (shade_at(&stops, at(x), at(y)) * 255.).round() as u8]));
            *kept = Some((strength, Arc::new(RenderImage::new(vec![image::Frame::new(pixels)]))));
        }
        kept.as_ref().expect("just made").1.clone()
    });
    Some(gpui::canvas(|_, _, _| (), move |b, _, w, _| { let _ = w.paint_image(b, b, Default::default(), picture, 0, false); }).absolute().top_0().left_0().size_full())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn read(all: &[(&str, &'static str)]) -> Look { Look::read(|k| all.iter().find(|a| a.0 == k).map(|a| a.1)) }

    #[test]
    fn nothing_stored_is_the_usual_look() {
        assert_eq!(read(&[]), Look::default());
        assert_eq!(read(&[("woke.uiSize", ""), ("woke.uiScale", "auto"), ("woke.textScale", "big"), ("woke.panelOpacity", "NaN"), ("woke.density", "x"), ("woke.appColors", "{}")]), Look::default());
    }
    #[test]
    fn sizes_are_kept_in_their_range() {
        let l = read(&[("woke.uiSize", "500"), ("woke.uiScale", "10"), ("woke.textScale", "151"), ("woke.panelOpacity", "3"), ("woke.panelSolidOnHover", "0"), ("woke.density", "compact")]);
        assert_eq!((l.ui_size, l.panel_size, l.text, l.opacity, l.solid_on_hover, l.row()), (160., Some(70.), 150., 30., false, 24.));
        assert_eq!(read(&[("woke.uiSize", "112.5")]).ui_size, 115., "steps of 5, halves up");
        assert_eq!(read(&[("woke.textScale", "102.5")]).text, 103.);
    }
    #[test]
    fn each_game_has_its_own_art() {
        assert_eq!(read(&[("woke.uiArt", "poe2")]).art, [Set::Poe2, Set::Poe2]);
        assert_eq!(read(&[("woke.uiArt.poe2", "poe1")]).art, [Set::Poe1, Set::Poe1]);
        assert_eq!(read(&[("woke.uiArt", "simple"), ("woke.uiArt.poe2", "")]).art, [Set::Poe1, Set::Poe2]);
    }
    #[test]
    fn zooms() {
        let l = Look::default();
        // scale.ts: 1080p, 1440p, 2160p.
        assert_eq!([1080., 1440., 2160., 600.].map(|h| l.panel_zoom(h)), [1., 1.35, 1.6, 0.7]);
        assert_eq!((l.check_zoom(16.), l.check_zoom(24.), l.check_zoom(0.)), (1., 1.5, 1.));
        let l = Look { ui_size: 150., panel_size: Some(80.), ..l };
        assert!((l.panel_zoom(1440.) - 1.2).abs() < 1e-6);
        assert_eq!(l.check_zoom(32.), 3.);
    }
    #[test]
    fn own_colours() {
        let l = read(&[("woke.appColors", r##"{"accent":"#4AA8F0","panel":"#0e131a","fg":"#e3eaf2"}"##)]);
        let own = l.colors.unwrap();
        assert_eq!(own.accent, c(0x4aa8f0));
        let all = frame_colors(own, 0.5);
        let of = |from: Rgba| all.iter().find(|a| a.0 == from).unwrap().1;
        assert_eq!(of(ACCENT), c(0x4aa8f0));
        assert_eq!(of(PANEL_SOLID).a, 0.5);
        // What opens over a window stays solid.
        for all in [&all, &surfaces(0.5)] { assert!(all.iter().all(|a| a.0 != POPUP && a.0 != TIP_BG)) }
        // color-mix(in srgb, #e3eaf2 65%, #0e131a)
        let dim = of(DIM);
        assert_eq!([dim.r, dim.g, dim.b].map(|v| (v * 255.).round()), [152., 159., 166.]);
        assert_eq!(read(&[("woke.appColors", r##"{"accent":"red","panel":"#0e131a","fg":"#e3eaf2"}"##)]).colors, None);
    }
    #[test]
    fn the_price_check_has_its_own_colours() {
        for fade in [1., 0.5] {
            let all = check_colors(fade);
            let of = |from: Rgba| all.iter().find(|a| a.0 == from).unwrap().1;
            assert_eq!([ACCENT, FG, DIM, LINE, PANEL_3].map(of), [0xe3b75f, 0xf2ebde, 0xbdb3a3, 0x40372a, 0x27221b].map(c));
            assert_eq!((of(ACCENT_SOFT), of(PANEL_SOLID)), (ca(0xe3b75f, 0.14), ca(0x0f0d0a, fade)));
            // One colour can't become two, whichever is met first.
            for (from, to) in &all { assert_eq!(of(*from), *to, "{from:?}") }
            assert!(all.iter().all(|a| a.0 != POPUP && a.0 != TIP_BG));
        }
    }
    #[test]
    fn the_backdrop_is_todays() {
        assert_eq!(stops(0.), None);
        assert_eq!(stops(0.15), Some([(0.34, 0.), (0.68, 0.315), (1., 0.615)]));
        assert_eq!(stops(0.6).unwrap()[2].1, 0.9);
        assert_eq!(["", "transparent", "rgba(255, 255, 255, 0)", "rgba(129, 139, 149, 0.15)", "rgb(0 0 0 / 30%)", "black", "rgb(1, 2, 3)"].map(darkness), [0., 0., 0., 0.15, 0.3, 1., 1.]);
        let s = stops(0.15).unwrap();
        assert_eq!(shade_at(&s, 0.5, 0.52), 0., "clear in the middle");
        assert!((shade_at(&s, 0., 0.) - 0.615).abs() < 0.01, "{}", shade_at(&s, 0., 0.));
    }
}
