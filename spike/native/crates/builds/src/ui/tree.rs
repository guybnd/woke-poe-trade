//! A build's passive tree beside its details, in the game's own art, with what it
//! adds over another of its trees (BuildTree.vue, poe2/BuildTreePoe2.vue and
//! tree-canvas.ts). The picture is made on another thread (paint.rs): dragging moves
//! it, the wheel stretches it, and the window never waits for the next one.
use super::PAD;
use super::bits::{caps, dim, small};
use super::levelling::node_tip;
use super::whole::whole_of;
use crate::character::YOURS;
use crate::feature::{Builds, Do, Shown};
use crate::map::{Map, Timeless, Tip};
use crate::open::Open;
use crate::paint::{Kept, SETS, paint};
use crate::passives::{Node, SET_NAMES, View, node_at};
use crate::totals::Group;
use gpui::{AnyElement, App, Bounds, Context, CursorStyle, Entity, IntoElement, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point, Render, RenderImage, Rgba, ScrollHandle, ScrollEvent, SharedString, Window, canvas, div, prelude::*, px, size};
use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;
use woke_feature::Handle;
use woke_ui::parts::bits::{icon_button, keys};
use woke_ui::parts::choose::choose;
use woke_ui::parts::item;
use woke_ui::parts::look::*;
use woke_ui::parts::on;
use woke_ui::parts::passive;
use woke_ui::parts::popup::Popups;
use woke_ui::parts::search::search;
use woke_ui::parts::states::{chip_button, empty_with, sign};
use woke_ui::parts::tick::tick;
use woke_ui::places::Placed as _;
use woke_ui::text_input::{Field, FieldEvent};
use woke_ui::widgets::{button, tip};

/// The picture reaches this far past each edge, so a drag doesn't run off it.
const EDGE: f64 = 320.;
/// A wheel's notch.
const NOTCH: f64 = 1.2;
/// How close to a passive the mouse must be, however small it's drawn.
const REACH: f64 = 14.;
/// The tip that you can have it drawn over the game's own tree.
pub(super) const DRAWN_TIP: &str = "tree-overlay";

/// The picture that's shown, and the look it was made for.
struct Picture { image: Arc<RenderImage>, view: View, at: Look }
#[derive(Clone, Copy, PartialEq)]
struct Look { /** The map's own number. */ of: usize, held: Option<u8>, size: (f64, f64), px: f64 }
struct Pan { from: Point<Pixels>, view: View }

pub struct TreeView {
    feature: Handle<Builds>,
    poe2: bool,
    popups: Entity<Popups>,
    pick: Pick,
    held: Option<u8>,
    side: bool,
    query: Entity<Field>,
    /// Of the total under the mouse.
    row: Option<(usize, Vec<u64>)>,
    lit: (String, Vec<u64>),
    totals: ScrollHandle,
    /// What it was made of, and it.
    map: Option<((usize, usize, Option<usize>), Arc<Map>)>,
    /// How many it has made: a picture is of one of them.
    maps: usize,
    timeless: Option<(usize, Timeless)>,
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
}

/// Which trees are shown, by place: two can have one title.
#[derive(Default)]
struct Pick {
    poe2: bool,
    /// Asked for by title, until it's found.
    go: Option<String>,
    /// Against your character's own tree.
    yours: bool,
    at: usize,
    from: Option<usize>,
    changes: bool,
}
impl Pick {
    /// The one that's shown and the one it's compared with: the one picked, else the one before.
    fn of(&mut self, titles: &[&str]) -> (usize, Option<usize>) {
        let own = titles.iter().rposition(|t| self.yours && *t == YOURS);
        if let Some(title) = self.go.take() {
            self.at = titles.iter().position(|t| *t == title).unwrap_or(0);
            self.from = own.filter(|i| *i != self.at);
            self.changes = self.from.is_some();
        }
        // Saving in Path of Building may have dropped some.
        let at = self.at.min(titles.len().saturating_sub(1));
        let before = at.checked_sub(1);
        if self.poe2 { return (at, if self.yours { own.filter(|i| *i != at) } else { before }) }
        (at, if titles.len() < 2 { None } else { self.from.filter(|i| *i != at && *i < titles.len()).or(before).or(Some(1)) })
    }
}

impl TreeView {
    pub fn new(feature: Handle<Builds>, poe2: bool, popups: Entity<Popups>, art: Arc<Kept>, w: &mut Window, cx: &mut Context<Self>) -> TreeView {
        let query = cx.new(|cx| Field::new("Find a stat or passive", w, cx));
        cx.subscribe(&query, |this: &mut Self, _, e, cx| if matches!(e, FieldEvent::Changed) { this.row = None; cx.notify() }).detach();
        cx.on_release(|this, cx| for i in this.picture.take().map(|p| p.image).into_iter().chain(this.ground.take()) { cx.drop_image(i, None) }).detach();
        TreeView {
            feature, poe2, popups, pick: Pick { poe2, ..Pick::default() }, held: None, side: false, query, row: None, lit: Default::default(), totals: ScrollHandle::new(), map: None, maps: 0, timeless: None,
            size: (0., 0.), px: 1., view: None, hovered: None, pan: None, art, ground: None, picture: None, painting: false,
        }
    }
    /// Goes to a tree. `yours`: against your character's own.
    pub fn show(&mut self, title: &str, yours: bool, cx: &mut Context<Self>) {
        (self.pick.go, self.pick.yours, self.view) = (Some(title.into()), yours, None);
        cx.notify()
    }
    /// The trees there are, the one that's shown and the one it's compared with.
    fn trees(&mut self, s: &Shown, o: &Open) -> (Vec<Arc<woke_pob::parse::Tree>>, usize, Option<usize>) {
        let mut all: Vec<_> = o.trees().into_iter().map(|t| Arc::new(t.clone())).collect();
        if self.pick.yours && let Some(t) = &s.character.tree { all.push(t.clone()) }
        let (at, from) = self.pick.of(&all.iter().map(|t| t.title.as_str()).collect::<Vec<_>>());
        (all, at, from)
    }
    fn look(&self) -> Look { Look { of: self.maps, held: self.held, size: self.size, px: self.px } }
    fn fit(&mut self, cx: &mut Context<Self>) {
        let Some((_, m)) = &self.map else { return };
        let ((w, h), a) = (self.size, m.area());
        if w <= 0. || h <= 0. { return }
        let z = self.clamp((w / a.w).min(h / a.h));
        self.view = Some(View { zoom: z, ox: w / 2. - (a.x + a.w / 2.) * z, oy: h / 2. - (a.y + a.h / 2.) * z });
        self.paint(cx);
        cx.notify()
    }
    fn clamp(&self, z: f64) -> f64 { if self.poe2 { z.clamp(0.005, 0.5) } else { z.clamp(0.03, 0.7) } }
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
    }
    /// Has a picture made if the one there is isn't of what's shown.
    fn paint(&mut self, cx: &mut Context<Self>) {
        let (Some(v), Some((_, m))) = (self.view, &self.map) else { return };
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
    fn hover(&mut self, p: Point<Pixels>, b: Bounds<Pixels>, w: &mut Window, cx: &mut Context<Self>) {
        let (Some(v), Some((_, m))) = (self.view, &self.map) else { return };
        if self.pan.is_some() { return }
        let (x, y) = self.point(p, b);
        // While a picture is being made its art's sizes are taken: the passive's own will do.
        let reach = |n: &Node| self.art.reach(m, n).unwrap_or_else(|| n.radius(m.p.poe2) * if n.placed { m.scale } else { 1. });
        let now = if b.contains(&p) { node_at(m.nodes.values(), x, y, v, REACH * self.px, reach).cloned() } else { None };
        if now.as_ref().map(|n| n.id) != self.hovered.as_ref().map(|n| n.id) { 
            self.hovered = now;
            cx.notify();
            // What stands for it is there from the next frame on: a mouse that rests by then hasn't met it.
            if self.hovered.is_some() { w.on_next_frame(|w, _| w.on_next_frame(|w, cx| { let e = MouseMoveEvent { position: w.mouse_position(), pressed_button: None, modifiers: w.modifiers() }; w.dispatch_event(gpui::PlatformInput::MouseMove(e), cx); })) }
        }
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
        let Some(p) = &self.pan else { return };
        // Let go somewhere that never told.
        if e.pressed_button != Some(MouseButton::Left) { self.pan = None; return cx.notify() }
        let by = e.position - p.from;
        self.view = Some(View { ox: p.view.ox + f64::from(by.x) * self.px, oy: p.view.oy + f64::from(by.y) * self.px, ..p.view });
        self.paint(cx);
        cx.notify()
    }

    /// The tree itself: the last picture where it belongs now, and rings on it.
    fn picture(&self, m: &Arc<Map>, cx: &mut Context<Self>) -> AnyElement {
        let (me, bounds) = (cx.entity(), Rc::new(Cell::new(Bounds::default())));
        let (laid, seen, wheeled, pressed) = (bounds.clone(), bounds.clone(), bounds.clone(), me.clone());
        let v = self.view;
        let last = self.picture.as_ref().zip(v).map(|(p, v)| { let k = v.zoom / p.view.zoom; (p.image.clone(), (v.ox - p.view.ox * k, v.oy - p.view.oy * k), k) });
        let (ground, scale) = (self.ground.clone(), self.px);
        // What's searched for, or behind the total under the mouse, and the one under the mouse.
        let lit = self.row.as_ref().map_or(&self.lit.1, |r| &r.1);
        let found = if self.poe2 { gpui::rgb(0x7fd4ff) } else { INFO };
        let mut rings: Vec<(f64, f64, f64, Rgba, f32)> = vec![];
        if let Some(v) = v {
            let mut ring = |n: &Node, c: Rgba, grow: f64, width: f32| {
                let r = self.art.reach(m, n).unwrap_or_else(|| n.radius(m.p.poe2) * if n.placed { m.scale } else { 1. });
                if r > 0. { rings.push(((n.x * v.zoom + v.ox) / scale, (n.y * v.zoom + v.oy) / scale, (r * v.zoom / scale).max(if m.p.poe2 { 3. } else { 0. }) + grow, c, width)) }
            };
            let grow = if m.p.poe2 { [2., 2.] } else { [3., 4.] };
            for n in lit.iter().filter_map(|id| m.nodes.get(id)) { ring(n, found, grow[0], 2.5) }
            if let Some(n) = &self.hovered { ring(n, FG, grow[1], 2.) }
        }
        let panning = self.pan.is_some();
        let draw = canvas(move |b, w, cx| { laid.set(b); let px = f64::from(w.scale_factor()); me.update(cx, |t, cx| t.sized(b, px, cx)); me }, move |b, me, w, _| {
            if let Some(g) = &ground { let s = g.size(0); woke_ui::art::tile(w, g, b, (s.width.0 as f32 / scale as f32, s.height.0 as f32 / scale as f32), (0., 0.)) }
            if let Some((image, (x, y), k)) = &last {
                let s = image.size(0);
                let long = |n: i32| px((f64::from(n) * k / scale) as f32);
                woke_ui::art::whole(w, image, Bounds { origin: b.origin + gpui::point(px((x / scale) as f32), px((y / scale) as f32)), size: size(long(s.width.0), long(s.height.0)) });
            }
            for (x, y, r, c, width) in &rings {
                let r = *r as f32 + width / 2.;
                let at = Bounds { origin: b.origin + gpui::point(px(*x as f32 - r), px(*y as f32 - r)), size: size(px(2. * r), px(2. * r)) };
                if at.intersects(&b) { w.paint_quad(gpui::outline(at, *c, gpui::BorderStyle::Solid).corner_radii(px(r)).border_widths(px(*width))) }
            }
            // Heard outside of it too, so letting go there ends the drag.
            if panning {
                let to = me.clone();
                w.on_mouse_event(move |e: &MouseMoveEvent, phase, _, cx| if phase.bubble() { to.update(cx, |t, cx| t.dragged(e, cx)) });
                w.on_mouse_event(move |_: &MouseUpEvent, _, _, cx| me.update(cx, |t, cx| if t.pan.take().is_some() { cx.notify() }));
            }
        });
        let here = self.hovered.as_ref().zip(v).map(|(n, v)| {
            // A thing of its own under the mouse for each passive, so each has its own tooltip.
            let (x, y) = ((n.x * v.zoom + v.ox) / scale, (n.y * v.zoom + v.oy) / scale);
            let r = REACH.max(n.radius(m.p.poe2) * v.zoom / scale) as f32 + 4.;
            let d = div().placed(("tree-node", n.id as usize)).absolute().left(px(x as f32 - r)).top(px(y as f32 - r)).size(px(2. * r)).tooltip_show_delay(Duration::ZERO);
            match m.tip(n, self.timeless.as_ref().map(|t| &t.1)) {
                Tip::Item(i) => item::whole(d, whole_of(&i, self.poe2, None), &self.popups, Vec::new),
                Tip::Passive { node, note } => d.tooltip(passive::tip(self.poe2, node_tip(&node, note))),
            }
        });
        div().placed("tree-map").relative().flex_1().min_w_0().h_full().overflow_hidden().bg(gpui::rgb(crate::paint::GROUND)).cursor(if panning { CursorStyle::ClosedHand } else if self.hovered.is_some() { CursorStyle::PointingHand } else { CursorStyle::OpenHand })
            .child(draw.absolute().size_full()).children(here)
            .on_mouse_move(cx.listener(move |this, e: &MouseMoveEvent, w, cx| this.hover(e.position, seen.get(), w, cx)))
            .on_hover(cx.listener(|this, over: &bool, _, cx| if !over && this.hovered.take().is_some() { cx.notify() }))
            .on_scroll(cx.listener(move |this, e: &ScrollEvent, w, cx| { cx.stop_propagation(); this.wheel(e, wheeled.get(), w, cx) }))
            .on_mouse_down(MouseButton::Left, move |e: &MouseDownEvent, w, cx| {
                w.prevent_default();
                cx.stop_propagation();
                pressed.update(cx, |t, cx| if e.click_count == 2 { t.fit(cx) } else if let Some(view) = t.view { t.pan = Some(Pan { from: e.position, view }); t.hovered = None; cx.notify() })
            }).into_any_element()
    }
    /// What its passives come to, by kind, and a search through them.
    fn side(&mut self, m: &Arc<Map>, w: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let typed = self.query.read(cx).text().trim().to_lowercase();
        let t = self.timeless.as_ref().map(|t| &t.1);
        let all: Vec<_> = m.totals(self.held, t).into_iter().filter(|x| x.fits(&typed)).collect();
        let (found, none) = ((typed.chars().count() >= 2).then_some(self.lit.1.len()), all.is_empty());
        let mut list = div().placed("tree-totals").flex().flex_col().flex_1().min_h_0().mt(px(4.)).overflow_y_scroll().track_scroll(&self.totals);
        for (g, name) in Group::ALL {
            let rows: Vec<_> = all.iter().enumerate().filter(|(_, x)| x.group == g).collect();
            if rows.is_empty() { continue }
            list = list.child(caps(name)).children(rows.into_iter().map(|(i, x)| {
                let ids = x.ids.clone();
                div().placed(("total", i)).flex().flex_none().gap(px(8.)).py(px(2.)).num(SM).hover(|s| s.bg(LINE_SOFT)).child(div().flex().flex_none().justify_end().w(woke_ui::look::wide(51.)).child(x.amount.clone())).child(div().flex_1().min_w_0().text_color(DIM).child(x.text.clone()))
                    .on_hover(cx.listener(move |this, over: &bool, _, cx| {
                        if *over { this.row = Some((i, ids.clone())) } else if this.row.as_ref().is_some_and(|r| r.0 == i) { this.row = None }
                        cx.notify()
                    }))
            }));
        }
        list = list.children(none.then(|| div().pt(px(8.)).text_color(DIM).child("Nothing in this tree says that."))).child(small(m.foot(self.held, t)).pt(px(8.)));
        div().placed("tree-side").flex().flex_col().flex_none().w(px(304.)).min_h_0().px(px(PAD)).py(px(8.)).border_l_1().border_color(LINE)
            .child(search(&self.query, 0., w, cx)).children(found.map(|n| dim(format!("{n} {} lit on the tree", if n == 1 { "node" } else { "nodes" })).pt(px(4.)))).child(list).into_any_element()
    }
    fn tools(&mut self, all: &[Arc<woke_pob::parse::Tree>], from: Option<usize>, at: usize, m: &Map, cx: &mut Context<Self>) -> AnyElement {
        let d = &m.diff;
        let count = |c: Rgba, t: String| div().text_color(c).child(t);
        let mut said = div().placed("tree-points").flex().flex_none().num(XS).text_color(DIM).whitespace_nowrap();
        said = if m.comparing { said.child(count(UP, format!("+{}", m.points()))).children((d.removed > 0).then(|| div().flex().child(" · ").child(count(DOWN, format!("-{} respec", d.removed))))) }
            else { said.child(format!("{} {}", m.points(), if m.points() == 1 { "point" } else { "points" })) };
        let sets = m.weapon_points();
        said = said.children((!sets.is_empty()).then(|| div().id("set-points").child(format!(" · {sets}")).tooltip(tip("Weapon set points: each set's passives only count while you hold that set")))).children((d.added_asc > 0).then(|| format!(" · {} ascendancy", d.added_asc)));
        let me = cx.entity();
        // PoE 2's says what it adds to the one before by itself.
        let changes = from.filter(|_| !self.poe2).map(|f| {
            let (on_tick, on_pick) = (me.clone(), me.clone());
            let picks: Vec<(usize, SharedString)> = all.iter().enumerate().filter(|(i, _)| *i != at).map(|(i, t)| (i, t.title.clone().into())).collect();
            div().placed("tree-changes").flex().flex_none().items_center().gap(px(6.)).num(SM).text_color(DIM)
                .child(tick("changes", self.pick.changes, Some(on(move |v: bool, _: &mut Window, cx: &mut App| on_tick.update(cx, |t, cx| { t.pick.changes = v; cx.notify() }))))).child("Changes from")
                .child(div().id("from").max_w(px(160.)).child(choose("tree-from", &f, picks, &self.popups, on(move |v: usize, _: &mut Window, cx: &mut App| on_pick.update(cx, |t, cx| { (t.pick.from, t.pick.changes) = (Some(v), true); cx.notify() })))).tooltip(tip("Tree to compare against")))
        });
        let side = self.side;
        div().flex().flex_none().items_center().gap(px(12.)).ml_auto().child(said).children(changes)
            .child(button("totals").placed("totals").h(woke_ui::look::tall(22.)).gap(px(5.)).when(side, |d| d.bg(BEVEL_PRIMARY).border_color(FRAME_LIT).text_color(GOLD_HI)).child(icon('\u{f03a}', XS)).child("Totals").on_click(cx.listener(|this, _, _, cx| { this.side = !this.side; this.row = None; cx.notify() }))).into_any_element()
    }
}

impl Render for TreeView {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let out = div().placed("tree").flex().flex_col().size_full().min_w_0().min_h_0().body(MD);
        let head = |web: Option<String>, cx: &mut Context<Self>| div().flex().flex_none().items_center().gap(px(2.)).h(px(32.)).pl(px(PAD)).pr(px(8.)).border_b_1().border_color(LINE).child(div().min_w_0().truncate().label(LG).text_color(GOLD).child("Passive tree")).child(div().flex_1())
            .child(icon_button("tree-fit", '\u{f78c}', "Fit the build (or double-click the tree)").on_click(cx.listener(|this, _, _, cx| this.fit(cx))))
            .children(web.map(|u| icon_button("tree-web", '\u{f35d}', "Open on the website").on_click(move |_, _, cx| woke_ui::open_link(&u, cx))))
            .child(icon_button("tree-close", '\u{f00d}', "Close").on_click(cx.listener(|_, _, _, cx| cx.emit(Closed))));
        let Some(s) = self.feature.state().filter(|s| s.poe2 == self.poe2) else { return out };
        let Some(o) = s.open().cloned() else { return out };
        let Some(p) = s.passives.clone() else {
            let say = match &s.no_passives { Some(e) => empty_with(Some(sign('\u{f071}')), format!("The passive tree didn't load: {e}"), vec![]), None => empty_with(Some(sign('\u{f110}')), "Loading…", vec![]) };
            return out.child(head(None, cx)).child(say)
        };
        let (all, at, from) = self.trees(&s, &o);
        let Some(shown) = all.get(at) else { return out.child(head(None, cx)).child(empty_with(Some(sign('\u{f542}')), "This build has no passive tree.", vec![])) };
        let against = from.filter(|_| self.poe2 || self.pick.changes);
        let mine = s.character.tree.as_ref().map_or(0, |t| Arc::as_ptr(t) as usize);
        let key = (Arc::as_ptr(&o) as usize ^ mine.rotate_left(7), at, against);
        if self.map.as_ref().is_none_or(|m| m.0 != key) {
            let m = Arc::new(Map::new(&p, shown, against.map(|i| &*all[i]), &o.d.summary.class_name));
            // Another tree is fitted; switching its changes on isn't another.
            if self.map.as_ref().is_some_and(|x| x.0.1 != at || x.1.title != m.title) { self.view = None }
            if !m.sets.contains(&self.held.unwrap_or(0)) { self.held = m.sets.first().copied() }
            if !m.ask.is_null() { self.feature.act(Do::Timeless(m.ask.clone())) }
            self.maps += 1;
            (self.hovered, self.row, self.timeless, self.lit) = (None, None, None, Default::default());
            self.map = Some((key, m));
        }
        let m = self.map.as_ref().expect("just made").1.clone();
        if let Some(t) = s.timeless.as_ref().filter(|t| t.0 == m.ask) && self.timeless.is_none() { self.timeless = Some((self.maps, m.timeless(&t.1))) }
        let typed = if self.side { self.query.read(cx).text().trim().to_string() } else { String::new() };
        if typed != self.lit.0 { self.lit = (typed.clone(), if typed.chars().count() < 2 { vec![] } else { m.find(&typed, self.timeless.as_ref().map(|t| &t.1)) }) }
        let chips = all.iter().enumerate().map(|(i, t)| {
            chip_button(("tree-pick", i), i == at).max_w_full().child(t.title.clone()).on_click(cx.listener(move |this, _, _, cx| { this.pick.at = i; cx.notify() }))
        }).collect::<Vec<_>>();
        let sets = (!m.sets.is_empty()).then(|| div().placed("weapon-sets").flex().flex_wrap().items_center().gap(px(4.)).children(m.sets.iter().map(|&n| {
            chip_button(("weapon-set", usize::from(n)), self.held == Some(n)).child(div().size(px(7.)).rounded_full().bg(gpui::rgb(SETS[usize::from(n) - 1]))).child(format!("Weapon set {}", SET_NAMES[usize::from(n) - 1])).on_click(cx.listener(move |this, _, _, cx| { this.held = Some(n); cx.notify() }))
        })).tooltip(tip("Weapon set passives only work while you hold that set: the other set's fade, and Totals counts this one")));
        let tools = self.tools(&all, from, at, &m, cx);
        let key = if self.poe2 { None } else { match s.tool.get("treeHotkey") { None => Some("Alt + T".to_string()), Some(k) => k.as_str().map(Into::into) } };
        let news = key.filter(|_| !woke_ui::tips::gone(DRAWN_TIP)).map(|k| div().placed("tree-tip").flex().flex_none().items_center().gap(px(8.)).px(px(PAD)).py(px(4.)).num(SM).text_color(ACCENT).child(icon('\u{f542}', XS))
            .child(div().flex().flex_wrap().flex_1().items_center().gap(px(4.)).child("New: in game, open your passive tree and press").child(keys(&k)).child("to draw the active build's missing points right on it."))
            .child(icon_button("tree-tip-close", '\u{f00d}', "Got it").on_click(cx.listener(|_, _, _, cx| { woke_ui::tips::retire(DRAWN_TIP); cx.notify() }))));
        let side = self.side.then(|| self.side(&m, w, cx));
        out.child(head(m.url.clone(), cx)).child(div().flex().flex_none().flex_wrap().items_center().gap_x(px(12.)).gap_y(px(4.)).px(px(PAD)).py(px(6.)).child(div().flex().flex_wrap().gap(px(4.)).min_w_0().children(chips)).children(sets).child(tools))
            .children(m.old_note().map(|t| div().placed("tree-old").flex_none().px(px(PAD)).pb(px(4.)).num(XS).text_color(WARN).child(t))).children(news)
            .child(div().flex().flex_1().min_h_0().border_t_1().border_color(LINE).child(self.picture(&m, cx)).children(side))
    }
}
/// Its X.
pub struct Closed;
impl gpui::EventEmitter<Closed> for TreeView {}

#[cfg(test)]
mod tests {
    use super::*;
    fn picks(poe2: bool, title: &str, yours: bool) -> Pick { Pick { poe2, go: Some(title.into()), yours, ..Pick::default() } }

    #[test]
    fn two_of_one_title_are_two() {
        let all = ["Maps", "Act 5", "Maps"];
        for poe2 in [false, true] {
            let mut p = picks(poe2, "Maps", false);
            assert_eq!(p.of(&all), (0, if poe2 { None } else { Some(1) }));
            p.at = 2;
            assert_eq!(p.of(&all), (2, Some(1)));
            // The last one is left after a save without it.
            assert_eq!(p.of(&all[..2]), (1, Some(0)));
        }
        let mut p = picks(false, "Act 5", false);
        p.of(&all);
        p.from = Some(2);
        assert_eq!(p.of(&all), (1, Some(2)));
        p.at = 2;
        assert_eq!(p.of(&all), (2, Some(1)));
        assert_eq!(picks(false, "Maps", false).of(&["Maps"]), (0, None));
    }
    #[test]
    fn your_own_is_compared_with_nothing_in_poe2() {
        let all = ["Act 5", "Maps", YOURS];
        let mut p = picks(true, "Maps", true);
        assert_eq!(p.of(&all), (1, Some(2)));
        p.at = 2;
        assert_eq!(p.of(&all), (2, None));
        let mut p = picks(false, "Maps", true);
        assert_eq!((p.of(&all), p.changes), ((1, Some(2)), true));
    }
}
