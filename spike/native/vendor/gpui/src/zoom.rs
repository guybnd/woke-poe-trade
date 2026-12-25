//! Not in the published crate: a part of a window drawn bigger or smaller, as
//! the web's `zoom` does, and text drawn bigger or smaller everywhere.
//!
//! Inside `zoomed(1.5, part)` one pixel of the part is 1.5 of the window's.
//! The part never knows: sizes, places, the mouse, `viewport_size` and
//! `scale_factor` are all in its own pixels, while it is laid out, drawn and
//! while its listeners run. Popups and tooltips it opens are zoomed with it.
//! Text is rasterised at its real size, so it stays sharp.
use crate::fault::and_then_always;
use crate::{
    AnyElement, App, Background, Bounds, ContentMask, Element, ElementId, EntityId,
    GlobalElementId, Hitbox, Hsla, InspectorElementId, IntoElement, LayoutId, Pixels, ScaledPixels, Window, point,
};
use std::cell::Cell;
use std::ops::Range;
use std::rc::Rc;

thread_local! {
    static TEXT: Cell<f32> = const { Cell::new(1.) };
}

fn usable(factor: f32) -> f32 {
    if factor.is_finite() && factor > 0. { factor } else { 1. }
}

/// What text sizes and line heights are multiplied by. Boxes keep their size.
pub fn text_scale() -> f32 {
    TEXT.get()
}
/// Refresh the windows after this: what is drawn stays as it was until then.
pub fn set_text_scale(scale: f32) {
    TEXT.set(usable(scale));
}
pub(crate) fn with_text_scale<R>(scale: f32, f: impl FnOnce() -> R) -> R {
    let mut was = TEXT.replace(usable(scale));
    and_then_always(&mut was, |_| f(), |was| TEXT.set(*was))
}

impl Window {
    /// How many of the window's pixels one pixel is here.
    pub fn zoom(&self) -> f32 {
        self.zoom
    }

    /// Everything `f` does with the window is in pixels `zoom` times as big.
    pub(crate) fn with_zoom<R>(&mut self, zoom: f32, f: impl FnOnce(&mut Self) -> R) -> R {
        let zoom = usable(zoom);
        if zoom == 1. {
            return f(self);
        }
        let was = (self.scale_factor, self.zoom, self.mouse_position);
        self.scale_factor *= zoom;
        self.zoom *= zoom;
        self.mouse_position = self.mouse_position / zoom;
        let mask = self.content_mask_stack.last().map(|m| m.zoomed(1. / zoom));
        let offset = self.element_offset_stack.last().map(|o| *o / zoom);
        self.content_mask_stack.extend(mask);
        self.element_offset_stack.extend(offset);
        let depth = (
            self.content_mask_stack.len() - usize::from(mask.is_some()),
            self.element_offset_stack.len() - usize::from(offset.is_some()),
        );
        and_then_always(self, f, |this| {
            this.content_mask_stack.truncate(depth.0);
            this.element_offset_stack.truncate(depth.1);
            (this.scale_factor, this.zoom, this.mouse_position) = was;
        })
    }

    /// The same by the zoom something is drawn with, whatever it is here: for
    /// code outside a [`zoomed`] part that asks it something.
    pub fn at_zoom<R>(&mut self, zoom: f32, f: impl FnOnce(&mut Self) -> R) -> R {
        self.with_zoom(zoom / self.zoom, f)
    }

    /// How many parts that feel the mouse are placed in this frame so far.
    pub fn felt_parts(&self) -> usize {
        self.next_frame.hitboxes.len()
    }
    /// Whether the mouse is over one of those, by their count before and after
    /// some part was placed. `drawn`: of the frame on screen, for a listener.
    pub fn mouse_over_parts(&self, parts: Range<usize>, drawn: bool) -> bool {
        let frame = if drawn { &self.rendered_frame } else { &self.next_frame };
        let mouse = self.mouse_position * self.zoom;
        frame.hitboxes.get(parts).is_some_and(|all| {
            all.iter().any(|h| h.bounds.intersect(&h.content_mask.bounds).contains(&mouse))
        })
    }

    pub(crate) fn drawn_now(&self) -> Drawn {
        Drawn { zoom: self.zoom, text: text_scale(), palette: self.palette.clone() }
    }
    /// The same for a tooltip, without colours that aren't for tooltips.
    pub(crate) fn tooltip_drawn_now(&self) -> Drawn {
        let mut drawn = self.drawn_now();
        drawn.palette = drawn.palette.filter(|p| !p.not_in_tooltips);
        drawn
    }
    /// Draws what was put off as it would have been in its place.
    pub(crate) fn as_drawn<R>(&mut self, drawn: &Drawn, f: impl FnOnce(&mut Self) -> R) -> R {
        with_text_scale(drawn.text, || {
            self.with_palette(drawn.palette.clone(), |window| window.at_zoom(drawn.zoom, f))
        })
    }
    pub(crate) fn draw_as<R>(
        &mut self,
        view: EntityId,
        drawn: &Drawn,
        f: impl FnOnce(&mut Self) -> R,
    ) -> R {
        self.with_rendered_view(view, |window| window.as_drawn(drawn, f))
    }

    fn with_palette<R>(
        &mut self,
        palette: Option<Rc<Palette>>,
        f: impl FnOnce(&mut Self) -> R,
    ) -> R {
        let was = std::mem::replace(&mut self.palette, palette);
        and_then_always(self, f, |this| this.palette = was)
    }
    /// Whether the palette in use lets more through than the colours it replaces.
    pub(crate) fn sheer(&self) -> bool {
        self.palette.as_ref().is_some_and(|p| p.sheer)
    }
    /// `color` as it is drawn here, with the palette in use.
    pub fn painted(&self, color: Hsla) -> Hsla {
        self.palette.as_ref().map_or(color, |p| p.of(color))
    }
    /// What `f` paints, in the very colours it names.
    pub fn plain<R>(&mut self, f: impl FnOnce(&mut Self) -> R) -> R {
        self.with_palette(None, f)
    }
    /// What `f` paints, `opacity` as strong.
    pub fn faded<R>(&mut self, opacity: f32, f: impl FnOnce(&mut Self) -> R) -> R {
        self.with_element_opacity(Some(opacity), f)
    }
    pub(crate) fn painted_ground(&self, mut ground: Background) -> Background {
        if let Some(p) = &self.palette {
            ground.solid = p.of(ground.solid);
            for stop in &mut ground.colors {
                stop.color = p.of(stop.color);
            }
        }
        ground
    }

    pub(crate) fn unzoomed(&self, hitbox: &Hitbox) -> Hitbox {
        Hitbox {
            bounds: zoom_bounds(hitbox.bounds, self.zoom),
            content_mask: hitbox.content_mask.zoomed(self.zoom),
            ..hitbox.clone()
        }
    }
}

impl ContentMask<Pixels> {
    pub(crate) fn zoomed(&self, zoom: f32) -> Self {
        Self { bounds: zoom_bounds(self.bounds, zoom) }
    }
}
pub(crate) fn zoom_bounds(bounds: Bounds<Pixels>, zoom: f32) -> Bounds<Pixels> {
    Bounds { origin: bounds.origin * zoom, size: bounds.size.map(|v| v * zoom) }
}

/// `all` without `hole`: above it, below it, left and right of it.
pub(crate) fn around(hole: Bounds<ScaledPixels>, all: Bounds<ScaledPixels>) -> [Bounds<ScaledPixels>; 4] {
    let (o, e, a, z) = (hole.origin, hole.bottom_right(), all.origin, all.bottom_right());
    let (top, bottom) = (o.y.clamp(a.y, z.y), e.y.clamp(a.y, z.y));
    [
        Bounds::from_corners(a, point(z.x, top)),
        Bounds::from_corners(point(a.x, bottom), z),
        Bounds::from_corners(point(a.x, top), point(o.x.clamp(a.x, z.x), bottom)),
        Bounds::from_corners(point(e.x.clamp(a.x, z.x), top), point(z.x, bottom)),
    ]
}

/// Draws `child` at `zoom` times its size.
pub fn zoomed(zoom: f32, child: impl IntoElement) -> Zoomed {
    Zoomed { zoom: usable(zoom), text: None, palette: None, child: child.into_any_element() }
}

/// Draws `child` with its text at `scale` times its size, instead of the
/// scale set for all text.
pub fn with_text(scale: f32, child: impl IntoElement) -> Zoomed {
    Zoomed { zoom: 1., text: Some(scale), palette: None, child: child.into_any_element() }
}

/// Draws `child` with some colours changed for others. Pictures keep theirs.
pub fn recolored(palette: Option<Rc<Palette>>, child: impl IntoElement) -> Zoomed {
    Zoomed { zoom: 1., text: None, palette, child: child.into_any_element() }
}

/// Colours and what is drawn in their place. Only the very same colour is
/// changed, also in how see-through it is.
#[derive(Default)]
pub struct Palette {
    colors: Vec<([u32; 4], Hsla)>,
    sheer: bool,
    not_in_tooltips: bool,
}

impl Palette {
    /// The first of two for the same colour counts.
    pub fn new<A: Into<Hsla>, B: Into<Hsla>>(colors: impl IntoIterator<Item = (A, B)>) -> Self {
        let mut all: Vec<_> = colors.into_iter().map(|(a, b)| (bits(a.into()), b.into())).collect();
        all.sort_by_key(|c| c.0);
        all.dedup_by_key(|c| c.0);
        let sheer = all.iter().any(|(was, now)| now.a < f32::from_bits(was[3]));
        Self { colors: all, sheer, not_in_tooltips: false }
    }
    /// Leaves the tooltips of what is drawn with it in their very colours.
    pub fn not_in_tooltips(self) -> Self {
        Self { not_in_tooltips: true, ..self }
    }
    fn of(&self, color: Hsla) -> Hsla {
        let key = bits(color);
        self.colors.binary_search_by_key(&key, |c| c.0).map_or(color, |i| self.colors[i].1)
    }
}
fn bits(c: Hsla) -> [u32; 4] {
    [c.h, c.s, c.l, c.a].map(f32::to_bits)
}

/// How a part was drawn, for its popups and tooltips, which are drawn later.
#[derive(Clone)]
pub(crate) struct Drawn {
    pub zoom: f32,
    text: f32,
    palette: Option<Rc<Palette>>,
}

/// See [`zoomed`], [`with_text`] and [`recolored`].
pub struct Zoomed {
    zoom: f32,
    text: Option<f32>,
    palette: Option<Rc<Palette>>,
    child: AnyElement,
}

impl Zoomed {
    /// For a palette known only once the part has its place.
    pub fn set_palette(&mut self, palette: Option<Rc<Palette>>) {
        self.palette = palette;
    }

    fn run<R>(&mut self, window: &mut Window, f: impl FnOnce(&mut AnyElement, &mut Window) -> R) -> R {
        let child = &mut self.child;
        let palette = self.palette.clone().or_else(|| window.palette.clone());
        with_text_scale(self.text.unwrap_or_else(text_scale), || {
            window.with_palette(palette, |window| window.with_zoom(self.zoom, |window| f(child, window)))
        })
    }
}

impl Element for Zoomed {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        (self.run(window, |child, window| child.request_layout(window, cx)), ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.run(window, |child, window| {
            child.prepaint(window, cx);
        });
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut (),
        _prepaint: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.run(window, |child, window| child.paint(window, cx));
    }
}
