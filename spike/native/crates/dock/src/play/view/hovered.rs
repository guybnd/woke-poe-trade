//! The mouse on a part of a card that the page laid out: the page hears of it,
//! as if the mouse were there, and what it shows for it (an item's tooltip) is
//! drawn beside the mouse. After GameTooltip.vue.
use super::*;
use super::super::picture::Picture;
use woke_ui::kept;

/// How long the mouse rests on a part before its page hears (item-tip.ts).
const REST: Duration = Duration::from_millis(60);
/// From the mouse, and from the screen's edge.
pub(super) const AWAY: f32 = 16.;
const EDGE: f32 = 8.;
/// How often the page hears where along a chart the mouse is.
const FOLLOW: Duration = Duration::from_millis(33);
/// What a tooltip has around it, for the way to the mouse (`kept::wrap`).
const AROUND: f32 = 15.;
/// A keyword's tooltip from its word.
const WORD_AWAY: f32 = 6.;

/// Where on a part that follows the mouse it is, of 1 along and down; and whether the page has that.
pub(super) struct Along { id: Id, n: u32, at: [f32; 2], told: bool, _next: Option<Task<()>> }
pub(super) struct Under { id: Id, n: u32, pub(super) at: Point<Pixels>, told: bool, _rest: Task<()> }

/// The page's tooltip as a view of its own, so that it can be dragged off and kept.
struct PageCard { ink: Ink, card: Picture }
impl Render for PageCard {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        // Which of its lines the one beside it lacks, over the card's own ground.
        let lines = Rc::new(self.card.lines().into_iter().map(|(t, r)| (t, Bounds::new(point(self.ink.px(r.0), self.ink.px(r.1)), size(self.ink.px(r.2), self.ink.px(r.3))))).collect::<Vec<_>>());
        let read = lines.clone();
        div().relative().child(self.card.draw(&self.ink)).child(canvas(move |_, _, _| for (t, _) in read.iter() { kept::line_placed(t) }, move |b, _, w, _| {
            for (t, r) in lines.iter() { kept::light_line(t, Bounds::new(b.origin + r.origin, r.size), w) }
        }).absolute().inset_0())
    }
}
pub(super) struct Tip { of: (Id, u32), card: Entity<PageCard>, view: AnyView, _kept: Option<Subscription> }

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
            let _ = this.update(cx, |this, cx| if let Some(u) = &mut this.under { u.told = true; let e = hover(u.id, Some(u.n)); cx.emit(e); this.tell_along(cx) });
        });
        self.under = Some(Under { id, n, at, told: false, _rest });
        cx.notify();
    }
    fn leave_part(&mut self, cx: &mut Context<Self>) {
        // Told even when it wasn't of this one: it may still have the one before.
        self.along = None;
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
    pub(super) fn moved_on(&mut self, id: Id, n: u32, at: [f32; 2], cx: &mut Context<Self>) {
        match &mut self.along {
            Some(a) if (a.id, a.n) == (id, n) => if a.at != at { (a.at, a.told) = (at, false) },
            a => *a = Some(Along { id, n, at, told: false, _next: None }),
        }
        self.tell_along(cx);
    }
    /// Now, or a moment after the last time. The page hears of the part itself first.
    fn tell_along(&mut self, cx: &mut Context<Self>) {
        if self.core.tip_held() { return }
        let Some(a) = self.along.as_mut().filter(|a| !a.told && a._next.is_none()) else { return };
        if !self.under.as_ref().is_some_and(|u| u.told && (u.id, u.n) == (a.id, a.n)) { return }
        a.told = true;
        cx.emit(PlayEvent::Page(serde_json::json!({ "id": a.id, "do": "move", "arg": a.n.to_string(), "at": a.at })));
        a._next = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(FOLLOW).await;
            let _ = this.update(cx, |this, cx| { if let Some(a) = &mut this.along { a._next = None } this.tell_along(cx) });
        }));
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

    /// The page showed a tooltip, or changed it.
    pub(super) fn see_tip(&mut self, cx: &mut Context<Self>) {
        let Some(t) = &self.core.page_tip else { self.tip = None; return };
        let Some(id) = super::super::row::ORDER.iter().copied().find(|o| *o == t.id) else { self.tip = None; return };
        // The page gave it as big as it is to be.
        let (of, new) = ((id, t.n), PageCard { ink: Ink { lies: Lies::InTip, ..self.ink(id, 1. / self.zoom, cx) }, card: t.card.clone() });
        if let Some(old) = self.tip.as_ref().filter(|o| o.of == of) { return old.card.update(cx, |c, cx| { *c = new; cx.notify() }) }
        let card = cx.new(|_| new);
        let view = kept::wrap(card.clone(), None, false, cx);
        let _kept = kept::once_kept(&view, cx, |this: &mut Self, cx| this.tip_kept(cx));
        self.tip = Some(Tip { of, card, view, _kept });
    }
    /// Dragged off: it is a picture from now on, and the page is done with its own.
    fn tip_kept(&mut self, cx: &mut Context<Self>) {
        let Some(t) = self.tip.take() else { return };
        t.card.update(cx, |c, cx| { c.card.still(); c.ink.words = None; cx.notify() });
        self.let_go(cx);
        self.waiting = None;
        self.leave_part(cx);
        cx.notify();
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
        let own = self.tip.as_ref().filter(|o| o.of == (u.id, u.n))?;
        let shade = || vec![shadow(0., 6., 24., 0., ca(0, 0.7), false)];
        let held = self.core.tip_held();
        // Over its word, below only where there's no room (KeywordTips.vue).
        let words = t.words.iter().filter(|_| held).map(|k| {
            let ((w, h), z) = (big(&k.card), ink.z);
            let (left, top) = (x + k.r.0 * z, y + k.r.1 * z);
            let above = top - WORD_AWAY - h;
            let top = if above >= EDGE { above } else { (top + k.r.3 * z + WORD_AWAY).min(tall - h - EDGE) };
            let at = point(px(left.min(wide - w - EDGE).max(EDGE)), px(top));
            // Alt + click on the word keeps its card.
            let word = Bounds::new(point(px(x + k.r.0 * z), px(y + k.r.1 * z)), size(px(k.r.2 * z), px(k.r.3 * z)));
            let key = (k.r.0 as usize) << 16 | k.r.1 as usize;
            let (card, own) = ({ let mut c = k.card.clone(); c.still(); c.cut(k.foot); Rc::new(c) }, Rc::new(Ink { lies: Lies::InTip, words: None, ..self.ink(u.id, z, cx) }));
            let keep = canvas(|_, _, _| (), move |_, _, w, _| {
                let (card, own) = (card.clone(), own.clone());
                w.on_mouse_event(move |e: &MouseDownEvent, phase, w, cx| {
                    if !phase.capture() || e.button != MouseButton::Left || !e.modifiers.alt || !word.contains(&e.position) || kept::is_covered(w) || kept::word_kept(key, cx) { return }
                    let (zoom, card, own) = (w.zoom(), card.clone(), own.clone());
                    let one = kept::WordCard { key, draw: Rc::new(move || card.draw(&own)), layer: Rc::new(|_| div().into_any_element()), word: word.center() * zoom, at: at * zoom, size: Rc::default(), zoom };
                    if kept::keep_word(one, false, cx) { cx.stop_propagation() }
                });
            }).absolute().size_0();
            div().child(keep).when(!kept::word_kept(key, cx), |d| d.child(div().absolute().left(at.x).top(at.y).shadow(shade()).child(self.lifts(0.)).children(woke_ui::places::spot(|| "word card")).child(k.card.draw(&ink))))
        }).collect::<Vec<_>>();
        // Only a held one takes the mouse.
        let tip = div().absolute().left(px(x - AROUND)).top(px(y - AROUND)).child(div().absolute().left(px(AROUND)).top(px(AROUND)).w(px(w)).h(px(h)).shadow(shade()).when(held, |d| d.occlude()).child(self.lifts(0.)).children(woke_ui::places::spot(|| if held { "row tooltip held" } else { "row tooltip" }))).child(own.view.clone());
        Some(deferred(div().absolute().inset_0().child(tip).children(words)).with_priority(4).into_any_element())
    }
    /// The menu of something in a card, where the mouse asked for it (ui/OverlayLayer.vue).
    pub(super) fn item_menu(&self, screen: Size<Pixels>, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (id, card) = self.core.item_menu.as_ref()?;
        // While you play the mouse beside it is the game's.
        let layer = self.core.active.then(|| div().absolute().inset_0().occlude().on_any_mouse_down(cx.listener(|this, _, _, cx| { cx.stop_propagation(); this.with(cx, Core::shut_item_menu); })));
        let Some(card) = card else {
            // `popups` draws it; here is only where the mouse is on it.
            let at = self.popups.read(cx).place()?;
            let z = 1. / self.zoom;
            let on = div().id("item-menu").absolute().left(at.left() * z).top(at.top() * z).w(at.size.width * z).h(at.size.height * z).child(self.lifts(0.)).child(self.area(Spot::Popup, true, |_| ())).on_hover(cx.listener(|this, on: &bool, _, cx| this.hover(Spot::Popup, *on, cx)));
            return Some(div().children(layer.map(|l| deferred(l).with_priority(3))).child(deferred(on).with_priority(11)).absolute().inset_0().into_any_element())
        };
        let ink = Ink { lies: Lies::InMenu, ..self.ink(id, 1. / self.zoom, cx) };
        let (w, h) = (ink.px(card.w.unwrap_or(0.)), ink.px(card.h).min(screen.height - px(2. * EDGE)));
        let at = self.press_at;
        let x = at.x.min(screen.width - w - px(EDGE)).max(px(EDGE));
        let y = if at.y + h > screen.height - px(EDGE) { (at.y - h).max(px(EDGE)) } else { at.y };
        let menu = div().id("item-menu").absolute().left(x).top(y).w(w).h(h).overflow_y_scroll().occlude().shadow(vec![shadow(0., 8., 24., 0., ca(0, 0.6), false)])
            .child(self.lifts(0.)).child(self.area(Spot::Popup, true, |_| ())).child(card.draw(&ink))
            .on_hover(cx.listener(|this, on: &bool, _, cx| this.hover(Spot::Popup, *on, cx)))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation()).on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation());
        Some(deferred(div().absolute().inset_0().children(layer).child(woke_ui::parts::moves::menu("menu comes", menu))).with_priority(3).into_any_element())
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
