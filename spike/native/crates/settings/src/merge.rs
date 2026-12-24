//! Two holders of one settings file: this app, and a page of today's app shown
//! in a browser window. Each works on its own copy and saves it whole.
use serde_json::{Map, Value};

/// What `ours` and `theirs` each changed since `base`, together; ours wins
/// where both changed the same thing. Windows go by their id, so a save from
/// the page doesn't undo a pin made in the dock meanwhile.
pub fn merge(base: &Value, ours: &Value, theirs: &Value) -> Value {
    if ours == base || ours == theirs { return theirs.clone() }
    if theirs == base { return ours.clone() }
    match (base, ours, theirs) {
        (Value::Object(b), Value::Object(o), Value::Object(t)) => Value::Object(objects(b, o, t)),
        (Value::Array(b), Value::Array(o), Value::Array(t)) => by_id(b, o, t).unwrap_or_else(|| ours.clone()),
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

/// None: gone, as one side took it out and the other left it alone.
fn one(b: Option<&Value>, o: Option<&Value>, t: Option<&Value>) -> Option<Value> {
    match (b, o, t) {
        (Some(b), Some(o), Some(t)) => Some(merge(b, o, t)),
        // The dock adds a tool bare, the page fills it in: only whether it's open is ours.
        (None, Some(o), Some(t)) if bare(o) && !bare(t) && t["wmId"].is_i64() => {
            let mut t = t.clone();
            t["wmWants"] = o["wmWants"].clone();
            Some(t)
        }
        (None, Some(o), Some(_)) => Some(o.clone()),
        (Some(b), Some(kept), None) | (Some(b), None, Some(kept)) => (kept != b).then(|| kept.clone()),
        (None, o, t) => o.or(t).cloned(),
        (Some(_), None, None) => None,
    }
}

/// A window as `Settings::place` adds it.
fn bare(v: &Value) -> bool { v["wmFlags"].as_array().is_some_and(|f| f.iter().any(|f| f == "uninitialized")) }

/// Windows, and what a window keeps a list of by id: Map mods' profiles, say,
/// rated in the price check while its page has them open too.
/// None unless every entry of all three has an id of its own.
fn by_id(b: &[Value], o: &[Value], t: &[Value]) -> Option<Value> {
    fn id(v: &Value) -> Option<&Value> { v.get("wmId").filter(|i| i.is_i64()).or_else(|| v.get("id").filter(|i| i.is_i64() || i.is_string())) }
    fn find(l: &[Value], at: &Value) -> Option<usize> { l.iter().position(|v| id(v) == Some(at)) }
    let own = |l: &[Value]| l.iter().enumerate().all(|(i, v)| id(v).is_some_and(|at| find(l, at) == Some(i)));
    if ![b, o, t].into_iter().all(own) { return None }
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
    #[test]
    fn one_side_alone_is_taken_whole() {
        let (a, b) = (json!({ "x": [1, 2] }), json!({ "x": [3] }));
        assert_eq!(merge(&a, &a, &b), b);
        assert_eq!(merge(&a, &b, &a), b);
        assert_eq!(merge(&a, &b, &json!({ "x": [9] })), b);
    }
}
