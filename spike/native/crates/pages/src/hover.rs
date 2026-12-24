//! Places on a page that answer the mouse while the game has the keyboard: a
//! pin, a card over the game, a kept tooltip. Clicks go through the page to the
//! game then, so it sees no mouse itself; the app hands every move, press and
//! Alt here, and does what comes back. Ported from main/src/woke/hover.ts and
//! the mouse part of windowing/OverlayWindow.ts. Pure: it holds no window.
use crate::event;
use serde_json::{Value, json};

/// No Alt press for this long means its release was lost: a held key repeats.
const ALT_REPEAT_MS: f64 = 1500.;
const MAX_HOLD_MS: f64 = 30_000.;
/// Clicks held back from the game with the mouse on no zone end after this.
const RELEASE_AFTER_MS: f64 = 1500.;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Button { Left, Right, Other(u8) }

/// What the app does.
#[derive(Clone, PartialEq, Debug)]
pub enum Do {
    /// To the page.
    Say(String),
    /// Clicks land on the page from now on; the game keeps the keyboard.
    TakeMouse,
    /// Clicks go to the game again.
    GiveMouse,
    /// The page's window takes the keyboard too, without the overlay opening.
    Focus,
    /// The game gets the keyboard back, unless the player is in another program.
    Release,
    /// Which input is wanted; nothing need be watched otherwise.
    Watch { mouse: bool, alt: bool },
}

struct Zone { id: String, owner: String, rect: [f64; 4], activate: bool, alt_only: bool, inside: bool }
impl Zone {
    fn takes(&self, alt: bool) -> bool { self.activate && (!self.alt_only || alt) }
    fn has(&self, x: f64, y: f64) -> bool { let [l, t, w, h] = self.rect; x >= l && x <= l + w && y >= t && y <= t + h }
}

#[derive(Default)]
pub struct Hover {
    zones: Vec<Zone>,
    mouse: Option<(f64, f64)>,
    seen: f64,
    held: Vec<Button>,
    /// A left press that landed on the page and is still down: a drag keeps the mouse.
    press: bool,
    alt: Option<f64>,
    taken: bool,
    card: bool,
    /// The overlay is open: the page has the mouse anyway.
    open: bool,
    game: bool,
    off_since: Option<f64>,
}

impl Hover {
    /// `OVERLAY->MAIN::woke-hover-zones`, with each zone's `px`: left, top, width
    /// and height in real pixels from the page's own corner (the shim adds it).
    /// Mouse places come in the same pixels.
    pub fn zones(&mut self, payload: &Value, now: f64) -> Vec<Do> {
        let owner = payload["owner"].as_str().unwrap_or("").to_string();
        let was = self.wants();
        let mut out = vec![];
        let (old, rest): (Vec<Zone>, Vec<Zone>) = std::mem::take(&mut self.zones).into_iter().partition(|z| z.owner == owner);
        self.zones = rest;
        let fresh: Vec<Zone> = payload["zones"].as_array().into_iter().flatten().filter_map(|z| {
            let id = z["id"].as_str()?.to_string();
            let rect: [f64; 4] = z["px"].as_array()?.iter().map(|n| n.as_f64()).collect::<Option<Vec<_>>>()?.try_into().ok()?;
            let inside = old.iter().any(|o| o.id == id && o.inside);
            Some(Zone { id, owner: owner.clone(), rect, activate: z["activate"] == true, alt_only: z["altOnly"] == true, inside })
        }).collect();
        for o in old.iter().filter(|o| o.inside && !fresh.iter().any(|f| f.id == o.id)) { out.push(said(&o.id, false)) }
        let ids: Vec<String> = fresh.iter().map(|f| f.id.clone()).collect();
        self.zones.extend(fresh);
        self.watch(was, &mut out);
        // A zone can come or go under a mouse that isn't moving.
        self.look(now, &mut out);
        // A page loaded again starts out thinking the mouse is elsewhere.
        for z in self.zones.iter().filter(|z| z.inside && ids.contains(&z.id)) {
            let enter = said(&z.id, true);
            if !out.contains(&enter) { out.push(enter) }
        }
        out
    }
    fn wants(&self) -> (bool, bool) { (!self.zones.is_empty(), self.zones.iter().any(|z| z.alt_only)) }
    fn watch(&mut self, was: (bool, bool), out: &mut Vec<Do>) {
        let now = self.wants();
        if now == was { return }
        out.push(Do::Watch { mouse: now.0, alt: now.1 });
        if was.1 && !now.1 { self.set_alt(None, out) }
        if was.0 && !now.0 {
            self.held.clear();
            (self.press, self.mouse) = (false, None);
            self.give(out);
            self.release(out);
        }
    }
    fn give(&mut self, out: &mut Vec<Do>) { if std::mem::take(&mut self.taken) && !self.open { out.push(Do::GiveMouse) } }
    fn release(&mut self, out: &mut Vec<Do>) { if std::mem::take(&mut self.card) { out.push(Do::Release) } }

    /// Whether a zone that takes clicks is under the mouse.
    fn look(&mut self, now: f64, out: &mut Vec<Do>) -> bool {
        let Some((x, y)) = self.mouse.filter(|_| !self.zones.is_empty()) else { return false };
        let alt = self.alt.is_some();
        let mut on = false;
        for z in &mut self.zones {
            let inside = z.has(x, y);
            if inside != std::mem::replace(&mut z.inside, inside) { out.push(said(&z.id, inside)) }
            on |= inside && z.takes(alt);
        }
        if on {
            self.off_since = None;
            if self.held.is_empty() && !self.taken && !self.card && !self.open && self.game {
                self.taken = true;
                out.push(Do::TakeMouse);
            }
        } else if !(self.press && !self.held.is_empty() && now - self.seen < MAX_HOLD_MS) {
            self.give(out);
            self.release(out);
        }
        on
    }

    pub fn moved(&mut self, x: f64, y: f64, now: f64) -> Vec<Do> {
        let mut out = vec![];
        (self.mouse, self.seen) = (Some((x, y)), now);
        self.look(now, &mut out);
        out
    }
    pub fn pressed(&mut self, button: Button, x: f64, y: f64, now: f64) -> Vec<Do> {
        if self.zones.is_empty() { return vec![] }
        let mut out = vec![];
        // Only then did this click reach the page.
        let reached = self.taken || self.card;
        (self.mouse, self.seen) = (Some((x, y)), now);
        let on = self.look(now, &mut out);
        if !self.held.contains(&button) { self.held.push(button) }
        if button == Button::Left { self.press = on && (reached || self.open) }
        if on && reached && !self.card && !self.open {
            (self.taken, self.card) = (false, true);
            out.push(Do::Focus);
        }
        let inside = self.zones.iter().filter(|z| z.inside);
        match button {
            // The game got it too otherwise, and it may be a skill on its way past.
            Button::Right if reached || self.open => out.extend(inside.map(|z| Do::Say(event("MAIN->OVERLAY::woke-hover-context", json!({ "id": z.id }))))),
            Button::Left => out.extend(inside.map(|z| Do::Say(event("MAIN->OVERLAY::woke-hover-click", json!({ "id": z.id, "taken": reached }))))),
            _ => {}
        }
        out
    }
    pub fn released(&mut self, button: Button, x: f64, y: f64, now: f64) -> Vec<Do> {
        self.held.retain(|b| *b != button);
        if button == Button::Left { self.press = false }
        if self.zones.is_empty() { return vec![] }
        self.moved(x, y, now)
    }
    /// Every press of Alt, repeats too, and its release.
    pub fn alt(&mut self, down: bool, now: f64) -> Vec<Do> {
        let mut out = vec![];
        if self.wants().1 || !down { self.set_alt(down.then_some(now), &mut out); self.look(now, &mut out); }
        out
    }
    fn set_alt(&mut self, to: Option<f64>, out: &mut Vec<Do>) {
        if to.is_some() != std::mem::replace(&mut self.alt, to).is_some() { out.push(Do::Say(event("MAIN->OVERLAY::woke-alt", json!({ "down": to.is_some() })))) }
    }

    /// The overlay opened or closed, and whether the game has the keyboard.
    pub fn focus(&mut self, open: bool, game: bool, now: f64) -> Vec<Do> {
        let mut out = vec![];
        if open { (self.taken, self.card) = (false, false) } else if !game && !self.card { self.give(&mut out) }
        if game && !open { self.card = false }
        (self.open, self.game) = (open, game);
        self.look(now, &mut out);
        out
    }
    /// Twice a second while `busy`: a hook Windows dropped tells of nothing.
    pub fn check(&mut self, x: f64, y: f64, now: f64) -> Vec<Do> {
        let mut out = vec![];
        if self.alt.is_some_and(|at| now - at > ALT_REPEAT_MS) { self.set_alt(None, &mut out); }
        let holding = !self.held.is_empty() && now - self.seen < MAX_HOLD_MS;
        let alt = self.alt.is_some();
        if !(self.taken || self.card) || holding || self.zones.iter().any(|z| z.takes(alt) && z.has(x, y)) { self.off_since = None; return out }
        let since = *self.off_since.get_or_insert(now);
        if now - since >= RELEASE_AFTER_MS {
            self.off_since = None;
            self.mouse = Some((x, y));
            self.give(&mut out);
            self.release(&mut out);
        }
        out
    }
    pub fn busy(&self) -> bool { self.taken || self.card || self.alt.is_some() }
    /// The page loaded again, or went: what it told of is gone. The mouse's place stays.
    pub fn reset(&mut self) -> Vec<Do> {
        let (was, mouse) = (self.wants(), self.mouse);
        let mut out = vec![];
        self.zones.clear();
        self.watch(was, &mut out);
        self.mouse = mouse;
        out
    }
    /// The rescue hotkey: everything back to the game, and the page tells of its zones again.
    pub fn rescue(&mut self) -> Vec<Do> {
        let mut out: Vec<Do> = self.zones.iter().filter(|z| z.inside).map(|z| said(&z.id, false)).collect();
        out.extend(self.reset());
        out.push(Do::Say(event("MAIN->OVERLAY::woke-hover-resend", Value::Null)));
        out
    }
    /// Back from sleep: a button let go meanwhile isn't held.
    pub fn woke_up(&mut self) -> Vec<Do> {
        let mut out = vec![];
        self.held.clear();
        self.press = false;
        self.set_alt(None, &mut out);
        out
    }
}
fn said(id: &str, inside: bool) -> Do { Do::Say(event("MAIN->OVERLAY::woke-hover", json!({ "id": id, "inside": inside }))) }

#[cfg(test)]
mod tests {
    use super::*;
    fn rig(activate: bool, alt_only: bool) -> (Hover, Vec<Do>) {
        let mut h = Hover::default();
        h.focus(false, true, 0.);
        let out = h.zones(&json!({ "owner": "a", "zones": [{ "id": "a:0", "px": [10, 10, 20, 20], "activate": activate, "altOnly": alt_only }] }), 0.);
        (h, out)
    }
    #[test]
    fn takes_the_mouse_over_a_zone_and_gives_it_back() {
        let (mut h, out) = rig(true, false);
        assert_eq!(out, [Do::Watch { mouse: true, alt: false }]);
        assert_eq!(h.moved(5., 5., 1.), []);
        assert_eq!(h.moved(15., 15., 2.), [said("a:0", true), Do::TakeMouse]);
        assert_eq!(h.moved(16., 15., 3.), []);
        assert_eq!(h.moved(50., 15., 4.), [said("a:0", false), Do::GiveMouse]);
    }
    #[test]
    fn a_click_on_a_taken_zone_gets_the_keyboard_and_leaving_returns_it() {
        let (mut h, _) = rig(true, false);
        h.moved(15., 15., 1.);
        let out = h.pressed(Button::Left, 15., 15., 2.);
        assert_eq!(out, [Do::Focus, Do::Say(event("MAIN->OVERLAY::woke-hover-click", json!({ "id": "a:0", "taken": true })))]);
        assert_eq!(h.moved(90., 90., 3.), [said("a:0", false)], "a drag keeps it");
        assert_eq!(h.released(Button::Left, 90., 90., 4.), [Do::Release]);
    }
    #[test]
    fn a_click_through_to_the_game_is_told_as_such() {
        let (mut h, _) = rig(false, false);
        let out = h.pressed(Button::Left, 15., 15., 1.);
        assert_eq!(out, [said("a:0", true), Do::Say(event("MAIN->OVERLAY::woke-hover-click", json!({ "id": "a:0", "taken": false })))]);
        assert_eq!(h.pressed(Button::Right, 15., 15., 2.), []);
    }
    #[test]
    fn a_held_button_catches_nothing() {
        let (mut h, _) = rig(true, false);
        h.pressed(Button::Right, 90., 90., 1.);
        assert_eq!(h.moved(15., 15., 2.), [said("a:0", true)]);
        assert_eq!(h.released(Button::Right, 15., 15., 3.), [Do::TakeMouse]);
    }
    #[test]
    fn alt_only_zones_need_alt_and_a_lost_release_ends() {
        let (mut h, out) = rig(true, true);
        assert_eq!(out, [Do::Watch { mouse: true, alt: true }]);
        let alt = |down| Do::Say(event("MAIN->OVERLAY::woke-alt", json!({ "down": down })));
        assert_eq!(h.moved(15., 15., 1.), [said("a:0", true)]);
        assert_eq!(h.alt(true, 2.), [alt(true), Do::TakeMouse]);
        assert_eq!(h.alt(true, 1000.), []);
        assert!(h.busy());
        assert_eq!(h.check(15., 15., 2600.), [alt(false)]);
        assert_eq!(h.check(15., 15., 3000.), []);
        assert_eq!(h.check(15., 15., 4600.), [Do::GiveMouse], "off every zone that takes clicks");
    }
    #[test]
    fn a_zone_that_goes_lets_go() {
        let (mut h, _) = rig(true, false);
        h.moved(15., 15., 1.);
        let out = h.zones(&json!({ "owner": "a", "zones": [] }), 2.);
        assert_eq!(out, [said("a:0", false), Do::Watch { mouse: false, alt: false }, Do::GiveMouse]);
    }
    #[test]
    fn a_page_loaded_again_hears_where_the_mouse_is() {
        let (mut h, _) = rig(true, false);
        h.moved(15., 15., 1.);
        assert!(h.reset().contains(&Do::GiveMouse));
        let out = h.zones(&json!({ "owner": "b", "zones": [{ "id": "b:0", "px": [0, 0, 99, 99], "activate": true }] }), 2.);
        assert_eq!(out, [Do::Watch { mouse: true, alt: false }, said("b:0", true), Do::TakeMouse]);
        assert_eq!(h.rescue().last(), Some(&Do::Say(event("MAIN->OVERLAY::woke-hover-resend", Value::Null))));
    }
    #[test]
    fn the_open_overlay_has_the_mouse_anyway() {
        let (mut h, _) = rig(true, false);
        h.moved(15., 15., 1.);
        assert_eq!(h.focus(true, false, 2.), []);
        assert_eq!(h.moved(90., 90., 3.), [said("a:0", false)]);
        h.focus(false, true, 4.);
        assert_eq!(h.focus(false, false, 5.), []);
        assert_eq!(h.moved(15., 15., 6.), [said("a:0", true)], "another program is in front");
    }
}
