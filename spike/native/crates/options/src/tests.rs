use super::*;
use serde_json::json;
use std::sync::Arc;

fn docs(settings: Value) -> Docs { Docs { settings: Arc::new(settings), ..Docs::default() } }
fn put(d: &mut Docs, id: i64, p: &Place, v: Value) { let mut s = (*d.settings).clone(); change(p.doc, Some(id), &mut s, |r| p.write(r, v, &Around { poe2: false, facts: &Value::Null })); d.settings = Arc::new(s) }

#[test]
fn a_setting_is_read_and_written_in_its_own_tool() {
    let mut d = docs(json!({ "widgets": [{ "wmId": 1, "wmType": "a", "ping": false }, { "wmId": 2, "wmType": "a" }], "kept": 1 }));
    let ping = tool("ping").or(true);
    let of = |d: &Docs, id| See { docs: d, tool: Some(id), poe2: false }.get(&ping);
    assert_eq!((of(&d, 1), of(&d, 2), of(&d, 9)), (json!(false), json!(true), json!(true)));
    put(&mut d, 2, &ping, json!(false));
    put(&mut d, 9, &ping, json!(false));
    assert_eq!(*d.settings, json!({ "widgets": [{ "wmId": 1, "wmType": "a", "ping": false }, { "wmId": 2, "wmType": "a", "ping": false }], "kept": 1 }));
}
#[test]
fn taking_one_out_makes_nothing() {
    let mut d = docs(json!({ "widgets": [{ "wmId": 1 }] }));
    let busy = tool("replies.busy");
    put(&mut d, 1, &busy, Value::Null);
    assert_eq!(*d.settings, json!({ "widgets": [{ "wmId": 1 }] }));
    put(&mut d, 1, &busy, json!("later"));
    assert_eq!(d.settings["widgets"][0]["replies"], json!({ "busy": "later" }));
    put(&mut d, 1, &busy, Value::Null);
    assert_eq!(d.settings["widgets"][0]["replies"], json!({}));
}
#[test]
fn an_entry_of_a_list_is_found_by_its_number_where_it_stands_now() {
    let mut d = docs(json!({ "widgets": [{ "wmId": 1, "entries": [{ "id": 5, "name": "a" }, { "id": 7, "name": "b" }] }] }));
    let at = At::new(&tool("entries"), Which::Id(7)).field("name");
    let mut s = (*d.settings).clone();
    s["widgets"][0]["entries"].as_array_mut().unwrap().reverse();
    d.settings = Arc::new(s);
    put(&mut d, 1, &at, json!("c"));
    assert_eq!(d.settings["widgets"][0]["entries"], json!([{ "id": 7, "name": "c" }, { "id": 5, "name": "a" }]));
    // Gone: nothing is changed, and nothing is made.
    put(&mut d, 1, &At::new(&tool("entries"), Which::Id(9)).field("name"), json!("x"));
    assert_eq!(d.settings["widgets"][0]["entries"].as_array().unwrap().len(), 2);
}
#[test]
fn an_odd_place_can_have_names_in_it() {
    let twice = by(Doc::Tool, |v, _| v["w"].clone(), |v, n, _| v["w"] = n);
    let mut d = docs(json!({ "widgets": [{ "wmId": 1, "w": { "a": 1, "b": 2 } }] }));
    put(&mut d, 1, &twice.at("b"), json!(3));
    put(&mut d, 1, &twice.at("a"), Value::Null);
    assert_eq!(d.settings["widgets"][0]["w"], json!({ "b": 3 }));
}
#[test]
fn a_row_says_whether_it_was_changed() {
    let d = docs(json!({ "widgets": [{ "wmId": 1, "n": 5.0 }] }));
    let see = See { docs: &d, tool: Some(1), poe2: false };
    let n = Row::number("n", "N", tool("n"), 5., (0., 9.), "c");
    assert!(n.changed(&see).is_none());
    assert_eq!(n.says(&see.get(n.at().unwrap()), &see), "5 c");
    assert_eq!(Row::switch("s", "S", tool("s"), true).first(false).changed(&see), Some(&json!(false)));
}
