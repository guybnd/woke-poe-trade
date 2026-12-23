//! The price check in its window: what is in it, top to bottom.
use super::frame::{Frame, Framed, note_box, plaque_left, shell};
use super::{Escape, Panel};
use gpui::{Context, MouseButton, Window, div, prelude::*, px};
use woke_price::frame::Stop;
use woke_ui::theme::*;

impl Framed for Panel {
    fn frame(&mut self) -> &mut Frame { &mut self.frame }
    fn pinned(&self) -> bool { self.pinned }
    fn league(&self) -> String { self.title.clone() }
}

impl Panel {
    /// Its listings are often for signed-in players only.
    fn warrant_hint(&self) -> Option<gpui::Div> {
        (self.item.info.ref_name == "Mercenary Warrant" && self.listings.is_none()).then(|| div().mt(px(16.)).child(
            note_box(INFO, '\u{f05a}', "Price-checking this item will most likely require you to enable the built-in browser and log in to your account.", vec![]).bg(WELL).border_color(WELL).py(px(8.)).pr(px(12.)).pl(px(8.)),
        ))
    }
}

impl Render for Panel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.tour_turn();
        let head = self.header(window, cx);
        let mods = self.mods(window, cx);
        let maps = self.map_strips(window, cx);
        let search = self.search_row(cx);
        let results = self.results(window, cx);
        let menu = self.menu_layer(cx);
        let unit_menu = self.unit_menu(cx);
        let online = self.online_menu(cx);
        let item_menu = self.item_menu_layer(cx);
        let (gem_strip, hover_card) = (self.gem_strip(cx), self.hover_card());
        let strips = [gem_strip, self.viscera_strip(cx), self.deal_strip(), self.temple_strip(cx), self.drops_strip()].into_iter().flatten().collect::<Vec<_>>();
        let (tabs, swap_pop) = (self.swap_tabs(cx), self.swap_popover(cx));
        let (verdict, chart) = (self.price_verdict(cx), self.chart(cx));
        let (unid, tour) = (self.unid_part(cx), self.tour_card(cx));
        let plaque = self.frame.at.get().origin.x + px(plaque_left(&self.frame, &self.title, window));
        self.fit_rate(plaque, cx);
        let (rate, mark, note, scroll) = (self.rate_chip(), self.mark(), self.note.clone(), self.scroll.clone());
        let mods_spot = self.mark_spot(Stop::Mods).filter(|_| self.list_open && !self.stats().is_empty());
        let content = div().flex().flex_col().children(unid)
            .child(div().p(px(16.)).pt(px(12.)).flex().flex_col().children(verdict.map(|v| div().relative().child(v).children(self.mark_spot(Stop::Ninja)))).children(self.retired_note())
                .child(div().id("filters").on_hover(cx.listener(|this, on: &bool, _, _| if !on { this.left = Some(std::time::Instant::now()) }))
                    .child(head).children(chart).children(maps)
                    .when(!strips.is_empty(), |d| d.child(div().pt(px(10.)).mb(px(-6.)).flex().flex_col().children(strips)))
                    .child(div().relative().pt(px(4.)).child(mods).children(mods_spot)))
                .children(search).children(tabs).children(results.filter(|_| !self.on_flip())).children(self.bulk()).children(self.warrant_hint()).children(self.stack_line()));
        shell(self, &scroll, rate, mark, content, note, window, cx)
            .on_action(cx.listener(|this, _: &Escape, w, cx| if this.item_menu.take().is_some() { cx.notify() } else if this.shut_unit_menu(cx) || this.shut_swap(cx) || this.shut_online(cx) || this.shut_map_parts(w, cx) {} else if this.frame.shut() || this.menu.take().is_some() { cx.notify() } else if !this.clear_add_line(w, cx) { cx.propagate() }))
            .on_mouse_move(cx.listener(|this, e, _, cx| this.drag_to(e, cx)))
            .on_mouse_up(MouseButton::Left, cx.listener(|this, _, w, cx| this.drop_drag(w, cx)))
            .on_mouse_up(MouseButton::Right, cx.listener(|this, _, w, cx| this.drop_drag(w, cx)))
            .on_mouse_up_out(MouseButton::Left, cx.listener(|this, _, w, cx| this.drop_drag(w, cx)))
            .children(menu).children(unit_menu).children(online).children(item_menu).children(hover_card).children(swap_pop).children(tour)
    }
}
