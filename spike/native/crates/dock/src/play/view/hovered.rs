//! The mouse on a part of a card that the page laid out: the page hears of it,
//! as if the mouse were there, and what it shows for it (an item's tooltip) is
//! drawn beside the mouse. After GameTooltip.vue.
use super::*;

/// How long the mouse rests on a part before its page hears (item-tip.ts).
const REST: Duration = Duration::from_millis(60);
/// From the mouse, and from the screen's edge.
pub(super) const AWAY: f32 = 16.;
const EDGE: f32 = 8.;
/// A keyword's tooltip from its word.
const WORD_AWAY: f32 = 6.;

pub(super) struct Under { id: Id, n: u32, pub(super) at: Point<Pixels>, told: bool, _rest: Task<()> }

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
        if self.core.tip_held() {
            if on || self.waiting.is_none_or(|w| w.is_some_and(|w| (w.0, w.1) == (id, n))) { self.waiting = Some(on.then_some((id, n, at))) }
            return
        }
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
        // A held one stays where it is.
        if self.core.tip_held() { return }
        let Some(u) = &mut self.under else { return };
        if u.at == at { return }
        u.at = at;
        if self.shows_tip() { cx.notify() }
    }
    fn shows_tip(&self) -> bool { self.tip_now().is_some() }
    fn tip_now(&self) -> Option<(&Under, &super::super::PageTip)> {
        let t = self.core.page_tip.as_ref()?;
        Some((self.under.as_ref().filter(|u| u.id == t.id && u.n == t.n)?, t))
    }
    /// The wheel over a gem's row: its tooltip shows the next level. At either end the card scrolls.
    pub(super) fn turned_level(&mut self, y: f32, cx: &mut Context<Self>) -> bool {
        let Some((u, (at, least, most))) = self.tip_now().and_then(|(u, t)| Some((u, t.level?))) else { return false };
        if y == 0. || (y > 0. && at >= most) || (y < 0. && at <= least) { return false }
        cx.emit(PlayEvent::Page(serde_json::json!({ "id": u.id, "do": "level", "arg": u.n.to_string(), "key": if y < 0. { "1" } else { "-1" } })));
        true
    }

    // ---- Alt, with the overlay open ----

    /// Alt went down or up, `alone` or with other keys: over a tooltip it holds that.
    pub fn alt(&mut self, down: bool, alone: bool, cx: &mut Context<Self>) {
        if !down { return self.let_go(cx) }
        if self.alt || !alone || !self.core.active || self.tip_now().is_none() { return }
        self.alt = true;
        cx.emit(PlayEvent::Page(serde_json::json!({ "do": "alt", "on": true })));
    }
    pub(super) fn let_go(&mut self, cx: &mut Context<Self>) {
        if self.alt || self.core.tip_held() { cx.emit(PlayEvent::Page(serde_json::json!({ "do": "alt", "on": false }))) }
        self.alt = false;
    }
    /// Its page let it go: the mouse is wherever it went meanwhile.
    pub(super) fn tip_let_go(&mut self, cx: &mut Context<Self>) {
        let Some(on) = self.waiting.take() else { return };
        self.leave_part(cx);
        if let Some((id, n, at)) = on { self.over_part(id, n, true, at, cx) }
    }
    /// A keyword in a held tooltip.
    pub(super) fn over_word(&mut self, id: Id, n: u32, on: bool, cx: &mut Context<Self>) {
        if self.core.tip_held() { cx.emit(hover(id, on.then_some(n))) }
    }
    /// The card it was on is gone, or the mouse is off it: a window that gave the mouse back hears no leaving.
    pub(super) fn off_card(&mut self) {
        if self.core.tip_held() { return }
        let Some(u) = &self.under else { return };
        let on = [false, true].into_iter().any(|pin| self.core.is_over(self.core.area_of(u.id, pin)));
        if !on { let id = u.id; self.under = None; self.core.world.say(hover(id, None)) }
    }
    pub(super) fn page_tip(&self, screen: Size<Pixels>, cx: &Context<Self>) -> Option<AnyElement> {
        let (u, t) = self.tip_now()?;
        // The page gave it as big as it is to be.
        let ink = Ink { lies: Lies::InTip, ..self.ink(u.id, 1. / self.zoom, cx) };
        let big = |c: &super::super::picture::Picture| (c.w.unwrap_or(0.) * ink.z, c.h * ink.z);
        let ((w, h), (wide, tall)) = (big(&t.card), (f32::from(screen.width), f32::from(screen.height)));
        let (x, y) = (beside(u.at.x.into(), w, wide), beside(u.at.y.into(), h, tall));
        let shade = || vec![shadow(0., 6., 24., 0., ca(0, 0.7), false)];
        let held = self.core.tip_held();
        // Over its word, below only where there's no room (KeywordTips.vue).
        let words = t.words.iter().filter(|_| held).map(|k| {
            let ((w, h), z) = (big(&k.card), ink.z);
            let (left, top) = (x + k.r.0 * z, y + k.r.1 * z);
            let above = top - WORD_AWAY - h;
            let top = if above >= EDGE { above } else { (top + k.r.3 * z + WORD_AWAY).min(tall - h - EDGE) };
            div().absolute().left(px(left.min(wide - w - EDGE).max(EDGE))).top(px(top)).shadow(shade()).child(k.card.draw(&ink))
        }).collect::<Vec<_>>();
        // Only a held one takes the mouse.
        let tip = div().absolute().left(px(x)).top(px(y)).shadow(shade()).when(held, |d| d.occlude()).child(t.card.draw(&ink));
        Some(deferred(div().absolute().inset_0().child(tip).children(words)).with_priority(4).into_any_element())
    }
    /// The menu of something in a card, where the mouse asked for it (ui/OverlayLayer.vue).
    pub(super) fn item_menu(&self, screen: Size<Pixels>, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (id, card) = self.core.item_menu.as_ref()?;
        let ink = Ink { lies: Lies::InMenu, ..self.ink(id, 1. / self.zoom, cx) };
        let (w, h) = (ink.px(card.w.unwrap_or(0.)), ink.px(card.h).min(screen.height - px(2. * EDGE)));
        let at = self.press_at;
        let x = at.x.min(screen.width - w - px(EDGE)).max(px(EDGE));
        let y = if at.y + h > screen.height - px(EDGE) { (at.y - h).max(px(EDGE)) } else { at.y };
        // While you play the mouse beside it is the game's.
        let layer = self.core.active.then(|| div().absolute().inset_0().occlude().on_any_mouse_down(cx.listener(|this, _, _, cx| { cx.stop_propagation(); this.with(cx, Core::shut_item_menu); })));
        let menu = div().id("item-menu").absolute().left(x).top(y).w(w).h(h).overflow_y_scroll().occlude().shadow(vec![shadow(0., 8., 24., 0., ca(0, 0.6), false)])
            .child(self.area(Spot::Popup, true, |_| ())).child(card.draw(&ink))
            .on_hover(cx.listener(|this, on: &bool, _, cx| this.hover(Spot::Popup, *on, cx)))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation()).on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation());
        Some(deferred(div().absolute().inset_0().children(layer).child(menu)).with_priority(3).into_any_element())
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
