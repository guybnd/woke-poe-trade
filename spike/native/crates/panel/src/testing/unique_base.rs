//! A unique on more than one base: the dropdown with the others, in both looks and both games.
use super::*;
use super::tooltip::{click, draw, place, spot};
use gpui::{MouseButton, px, size};
use std::sync::Mutex;

/// A trade site that keeps what it was asked.
fn asked() -> (Trade, Arc<Mutex<Vec<serde_json::Value>>>) {
    let all: Arc<Mutex<Vec<serde_json::Value>>> = Arc::default();
    let kept = all.clone();
    (Arc::new(move |r: &Request| {
        if let Some(b) = r.body.as_ref().and_then(|b| serde_json::from_str(b).ok()) { kept.lock().unwrap().push(b) }
        json(200, serde_json::json!({ "id": "Q", "total": 0, "result": [] }))
    }), all)
}
fn body(o: &Open) -> serde_json::Value { o.panel.read_with(o.cx, |p, _| woke_price::trade::request::search_request(&p.data, &p.preset().filters, p.stats()).unwrap()) }
fn on(o: &Open, words: &str) -> bool { o.panel.read_with(o.cx, |p, _| !p.stats().iter().map(|s| s.head()).find(|f| f.text.contains(words)).unwrap_or_else(|| panic!("no row {words}")).disabled) }
fn tick(o: &mut Open, words: &'static str) {
    o.panel.update(o.cx, |p, cx| { let id = p.stats().iter().map(|s| s.head()).find(|f| f.text.contains(words)).unwrap().id; p.row_mut(id).unwrap().disabled = false; p.changed(cx) });
}
fn pick(o: &mut Open, at: usize) {
    for name in ["unique-base".to_string(), format!("unique-base-{at}")] { let c = place(o, &name).center(); click(o, c, MouseButton::Left) }
}

#[gpui::test]
fn the_normal_base_is_searched_from_a_runemastered_copy(cx: &mut TestAppContext) {
    let text = item(Game::Poe2, "UniqueBriskwrapCorrupted3Sockets").replace("Rhoahide Coat", "Runemastered Rhoahide Coat");
    for look in ["tooltip", "usual"] {
        let (trade, sent) = asked();
        let mut o = open(Game::Poe2, &text, trade, |p, _| p, cx);
        o.cx.simulate_resize(size(px(700.), px(1800.)));
        if look == "tooltip" { o.step("tooltip") }
        draw(&mut o);
        for w in ["Evasion Rating: ", "to Dexterity"] { tick(&mut o, w) }
        draw(&mut o);
        let own = body(&o);
        assert_eq!((&own["query"]["name"], &own["query"]["type"]), (&"Briskwrap".into(), &"Runemastered Rhoahide Coat".into()), "{look}");
        // The plain one is first.
        pick(&mut o, 0);
        assert_eq!(body(&o)["query"]["type"], "Rhoahide Coat", "{look}");
        assert!(!on(&o, "Evasion Rating: ") && on(&o, "to Dexterity"), "{look}: the base's own number is another one there, the mod is the same");
        o.step("search");
        o.until("a search", |_, _| !sent.lock().unwrap().is_empty());
        assert_eq!(sent.lock().unwrap()[0]["query"]["type"], "Rhoahide Coat", "{look}");
        draw(&mut o);
        pick(&mut o, 1);
        assert_eq!(body(&o), own, "{look}: back as it was copied");
        assert!(o.panel.read_with(o.cx, |p, _| p.swapped.is_none()));
        // Ctrl + Z takes a pick back, the item's own base and price with it.
        o.panel.update(o.cx, |p, _| p.before_changes());
        pick(&mut o, 0);
        let plain = |o: &Open| o.panel.read_with(o.cx, |p, _| p.item.unique_base.as_ref().unwrap().ref_name.clone());
        assert_eq!(plain(&o), "Rhoahide Coat");
        // As it is found again among the past searches.
        let again = o.panel.read_with(o.cx, |p, _| crate::past::item_again(&p.data, &crate::past::item_words(&p.item)).unwrap());
        assert_eq!((again.unique_base.unwrap().ref_name.as_str(), again.info.unique.as_ref().unwrap().base.as_str()), ("Rhoahide Coat", "Rhoahide Coat"));
        // As it drops, and back: the copy isn't forgotten.
        o.panel.update(o.cx, |p, cx| { p.as_it_drops(cx); p.unid_clicked(cx) });
        assert!(o.panel.read_with(o.cx, |p, _| p.swapped.is_some()));
        draw(&mut o);
        pick(&mut o, 1);
        assert_eq!(body(&o), own, "{look}: back after it was searched unidentified");
        o.panel.update(o.cx, |p, _| p.before_changes());
        pick(&mut o, 0);
        assert!(o.panel.update(o.cx, |p, cx| p.undo_change(cx)));
        assert_eq!((body(&o), plain(&o).as_str()), (own, "Runemastered Rhoahide Coat"), "{look}");
    }
}
#[gpui::test]
fn poe1_bases_have_mods_of_their_own(cx: &mut TestAppContext) {
    let mut o = open(Game::Poe1, &item(Game::Poe1, "unique-grand-spectrum-endurance"), empty(), |p, _| p, cx);
    o.cx.simulate_resize(size(px(700.), px(1800.)));
    tick(&mut o, "Endurance Charges");
    draw(&mut o);
    let own = body(&o);
    let cobalt = o.panel.read_with(o.cx, |p, _| p.unique_bases().unwrap().iter().position(|b| b.ref_name == "Cobalt Jewel").unwrap());
    pick(&mut o, cobalt);
    assert_eq!(body(&o)["query"]["type"], "Cobalt Jewel");
    assert!(!on(&o, "Endurance Charges"));
    let back = o.panel.read_with(o.cx, |p, _| p.unique_bases().unwrap().iter().position(|b| b.ref_name == "Crimson Jewel").unwrap());
    pick(&mut o, back);
    assert_eq!(body(&o), own);
}
#[gpui::test]
fn one_base_has_no_dropdown(cx: &mut TestAppContext) {
    for (game, name) in [(Game::Poe1, "unique-kaoms-heart-corrupted"), (Game::Poe2, "UniqueVariantRing"), (Game::Poe1, "rare-ring")] {
        for look in ["tooltip", "usual"] {
            let mut o = open(game, &item(game, name), empty(), |p, _| p, cx);
            if look == "tooltip" { o.step("tooltip") }
            draw(&mut o);
            assert!(spot(&mut o, "unique-base").is_none(), "{game:?} {name} {look}");
        }
    }
}
