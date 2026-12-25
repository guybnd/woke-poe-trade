//! The passives around one socket, drawn as the game does, with the ones a seed changes circled in the colour of the
//! stat each gets (RingView.vue). The picture is made on another thread, once for a socket and a build: moving over the
//! seeds only moves the circles.
use crate::timeless_view::{Card, RING};
use gpui::{AnyElement, Bounds, Context, EventEmitter, IntoElement, MouseMoveEvent, Pixels, Point, Render, RenderImage, Window, canvas, div, point, prelude::*, px, size};
use std::cell::Cell;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;
use woke_builds::map::Map;
use woke_builds::paint::{GROUND, Kept, icons, paint};
use woke_builds::passives::{Node, Passives, View, node_at};
use woke_panel::mod_tip;
use woke_pob::parse::Tree;
use woke_ui::parts::draw::stroke;
use woke_ui::parts::look::*;
use woke_ui::places::Placed as _;

/// What is drawn: the same again draws nothing anew.
#[derive(Clone)]
pub struct Scene {
    pub p: Arc<Passives>,
    /// The passives drawn as taken.
    pub lit: Rc<Vec<u64>>,
    pub socket: u64,
    /// The middle, and how far from it, in tree units.
    pub view: (f64, f64, f64),
    /// The jewel has a ring.
    pub ringed: bool,
}
impl PartialEq for Scene { fn eq(&self, o: &Scene) -> bool { Arc::ptr_eq(&self.p, &o.p) && (self.socket, self.view, self.ringed) == (o.socket, o.view, o.ringed) && (Rc::ptr_eq(&self.lit, &o.lit) || self.lit == o.lit) } }
struct Picture { image: Arc<RenderImage>, view: View, at: (usize, f64) }
pub type Says = Rc<dyn Fn(&Node) -> Option<Card>>;

/// More of the passives' own pictures are there.
pub struct Drawn;
impl EventEmitter<Drawn> for Ring {}

#[derive(Default)]
pub struct Ring {
    scene: Option<Scene>,
    map: Option<Arc<Map>>,
    /// Another one with each map.
    maps: usize,
    /// The passive, its colour, and how many circles are inside this one.
    circles: Vec<(u64, u32, usize)>,
    says: Option<Says>,
    /// In points of the screen, and how many there are to one of the window's.
    size: f64,
    px: f64,
    art: Arc<Kept>,
    ground: Option<Arc<RenderImage>>,
    picture: Option<Picture>,
    painting: bool,
    hovered: Option<Arc<Node>>,
    /// By the name the tree has for it. None: asked for, or there is none.
    icons: HashMap<String, Option<Arc<RenderImage>>>,
}
impl Ring {
    pub fn new(cx: &mut Context<Self>) -> Ring {
        cx.on_release(|this, cx| for i in this.picture.take().map(|p| p.image).into_iter().chain(this.ground.take()).chain(this.icons.drain().filter_map(|i| i.1)) { cx.drop_image(i, None) }).detach();
        Ring { px: 1., ..Ring::default() }
    }
    pub fn set(&mut self, scene: Scene, hits: impl Iterator<Item = (u64, u32)>, says: Says, cx: &mut Context<Self>) {
        self.says = Some(says);
        let (mut on, mut circles) = (HashMap::<u64, usize>::new(), vec![]);
        for (id, colour) in hits { let nth = on.entry(id).or_default(); circles.push((id, colour, *nth)); *nth += 1 }
        if circles != self.circles { self.circles = circles; cx.notify() }
        if self.scene.as_ref() == Some(&scene) { return }
        let map_too = self.map.is_none() || self.scene.as_ref().is_none_or(|s| !Arc::ptr_eq(&s.p, &scene.p) || s.lit != scene.lit);
        if map_too { self.map = Some(Arc::new(Map::new(&scene.p, &Tree::made("", &scene.lit, BTreeMap::new()), None, ""))) }
        self.maps += 1;
        self.scene = Some(scene);
        self.hovered = None;
        self.paint(cx);
        cx.notify();
    }
    /// Those not asked for yet are, for the next time.
    pub fn icon(&self, n: &Node) -> Option<Arc<RenderImage>> { self.icons.get(&n.icon).cloned().flatten() }
    pub fn want(&mut self, nodes: impl Iterator<Item = Arc<Node>>, cx: &mut Context<Self>) {
        let Some(p) = self.scene.as_ref().map(|s| s.p.clone()) else { return };
        let mut had = HashSet::new();
        let new: Vec<Arc<Node>> = nodes.filter(|n| !n.icon.is_empty() && !self.icons.contains_key(&n.icon) && had.insert(n.icon.clone())).collect();
        if new.is_empty() { return }
        for n in &new { self.icons.insert(n.icon.clone(), None); }
        let art = self.art.clone();
        let made = cx.background_executor().spawn(async move {
            let by: HashMap<u64, String> = new.iter().map(|n| (n.id, n.icon.clone())).collect();
            art.with(&p, woke_ui::art::fetched, |art| icons(&p, art, &new)).into_iter().filter_map(|(id, i)| Some((by.get(&id)?.clone(), i))).collect::<Vec<_>>()
        });
        cx.spawn(async move |this, cx| {
            let made = made.await;
            let _ = this.update(cx, |this, cx| {
                for (name, i) in made { if let Some(Some(old)) = this.icons.insert(name, Some(image(i))) { cx.drop_image(old, None) } }
                cx.emit(Drawn);
            });
        }).detach();
    }
    /// The whole picture's width in tree units, with room for the outer passives' own size.
    fn span(&self) -> f64 { (self.scene.as_ref().map_or(RING, |s| s.view.2) + 110.) * 2. }
    fn view(&self, size: f64) -> View { let (x, y, _) = self.scene.as_ref().map_or((0., 0., RING), |s| s.view); let zoom = size / self.span(); View { zoom, ox: size / 2. - x * zoom, oy: size / 2. - y * zoom } }
    fn sized(&mut self, b: Bounds<Pixels>, px: f64, cx: &mut Context<Self>) { (self.size, self.px) = ((f64::from(b.size.width) * px).round(), px); self.paint(cx) }
    fn paint(&mut self, cx: &mut Context<Self>) {
        let Some(m) = self.map.clone() else { return };
        let at = (self.maps, self.size);
        if self.painting || self.size < 1. || self.picture.as_ref().is_some_and(|p| p.at == at) { return }
        self.painting = true;
        let (art, view, side, px) = (self.art.clone(), self.view(self.size), self.size as u32, self.px);
        let made = cx.background_executor().spawn(async move {
            art.with(&m.p, woke_ui::art::fetched, |art| (paint(&m, art, view, (side, side), px, None), art.ground.clone()))
        });
        cx.spawn(async move |this, cx| {
            let (made, ground) = made.await;
            let _ = this.update(cx, |this, cx| {
                this.painting = false;
                if this.ground.is_none() { this.ground = ground }
                if let Some(i) = made && let Some(old) = this.picture.replace(Picture { image: image(i), view, at }) { cx.drop_image(old.image, None) }
                // Another may be wanted by now.
                this.paint(cx);
                cx.notify()
            });
        }).detach();
    }
    fn hover(&mut self, at: Point<Pixels>, b: Bounds<Pixels>, w: &mut Window, cx: &mut Context<Self>) {
        let Some(s) = &self.scene else { return };
        let v = self.view(f64::from(b.size.width));
        let now = if b.contains(&at) { node_at(s.p.nodes.values(), f64::from(at.x - b.left()), f64::from(at.y - b.top()), v, 4., |n| n.radius(false)).cloned() } else { None };
        if now.as_ref().map(|n| n.id) == self.hovered.as_ref().map(|n| n.id) { return }
        self.hovered = now;
        cx.notify();
        // What stands for it is there from the next frame on: a mouse that rests by then hasn't met it.
        if self.hovered.is_some() { w.on_next_frame(|w, _| w.on_next_frame(|w, cx| { let e = MouseMoveEvent { position: w.mouse_position(), pressed_button: None, modifiers: w.modifiers() }; w.dispatch_event(gpui::PlatformInput::MouseMove(e), cx); })) }
    }
    /// The one under the mouse, with what it says.
    fn here(&self, wide: f64) -> Option<AnyElement> {
        let n = self.hovered.as_ref()?;
        let card = self.says.as_ref()?(n)?;
        let v = self.view(wide);
        let r = (n.radius(false) * v.zoom).max(4.) as f32 + 3.;
        Some(div().placed(("ring-node", n.id as usize)).absolute().left(px((n.x * v.zoom + v.ox) as f32 - r)).top(px((n.y * v.zoom + v.oy) as f32 - r)).size(px(2. * r)).tooltip_show_delay(Duration::ZERO).tooltip(mod_tip(card.head, &card.text.join("\n"), card.notes)).into_any_element())
    }
}
fn image(i: image::RgbaImage) -> Arc<RenderImage> { Arc::new(RenderImage::new(vec![image::Frame::new(i)])) }

impl Render for Ring {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let wide = woke_ui::look::wide(272.);
        let out = div().placed("ring").relative().flex_none().size(wide).overflow_hidden().border_1().border_color(LINE).rounded(px(2.)).bg(gpui::rgb(GROUND));
        let Some(s) = &self.scene else { return out };
        let at = |id: &u64| s.p.nodes.get(id).map(|n| (n.x, n.y, n.radius(false)));
        let circles: Vec<_> = self.circles.iter().filter_map(|(id, c, nth)| { let (x, y, r) = at(id)?; Some((x, y, (r.max(34.) * 2. + 60. + *nth as f64 * 50.) / 2., gpui::rgb(*c))) }).collect();
        let (socket, ringed) = (at(&s.socket), s.ringed);
        let (me, bounds) = (cx.entity(), Rc::new(Cell::new(Bounds::default())));
        let laid = bounds.clone();
        let (last, ground, scale) = (self.picture.as_ref().map(|p| (p.image.clone(), p.view)), self.ground.clone(), self.px as f32);
        let draw = canvas(move |b, w, cx| { laid.set(b); let px = f64::from(w.scale_factor()); me.update(cx, |t, cx| { t.sized(b, px, cx); t.view(f64::from(b.size.width)) }) }, move |b, v, w, _| {
            if let Some(g) = &ground { let s = g.size(0); woke_ui::art::tile(w, g, b, (s.width.0 as f32 / scale, s.height.0 as f32 / scale), (0., 0.)) }
            if let Some((image, was)) = &last {
                // The last one stands where it belongs now until the next is there.
                let (k, s) = (v.zoom / was.zoom, image.size(0));
                woke_ui::art::whole(w, image, Bounds { origin: b.origin + point(px((v.ox - was.ox * k) as f32), px((v.oy - was.oy * k) as f32)), size: size(px((f64::from(s.width.0) * k) as f32), px((f64::from(s.height.0) * k) as f32)) });
            }
            let place = |x: f64, y: f64| b.origin + point(px((x * v.zoom + v.ox) as f32), px((y * v.zoom + v.oy) as f32));
            if let Some((x, y, _)) = socket {
                let (mid, r) = (place(x, y), (if ringed { RING } else { 80. } * v.zoom) as f32);
                let round: Vec<_> = (0..=120).map(|i| { let (s, c) = (i as f32 * std::f32::consts::TAU / 120.).sin_cos(); mid + point(px(r * c), px(r * s)) }).collect();
                stroke(w, &round, 1.5, if ringed { &[6., 5.] } else { &[] }, gpui::Rgba { a: 0.7, ..ACCENT });
            }
            let mut circle = |mid: Point<Pixels>, r: f32, ink: gpui::Rgba, width: f32| w.paint_quad(gpui::outline(gpui::bounds(mid - point(px(r), px(r)), size(px(2. * r), px(2. * r))), ink, gpui::BorderStyle::Solid).corner_radii(px(r)).border_widths(px(width)));
            for (x, y, r, ink) in &circles {
                let (mid, r) = (place(*x, *y), (*r * v.zoom) as f32);
                // Its glow, out and in.
                for (by, a) in [(6., 0.08), (4., 0.16), (2., 0.3), (-2.5, 0.2)] { circle(mid, r + by, gpui::Rgba { a, ..*ink }, 2.) }
                circle(mid, r, *ink, 2.5);
            }
        });
        let seen = bounds.clone();
        let here = self.here(f64::from(wide) - 2.);
        out.child(draw.absolute().size_full()).children(here)
            .on_mouse_move(cx.listener(move |this, e: &MouseMoveEvent, w, cx| this.hover(e.position, seen.get(), w, cx)))
            .on_hover(cx.listener(|this, over: &bool, _, cx| if !over && this.hovered.take().is_some() { cx.notify() }))
    }
}
