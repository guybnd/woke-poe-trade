//! Map mods' settings are one set for the whole app: they lie on its window in
//! the app's settings, where the Map mods page has them too. This reads them for
//! the price check's strips and lays a change made there back, that change only:
//! what else the window keeps (its search, its planner) isn't ours to touch.
use super::settings::{Farms, HIGH_VALUE, Goal, MapMods, Poe2, Profile, Rating, Ratings, Tab, TabletSearch, Template, Weights, starts_best};
use serde_json::{Map, Value, json};

pub const KIND: &str = "woke-map-mods";
const SEARCHES: &str = "tabletSearches";

fn words(v: &Value) -> Vec<String> { v.as_array().into_iter().flatten().filter_map(|t| t.as_str()).map(Into::into).collect() }
fn ratings(v: &Value) -> Ratings {
    Ratings(v.as_object().into_iter().flatten().filter_map(|(m, r)| Some((m.clone(), rating(r.as_str()?)?))).collect())
}
fn rating(word: &str) -> Option<Rating> {
    Some(match word { "deadly" => Rating::Deadly, "warn" => Rating::Warn, "good" => Rating::Good, _ => return None })
}
fn word(r: Rating) -> Value { match r { Rating::Deadly => "deadly", Rating::Warn => "warn", Rating::Good => "good", Rating::Ok => "ok" }.into() }
fn without_nulls(v: &Value) -> Value {
    match v { Value::Object(o) => o.iter().filter(|(_, v)| !v.is_null()).map(|(k, v)| (k.clone(), without_nulls(v))).collect::<Map<_, _>>().into(), v => v.clone() }
}
fn plain<T: serde::de::DeserializeOwned>(v: &Value) -> Option<T> { serde_json::from_value(without_nulls(v)).ok() }

fn farms(at: &Value) -> Farms {
    Farms {
        goal: plain::<Goal>(&at["goal"]).unwrap_or_default(),
        farm_templates: at["farmTemplates"].as_array().into_iter().flatten().filter_map(plain::<Template>).filter(|t| !t.id.is_empty()).collect(),
        farm_template: at["farmTemplate"].as_str().map(Into::into),
    }
}

/// The high value mods are rated Good until the player says otherwise, also where the window was set up before
/// they were: one taken off is kept as "ok".
fn with_high(mut t: Tab, kept: &Value) -> Tab {
    let new: Vec<&str> = HIGH_VALUE.into_iter().filter(|m| kept[*m].is_null()).collect();
    if !new.is_empty() { t.ratings.rate(&new, Rating::Good) }
    t
}
fn lay_high(now: &Tab, at: &mut Value) {
    let Some(kept) = object(at, "ratings") else { return };
    for m in HIGH_VALUE { if now.ratings.get(m).is_none() { kept.insert(m.into(), word(Rating::Ok)); } }
}

/// How much a Good tablet mod is wanted, where Map mods keeps it: "must", "best" or "good". Rated anew it's plain Good.
pub fn lay_level(tablet: &mut Value, key: &str, level: Option<&str>) {
    let level = level.filter(|l| *l != "good" || starts_best(key));
    match level {
        Some(l) => if let Some(all) = object(tablet, "levels") { all.insert(key.into(), l.into()); },
        None => if let Some(all) = tablet.get_mut("levels").and_then(Value::as_object_mut) { all.shift_remove(key); },
    }
}

/// Whether the window has been set up: before that it holds nothing of the player's.
pub fn is_set_up(widget: &Value) -> bool {
    widget["wmFlags"][0] != "uninitialized" && widget["profiles"].as_array().is_some_and(|p| !p.is_empty())
}
/// What the window has. None: it isn't there, or never was opened.
pub fn read(widget: &Value) -> Option<MapMods> {
    if !is_set_up(widget) { return None }
    let new = MapMods::default();
    let profiles = widget["profiles"].as_array()?.iter().filter_map(|p| Some(Profile {
        id: p["id"].as_u64()?.try_into().ok()?, name: p["name"].as_str().unwrap_or("").into(),
        ratings: ratings(&p["ratings"]), heist_ratings: ratings(&p["heistRatings"]), chart_ratings: ratings(&p["chartRatings"]),
        valdo_skip: words(&p["valdoSkip"]), valdo_keep: words(&p["valdoKeep"]),
    })).collect();
    let tab = |name: &str, new: Tab| if widget["poe2"][name]["ratings"].is_object() { Tab { ratings: ratings(&widget["poe2"][name]["ratings"]) } } else { new };
    let own = &widget["poe2"]["waystone"];
    let least = ["rarity", "pack", "waystones", "revives"].map(|k| own["mins"][k].as_f64().filter(|n| *n > 0. && own["highlight"] != "bad"));
    Some(MapMods {
        on: true,
        strip_on_price_check: widget["stripOnPriceCheck"] != false,
        active_profile: widget["activeProfile"].as_u64().and_then(|n| n.try_into().ok()).unwrap_or(0),
        profiles,
        weights: plain::<Weights>(&widget["weights"]).unwrap_or(new.weights),
        farms: farms(widget),
        valdo_seen: words(&widget["valdoSeen"]),
        poe2: Poe2 { waystone: tab("waystone", new.poe2.waystone), tablet: with_high(tab("tablet", new.poe2.tablet), &widget["poe2"]["tablet"]["ratings"]), expedition: tab("expedition", new.poe2.expedition), farms: farms(&widget["poe2"]), least,
            tablet_searches: widget["poe2"][SEARCHES].as_array().into_iter().flatten().filter_map(plain::<TabletSearch>).filter(|t| !t.id.is_empty()).collect() },
    }.mended())
}

/// The window as Map mods sets itself up (widget.ts, `initMapModsWidget`), for
/// the first rating made in the price check. Its page brings over what older versions had.
pub fn set_up(widget: &mut Value) {
    // A key picked or cleared in Settings before the first use stays.
    let hotkey = widget.get("hotkey").cloned().unwrap_or_else(|| json!("Alt + M"));
    let new = MapMods::default();
    let first = |p: &Profile| json!({ "id": p.id, "name": p.name, "mins": {}, "highlight": "good", "ratings": p.ratings });
    for (key, v) in [
        ("wmTitle", json!("Map mods")), ("wmFlags", json!(["invisible-on-blur"])), ("anchor", json!({ "pos": "tc", "x": 50, "y": 10 })), ("hotkey", hotkey), ("regexHotkey", Value::Null),
        ("regexText", json!("")), ("stripOnPriceCheck", json!(true)), ("activeProfile", json!(1)), ("profiles", json!([first(new.profile())])), ("weights", json!(new.weights)),
    ] { widget[key] = v }
}

fn object<'a>(v: &'a mut Value, key: &str) -> Option<&'a mut Map<String, Value>> {
    if !v[key].is_object() { v[key] = json!({}) }
    v[key].as_object_mut()
}
fn lay_ratings(was: &Ratings, now: &Ratings, at: &mut Value, key: &str) {
    if was == now { return }
    let Some(kept) = object(at, key) else { return };
    for (m, _) in was.iter().filter(|(m, _)| now.get(m).is_none()) { kept.shift_remove(m); }
    for (m, r) in now.iter().filter(|(m, r)| was.get(m) != Some(*r)) { kept.insert(m.into(), word(r)); }
}
/// What came and went, on whatever list is there now. An empty one goes, as today.
fn lay_words(was: &[String], now: &[String], at: &mut Value, key: &str) {
    if was == now { return }
    let mut kept = words(&at[key]);
    kept.retain(|t| now.contains(t) || !was.contains(t));
    for t in now { if !was.contains(t) && !kept.contains(t) { kept.push(t.clone()) } }
    if kept.is_empty() { if let Some(o) = at.as_object_mut() { o.shift_remove(key); } } else { at[key] = json!(kept) }
}

/// What was added, changed and taken out, on whatever list is there now.
fn lay_list<T: PartialEq>(was: &[T], now: &[T], at: &mut Value, key: &str, id: fn(&T) -> &String, write: fn(&T) -> Value) {
    if was == now { return }
    if !at[key].is_array() { at[key] = json!([]) }
    let Some(kept) = at[key].as_array_mut() else { return };
    kept.retain(|t| !was.iter().any(|b| t["id"] == *id(b)) || now.iter().any(|n| t["id"] == *id(n)));
    for (i, t) in now.iter().enumerate() {
        if was.contains(t) { continue }
        match kept.iter().position(|k| k["id"] == *id(t)) { Some(at) => kept[at] = write(t), None => kept.insert(i.min(kept.len()), write(t)) }
    }
}
fn lay_farms(was: &Farms, now: &Farms, at: &mut Value) {
    if was.goal != now.goal { at["goal"] = json!(now.goal) }
    lay_list(&was.farm_templates, &now.farm_templates, at, "farmTemplates", |t| &t.id, template);
    if was.farm_template != now.farm_template {
        match &now.farm_template { Some(id) => at["farmTemplate"] = json!(id), None => if let Some(o) = at.as_object_mut() { o.shift_remove("farmTemplate"); } }
    }
}

/// Lays what changed from `was` to `now` over the window.
pub fn lay(was: &MapMods, now: &MapMods, widget: &mut Value) {
    if was.strip_on_price_check != now.strip_on_price_check { widget["stripOnPriceCheck"] = now.strip_on_price_check.into() }
    if was.active_profile != now.active_profile { widget["activeProfile"] = now.active_profile.into() }
    lay_farms(&was.farms, &now.farms, widget);
    for p in &now.profiles {
        // One deleted in the window meanwhile stays gone.
        let (Some(b), Some(at)) = (was.profiles.iter().find(|b| b.id == p.id), widget["profiles"].as_array_mut().and_then(|l| l.iter_mut().find(|o| o["id"] == p.id))) else { continue };
        lay_ratings(&b.ratings, &p.ratings, at, "ratings");
        lay_ratings(&b.heist_ratings, &p.heist_ratings, at, "heistRatings");
        lay_ratings(&b.chart_ratings, &p.chart_ratings, at, "chartRatings");
        lay_words(&b.valdo_skip, &p.valdo_skip, at, "valdoSkip");
        lay_words(&b.valdo_keep, &p.valdo_keep, at, "valdoKeep");
    }
    lay_words(&was.valdo_seen, &now.valdo_seen, widget, "valdoSeen");
    if was.poe2 != now.poe2 {
        // As the page makes it (poe2/state.ts): it fills in no half of a part.
        let tab = |t: &Tab| json!({ "ratings": t.ratings, "highlight": "good", "autoTrim": true });
        if !widget["poe2"].is_object() { widget["poe2"] = json!({}) }
        let kept = &mut widget["poe2"];
        lay_farms(&was.poe2.farms, &now.poe2.farms, kept);
        lay_list(&was.poe2.tablet_searches, &now.poe2.tablet_searches, kept, SEARCHES, |t| &t.id, |t| json!(t));
        for (name, b, n) in [("waystone", &was.poe2.waystone, &now.poe2.waystone), ("tablet", &was.poe2.tablet, &now.poe2.tablet), ("expedition", &was.poe2.expedition, &now.poe2.expedition)] {
            if b == n { continue }
            if !kept[name]["ratings"].is_object() { kept[name] = if name == "expedition" { json!({ "ratings": n.ratings }) } else { tab(n) } } else { lay_ratings(&b.ratings, &n.ratings, &mut kept[name], "ratings") }
            if name == "tablet" {
                lay_high(n, &mut kept[name]);
                let rated: Vec<&str> = n.ratings.iter().filter(|(m, r)| b.ratings.get(m) != Some(*r)).map(|r| r.0).collect();
                for m in rated { lay_level(&mut kept[name], m, (n.ratings.get(m) == Some(Rating::Good)).then_some("good")) }
            }
        }
    }
}
/// As today writes one: `excludeNot` only when it's on.
fn template(t: &Template) -> Value {
    let mut v = json!(t);
    if let Some(o) = v.as_object_mut() { if !t.exclude_not { o.shift_remove("excludeNot"); } }
    v
}

/// What the price check kept in a file of its own, before the two were one:
/// `old`'s, but only where `now` has nothing. For the game it was kept for.
pub fn bring(now: &MapMods, old: &MapMods, poe2: bool) -> MapMods {
    let new = MapMods::default();
    let mut out = now.clone();
    if poe2 {
        for (to, from, new) in [(&mut out.poe2.waystone, &old.poe2.waystone, &new.poe2.waystone), (&mut out.poe2.tablet, &old.poe2.tablet, &new.poe2.tablet), (&mut out.poe2.expedition, &old.poe2.expedition, &new.poe2.expedition)] {
            if to == new || to.ratings.0.is_empty() { *to = from.clone() }
        }
        return out;
    }
    // Its own file could only ever have the first profile.
    let from = old.profile();
    let to = out.profile_mut();
    let start = new.profile();
    if to.ratings == start.ratings || to.ratings.0.is_empty() { to.ratings = from.ratings.clone() }
    for (to, from) in [(&mut to.heist_ratings, &from.heist_ratings), (&mut to.chart_ratings, &from.chart_ratings)] { if to.0.is_empty() { *to = from.clone() } }
    if to.valdo_skip.is_empty() && to.valdo_keep.is_empty() { (to.valdo_skip, to.valdo_keep) = (from.valdo_skip.clone(), from.valdo_keep.clone()) }
    if out.farms == new.farms { out.farms = old.farms.clone() }
    if out.valdo_seen.is_empty() { out.valdo_seen = old.valdo_seen.clone() }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// As the page saves it, with parts the strips know nothing of.
    fn window() -> Value {
        json!({ "wmId": 7, "wmType": KIND, "wmFlags": ["invisible-on-blur"], "hotkey": "Alt + M", "regexText": "a|b", "stripOnPriceCheck": true, "activeProfile": 2, "weights": { "quantity": 2, "rarity": null }, "goal": "atlas",
            "profiles": [{ "id": 1, "name": "Default", "mins": {}, "highlight": "good", "ratings": { "One": "warn" } },
                { "id": 2, "name": "Boss", "mins": { "quantity": 80 }, "highlight": "bad", "planner": { "goal": "x" }, "ratings": { "One": "deadly", "Two": "good", "Odd": "?" }, "heistRatings": null, "valdoSkip": ["Skip me"] }],
            "farmTemplates": [{ "id": "t1", "name": "Mine", "on": ["Quantity"], "minPct": { "Quantity": 90 }, "extraV": 2 }],
            "poe2": { "waystone": { "ratings": { "W": "warn" }, "highlight": "bad", "autoTrim": false, "mins": { "tier": 15 } }, "tab": "juice", "renamedV": 3 } })
    }

    #[test]
    fn a_high_value_mod_taken_off_stays_off() {
        for tablet in [Value::Null, json!({ "ratings": {}, "highlight": "good" })] {
            let mut w = window();
            if !tablet.is_null() { w["poe2"]["tablet"] = tablet }
            let was = read(&w).unwrap();
            let mut now = was.clone();
            now.poe2.tablet.ratings.rate(&[HIGH_VALUE[0]], Rating::Ok);
            lay(&was, &now, &mut w);
            let again = read(&w).unwrap();
            assert_eq!((again.poe2.tablet.ratings.get(HIGH_VALUE[0]), again.poe2.tablet.ratings.0.len()), (None, HIGH_VALUE.len() - 1));
        }
    }

    #[test]
    fn a_tablet_mod_rated_anew_is_plain_good() {
        let mut w = window();
        w["poe2"]["tablet"] = json!({ "ratings": { "T": "good", "U": "good" }, "levels": { "T": "must", "U": "must" } });
        let was = read(&w).unwrap();
        let mut bad = was.clone();
        bad.poe2.tablet.ratings.rate(&["T", HIGH_VALUE[0]], Rating::Deadly);
        lay(&was, &bad, &mut w);
        assert_eq!(w["poe2"]["tablet"]["levels"], json!({ "U": "must" }));
        let mut good = bad.clone();
        good.poe2.tablet.ratings.rate(&["T", HIGH_VALUE[0]], Rating::Good);
        lay(&bad, &good, &mut w);
        assert_eq!(w["poe2"]["tablet"]["levels"], json!({ "U": "must", HIGH_VALUE[0]: "good" }));
    }

    #[test]
    fn a_saved_tablet_search_goes_back_alone() {
        let mut w = window();
        let was = read(&w).unwrap();
        let mut now = was.clone();
        now.poe2.tablet_searches.push(TabletSearch { id: "a".into(), name: "My Breach".into(), kind: Some("Breach".into()), uses: Some(10.), ..TabletSearch::default() });
        lay(&was, &now, &mut w);
        assert_eq!((read(&w).unwrap().poe2.tablet_searches, &w["poe2"]["renamedV"]), (now.poe2.tablet_searches.clone(), &json!(3)));
        let mut gone = now.clone();
        gone.poe2.tablet_searches.clear();
        lay(&now, &gone, &mut w);
        assert!(read(&w).unwrap().poe2.tablet_searches.is_empty());
    }

    #[test]
    fn a_rating_goes_back_alone() {
        let mut w = window();
        let was = read(&w).unwrap();
        let mut now = was.clone();
        now.profile_mut().ratings.rate(&["One"], Rating::Good);
        now.profile_mut().ratings.rate(&["Two"], Rating::Ok);
        now.profile_mut().chart_ratings.rate(&["C"], Rating::Warn);
        now.profile_mut().valdo_skip.clear();
        now.poe2.waystone.ratings.rate(&["W"], Rating::Deadly);
        now.poe2.tablet.ratings.rate(&["T"], Rating::Good);
        // The Map mods window rated another one meanwhile, and the same one differently: the last click counts.
        w["profiles"][1]["ratings"]["Three"] = json!("warn");
        w["profiles"][1]["ratings"]["One"] = json!("warn");
        lay(&was, &now, &mut w);
        let mut want = window();
        want["profiles"][1]["ratings"] = json!({ "One": "good", "Odd": "?", "Three": "warn" });
        want["profiles"][1]["chartRatings"] = json!({ "C": "warn" });
        want["profiles"][1].as_object_mut().unwrap().shift_remove("valdoSkip");
        want["poe2"]["waystone"]["ratings"]["W"] = json!("deadly");
        let mut tablet: Map<String, Value> = HIGH_VALUE.iter().map(|m| ((*m).to_owned(), json!("good"))).collect();
        tablet.insert("T".into(), json!("good"));
        want["poe2"]["tablet"] = json!({ "ratings": tablet, "highlight": "good", "autoTrim": true });
        assert_eq!(w, want);
    }

    #[test]
    fn templates_and_profiles_follow() {
        let mut w = window();
        let was = read(&w).unwrap();
        let mut now = was.clone();
        now.active_profile = 1;
        now.farms.save_template(Template { id: "t2".into(), name: "New".into(), ..Default::default() });
        lay(&was, &now, &mut w);
        assert_eq!((&w["activeProfile"], &w["farmTemplate"], w["farmTemplates"].as_array().unwrap().len()), (&json!(1), &json!("t2"), 2));
        assert_eq!((&w["farmTemplates"][0], w["farmTemplates"][1].get("excludeNot")), (&window()["farmTemplates"][0], None));
        assert_eq!(read(&w).unwrap(), now);
        let was = now.clone();
        now.farms.delete_template("t2");
        lay(&was, &now, &mut w);
        assert_eq!((w.get("farmTemplate"), w["farmTemplates"].as_array().unwrap().len()), (None, 1));
        // A profile the window deleted doesn't come back.
        let was = read(&w).unwrap();
        now = was.clone();
        now.profile_mut().ratings.rate(&["X"], Rating::Warn);
        w["profiles"].as_array_mut().unwrap().remove(0);
        lay(&was, &now, &mut w);
        assert_eq!(w["profiles"].as_array().unwrap().len(), 1);
    }

    #[test]
    fn the_first_rating_sets_the_window_up() {
        let mut w = json!({ "wmId": 9, "wmType": KIND, "wmTitle": "", "wmWants": "hide", "wmZorder": null, "wmFlags": ["uninitialized"] });
        set_up(&mut w);
        assert_eq!(read(&w), Some(MapMods::default()));
        assert_eq!((&w["wmId"], &w["wmWants"], &w["hotkey"]), (&json!(9), &json!("hide"), &json!("Alt + M")));
        for own in [json!("F7"), Value::Null] {
            let mut w = json!({ "wmId": 9, "wmType": KIND, "wmFlags": ["uninitialized"], "hotkey": own });
            set_up(&mut w);
            assert_eq!(w["hotkey"], own);
        }
    }

    #[test]
    fn the_old_file_only_fills_gaps() {
        let mut old = MapMods::default();
        old.profile_mut().ratings.rate(&["Old"], Rating::Deadly);
        old.profile_mut().chart_ratings.rate(&["Chart"], Rating::Good);
        old.poe2.tablet.ratings.rate(&["T"], Rating::Good);
        // The window's own ratings stay, and its empty chart list is filled.
        let now = read(&window()).unwrap();
        let out = bring(&now, &old, false);
        assert_eq!((out.profile().ratings.get("Old"), out.profile().ratings.get("One"), out.profile().chart_ratings.get("Chart")), (None, Some(Rating::Deadly), Some(Rating::Good)));
        assert_eq!((out.poe2 == now.poe2, out.farms == now.farms), (true, true));
        assert_eq!(bring(&MapMods::default(), &old, false).profile().ratings.get("Old"), Some(Rating::Deadly));
        let out = bring(&now, &old, true);
        assert_eq!((out.poe2.tablet.ratings.get("T"), out.poe2.waystone.ratings.get("W"), out.profile() == now.profile()), (Some(Rating::Good), Some(Rating::Warn), true));
    }
}
