//! How the overlay is drawn: the check, the shade behind it, and all else over them.
use super::*;

/// Where the instant card and its lists start, and the room they take together.
#[derive(Debug, PartialEq)]
pub(super) struct Beside { pub card: Point<Pixels>, pub lists: Point<Pixels>, pub all: Bounds<Pixels> }
/// The instant card with its lists beyond it. The lists' height never moves the card: they start
/// level with it, and higher only as far as they'd end under the screen's bottom.
pub(super) fn beside(mouse: Point<Pixels>, card: Size<Pixels>, side: Size<Pixels>, gap: Pixels, screen: Size<Pixels>) -> Beside {
    let more = if side.height > px(0.) { side.width + gap } else { px(0.) };
    let at = instant_place(mouse, size(card.width + more, card.height), screen);
    let top = at.y.min(screen.height - side.height).max(px(0.));
    // Left of the mouse the card stays on the mouse's side.
    let (x, lists) = if at.x < mouse.x { (at.x + more, at.x) } else { (at.x, at.x + card.width + gap) };
    let end = (at.y + card.height).max(top + side.height);
    Beside { card: point(x, at.y), lists: point(lists, top), all: Bounds::new(point(at.x, top), size(card.width + more, end - top)) }
}

impl Overlay {
    /// The check, or what stands in its place, with what is beside it.
    fn check_drawn(&self, solid: f32, screen: Size<Pixels>, cx: &mut Context<Self>) -> Option<AnyElement> {
        let o = self.open.as_ref()?;
        mark("render");
        let place = match &o.shown {
            Shown::Window(Checked { view, side, right, .. }) => {
                let (f, drawn, me) = (self.standing(*right), self.drawn.clone(), cx.entity().downgrade());
                let z = self.check_zoom();
                // Under a tool's window: a click brings it up.
                let back = cx.entity().downgrade();
                let up = || { let me = back.clone(); woke_window::pressed(move |_, cx| { let _ = me.update(cx, |this, cx| this.raise(Layer::Check, cx)); }) };
                let go_back = || { let me = back.clone(); woke_window::let_go_back(move |_, cx| { let _ = me.update(cx, |this, cx| this.back_on_check(cx)); }) };
                let stand = |left: f32| div().occlude().absolute().left(px(left)).top(px(f.top as f32));
                // The list towards the screen's middle, and with a dragged window.
                let beside = if f.right { f.left as f32 - SIDE_WIDTH * z } else { (f.left + f.width) as f32 + view.hung(cx) * z };
                div().absolute().size_full()
                    .child(stand(f.left as f32).w(px(f.width as f32)).child(woke_window::site::over_as(sites::CHECK))
                        .child(look::check(z, view.draw())).child(canvas(move |b, w, cx| if drawn.replace(b).size != b.size {
                            w.defer(cx, move |_, cx| { let _ = me.update(cx, |this, _| this.redrawn()); });
                        }, |_, _, _, _| ()).absolute().top_0().left_0().size_full()).child(up()).child(go_back()))
                    .children(match &self.past { Some(p) => Some(look::check(z, p.list.clone())), None => side.clone().map(|s| look::check(z, s)) }.map(|s| {
                        let (felt, me) = (self.beside_drawn.clone(), cx.entity().downgrade());
                        stand(beside).w(px(SIDE_WIDTH * z)).child(woke_window::site::over_as(sites::CHECK)).child(s).child(up()).child(go_back()).child(canvas(move |b, w, cx| if felt.replace(b) != b {
                            w.defer(cx, move |_, cx| { let _ = me.update(cx, |this, _| if this.past.is_some() { this.redrawn() }); });
                        }, |_, _, _, _| ()).absolute().top_0().left_0().size_full())
                    }))
            }
            Shown::Rule { card, right } => {
                // Beside the game's side panel, half way down.
                let gap = px(self.gap());
                div().absolute().top_0().h_full().flex().items_center().when(*right, |d| d.right(gap)).when(!*right, |d| d.left(gap)).child(div().occlude().child(look::window(self.panel_zoom(), card.clone())))
            }
            Shown::Ready => {
                let s = self.settings.borrow();
                let text = |k: &str| s.value[k].as_str().unwrap_or("").to_string();
                div().absolute().left_0().right_0().bottom(screen.height * 0.2).flex().justify_center().child(look::window(self.panel_zoom(), woke_ui::ready::strip(&text("overlayKey"), &text("appIcon"), &crate::updates::version(), self.game == Game::Poe2)))
            }
            Shown::Card { card, mouse, size, side, side_size, .. } => {
                let mouse = point(px((mouse.0 - self.rect.x) as f32 / self.scale), px((mouse.1 - self.rect.y) as f32 / self.scale));
                let z = look::now().ui_zoom();
                let on = beside(mouse, size.get(), side_size.get(), px(CARD_GAP * z), screen);
                // Their sizes are known once laid out: they move then, the card still unseen, and the mouse is tracked into them.
                let measure = |size: &Rc<Cell<Size<Pixels>>>| {
                    let (size, overlay) = (size.clone(), cx.entity().downgrade());
                    canvas(move |b, w, cx| {
                        if size.get() == b.size { return }
                        size.set(b.size);
                        w.defer(cx, move |_, cx| { let _ = overlay.update(cx, |this, cx| this.placed(screen, cx)); });
                    }, |_, _, _, _| ()).absolute().size_full()
                };
                let back = cx.entity().downgrade();
                let go_back = || { let me = back.clone(); woke_window::let_go_back(move |_, cx| { let _ = me.update(cx, |this, cx| this.back_on_check(cx)); }) };
                div().absolute().size_full().child(div().occlude().absolute().left(on.card.x).top(on.card.y).child(look::window(z, look::barred(card.clone()))).child(measure(size)).child(go_back()))
                    .child(div().occlude().absolute().left(on.lists.x).top(on.lists.y).child(look::check(z, side.clone())).child(measure(side_size)).child(go_back()))
            }
        };
        Some(place.opacity(solid).into_any_element())
    }
    fn check_part(&self, drawn: AnyElement) -> moves::Part {
        let part = moves::part(0, drawn);
        match &self.open {
            Some(Open { shown: Shown::Window(_) | Shown::Card { .. }, .. }) if self.check_still() => part.moving(None, self.count),
            // One that only readies the pictures was never seen.
            Some(Open { fade: Some(_), comes, shown: Shown::Window(_) | Shown::Card { .. } | Shown::Rule { .. }, .. }) => part.moving(comes.clone(), self.count).goes(moves::shuts),
            Some(Open { comes, shown: Shown::Ready, .. }) => part.moving(comes.clone(), self.count).goes(moves::ready_goes),
            o => part.moving(o.as_ref().and_then(|o| o.comes.clone()), self.count),
        }
    }
    /// The shade behind the windows, and what hears a click beside them.
    fn ground_drawn(&self, cx: &mut Context<Self>) -> Vec<moves::Part> {
        if !self.active { return vec![] }
        let s = self.settings.borrow();
        // No shade behind the small poe.ninja card.
        let shade = (!matches!(&self.open, Some(Open { shown: Shown::Card { .. }, .. }))).then(|| look::backdrop(look::darkness(s.value["overlayBackground"].as_str().unwrap_or("")))).flatten();
        let closes = s.value["overlayBackgroundClose"] != false;
        let hears = div().id("ground").absolute().top_0().left_0().size_full()
            .when(closes, |d| d.on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| if !woke_ui::beside::shut_one(cx) { this.leave(cx) })));
        // Alt + wheel beside the windows, with a check open: how close its rolls have to be.
        let hears = hears.on_scroll(cx.listener(|this, e, _, cx| if let Some(p) = this.check_seen(cx) { p.update(cx, |p, cx| p.wheel_beside(e, cx)) }));
        shade.map(|s| moves::part(1, s).comes(moves::shade_comes).goes(moves::shuts)).into_iter().chain([moves::part(0, hears)]).collect()
    }
}

impl Render for Overlay {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let screen = window.viewport_size();
        woke_window::site::begin();
        woke_ui::look::draws(self.settings.borrow().poe2());
        woke_panel::set_still(self.check_still());
        self.see_tools(screen, cx);
        self.windows_in_sight(window, cx);
        window.keep_scrolled(self.kept_scrolled(cx));
        self.tips_here(cx);
        let solid = if self.pinned && !self.active && !self.hovered { 0.45 } else { 1. };
        if self.peek && !self.active {
            return div().id("overlay").track_focus(&self.keys).key_context("Overlay").size_full().children(self.carried_drawn(true, cx)).children(self.kept_drawn(cx)).children(woke_ui::places::told()).into_any_element()
        }
        let layers = self.layers_drawn(cx).into_iter().filter_map(|l| Some(match l {
            // A new check in place of the last one comes as fast as the first.
            Layer::Check => self.check_part(self.check_drawn(solid, screen, cx)?),
            Layer::Loot => moves::window(1, self.loot_drawn(screen, cx)?),
            Layer::Tool(id) => moves::window(id as u64 + 2, self.window_drawn(id, cx)?),
        })).collect();
        let windows = moves::come_and_go("windows", layers, window, cx);
        let outline = moves::come_and_go("outline", self.outline_drawn(solid, cx).into_iter().collect(), window, cx);
        let search = self.search_drawn().map(|s| moves::window(0, s)).into_iter().collect();
        let search = moves::come_and_go("search", search, window, cx);
        let ground = moves::come_and_go("shade", self.ground_drawn(cx), window, cx);
        let me = cx.entity();
        hotkey::ahead(div().id("overlay").track_focus(&self.keys), move |e, _, cx| me.update(cx, |this, cx| this.own_key(e, cx)))
            // Before what is under the mouse hears it: a click that asks the page for a tool counts anew.
            .capture_any_mouse_down(cx.listener(|this, _, _, cx| this.tools.update(cx, |t, _| t.went_elsewhere())))
            // Letters typed before the tool is there don't count, nor a key still held from the game.
            .capture_key_down(cx.listener(|this, e: &KeyDownEvent, w, cx| {
                this.keys_let_go();
                if !e.is_held && w.focused(cx).is_some_and(|f| f != this.keys) { this.tools.update(cx, |t, _| t.went_elsewhere()) }
            }))
            .on_key_down(cx.listener(|this, e: &KeyDownEvent, w, cx| {
                if this.rig_typed(&e.keystroke.key) { return cx.stop_propagation() }
                // The hotkeys are the game's, off while the overlay has the keyboard: its button names this one.
                let pin = this.pin_key().is_some_and(|k| hotkey::is(&e.keystroke, &k));
                if pin && matches!(&this.open, Some(Open { shown: Shown::Window(_), .. })) && !this.hidden && this.by_itself(cx).is_none() {
                    cx.stop_propagation();
                    if !e.is_held { this.pin_pressed(w, cx) }
                    return
                }
                let ticks = this.tick_keys().iter().position(|k| k.as_ref().is_some_and(|k| hotkey::is(&e.keystroke, k)));
                if let Some(i) = ticks && this.by_itself(cx).is_none() && let Some(Open { shown: Shown::Window(Checked { view: View::Check(panel), .. }), .. }) = &this.open && !this.hidden {
                    cx.stop_propagation();
                    if !e.is_held { panel.clone().update(cx, |p, cx| p.tick_key(i == 1, cx)) }
                    return
                }
                if !e.is_held { this.filter_hint(&e.keystroke, w, cx) }
                if this.play_key(e, w, cx) || this.typed_beside(e, w, cx) { return cx.stop_propagation() }
                // The filter's window took it already when the keyboard was in there.
                if let Some(up) = this.loot_up.as_ref().filter(|_| this.active && this.loot_seen(cx)) && up.editor.clone().update(cx, |ed, cx| ed.undo_key(e, w, cx)) { return cx.stop_propagation() }
                let m = e.keystroke.modifiers;
                if e.keystroke.key == "z" && m.control && !m.shift && !m.alt && this.by_itself(cx).is_none() && !w.context_stack().iter().any(|c| c.contains("Field"))
                    && let Some(Open { shown: Shown::Window(Checked { view: View::Check(panel), .. }), .. }) = &this.open && panel.clone().update(cx, |p, cx| p.undo_change(cx)) { return cx.stop_propagation() }
                let plain = !e.is_held && !e.keystroke.modifiers.modified();
                if plain && matches!(e.keystroke.key.as_str(), "space" | "enter") && matches!(&this.open, Some(Open { shown: Shown::Card { .. }, .. })) { this.live(true, w, cx) }
                // Enter searches wherever the keyboard is in the window; a box or a menu takes its own.
                if plain && e.keystroke.key == "enter" && this.by_itself(cx).is_none() && let Some(Open { shown: Shown::Window(Checked { view: View::Check(panel), .. }), .. }) = &this.open {
                    panel.clone().update(cx, |p, cx| if p.can_search() { p.submit(cx) });
                }
            })).on_modifiers_changed(cx.listener(|this, e: &ModifiersChangedEvent, w, cx| {
                let m = e.modifiers;
                // A tooltip is another with Alt held, and nothing else draws it anew while the mouse rests.
                w.refresh();
                this.play.icons.update(cx, |p, cx| p.alt(m.alt, !(m.control || m.shift || m.platform), cx));
            })).key_context("Overlay").size_full().on_action(cx.listener(|this, _: &Escape, w, cx| if !this.kept_escape(w, cx) && !this.search_back_out(cx) && !this.window_back_out(w, cx) && !this.check_back_out(w, cx) { this.escape(cx) }))
            .child(woke_ui::beside::starts())
            // Asked last of all: whatever lies above may take the button first.
            .child(canvas(|_, _, _| (), { let me = cx.entity().downgrade(); move |_, _, w, _| w.on_mouse_event(move |e: &MouseUpEvent, phase, w, cx| {
                if phase == DispatchPhase::Capture && e.button == MouseButton::Left { let _ = me.update(cx, |this, cx| this.typed_in(w, cx)); }
                if phase == DispatchPhase::Bubble && e.button == BACK { let _ = me.update(cx, |this, cx| this.mouse_back(e.position, screen, cx)); }
            }) }).absolute().size_0())
            // At the places read off the game, so never zoomed, and as solid as ever: only its text follows Settings › Look, as today.
            .children(self.marks_drawn())
            .children(ground)
            .children(outline)
            .children(self.dock_drawn(false, cx))
            // With everything hidden it still has the notes.
            .children(self.stays_drawn(cx))
            .children(self.carried_drawn(false, cx))
            .child(div().absolute().top_0().left_0().size_full().child(look::window(self.panel_zoom(), self.play.icons.clone())))
            .children(windows)
            .children(self.dock_drawn(true, cx))
            .children(self.steps_drawn(cx)).children(search)
            .children(self.hidden_note(cx)).children(self.notices_drawn(cx)).children(self.log_drawn()).children(self.reminder_drawn()).children(self.drag_ears(cx)).children(self.rig_drawn(cx))
            .children(self.kept_drawn(cx))
            .children(self.area_drawn(cx))
            // Painted last, so everything before it is drawn; the picture still has to reach the screen.
            .child(canvas(|_, _, _| (), |_, _, _, _| mark("painted")).absolute().size_0())
            .child(self.sites_ears(cx))
            .children({
                if let Some(b) = self.dock.read(cx).popup_at().filter(|_| self.dock_up()) { woke_ui::places::put("popup", b, self.scale) }
                woke_ui::places::told()
            }).into_any_element()
    }
}
