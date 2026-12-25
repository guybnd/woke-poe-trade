//! A passive tree you move about in, in the game's own art: the builds window's and the atlas's
//! (tree-canvas.ts and the canvas of AtlasTree.vue). The picture is made on another thread
//! (paint.rs): dragging moves it, the wheel stretches it, and the window never waits for the next
//! one. What is shown, the rings on it and what a passive's tooltip says are the owner's.
use crate::map::Map;
use crate::paint::{GROUND, Kept, paint};
use crate::passives::{Area, Node, View, node_at};
use gpui::{AnyElement, App, Bounds, Context, CursorStyle, Div, EventEmitter, FocusHandle, Focusable, IntoElement, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point, Render, RenderImage, Rgba, ScrollEvent, Stateful, Window, canvas, div, prelude::*, px, size};
use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;
use woke_ui::parts::look::*;
use woke_ui::places::Placed as _;

/// The picture reaches this far past each edge, so a drag doesn't run off it.
const EDGE: f64 = 320.;
/// A wheel's notch.
const NOTCH: f64 = 1.2;
/// How close to a passive the mouse must be, however small it's drawn.
const REACH: f64 = 14.;
/// A press that moves less is a click.
const STILL: f32 = 5.;
/// Closer than this, one asked for by name can be read.
const NEAR: f64 = 0.25;

/// The picture that's shown, and the look it was made for.
struct Picture { image: Arc<RenderImage>, view: View, at: Look }
#[derive(Clone, Copy, PartialEq)]
struct Look { /** The map's own number. */ of: usize, held: Option<u8>, size: (f64, f64), px: f64 }
struct Pan { from: Point<Pixels>, view: View, moved: bool }
/// Round a passive, so much outside of its art.
#[derive(Clone, PartialEq)]
pub struct Ring { pub id: u64, pub ink: Rgba, pub grow: f64, pub width: f32, /** In dashes. */ pub dashed: bool }
/// Gives what stands for a passive under the mouse its tooltip.
pub type Dress = Rc<dyn Fn(Stateful<Div>, &Arc<Node>, &mut App) -> AnyElement>;
pub enum Did { /** Another passive is under the mouse, or none. */ Hovered, /** One was clicked, there on the screen. */ Clicked(Arc<Node>, Point<Pixels>) }

pub struct Board {
    /// The furthest and the closest.
    zoom: (f64, f64),
    /// A click does something, so two of them on a passive don't fit the tree.
    clicks: bool,
    dress: Dress,
    map: Option<Arc<Map>>,
    area: Area,
    held: Option<u8>,
    /// How many it was given: a picture is of one of them.
    maps: usize,
    rings: Vec<Ring>,
    /// One asked for before there was room to show it in.
    wanted: Option<u64>,
    /// In points of the screen.
    size: (f64, f64),
    px: f64,
    view: Option<View>,
    hovered: Option<Arc<Node>>,
    pan: Option<Pan>,
    art: Arc<Kept>,
    ground: Option<Arc<RenderImage>>,
    picture: Option<Picture>,
    painting: bool,
    focus: FocusHandle,
}
impl EventEmitter<Did> for Board {}
impl Focusable for Board { fn focus_handle(&self, _: &App) -> FocusHandle { self.focus.clone() } }

impl Board {
    pub fn new(zoom: (f64, f64), clicks: bool, art: Arc<Kept>, dress: Dress, cx: &mut Context<Self>) -> Board {
        cx.on_release(|this, cx| for i in this.picture.take().map(|p| p.image).into_iter().chain(this.ground.take()) { cx.drop_image(i, None) }).detach();
        Board {
            zoom, clicks, dress, map: None, area: Area { x: 0., y: 0., w: 1., h: 1. }, held: None, maps: 0, rings: vec![], wanted: None, size: (0., 0.), px: 1., view: None, hovered: None, pan: None, art, ground: None, picture: None, painting: false, focus: cx.focus_handle(),
        }
    }
    /// `area`: what fitting it shows. `held`: the weapon set whose passives aren't faint.
    pub fn show(&mut self, map: Arc<Map>, area: Area, held: Option<u8>, cx: &mut Context<Self>) {
        // Another league's tree has another league's pictures.
        if self.map.as_ref().is_some_and(|m| !Arc::ptr_eq(&m.p, &map.p)) { self.hovered = None; if let Some(g) = self.ground.take() { cx.drop_image(g, None) } }
        (self.map, self.area, self.held) = (Some(map), area, held);
        self.maps += 1;
        self.paint(cx);
        cx.notify()
    }
    pub fn ring(&mut self, rings: Vec<Ring>, cx: &mut Context<Self>) { if self.rings != rings { self.rings = rings; cx.notify() } }
    /// The next one that's shown is fitted.
    pub fn refit(&mut self) { self.view = None }
    pub fn hovered(&self) -> Option<&Arc<Node>> { self.hovered.as_ref() }
    pub fn let_go(&mut self, cx: &mut Context<Self>) { if self.hovered.take().is_some() { cx.emit(Did::Hovered); cx.notify() } }
    fn look(&self) -> Look { Look { of: self.maps, held: self.held, size: self.size, px: self.px } }
    fn clamp(&self, z: f64) -> f64 { z.clamp(self.zoom.0, self.zoom.1) }
    pub fn fit(&mut self, cx: &mut Context<Self>) {
        let ((w, h), a) = (self.size, &self.area);
        if self.map.is_none() || w <= 0. || h <= 0. { return }
        let z = self.clamp((w / a.w).min(h / a.h));
        self.view = Some(View { zoom: z, ox: w / 2. - (a.x + a.w / 2.) * z, oy: h / 2. - (a.y + a.h / 2.) * z });
        self.paint(cx);
        cx.notify()
    }
    /// In the middle, close enough to read. Before it was ever drawn: as soon as it is.
    pub fn look_at(&mut self, id: u64, cx: &mut Context<Self>) {
        let (Some(m), (w, h)) = (&self.map, self.size) else { self.wanted = Some(id); return };
        if w <= 0. || h <= 0. { self.wanted = Some(id); return }
        let Some(n) = m.nodes.get(&id) else { return };
        let zoom = self.clamp(self.view.map_or(0., |v| v.zoom).max(NEAR * self.px));
        self.view = Some(View { zoom, ox: w / 2. - n.x * zoom, oy: h / 2. - n.y * zoom });
        self.paint(cx);
        cx.notify()
    }
    /// Its place on the screen, as it was laid out.
    fn sized(&mut self, b: Bounds<Pixels>, px: f64, cx: &mut Context<Self>) {
        let now = (f64::from(b.size.width) * px, f64::from(b.size.height) * px);
        if (now, px) != (self.size, self.px) {
            // The same spot stays in the middle.
            let (was, scale) = (self.size, px / self.px);
            (self.size, self.px) = (now, px);
            if let Some(v) = &mut self.view { *v = View { zoom: v.zoom * scale, ox: now.0 / 2. - (was.0 / 2. - v.ox) * scale, oy: now.1 / 2. - (was.1 / 2. - v.oy) * scale } }
        }
        if self.view.is_none() { self.fit(cx) } else { self.paint(cx) }
        if self.view.is_some() && let Some(id) = self.wanted.take() { self.look_at(id, cx) }
    }
    /// Has a picture made if the one there is isn't of what's shown.
    fn paint(&mut self, cx: &mut Context<Self>) {
        let (Some(v), Some(m)) = (self.view, &self.map) else { return };
        let look = self.look();
        let ready = self.picture.as_ref().is_some_and(|p| p.at == look && p.view.zoom == v.zoom && (p.view.ox - EDGE - v.ox).abs() < EDGE / 2. && (p.view.oy - EDGE - v.oy).abs() < EDGE / 2.);
        if ready || self.painting || self.size.0 < 1. { return }
        self.painting = true;
        let (m, art) = (m.clone(), self.art.clone());
        // The first is of what shows alone, so it's there sooner; the room round it comes with the next.
        let edge = if self.picture.is_some() { EDGE } else { 0. };
        let view = View { zoom: v.zoom, ox: (v.ox + edge).round(), oy: (v.oy + edge).round() };
        let made = cx.background_executor().spawn(async move {
            let size = ((look.size.0 + 2. * edge) as u32, (look.size.1 + 2. * edge) as u32);
            art.with(&m.p, woke_ui::art::fetched, |art| (paint(&m, art, view, size, look.px, look.held), art.ground.clone()))
        });
        cx.spawn(async move |this, cx| {
            let (made, ground) = made.await;
            let image = |i| Arc::new(RenderImage::new(vec![image::Frame::new(i)]));
            let _ = this.update(cx, |this, cx| {
                this.painting = false;
                if this.ground.is_none() { this.ground = ground }
                if let Some(i) = made && let Some(old) = this.picture.replace(Picture { image: image(i), view, at: look }) { cx.drop_image(old.image, None) }
                // It may have been moved on meanwhile.
                this.paint(cx);
                cx.notify()
            });
        }).detach();
    }
    fn point(&self, p: Point<Pixels>, b: Bounds<Pixels>) -> (f64, f64) { (f64::from(p.x - b.left()) * self.px, f64::from(p.y - b.top()) * self.px) }
    /// How big a passive is for the mouse. While a picture is being made its art's sizes are taken: the passive's own will do.
    fn reach(&self, m: &Map) -> impl Fn(&Node) -> f64 {
        move |n| self.art.reach(m, n).unwrap_or_else(|| n.radius(m.p.poe2) * if n.placed { m.scale } else { 1. })
    }
    fn hover(&mut self, p: Point<Pixels>, b: Bounds<Pixels>, w: &mut Window, cx: &mut Context<Self>) {
        let (Some(v), Some(m)) = (self.view, self.map.clone()) else { return };
        if self.pan.is_some() { return }
        let (x, y) = self.point(p, b);
        let now = if b.contains(&p) { node_at(m.nodes.values(), x, y, v, REACH * self.px, self.reach(&m)).cloned() } else { None };
        if now.as_ref().map(|n| n.id) == self.hovered.as_ref().map(|n| n.id) { return }
        self.hovered = now;
        cx.emit(Did::Hovered);
        cx.notify();
        // What stands for it is there from the next frame on: a mouse that rests by then hasn't met it.
        if self.hovered.is_some() { w.on_next_frame(|w, _| w.on_next_frame(|w, cx| { let e = MouseMoveEvent { position: w.mouse_position(), pressed_button: None, modifiers: w.modifiers() }; w.dispatch_event(gpui::PlatformInput::MouseMove(e), cx); })) }
    }
    fn wheel(&mut self, e: &ScrollEvent, b: Bounds<Pixels>, w: &mut Window, cx: &mut Context<Self>) {
        let by = f32::from(e.delta.pixel_delta(px(20.)).y);
        let Some(v) = self.view.filter(|_| by != 0. && self.pan.is_none()) else { return };
        let (x, y) = self.point(e.position, b);
        let zoom = self.clamp(v.zoom * if by > 0. { NOTCH } else { 1. / NOTCH });
        let k = zoom / v.zoom;
        self.view = Some(View { zoom, ox: x - (x - v.ox) * k, oy: y - (y - v.oy) * k });
        self.paint(cx);
        self.hover(e.position, b, w, cx);
        cx.notify()
    }
    fn dragged(&mut self, e: &MouseMoveEvent, cx: &mut Context<Self>) {
        let Some(p) = &mut self.pan else { return };
        // Let go somewhere that never told.
        if e.pressed_button != Some(MouseButton::Left) { self.pan = None; return cx.notify() }
        let by = e.position - p.from;
        if !p.moved && f32::from(by.x).abs() + f32::from(by.y).abs() < STILL { return }
        p.moved = true;
        self.view = Some(View { ox: p.view.ox + f64::from(by.x) * self.px, oy: p.view.oy + f64::from(by.y) * self.px, ..p.view });
        self.let_go(cx);
        self.paint(cx);
        cx.notify()
    }
    fn released(&mut self, at: Point<Pixels>, cx: &mut Context<Self>) {
        let Some(p) = self.pan.take() else { return };
        if !p.moved && let Some(n) = &self.hovered { cx.emit(Did::Clicked(n.clone(), at)) }
        cx.notify()
    }
    fn pressed(&mut self, e: &MouseDownEvent, cx: &mut Context<Self>) {
        if e.click_count == 2 && !(self.clicks && self.hovered.is_some()) { self.fit(cx) }
        else if let Some(view) = self.view { self.pan = Some(Pan { from: e.position, view, moved: false }); cx.notify() }
    }
}
impl Render for Board {
    /// The last picture where it belongs now, and rings on it.
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (me, bounds) = (cx.entity(), Rc::new(Cell::new(Bounds::default())));
        let (laid, seen, wheeled, pressed) = (bounds.clone(), bounds.clone(), bounds, me.clone());
        let v = self.view;
        let last = self.picture.as_ref().zip(v).map(|(p, v)| { let k = v.zoom / p.view.zoom; (p.image.clone(), (v.ox - p.view.ox * k, v.oy - p.view.oy * k), k) });
        let (ground, scale) = (self.ground.clone(), self.px);
        let mut rings: Vec<(f64, f64, f64, Rgba, f32, bool)> = vec![];
        if let Some((v, m)) = v.zip(self.map.as_ref()) {
            let reach = self.reach(m);
            let mut ring = |n: &Node, r: &Ring| {
                let long = reach(n);
                if long > 0. { rings.push(((n.x * v.zoom + v.ox) / scale, (n.y * v.zoom + v.oy) / scale, (long * v.zoom / scale).max(if m.p.poe2 { 3. } else { 0. }) + r.grow, r.ink, r.width, r.dashed)) }
            };
            for r in &self.rings { if let Some(n) = m.nodes.get(&r.id) { ring(n, r) } }
            if let Some(n) = &self.hovered { ring(n, &Ring { id: n.id, ink: FG, grow: if m.p.poe2 { 2. } else { 4. }, width: 2., dashed: false }) }
        }
        let (held, moving) = (self.pan.is_some(), self.pan.as_ref().is_some_and(|p| p.moved));
        let draw = canvas(move |b, w, cx| { laid.set(b); let px = f64::from(w.scale_factor()); me.update(cx, |t, cx| t.sized(b, px, cx)); me }, move |b, me, w, _| {
            if let Some(g) = &ground { let s = g.size(0); woke_ui::art::tile(w, g, b, (s.width.0 as f32 / scale as f32, s.height.0 as f32 / scale as f32), (0., 0.)) }
            if let Some((image, (x, y), k)) = &last {
                let s = image.size(0);
                let long = |n: i32| px((f64::from(n) * k / scale) as f32);
                woke_ui::art::whole(w, image, Bounds { origin: b.origin + gpui::point(px((x / scale) as f32), px((y / scale) as f32)), size: size(long(s.width.0), long(s.height.0)) });
            }
            for (x, y, r, c, width, dashed) in &rings {
                let r = *r as f32 + width / 2.;
                let at = Bounds { origin: b.origin + gpui::point(px(*x as f32 - r), px(*y as f32 - r)), size: size(px(2. * r), px(2. * r)) };
                let line = if *dashed { gpui::BorderStyle::Dashed } else { gpui::BorderStyle::Solid };
                if at.intersects(&b) { w.paint_quad(gpui::outline(at, *c, line).corner_radii(px(r)).border_widths(px(*width))) }
            }
            // Heard outside of it too, so letting go there ends the drag.
            if held {
                let to = me.clone();
                w.on_mouse_event(move |e: &MouseMoveEvent, phase, _, cx| if phase.bubble() { to.update(cx, |t, cx| t.dragged(e, cx)) });
                w.on_mouse_event(move |e: &MouseUpEvent, phase, _, cx| if phase.bubble() { me.update(cx, |t, cx| t.released(e.position, cx)) });
            }
        });
        let here = self.hovered.clone().zip(v).filter(|_| !moving).map(|(n, v)| {
            // A thing of its own under the mouse for each passive, so each has its own tooltip.
            let (x, y) = ((n.x * v.zoom + v.ox) / scale, (n.y * v.zoom + v.oy) / scale);
            let r = REACH.max(n.radius(self.map.as_ref().is_some_and(|m| m.p.poe2)) * v.zoom / scale) as f32 + 4.;
            let d = div().placed(("tree-node", n.id as usize)).absolute().left(px(x as f32 - r)).top(px(y as f32 - r)).size(px(2. * r)).tooltip_show_delay(Duration::ZERO);
            (self.dress.clone())(d, &n, cx)
        });
        div().placed("tree-map").track_focus(&self.focus).relative().size_full().min_w_0().overflow_hidden().bg(gpui::rgb(GROUND)).cursor(if moving { CursorStyle::ClosedHand } else if self.hovered.is_some() { CursorStyle::PointingHand } else { CursorStyle::OpenHand })
            .child(draw.absolute().size_full()).children(here)
            .on_mouse_move(cx.listener(move |this, e: &MouseMoveEvent, w, cx| this.hover(e.position, seen.get(), w, cx)))
            .on_hover(cx.listener(|this, over: &bool, _, cx| if !over { this.let_go(cx) }))
            .on_scroll(cx.listener(move |this, e: &ScrollEvent, w, cx| { cx.stop_propagation(); this.wheel(e, wheeled.get(), w, cx) }))
            .on_mouse_down(MouseButton::Left, move |e: &MouseDownEvent, w, cx| {
                w.prevent_default();
                cx.stop_propagation();
                pressed.update(cx, |t, cx| { w.focus(&t.focus, cx); t.pressed(e, cx) })
            })
    }
}
