//! The gold outline on the item that was checked: found on the screen at the price check key, drawn while the
//! check opens, and there until it closes. An item that isn't found has none.
use super::*;
use woke_ui::parts::trace::{Trace, trace};

/// The same item checked again: our own line lies on its edge by then, and the box comes out a little smaller.
const SAME: i32 = 6;

pub(super) struct Outline { /** Where the mouse was. */ at: (i32, i32), /** On the screen. */ item: Rect, trace: Rc<Trace>, n: u64 }

impl Overlay {
    /// Off the window's thread: the check never waits for it.
    pub(super) fn find_item(&mut self, at: (i32, i32), cx: &mut Context<Self>) {
        let Some(sight) = self.host.sight().filter(|_| self.web.read(cx).settings.circle) else { return };
        let looks = cx.background_spawn(async move { sight.item_at(at) });
        cx.spawn(async move |this, cx| {
            let found = looks.await;
            let _ = this.update(cx, |this, cx| {
                let was = this.outline.take();
                let n = was.as_ref().map_or(0, |o| o.n + 1);
                this.outline = found.map(|r| {
                    let item = was.map(|o| o.item).filter(|o| [(o.x, r.x), (o.y, r.y), (o.x + o.w, r.x + r.w), (o.y + o.h, r.y + r.h)].iter().all(|(a, b)| (a - b).abs() <= SAME)).unwrap_or(r);
                    Outline { at, item, trace: Trace::round(size(px(item.w as f32 / this.scale), px(item.h as f32 / this.scale))), n }
                });
                cx.notify();
            });
        }).detach();
    }
    /// Under the check, for as long as that is seen.
    pub(super) fn outline_drawn(&self, solid: f32, cx: &App) -> Option<moves::Part> {
        // Currency and the like have the small poe.ninja card.
        let Some(Open { shown: Shown::Window(Checked { at, .. }) | Shown::Card { mouse: at, .. }, fade: Some(_), .. }) = &self.open else { return None };
        let o = self.outline.as_ref().filter(|o| o.at == *at && self.web.read(cx).settings.circle && self.layers_drawn(cx).contains(&Layer::Check))?;
        let (place, long) = (self.on_window((o.item.x, o.item.y)), |v: i32| px(v as f32 / self.scale));
        Some(moves::part(o.n, div().absolute().left(place.x).top(place.y).w(long(o.item.w)).h(long(o.item.h)).opacity(solid).child(trace(&o.trace, false))).goes(moves::shuts))
    }
}
