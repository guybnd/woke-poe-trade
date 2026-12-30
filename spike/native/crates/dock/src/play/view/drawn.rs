//! How the row is drawn: each icon with its card and menu, the shelf, the notes, and the ears that hear the mouse there.
use super::*;

/// In the player's own colours, when there are any: icons, grip and messages wear them, cards don't.
pub(super) fn own(part: impl IntoElement) -> AnyElement {
    if woke_ui::look::now().colors.is_some() { woke_ui::look::frame(1., part).into_any_element() } else { part.into_any_element() }
}

/// What is in the row is drawn at its own size: a place there, in the window's pixels.
pub(super) fn outside(b: Bounds<Pixels>, z: f32) -> Bounds<Pixels> { Bounds::new(b.origin * z, b.size.map(|v| v * z)) }
/// Pale while you play and the mouse is elsewhere, and there and back in a moment.
fn paled(id: impl Into<SharedString>, pale: bool, part: Div) -> impl IntoElement {
    let (from, to) = if pale { (1., PALE) } else { (PALE, 1.) };
    part.with_animation((id.into(), pale as usize), Animation::new(Duration::from_millis(180)), move |d, t| d.opacity(from + (to - from) * t))
}
const PALE: f32 = 0.35;
/// The mouse is near the row this far from it.
const NEAR: f32 = 48.;

/// The game's info coin, with a long explanation on hover.
pub(super) fn help(id: &'static str, text: &str, set: Set, z: f32) -> Stateful<Div> {
    div().placed(id).flex_none().size(tall(24. * z)).cursor(woke_ui::cursors::HELP).child(canvas(|_, _, _| (), move |b, _, w, _| if let Some(img) = set.get("info") { art::whole(w, &img, b) }).size_full()).tooltip_show_delay(std::time::Duration::ZERO).tooltip(woke_ui::widgets::help_tip(text.to_string()))
}

/// A row of a menu.
pub(super) fn choice(id: impl Into<ElementId>, a: &Choice) -> Stateful<Div> { choice_line(id, a).when(!a.disabled, |d| d.hover(|s| s.bg(ACCENT_SOFT))) }

/// Unlit under the mouse: for a menu that says itself which line is on.
pub(super) fn choice_line(id: impl Into<ElementId>, a: &Choice) -> Stateful<Div> {
    div().placed(id).flex().items_center().gap(px(8.)).h(woke_ui::look::row_height()).px(px(8.)).rounded(px(2.)).body(MD).text_color(FG)
        .map(|d| if a.disabled { d.opacity(0.45) } else { d.cursor_pointer() })
        .child(div().w(px(16.)).flex_none().flex().justify_center().child(icon(glyph(sign(&a.icon)), SM).text_color(DIM)))
        .child(whole("label", a.label.clone()).flex_1())
        .when(a.checked, |d| d.child(icon(glyph("fa-check"), XS).text_color(ACCENT)))
}

impl Play {
    /// While an icon keeps its card shut (`Core::quiet`): the mouse may leave before the icon knew it was there.
    pub(super) fn left_yet(&self, cx: &Context<Self>) -> Option<impl IntoElement + use<>> {
        let id = self.core.quiet().filter(|_| self.core.active)?;
        let me = cx.entity().downgrade();
        Some(canvas(|_, _, _| (), move |_, _, w, _| w.on_mouse_event(move |e: &MouseMoveEvent, phase, _, cx| {
            if !phase.capture() { return }
            let _ = me.update(cx, |p, cx| if p.icons.borrow().get(&id).is_some_and(|b| !b.contains(&e.position)) { p.core.mouse_left(); cx.notify() });
        })).absolute().size_0())
    }
    pub(super) fn ears(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        self.drag.as_ref()?;
        let me = cx.entity();
        Some(canvas(|_, _, _| (), move |_, _, w, _| {
            let it = me.clone();
            w.on_mouse_event(move |e: &MouseMoveEvent, phase, w, cx| if phase.capture() {
                let held = e.pressed_button == Some(MouseButton::Left);
                it.update(cx, |this, cx| if held { this.drag_to(e.position, w.viewport_size(), cx) } else { this.drop(cx) });
            });
            w.on_mouse_event(move |_: &MouseUpEvent, phase, _, cx| if phase.capture() { me.update(cx, |this, cx| this.drop(cx)) });
        }).absolute().size_full().into_any_element())
    }
    /// Notes where a part was laid out, and that the mouse is wanted there.
    pub(super) fn area(&self, s: Spot, takes: bool, keep: impl Fn(Bounds<Pixels>) + 'static) -> AnyElement {
        let areas = self.areas.clone();
        canvas(move |b, w, _| {
            keep(b);
            let (z, screen) = (w.scale_factor(), w.viewport_size());
            // A scrolled or half hidden part answers only where it's seen.
            let b = b.intersect(&w.content_mask().bounds).intersect(&Bounds { origin: Point::default(), size: screen });
            if b.size.width <= px(0.) || b.size.height <= px(0.) { return }
            let real = |v: Pixels, up: bool| DevicePixels(if up { (f32::from(v) * z).ceil() } else { (f32::from(v) * z).floor() } as i32);
            let (l, t, r, d) = (real(b.left(), false), real(b.top(), false), real(b.right(), true), real(b.bottom(), true));
            areas.borrow_mut().push(HitArea { id: s.number(), rect: bounds(point(l, t), size(r - l, d - t)), takes });
        }, |_, _, _, _| ()).absolute().inset_0().into_any_element()
    }
    /// Notes that this part is over the windows, with so much around it: a page of another site in one has to
    /// make room, as that is a window of its own over all of ours.
    pub(super) fn lifts(&self, around: f32) -> AnyElement {
        let lifted = self.lifted.clone();
        canvas(move |b, w, _| if b.size.width > px(0.) && b.size.height > px(0.) { lifted.borrow_mut().push(b.dilate(px(around)).map(|v| v * w.zoom())) }, |_, _, _, _| ()).absolute().inset_0().into_any_element()
    }
    pub(super) fn icon(&self, g: &Group, marks: &marks::Marks, cx: &mut Context<Self>) -> AnyElement {
        let (id, l) = (g.host.id, &g.host.look);
        let (hot, set) = (self.core.is_open(id) || self.core.menu() == Some(id), self.set());
        let lit = hot || l.glow;
        let beside = !l.readouts.is_empty();
        let edge = |lit: bool| {
            let mut e = vec![shadow(0., 0., 0., 1., ca(0, 0.7), false), shadow(0., 0., 0., 1., if lit { c(0xa8834c) } else { SLOT_LINE }, true)];
            if lit { e.extend([shadow(0., 0., 12., 0., ca(0xd6a050, 0.45), true), shadow(0., 0., 8., 0., ca(0xd6a050, 0.35), false)]) }
            e
        };
        let slot = div().relative().flex_none().size(px(SLOT)).flex().items_center().justify_center()
            .map(|d| if !beside { d.bg(ca(0x18110a, 0.45)).shadow(edge(lit)) } else if lit { d.shadow(vec![shadow(0., 0., 0., 1., c(0xa8834c), true), shadow(0., 0., 12., 0., ca(0xd6a050, 0.45), true)]) } else { d.child(div().absolute().right_0().top_0().h_full().w(px(1.)).bg(SLOT_LINE)) })
            .child(carved::slot_art(lit, set).group_hover(SharedString::from(id), |s| s.opacity(0.75)))
            .child(div().relative().text_color(ACCENT).child(tool_icon(l.art.as_deref(), sign(&l.icon), 22., 13.)));
        let (icons, rz) = (self.icons.clone(), self.row_zoom());
        let badge = l.badge.as_ref().filter(|b| !b.is_empty());
        let ground = |t: Tone| match t { Tone::Up => (UP, c(0x0d1f13)), Tone::Down => (DOWN, c(0xffffff)), Tone::Warn => (WARN, c(0x1a1408)), _ => (GOLD, c(0x1a1408)) };
        let words = |t: Option<Tone>| match t { Some(Tone::Up) => UP, Some(Tone::Down) => DOWN, Some(Tone::Dim) => DIM, _ => FG };
        let active = self.core.active;
        let body = div().id(SharedString::from(id)).group(SharedString::from(id)).relative().flex().items_center().h(px(SLOT)).cursor_default()
            .when(beside, |d| d.gap(px(9.)).pr(px(10. + if l.badge.is_some() { (gpui::text_scale() - 1.).max(0.) * 60. } else { 0. })).bg(ca(0x18110a, 0.55)).shadow(edge(false)).opacity(if hot { 1. } else { 0.85 }).hover(|s| s.opacity(1.)))
            .occlude()
            .child(self.area(Spot::Icon(id), true, move |b| { icons.borrow_mut().insert(id, outside(b, rz)); }))
            .child(slot)
            .children(l.progress.map(ring))
            .children(l.readouts.iter().enumerate().map(|(i, r)| whole(("readout", i), r.text.clone()).num(px(12.)).text_color(words(r.tone)).max_w(px(288.)).min_w(px(r.min_ch * 7.2))))
            .on_hover(cx.listener(move |this, on: &bool, _, cx| this.hover(Spot::Icon(id), *on, cx)))
            // The mouse was on it before the overlay opened: that's no coming, so `on_hover` says nothing.
            .on_mouse_move(cx.listener(move |this, _, _, cx| if this.core.active && !this.core.is_over(Spot::Icon(id)) { this.hover(Spot::Icon(id), true, cx) }))
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, e: &MouseDownEvent, _, cx| {
                cx.stop_propagation();
                this.was_drag = false;
                if this.core.active { this.drag = Some(Drag::Icon { id, from: e.position * rz, moving: false }); cx.notify() }
                this.down(id, cx)
            }))
            .on_mouse_down(MouseButton::Right, cx.listener(move |this, _, _, cx| { cx.stop_propagation(); this.with(cx, |c| c.right(id)) }))
            .on_click(cx.listener(move |this, _, _, cx| this.up(id, cx)))
            .when(l.wheel, |d| d.on_scroll(cx.listener(move |this, e: &ScrollEvent, _, cx| {
                if !e.modifiers.control { this.wheel(id, "wheel", e, cx) }
            })))
            // Its name and what its clicks do, once the overlay is open: while you play the card says it.
            .when(active && !hot && !self.core.is_quiet(id) && self.core.sorting.is_none() && self.sheet.is_none(), |d| d.tooltip(tip_acts(l.title.clone(), [l.wm_id.map(|_| (Act::Click, "Open".into())), Some((Act::Right, "Menu".into())), l.wheel.then(|| (Act::Wheel, "Step through".into())), Some((Act::Drag, "Move".into()))].into_iter().flatten().collect(), None)));
        // As pale as its icon.
        let over = div().relative().size_full().when(beside && !hot && !self.core.is_over(Spot::Icon(id)), |d| d.opacity(0.85))
            .children(l.stack.as_ref().filter(|_| badge.is_none()).map(|s| {
                let colour = match s.tone { Some(Tone::Up) => c(0x8fe39c), Some(Tone::Down) => c(0xff8a7d), _ => c(0xffffff) };
                div().absolute().left(px(-15.)).bottom(px(-4.)).w(px(60.)).flex().justify_center().num(px(11.)).bold().line_height(px(11.)).text_color(colour).child(woke_ui::widgets::shaded(s.text.clone().into()))
            }))
            .children(badge.map(|b| {
                let (bg, fg) = ground(l.tone);
                div().absolute().top(px(-5.)).right(px(-5.)).min_w(tall(16.)).h(tall(16.)).px(px(4.)).flex().justify_center().rounded(px(8.)).bg(bg).border_1().border_color(c(0)).shadow(vec![shadow(0., 0., 0., 1., FRAME_HI, false)])
                    .num(XS).bold().line_height(px(14.)).text_color(fg).whitespace_nowrap().child(b.clone())
            }))
            .children(l.price.as_deref().filter(|_| badge.is_none()).map(|p| {
                let (bg, fg) = ground(l.tone);
                div().absolute().top(px(-5.)).right(px(-8.)).h(tall(16.)).px(px(4.)).flex().items_center().rounded(px(8.)).bg(bg).border_1().border_color(c(0)).shadow(vec![shadow(0., 0., 0., 1., FRAME_HI, false)])
                    .bold().text_color(fg).child(crate::price(p, self.core.world.poe2(), 0.8))
            }))
            .children(l.led.map(|led| {
                let (colour, glows) = match led { Led::On => (UP, true), Led::Warn => (WARN, false), Led::Error => (DOWN, true) };
                div().absolute().bottom(px(-1.)).right(px(-1.)).size(px(8.)).rounded_full().bg(colour).border_1().border_color(PANEL).when(glows, |d| d.shadow(vec![shadow(0., 0., 5., 0., colour, false)]))
            }))
            .when(self.core.pins.has(id), |d| d.child(div().absolute().top(px(-5.)).left(px(-5.)).child(icon(glyph("fa-thumbtack"), XS).text_color(ACCENT))));
        // The row moves under one that is dragged: it is faint where it would come to stand.
        let (pale, held) = (self.core.is_pale(id), if self.core.sorting == Some(id) { 0.45 } else { 1. });
        div().relative().flex_none().opacity(held).child(paled(id, pale, div().child(own(body)))).child(marks.later(div().absolute().inset_0().opacity(held).child(paled(format!("{id} marks"), pale, div().size_full().child(own(over)))))).into_any_element()
    }
    /// Where an icon stands in the row, as last laid out.
    pub(super) fn in_row(&self, id: Id) -> Option<Bounds<Pixels>> {
        let row = self.row.get();
        self.icons.borrow().get(&id).filter(|b| b.size.width > px(0.) && row.size.width > px(0.)).map(|b| Bounds::new(b.origin - row.origin, b.size))
    }
    /// The icon's card, or its menu: on the side with room. `of`: its icon in the row, `row`: where that is drawn now.
    /// Not inside the row: that may be raised itself, and what is raised inside something raised takes the clicks of menus drawn over it.
    pub(super) fn popup(&self, g: &Group, of: Option<Bounds<Pixels>>, row: Point<Pixels>, screen: Size<Pixels>, raised: bool, cx: &mut Context<Self>) -> AnyElement {
        let id = g.host.id;
        let at = of.map(|b| Bounds::new(row + b.origin, b.size)).unwrap_or_default();
        let vertical = Row::of(&self.core.world.settings.borrow()).place().vertical;
        let (low, far) = (at.top() > screen.height * 0.55, at.left() > screen.width * 0.6);
        let place = div().absolute().map(|d| match (vertical, low, far) {
            (false, true, _) => d.bottom(relative(1.)).pb(px(GAP)), (false, false, _) => d.top(relative(1.)).pt(px(GAP)),
            (true, _, true) => d.right(relative(1.)).pr(px(GAP)), (true, _, false) => d.left(relative(1.)).pl(px(GAP)),
        }).map(|d| match (vertical, low, far) { (false, _, true) => d.right_0(), (false, _, false) => d.left_0(), (true, true, _) => d.bottom_0(), (true, false, _) => d.top_0() });
        let menu = self.core.menu() == Some(id);
        let (spot, width) = if menu { (Spot::Menu(id), 284.) } else { (Spot::Card(id), g.host.look.card_width) };
        let cards = self.cards.clone();
        let inside = if menu { self.menu(g, cx) } else { self.card(g, cx) };
        let sheet =
            card_window(self.set()).id(("card", spot.number() as usize)).w(px(width)).child(self.area(spot, true, move |b| { cards.borrow_mut().insert(id, b); }))
                .child(woke_ui::look::dented(div().id("inside").track_scroll(&self.scroll(spot)).max_h(screen.height * 0.7 - px(2. * THIN)).overflow_y_scroll().child(inside)))
                .on_hover(cx.listener(move |this, _, w, cx| { let at = w.mouse_position(); this.on_card(id, at, cx) }))
                // Back from a page the toolkit takes it for never gone, see `mouse_gone`.
                .on_mouse_move(cx.listener(move |this, e: &MouseMoveEvent, _, cx| if this.core.active && !this.core.is_over(spot) { this.on_card(id, e.position, cx) }))
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation());
        // A menu wears the player's own colours, a card doesn't.
        let sheet = if menu { woke_ui::look::frame(1., sheet).into_any_element() } else { sheet.into_any_element() };
        // Its icon's place isn't known the first time.
        let by = div().absolute().left(at.left()).top(at.top()).w(at.size.width).h(at.size.height).when(of.is_none(), |d| d.opacity(0.));
        let shown = raised && of.is_some();
        let by = by.child(place.child(div().relative().child(sheet).when(shown, |d| d.child(self.lifts(0.)))));
        // One held open goes under the windows with its icon.
        if raised { deferred(by).with_priority(2).into_any_element() } else { by.into_any_element() }
    }
    pub(super) fn head(&self, l: &Look, acts: Vec<AnyElement>, z: f32) -> Div {
        let room = match acts.len() { 0 => 12., 1 => 32., _ => 58. } * z;
        div().relative().flex().items_center().justify_center().gap(px(6. * z)).px(px(room)).py(px(4. * z)).mb(px(1.)).label(px(15. * z)).text_color(GOLD)
            .child(tool_icon(l.art.as_deref(), sign(&l.icon), 20. * z, 15. * z))
            .child(whole("title", l.title.clone()))
            .child(div().absolute().right(px(6. * z)).top_0().h_full().flex().items_center().gap(px(1.)).children(acts))
            .child(div().absolute().left(px(12. * z)).right(px(12. * z)).bottom(px(-1.)).h(px(1.)).bg(GOLD_FADE))
    }
    pub(super) fn head_button(id: &'static str, sign: &str, name: &str, z: f32) -> Stateful<Div> {
        div().placed(id).px(px(6. * z)).py(px(2. * z)).rounded(px(2.)).text_color(DIM).cursor_pointer().hover(|s| s.text_color(FG).bg(ACCENT_SOFT)).child(icon(glyph(sign), px(11. * z))).tooltip(tip(name.to_string()))
    }
    pub(super) fn scroll(&self, area: Spot) -> ScrollHandle { self.scrolls.borrow_mut().entry(area.number()).or_default().clone() }
    /// A card's inside, and those of the icons folded into it. `area`: what it scrolls in.
    pub(super) fn inside(&self, id: Id, area: Spot, z: f32, cx: &Context<Self>) -> AnyElement {
        let ink = Ink { scroll: Some(self.scroll(area)), ..self.ink(id, z, cx) };
        match self.core.tool(id) {
            // Which card was pressed, and where: a menu of one of its items opens there.
            Some(t) => div().id(("inside", row::order(id)))
                .capture_any_mouse_down(cx.listener(move |this, e: &MouseDownEvent, _, _| (this.press_at, this.pressed, this.menu_of) = (e.position, Some((id, e.button == MouseButton::Right)), Some(id))))
                .child(t.card(&self.core.world, &ink)).into_any_element(),
            None => match self.core.page_card(id) { Some(p) => p.draw(&ink), None => div().h(px(24. * z)).into_any_element() },
        }
    }
    pub(super) fn card(&self, g: &Group, cx: &mut Context<Self>) -> AnyElement {
        let (id, l) = (g.host.id, &g.host.look);
        let mut acts: Vec<AnyElement> = vec![];
        if let Some(h) = &l.head {
            let (act, arg) = (h.act.clone(), h.arg.clone());
            acts.push(Self::head_button("head", sign(&h.icon), &h.label, 1.).on_click(cx.listener(move |this, _, _, cx| this.with(cx, |c| c.act(id, &act, &arg)))).into_any_element());
        }
        acts.push(Self::head_button("pin", "fa-thumbtack", "Pin on screen", 1.).on_click(cx.listener(move |this, _, w, cx| {
            let (screen, at) = (w.viewport_size(), this.cards.borrow().get(&id).copied());
            let at = at.map(|b| super::super::pins::Spot { x: f64::from(b.left() / screen.width) * 100., y: f64::from(b.top() / screen.height) * 100. });
            this.with(cx, |c| c.pin(id, at));
        })).into_any_element());
        div().child(self.head(l, acts, 1.)).child(self.inside(id, Spot::Card(id), 1., cx))
            .children(g.extras.iter().map(|e| div()
                .child(div().flex().items_center().gap(px(4.)).px(px(12.)).pt(px(4.)).pb(px(2.)).border_t_1().border_color(LINE).label(MD).text_color(FAINT).child(tool_icon(e.look.art.as_deref(), sign(&e.look.icon), 14., 13.)).child(e.look.title.clone()))
                .child(self.inside(e.id, Spot::Card(id), 1., cx))))
            .when(l.wm_id.is_some(), |d| d.child(
                div().placed("open").flex().items_center().gap(px(6.)).px(px(12.)).py(px(4.)).border_t_1().border_color(LINE).label(MD).text_color(GOLD).cursor_pointer().hover(|s| s.bg(ACCENT_SOFT).text_color(GOLD_HI))
                    .child(format!("Open {}", self.core.name(id))).child(icon(glyph("fa-external-link-alt"), px(10.4)))
                    .on_click(cx.listener(move |this, _, _, cx| this.with(cx, |c| c.open_window(id))))))
            .into_any_element()
    }
    pub(super) fn menu(&self, g: &Group, cx: &mut Context<Self>) -> AnyElement {
        let (id, l) = (g.host.id, &g.host.look);
        let line = || div().h(px(1.)).mx(px(2.)).my(px(4.)).bg(LINE);
        let mut rows: Vec<AnyElement> = vec![];
        for (i, a) in l.menu.iter().enumerate() {
            let (act, arg, off) = (a.act.clone(), a.arg.clone(), a.disabled);
            rows.push(choice(("own", i), a).when(!off, |d| d.on_click(cx.listener(move |this, _, _, cx| this.with(cx, |c| { c.close(); c.act(id, &act, &arg) })))).into_any_element());
        }
        let pinned = self.core.pins.has(id);
        rows.push(choice("pin-card", &Choice::new(if pinned { "Unpin card" } else { "Pin card on screen" }, "fas fa-thumbtack", "").checked(pinned)).on_click(cx.listener(move |this, _, w, cx| {
            if pinned { return this.with(cx, |c| c.unpin(id)) }
            let (screen, at) = (w.viewport_size(), this.icons.borrow().get(&id).copied().unwrap_or_default());
            // Beside its icon; above one low on the screen, once its height is known (`pins`).
            let y = if at.top() > screen.height * 0.55 { at.top() - screen.height * 0.4 } else { at.bottom() + px(GAP) };
            let at = super::super::pins::Spot { x: f64::from(at.left() / screen.width) * 100., y: f64::from(y / screen.height) * 100. };
            if f32::from(y) < f32::from(this.icons.borrow().get(&id).copied().unwrap_or_default().top()) { this.above = Some((id, this.icons.borrow().get(&id).copied().unwrap_or_default().top())) }
            this.with(cx, |c| c.pin(id, Some(at)));
        })).into_any_element());
        if l.wm_id.is_some() { rows.push(choice("open-window", &Choice::new(format!("Open {}", self.core.name(id)), "fas fa-expand-alt", "")).on_click(cx.listener(move |this, _, _, cx| this.with(cx, |c| c.open_window(id)))).into_any_element()) }
        rows.push(line().into_any_element());
        rows.push(div().px(px(8.)).pt(px(2.)).pb(px(4.)).text_size(SM).text_color(DIM).child("Dismiss this icon").into_any_element());
        // The toolkit speaks up only when something is wrong: never for good.
        let ways = [(self.core.here(), For::Here), ("30 min".into(), For::HalfHour), ("Today".into(), For::Today), ("Always".into(), For::Always)];
        rows.push(div().flex().flex_wrap().gap(px(4.)).px(px(4.)).pb(px(4.)).children(ways.into_iter().filter(|w| w.1 != For::Always || id != "toolkit").enumerate().map(|(i, (name, how))| {
            div().placed(("dismiss", i)).flex_1().flex().justify_center().items_center().h(tall(25.)).px(px(7.)).border_1().border_color(CHIP_LINE).rounded(px(2.)).bg(CHIP_GROUND).label(MD).text_color(DIM).whitespace_nowrap().cursor_pointer()
                .hover(|s| s.text_color(GOLD_HI).border_color(FRAME_HI)).child(name).on_click(cx.listener(move |this, _, _, cx| this.with(cx, |c| c.dismiss(id, how))))
        })).into_any_element());
        let peeks = row::PEEKS.contains(&id) && Row::of(&self.core.world.settings.borrow()).all_peeks();
        let module = self.core.module(id);
        if peeks || module.is_some() { rows.push(line().into_any_element()) }
        if peeks {
            let on = Row::of(&self.core.world.settings.borrow()).peeks(id);
            rows.push(choice("peeks", &Choice::new("No pop-ups from this", "fas fa-bell-slash", "").checked(!on)).on_click(cx.listener(move |this, _, _, cx| this.with(cx, |c| { c.close(); c.world.change(|s| row::set_peeks(s, id, !on)) }))).into_any_element());
        }
        if let Some((_, name)) = module {
            rows.push(choice("off", &Choice::new(format!("Turn off {name}"), "fas fa-power-off", "")).text_color(DOWN).on_click(cx.listener(move |this, _, _, cx| this.with(cx, |c| c.turn_off(id)))).into_any_element());
        }
        div().p(px(4.)).children(rows).into_any_element()
    }
    /// The messages beside the row.
    pub(super) fn shelf(&self, screen: Size<Pixels>, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.core.row_on() || self.core.silent().is_some() { return None }
        let rz = self.row_zoom();
        let screen = screen.map(|v| v / rz);
        let now = self.core.world.now;
        let steady: Vec<(Id, &super::super::look::Steady)> = self.core.groups().iter().flat_map(|g| std::iter::once(g.host).chain(g.extras.iter().copied()).filter_map(|s| Some((s.id, s.look.steady.as_ref()?)))).collect();
        let (lines, more) = self.core.lines();
        if steady.is_empty() && lines.is_empty() { return None }
        let place = Row::of(&self.core.world.settings.borrow()).place();
        let (side, end) = (shelf::side(place), shelf::align_end(place));
        let mut buttons = 0;
        let mut button = |d: Stateful<Div>| { buttons += 1; let s = Spot::Button(buttons); d.relative().child(self.area(s, true, |_| ())).occlude() };
        let mut rows: Vec<Div> = vec![];
        let base = || div().relative().flex().items_center().gap(px(6.)).pl(px(4.)).pr(px(4.)).pt(px(2.)).pb(px(3.)).min_h(px(26.)).min_w_0();
        let face = |id: Id, n: usize, cx: &mut Context<Self>| {
            let l = self.core.look(id);
            div().placed(("shelf-icon", n)).size(px(20.)).flex_none().flex().items_center().justify_center().text_color(ACCENT).cursor_pointer()
                .children(l.map(|l| tool_icon(l.art.as_deref(), sign(&l.icon), 16., 11.))).when_some(l, |d, l| d.tooltip(tip(format!("Open {}", l.title)))).on_click(cx.listener(move |this, _, _, cx| this.with(cx, |c| c.hold(id))))
        };
        // All of a line opens its icon's card, not only the picture before it.
        let opens = |id: Id, n: usize, key: String, words: AnyElement, cx: &mut Context<Self>| div().placed(("shelf-open", n)).flex_1().min_w_0().flex().flex_col().cursor_pointer().hover(|s| s.text_color(GOLD_HI)).child(words)
            .on_click(cx.listener(move |this, _, _, cx| this.with(cx, |c| c.open_line(id, &key))));
        let cross = |n: usize, what: &'static str| div().placed(("shelf-close", n)).tooltip(tip(what)).size(px(22.)).flex_none().flex().items_center().justify_center().rounded(px(2.)).text_color(DIM).opacity(0.6).cursor_pointer().hover(|s| s.opacity(1.).bg(crate::PANEL_3).text_color(FG)).child(icon(glyph("fa-times"), px(11.5)));
        let mut n = 0;
        let raised = self.raised();
        for (id, s) in steady {
            n += 1;
            let mut d = base().bg(ca(0xd4a64a, 0.07)).child(button(face(id, n, cx)))
                .child(button(opens(id, n, String::new(), div().flex().flex_col().child(whole(("shelf-text", n), s.text.clone()).text_color(ACCENT)).children(s.sub.as_ref().map(|t| whole(("shelf-sub", n), t.clone()).text_size(XS).text_color(DIM))).into_any_element(), cx)));
            if self.core.asking == Some(id) {
                d = d.child(div().text_color(DIM).child("Hide"));
                for (i, a) in s.menu.iter().enumerate() {
                    let (act, arg) = (a.act.clone(), a.arg.clone());
                    d = d.child(button(crate::plate(self.set(), ("hide", n * 10 + i), a.label.clone()).on_click(cx.listener(move |this, _, _, cx| this.with(cx, |c| { c.asking = None; c.act(id, &act, &arg) })))));
                }
                d = d.child(button(cross(n, "Keep it").on_click(cx.listener(|this, _, _, cx| this.with(cx, |c| c.asking = None)))));
            } else if !s.menu.is_empty() { d = d.child(button(cross(n, "Hide this line").on_click(cx.listener(move |this, _, _, cx| this.with(cx, |c| c.asking = Some(id)))))) }
            rows.push(d);
        }
        let all = lines.len();
        for (id, m) in lines {
            n += 1;
            let key = m.key.clone();
            // How much of its time is left.
            let left = m.until.is_finite().then(|| ((m.until - now) / m.ms).clamp(0., 1.) as f32);
            rows.push(base().child(button(face(id, n, cx))).child(button(opens(id, n, m.key.clone(), whole(("shelf-text", n), m.text.clone()).into_any_element(), cx)))
                .children(shelf::countdown(&m, now).map(|t| div().id(("shelf-secs", n)).num(XS).text_color(FAINT).tooltip(tip("Goes in")).child(t)))
                .child(button(cross(n, "Close").on_click(cx.listener(move |this, _, _, cx| this.with(cx, |c| c.close_line(id, &key))))))
                .children(left.map(|f| div().absolute().left_0().bottom_0().h(px(2.)).w(relative(f)).bg(ca(0xd4a64a, 0.6)))));
        }
        let fold = if more > 0 { Some(format!("+{more} more")) } else { (self.core.all_lines && all > shelf::SHOWN).then(|| "Show fewer".to_string()) };
        if let Some(t) = fold {
            let open = more > 0;
            rows.push(div().flex().child(button(div().id("more").pl(px(4.)).pr(px(8.)).pt(px(2.)).pb(px(3.)).text_color(ACCENT).cursor_pointer().hover(|s| s.underline()).child(t).on_click(cx.listener(move |this, _, _, cx| this.with(cx, |c| c.all_lines = open))))));
        }
        let rows = rows.into_iter().enumerate().map(|(i, d)| d.when(i > 0, |d| d.border_t_1().border_color(ca(0xd4a64a, 0.1))));
        let (seen, me, was) = (self.shelf.clone(), cx.entity().downgrade(), self.shift);
        let strip = div().relative().left(px(was)).min_w(px(256.)).max_w(px(512.)).flex().flex_col().text_size(px(12.)).text_color(FG).bg(ca(0x120d08, 0.82))
            .shadow(vec![shadow(0., 0., 0., 1., ca(0, 0.7), false), shadow(0., 0., 0., 1., SLOT_LINE, true)]).children(rows)
            // Slid back in where a long line runs off the screen.
            .child(canvas(move |b, w, cx| {
                seen.set(outside(b, rz));
                let (l, r) = (f32::from(b.left()) - was, f32::from(b.right()) - was);
                let mut s = (f32::from(screen.width) - EDGE - r).min(0.);
                if l + s < EDGE { s = EDGE - l }
                if (s - was).abs() > 0.5 { w.defer(cx, move |_, cx| { let _ = me.update(cx, |this, cx| { this.shift = s.round(); cx.notify() }); }) }
            }, |_, _, _, _| ()).absolute().inset_0());
        let place = div().absolute().flex().map(|d| match side { Side::Below => d.top(relative(1.)).pt(px(GAP)), Side::Above => d.bottom(relative(1.)).pb(px(GAP)), Side::Right => d.left(relative(1.)).pl(px(GAP)).top(px(22.)), Side::Left => d.right(relative(1.)).pr(px(GAP)).top(px(22.)) })
            .map(|d| match (side, end) { (Side::Below | Side::Above, true) => d.right(px(22.)), (Side::Below | Side::Above, false) => d.left(px(22.)), _ => d });
        Some(place.child(div().relative().child(own(strip)).when(raised, |d| d.child(div().absolute().inset_0().left(px(was)).right(px(-was)).child(self.lifts(1.))))).into_any_element())
    }
    /// Over the windows, and not under them: over the game, or with the mouse on it or a card open (Dock.vue `under`).
    pub(super) fn raised(&self) -> bool { !self.core.active || self.core.busy() }
    /// The row with its messages, and the cards and menus of its icons.
    pub(super) fn row(&mut self, screen: Size<Pixels>, window: &mut Window, cx: &mut Context<Self>) -> Option<(AnyElement, Vec<AnyElement>)> {
        let active = self.core.active;
        let place = Row::of(&self.core.world.settings.borrow()).place();
        let ids: Vec<Id> = self.core.groups().iter().map(|g| g.host.id).collect();
        if ids.is_empty() && (!active || self.core.blocked || !self.core.row_on()) { self.row.set(Bounds::default()); self.icons.borrow_mut().clear(); return None }
        self.icons.borrow_mut().retain(|id, _| ids.contains(id));
        let size = self.row.get().size;
        self.unseen = size.width == px(0.);
        let rz = self.row_zoom();
        let (x, y) = row::spot(place, (size.width.into(), size.height.into()), self.middle, (screen.width.into(), screen.height.into()));
        // Always takes its room, so the icons don't move when the overlay opens.
        let grip = div().placed("row-grip").flex_none().flex().items_center().justify_center().map(|d| if place.vertical { d.w(px(30.)).h(px(16.)) } else { d.w(px(16.)).h(px(30.)) }).when(active, |d| d
            .rounded(px(2.)).text_color(FAINT).cursor_grab().hover(|s| s.text_color(FG).bg(PANEL)).child(icon(if place.vertical { '\u{f58d}' } else { glyph("fa-grip-vertical") }, MD)).tooltip(tip_acts("Icon row", Act::read("drag:Move|dbl:Stand on its side|right:Dismissed icons"), None))
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, e: &MouseDownEvent, _, cx| {
                cx.stop_propagation();
                this.drag = Some(Drag::Row { grab: e.position * rz - this.row.get().origin, from: e.position * rz, moving: false });
                if e.click_count == 2 { this.drag = None; this.with(cx, |c| c.world.change(row::flip)) }
                cx.notify();
            }))
            .on_mouse_down(MouseButton::Right, cx.listener(move |this, e: &MouseDownEvent, _, cx| { cx.stop_propagation(); this.grip_menu = Some(GripMenu { at: e.position * rz, lit: None }); cx.notify() })));
        let (plus, signs) = self.signs(place.vertical, (x, y), screen, cx);
        let marks = marks::Marks::default();
        let icons: Vec<AnyElement> = ids.iter().filter_map(|id| cx.part_if_any(self, window, |t, _, cx| { let groups = t.core.groups(); let g = groups.iter().find(|g| g.host.id == *id)?; Some(t.icon(g, &marks, cx)) })).collect();
        let raised = self.raised();
        let open: Vec<Id> = ids.into_iter().filter(|id| self.core.is_open(*id) || self.core.menu() == Some(*id)).collect();
        let popups = open.into_iter().filter_map(|id| cx.part_if_any(self, window, |t, _, cx| {
            let of = t.in_row(id);
            t.hung.push((id, of));
            let groups = t.core.groups();
            Some(t.popup(groups.iter().find(|g| g.host.id == id)?, of, point(px(x), px(y)), screen, raised, cx))
        })).collect();
        let shelf = cx.part_if_any(self, window, |t, _, cx| t.shelf(screen, cx));
        let seen = self.row.clone();
        let row = div().absolute().left(px(x / rz)).top(px(y / rz)).flex().gap(px(GAP)).map(|d| if place.vertical { d.flex_col().items_center() } else { d.items_start() })
            // Its place is known once it was laid out.
            .when(size.width == px(0.), |d| d.opacity(0.))
            .child(canvas(move |b, _, _| seen.set(outside(b, rz)), |_, _, _, _| ()).absolute().inset_0())
            .when(!active && Row::of(&self.core.world.settings.borrow()).fades(), |d| d.child(div().absolute().inset(px(-NEAR)).child(self.area(Spot::Near, false, |_| ()))))
            // Its badges stand out a little.
            .when(raised && size.width > px(0.), |d| d.child(self.lifts(6.)))
            .when(active, |d| d.child(self.sizer(cx)))
            .child(own(grip)).children(icons).child(own(plus)).children(signs.map(own)).child(marks.drawn()).children(shelf);
        let row = zoomed(rz, row);
        let row = if raised { deferred(row).with_priority(1).into_any_element() } else { row.into_any_element() };
        Some((row, popups))
    }
    /// The grip's menu: icons put away, to bring back.
    pub(super) fn grip_layer(&self, screen: Size<Pixels>, cx: &mut Context<Self>) -> Option<AnyElement> {
        let GripMenu { at, lit } = self.grip_menu?;
        // One line lit at a time, the mouse's or the arrow keys'.
        let line = |i: usize, id: ElementId, c: &Choice, cx: &mut Context<Self>| choice_line(id, c).when(lit == Some(i), |d| d.bg(ACCENT_SOFT))
            .on_mouse_move(cx.listener(move |this, _, _, cx| if let Some(m) = &mut this.grip_menu && m.lit != Some(i) { m.lit = Some(i); cx.notify() }))
            .on_click(cx.listener(move |this, _, _, cx| this.grip_pick(i, cx))).into_any_element();
        let away = self.core.away();
        let mut rows: Vec<AnyElement> = away.iter().enumerate().map(|(i, (id, left))| {
            let name = self.core.name(id);
            line(i, (*id).into(), &Choice::new(format!("{name} · {left}"), "fas fa-eye", ""), cx)
        }).collect();
        if !rows.is_empty() { rows.push(div().h(px(1.)).mx(px(2.)).my(px(4.)).bg(LINE).into_any_element()) }
        rows.push(line(away.len(), "row-settings".into(), &Choice::new("Icon row settings", "fas fa-cog", ""), cx));
        let up = at.y > screen.height / 2.;
        Some(deferred(div().absolute().inset_0().child(div().id("grip-away").absolute().inset_0().occlude().on_any_mouse_down(cx.listener(|this, _, _, cx| { cx.stop_propagation(); this.grip_menu = None; cx.notify() })))
            .child(div().absolute().left(at.x.min(screen.width - px(280.)).max(px(EDGE))).map(|d| if up { d.bottom(screen.height - at.y) } else { d.top(at.y) }).child(woke_ui::parts::moves::menu("menu comes", window(self.set()).child(self.lifts(0.)).child(div().p(px(4.)).min_w(px(200.)).children(rows)))))).with_priority(3).into_any_element())
    }
    /// What was just done, with its Undo: by the icon it was about, or where it belongs.
    /// Those that would cover each other stand in one column, the newest nearest to its place.
    pub(super) fn notes(&mut self, screen: Size<Pixels>, w: &mut Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        // The screen's own size: today's distances don't grow with the panels.
        self.noted = self.beside_notes();
        let far = |v: f32| px(v / self.zoom);
        let row = Some(self.row.get()).filter(|b| b.size.width > px(0.));
        let mut spots: Vec<(Pixels, Pixels, bool, Vec<AnyElement>)> = vec![];
        for n in self.core.notes.shown() {
            let icon = if let Place::Icon(id) = n.place { self.icons.borrow().get(&id).copied().filter(|b| b.size.width > px(0.)) } else { None };
            // At the foot of the screen it stands clear of a row that is there.
            let foot = || row.filter(|r| r.bottom() > screen.height - far(140.)).map(|r| Bounds::new(point(screen.width / 2., r.top()), size(px(0.), r.size.height)));
            let beside = icon.or_else(|| if matches!(n.place, Place::At(..)) { None } else { foot() });
            // About as high as it will be: lines of 38 letters beside an Undo, else 57.
            let tall = px(24. + 20. * gpui::text_scale() * n.text.chars().count().div_ceil(if n.back.is_some() { 38 } else { 57 }) as f32);
            // Above what it is about if there's room, else below.
            let (x, y, up) = match (beside, n.place) {
                (Some(b), _) if b.top() > far(10.) + tall => (b.center().x, b.top() - far(6.), true),
                (Some(b), _) => (b.center().x, b.bottom() + far(6.), false),
                (None, Place::At(x, y)) => (screen.width * x as f32, screen.height * y as f32, false),
                (None, _) => (screen.width / 2., screen.height - far(40.), true),
            };
            let line = moves::came(("note", n.n), moves::note_comes, self.note_line(n, cx)).kept(moves::key("notes", n.n)).into_any_element();
            match spots.iter_mut().find(|s| s.2 == up && (s.0 - x).abs() < px(376.) && (s.1 - y).abs() < px(46.)) { Some(s) => s.3.push(line), None => spots.push((x, y, up, vec![line])) }
        }
        let gone = moves::come_and_go("notes", self.core.notes.shown().map(|n| moves::elsewhere(n.n).goes(moves::note_goes)).collect(), w, cx);
        spots.into_iter().map(|(x, y, up, mut lines)| {
            if !up { lines.reverse() }
            // The whole of it stays on screen beside an icon near the edge.
            let left = (x - px(186.)).min(screen.width - px(376.)).max(px(4.));
            // They push the room between them and the screen's edge together before they leave the screen.
            let room = |high: Pixels| div().h(high.max(px(0.))).flex_shrink(1.).min_h_0();
            let lines = lines.into_iter().map(|l| div().flex_none().max_w_full().child(l));
            deferred(div().absolute().left(left).w(px(372.)).top(px(4.)).bottom(px(4.)).flex().flex_col().items_center().map(|d| if up { d.justify_end() } else { d.child(room(y - px(4.))) })
                .child(div().flex_none().w_full().flex().flex_col().items_center().gap(px(4.)).children(lines)).when(up, |d| d.child(room(screen.height - y - px(4.))))).with_priority(3).into_any_element()
        }).chain((!gone.is_empty()).then(|| deferred(div().absolute().children(gone)).with_priority(3).into_any_element())).collect()
    }
    pub(super) fn note_line(&self, n: &Note, cx: &mut Context<Self>) -> AnyElement {
        let id = n.n;
        let spot = Spot::Button(90 + (id % 10) as u32);
        // Without an Undo to click it takes no clicks meant for the game.
        let takes = n.back.is_some() && (n.clicks || self.core.active);
        let undo = n.back.is_some().then(|| woke_ui::widgets::undo_word(("note-undo", id)).children(woke_ui::places::spot(|| "button undo"))
            // Of a note over the game that isn't the icons' own, only the word itself takes a click.
            .when(!takes, |d| d.occlude().child(self.area(spot, true, |_| ())))
            .on_click(cx.listener(move |this, _, _, cx| { this.with(cx, |c| c.undo(Some(id))); })));
        woke_ui::widgets::note(n.text.clone(), undo).child(self.lifts(0.)).when(takes, |d| d.occlude().child(self.area(spot, true, |_| ())))
            .into_any_element()
    }
}

impl Render for Play {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let screen = window.viewport_size();
        self.zoom = window.zoom();
        self.window = Some(window.window_handle());
        self.areas.borrow_mut().clear();
        self.lifted.borrow_mut().clear();
        if let Some(w) = &self.words { w.0.borrow_mut().clear() }
        self.drawn.set(self.drawn.get() + 1);
        self.box_asked(window, cx);
        let on = window.is_window_hovered();
        if std::mem::replace(&mut self.hovered, on) && !on { let me = cx.entity(); window.defer(cx, move |_, cx| me.update(cx, |this, cx| this.mouse_gone(cx))) }
        let seen = self.core.active || self.core.found;
        self.hung.clear();
        let (row, popups) = seen.then(|| self.row(screen, window, cx)).flatten().unzip();
        let notes = self.notes(screen, window, cx);
        let menu = self.grip_layer(screen, cx);
        let summary = self.summary(seen, screen, window, cx);
        let bars = if seen { self.bars_drawn(screen, cx) } else { vec![] };
        let pins = if seen { self.pins_drawn(screen, window, cx) } else { vec![] };
        // Only to look at: the mouse there is the game's.
        let kept = self.core.kept().filter(|_| seen).map(|k| {
            // The page gave it as big as it is to be.
            let ink = self.ink("craft", 1. / self.zoom, cx);
            div().absolute().left(ink.px(k.r.0)).top(ink.px(k.r.1)).w(ink.px(k.r.2)).h(ink.px(k.r.3)).overflow_hidden().child(k.card.draw(&ink))
        });
        let me = cx.entity().downgrade();
        div().absolute().top_0().left_0().size_full().body(MD).line_height(px(20.)).text_color(FG).children(kept).children(pins).children(bars).children(row).children(popups.into_iter().flatten()).child(summary).children(notes).children(menu).children(self.sheet_layer(screen, cx)).child(self.popups.clone()).children(self.item_menu(screen, cx)).children(self.page_tip(screen, cx)).children(self.ears(cx)).children(self.press_elsewhere(cx)).children(self.left_yet(cx))
            // Drawn after all of it was laid out.
            .child(canvas(|_, _, _| (), move |_, _, w, cx| w.defer(cx, move |_, cx| { let _ = me.update(cx, |this, cx| this.laid_out(screen, cx)); })).absolute().size_0())
    }
}
