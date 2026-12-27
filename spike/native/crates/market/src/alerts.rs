//! The watchlist and its price alerts, as they are in the settings. An alert is
//! kept in divines, so it means the same later in a league; the Divine Orb's
//! own in chaos (`typed::scale`).
use serde_json::{Value, json};
use woke_net::prices::list::{Item, Key};
use woke_net::prices::typed::{self, Unit};
use woke_net::prices::units::Rates;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Side { Above, Below }
impl Side {
    pub fn sign(self) -> &'static str { match self { Side::Above => "≥", Side::Below => "≤" } }
    fn field(self) -> &'static str { match self { Side::Above => "aboveDiv", Side::Below => "belowDiv" } }
    /// Where it was before: in chaos, or PoE 2's exalts.
    fn before(self) -> &'static str { match self { Side::Above => "above", Side::Below => "below" } }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Watched {
    pub kind: String,
    pub name: String,
    pub variant: String,
    above: Option<f64>,
    below: Option<f64>,
    /// The alert its last price is past.
    pub past: Option<Side>,
}
fn word(w: &Value, k: &str) -> String { w[k].as_str().unwrap_or("").into() }
fn limit(w: &Value, side: Side) -> Option<f64> { w[side.field()].as_f64().filter(|v| *v > 0.) }
fn past(w: &Value) -> Option<Side> { match w["alertState"].as_str() { Some("above") => Some(Side::Above), Some("below") => Some(Side::Below), _ => None } }
impl Watched {
    fn read(w: &Value) -> Watched { Watched { kind: word(w, "type"), name: word(w, "name"), variant: word(w, "variant"), above: limit(w, Side::Above), below: limit(w, Side::Below), past: past(w) } }
    pub fn key(&self) -> Key<'_> { (&self.kind, &self.name, &self.variant) }
    pub fn limit(&self, side: Side) -> Option<f64> { match side { Side::Above => self.above, Side::Below => self.below } }
    pub fn any(&self) -> bool { self.above.is_some() || self.below.is_some() }

    /// As it's typed and shown. With no divine rate yet, in divines.
    pub fn shown(&self, side: Side, rates: &Rates) -> Option<f64> {
        let v = self.limit(side)?;
        Some(typed::number(match divine(rates) { Some(d) => v * typed::scale(&self.name, d) / rates.typed(&self.name).chaos, None => v }))
    }
    /// The same on the row's own price line, in the line's unit.
    pub fn level(&self, side: Side, rates: &Rates) -> Option<f64> { Some(self.limit(side)? * typed::scale(&self.name, divine(rates)?) / rates.typed(&self.name).chaos) }
    /// "≥ 12 div", for its row and its card.
    pub fn text(&self, side: Side, rates: &Rates) -> Option<String> { Some(format!("{} {}{}", side.sign(), typed::text(self.shown(side, rates)?), unit(&self.name, rates).suffix())) }
    /// The hover of the bell.
    pub fn title(&self, rates: &Rates) -> String {
        let set: Vec<String> = [Side::Above, Side::Below].into_iter().filter_map(|s| self.text(s, rates)).collect();
        if set.is_empty() { "Set a price alert".into() } else { format!("Alert at {}", set.join(" or ")) }
    }
}
fn divine(rates: &Rates) -> Option<f64> { rates.divine.filter(|d| *d > 0.) }
/// The unit an alert is typed and shown in: divines while nobody knows what one is worth.
pub fn unit(item: &str, rates: &Rates) -> Unit { if divine(rates).is_some() { rates.typed(item) } else { Unit { label: "div", chaos: 1. } } }

// ---- in the settings ----

/// What each game keeps for itself: PoE 1's is the tool's own, PoE 2's under "poe2".
pub fn game(tool: &Value, poe2: bool) -> &Value { if poe2 { &tool["poe2"] } else { tool } }
pub fn game_mut(tool: &mut Value, poe2: bool) -> &mut Value {
    if !poe2 { return tool }
    if !tool["poe2"].is_object() { tool["poe2"] = json!({ "watchlist": [], "minChaos": 5, "typeFilter": "" }) }
    &mut tool["poe2"]
}
pub fn watchlist(tool: &Value, poe2: bool) -> Vec<Watched> { game(tool, poe2)["watchlist"].as_array().into_iter().flatten().map(Watched::read).collect() }
fn list(tool: &mut Value, poe2: bool) -> &mut Vec<Value> {
    let g = game_mut(tool, poe2);
    if !g["watchlist"].is_array() { g["watchlist"] = json!([]) }
    g["watchlist"].as_array_mut().expect("just made")
}
fn is(w: &Value, key: Key) -> bool { Watched::read(w).key() == key }

/// Watches it, or no longer. The list as it was, for Undo, when it was watched.
pub fn toggle(tool: &mut Value, poe2: bool, key: Key) -> Option<Value> {
    let all = list(tool, poe2);
    if !all.iter().any(|w| is(w, key)) {
        all.push(json!({ "type": key.0, "name": key.1, "variant": key.2 }));
        return None;
    }
    let was = Value::from(all.clone());
    all.retain(|w| !is(w, key));
    Some(was)
}
/// Undo: those that are gone come back where they were, with their alerts;
/// what was starred or set meanwhile stays.
pub fn back(tool: &mut Value, poe2: bool, was: &Value) {
    let all = list(tool, poe2);
    for (i, w) in was.as_array().into_iter().flatten().enumerate() {
        if !all.iter().any(|a| is(a, Watched::read(w).key())) { all.insert(i.min(all.len()), w.clone()) }
    }
}
/// `typed`: in the unit shown; none, zero or less: off.
pub fn set(tool: &mut Value, poe2: bool, key: Key, side: Side, typed: Option<f64>, rates: &Rates) {
    let Some(w) = list(tool, poe2).iter_mut().find(|w| is(w, key)) else { return };
    let kept = typed.filter(|n| n.is_finite() && *n > 0.).map(|n| divine(rates).map_or(n, |d| n * rates.typed(key.1).chaos / typed::scale(key.1, d)));
    w[side.field()] = json!(kept.filter(|v| *v > 0.));
    // Its limit from before the change of unit is done with.
    if let Some(w) = w.as_object_mut() { w.shift_remove(side.before()); }
    w["alertState"] = Value::Null;
}

/// Limits saved in chaos (PoE 1) or exalts (PoE 2; an Exalted Orb's in chaos)
/// before December 2026, into divines at these rates: they read as they did.
fn into_divines(w: &mut Value, rates: &Rates, poe2: bool) {
    let old = |w: &Value, s: Side| w[s.before()].as_f64();
    if w["above"].is_null() && w["below"].is_null() { return }
    let Some(d) = divine(rates) else { return };
    let per = if poe2 && w["name"] != "Exalted Orb" { rates.exalt.filter(|e| *e > 0.) } else { Some(1.) };
    let Some(per) = per else { return };
    let scale = typed::scale(w["name"].as_str().unwrap_or(""), d);
    for s in [Side::Above, Side::Below] {
        if w.get(s.field()).is_none() { w[s.field()] = json!(old(w, s).filter(|v| *v > 0.).map(|v| v * per / scale)) }
        if let Some(w) = w.as_object_mut() { w.shift_remove(s.before()); }
    }
}

/// A price went past one of your alerts.
#[derive(Clone, Debug, PartialEq)]
pub struct Fired { pub title: String, pub body: String }

/// New prices against every alert. An alert is told of once each time it's
/// crossed: which side the price is on is kept with it.
pub fn check(tool: &mut Value, poe2: bool, rates: &Rates, price: impl Fn(Key) -> Option<f64>) -> Vec<Fired> {
    let mut out = vec![];
    if !game(tool, poe2)["watchlist"].is_array() { return out }
    for w in list(tool, poe2).iter_mut().filter(|w| w.is_object()) {
        into_divines(w, rates, poe2);
        let it = Watched::read(w);
        // No price now: it stays on the side it was.
        let (true, Some(chaos), Some(d)) = (it.any(), price(it.key()), divine(rates)) else { continue };
        let now = chaos / typed::scale(&it.name, d);
        let past = if it.above.is_some_and(|l| now >= l) { Some(Side::Above) } else if it.below.is_some_and(|l| now <= l) { Some(Side::Below) } else { None };
        if past == it.past { continue }
        w["alertState"] = json!(past.map(|s| s.before()));
        let Some(side) = past else { continue };
        let u = rates.typed(&it.name);
        out.push(Fired {
            title: if it.variant.is_empty() { it.name.clone() } else { format!("{} ({})", it.name, it.variant) },
            body: format!("{}{} is at or {} your {}{} alert", typed::text(chaos / u.chaos), u.suffix(), side.before(), typed::text(it.shown(side, rates).unwrap_or(0.)), u.suffix()),
        });
    }
    out
}
/// Whether `check` has anything to look at.
pub fn any(tool: &Value, poe2: bool) -> bool { game(tool, poe2)["watchlist"].as_array().into_iter().flatten().any(|w| Watched::read(w).any() || !w["above"].is_null() || !w["below"].is_null()) }

/// The price of something watched, in the unit it's watched in.
pub fn price_text(item: &Item, rates: &Rates) -> String { let u = rates.typed(&item.name); format!("{}{}", typed::text(item.chaos / u.chaos), u.suffix()) }
