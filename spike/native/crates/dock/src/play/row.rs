//! The icon row's settings: its order, where it stands, what is put away and
//! for how long. Ported from dock/dock.ts, dismiss-rules.ts, place.ts and click.ts.
use super::zone::{Here, Zone};
use serde_json::{Value, json};
use std::collections::HashMap;
use woke_settings::Settings;

/// Fixed, so icons don't jump around as they come and go.
pub const ORDER: [&str; 25] = [
    "toolkit", "whats-new", "trade", "last-searches", "campaign", "run-timer", "lab", "lab-gems", "challenges", "mechanics", "stacked-decks", "boss-runs", "session-analytics",
    "essence-scan", "runeshape-scan", "trade-live", "atlas", "regex-library", "market", "scarab-flip", "loot-filter", "wickerman", "pob-builds", "net-worth", "update",
];
/// Those that put up a line when something happens.
pub const PEEKS: [&str; 5] = ["campaign", "lab", "loot-filter", "trade", "trade-live"];
pub fn order(id: &str) -> usize { ORDER.iter().position(|o| *o == id).unwrap_or(ORDER.len()) }

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Place { pub x: f64, pub y: f64, /** `x` is the row's middle, until it's dragged. */ pub centred: bool, pub vertical: bool }

const MESSAGE_SECONDS: f64 = 30.;

/// Reads the row's settings; everything unset is as a new player has it.
pub struct Row<'a>(pub &'a Value);
impl<'a> Row<'a> {
    pub fn of(s: &'a Settings) -> Row<'a> { Row(&s.value["woke"]["dock"]) }
    pub fn place(&self) -> Place {
        let d = self.0;
        if !d.is_object() { return Place { x: 50., y: 92., centred: true, vertical: false } }
        Place { x: d["x"].as_f64().unwrap_or(50.), y: d["y"].as_f64().unwrap_or(92.), centred: d["centred"] == true, vertical: d["vertical"] == true }
    }
    fn lists(&self, key: &str, id: &str) -> bool { self.0[key].as_array().is_some_and(|l| l.iter().any(|x| x == id)) }
    pub fn hidden(&self, id: &str) -> bool { self.lists("hidden", id) }
    /// The player wants the row at all.
    pub fn on(&self) -> bool { self.0["shown"] != false }
    pub fn hover_opens(&self) -> bool { self.0["hoverOpens"] != false }
    pub fn all_peeks(&self) -> bool { self.0["peeks"] != false }
    pub fn peeks(&self, id: &str) -> bool { self.all_peeks() && !self.lists("noPeek", id) }
    pub fn message_ms(&self) -> f64 { self.0["messageSeconds"].as_f64().unwrap_or(MESSAGE_SECONDS) * 1000. }
    pub fn until(&self, id: &str) -> Option<f64> { self.0["dismissed"][id].as_f64() }
    /// How much bigger than M the icons are.
    pub fn zoom(&self) -> f32 { woke_settings::dock::zoom_of(self.0["size"].as_str()) }
    pub fn size(&self) -> &str { self.0["size"].as_str().unwrap_or("m") }
    /// Pale while you play, until the mouse is near.
    pub fn fades(&self) -> bool { self.0["fade"] != false }
    /// Where it stands among the others. One the player's own order doesn't know, of a newer version, comes last.
    pub fn rank(&self, id: &str) -> usize { self.0["order"].as_array().and_then(|l| l.iter().position(|x| x == id)).unwrap_or(ORDER.len() + order(id)) }
    /// The player wants it where they are now. Before the log says where that is, it's there.
    pub fn wanted_in(&self, id: &str, z: &Zone) -> bool { z.kind.is_none() || !self.lists(if z.at_home() { "noTown" } else { "noMaps" }, id) }
    /// No messages until then: the row's bell.
    pub fn quiet_until(&self) -> Option<f64> { self.0["quietUntil"].as_f64() }
    pub fn tip_closed(&self, id: &str) -> bool { self.lists("closedTips", id) }
}

/// The row's settings to change, made first if they aren't there.
fn own(s: &mut Settings) -> &mut Value {
    if !s.value["woke"].is_object() { s.value["woke"] = json!({}) }
    let w = &mut s.value["woke"];
    if !w["dock"].is_object() { w["dock"] = json!({ "x": 50, "y": 92, "centred": true, "vertical": false, "peeks": true, "noPeek": [], "hidden": [], "dismissed": {} }) }
    let d = &mut w["dock"];
    for k in ["noPeek", "hidden"] { if !d[k].is_array() { d[k] = json!([]) } }
    if !d["dismissed"].is_object() { d["dismissed"] = json!({}) }
    d
}
fn list(s: &mut Settings, key: &str, id: &str, on: bool) {
    let l = own(s)[key].as_array_mut().unwrap();
    l.retain(|x| x != id);
    if on { l.push(id.into()) }
}
/// Dragged: from now on the place is its top left corner.
pub fn set_place(s: &mut Settings, x: f64, y: f64) {
    let round = |v: f64, most: f64| (v.clamp(0., most) * 10.).round() / 10.;
    let d = own(s);
    d.as_object_mut().unwrap().remove("centred");
    d["x"] = round(x, 97.).into();
    d["y"] = round(y, 96.).into();
}
pub fn set(s: &mut Settings, key: &str, to: Value) { own(s)[key] = to }
/// Dragged to just before that one, or after it.
pub fn move_icon(s: &mut Settings, id: &str, by: &str, after: bool) {
    let mut all = ORDER.to_vec();
    { let row = Row::of(s); all.sort_by_key(|i| row.rank(i)); }
    let Some(id) = all.iter().position(|i| *i == id).map(|i| all.remove(i)) else { return };
    let Some(at) = all.iter().position(|i| *i == by) else { return };
    all.insert(at + usize::from(after), id);
    own(s)["order"] = json!(all);
}
pub fn flip(s: &mut Settings) { let v = Row::of(s).place().vertical; own(s)["vertical"] = (!v).into() }
pub fn set_peeks(s: &mut Settings, id: &str, on: bool) { list(s, "noPeek", id, !on) }
pub fn close_tip(s: &mut Settings, id: &str) { set_tip(s, id, false) }
/// A hint in a card, from now on shown or put away.
pub fn set_tip(s: &mut Settings, id: &str, shown: bool) {
    let d = own(s);
    if !d["closedTips"].is_array() { d["closedTips"] = json!([]) }
    list(s, "closedTips", id, !shown);
}

/// Where a row this big goes, whole on the screen. `middle`: the width it's
/// centred for, which waits while an icon is in use, or the row would slide out from under the mouse.
pub fn spot(p: Place, size: (f32, f32), middle: f32, screen: (f32, f32)) -> (f32, f32) {
    let (x, y) = (p.x as f32 / 100. * screen.0, p.y as f32 / 100. * screen.1);
    let left = if p.centred { (x - middle / 2.).min(screen.0 - size.0).max(0.) } else { x.min(screen.0 - size.0) };
    (left, y.min(screen.1 - size.1))
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Click { Card, Game, Window }
/// A click on an icon while you play. With hover cards off it's the only way to the card.
pub fn click(own_click: bool, window: bool, hover_opens: bool) -> Click {
    if !hover_opens { Click::Card } else if own_click { Click::Game } else if window { Click::Window } else { Click::Card }
}

// ---- icons put away ----

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum For { Here, HalfHour, Today, Always }
/// Those for this map or visit are gone with a restart.
#[derive(Default)]
pub struct Away { here: HashMap<String, Here> }
/// Puts back only what one dismissal put away.
#[derive(Clone, Debug, PartialEq)]
pub struct Undo { ids: Vec<String>, here: HashMap<String, Here>, timed: Vec<(String, f64)>, hidden: Vec<String> }

const MINUTE: f64 = 60_000.;
/// The next midnight on this PC's clock. `offset`: minutes to add to UTC.
pub fn end_of_today(now: f64, offset: f64) -> f64 {
    let local = now + offset * MINUTE;
    ((local / 86_400_000.).floor() + 1.) * 86_400_000. - offset * MINUTE
}
/// "23 min left", "2 h left".
pub fn time_left(until: f64, now: f64) -> String {
    let min = ((until - now) / MINUTE).ceil().max(1.);
    if min < 60. { format!("{min} min left") } else { format!("{} h left", (min / 60.).ceil()) }
}

impl Away {
    pub fn is(&self, s: &Settings, id: &str, now: f64) -> bool { self.here.contains_key(id) || Row::of(s).until(id).is_some_and(|t| t > now) }
    /// `ids`: an icon and those folded into its card. What to say, and the way back.
    pub fn put(&mut self, s: &mut Settings, ids: &[&str], how: For, zone: &Zone, now: f64, offset: f64) -> (String, Undo) {
        let undo = Undo {
            ids: ids.iter().map(|i| i.to_string()).collect(),
            here: self.here.iter().filter(|(id, _)| ids.contains(&id.as_str())).map(|(a, b)| (a.clone(), b.clone())).collect(),
            timed: ids.iter().filter_map(|id| Some((id.to_string(), Row::of(s).until(id)?))).collect(),
            hidden: ids.iter().filter(|id| Row::of(s).hidden(id)).map(|i| i.to_string()).collect(),
        };
        let said = match how {
            For::Here => {
                let here = Here::of(zone);
                for id in ids { self.here.insert(id.to_string(), here.clone()); }
                format!("for {}", here.phrase)
            }
            For::Always => {
                for id in ids { self.back(s, id); list(s, "hidden", id, true) }
                "for good".into()
            }
            For::HalfHour | For::Today => {
                let half = how == For::HalfHour;
                let until = if half { now + 30. * MINUTE } else { end_of_today(now, offset) };
                for id in ids { own(s)["dismissed"][*id] = until.into() }
                if half { "for 30 minutes" } else { "for today" }.into()
            }
        };
        (said, undo)
    }
    pub fn undo(&mut self, s: &mut Settings, u: Undo) {
        for id in &u.ids { self.back(s, id) }
        self.here.extend(u.here);
        for (id, t) in u.timed { own(s)["dismissed"][id] = t.into() }
        for id in u.hidden { list(s, "hidden", &id, true) }
    }
    /// Back in the row, however it was put away.
    pub fn back(&mut self, s: &mut Settings, id: &str) {
        self.here.remove(id);
        own(s)["dismissed"].as_object_mut().unwrap().remove(id);
        list(s, "hidden", id, false);
    }
    /// Something new happened: back, unless put away for good. True when the settings changed.
    pub fn wake(&mut self, s: &mut Settings, id: &str) -> bool {
        self.here.remove(id);
        let timed = Row::of(s).until(id).is_some();
        if timed { own(s)["dismissed"].as_object_mut().unwrap().remove(id); }
        timed
    }
    /// What the grip can bring back: the icon, and how long it's away.
    pub fn list(&self, s: &Settings, now: f64) -> Vec<(&'static str, String)> {
        let row = Row::of(s);
        ORDER.iter().filter(|id| **id != "net-worth" || s.widget_on("woke-net-worth")).filter_map(|id| {
            if row.hidden(id) { return Some((*id, "always".to_string())) }
            if let Some(h) = self.here.get(*id) { return Some((*id, h.phrase.into())) }
            row.until(id).filter(|t| *t > now).map(|t| (*id, time_left(t, now)))
        }).collect()
    }
    /// The area line comes first and has no name yet; its kind can still change.
    pub fn moved(&mut self, z: &Zone) -> bool {
        let n = self.here.len();
        if !z.name.is_empty() { self.here.retain(|_, h| !h.ended(z)) }
        n != self.here.len()
    }
    /// When the next one put away for a time comes back.
    pub fn next(&self, s: &Settings, now: f64) -> Option<f64> {
        Row::of(s).0["dismissed"].as_object()?.values().filter_map(Value::as_f64).filter(|t| *t > now).min_by(f64::total_cmp)
    }
}
