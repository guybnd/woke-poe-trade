//! Two holders of one settings file: this app, and a page of today's app shown
//! in a browser window. Each works on its own copy and saves it whole. The page's
//! own rules are the same: ipc/merge-settings.ts.
use crate::game_fields::{on_top, with_on_top};
use serde_json::{Map, Value};
use std::borrow::Cow;
use std::collections::HashSet;

/// What `ours` and `theirs` each changed since `base`, together; ours wins
/// where both changed the same thing. Windows go by their id, so a save from
/// the page doesn't undo a pin made in the dock meanwhile.
pub fn merge(base: &Value, ours: &Value, theirs: &Value) -> Value {
    if ours == base || ours == theirs { return theirs.clone() }
    if theirs == base { return ours.clone() }
    match (base, ours, theirs) {
        (Value::Object(b), Value::Object(o), Value::Object(t)) => Value::Object(objects(b, o, t)),
        (Value::Array(b), Value::Array(o), Value::Array(t)) => by_id(b, o, t).or_else(|| in_place(b, o, t)).unwrap_or_else(|| ours.clone()),
        _ => ours.clone(),
    }
}

fn objects(b: &Map<String, Value>, o: &Map<String, Value>, t: &Map<String, Value>) -> Map<String, Value> {
    let mut out = Map::new();
    for key in t.keys().chain(o.keys().filter(|k| !t.contains_key(*k))) {
        if let Some(v) = one(b.get(key), o.get(key), t.get(key)) { out.insert(key.clone(), v); }
    }
    out
}

/// Saved by a page of the other game (setup can be for either): with this one's on top.
fn one(b: Option<&Value>, o: Option<&Value>, t: Option<&Value>) -> Option<Value> {
    let Some(ours) = o.filter(|o| is_tool(o)) else { return one_game(b, o, t) };
    let (b, t) = (b.map(|w| as_ours(w, ours)), t.map(|w| as_ours(w, ours)));
    one_game(b.as_deref(), o, t.as_deref())
}
fn as_ours<'a>(w: &'a Value, ours: &Value) -> Cow<'a, Value> {
    if w["wmType"] == ours["wmType"] { with_on_top(w, on_top(ours)) } else { Cow::Borrowed(w) }
}
/// None: gone, as one side took it out and the other left it alone.
fn one_game(b: Option<&Value>, o: Option<&Value>, t: Option<&Value>) -> Option<Value> {
    match (b, o, t) {
        // Filled in once and bare on one side: field by field that can end up
        // with neither its contents nor the mark that has them filled in.
        (Some(b), Some(o), Some(t)) if b["wmId"].is_i64() && !bare(b) && bare(o) != bare(t) && o["wmType"] == t["wmType"] => {
            let mut full = if bare(o) { t } else { o }.clone();
            full["wmWants"] = merge(&b["wmWants"], &o["wmWants"], &t["wmWants"]);
            Some(full)
        }
        (Some(b), Some(o), Some(t)) => Some(merge(b, o, t)),
        // The dock adds a tool bare, the page fills it in: only whether it's open is ours.
        (None, Some(o), Some(t)) if bare(o) && !bare(t) && t["wmId"].is_i64() => {
            let mut t = t.clone();
            t["wmWants"] = o["wmWants"].clone();
            Some(t)
        }
        (None, Some(o), Some(t)) if is_tool(o) && bare(t) && !bare(o) => Some(o.clone()),
        // Made on both sides.
        (None, Some(Value::Object(o)), Some(Value::Object(t))) if o.get("wmType") == t.get("wmType") => Some(Value::Object(objects(&Map::new(), o, t))),
        (None, Some(Value::Array(o)), Some(Value::Array(t))) if o.is_empty() || t.is_empty() || o.iter().chain(t).all(Value::is_string) => {
            Some(by_id(&[], o, t).unwrap_or_else(|| Value::Array(o.clone())))
        }
        (None, Some(o), Some(_)) => Some(o.clone()),
        (Some(b), Some(kept), None) | (Some(b), None, Some(kept)) => (kept != b).then(|| kept.clone()),
        (None, o, t) => o.or(t).cloned(),
        (Some(_), None, None) => None,
    }
}

/// A window as `Settings::place` adds it.
fn bare(v: &Value) -> bool { v["wmFlags"].as_array().is_some_and(|f| f.iter().any(|f| f == "uninitialized")) }

fn is_tool(v: &Value) -> bool { v["wmId"].is_i64() }
/// A list of names (the tools switched off, a build's order) goes by the names.
fn id(v: &Value) -> Option<&Value> {
    if v.is_string() { return Some(v) }
    v.get("wmId").filter(|i| i.is_i64()).or_else(|| v.get("id").filter(|i| i.is_i64() || i.is_string()))
}
fn find(l: &[Value], at: &Value) -> Option<usize> { l.iter().position(|v| id(v) == Some(at)) }

/// Entries of two pages that were given the same number, the highest plus one. With one name they
/// are the same entry, which a page sent twice. A run's number is when it started: every page with
/// the timer open writes down the same run.
fn another(a: &Value, b: &Value) -> bool {
    if a == b { return false }
    if is_tool(a) { return a["wmType"] != b["wmType"] }
    let named = a["name"].as_str().is_some_and(|n| !n.is_empty());
    a["id"].as_i64().is_some_and(|i| i < 1_000_000_000) && !(named && a["name"] == b["name"])
}
/// `o` with the numbers its new entries have next to `t`. Both came from `b`.
fn renumbered(b: &[Value], o: &[Value], t: &[Value]) -> Vec<Value> {
    let is_new = |v: &Value| id(v).is_some_and(|i| find(b, i).is_none());
    let new_of = |l: &[Value], kind: &Value| l.iter().filter(|v| is_tool(v) && v["wmType"] == *kind && is_new(v)).cloned().collect::<Vec<_>>();
    let mut top = o.iter().chain(t).filter_map(|v| id(v)?.as_i64()).max().unwrap_or(0).max(0);
    o.iter().map(|v| {
        if !is_new(v) { return v.clone() }
        let mut v = v.clone();
        // A tool's first window, placed on both sides: one window.
        if is_tool(&v) && !b.iter().any(|w| is_tool(w) && w["wmType"] == v["wmType"]) && let [there] = &new_of(t, &v["wmType"])[..] && new_of(o, &v["wmType"]).len() == 1 {
            v["wmId"] = there["wmId"].clone();
            return v
        }
        if id(&v).and_then(|i| find(t, i)).is_some_and(|i| another(&v, &t[i])) {
            top += 1;
            let key = if is_tool(&v) { "wmId" } else { "id" };
            v[key] = top.into();
        }
        v
    }).collect()
}

/// Windows, and what a window keeps a list of by id: Map mods' profiles, say,
/// rated in the price check while its page has them open too.
/// None unless every entry of all three has an id of its own.
fn by_id(b: &[Value], o: &[Value], t: &[Value]) -> Option<Value> {
    let own = |l: &[Value]| { let mut seen = HashSet::new(); l.iter().all(|v| id(v).is_some_and(|at| seen.insert(at))) };
    if ![b, o, t].into_iter().all(own) { return None }
    let o = &renumbered(b, o, t)[..];
    // Whoever put them in another order has it their way.
    let moved = !o.iter().map(id).eq(b.iter().map(id));
    let (first, then) = if moved { (o, t) } else { (t, o) };
    let mut out = vec![];
    for v in first.iter().chain(then.iter().filter(|v| id(v).is_some_and(|i| find(first, i).is_none()))) {
        let at = id(v)?;
        let get = |l: &[Value]| find(l, at).map(|i| l[i].clone());
        out.extend(one(get(b).as_ref(), get(o).as_ref(), get(t).as_ref()));
    }
    Some(Value::Array(out))
}

/// Entries with no name of their own (the chat commands): each by its place, while neither side added, took out or moved one.
/// The page's rules take one side's whole list here.
fn in_place(b: &[Value], o: &[Value], t: &[Value]) -> Option<Value> {
    if b.len() != o.len() || b.len() != t.len() || ![b, o, t].into_iter().flatten().all(Value::is_object) { return None }
    let moved = |l: &[Value]| l.iter().zip(b).any(|(v, was)| v != was && b.contains(v));
    if moved(o) || moved(t) { return None }
    Some(b.iter().zip(o).zip(t).map(|((b, o), t)| merge(b, o, t)).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn both_sides_keep_their_changes() {
        let base = json!({ "size": 16, "widgets": [{ "wmId": 1, "pinned": [1], "x": 0 }, { "wmId": 2, "wmWants": "hide" }, { "wmId": 3 }] });
        let ours = json!({ "size": 16, "widgets": [{ "wmId": 1, "pinned": [1, 2], "x": 0 }, { "wmId": 2, "wmWants": "show" }, { "wmId": 3 }, { "wmId": 4 }] });
        let theirs = json!({ "size": 18, "note": 1, "widgets": [{ "wmId": 1, "pinned": [1], "x": 5 }, { "wmId": 2, "wmWants": "hide", "list": ["a"] }] });
        assert_eq!(merge(&base, &ours, &theirs), json!({ "size": 18, "note": 1, "widgets": [
            { "wmId": 1, "pinned": [1, 2], "x": 5 }, { "wmId": 2, "wmWants": "show", "list": ["a"] }, { "wmId": 4 }] }));
    }
    #[test]
    fn lists_with_ids_go_by_them() {
        let base = json!({ "profiles": [{ "id": 1, "ratings": { "a": "warn" } }, { "id": 2, "ratings": {} }], "templates": [{ "id": "x", "n": 1 }] });
        let ours = json!({ "profiles": [{ "id": 1, "ratings": { "a": "good", "b": "warn" } }, { "id": 2, "ratings": {} }], "templates": [{ "id": "x", "n": 1 }, { "id": "y" }] });
        let theirs = json!({ "profiles": [{ "id": 1, "ratings": { "a": "warn", "c": "deadly" }, "mins": { "q": 80 } }, { "id": 3, "ratings": {} }], "templates": [] });
        assert_eq!(merge(&base, &ours, &theirs), json!({ "profiles": [{ "id": 1, "ratings": { "a": "good", "c": "deadly", "b": "warn" }, "mins": { "q": 80 } }, { "id": 3, "ratings": {} }], "templates": [{ "id": "y" }] }));
        // One without an id, or two with the same: ours whole.
        for odd in [json!([{ "id": 1 }, { "n": 2 }]), json!([{ "id": 1 }, { "id": 1 }])] { assert_eq!(merge(&json!([{ "id": 1 }]), &odd, &json!([{ "id": 1, "z": 1 }])), odd) }
    }
    /// A page that saves right after gets the settings from before the tool as `base`.
    #[test]
    fn a_tool_opened_for_the_first_time_keeps_what_the_page_filled_in() {
        let base = json!({ "widgets": [{ "wmId": 1 }] });
        let ours = json!({ "widgets": [{ "wmId": 1 }, { "wmId": 2, "wmType": "woke-atlas-strategies", "wmTitle": "", "wmWants": "show", "wmZorder": null, "wmFlags": ["uninitialized"] }] });
        let full = |wants: &str| json!({ "wmId": 2, "wmType": "woke-atlas-strategies", "wmTitle": "Atlas", "wmWants": wants, "wmZorder": 5, "wmFlags": ["hide-on-blur"], "anchor": { "x": 1 } });
        for page in ["hide", "show"] {
            assert_eq!(merge(&base, &ours, &json!({ "widgets": [{ "wmId": 1 }, full(page)] })), json!({ "widgets": [{ "wmId": 1 }, full("show")] }));
        }
    }
    /// Campaign and League mechanics, on the page and in the app: whoever is
    /// behind, the tool keeps its contents or stays marked to be filled in.
    #[test]
    fn a_tool_never_ends_up_without_contents_and_without_the_mark() {
        for kind in ["woke-campaign", "woke-mechanics"] {
            let bare = |w: &str| json!({ "wmId": 2, "wmType": kind, "wmTitle": "", "wmWants": w, "wmFlags": ["uninitialized"] });
            let full = |w: &str, flags: &[&str], own: i64| json!({ "wmId": 2, "wmType": kind, "wmTitle": "T", "wmWants": w, "wmFlags": flags, "hidden": [own] });
            let mut all = vec![None];
            for w in ["show", "hide"] {
                all.push(Some(bare(w)));
                for flags in [&["invisible-on-blur"][..], &["invisible-on-blur", "menu::skip"]] { all.extend([1, 2].map(|own| Some(full(w, flags, own)))) }
            }
            let list = |w: &Option<Value>| json!({ "widgets": w.iter().collect::<Vec<_>>() });
            for b in &all { for o in &all { for t in &all {
                let out = merge(&list(b), &list(o), &list(t));
                for w in out["widgets"].as_array().unwrap() { assert!(super::bare(w) || w["hidden"].is_array(), "{b:?} {o:?} {t:?} -> {w}") }
            } } }
        }
    }
    /// The same cases as renderer/test/woke/merge-settings.test.ts; what is new here comes first.
    #[test]
    fn what_both_made_stays() {
        let all = |b: Value, o: Value, t: Value, out: Value| assert_eq!(merge(&b, &o, &t), out);
        all(json!({ "off": ["a", "b"] }), json!({ "off": ["a", "b", "mine"] }), json!({ "off": ["b", "theirs"] }), json!({ "off": ["b", "mine", "theirs"] }));
        all(json!({}), json!({ "off": ["mine"] }), json!({ "off": ["theirs"] }), json!({ "off": ["mine", "theirs"] }));
        all(json!({}), json!({ "l": [] }), json!({ "l": [{ "id": 1 }] }), json!({ "l": [{ "id": 1 }] }));
        all(json!({ "l": ["a"] }), json!({ "l": ["b", "b"] }), json!({ "l": ["c"] }), json!({ "l": ["b", "b"] }));
        all(json!({ "l": [1, 2] }), json!({ "l": [1, 3] }), json!({ "l": [0, 2] }), json!({ "l": [1, 3] }));
        all(json!({}), json!({ "o": { "a": 1 } }), json!({ "o": { "b": 1 } }), json!({ "o": { "b": 1, "a": 1 } }));
        let l = |e: &[(i64, &str)]| json!(e.iter().map(|(id, name)| json!({ "id": id, "name": name })).collect::<Vec<_>>());
        all(l(&[(1, "a")]), l(&[(1, "a"), (2, "b")]), l(&[(1, "a"), (2, "c")]), l(&[(1, "a"), (3, "b"), (2, "c")]));
        all(json!([]), json!([{ "id": 1, "name": "a", "n": 2 }]), json!([{ "id": 1, "name": "a", "n": 1 }]), json!([{ "id": 1, "name": "a", "n": 2 }]));
        // A run that both timed.
        let run = |ms: i64| json!([{ "id": 1_766_600_000_000_i64, "ms": ms }]);
        all(json!([]), run(6_600_003), run(6_600_000), run(6_600_003));
        let tool = |id: i64, kind: &str| json!({ "wmId": id, "wmType": kind });
        all(json!([tool(1, "a")]), json!([tool(1, "a"), tool(2, "b")]), json!([tool(1, "a"), tool(2, "c")]), json!([tool(1, "a"), tool(3, "b"), tool(2, "c")]));
        all(json!([]), json!([tool(1, "y")]), json!([tool(1, "x"), tool(2, "y")]), json!([tool(2, "y"), tool(1, "x")]));
    }
    #[test]
    fn a_page_of_the_other_game_mixes_nothing() {
        for (here, there) in [("poe1", "poe2"), ("poe2", "poe1")] {
            let on = |game: &str, a: &str, b: &str| with_on_top(&json!({ "wmId": 1, "wmType": "woke-loot-filter", "strictAuto": a, "byGame": { "poe2": { "strictAuto": b } } }), game).into_owned();
            let w = |v: Value| json!({ "widgets": [v] });
            // `ours` has its own game on top and changed that; `theirs` the other.
            let (a, b) = if here == "poe1" { ("new", "2") } else { ("1", "new") };
            assert_eq!(merge(&w(on(there, "1", "2")), &w(on(here, a, b)), &w(on(there, "1", "2"))), w(on(here, a, b)));
            let (c, d) = if here == "poe1" { ("new", "far") } else { ("far", "new") };
            let far = if here == "poe1" { on(there, "1", "far") } else { on(there, "far", "2") };
            assert_eq!(merge(&w(on(there, "1", "2")), &w(on(here, a, b)), &w(far)), w(on(here, c, d)));
        }
    }
    #[test]
    fn a_name_put_in_or_taken_out_leaves_the_others() {
        let m = |b: Value, o: Value, t: Value| merge(&b, &o, &t);
        // X switched off, then Z on elsewhere, then the first taken back.
        assert_eq!(m(json!(["z", "x"]), json!(["z"]), json!(["x"])), json!([]));
        assert_eq!(m(json!(["a"]), json!(["a", "b"]), json!(["a", "c"])), json!(["a", "b", "c"]));
        assert_eq!(m(json!(["a", "b"]), json!(["b", "a"]), json!(["a", "b", "c"])), json!(["b", "a", "c"]));
        let c = |text: &str, key: Value| json!({ "text": text, "hotkey": key });
        assert_eq!(m(json!([c("/a", Value::Null), c("/b", Value::Null)]), json!([c("/a", "F5".into()), c("/b", Value::Null)]), json!([c("/a", Value::Null), c("/bb", Value::Null)])), json!([c("/a", "F5".into()), c("/bb", Value::Null)]));
        // One taken out here, another changed there: which is which nobody can say.
        assert_eq!(m(json!([c("/a", Value::Null), c("/b", Value::Null)]), json!([c("/b", Value::Null)]), json!([c("/x", Value::Null), c("/b", Value::Null)])), json!([c("/b", Value::Null)]));
    }
    #[test]
    fn one_side_alone_is_taken_whole() {
        let (a, b) = (json!({ "x": [1, 2] }), json!({ "x": [3] }));
        assert_eq!(merge(&a, &a, &b), b);
        assert_eq!(merge(&a, &b, &a), b);
        assert_eq!(merge(&a, &b, &json!({ "x": [9] })), b);
    }
}
