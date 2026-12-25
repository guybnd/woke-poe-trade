//! A tool's summary over the middle of the game: a small game window.
use super::*;

/// As wide as this, its top at this share of the screen: well above the globes, the flasks and the skills.
const WIDE: f32 = 400.;
const TOP: f32 = 0.3;
const BAR: f32 = 40.;

impl Play {
    /// With none up its going is still drawn.
    pub(super) fn summary(&mut self, seen: bool, w: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let up = self.core.popped().filter(|_| seen).map(|p| (p.id, p.n, p.takes));
        let part = up.and_then(|(id, n, takes)| Some(moves::window(n, cx.part_if_any(self, w, |t, _, cx| t.summary_card(id, takes, cx))?)));
        let drawn = moves::come_and_go("summary", part.into_iter().collect(), w, cx);
        deferred(div().absolute().top(relative(TOP)).left_0().right_0().flex().justify_center().children(drawn)).with_priority(2).into_any_element()
    }
    fn summary_card(&self, id: Id, takes: bool, cx: &mut Context<Self>) -> Option<AnyElement> {
        let p = self.core.tool(id)?.pop(&self.core.world, &self.ink(id, 1., cx))?;
        let set = self.set();
        let ours = takes || self.core.active;
        let right = if set == Set::Poe2 { 14. } else { 10. };
        let close = div().placed("summary-close").absolute().top(px((BAR - 22.) / 2.)).right(px(right)).cursor_pointer().child(woke_ui::parts::bits::close_coin(set)).tooltip(tip("Close"))
            .on_click(cx.listener(|this, _, _, cx| { cx.stop_propagation(); this.with(cx, Core::shut_pop) }));
        let title = div().relative().h(px(BAR)).flex().items_center().justify_center().gap(px(6.)).px(px(52.)).label(px(18.)).text_color(c(0xe7d3a8))
            .child(canvas(|_, _, _| (), move |b, _, w, _| art::title_bar(w, set, b)).absolute().inset_0())
            .child(div().relative().min_w_0().truncate().child(p.title)).child(div().relative().flex_none().text_size(px(13.)).text_color(DIM).child(p.small)).child(close);
        Some(window(set).p(px(0.)).placed("summary").w(px(WIDE)).when(ours, |d| d.cursor_pointer())
            .child(self.area(Spot::Pop, ours, |_| ()))
            .child(title).child(div().relative().px(px(THIN + 6.)).pb(px(THIN + 4.)).child(p.body)).child(self.lifts(0.))
            .on_hover(cx.listener(|this, on: &bool, _, cx| this.hover(Spot::Pop, *on, cx)))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(cx.listener(|this, _, _, cx| this.with(cx, Core::press_pop)))
            .into_any_element())
    }
}
