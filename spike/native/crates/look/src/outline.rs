//! The gold outline a price check draws on the item: on a big slot, a small one and a quad tab's. A click draws it again.
use crate::Ask;
use gpui::*;
use std::rc::Rc;
use woke_ui::parts::trace::{Trace, trace};

const SLOTS: [(f32, f32, f32, f32); 4] = [(60., 60., 141., 140.), (270., 60., 141., 281.), (480., 60., 70., 70.), (610., 60., 35., 35.)];
struct Stage { all: Vec<Rc<Trace>> }
fn made() -> Vec<Rc<Trace>> { SLOTS.iter().map(|(_, _, w, h)| Trace::round(size(px(*w), px(*h)))).collect() }
impl Render for Stage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().id("again").size_full().relative().bg(rgb(0x17150f)).on_click(cx.listener(|this, _, _, cx| { this.all = made(); cx.notify() }))
            .children(SLOTS.iter().zip(&self.all).map(|((x, y, w, h), t)| div().absolute().left(px(*x)).top(px(*y)).w(px(*w)).h(px(*h)).bg(rgb(0x051805)).child(trace(t, false))))
    }
}
pub fn view(_: &Ask, _: &mut Window, cx: &mut App) -> AnyView { cx.new(|_| Stage { all: made() }).into() }
