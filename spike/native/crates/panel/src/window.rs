//! The price check in its window: what is in it, top to bottom.
use woke_ui::places::Placed as _;
use super::allowance::{Meter, Metered};
use super::frame::{Frame, Framed, note_box, rate_end, shell};
use super::{Escape, Panel};
use gpui::{AnyElement, Context, MouseButton, Window, div, prelude::*, px};
use woke_price::frame::Stop;
use woke_ui::theme::*;

impl Framed for Panel {
    fn frame(&mut self) -> &mut Frame { &mut self.frame }
    fn pinned(&self) -> bool { self.pinned }
    fn league(&self) -> String { self.title.clone() }
    fn tooltip_look(&self) -> Option<bool> { Some(self.tooltip.style.unwrap_or_else(|| self.kit.player().tooltip_look)) }
    fn wear(&mut self, tooltip: bool, cx: &mut Context<Self>) { self.wear_tooltip(tooltip, cx) }
    fn moves(&self) -> bool { self.kit.player().tooltip_moves }
    fn set_moves(&mut self, on: bool, cx: &mut Context<Self>) { self.move_tooltip(on, cx) }
    fn look_rows(&mut self, cx: &mut Context<Self>) -> Vec<AnyElement> { self.gear_look(cx) }
    fn has_gear(&self) -> bool { true }
    fn gear(&mut self, tab: super::frame::Tab, cx: &mut Context<Self>) -> Option<gpui::Div> { self.gear_menu(tab, cx) }
}
impl Metered for Panel {
    fn meter(&mut self) -> &mut Meter { &mut self.frame.meter }
    fn client(&self) -> Option<woke_net::Client> { self.frame.client.clone() }
    fn poe2(&self) -> bool { self.frame.is_poe2() }
    fn told(&mut self, words: &'static str, undo: super::ties::Undo, cx: &mut Context<Self>) { self.say_with(words, Some(undo), cx) }
}

impl Panel {
    #[cfg(test)]
    pub(crate) fn frame_shut(&self) -> bool { self.frame.is_shut() }
    /// Escape shuts what lies over the check first: a menu, a list, the box for a saved
    /// search, or the line being added. False: there was nothing. The window that holds
    /// the check asks too: a click on a menu's button leaves the keyboard outside of it.
    pub fn back_out(&mut self, w: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.shut_pop(w, cx) { return true }
        if self.item_menu.take().is_some() | self.menu.take().is_some() || self.magic_menu.take().is_some() || self.cluster.take().is_some() { cx.notify(); return true }
        if self.shut_save(cx) || self.shut_unit_menu(cx) || self.shut_online(cx) || self.shut_map_parts(w, cx) { return true }
        if self.frame.shut() || self.shut_picker(w, cx) { cx.notify(); return true }
        self.clear_add_line(w, cx)
    }
    /// Its listings are often for signed-in players only.
    fn warrant_hint(&self) -> Option<gpui::Div> {
        (self.item.info.ref_name == "Mercenary Warrant" && self.listings.is_none() && !self.web.builtin).then(|| div().mt(px(16.)).child(
            note_box(INFO, '\u{f05a}', "You'll likely need the built-in browser on and your account signed in.", vec![]).bg(WELL).border_color(WELL).py(px(8.)).pr(px(12.)).pl(px(8.)),
        ))
    }
    /// The game always copies the mods with their kinds. A text without those
    /// comes from elsewhere, and searching it as if it had no mods would mislead.
    pub(crate) fn mods_lost_note(&self) -> Option<gpui::Div> {
        self.item.mods_lost.then(|| div().mb(px(8.)).child(
            note_box(WARN, '\u{f06a}', "This item was copied without its mods, so the search leaves them out. Check it again in the game.", vec![]),
        ))
    }
}

impl Panel {
    fn note_line(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let words = self.note.clone()?;
        let undo = self.undo.as_ref().map(|_| woke_ui::widgets::undo_word("note-undo").on_click(cx.listener(|this, _, _, cx| this.undo_note(cx))));
        Some(woke_ui::widgets::note(words.clone(), undo).occlude().children(woke_ui::places::word(|| format!("note {words}"))).into_any_element())
    }
}
impl Render for Panel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.tour_turn();
        self.offers_mine.set(false);
        woke_ui::look::draws(self.data.is_poe2());
        // The scroll bar came or went inside the window: the table and the chart have that much less room, or have it back.
        let (bar, quiet) = (if self.frame.outside { 0. } else { f32::from(self.scroll.bar_room()) }, Framed::tooltip_look(self) == Some(true));
        if (std::mem::replace(&mut self.frame.bar, bar) != bar) | (std::mem::replace(&mut self.frame.quiet, quiet) != quiet) { self.width_changed(cx) }
        self.tooltip.motion.begins(!quiet || !self.kit.player().tooltip_moves);
        super::set_still(quiet && !self.kit.player().tooltip_moves);
        let _still = super::as_the_check();
        // Until one of several uniques is picked there is no item to show or price: only the pick.
        let asking = self.asks_which();
        // Each on its own: a fault in one leaves the others.
        let whole = !asking && self.as_tooltip();
        let item = if whole { cx.part_if_any(self, window, |t, w, cx| Some(t.tooltip_view(w, cx))) } else { None };
        let pop = if whole || (!asking && self.tooltip.pop == Some(super::tooltip::Pop::Bases)) { cx.part_if_any(self, window, |t, w, cx| t.pop_layer(w, cx)) } else { None };
        let head = (!whole).then(|| cx.part(self, window, |t, w, cx| t.header(w, cx)));
        let mods = (!whole).then(|| cx.part(self, window, |t, w, cx| t.mods(w, cx)));
        let maps = cx.part_if_any(self, window, |t, w, cx| t.map_strips(w, cx));
        let search = cx.part_if_any(self, window, |t, _, cx| t.search_row(cx));
        let results = cx.part_if_any(self, window, |t, w, cx| t.results(w, cx));
        let save = cx.part_if_any(self, window, |t, w, cx| t.save_layer(w, cx));
        let mut some = |t: &mut Self, draw: fn(&mut Self, &mut Context<Self>) -> Option<AnyElement>| cx.part_if_any(t, window, |t, _, cx| draw(t, cx));
        let menu = some(self, |t, cx| t.menu_layer(cx));
        let unit_menu = some(self, |t, cx| t.unit_menu(cx));
        let online = some(self, |t, cx| t.online_menu(cx));
        let item_menu = some(self, |t, cx| t.item_menu_layer(cx));
        let hover_card = some(self, |t, _| t.hover_card());
        let runes_card = some(self, |t, cx| t.runes_card(cx));
        let magic_menu = some(self, |t, cx| t.magic_menu_layer(cx));
        let strips: [fn(&mut Self, &mut Context<Self>) -> Option<AnyElement>; 5] = [|t, cx| t.gem_strip(cx), |t, cx| t.viscera_strip(cx), |t, _| t.deal_strip(), |t, cx| t.temple_strip(cx), |t, _| t.drops_strip()];
        let strips = strips.into_iter().filter_map(|s| some(self, s)).collect::<Vec<_>>();
        let (verdict, chart) = (some(self, |t, cx| t.price_verdict(cx)), some(self, |t, cx| t.chart(cx)));
        let (unid, tour) = (some(self, |t, cx| t.unid_part(cx)), some(self, |t, cx| t.tour_card(cx)));
        let listed = cx.part_if_any(self, window, |t, w, cx| t.listed_bar(w, cx)).filter(|_| !asking);
        let bulk = cx.part_if_any(self, window, |t, _, _| t.bulk());
        let right = [self.past_button(cx), self.craft_button(cx), self.mark()].into_iter().flatten().collect::<Vec<_>>();
        let end = self.frame.at.get().origin.x + px(rate_end(&self.frame, &self.title, right.len(), window));
        self.fit_rate(end, cx);
        let (rate, note, scroll) = (self.rate_chip(), self.note_line(cx), self.scroll.clone());
        let mods_spot = self.mark_spot(Stop::Mods).filter(|_| (whole || self.list_open) && !self.stats().is_empty());
        let (tip_spot, mods_spot) = if whole { (mods_spot, None) } else { (None, mods_spot) };
        // Rows under the mouse are something: Alt + wheel over them isn't for every roll.
        let rows = || div().flex().flex_col().on_scroll(|_, _, _| woke_ui::text_input::wheel::elsewhere());
        let (maps, results, bulk) = (maps.map(|m| rows().child(m)), results.map(|r| rows().child(r)), bulk.map(|b| rows().child(b)));
        let content = div().flex().flex_col().on_scroll(cx.listener(|this, e, _, cx| this.wheel_on_ground(e, cx))).children(unid)
            .when(!asking, |d| d.child(div().p(px(16.)).pt(px(5.)).flex().flex_col().children(verdict.map(|v| div().relative().child(v).children(super::flash::mark("ninja-price")).children(super::flash::mark("card-set")).children(self.mark_spot(Stop::Ninja)))).children(self.retired_note()).children(self.mods_lost_note())
                .child(div().placed("filters").debug_selector(|| "filters".into()).on_mouse_move(cx.listener(|this, _, _, _| this.before_changes())).on_hover(cx.listener(|this, on: &bool, _, _| if !on { this.left = Some(std::time::Instant::now()) }))
                    .children(head).children(item.map(|i| div().relative().child(i).children(tip_spot))).children(chart).children(maps)
                    .when(!strips.is_empty(), |d| d.child(div().pt(px(10.)).mb(px(-6.)).flex().flex_col().children(strips)))
                    .child(div().relative().on_scroll(|_, _, _| woke_ui::text_input::wheel::elsewhere()).children(mods).children(mods_spot)))
                .children(search).children(results).children(bulk).children(self.warrant_hint()).children(self.stack_line())));
        // The bar for a new price stays in view under a long list.
        shell(self, &scroll, rate, right, content, listed, note.map(|n| (self.noted, n)), window, cx)
            .on_action(cx.listener(|this, _: &Escape, w, cx| if this.back_out(w, cx) {}
                // Out of the box typed in first; the next one closes the check.
                else if w.context_stack().iter().any(|c| c.contains("Field")) { w.blur(cx) } else { cx.propagate() }))
            .capture_any_mouse_down(cx.listener(|this, e, w, cx| { this.tooltip.slid = false; this.before_changes(); this.press_beside(e, w, cx) }))
            .on_mouse_move(cx.listener(|this, e, _, cx| this.drag_to(e, cx)))
            // Its title and its foot.
            .on_scroll(cx.listener(|this, e, _, cx| this.wheel_on_ground(e, cx)))
            .children(self.drag_beyond(cx))
            .on_mouse_up(MouseButton::Left, cx.listener(|this, _, w, cx| this.drop_drag(w, cx)))
            .on_mouse_up(MouseButton::Right, cx.listener(|this, _, w, cx| this.drop_drag(w, cx)))
            .on_mouse_up_out(MouseButton::Left, cx.listener(|this, _, w, cx| this.drop_drag(w, cx)))
            .on_mouse_up_out(MouseButton::Right, cx.listener(|this, _, w, cx| this.drop_drag(w, cx)))
            // While a line's number is dragged nothing under the mouse lights up or says what it is.
            .children(self.moves_number().then(|| div().absolute().inset_0().occlude().cursor(woke_ui::cursors::NUMBER)))
            .children(pop).children(menu).children(unit_menu).children(online).children(item_menu).children(hover_card).children(runes_card).children(magic_menu).children(save).children(tour)
    }
}
