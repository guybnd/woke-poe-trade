//! The tooltips a player dragged off their rows (`woke_ui::kept`): drawn over
//! everything of ours, and the pinned ones over the game too. There clicks go
//! through them; with Alt held they take the mouse, to be moved or closed.
use super::Overlay;
use crate::platform::{self, HitArea, Rect};
use crate::touch::KEPT;
use gpui::{AnyElement, Context, Entity, Subscription, Window, div, prelude::*};
use woke_ui::kept::KeptTips;

/// The pinned price check's; the icons' areas count from 0, the tooltips' from [`KEPT`].
const CHECK: u32 = 0x6000_0000;

pub(super) struct Keeping {
    tips: Entity<KeptTips>,
    /// One is to be seen while you play.
    pub seen: bool,
    /// The icons', and these, as the platform last had them.
    icons: Vec<HitArea>,
    told: Vec<HitArea>,
    /// The carried runes', as the platform last had them.
    runes: Vec<HitArea>,
    /// The pinned price check, while the mouse rests on it.
    check: Option<HitArea>,
    _heard: Subscription,
}
pub(super) fn new(cx: &mut Context<Overlay>) -> Keeping {
    let tips = KeptTips::host(cx);
    let _heard = cx.observe(&tips, |this, _, cx| this.kept_changed(cx));
    Keeping { tips, seen: false, icons: vec![], told: vec![], runes: vec![], check: None, _heard }
}

impl Overlay {
    fn kept_changed(&mut self, cx: &mut Context<Self>) {
        let (seen, (places, takes)) = { let t = self.kept.tips.read(cx); (t.in_play(), t.areas()) };
        if std::mem::replace(&mut self.kept.seen, seen) != seen { self.on_screen() }
        let real = |v: gpui::Pixels| (f32::from(v) * self.scale).round() as i32;
        let now: Vec<HitArea> = places.into_iter().map(|(id, b)| HitArea {
            id: KEPT + id as u32, takes, rect: Rect { x: real(b.origin.x), y: real(b.origin.y), w: real(b.size.width), h: real(b.size.height) },
        }).collect();
        if now != self.kept.told { self.kept.told = now; self.tell_areas() }
        cx.notify();
    }
    /// The icons over the game have new places.
    pub(super) fn icon_areas(&mut self, areas: Vec<HitArea>) { self.kept.icons = areas; self.tell_areas() }
    pub(super) fn rune_areas(&mut self, areas: Vec<HitArea>) { self.kept.runes = areas; self.tell_areas() }
    /// `at`: on the screen, where it takes the mouse over the game.
    pub(super) fn check_area(&mut self, at: Option<Rect>) {
        let now = at.map(|r| HitArea { id: CHECK, takes: true, rect: Rect { x: r.x - self.rect.x, y: r.y - self.rect.y, ..r } });
        if now != self.kept.check { self.kept.check = now; self.tell_areas() }
    }
    fn tell_areas(&self) { platform::set_hit_areas(&[&self.kept.runes[..], &self.kept.icons[..], self.kept.check.as_slice(), &self.kept.told[..]].concat()) }

    pub(super) fn kept_opened(&mut self, on: bool, cx: &mut Context<Self>) { self.kept.tips.update(cx, |t, cx| t.opened(on, cx)); super::item_ties::opened(on) }
    pub(super) fn kept_alt(&mut self, on: bool, cx: &mut Context<Self>) { self.kept.tips.update(cx, |t, cx| t.alt(on, cx)) }
    pub(super) fn kept_clear(&mut self, cx: &mut Context<Self>) { self.kept.tips.update(cx, |t, cx| t.clear(cx)) }
    /// Escape with the mouse on one closes that one.
    pub(super) fn kept_escape(&mut self, window: &Window, cx: &mut Context<Self>) -> bool { let at = window.mouse_position(); self.kept.tips.update(cx, |t, cx| t.escape(at, cx)) }
    pub(super) fn kept_drawn(&self, cx: &Context<Self>) -> Option<AnyElement> {
        (!self.hidden && self.kept.tips.read(cx).busy()).then(|| div().absolute().top_0().left_0().size_full().child(self.kept.tips.clone()).into_any_element())
    }
}
