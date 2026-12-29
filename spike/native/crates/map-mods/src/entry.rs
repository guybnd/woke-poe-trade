//! What Map mods keeps in the settings, on its window's entry: the ratings are
//! `woke_price::maps`' (one set for the whole app), and the rest, which only this
//! tool knows, is read here. Also fills in what an older version's entry lacks
//! (TypeScript's widget.ts and poe2/state.ts), each time settings come in.
use crate::plan;
use crate::search::Number;
use crate::tablets::{Level, Recipe};
use crate::token::Min;
use serde_json::{Map, Value, json};
use std::collections::HashMap;
use woke_price::maps::settings::{HIGH_VALUE, MapMods, Mode, Profile, Rating, Ratings, Weights};
use woke_price::maps::shared;

pub(crate) fn truthy(v: &Value) -> bool {
    match v { Value::Null => false, Value::Bool(b) => *b, Value::Number(n) => n.as_f64() != Some(0.), Value::String(s) => !s.is_empty(), _ => true }
}
fn put(v: &mut Value, key: &str, to: Value) { if v[key] != to { v[key] = to } }
fn drop_key(v: &mut Value, key: &str) { if let Some(o) = v.as_object_mut() { o.shift_remove(key); } }
fn need_object(v: &mut Value, key: &str) { if !v[key].is_object() { v[key] = json!({}) } }

/// The names a tab's search and list options have in the settings.
pub fn tab_key(m: Mode) -> &'static str { match m { Mode::Maps => "maps", Mode::Heist => "heist", Mode::Charts => "charts" } }
fn ratings_key(m: Mode) -> &'static str { match m { Mode::Maps => "ratings", Mode::Heist => "heistRatings", Mode::Charts => "chartRatings" } }

/// What a rating saved under a mod's older words becomes.
const REWORDED: [(&str, &[&str]); 2] = [
    ("Monsters reflect #% of Physical Damage", &["Rare Monsters have Physical Thorns reflecting # Physical Damage", "#% of Melee Physical Damage taken reflected to Attacker"]),
    ("Monsters reflect #% of Elemental Damage", &["Rare Monsters have Elemental Thorns reflecting # Elemental Damage"]),
];
/// PoE 2's: first lines the data had, and has now. Raise `RENAMED` with new ones.
const RENAMED: i64 = 1;
const WAYSTONES: [(&str, &[&str]); 4] = [
    ("Rare Monsters have # additional Modifiers", &["Rare Monsters have # additional Modifier"]),
    ("Area contains # additional Incubator Queens", &["Area contains an additional Incubator Queen"]),
    ("Natural Rare Monsters in Area have # extra Abyssal Modifiers", &["Natural Rare Monsters in Area have # extra Abyssal Modifier"]),
    ("Monsters inflict # Grasping Vines on Hit", &["Monsters inflict # Grasping Vine on Hit"]),
];
const TABLETS: [(&str, &[&str]); 9] = [
    ("Map is inhabited by # additional Rogue Exiles", &["Map is inhabited by # additional Rogue Exile"]),
    ("Map contains # additional Summoning Circles", &["Map contains an additional Summoning Circle"]),
    ("Unique Monsters have # additional Rare Modifiers", &["Unique Monsters have # additional Rare Modifier"]),
    ("Map contains # additional Abysses", &["Map contains an additional Abyss"]),
    ("# extra packs of Monsters around Vaal Beacons in Map", &["# extra pack of Monsters around Vaal Beacons in Map"]),
    ("Map contains # additional Strongboxes", &["Map contains # additional Strongboxes", "Map contains an additional Strongbox"]),
    ("Map contains # additional Shrines", &["Map contains # additional Shrines", "Map contains an additional Shrine"]),
    ("Map contains # additional Essences", &["Map contains # additional Essences", "Map contains an additional Essence"]),
    ("Map contains # additional Azmeri Spirits", &["Map contains # additional Azmeri Spirits", "Map contains # additional Azmeri Spirit"]),
];
const REMNANTS: [(&str, &[&str]); 1] = [("Runic Monsters apply 1 random Curse on Hit", &["Runic Monsters apply a random Curse on Hit"])];
/// Moves ratings to a mod's new words; one already there is the player's own and stays.
fn move_ratings(ratings: &mut Value, all: &[(&str, &[&str])]) {
    let Some(kept) = ratings.as_object_mut() else { return };
    for (was, now) in all {
        let Some(r) = kept.get(*was).cloned() else { continue };
        for key in *now { if !kept.contains_key(*key) { kept.insert((*key).into(), r.clone()); } }
        if !now.contains(was) { kept.shift_remove(*was); }
    }
}

/// What a price check window of old rated maps by, for the one time it's brought over.
pub struct Old<'a> { /** The settings of the `item-check` window. */ pub check: &'a Value, /** A Heist mod's row by its wording. */ pub heist: &'a HashMap<String, String> }

fn weights_of(v: &Value) -> Value {
    let new = json!(Weights::default());
    let mut out = new.clone();
    for (k, had) in v.as_object().into_iter().flatten() { if had.is_number() || new.get(k).is_none() { out[k] = had.clone() } }
    out
}
fn fresh_profile() -> Value { let p = Profile::default(); json!({ "id": p.id, "name": p.name, "mins": {}, "highlight": "good", "ratings": p.ratings }) }

/// A profile whose number is none (a hand-edited file) gets one; the one in use stays in use.
fn number_profiles(w: &mut Value) {
    let number = |v: &Value| v.as_f64().filter(|n| *n >= 0. && *n <= f64::from(u32::MAX) && n.fract() == 0.);
    let used = w["activeProfile"].clone();
    let Some(all) = w["profiles"].as_array_mut() else { return };
    let mut most = all.iter().filter_map(|p| number(&p["id"])).fold(0., f64::max);
    let mut now = None;
    for p in all.iter_mut().filter(|p| p.is_object() && p["id"].as_u64().is_none_or(|n| u32::try_from(n).is_err())) {
        let was = p["id"].clone();
        let id = json!(number(&was).unwrap_or_else(|| { most += 1.; most }) as u64);
        if now.is_none() && was == used { now = Some(id.clone()) }
        p["id"] = id;
    }
    if let Some(id) = now { w["activeProfile"] = id }
}

/// Fills in the entry. Nothing to do: it stays as it is, to the letter. `old`: once
/// PoE 1's data is there, which tells a Heist mod from a map's.
pub fn fill(w: &mut Value, old: Option<&Old<'_>>) {
    if !truthy(&w["anchor"]) { w["anchor"] = json!({ "pos": "tc", "x": 50, "y": 10 }) }
    if w["profiles"].as_array().is_none_or(|p| p.is_empty()) { w["profiles"] = json!([fresh_profile()]) }
    number_profiles(w);
    if !w["profiles"].as_array().is_some_and(|all| all.iter().any(|p| p["id"] == w["activeProfile"])) { w["activeProfile"] = w["profiles"][0]["id"].clone() }
    if json!(Weights::default()).as_object().is_some_and(|new| new.keys().any(|k| !w["weights"][k].is_number())) { w["weights"] = weights_of(&w["weights"]) }
    if !w["stripOnPriceCheck"].is_boolean() { w["stripOnPriceCheck"] = json!(true) }
    for k in ["hotkey", "regexHotkey"] { if w.get(k).is_none() { w[k] = Value::Null } }
    if !w["regexText"].is_string() { w["regexText"] = json!("") }
    // PoE 2's window wrote its search here once: PoE 1 would paste it.
    if w["regexText"] != "" && (w["regexText"] == w["poe2"]["regexText"]["waystone"] || w["regexText"] == w["poe2"]["regexText"]["tablet"]) { w["regexText"] = json!("") }
    for p in w["profiles"].as_array_mut().into_iter().flatten() {
        if !p.is_object() { *p = fresh_profile() }
        need_object(p, "mins");
        if p["highlight"] != "bad" { put(p, "highlight", json!("good")) }
        for k in ["ratings", "heistRatings", "chartRatings"] { need_object(p, k) }
        for k in ["valdoSkip", "valdoKeep"] { if p.get(k).is_some_and(|v| !v.is_array()) { drop_key(p, k) } }
    }
    if w.get("valdoSeen").is_some_and(|v| !v.is_array()) { drop_key(w, "valdoSeen") }
    if w.get("farmTemplates").is_some_and(|v| !v.is_array()) { drop_key(w, "farmTemplates") }
    else if let Some(all) = w["farmTemplates"].as_array_mut() { all.retain(|t| t["id"].is_string() && t["name"].is_string() && t["on"].is_array()) }
    else { drop_key(w, "farmTemplates") }
    if let Some(old) = old { bring(w, old) }
}

/// Once: Heist's ratings to a list of their own, and what the item check of old
/// had rated. Its letters: "d", "w", "g", one for each of three profiles.
fn bring(w: &mut Value, old: &Old<'_>) {
    if truthy(&w["aptImportedFinal"]) { return }
    let first = !truthy(&w["aptImported"]);
    w["aptImported"] = json!(true);
    w["aptImportedFinal"] = json!(true);
    let Some(profiles) = w["profiles"].as_array_mut() else { return };
    for p in profiles.iter_mut() {
        let Some(ratings) = p["ratings"].as_object() else { continue };
        if !ratings.keys().any(|m| old.heist.contains_key(m)) { continue }
        let (mut stay, mut heist) = (Map::new(), Map::new());
        for (m, r) in ratings { match old.heist.get(m) { Some(row) => heist.insert(row.clone(), r.clone()), None => stay.insert(m.clone(), r.clone()) }; }
        heist.extend(p["heistRatings"].as_object().cloned().unwrap_or_default());
        p["ratings"] = stay.into();
        p["heistRatings"] = heist.into();
    }
    let mut came = false;
    for n in 1..=3u64 {
        let rated: Vec<(&str, &str)> = old.check["maps"]["selectedStats"].as_array().into_iter().flatten().filter_map(|s| {
            let m = s["matcher"].as_str().filter(|m| !m.is_empty())?;
            let r = match s["decision"].as_str()?.as_bytes().get(n as usize - 1)? { b'd' => "deadly", b'w' => "warn", b'g' => "good", _ => return None };
            // Later only Heist's: its card stayed in use after the rest came over.
            (first || old.heist.contains_key(m)).then_some((m, r))
        }).collect();
        came |= old.check["maps"]["selectedStats"].is_array();
        if rated.is_empty() { continue }
        let at = profiles.iter().position(|p| p["id"] == n).or_else(|| first.then(|| {
            let mut p = fresh_profile();
            (p["id"], p["name"], p["ratings"], p["chartRatings"]) = (json!(n), json!(format!("Profile {n}")), json!({}), json!({}));
            profiles.push(p);
            profiles.len() - 1
        }));
        let Some(p) = at.map(|at| &mut profiles[at]) else { continue };
        need_object(p, "heistRatings");
        for (m, r) in rated {
            let (list, key) = match old.heist.get(m) { Some(row) => ("heistRatings", row.as_str()), None => ("ratings", m) };
            if !truthy(&p[list][key]) { p[list][key] = json!(r) }
        }
    }
    if came { profiles.sort_by(|a, b| a["id"].as_f64().unwrap_or(0.).total_cmp(&b["id"].as_f64().unwrap_or(0.))) }
    for p in profiles.iter_mut() { move_ratings(&mut p["ratings"], &REWORDED) }
}

pub const TABS_POE2: [&str; 6] = ["waystone", "tablet", "planner", "juice", "trials", "expedition"];
fn new_poe2() -> Value {
    let new = MapMods::default().poe2;
    json!({
        "waystone": { "ratings": new.waystone.ratings, "highlight": "good", "autoTrim": true, "mins": {} }, "tablet": { "ratings": {}, "highlight": "good", "autoTrim": true, "type": null },
        "juice": { "goal": "rarity" }, "trials": { "ratings": {} }, "expedition": { "ratings": {} }, "tab": "waystone", "kind": "waystone",
        "regexText": { "waystone": "", "tablet": "" }, "renamedV": RENAMED, "remnantRenamedV": RENAMED,
    })
}
/// The same for PoE 2's part, which is only there once PoE 2 was played.
pub fn fill_poe2(w: &mut Value) {
    let mut new = new_poe2();
    if !w["poe2"].is_object() { w["poe2"] = new; return }
    let s = &mut w["poe2"];
    for k in ["waystone", "tablet", "trials", "expedition"] { if !s[k]["ratings"].is_object() { s[k] = new[k].take() } }
    need_object(&mut s["waystone"], "mins");
    if !s["juice"]["goal"].is_string() { s["juice"] = new["juice"].take() }
    if !s["tab"].as_str().is_some_and(|t| TABS_POE2.contains(&t)) { s["tab"] = json!("waystone") }
    if s["kind"] != "waystone" && s["kind"] != "tablet" { s["kind"] = json!(if s["tab"] == "tablet" { "tablet" } else { "waystone" }) }
    if !s["regexText"].is_object() { s["regexText"] = new["regexText"].take() }
    if s["renamedV"] != RENAMED {
        move_ratings(&mut s["waystone"]["ratings"], &WAYSTONES);
        move_ratings(&mut s["tablet"]["ratings"], &TABLETS);
        s["renamedV"] = json!(RENAMED);
    }
    if s["remnantRenamedV"] != RENAMED {
        move_ratings(&mut s["expedition"]["ratings"], &REMNANTS);
        s["remnantRenamedV"] = json!(RENAMED);
    }
}

/// How a PoE 1 tab's search is made, besides its ratings.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Options {
    /// Light up what to skip, not what to run.
    pub bad: bool,
    /// Leave mods out until it fits.
    pub trim: bool,
    /// In `Min`'s order.
    pub mins: Vec<(Min, f64)>,
    pub any: bool,
    pub hide_t17: bool,
}

/// The entry as filled in, with its ratings read.
#[derive(Debug, Clone, PartialEq)]
pub struct Entry { pub raw: Value, pub set: MapMods }
impl Entry {
    pub fn new(raw: Value) -> Option<Entry> { Some(Entry { set: shared::read(&raw)?, raw }) }
    /// The same but for its window: where it stands, how big, open or not.
    pub fn same_picks(&self, other: &Entry) -> bool {
        const WINDOW: [&str; 5] = ["anchor", "wokeSizes", "wokeMinimized", "wmWants", "wmZorder"];
        let (Some(a), Some(b)) = (self.raw.as_object(), other.raw.as_object()) else { return false };
        let left = |a: &Map<String, Value>, b: &Map<String, Value>| a.iter().all(|(k, v)| WINDOW.contains(&k.as_str()) || b.get(k) == Some(v));
        left(a, b) && left(b, a)
    }
    pub fn profile(&self) -> &Value { profile(&self.raw, self.set.profile().id) }
    pub fn min(&self, m: Min) -> f64 { self.profile()["mins"][m.key()].as_f64().unwrap_or(0.) }
    pub fn options(&self, mode: Mode) -> Options {
        let p = self.profile();
        let from = if mode == Mode::Maps { p } else { &p["tabSearch"][tab_key(mode)] };
        Options {
            bad: from["highlight"] == "bad", trim: truthy(&from["autoTrim"]), any: truthy(&p["minsAny"]), hide_t17: truthy(&p["hideT17"]),
            mins: Min::ALL.into_iter().map(|m| (m, self.min(m))).filter(|m| m.1 > 0.).collect(),
        }
    }
    pub fn plan(&self) -> plan::Plan { plan::Plan::read(&self.profile()["planner"], self.set.farms.goal) }
    /// PoE 2's: a waystone's minimums, and whether a tab lights up what to skip and trims.
    pub fn numbers(&self) -> Vec<(Number, f64)> { Number::ALL.into_iter().map(|n| (n, self.raw["poe2"]["waystone"]["mins"][n.key()].as_f64().unwrap_or(0.))).filter(|n| n.1 > 0.).collect() }
    pub fn bad(&self, tab: &str) -> bool { self.raw["poe2"][tab]["highlight"] == "bad" }
    pub fn trim(&self, tab: &str) -> bool { truthy(&self.raw["poe2"][tab]["autoTrim"]) }
    /// How much you want each tablet mod, and what the search makes of it.
    pub fn tablet(&self) -> Recipe {
        let at = &self.raw["poe2"]["tablet"];
        Recipe {
            kind: at["type"].as_str().filter(|t| !t.is_empty()).map(Into::into), light: serde_json::from_value(at["light"].clone()).unwrap_or_default(), bad: self.bad("tablet"),
            levels: self.set.poe2.tablet.ratings.iter().map(|(m, r)| (m.to_owned(), Level::of(m, r, at["levels"][m].as_str()))).collect(), ..Recipe::default()
        }
    }
    /// What the paste key types for a game: the other one's search is never it.
    pub fn paste(&self, poe2: bool) -> &str {
        if !poe2 { return self.raw["regexText"].as_str().unwrap_or("") }
        let kind = if self.raw["poe2"]["kind"] == "tablet" { "tablet" } else { "waystone" };
        self.raw["poe2"]["regexText"][kind].as_str().unwrap_or("")
    }
}
fn profile(w: &Value, id: u32) -> &Value { w["profiles"].as_array().and_then(|all| all.iter().find(|p| p["id"] == id)).unwrap_or(&Value::Null) }
fn profile_mut(w: &mut Value, id: u32) -> Option<&mut Value> { w["profiles"].as_array_mut()?.iter_mut().find(|p| p["id"] == id) }

/// Rates mods in a list of the settings: `Ok` takes them out, any other goes last, as a new one does.
pub fn rate(list: &mut Value, mods: &[&str], r: Rating) {
    if !list.is_object() { *list = json!({}) }
    let Some(kept) = list.as_object_mut() else { return };
    for m in mods { kept.shift_remove(*m); }
    if r != Rating::Ok { for m in mods { kept.insert((*m).into(), json!(r)); } }
}
/// How much you want a tablet mod. `at`: the tablets' part of the settings. A mod of the starter set taken off is kept as "ok", or it would be back.
pub fn rate_tablet(at: &mut Value, m: &str, to: Level) {
    rate(&mut at["ratings"], &[m], to.rating());
    if to.rating() == Rating::Ok && HIGH_VALUE.contains(&m) { at["ratings"][m] = json!(Rating::Ok) }
    shared::lay_level(at, m, match to { Level::Must => Some("must"), Level::Best => Some("best"), Level::Good => Some("good"), _ => None });
}
/// A change to the profile in use.
pub fn on_profile(w: &mut Value, id: u32, change: impl FnOnce(&mut Value)) { if let Some(p) = profile_mut(w, id) { change(p) } }
pub fn ratings_at(p: &mut Value, mode: Mode) -> &mut Value { &mut p[ratings_key(mode)] }
/// Where a tab's search options are, made when they weren't.
pub fn options_at(p: &mut Value, mode: Mode) -> &mut Value {
    if mode == Mode::Maps { return p }
    need_object(p, "tabSearch");
    let at = &mut p["tabSearch"];
    if !at[tab_key(mode)].is_object() { at[tab_key(mode)] = json!({ "highlight": "good", "autoTrim": false }) }
    &mut p["tabSearch"][tab_key(mode)]
}
/// The rating a chip of several mods shows: theirs when it's the same.
pub fn shared_rating(ratings: &Ratings, mods: &[&str]) -> Rating {
    let of = |m: &str| ratings.get(m).unwrap_or_default();
    let first = mods.first().map_or(Rating::Ok, |m| of(m));
    if mods.iter().all(|m| of(m) == first) { first } else { Rating::Ok }
}
/// What a click makes such a chip.
pub fn next_preset(r: Rating) -> Rating { match r { Rating::Ok => Rating::Warn, Rating::Warn => Rating::Deadly, _ => Rating::Ok } }
