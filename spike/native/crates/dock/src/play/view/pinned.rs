//! Cards kept on screen (pins/PinFrame.vue): dragged by the head, more or less
//! see-through, solid under the mouse.
use super::super::pins::Spot as At;
use super::*;

/// The room its body keeps from the carved frame (--w-frame-inset).
const INSET: f32 = 11.;
const LEAST: f32 = super::super::pins::LEAST as f32;

impl Play {
    /// Pins have a size of their own, whatever the rest is drawn at.
    fn pin_zoom(&self) -> f32 { self.core.pin_scale / 100. / self.zoom }
    pub(super) fn pins_drawn(&mut self, screen: Size<Pixels>, window: &mut Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let pinned = self.core.pinned();
        self.pins.borrow_mut().retain(|id, _| pinned.iter().any(|p| p.1 == *id));
        pinned.into_iter().filter_map(|(i, id)| cx.part_if_any(self, window, |t, _, cx| t.pin(i, id, screen, cx))).collect()
    }
    fn pin(&self, i: usize, id: Id, screen: Size<Pixels>, cx: &mut Context<Self>) -> Option<AnyElement> {
        let l = self.core.look(id)?;
        let z = self.pin_zoom();
        let p = |v: f32| px(v * z);
        let spot = match &self.drag { Some(Drag::Pin { id: d, live: Some(at), .. }) if *d == id => *at, _ => self.core.pins.spot(i, self.core.place()) };
        let was = self.pins.borrow().get(&id).copied();
        // Kept whole on screen: a spot near the edge, or a smaller window, pulls it in.
        let size = was.map_or(Size::default(), |b| b.size);
        let left = (screen.width * (spot.x / 100.) as f32).min(screen.width - size.width);
        let top = (screen.height * (spot.y / 100.) as f32).min(screen.height - size.height.min(px(40.)));
        let (controls, sliding, level) = (self.core.pin_controls(id), self.core.slider == Some(id), self.core.pin_level(id));
        let kept = &self.core.pins.0[i];
        let dim = DIM;
        let hidden = move |d: Stateful<Div>| if controls { d } else { d.opacity(0.) };
        let button = |name: &'static str, s: &str| div().placed(name).flex_none().flex().items_center().px(p(6.)).py(p(2.)).rounded(px(2.)).text_color(dim).cursor_pointer().hover(|s| s.text_color(FG).bg(ca(0xffffff, 0.06))).child(icon(glyph(s), p(11.)))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation());
        let help = help("pin-help", "Drag the title: move it. Towns and hideouts keep one spot, maps another\nWheel over the half-moon: more or less see-through\nClick the crossed-out pin: unpin it", self.set(), z);
        let head = div().placed("pin-head").flex_none().flex().items_center().gap(p(6.)).py(p(4.)).pr(p(4.)).pl(p(12.)).border_b_1().border_color(LINE).cursor_grab()
            .tooltip(tip("Drag to move. It keeps one spot in towns and hideouts and another everywhere else."))
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, e: &MouseDownEvent, _, cx| {
                cx.stop_propagation();
                let Some(b) = this.pins.borrow().get(&id).copied() else { return };
                this.drag = Some(Drag::Pin { id, grab: e.position - b.origin, live: None });
                this.with(cx, |c| c.dragged = Some(id));
            }))
            .child(icon(glyph(sign(&kept.icon)), p(13.)).text_color(ACCENT))
            .child(div().relative().flex_1().min_w_0().flex().items_center().gap(p(6.))
                .child(div().flex_1().min_w_0().truncate().label(p(13.)).text_color(ACCENT).when(sliding, |d| d.opacity(0.)).child(kept.title.clone()))
                .child(hidden(help).when(sliding, |d| d.opacity(0.)))
                .children(sliding.then(|| self.range(id, level, z, cx))))
            .child(hidden(button("pin-fade", "fa-adjust")).when(sliding, |d| d.text_color(FG).bg(ACCENT_SOFT)).tooltip(tip(format!("See-through: {level}%. Click for a slider, or scroll")))
                .on_click(cx.listener(move |this, _, _, cx| this.with(cx, |c| c.slider = if c.slider == Some(id) { None } else { Some(id) })))
                .on_hover(cx.listener(move |this, on: &bool, _, cx| this.on_moon(id, *on, cx)))
                .on_scroll(cx.listener(move |this, e: &ScrollEvent, _, cx| {
                    cx.stop_propagation();
                    let y = f32::from(e.delta.pixel_delta(px(16.)).y);
                    if y != 0. { this.with(cx, |c| c.fade(id, i64::from(c.pin_level(id)) + if y < 0. { -5 } else { 5 })) }
                })))
            .child(hidden(button("pin-close", "fa-thumbtack-slash")).tooltip(tip("Unpin")).on_click(cx.listener(move |this, _, _, cx| this.with(cx, |c| c.unpin(id)))));
        let own = l.head.as_ref().map(|h| {
            let (act, arg) = (h.act.clone(), h.arg.clone());
            div().flex().justify_end().px(p(12.)).pt(p(2.)).child(div().placed("pin-own").flex().items_center().gap(p(4.)).px(p(4.)).py(p(2.)).text_size(p(11.5)).text_color(dim).cursor_pointer().hover(|s| s.text_color(GOLD_HI))
                .child(icon(glyph(sign(&h.icon)), p(11.5))).child(h.label.clone()).on_click(cx.listener(move |this, _, _, cx| this.with(cx, |c| c.act(id, &act, &arg)))))
        });
        let more: Vec<AnyElement> = self.core.inside(id).into_iter().filter_map(|e| Some((e, self.core.look(e)?))).map(|(e, l)| div()
            .child(div().flex().items_center().gap(p(4.)).px(p(12.)).pt(p(4.)).pb(p(2.)).border_t_1().border_color(LINE).label(p(13.)).text_color(FAINT).child(tool_icon(l.art.as_deref(), sign(&l.icon), 14. * z, 13. * z)).child(l.title.clone()))
            .child(self.inside(e, Spot::Pin(id), z, cx)).into_any_element()).collect();
        // The game's window: its floor, and its frame over whatever reaches the edge.
        let set = self.set();
        let floor = canvas(|_, _, _| (), move |b, _, w, _| if let Some(stone) = set.get("stone") { let s = stone.size(0); art::tile(w, &stone, b, (s.width.0 as f32 * z, s.height.0 as f32 * z), (-37. * z, -23. * z)) }).absolute().inset_0();
        let frame = canvas(|_, _, _| (), move |b, _, w, _| if let Some(img) = set.get("frame") { art::frame(w, &img, b, 44., set.frame_width() * z) }).absolute().inset(px(-1.));
        let (pins, me) = (self.pins.clone(), cx.entity().downgrade());
        let seen = self.area(Spot::Pin(id), self.core.takes(id), move |b| { pins.borrow_mut().insert(id, b); });
        Some(div().absolute().left(left.max(px(0.))).top(top.max(px(0.))).flex().child(
            div().id(("pin", super::super::row::order(id))).relative().flex().flex_col().min_w(p(192.)).max_w(p(640.)).max_h(screen.height * 0.7).bg(PANEL).border_1().border_color(c(0)).rounded(px(2.)).shadow(vec![shadow(0., 4., 16., 0., ca(0, 0.5), false)])
                .text_size(p(13.)).line_height(p(20.)).text_color(FG).occlude()
                // Unseen until its size is known, so it doesn't jump in from the edge.
                .opacity(if was.is_some() { self.core.pin_solid(id) } else { 0. })
                .child(seen)
                .child(canvas(move |b, w, cx| if Some(b.size) != was.map(|b| b.size) { let me = me.clone(); w.defer(cx, move |_, cx| { let _ = me.update(cx, |_, cx| cx.notify()); }) }, |_, _, _, _| ()).absolute().size_full())
                .child(floor).child(head)
                .child(div().id("pin-body").track_scroll(&self.scroll(Spot::Pin(id))).min_h_0().mx(p(INSET)).mb(p(INSET)).overflow_y_scroll().children(own).child(self.inside(id, Spot::Pin(id), z, cx)).children(more)).child(frame)
                .on_hover(cx.listener(move |this, _, w, cx| { let at = w.mouse_position(); this.on_card(id, at, cx) }))
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        ).into_any_element())
    }
    fn on_moon(&mut self, id: Id, on: bool, cx: &mut Context<Self>) {
        let now = on.then_some(id);
        if self.core.on_moon != now { self.with(cx, |c| c.on_moon = now) }
    }
    /// How see-through, over the title.
    fn range(&self, id: Id, level: u32, z: f32, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let at = self.range.clone();
        let share = (level as f32 - LEAST) / (100. - LEAST);
        let knob = 12. * z;
        div().absolute().inset_0().flex().items_center().gap(px(8. * z)).text_size(px(11. * z)).cursor_default()
            .child(div().placed("pin-range").relative().flex_1().min_w(px(64. * z)).h(px(knob)).cursor_pointer()
                .child(canvas(move |b, _, _| at.set(b), |_, _, _, _| ()).absolute().size_full())
                .child(canvas(|_, _, _| (), move |b, _, w, _| {
                    let track = |to: Pixels| Bounds::new(point(b.left(), b.center().y - px(2. * z)), size(to, px(4. * z)));
                    let x = px(knob / 2.) + (b.size.width - px(knob)) * share;
                    w.paint_quad(fill(track(b.size.width), c(0x3b3b3b)).corner_radii(px(2. * z)));
                    w.paint_quad(fill(track(x), ACCENT).corner_radii(px(2. * z)));
                    w.paint_quad(fill(Bounds::new(point(b.left() + x - px(knob / 2.), b.top()), size(px(knob), px(knob))), ACCENT).corner_radii(px(knob / 2.)));
                }).absolute().size_full())
                .on_mouse_down(MouseButton::Left, cx.listener(move |this, e: &MouseDownEvent, _, cx| { cx.stop_propagation(); this.drag = Some(Drag::Fade(id)); this.set_fade(id, e.position.x, cx) })))
            .child(div().num(px(11. * z)).child(format!("{level}%")).children(woke_ui::places::word(|| format!("{level}%"))))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
    }
    fn set_fade(&mut self, id: Id, x: Pixels, cx: &mut Context<Self>) {
        let (b, knob) = (self.range.get(), 12. * self.pin_zoom());
        let share = (f32::from(x - b.left()) - knob / 2.) / (f32::from(b.size.width) - knob).max(1.);
        let to = (((100. - LEAST) * share.clamp(0., 1.) / 5.).round() * 5. + LEAST) as i64;
        if to != i64::from(self.core.pin_level(id)) { self.with(cx, |c| c.fade(id, to)) }
    }
    pub(super) fn drag_pin(&mut self, at: Point<Pixels>, screen: Size<Pixels>, cx: &mut Context<Self>) {
        match &mut self.drag {
            Some(Drag::Pin { grab, live, .. }) => {
                let to = at - *grab;
                let share = |v: Pixels, of: Pixels| (f64::from(v / of) * 100.).clamp(0., 98.);
                *live = Some(At { x: share(to.x, screen.width), y: share(to.y, screen.height) });
                cx.notify();
            }
            Some(Drag::Fade(id)) => { let id = *id; self.set_fade(id, at.x, cx) }
            _ => {}
        }
    }
    /// One pinned from a row low on the screen goes above it, now that its height is known.
    pub(super) fn settle(&mut self, screen: Size<Pixels>, cx: &mut Context<Self>) {
        let Some((id, top)) = self.above else { return };
        let Some(b) = self.pins.borrow().get(&id).copied() else { return };
        self.above = None;
        let to = At { x: self.core.pins.spot(self.core.pins.0.iter().position(|p| p.shows() == id).unwrap_or(0), self.core.place()).x, y: f64::from((top - px(GAP) - b.size.height) / screen.height) * 100. };
        self.with(cx, |c| c.put_pin(id, to));
    }
}
