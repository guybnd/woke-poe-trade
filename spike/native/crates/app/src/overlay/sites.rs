//! Other sites in the tools' own windows (woke_window::site): where each stands, and what lies over it.
use super::*;
use super::windows::Layer;
use woke_pages::sites::Heard;
use woke_window::site::{self, Front};

/// The price check and its list, as they are drawn.
pub(super) const CHECK: &str = "check";

impl Overlay {
    /// Joins them to the tools' browser.
    pub(super) fn join_sites(tools: &Entity<Tools>, cx: &mut App) {
        let tools = tools.downgrade();
        site::connect(move |id, ask, cx| {
            tools.update(cx, |t, cx| t.site(id, ask, cx)).unwrap_or(false)
        }, cx);
    }
    /// Painted last: once the frame is done, they go where it has them.
    pub(super) fn sites_ears(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let (me, had) = (cx.entity().downgrade(), !self.sites_at.is_empty());
        canvas(|_, _, _| (), move |_, _, w, cx| if had || site::any_drawn() { w.defer(cx, move |w, cx| { let _ = me.update(cx, |this, cx| this.sites_drawn(w, cx)); }) }).absolute().size_0()
    }
    fn sites_drawn(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        // The small cards beside the mouse go in a moment: no hole is cut for them, the pages wait.
        // So do they while the scan area is set, all over the screen.
        let away = !self.windows_seen() || self.area_drawn(cx).is_some() || matches!(self.open.as_ref().map(|o| &o.shown), Some(Shown::Card { .. } | Shown::Rule { .. }));
        let screen = w.viewport_size();
        let tip = w.tooltip_at();
        let now = if away { vec![] } else {
            let windows = self.windows.read(cx);
            site::placed(windows, |owner| {
                let mut front = Front { at: tip.into_iter().chain(self.dock.read(cx).popup_at()).chain(self.steps_at(cx)).chain(self.play.icons.read(cx).front().iter().copied()).collect(), named: vec![] };
                let layers = self.layers_drawn(cx);
                let from = owner.and_then(|id| layers.iter().position(|l| *l == Layer::Tool(id))).map_or(0, |i| i + 1);
                for l in layers.into_iter().skip(from) {
                    match l {
                        Layer::Check => front.named.push(CHECK),
                        Layer::Loot => if let Some(up) = &self.loot_up { front.at.push(self.loot_standing(screen)); front.at.extend(up.editor.read(cx).popup_at(cx)) },
                        Layer::Tool(id) => if let Some(f) = windows.frame(id) { let (at, menu) = f.read(cx).place(cx); front.at.push(at); front.at.extend(menu) },
                    }
                }
                front
            }, self.scale, cx)
        };
        site::place(&now, cx);
        let now: Vec<_> = now.into_iter().map(|p| p.1).collect();
        if self.sites_at != now { self.sites_at = now; self.see_tools(screen, cx) }
    }
    pub(super) fn site_said(&mut self, id: u64, heard: &Heard, w: &mut Window, cx: &mut Context<Self>) {
        let owner = || site::window_of(id, self.windows.read(cx));
        // With both, a key that was nobody's shows where the keyboard was.
        if let Heard::Held(on) = heard { self.say(format!("a site {} the keyboard: {}", if *on { "has" } else { "lost" }, id & 0xffff)) }
        match heard {
            Heard::Held(true) => {
                // As a click anywhere else in its window: in front, and no menu stays open.
                let owner = owner();
                self.windows.clone().update(cx, |all, cx| all.close_menus(cx));
                self.dock.update(cx, |d, cx| d.close_popup(cx));
                self.play.icons.update(cx, |p, cx| p.pressed_beside(cx));
                match owner {
                    Some(id) => { self.raise(Layer::Tool(id), cx); self.windows.clone().update(cx, |all, cx| all.page_held(id, w, cx)) }
                    None => w.focus(&self.keys, cx),
                }
            }
            Heard::Key(key) => { self.say(format!("a key in a site: {key}")); match key.as_str() {
                "Escape" => if !self.window_back_out(w, cx) { self.escape(cx) },
                // One that is alone is out of sight with the overlay, and back with it: the same as Escape.
                "Ctrl + W" => match owner() { Some(id) if self.by_itself(cx) == Some(id) => self.escape(cx), Some(id) => self.shut_own(id, cx), None => {} },
                key if self.settings.borrow().value["overlayKey"] == key => self.leave(cx),
                _ => {}
            } }
            _ => {}
        }
        site::heard(id, heard.clone(), cx);
    }
}
