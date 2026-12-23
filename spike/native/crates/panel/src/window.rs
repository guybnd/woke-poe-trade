//! The window around the check: stone, frame, crest and title bar.
use super::{Escape, Panel, PanelEvent};
use gpui::{Context, MouseButton, Window, bounds, canvas, div, point, prelude::*, px, size};
use woke_ui::art::{self, Set};
use woke_ui::theme::*;
use woke_ui::widgets::{picture, shaded, tip};

pub const WIDTH: f32 = 460.;
const TITLE: f32 = 40.;

impl Panel {
    fn pin(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        div().id("pin").size(px(24.)).flex().items_center().justify_center().cursor_pointer().text_color(if self.pinned { c(0xf0dcb2) } else { c(0xb39a73) })
            .hover(|s| s.text_color(c(0xf0dcb2))).child(icon('\u{f08d}', px(12.)))
            .tooltip(tip(if self.pinned { "Pinned: stays open while you play. Click to unpin" } else { "Pin: keep this check open while you go and buy" }))
            .on_click(cx.listener(|_, _, _, cx| cx.emit(PanelEvent::Pin)))
    }
}

impl Render for Panel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let set = self.set();
        let head = self.header(window, cx);
        let mods = self.mods(window, cx);
        let added = self.added(window, cx);
        let maps = self.map_strips(window, cx);
        let search = self.search_row(cx);
        let results = self.results(window, cx);
        let menu = self.menu_layer(cx);
        let unit_menu = self.unit_menu(cx);
        let online = self.online_menu(cx);
        let (gem_strip, hover_card) = (self.gem_strip(cx), self.hover_card());
        let strips = [gem_strip, self.viscera_strip(cx), self.deal_strip(), self.temple_strip(cx), self.drops_strip()].into_iter().flatten().collect::<Vec<_>>();
        let (tabs, swap_pop) = (self.swap_tabs(cx), self.swap_popover(cx));
        let (verdict, chart) = (self.price_verdict(cx), self.chart(cx));
        div().relative().size_full().bg(PANEL_SOLID).border_1().border_color(c(0)).text_color(FG).occlude()
            .on_action(cx.listener(|this, _: &Escape, w, cx| if this.shut_unit_menu(cx) || this.shut_swap(cx) || this.shut_online(cx) || this.shut_map_parts(w, cx) {} else if this.menu.take().is_some() { cx.notify() } else if !this.clear_add_line(w, cx) { cx.propagate() }))
            .on_mouse_move(cx.listener(|this, e, _, cx| this.drag_to(e, cx)))
            .on_mouse_up(MouseButton::Left, cx.listener(|this, _, w, cx| this.drop_drag(w, cx)))
            .on_mouse_up(MouseButton::Right, cx.listener(|this, _, w, cx| this.drop_drag(w, cx)))
            .on_mouse_up_out(MouseButton::Left, cx.listener(|this, _, w, cx| this.drop_drag(w, cx)))
            .child(canvas(|_, _, _| (), move |b, _, w, _| {
                if let Some(stone) = set.get("stone") {
                    let s = stone.size(0);
                    art::tile(w, &stone, b, (s.width.0 as f32, s.height.0 as f32), (-37., -23.));
                }
            }).absolute().size_full())
            .child(div().id("scroll").absolute().top(px(TITLE)).bottom(px(11.)).left(px(11.)).right(px(11.)).overflow_y_scroll().track_scroll(&self.scroll)
                .child(div().p(px(16.)).pt(px(12.)).flex().flex_col().children(verdict).children(self.retired_note())
                    .child(div().id("filters").on_hover(cx.listener(|this, on: &bool, _, _| if !on { this.left = Some(std::time::Instant::now()) }))
                        .child(head).children(chart).children(maps)
                        .when(!strips.is_empty(), |d| d.child(div().pt(px(10.)).mb(px(-6.)).flex().flex_col().children(strips)))
                        .child(div().pt(px(4.)).child(mods)).child(added))
                   .children(search).children(tabs).children(results.filter(|_| !self.on_flip())).children(self.bulk()).children(self.stack_line())))
            .child(canvas(|_, _, _| (), move |b, _, w, _| {
                if let Some(img) = set.get("frame") { art::frame(w, &img, b, 44., set.frame_width()) }
                let bar = bounds(b.origin, size(b.size.width, px(TITLE)));
                art::title_bar(w, set, bar);
                art::crest(w, set, bounds(point(bar.center().x - px(32.), bar.origin.y + px(14.)), size(px(64.), px(10.))));
            }).absolute().size_full())
            .child(div().absolute().top_0().left_0().right_0().h(px(TITLE)).flex().items_center().justify_center().label(LG).text_color(c(0xf3e2bd)).child(shaded(self.title.clone().into())))
            .child(div().absolute().top(px(6.)).left(px(10.)).flex().items_center().child(self.pin(cx)).children(self.rate_chip()))
            .child(div().absolute().top(px(6.)).right(px(if set == Set::Poe2 { 40. } else { 36. })).flex().children(self.mark()))
            .child(div().id("close").absolute().top(px(7.)).right(px(if set == Set::Poe2 { 14. } else { 10. })).size(px(22.)).cursor_pointer().tooltip(tip("Close"))
                .child(picture(if set == Set::Poe2 { "poe2-ui/close.png" } else { "poe-ui/close.png" }, 22.))
                .on_click(cx.listener(|_, _, _, cx| cx.emit(PanelEvent::Close))))
            .children(self.note.clone().map(|n| div().absolute().bottom(px(16.)).left_0().right_0().flex().justify_center().child(woke_ui::widgets::tip_frame().child(n))))
            .children(menu).children(unit_menu).children(online).children(hover_card).children(swap_pop)
    }
}
