//! The mouse on a part of a card that the page laid out: the page hears of it,
//! as if the mouse were there, and what it shows for it (an item's tooltip) is
//! drawn beside the mouse. After GameTooltip.vue.
use super::*;

/// How long the mouse rests on a part before its page hears (item-tip.ts).
const REST: Duration = Duration::from_millis(60);
/// From the mouse, and from the screen's edge.
const AWAY: f32 = 16.;
const EDGE: f32 = 8.;

pub(super) struct Under { id: Id, n: u32, at: Point<Pixels>, told: bool, _rest: Task<()> }

/// Right of the mouse and below it; on its other side only where that has room.
fn beside(mouse: f32, size: f32, screen: f32) -> f32 {
    let (after, before) = (mouse + AWAY, mouse - AWAY - size);
    let at = if after + size <= screen - EDGE || before < EDGE { after } else { before };
    at.min(screen - size - EDGE).max(EDGE)
}

impl Play {
    /// With the overlay open: whether the mouse is on the card this icon's is in, by its place.
    pub(super) fn on_card(&mut self, id: Id, at: Point<Pixels>, cx: &mut Context<Self>) {
        for pin in [false, true] {
            let spot = if self.core.menu() == Some(id) && !pin { Spot::Menu(id) } else { self.core.area_of(id, pin) };
            let known = match spot { Spot::Card(h) | Spot::Menu(h) => self.cards.borrow().get(&h).copied(), Spot::Pin(h) => self.pins.borrow().get(&h).copied(), _ => None };
            if let Some(b) = known { self.hover(spot, b.contains(&at), cx) }
        }
    }
    pub(super) fn over_part(&mut self, id: Id, n: u32, on: bool, at: Point<Pixels>, cx: &mut Context<Self>) {
        let same = self.under.as_ref().is_some_and(|u| (u.id, u.n) == (id, n));
        if !on { if same { self.leave_part(cx) } return }
        if same { return }
        // Straight from one to the next: the page hears of the new one only.
        let old = self.under.take().filter(|u| u.told && u.id != id);
        if let Some(u) = old { cx.emit(hover(u.id, None)) }
        let _rest = cx.spawn(async move |this, cx| {
            cx.background_executor().timer(REST).await;
            let _ = this.update(cx, |this, cx| if let Some(u) = &mut this.under { u.told = true; let e = hover(u.id, Some(u.n)); cx.emit(e) });
        });
        self.under = Some(Under { id, n, at, told: false, _rest });
        cx.notify();
    }
    fn leave_part(&mut self, cx: &mut Context<Self>) {
        // Told even when it wasn't of this one: it may still have the one before.
        if let Some(u) = self.under.take() { cx.emit(hover(u.id, None)); cx.notify() }
    }
    pub(super) fn moved_over(&mut self, at: Point<Pixels>, cx: &mut Context<Self>) {
        let Some(u) = &mut self.under else { return };
        if u.at == at { return }
        u.at = at;
        if self.shows_tip() { cx.notify() }
    }
    fn shows_tip(&self) -> bool { self.tip_now().is_some() }
    fn tip_now(&self) -> Option<(&Under, &super::super::picture::Picture)> {
        let (id, n, card) = self.core.page_tip.as_ref()?;
        Some((self.under.as_ref().filter(|u| (u.id, u.n) == (*id, *n))?, card))
    }
    /// The card it was on is gone, or the mouse is off it: a window that gave the mouse back hears no leaving.
    pub(super) fn off_card(&mut self) {
        let Some(u) = &self.under else { return };
        let on = [false, true].into_iter().any(|pin| self.core.is_over(self.core.area_of(u.id, pin)));
        if !on { let id = u.id; self.under = None; self.core.world.say(hover(id, None)) }
    }
    pub(super) fn page_tip(&self, screen: Size<Pixels>, cx: &Context<Self>) -> Option<AnyElement> {
        let (u, card) = self.tip_now()?;
        // The page gave it as big as it is to be.
        let ink = self.ink(u.id, 1. / self.zoom, cx);
        let (w, h) = (card.w.unwrap_or(0.) * ink.z, card.h * ink.z);
        let (x, y) = (beside(u.at.x.into(), w, screen.width.into()), beside(u.at.y.into(), h, screen.height.into()));
        // Nothing in it takes the mouse.
        Some(deferred(div().absolute().left(px(x)).top(px(y)).shadow(vec![shadow(0., 6., 24., 0., ca(0, 0.7), false)]).child(card.draw(&ink))).with_priority(4).into_any_element())
    }
}

fn hover(id: Id, n: Option<u32>) -> PlayEvent {
    PlayEvent::Page(serde_json::json!({ "id": id, "do": "hover", "arg": n.map_or(String::new(), |n| n.to_string()) }))
}

#[cfg(test)]
mod tests {
    use std::prelude::v1::test;
    use super::*;

    /// GameTooltip.vue `nearCursor`.
    #[test]
    fn a_tooltip_stays_beside_the_mouse_and_on_screen() {
        assert_eq!(beside(100., 300., 1920.), 116.);
        // No room after it: before it.
        assert_eq!(beside(1800., 300., 1920.), 1484.);
        // Room on neither side: along the edge, never over it.
        assert_eq!(beside(500., 900., 1000.), 92.);
    }
}
