//! A search kept in the trade searches.
use super::*;
use serde_json::{Value, json};
use std::cell::RefCell;
use std::rc::Rc;

fn shelf(widget: Value) -> (Rc<RefCell<Value>>, super::super::Searches, Rc<RefCell<u32>>) {
    let (kept, saves) = (Rc::new(RefCell::new(widget)), Rc::new(RefCell::new(0)));
    let (k, s) = (kept.clone(), saves.clone());
    (kept, Rc::new(move |edit, _| if edit(&mut k.borrow_mut()) { *s.borrow_mut() += 1 }), saves)
}

fn a_search_is_saved(game: Game, name: &str, says: &str, cx: &mut TestAppContext) {
    let poe2 = game == Game::Poe2;
    let (kept, shelf, saves) = shelf(json!({ "wmType": "woke-trade-searches", "entries": [] }));
    let mut o = open(game, &item(game, name), empty(), move |p, cx| p.with_searches(shelf, cx), cx);
    assert!(o.cx.debug_bounds("nothing").is_none());
    o.step("save");
    o.step("save-new=My gear");
    assert_eq!(*saves.borrow(), 0, "opening writes nothing");
    o.step("save-now");
    let list = if poe2 { kept.borrow()["poe2"].clone() } else { kept.borrow().clone() };
    let e = &list["entries"][0];
    assert_eq!((e["name"].as_str().unwrap(), &e["category"], &list["lastFolder"], *saves.borrow()), (says, &json!("My gear"), &json!("My gear"), 1));
    assert!(e["url"].as_str().unwrap().starts_with(if poe2 { "https://www.pathofexile.com/trade2/search/poe2/Standard" } else { "https://www.pathofexile.com/trade/search/Standard" }), "{e}");
    if poe2 { assert_eq!(kept.borrow()["entries"], json!([])) }
    assert!(o.panel.read_with(o.cx, |p, cx| p.saving_is(cx).0));
    o.cx.executor().advance_clock(Duration::from_secs(2));
    o.cx.run_until_parked();
    assert!(!o.panel.read_with(o.cx, |p, cx| p.saving_is(cx).0));
    // The same search again is the saved one: a new name, not a second entry.
    o.step("save");
    o.step("save=Renamed");
    o.step("save-now");
    let list = if poe2 { kept.borrow()["poe2"].clone() } else { kept.borrow().clone() };
    assert_eq!((list["entries"].as_array().unwrap().len(), &list["entries"][0]["name"], &list["entries"][0]["category"]), (1, &json!("Renamed"), &json!("My gear")));
}

#[gpui::test]
fn a_search_is_saved_poe1(cx: &mut TestAppContext) { a_search_is_saved(Game::Poe1, "unique-carcass-jack-6l", "Carcass Jack 6L", cx) }

#[gpui::test]
fn a_search_is_saved_poe2(cx: &mut TestAppContext) { a_search_is_saved(Game::Poe2, "UniqueItem", "The Eternal Spark", cx) }

#[gpui::test]
fn esc_shuts_the_list_then_the_box(cx: &mut TestAppContext) {
    let (kept, shelf, _) = shelf(json!({ "entries": [{ "id": 3, "name": "Other", "url": "https://www.pathofexile.com/trade/search/Standard/x", "category": "" }] }));
    let mut o = open(Game::Poe1, &item(Game::Poe1, "rare-ring"), empty(), move |p, cx| p.with_searches(shelf, cx), cx);
    o.step("save");
    o.step("save-list");
    assert!(o.panel.update(o.cx, |p, cx| p.shut_save(cx)));
    assert!(o.panel.read_with(o.cx, |p, cx| p.saving_is(cx).1));
    o.step("save-replace=Other");
    o.step("save-now");
    assert_eq!((kept.borrow()["entries"].as_array().unwrap().len(), &kept.borrow()["entries"][0]["id"], &kept.borrow()["entries"][0]["name"]), (1, &json!(3), &json!("Other")));
    assert!(!kept.borrow()["entries"][0]["url"].as_str().unwrap().ends_with("/x"));
    o.step("save");
    assert!(o.panel.update(o.cx, |p, cx| p.shut_save(cx)));
    assert!(o.panel.read_with(o.cx, |p, cx| !p.saving_is(cx).1));
}
