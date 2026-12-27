//! The runes you carry, over the game (`woke_reads::ui::Bar`): what it needs of the overlay.
use super::Overlay;
use crate::host::Host;
use crate::platform::{HitArea, Rect};
use gpui::{AnyElement, App, Bounds, Context, DevicePixels, Entity, Subscription, div, prelude::*};
use std::rc::Rc;
use woke_over::Over;
use woke_reads::{solver::Solver, ui::{Bar, BarEvent}};

const CARRY: &str = "woke-runeshape-carry";

pub(super) struct Carrying { bar: Entity<Bar>, /** It's to be seen while you play. */ pub seen: bool, _heard: Subscription }
/// None: a start without that tool.
pub(super) fn new(host: &Host, settings: woke_dock::Shared, over: &Entity<Over>, cx: &mut Context<Overlay>) -> Option<Carrying> {
    let of = host.features.get::<Solver>()?;
    let marks = over.clone();
    let bar = cx.new(|cx| Bar::new(of, settings, Rc::new(move |cx| marks.read(cx).away()), cx));
    let _heard = cx.subscribe(&bar, |this: &mut Overlay, _, e: &BarEvent, cx| match e {
        BarEvent::Shows(on) => {
            if let Some(c) = &mut this.carried { c.seen = *on }
            this.on_screen();
            cx.notify();
        }
        BarEvent::At(all, runes) => {
            let real = |b: &Bounds<DevicePixels>| (b.origin.x.0, b.origin.y.0, b.size.width.0, b.size.height.0);
            // Clicks there stay the game's: only told of is where the mouse is.
            this.rune_areas(runes.iter().map(|r| { let (x, y, w, h) = real(&r.at); HitArea { id: r.id, rect: Rect { x, y, w, h }, takes: false } }).collect());
            let all = all.iter().map(|b| { let (x, y, w, h) = real(b); woke_screen::Rect { x, y, w, h } }).collect();
            this.marks.over.update(cx, |o, cx| o.beside(all, cx));
        }
    });
    Some(Carrying { bar, seen: false, _heard })
}

impl Overlay {
    /// As the icons are told it: `covered`, something has the screen to itself.
    pub(super) fn carried_state(&self, covered: bool, cx: &mut Context<Self>) {
        let Some(c) = &self.carried else { return };
        let (free, open) = (self.found && !covered, self.active);
        c.bar.update(cx, |b, cx| b.state(free, open, cx));
    }
    pub(super) fn carried_over(&self, ids: &[u32], cx: &mut Context<Self>) { if let Some(c) = &self.carried { c.bar.update(cx, |b, cx| b.mouse_over(ids, cx)) } }
    /// Its own key, over a rune on the bar.
    pub(super) fn carried_key(&self, target: &str, cx: &mut Context<Self>) -> bool {
        target.split(':').next() == Some(CARRY) && self.carried.as_ref().is_some_and(|c| c.bar.update(cx, |b, cx| b.take_off(cx)))
    }
    /// `peek`: while Alt is held to look at the game, only with the mouse on one of its runes.
    pub(super) fn carried_drawn(&self, peek: bool, cx: &App) -> Option<AnyElement> {
        let c = self.carried.as_ref().filter(|c| c.seen && (!peek || c.bar.read(cx).is_over()))?;
        Some(div().absolute().top_0().left_0().size_full().child(woke_ui::look::window(self.panel_zoom(), c.bar.clone())).into_any_element())
    }
}
