//! What a tool puts over the game by itself: its summary, a small game window in
//! the middle, and its bar, a thin line at the top. Both stand where you drag them.
use super::*;

/// As wide as this, its top at this share of the screen: well above the globes, the flasks and the skills.
const WIDE: f32 = 400.;
const TOP: f32 = 0.3;
const HEAD: f32 = 40.;
/// Under a row of icons at the top.
const BAR_TOP: f32 = 52.;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(super) enum Float { Pop(Id), Bar(Id) }

impl Play {
    /// With none up its going is still drawn. Not `deferred`: what you open while it is up lies over it.
    pub(super) fn summary(&mut self, seen: bool, screen: Size<Pixels>, w: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let up = self.core.popped().filter(|_| seen).map(|p| (p.id, p.n, p.takes));
        let part = up.and_then(|(id, n, takes)| Some(moves::window(n, cx.part_if_any(self, w, |t, _, cx| t.summary_card(id, takes, screen, cx))?)));
        let drawn = moves::come_and_go("summary", part.into_iter().collect(), w, cx);
        div().absolute().inset_0().children(drawn).into_any_element()
    }
    fn summary_card(&mut self, id: Id, takes: bool, screen: Size<Pixels>, cx: &mut Context<Self>) -> Option<AnyElement> {
        let p = self.core.tool(id)?.pop(&self.core.world, &self.ink(id, 1., cx))?;
        let set = self.set();
        let ours = takes || self.core.active;
        let right = if set == Set::Poe2 { 14. } else { 10. };
        let close = div().placed("summary-close").absolute().top(px((HEAD - 22.) / 2.)).right(px(right)).cursor_pointer().child(woke_ui::parts::bits::close_coin(set)).tooltip(tip("Close"))
            .on_click(cx.listener(|this, _, _, cx| { cx.stop_propagation(); if !this.was_drag { this.with(cx, Core::shut_pop) } }));
        let ink = self.ink(id, 1., cx);
        let cog = p.cog.map(|(act, says)| ink.does_there(div().absolute().top(px((HEAD - 24.) / 2.)).left(px(8.)).size(px(24.)).flex().items_center().justify_center().text_color(c(0xcdbb98)).hover(|s| s.text_color(ACCENT)).child(ink.sign("fa-cog", 13.)), "summary-cog", act, "").tooltip(tip(says)));
        let title = div().placed("summary-title").flex_none().relative().h(px(HEAD)).flex().items_center().justify_center().gap(px(6.)).px(px(52.)).label(px(18.)).text_color(c(0xe7d3a8)).when(ours, |d| d.tooltip(tip("[[Drag]] to move")))
            .child(canvas(|_, _, _| (), move |b, _, w, _| art::title_bar(w, set, b)).absolute().inset_0())
            .child(div().relative().min_w_0().truncate().child(p.title)).child(div().relative().flex_none().text_size(px(13.)).text_color(DIM).child(p.small)).children(cog).child(close);
        let (of, had) = (Float::Pop(id), p.size);
        if self.resized.is_some_and(|r| r.0 == id && r.1 != p.size) { self.resized = None }
        let live = match &self.drag { Some(Drag::Corner { id: d, live, .. }) if *d == id => *live, _ => None };
        let big = live.or(self.resized.filter(|r| r.0 == id).map(|r| r.2)).or(p.size);
        // Grown from its top middle, both its sides move.
        let grip = div().placed("summary-grip").absolute().right(px(1.)).bottom(px(1.)).size(px(16.)).cursor(CursorStyle::ResizeUpLeftDownRight).tooltip(tip("[[Drag]] to resize"))
            .child(canvas(|_, _, _| (), |b, _, w, _| for by in [5., 10.] {
                let mut p = PathBuilder::stroke(px(1.));
                p.move_to(point(b.right() - px(by + 2.), b.bottom() - px(2.)));
                p.line_to(point(b.right() - px(2.), b.bottom() - px(by + 2.)));
                if let Ok(p) = p.build() { w.paint_path(p, Rgba { a: 0.6, ..ACCENT }) }
            }).size_full())
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, e: &MouseDownEvent, _, cx| { cx.stop_propagation(); this.lift_corner(id, had, e.position) }))
            .on_click(|_, _, cx| cx.stop_propagation());
        let card = window(set).p(px(0.)).placed("summary").flex().flex_col().w(px(big.map_or(WIDE, |b| b.wide)).min(screen.width)).when_some(big.and_then(|b| b.tall), |d, t| d.min_h(px(t))).when(ours, |d| d.cursor_pointer())
            .child(self.area(Spot::Pop, ours, |_| ())).child(self.floats_at(of))
            .child(title).child(div().relative().flex_1().flex().flex_col().px(px(THIN + 6.)).pb(px(THIN + 4.)).child(p.body)).child(grip).child(self.lifts(0.))
            .on_hover(cx.listener(|this, on: &bool, _, cx| this.hover(Spot::Pop, *on, cx)))
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, e: &MouseDownEvent, _, cx| { cx.stop_propagation(); this.lift(of, e.position) }))
            // What ends a drag is no click.
            .on_click(cx.listener(|this, _, _, cx| if !this.was_drag { this.with(cx, Core::shut_pop) }))
            .into_any_element();
        Some(self.float(of, p.at, |s| point(s.width / 2., s.height * TOP), screen, card))
    }
    pub(super) fn bars_drawn(&mut self, screen: Size<Pixels>, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let active = self.core.active;
        self.core.bars().to_vec().into_iter().filter_map(|(id, bar)| {
            let body = self.core.tool(id)?.bar_body(&self.core.world, &self.ink(id, 1., cx));
            let of = Float::Bar(id);
            let line = div().placed(("tool-bar", super::super::row::order(id))).relative().flex().items_center().h(px(24.)).px(px(10.)).whitespace_nowrap().num(SM).text_color(FG).bg(Rgba { a: 0.86, ..PANEL }).border_1().border_color(LINE)
                .child(self.floats_at(of)).child(body)
                // While you play it's only to look at.
                .when(active, |d| d.child(self.lifts(0.)).occlude().cursor_grab().hover(|s| s.border_color(ACCENT)).tooltip(tip("[[Drag]] to move"))
                    .on_mouse_down(MouseButton::Left, cx.listener(move |this, e: &MouseDownEvent, _, cx| { cx.stop_propagation(); this.lift(of, e.position) })));
            Some(self.float(of, bar.at, |s| point(s.width / 2., px(BAR_TOP)), screen, line.into_any_element()))
        }).collect()
    }

    /// The bar's line is around it.
    fn floats_at(&self, of: Float) -> impl IntoElement + use<> {
        let floats = self.floats.clone();
        canvas(move |b, _, _| { floats.borrow_mut().insert(of, b); }, |_, _, _, _| ()).absolute().inset(px(if matches!(of, Float::Bar(_)) { -1. } else { 0. }))
    }
    /// Around its middle, so that it needs no size for that; whole on the screen once it's known.
    fn float(&mut self, of: Float, at: Option<(f32, f32)>, first: impl Fn(Size<Pixels>) -> Point<Pixels>, screen: Size<Pixels>, what: AnyElement) -> AnyElement {
        // Its tool heard of it, or it was put back meanwhile.
        if self.carried.get(&of).is_some_and(|c| c.0 != at) { self.carried.remove(&of); }
        let live = match &self.drag { Some(Drag::Float { of: o, live: Some(to), .. }) if *o == of => Some(*to), _ => None };
        let to = live.or(self.carried.get(&of).map(|c| c.1)).or(at).map_or_else(|| first(screen), |(x, y)| point(screen.width * x, screen.height * y));
        let to = self.on_screen(of, to, screen);
        div().absolute().top(to.y).left(to.x - screen.width).w(screen.width * 2.).flex().justify_center().child(what).into_any_element()
    }
    fn on_screen(&self, of: Float, to: Point<Pixels>, screen: Size<Pixels>) -> Point<Pixels> {
        let size = self.floats.borrow().get(&of).map_or(Size::default(), |b| b.size);
        let half = size.width / 2.;
        point(to.x.min(screen.width - half).max(half), to.y.min(screen.height - size.height).max(px(0.)))
    }
    fn lift(&mut self, of: Float, at: Point<Pixels>) {
        self.was_drag = false;
        let Some(b) = self.floats.borrow().get(&of).copied() else { return };
        self.drag = Some(Drag::Float { of, grab: at - point(b.center().x, b.top()), from: at, live: None });
    }
    fn lift_corner(&mut self, id: Id, had: Option<PopSize>, at: Point<Pixels>) {
        self.was_drag = false;
        let Some(was) = self.floats.borrow().get(&Float::Pop(id)).map(|b| b.size) else { return };
        self.drag = Some(Drag::Corner { id, had, was, from: at, live: None });
    }
    pub(super) fn drag_corner(&mut self, at: Point<Pixels>, cx: &mut Context<Self>) {
        let Some(Drag::Corner { had, was, from, live, .. }) = &self.drag else { return };
        let (x, y) = (f32::from(at.x - from.x), f32::from(at.y - from.y));
        if live.is_none() && x.hypot(y) < DRAG_FROM { return }
        let (first, had) = (live.is_none(), had.and_then(|s| s.tall));
        // Dragged sideways, its height is left as it was.
        let to = PopSize::new(f32::from(was.width) + x * 2., if y.abs() < 12. { had } else { Some(f32::from(was.height) + y) });
        if let Some(Drag::Corner { live, .. }) = &mut self.drag { *live = Some(to) }
        if first { return self.with(cx, |c| c.carry_pop(true)) }
        cx.notify();
    }
    pub(super) fn put_corner(&mut self, id: Id, had: Option<PopSize>, to: Option<PopSize>, cx: &mut Context<Self>) {
        let Some(to) = to else { return };
        self.was_drag = true;
        self.resized = Some((id, had, to));
        self.with(cx, |c| { c.carry_pop(false); c.act(id, "pop-size", &format!("{} {}", to.wide, to.tall.unwrap_or(0.))) });
    }
    pub(super) fn drag_float(&mut self, at: Point<Pixels>, screen: Size<Pixels>, cx: &mut Context<Self>) {
        let Some(Drag::Float { of, grab, from, live }) = &self.drag else { return };
        if live.is_none() && f32::from(at.x - from.x).hypot(f32::from(at.y - from.y)) < DRAG_FROM { return }
        let (of, first) = (*of, live.is_none());
        let to = self.on_screen(of, at - *grab, screen);
        if let Some(Drag::Float { live, .. }) = &mut self.drag { *live = Some((to.x / screen.width, to.y / screen.height)) }
        if first && matches!(of, Float::Pop(_)) { return self.with(cx, |c| c.carry_pop(true)) }
        cx.notify();
    }
    pub(super) fn put_float(&mut self, of: Float, to: Option<(f32, f32)>, cx: &mut Context<Self>) {
        let Some(to) = to else { return };
        self.was_drag = true;
        let (id, act) = match of { Float::Pop(id) => (id, "pop-at"), Float::Bar(id) => (id, "bar-at") };
        let was = match of { Float::Bar(id) => self.core.bars().iter().find(|b| b.0 == id).and_then(|b| b.1.at), Float::Pop(id) => self.core.tool(id).and_then(|t| t.pop(&self.core.world, &self.ink(id, 1., cx))).and_then(|p| p.at) };
        self.carried.insert(of, (was, to));
        self.with(cx, |c| { c.carry_pop(false); c.act(id, act, &format!("{:.4} {:.4}", to.0, to.1)) });
    }
}
