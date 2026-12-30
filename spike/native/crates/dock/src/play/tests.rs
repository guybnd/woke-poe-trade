//! The rules against today's answers (goldens/dock), and what `Core` does with
//! them step by step.
use super::facts::Facts;
use super::notes::Place;
use super::pins::Pins;
use super::*;
use std::cell::{Cell, RefCell};
use std::io::Read;
use std::rc::Rc;
use woke_settings::Book;

fn golden(game: Game) -> Value {
    let name = if game == Game::Poe1 { "poe1" } else { "poe2" };
    let file = std::fs::File::open(format!("{}/../../goldens/dock/dock-{name}.json.gz", env!("CARGO_MANIFEST_DIR"))).unwrap();
    let mut text = String::new();
    flate2::read::GzDecoder::new(file).read_to_string(&mut text).unwrap();
    serde_json::from_str(&text).unwrap()
}
const BOTH: [Game; 2] = [Game::Poe1, Game::Poe2];
fn list(v: &Value) -> &Vec<Value> { v.as_array().unwrap() }

#[test]
fn pins_read_as_today_and_back() {
    for c in list(&golden(Game::Poe1)["pins"]) {
        let pins = Pins::read(c[0].as_str());
        let got: Value = serde_json::from_str(&pins.text()).unwrap();
        // 98 and 98.0 are the same to today's app.
        fn plain(v: &Value) -> Value { match v { Value::Number(n) => json!(n.as_f64()), Value::Array(a) => a.iter().map(plain).collect(), Value::Object(o) => Value::Object(o.iter().map(|(k, v)| (k.clone(), plain(v))).collect()), v => v.clone() } }
        assert_eq!(plain(&got), plain(&c[1]), "{}", c[0]);
        assert_eq!(Pins::read(Some(&pins.text())), pins);
    }
}

#[test]
fn news_goes_with_the_releases_and_folds_by_tool() {
    use tools::whatsnew::{expired, groups};
    for g in BOTH {
        let f = Facts::of(g);
        let cases = golden(g);
        for e in list(&cases["expired"]) {
            let got: Vec<&str> = f.news.iter().filter(|n| !expired(&n.since, e[0].as_str().unwrap())).map(|n| n.id.as_str()).collect();
            assert_eq!(json!(got), e[1], "{g:?} {}", e[0]);
        }
        let got: Vec<Value> = groups(&f.news.iter().collect::<Vec<_>>()).iter().map(|g| json!([g.key, g.name, g.topic, g.lines.iter().map(|n| &n.id).collect::<Vec<_>>()])).collect();
        assert_eq!(Value::from(got), cases["groups"]);
    }
}
#[test]
fn news_until_seen() {
    for g in BOTH {
        let mut c = core(g);
        assert!(ids(&c).is_empty(), "a new player has nothing new");
        c.world.settings.borrow_mut().value["woke"]["setupDone"] = true.into();
        c.look_again();
        let all = c.world.facts.news.iter().filter(|n| !tools::whatsnew::expired(&n.since, &c.world.facts.version)).count();
        if all == 0 { continue }
        assert_eq!(c.look("whats-new").unwrap().badge, Some(all.to_string()), "{g:?}");
        c.act("whats-new", "all", "");
        assert!(ids(&c).is_empty());
        // Worth knowing: at home only.
        c.world.settings.borrow_mut().value["woke"]["hints"] = json!({ "wk": { "id": "wk-hotkeys", "day": "2025-01-01" } });
        c.look_again();
        assert_eq!(ids(&c), ["whats-new"]);
        enter(&mut c, "MapWorldsStrand", 83, "Strand");
        assert!(ids(&c).is_empty(), "{g:?}");
        c.act("whats-new", "seen", "wk-hotkeys");
        assert!(!ids(&c).contains(&"whats-new") && c.world.settings.borrow().value["woke"]["hints"]["done"] == json!(["wk-hotkeys"]));
    }
}

// ---- step by step ----

const T0: f64 = 1_766_000_000_000.;
fn core(game: Game) -> Core {
    let s = Settings::new(game, Book::of(game).default.clone());
    let mut c = Core::new(Rc::new(RefCell::new(s)), T0, 0.);
    c.state(true, false, false);
    c
}
fn enter(c: &mut Core, id: &str, level: u32, name: &str) {
    let seed = c.world.now as u64 % 9973;
    let line = if c.world.poe2() { [format!("2026/12/24 10:00:00 1 abc [DEBUG Client 1] Generating level {level} area \"{id}\" with seed {seed}"), format!("2026/12/24 10:00:01 2 abc [INFO Client 1] [SCENE] Set Source [{name}]")] }
        else { [format!("2026/12/24 10:00:00 1 abc [DEBUG Client 1] Generating level {level} area \"{id}\" with seed {seed}"), format!("2026/12/24 10:00:01 2 abc [INFO Client 1] : You have entered {name}.")] };
    c.log(&line, true);
}
fn at(c: &mut Core, ms: f64) { c.tick(T0 + ms) }
fn ids(c: &Core) -> Vec<Id> { c.groups().iter().map(|g| g.host.id).collect() }
fn trouble(c: &mut Core, key: &str, text: Option<&str>) { c.tell("toolkit", "problem", &json!({ "key": key, "text": text })) }

#[test]
fn the_days_line_waits_for_who_is_signed_in() {
    for g in BOTH {
        let mut c = core(g);
        c.world.settings.borrow_mut().value["woke"] = json!({ "setupDone": true, "version": 5, "off": [], "seenNews": Facts::of(g).news.iter().map(|n| &n.id).collect::<Vec<_>>(), "hints": { "since": "2020-01-01" } });
        let line = |c: &Core| c.world.settings.borrow().value["woke"]["hints"]["wk"]["id"].clone();
        c.state(true, true, false);
        assert!(line(&c).is_null(), "{g:?}: picked before it's known");
        c.tell("whats-new", "signed", &false.into());
        assert!(line(&c).is_string(), "{g:?}: no line");
        // One for the signed in only stays the day's line at the next start.
        let Some(own) = c.world.facts.worth.iter().find(|n| n.reader && (!n.by_name || !c.world.poe2())) else { continue };
        c.world.settings.borrow_mut().reader = true;
        c.world.settings.borrow_mut().value["woke"]["hints"]["wk"] = json!({ "id": own.id, "day": "2020-01-05" });
        c.game(g);
        c.state(true, false, false);
        c.state(true, true, false);
        c.tell("whats-new", "signed", &true.into());
        assert_eq!(line(&c), own.id.as_str(), "{g:?}");
    }
}
#[test]
fn icons_come_and_go_with_the_zone() {
    for g in BOTH {
        let mut c = core(g);
        assert!(ids(&c).is_empty() && !c.wanted(), "nothing to say, nothing on screen");
        let own = json!([{ "id": 1, "name": "Mine", "text": "\"a b\"", "category": "", "tags": [], "hotkey": null }, { "id": 2, "name": "", "text": "abc", "negate": true, "hotkey": "F9" }]);
        c.world.settings.borrow_mut().place("woke-regex-library");
        {
            let mut s = c.world.settings.borrow_mut();
            let w = s.widget_mut("woke-regex-library").unwrap();
            if g == Game::Poe2 { w["poe2"] = json!({ "entries": own }); w["entries"] = json!([]) } else { w["entries"] = own }
        }
        let (town, map) = if g == Game::Poe2 { ("G1_town", "MapVaalFoundry") } else { ("1_1_town", "MapWorldsStrand") };
        enter(&mut c, town, 1, "Somewhere");
        assert_eq!(ids(&c), ["regex-library"], "{g:?}");
        assert!(c.wanted());
        // The one with a key comes first, and a turned round term is typed so.
        let first = c.look("regex-library").unwrap().menu[0].clone();
        assert_eq!((first.label.as_str(), first.arg.as_str()), ("Search stash: \"!abc\"", "\"!abc\""));
        c.act("regex-library", "search", &first.arg);
        assert!(c.said().iter().any(|e| matches!(e, PlayEvent::Search(t) if t == "\"!abc\"")));
        enter(&mut c, map, 75, "A map");
        assert!(ids(&c).is_empty(), "{g:?}");
        // Its module turned off.
        enter(&mut c, town, 1, "Somewhere");
        c.turn_off("regex-library");
        assert!(ids(&c).is_empty());
        c.undo(None);
        assert_eq!(ids(&c), ["regex-library"]);
    }
}
#[test]
fn the_settings_window_covers_everything() {
    let mut c = core(Game::Poe1);
    trouble(&mut c, "client-log", Some("No log"));
    assert!(c.wanted());
    c.state(true, true, false);
    assert!(!c.wanted(), "the overlay has the keyboard: it shows the row itself");
    assert_eq!(ids(&c), ["toolkit"]);
    c.state(true, true, true);
    assert!(ids(&c).is_empty());
    c.state(false, false, false);
    assert!(!c.wanted(), "no game");
}
#[test]
fn a_card_opens_after_a_rest_and_shuts_after_leaving() {
    let mut c = core(Game::Poe1);
    trouble(&mut c, "hotkeys", Some("F5 is taken"));
    let on = |s: &[Spot]| s.iter().copied().collect::<HashSet<_>>();
    c.mouse(on(&[Spot::Icon("toolkit")]));
    assert_eq!(c.next(), Some(T0 + 120.));
    at(&mut c, 119.);
    assert!(!c.is_open("toolkit"));
    at(&mut c, 120.);
    assert!(c.is_open("toolkit"));
    assert!(c.only_icons().is_none(), "a card is more than its icon");
    // Over the gap to the card in time.
    c.mouse(on(&[]));
    at(&mut c, 300.);
    c.mouse(on(&[Spot::Card("toolkit")]));
    at(&mut c, 2000.);
    assert!(c.is_open("toolkit") && c.busy());
    c.mouse(on(&[]));
    at(&mut c, 2250.);
    assert!(!c.is_open("toolkit") && !c.busy());
    assert_eq!(c.next(), None, "nothing left to wait for");
    // Swept past.
    c.mouse(on(&[Spot::Icon("toolkit")]));
    c.mouse(on(&[]));
    at(&mut c, 9000.);
    assert!(!c.is_open("toolkit"));
}
#[test]
fn cards_on_a_click_only() {
    let mut c = core(Game::Poe1);
    trouble(&mut c, "hotkeys", Some("x"));
    c.world.settings.borrow_mut().value["woke"]["dock"] = json!({ "x": 50, "y": 92, "hoverOpens": false });
    c.mouse_on(Spot::Icon("toolkit"), true);
    at(&mut c, 500.);
    assert!(!c.is_open("toolkit"));
    assert!(!c.press("toolkit", false));
    assert!(c.is_open("toolkit"), "even one the game got too");
    c.press("toolkit", true);
    assert!(!c.is_open("toolkit"));
}
/// The row switched off in Settings, while you play and with the overlay open.
#[test]
fn a_row_switched_off_leaves_pins_and_cards_of_keys() {
    for game in [Game::Poe1, Game::Poe2] {
        let mut c = core(game);
        c.from_page(&json!({ "icons": [{ "id": "boss-runs", "title": "Boss runs", "show": true }, { "id": "campaign", "title": "Campaign", "show": true, "lines": [{ "key": "a", "text": "Next", "at": 0 }] }] }));
        c.pin("boss-runs", None);
        c.show_card("campaign");
        assert_eq!((c.groups().len(), c.lines().0.len()), (2, 1));
        c.world.change(|s| s.value["woke"]["dock"] = json!({ "x": 50, "y": 92, "shown": false }));
        c.look_again();
        assert!(c.groups().is_empty() && c.lines().0.is_empty() && !c.is_open("campaign"), "{game:?}");
        assert_eq!(c.pinned().len(), 1, "{game:?}: the pinned card stays");
        assert!(c.wanted());
        c.hold("campaign");
        assert!(c.groups().iter().map(|g| g.host.id).eq(["campaign"]) && c.is_open("campaign"), "{game:?}: its key still opens it");
        c.hold("campaign");
        assert!(c.groups().is_empty());
        c.world.change(|s| s.value["woke"]["dock"]["shown"] = json!(true));
        c.look_again();
        assert_eq!((c.groups().len(), c.lines().0.len()), (2, 1), "{game:?}: all back");
    }
}
fn five(c: &mut Core) {
    c.from_page(&json!({ "icons": [
        { "id": "trade", "title": "Trades", "show": true, "badge": "2", "lines": [{ "key": "a", "text": "Offer", "at": 0 }] },
        { "id": "boss-runs", "title": "Boss runs", "show": true, "badge": "3" }, { "id": "market", "title": "Market movers", "show": true }] }));
}
/// Of those three, whichever others this game brings by itself.
fn in_row(c: &Core) -> Vec<Id> { c.groups().iter().map(|g| g.host.id).filter(|id| ["trade", "boss-runs", "market"].contains(id)).collect() }
/// The player's own order, one this version's order doesn't know, and back to ours.
#[test]
fn icons_stand_in_the_players_order() {
    for game in BOTH {
        let mut c = core(game);
        five(&mut c);
        assert_eq!(in_row(&c), ["trade", "boss-runs", "market"]);
        c.set_row(|s| row::move_icon(s, "market", "trade", false));
        assert_eq!(in_row(&c), ["market", "trade", "boss-runs"], "{game:?}");
        c.set_row(|s| row::move_icon(s, "market", "boss-runs", true));
        assert_eq!(in_row(&c), ["trade", "boss-runs", "market"], "{game:?}");
        c.set_row(|s| row::set(s, "order", json!(["market", "boss-runs"])));
        assert_eq!(in_row(&c), ["market", "boss-runs", "trade"], "{game:?}: a new icon comes last");
        c.set_row(|s| row::set(s, "order", Value::Null));
        assert_eq!(in_row(&c), ["trade", "boss-runs", "market"], "{game:?}: moved back");
    }
}
#[test]
fn an_icon_shows_in_town_or_in_maps_only() {
    for game in BOTH {
        let mut c = core(game);
        five(&mut c);
        c.set_row(|s| { row::set(s, "noMaps", json!(["trade"])); row::set(s, "noTown", json!(["boss-runs"])) });
        assert_eq!(in_row(&c).len(), 3, "{game:?}: nobody knows where you are");
        let at = |kind, c: &mut Core| { c.world.zone.kind = Some(kind); c.look_again() };
        for home in [zone::Kind::Town, zone::Kind::Hideout] { at(home, &mut c); assert_eq!(in_row(&c), ["trade", "market"], "{game:?}") }
        assert_eq!(c.lines().0.len(), 1);
        for out in [zone::Kind::Map, zone::Kind::Campaign, zone::Kind::Boss] { at(out, &mut c); assert_eq!(in_row(&c), ["boss-runs", "market"], "{game:?}") }
        assert!(c.lines().0.is_empty(), "{game:?}: its messages go with it");
        c.hold("trade");
        assert!(in_row(&c).contains(&"trade") && c.is_open("trade"), "{game:?}: its key still opens it");
    }
}
#[test]
fn the_bell_keeps_messages_away_for_half_an_hour() {
    for game in BOTH {
        let mut c = core(game);
        five(&mut c);
        assert_eq!(c.lines().0.len(), 1);
        let now = c.world.now;
        c.hush(true);
        assert!(c.lines().0.is_empty() && in_row(&c).len() == 3 && c.look("trade").unwrap().badge.is_some(), "{game:?}: icons and counts stay");
        assert!(c.next().is_some_and(|t| t <= now + 30. * 60_000. + 50.));
        c.tick(now + 29. * 60_000.);
        assert!(c.lines().0.is_empty());
        c.tick(now + 30. * 60_000. + 50.);
        assert_eq!((c.lines().0.len(), c.silent()), (1, None), "{game:?}: what still counts comes back");
        c.hush(true);
        c.hush(false);
        assert_eq!(c.lines().0.len(), 1, "{game:?}: a second click ends it");
    }
}
#[test]
fn only_icons_without_news_fade_while_you_play() {
    for game in BOTH {
        let mut c = core(game);
        five(&mut c);
        c.state(true, false, false);
        let pale = |c: &Core| ["trade", "boss-runs", "market"].map(|id| c.is_pale(id));
        assert_eq!(pale(&c), [false, true, true], "{game:?}: a waiting offer is news, a count of kills isn't");
        c.mouse_on(Spot::Near, true);
        assert_eq!(pale(&c), [false; 3], "{game:?}: the mouse is near");
        c.mouse_on(Spot::Near, false);
        c.state(true, true, false);
        assert_eq!(pale(&c), [false; 3], "{game:?}: the overlay is open");
        c.state(true, false, false);
        c.set_row(|s| row::set(s, "fade", json!(false)));
        assert_eq!(pale(&c), [false; 3], "{game:?}: off in Settings");
    }
}
#[test]
fn the_list_of_every_icon_adds_and_removes() {
    for game in BOTH {
        let mut c = core(game);
        five(&mut c);
        let all = c.every();
        for id in ["trade", "boss-runs", "last-searches", "update", "whats-new"] { assert!(all.contains(&id), "{game:?}: {id}") }
        assert!(!all.contains(&"toolkit"), "{game:?}: it comes only when something is wrong");
        assert_eq!(all.contains(&"scarab-flip"), game == Game::Poe1, "only what this game has");
        c.put_in_row("boss-runs", false);
        assert_eq!(in_row(&c), ["trade", "market"]);
        c.put_in_row("boss-runs", true);
        assert_eq!(in_row(&c), ["trade", "boss-runs", "market"], "{game:?}");
    }
}
#[test]
fn a_press_opens_the_window_only_when_it_was_ours() {
    let mut c = core(Game::Poe1);
    let window = 12;
    c.from_page(&json!({ "icons": [{ "id": "boss-runs", "title": "Boss runs", "show": true, "wmId": window }] }));
    c.said();
    assert!(!c.press("boss-runs", false));
    assert!(!c.said().iter().any(|e| matches!(e, PlayEvent::Open(_))));
    assert!(c.press("boss-runs", true));
    assert!(c.said().iter().any(|e| matches!(e, PlayEvent::Open(look::Window::Own(id)) if *id == window)));
}
/// A tool nobody opened yet has no entry in the settings: its icon opens it all the same, by its kind.
#[test]
fn an_icon_opens_a_tool_that_was_never_opened() {
    for g in BOTH {
        let mut c = core(g);
        c.add(Box::new(|_| Some(Box::new(Never))));
        assert!(c.world.settings.borrow().widget("woke-trade").is_null());
        let new = |c: &mut Core| c.said().iter().any(|e| matches!(e, PlayEvent::Open(look::Window::New("woke-trade"))));
        c.said();
        // While you play, from its card or menu, and with the overlay open.
        assert!(c.press("trade", true) && new(&mut c), "{g:?}: the icon");
        c.open_window("trade");
        assert!(new(&mut c), "{g:?}: the card's line");
        c.click("trade");
        assert!(new(&mut c), "{g:?}: with the overlay open");
        let id = c.world.settings.borrow_mut().place("woke-trade");
        c.look_again();
        assert!(c.press("trade", true) && c.said().iter().any(|e| matches!(e, PlayEvent::Open(look::Window::Own(n)) if *n == id)), "{g:?}: by its number from then on");
    }
}
/// The card and the window of a tool are never both on screen, however either was opened.
#[test]
fn a_card_makes_way_for_its_window() {
    struct Worth(Rc<Cell<bool>>);
    impl Tool for Worth {
        fn id(&self) -> Id { "net-worth" }
        fn look(&self, w: &World) -> Look { Look { wm_id: Some(w.window("woke-net-worth")), up: self.0.get(), ..Look::of(w.facts, "net-worth", "Net worth", true) } }
        fn card(&self, _: &World, _: &view::Ink) -> gpui::AnyElement { gpui::IntoElement::into_any_element(gpui::Empty) }
    }
    for g in BOTH {
        let mut c = core(g);
        let up = Rc::new(Cell::new(false));
        let is = up.clone();
        let i = c.add(Box::new(move |_| Some(Box::new(Worth(is.clone())))));
        c.state(true, true, false);
        let hover = |c: &mut Core, ms: f64| { c.mouse(HashSet::new()); at(c, ms); c.mouse_on(Spot::Icon("net-worth"), true); at(c, ms + 900.); c.is_open("net-worth") };
        assert!(hover(&mut c, 1_000.), "{g:?}: without its window");
        up.set(true);
        c.changed(i);
        assert!(!c.is_open("net-worth") && c.card.is_none(), "{g:?}: its window came up");
        assert!(!hover(&mut c, 3_000.), "{g:?}: the mouse on the icon");
        c.hold("net-worth");
        assert!(!c.is_open("net-worth"), "{g:?}: a key");
        up.set(false);
        c.changed(i);
        assert!(!c.is_open("net-worth"), "{g:?}: nothing comes up by itself as the window goes");
        assert!(hover(&mut c, 5_000.), "{g:?}: once it's gone");
    }
}
struct Never;
impl Tool for Never {
    fn id(&self) -> Id { "trade" }
    fn look(&self, w: &World) -> Look { Look { wm_id: Some(w.window("woke-trade")), ..Look::of(w.facts, "trade", "Trades", true) } }
    fn card(&self, _: &World, _: &view::Ink) -> gpui::AnyElement { gpui::IntoElement::into_any_element(gpui::Empty) }
}
#[test]
fn dismissed_for_this_map_lasts_through_a_trip_home() {
    let mut c = core(Game::Poe1);
    enter(&mut c, "MapWorldsStrand", 83, "Strand");
    trouble(&mut c, "hotkeys", Some("x"));
    assert_eq!(c.here(), "This map");
    let map = c.world.zone.clone();
    c.dismiss("toolkit", For::Here);
    assert!(ids(&c).is_empty());
    assert_eq!(c.notes.shown().next().unwrap().text, "Toolkit dismissed for this map");
    assert_eq!(c.away(), [("toolkit", "this map".to_string())]);
    at(&mut c, 1000.);
    enter(&mut c, "HideoutLuxurious", 60, "Luxurious Hideout");
    // Only the library of the 7 regexes everyone starts with, which shows at home (WidgetRegexLibrary.vue:190).
    assert_eq!(ids(&c), ["regex-library"]);
    // Back through the portal: the same instance.
    let line = [format!("x] Generating level 83 area \"MapWorldsStrand\" with seed {}", map.seed), "2026 [INFO Client 1] : You have entered Strand.".to_string()];
    c.log(&line, true);
    assert!(ids(&c).is_empty());
    at(&mut c, 2000.);
    enter(&mut c, "MapWorldsStrand", 83, "Strand");
    assert_eq!(ids(&c), ["toolkit"]);
}
#[test]
fn dismissed_for_a_time_and_for_good() {
    let mut c = core(Game::Poe2);
    trouble(&mut c, "hotkeys", Some("x"));
    c.dismiss("toolkit", For::HalfHour);
    assert_eq!(c.away(), [("toolkit", "30 min left".to_string())]);
    c.undo(None);
    assert_eq!(ids(&c), ["toolkit"]);
    c.dismiss("toolkit", For::HalfHour);
    at(&mut c, 30. * 60_000. + 60.);
    assert_eq!(ids(&c), ["toolkit"]);
    // A new problem brings it back.
    c.dismiss("toolkit", For::Today);
    trouble(&mut c, "game-settings", Some("y"));
    assert_eq!(ids(&c), ["toolkit"]);
    c.dismiss("toolkit", For::Always);
    trouble(&mut c, "client-log", Some("z"));
    assert!(ids(&c).is_empty());
    c.bring_back("toolkit");
    assert_eq!(ids(&c), ["toolkit"]);
    assert!(c.world.settings.borrow().value["woke"]["dock"]["hidden"].as_array().unwrap().is_empty());
}
#[test]
fn today_ends_at_this_pcs_midnight() {
    // 23:30 UTC is 01:30 the next day two hours east.
    let t = 1_766_532_600_000.;
    assert_eq!(row::end_of_today(t, 0.), t + 30. * 60_000.);
    assert_eq!(row::end_of_today(t, 120.), t + 22.5 * 3_600_000.);
}
#[test]
fn the_row_stays_whole_on_screen() {
    let p = row::Place { x: 50., y: 92., centred: true, vertical: false };
    assert_eq!(row::spot(p, (200., 32.), 200., (1000., 1000.)), (400., 920.));
    // Wider now, while the mouse is on it: its left end stays.
    assert_eq!(row::spot(p, (240., 32.), 200., (1000., 1000.)).0, 400.);
    let far = row::Place { x: 97., y: 99., centred: false, vertical: true };
    assert_eq!(row::spot(far, (32., 200.), 0., (1000., 1000.)), (968., 800.));
}

#[test]
fn a_pin_takes_the_mouse_after_a_rest() {
    let mut c = core(Game::Poe1);
    trouble(&mut c, "hotkeys", Some("x"));
    c.state(true, false, false);
    c.pin("toolkit", Some(pins::Spot { x: 10., y: 20. }));
    assert_eq!(c.pinned(), [(0, "toolkit")]);
    let level = c.pin_solid("toolkit");
    assert!(level < 1. && !c.pin_controls("toolkit"));
    c.mouse_on(Spot::Pin("toolkit"), true);
    assert!(!c.takes("toolkit") && c.pin_controls("toolkit") && c.pin_solid("toolkit") == 1.);
    // Swept past: never ours.
    at(&mut c, 100.);
    c.mouse_on(Spot::Pin("toolkit"), false);
    at(&mut c, 400.);
    assert!(!c.takes("toolkit"));
    c.mouse_on(Spot::Pin("toolkit"), true);
    at(&mut c, 700.);
    assert!(c.takes("toolkit"));
    // While it's being set it shows the level picked, for a moment after too.
    c.fade("toolkit", 40);
    assert_eq!(c.pin_solid("toolkit"), 0.4);
    at(&mut c, 2300.);
    assert_eq!(c.pin_solid("toolkit"), 1.);
    c.fade("toolkit", 5);
    assert_eq!(c.pin_level("toolkit"), 20);
    c.mouse_on(Spot::Pin("toolkit"), false);
    assert!(!c.takes("toolkit"));
    // Gone with its icon, back with it.
    trouble(&mut c, "hotkeys", None);
    assert!(c.pinned().is_empty() && !c.wanted());
    trouble(&mut c, "hotkeys", Some("x"));
    assert_eq!(c.pinned().len(), 1);
    c.unpin("toolkit");
    assert!(c.pinned().is_empty());
}
#[test]
fn an_update_counts_up_and_then_restarts() {
    for g in BOTH {
        let mut c = core(g);
        let restarts = |c: &mut Core| c.said().iter().filter(|e| matches!(e, PlayEvent::Restart)).count();
        assert!(c.look("update").is_none(), "{g:?}");
        c.tell("update", "state", &json!({ "version": "2.0.3", "part": 0.43 }));
        let l = c.look("update").unwrap();
        assert_eq!((l.progress, l.readouts[0].text.as_str(), l.glow), (Some(0.43), "43%", false));
        c.press("update", true);
        assert_eq!(restarts(&mut c), 0, "nothing restarts before it's here");
        c.close();
        c.tell("update", "state", &json!({ "version": "2.0.3", "ready": true }));
        assert!(c.look("update").unwrap().glow && c.wanted());
        // The game got that press as well: you may be walking.
        c.press("update", false);
        assert_eq!(restarts(&mut c), 0);
        c.press("update", true);
        assert_eq!(restarts(&mut c), 1);
        c.game(if g == Game::Poe1 { Game::Poe2 } else { Game::Poe1 });
        assert!(c.look("update").is_some(), "the other game started: it still waits");
        c.tell("update", "state", &Value::Null);
        assert!(c.look("update").is_none());
    }
}
#[test]
fn a_box_is_asked_for_on_its_own_area() {
    let mut c = core(Game::Poe1);
    let card = |on: bool| json!({ "icons": [{ "id": "stacked-decks", "title": "Stacked decks", "show": true, "icon": "fas fa-clone", "card": { "h": 20, "parts": [{ "k": "field", "r": [0, 0, 60, 18], "u": 4, "n": 0, "v": "12", "s": 13, "c": "#ffffffff", "num": true, "on": on }] } }] });
    c.from_page(&card(false));
    c.show_card("stacked-decks");
    assert!(c.asked_box().is_none());
    c.from_page(&card(true));
    let (id, pin, _) = c.asked_box().unwrap();
    assert_eq!(c.area_of(id, pin), Spot::Card("stacked-decks"));
    c.pin("stacked-decks", None);
    let (id, pin, _) = c.asked_box().unwrap();
    assert_eq!(c.area_of(id, pin), Spot::Pin("stacked-decks"));
    c.unpin("stacked-decks");
    assert!(c.asked_box().is_none(), "a shut card's box is nobody's");
}
#[test]
fn a_pin_keeps_one_spot_at_home_and_one_elsewhere() {
    let mut c = core(Game::Poe2);
    trouble(&mut c, "hotkeys", Some("x"));
    enter(&mut c, "HideoutFelled", 60, "Felled Hideout");
    c.pin("toolkit", Some(pins::Spot { x: 10., y: 20. }));
    enter(&mut c, "MapHiddenGrotto", 79, "Hidden Grotto");
    assert_eq!(c.pins.spot(0, c.place()), pins::Spot { x: 10., y: 20. });
    c.said();
    c.put_pin("toolkit", pins::Spot { x: 50.04, y: 60.06 });
    assert!(c.said().iter().any(|e| matches!(e, PlayEvent::Pins(_))));
    assert_eq!(c.pins.spot(0, c.place()), pins::Spot { x: 50., y: 60.1 });
    enter(&mut c, "HideoutFelled", 60, "Felled Hideout");
    assert_eq!(c.pins.spot(0, c.place()), pins::Spot { x: 10., y: 20. });
}
#[test]
fn the_filter_shows_when_it_needs_you() {
    for g in BOTH {
        let mut c = core(g);
        c.world.settings.borrow_mut().place("woke-loot-filter");
        let state = |level: usize, notes: Value, reload: bool| json!({ "ready": true, "levels": true, "level": level, "auto": true, "paused": true, "wanted": 3, "notes": notes, "reload": if reload { json!({ "text": "Loot filter saved." }) } else { Value::Null } });
        let has = |c: &Core| ids(c).contains(&"loot-filter");
        c.state(true, false, false);
        c.tell("loot-filter", "state", &state(2, json!([]), false));
        assert!(!has(&c), "{g:?}: nothing to do, nothing on screen");
        c.tell("loot-filter", "state", &state(2, json!([]), true));
        assert_eq!(c.look("loot-filter").unwrap().readouts[0].text, "Reload");
        // Its level's name for a moment when it changes, not when first read.
        assert!(c.lines().0.is_empty());
        c.tell("loot-filter", "state", &state(3, json!([{ "id": "prices", "text": "2 items", "value": 2, "tab": "prices", "canTurnOff": true }, { "id": "load", "text": "x", "value": 1, "warn": true }]), false));
        assert_eq!(c.lines().0[0].1.text, "Strict");
        assert!(has(&c));
        assert_eq!(c.look("loot-filter").unwrap().badge.as_deref(), Some("2"));
        // The wheel: five notches, one level asked for.
        c.said();
        for _ in 0..2 { c.act("loot-filter", "scroll", "1") }
        c.act("loot-filter", "scroll", "-1");
        assert!(!c.said().iter().any(|e| matches!(e, PlayEvent::Filter(..))));
        at(&mut c, 360.);
        let asked: Vec<_> = c.said().into_iter().filter_map(|e| if let PlayEvent::Filter(a, b) = e { Some((a, b)) } else { None }).collect();
        assert_eq!(asked, [("level".to_string(), "4".to_string())]);
        // Open: there for its levels alone.
        c.tell("loot-filter", "state", &state(4, json!([]), false));
        assert!(!has(&c));
        c.state(true, true, false);
        assert!(has(&c));
    }
}

/// Read from what came over, with no page running.
#[test]
fn pins_from_before_are_read_without_a_page() {
    let raw = json!([{ "id": "dock:trade", "kind": "dock", "title": "Trades", "opacity": 60, "spots": { "field": { "x": 5, "y": 5 } }, "data": { "id": "trade" } }]).to_string();
    let kept = pins_before(&raw).unwrap();
    for g in [Game::Poe1, Game::Poe2] {
        let mut c = core(g);
        c.stored_pins(Some(&kept));
        assert_eq!((c.pins.0.len(), c.pins.0[0].opacity as i64, c.pins.has("trade")), (1, 60, true));
    }
    assert_eq!([pins_before("[]"), pins_before("{broken")], [None, None]);
}
/// The first start of this app takes over the pins of today's; after that they are its own.
#[test]
fn pins_from_before_come_once() {
    for g in [Game::Poe1, Game::Poe2] {
        let mut c = core(g);
        let said = |id: &str| json!({ "icons": [], "pinScale": 75, "pins": json!([{ "id": format!("dock:{id}"), "kind": "dock", "title": "x", "opacity": 60, "spots": { "field": { "x": 5, "y": 5 } }, "data": { "id": id } }]).to_string() });
        c.stored_pins(None);
        c.from_page(&said("trade"));
        assert_eq!((c.pin_scale, c.pins.0.len()), (75., 1));
        assert!(c.said().iter().any(|e| matches!(e, PlayEvent::Pins(_))), "kept from now on");
        let first = c.pins.text();
        c.from_page(&said("lab"));
        assert_eq!(c.pins.text(), first);
        // One who took all pins off keeps none.
        let mut c = core(g);
        c.stored_pins(Some("[]"));
        c.from_page(&said("trade"));
        assert!(c.pins.0.is_empty());
    }
}

/// Putting away the only icon while you play leaves its Undo to be seen.
#[test]
fn an_undo_is_seen_without_any_icon() {
    for g in [Game::Poe1, Game::Poe2] {
        let mut c = core(g);
        c.from_page(&json!({ "icons": [{ "id": "trade", "title": "Trades", "show": true }] }));
        c.state(true, false, false);
        for id in c.shown().iter().map(|s| s.id).collect::<Vec<_>>() { c.dismiss(id, For::Here) }
        assert!(c.groups().is_empty() && c.wanted());
        // Also with every panel hidden, as today.
        c.state(true, false, true);
        assert!(c.wanted());
        c.tick(c.world.now + 11_000.);
        assert!(!c.wanted());
    }
}

/// A tool's window had it up when it was shut: it keeps its age among the others.
#[test]
fn a_note_that_a_window_left_goes_on() {
    use std::time::{Duration, Instant};
    for g in [Game::Poe1, Game::Poe2] {
        let mut c = core(g);
        c.state(true, false, false);
        let before = Instant::now().checked_sub(Duration::from_secs(1)).unwrap();
        assert!(c.say_left("Removed 1".into(), 4_000., before, Some(Own::Said(1))) && c.wanted());
        c.said();
        assert!(c.undo(None) && c.said().iter().any(|e| matches!(e, PlayEvent::Undo(Own::Said(1)))) && !c.wanted(), "{g:?}");
        // "Window hidden" came up after it and stays; one said later takes its place.
        c.say_note("Window hidden".into(), 10_000., Place::Foot, Some(Own::Window(3, "x")));
        assert!(!c.say_left("Removed 2".into(), 4_000., before, Some(Own::Said(2))));
        assert!(c.say_left("Removed 3".into(), 4_000., Instant::now(), None));
        assert_eq!(c.notes.shown().map(|n| n.text.as_str()).collect::<Vec<_>>(), ["Removed 3"]);
        c.tick(c.world.now + 4_100.);
        assert!(!c.wanted());
    }
}

/// As ui/layer.ts: a newer note takes the older one's place, one elsewhere leaves it alone.
#[test]
fn several_notes_stand_where_each_belongs() {
    for g in [Game::Poe1, Game::Poe2] {
        let mut c = core(g);
        c.state(true, false, false);
        let texts = |c: &Core| c.notes.shown().map(|n| n.text.clone()).collect::<Vec<_>>();
        c.say_note("list cleared".into(), 5_000., Place::Icon("runeshape-scan"), Some(Own::Scan));
        c.say_note("copied".into(), 1_800., Place::Foot, None);
        c.say_note("Opening Market".into(), 5_000., Place::Beside, None);
        c.page_notes(&json!({ "list": [{ "n": 1, "text": "Kill deleted", "undo": true, "at": [0.3, 0.6], "ms": 5000, "age": 3000 }, { "n": 2, "text": "Saved", "at": [0.301, 0.601], "ms": 5000 }] }));
        assert_eq!(texts(&c), ["list cleared", "copied", "Opening Market", "Saved"], "{g:?}");
        c.say_note("Stricter".into(), 5_000., Place::Foot, Some(Own::Strictness));
        assert_eq!(texts(&c), ["list cleared", "Opening Market", "Saved", "Stricter"]);
        c.end_beside();
        // The newest Undo first, then the one before it.
        c.said();
        assert!(c.undo(None) && c.said().iter().any(|e| matches!(e, PlayEvent::Undo(Own::Strictness))));
        assert!(c.undo(None) && c.said().iter().any(|e| matches!(e, PlayEvent::Undo(Own::Scan))) && !c.undo(None));
        assert_eq!(texts(&c), ["Saved"]);
        // Each has its own time.
        c.say_note("short".into(), 1_000., Place::Foot, None);
        c.tick(c.world.now + 1_100.);
        assert_eq!(texts(&c), ["Saved"]);
    }
}

/// Today no tool's window stays up while you play: the run timer and the campaign are an icon, a line and a card, which a pin keeps.
#[test]
fn the_run_timer_and_the_campaign_stay_while_you_play() {
    for g in [Game::Poe1, Game::Poe2] {
        let mut c = core(g);
        c.state(true, false, false);
        let page = |clock: &str| json!({ "every": 1000, "icons": [
            { "id": "campaign", "title": "Campaign", "show": true, "pinnable": true, "progress": 0.5, "readouts": [{ "text": clock, "minCh": 5 }], "steady": { "text": "Enter the caves", "menu": [] }, "card": { "h": 40, "parts": [] } },
            { "id": "run-timer", "title": "Run timer", "show": true, "wmId": 9, "card": { "h": 60, "parts": [] } },
        ] });
        c.from_page(&page("1:00"));
        assert!(c.wanted());
        assert_eq!(c.page_clock, Some(1000.));
        assert!(c.look("campaign").unwrap().steady.is_some());
        c.said();
        for id in ["campaign", "run-timer"] {
            c.pin(id, None);
            // The page keeps the clock going only for a card it knows is up.
            let open = json!({ "id": id, "do": "open", "on": true, "arg": "pin" });
            assert!(c.said().iter().any(|e| matches!(e, PlayEvent::Page(p) if *p == open)));
        }
        c.from_page(&page("1:01"));
        assert_eq!(c.look("campaign").unwrap().readouts[0].text, "1:01");
        assert_eq!(c.pinned().iter().map(|p| p.1).collect::<Vec<_>>(), ["campaign", "run-timer"]);
        // The overlay opens and shuts: still there.
        c.state(true, true, false);
        c.state(true, false, false);
        assert_eq!(c.pinned().len(), 2);
    }
}

/// Nothing holds the overlay over a game with nothing to show. A log that isn't found is told, by its icon.
#[test]
fn a_fresh_start_shows_nothing_until_something_is_wrong() {
    for g in [Game::Poe1, Game::Poe2] {
        let mut c = core(g);
        c.from_page(&json!({ "icons": [], "problems": [], "kept": null, "pins": "[]" }));
        assert!(!c.wanted() && c.names() == "nothing");
        c.tell("toolkit", "problem", &json!({ "key": "client-log", "text": "Client.txt isn't found yet" }));
        assert!(c.wanted());
        // The page knows nothing of that one.
        c.from_page(&json!({ "icons": [], "problems": [] }));
        assert_eq!(c.names(), "toolkit");
        c.tell("toolkit", "problem", &json!({ "key": "client-log", "text": null }));
        assert!(!c.wanted());
        c.from_page(&json!({ "icons": [], "problems": [{ "key": "of-the-page", "text": "Pick your build again" }] }));
        assert!(c.wanted());
    }
}

/// A right-click's menu goes with the mouse, and with its card.
#[test]
fn a_menu_goes_when_the_mouse_left_it_and_its_card() {
    for g in BOTH {
        let mut c = core(g);
        let page = |menu: bool| json!({ "icons": [{ "id": "trade", "title": "Trades", "show": true, "card": { "h": 90, "parts": [] } }], "menu": if menu { json!({ "id": "trade", "card": { "w": 100, "h": 50, "parts": [] } }) } else { json!(null) } });
        let on = |s: &[Spot]| s.iter().copied().collect::<HashSet<_>>();
        c.from_page(&page(false));
        c.mouse(on(&[Spot::Icon("trade")]));
        at(&mut c, 120.);
        c.mouse(on(&[Spot::Card("trade")]));
        c.from_page(&page(true));
        // On the menu, off the card: both stay.
        c.mouse(on(&[Spot::Popup]));
        at(&mut c, 5000.);
        assert!(c.is_open("trade") && c.item_menu.is_some() && c.busy(), "{g:?}");
        c.said();
        // Back on the card it stays too; off both it goes, and the page hears.
        c.mouse(on(&[Spot::Card("trade")]));
        at(&mut c, 9000.);
        assert!(c.item_menu.is_some());
        c.mouse(on(&[]));
        at(&mut c, 9260.);
        assert!(!c.is_open("trade") && c.item_menu.is_none(), "{g:?}");
        assert_eq!(c.said().iter().filter(|e| matches!(e, PlayEvent::Page(v) if v["do"] == "menu-shut")).count(), 1);
        assert_eq!(c.next(), None, "{g:?}: nothing left to wait for");
    }
}
/// Started in the middle of an area: the log's end says where, as if read back.
#[gpui::test]
fn where_you_are_at_the_start(cx: &mut gpui::TestAppContext) {
    for g in BOTH {
        let s = Settings::new(g, Book::of(g).default.clone());
        let play = gpui::AppContext::new(cx, |cx| super::view::Play::new(Rc::new(RefCell::new(s)), 0., cx));
        let line = |id: &str| format!("2026/12/24 10:00:00 1 abc [DEBUG Client 1] Generating level 70 area \"{id}\" with seed 77");
        let name = |n: &str| if g == Game::Poe2 { format!("2026/12/24 10:00:01 2 abc [INFO Client 1] [SCENE] Set Source [{n}]") } else { format!("2026/12/24 10:00:01 2 abc [INFO Client 1] : You have entered {n}.") };
        let tail = [line("MapWorldsStrand"), name("Strand"), line("MapWorldsTower"), name("Tower"), "2026/12/24 10:00:09 3 abc [INFO Client 1] @From Someone: hi".into()];
        play.update(cx, |p, cx| p.read_back(&tail, cx));
        play.read_with(cx, |p, _| { let z = &p.core().world.zone; assert_eq!((z.area.as_str(), z.name.as_str(), z.live), ("MapWorldsTower", "Tower", false), "{g:?}") });
        // Lines of that read which only now come live, too: still the same visit.
        let here = super::zone::Here::of(&play.read_with(cx, |p, _| p.core().world.zone.clone()));
        play.update(cx, |p, cx| p.log(&tail[2..4], cx));
        play.read_with(cx, |p, _| { let z = &p.core().world.zone; assert_eq!((z.area.as_str(), z.name.as_str()), ("MapWorldsTower", "Tower"), "{g:?}"); assert!(!here.ended(z), "{g:?}") });
        // A log with no area in it says nothing.
        play.update(cx, |p, cx| p.read_back(&tail[4..], cx));
        play.read_with(cx, |p, _| assert_eq!(p.core().world.zone.area, "MapWorldsTower"));
    }
}

/// An icon as another crate has it: it holds its card by a key and keeps a line for each offer.
struct Offers { heard: Rc<RefCell<Vec<String>>>, new: Rc<RefCell<Vec<&'static str>>> }
impl Tool for Offers {
    fn id(&self) -> Id { "trade" }
    fn look(&self, w: &World) -> Look { Look { badge: Some(format!("{:?}", w.held.get("trade"))), pinnable: true, wheel: true, ..Look::of(w.facts, "trade", "Trades", true) } }
    fn card(&self, _: &World, _: &Ink) -> gpui::AnyElement { unreachable!() }
    fn act(&mut self, act: &str, arg: &str, _: &mut World) { self.heard.borrow_mut().push(format!("{act} {arg}")) }
    fn held(&mut self, by: Option<Held>, _: &mut World) { self.heard.borrow_mut().push(format!("held {by:?}")) }
    fn lines(&mut self, up: &[String], _: &mut World) { self.heard.borrow_mut().push(format!("lines {}", up.join(","))) }
    fn changed(&mut self, w: &mut World) {
        for n in self.new.take() {
            match n { "key" => w.hold("trade"), "sold" => w.unpeek("trade", Some("1")), n => w.peek_as("trade", n, &format!("offer {n}"), Some(if n == "2" { 1_000. } else { f64::INFINITY })) }
        }
    }
}
#[test]
fn an_icon_from_another_crate() {
    for g in BOTH {
        let mut c = core(g);
        let (heard, new): (Rc<RefCell<Vec<String>>>, Rc<RefCell<Vec<&'static str>>>) = Default::default();
        let (h, n) = (heard.clone(), new.clone());
        c.from_page(&json!({ "icons": [{ "id": "trade", "title": "The page's", "show": true, "lines": [{ "key": "x", "text": "old", "at": T0 }] }] }));
        let i = c.add(Box::new(move |_| Some(Box::new(Offers { heard: h.clone(), new: n.clone() }))));
        c.state(true, false, false);
        assert!(c.look("trade").unwrap().title == "Trades" && c.lines().0.is_empty());
        let hears = |c: &mut Core, n: &[&'static str]| { new.borrow_mut().extend(n); c.changed(i); c.see(); heard.take().join("; ") };
        // Its key: open while you play, and the tool's look knows how. The same key lets go.
        assert_eq!(hears(&mut c, &["key"]), "held Some(Key)");
        assert!(c.is_open("trade") && c.look("trade").unwrap().badge.as_deref() == Some("Some(Key)"));
        assert_eq!(hears(&mut c, &["key"]), "held None");
        assert!(!c.is_open("trade"));
        // Let go by the player, not by the tool.
        assert_eq!(hears(&mut c, &["key"]), "held Some(Key)");
        c.press("trade", true);
        assert!(hears(&mut c, &[]).contains("held None"), "{g:?}");
        // A line each: one closed by the player, one whose time is over, one it takes down.
        assert_eq!(hears(&mut c, &["1", "2", "3"]), "lines 1,2,3");
        // Clicked, it opens the card, and keeps it open when another is clicked.
        c.open_line("trade", "2");
        assert!(c.is_open("trade"));
        assert_eq!(hears(&mut c, &[]), "line 2; held Some(Key)");
        c.open_line("trade", "1");
        assert!(c.is_open("trade"));
        assert_eq!(hears(&mut c, &[]), "line 1");
        c.hold("trade");
        assert_eq!(hears(&mut c, &[]), "held None");
        c.close_line("trade", "3");
        assert_eq!(hears(&mut c, &[]), "lines 1,2");
        assert_eq!(hears(&mut c, &["3"]), "", "closed stays closed");
        at(&mut c, 2_000.);
        assert_eq!(hears(&mut c, &[]), "lines 1");
        assert_eq!(hears(&mut c, &["sold"]), "lines ");
        // The page's icon of that name is nothing any more, in the other game neither.
        c.from_page(&json!({ "icons": [{ "id": "trade", "title": "The page's", "show": true }] }));
        assert_eq!(c.look("trade").unwrap().title, "Trades");
        c.game(if g == Game::Poe1 { Game::Poe2 } else { Game::Poe1 });
        assert_eq!(c.look("trade").unwrap().title, "Trades");
        c.act("trade", "wheel", "1");
        assert!(heard.take().contains(&"wheel 1".to_string()));
    }
}

/// A card's hint put away stays away for every later start, and can be had back.
#[test]
fn a_hint_goes_for_good_and_comes_back() {
    let mut s = Settings::new(Game::Poe2, json!({ "widgets": [], "woke": { "dock": { "x": 10, "closedTips": ["other"] } } }));
    row::set_tip(&mut s, "steps", false);
    row::set_tip(&mut s, "steps", false);
    let mut again = Settings::new(Game::Poe2, serde_json::from_str(&s.value.to_string()).unwrap());
    assert_eq!((row::Row::of(&again).tip_closed("steps"), &again.value["woke"]["dock"]["closedTips"]), (true, &json!(["other", "steps"])));
    row::set_tip(&mut again, "steps", true);
    assert!(!row::Row::of(&again).tip_closed("steps") && row::Row::of(&again).tip_closed("other"));
}

/// A tool that puts up a summary, and hears of clicks on it.
struct Sums(Rc<RefCell<Vec<String>>>, Rc<Cell<bool>>);
impl Tool for Sums {
    fn id(&self) -> Id { "session-analytics" }
    // Its icon isn't there: a summary needs none.
    fn look(&self, w: &World) -> Look { Look::of(w.facts, "session-analytics", "Sessions", false) }
    fn card(&self, _: &World, _: &Ink) -> gpui::AnyElement { unreachable!() }
    fn changed(&mut self, w: &mut World) { if self.1.get() { w.pop("session-analytics", 8_000.) } else { w.unpop("session-analytics") } }
    fn act(&mut self, act: &str, _: &str, _: &mut World) { self.0.borrow_mut().push(act.into()) }
}
#[test]
fn a_summary_comes_and_goes_by_itself() {
    for g in BOTH {
        let mut c = core(g);
        let (heard, up): (Rc<RefCell<Vec<String>>>, Rc<Cell<bool>>) = Default::default();
        let (h, u) = (heard.clone(), up.clone());
        let i = c.add(Box::new(move |_| Some(Box::new(Sums(h.clone(), u.clone())))));
        let on = |c: &mut Core, on: bool| { c.mouse(if on { HashSet::from([Spot::Pop]) } else { HashSet::new() }); };
        let put = |c: &mut Core, on: bool| { up.set(on); c.changed(i) };
        assert!(c.summary().is_none() && !c.wanted());
        put(&mut c, true);
        assert!(c.summary().is_some() && c.wanted(), "{g:?}");
        assert_eq!((c.next(), Spot::of(Spot::Pop.number())), (Some(T0 + 8_000.), Some(Spot::Pop)));
        at(&mut c, 7_999.);
        assert!(c.summary().is_some());
        at(&mut c, 8_000.);
        assert!(c.summary().is_none() && !c.wanted(), "{g:?}: gone by itself");

        // Swept over, it leaves the mouse to the game. Rested on, it takes it, and stays until that left.
        put(&mut c, true);
        at(&mut c, 9_000.);
        on(&mut c, true);
        assert!(!c.pop.as_ref().unwrap().takes);
        at(&mut c, 9_099.);
        on(&mut c, false);
        at(&mut c, 9_500.);
        assert!(!c.pop.as_ref().unwrap().takes, "{g:?}: only passed by");
        on(&mut c, true);
        at(&mut c, 9_600.);
        assert!(c.pop.as_ref().unwrap().takes, "{g:?}: a quick click is its own");
        at(&mut c, 30_000.);
        assert!(c.summary().is_some(), "{g:?}: the mouse is on it");
        on(&mut c, false);
        assert!(!c.pop.as_ref().unwrap().takes);
        at(&mut c, 32_499.);
        assert!(c.summary().is_some());
        at(&mut c, 32_500.);
        assert!(c.summary().is_none());

        // It came up under the mouse: the next click is meant for what lies there, a later one for it.
        put(&mut c, true);
        at(&mut c, 32_600.);
        on(&mut c, true);
        assert_eq!(c.next(), Some(T0 + 33_400.));
        at(&mut c, 33_399.);
        assert!(!c.pop.as_ref().unwrap().takes);
        at(&mut c, 33_400.);
        assert!(c.pop.as_ref().unwrap().takes, "{g:?}: with the mouse never off it");
        // It still goes by itself.
        assert_eq!(c.next(), Some(T0 + 40_500.));
        // The next in its place, with the mouse still there.
        put(&mut c, true);
        at(&mut c, 34_199.);
        assert!(!c.pop.as_ref().unwrap().takes);
        at(&mut c, 34_200.);
        assert!(c.pop.as_ref().unwrap().takes);
        // Dragged from there, it isn't gone the moment it is let go.
        c.carry_pop(true);
        at(&mut c, 45_000.);
        c.carry_pop(false);
        at(&mut c, 45_001.);
        assert!(c.summary().is_some() && c.pop.as_ref().unwrap().takes, "{g:?}");
        put(&mut c, true);
        on(&mut c, false);
        on(&mut c, true);
        at(&mut c, 45_401.);
        on(&mut c, false);
        on(&mut c, true);
        at(&mut c, 45_501.);
        assert!(c.pop.as_ref().unwrap().takes, "{g:?}: gone and back");
        // Dragged, it keeps the mouse, wherever that is for a moment, and stays.
        c.carry_pop(true);
        on(&mut c, false);
        at(&mut c, 60_000.);
        assert!(c.pop.as_ref().unwrap().takes);
        c.carry_pop(false);
        assert!(!c.pop.as_ref().unwrap().takes && c.next() == Some(T0 + 62_500.), "{g:?}");
        assert!(heard.borrow().is_empty());
        c.shut_pop();
        assert!(c.summary().is_none() && heard.borrow().is_empty());

        // Taken down by its tool, and under a window that covers everything.
        put(&mut c, true);
        c.state(true, false, true);
        assert!(c.summary().is_none());
        c.state(true, false, false);
        assert!(c.summary().is_some());
        put(&mut c, false);
        assert!(c.summary().is_none());
        // The other game's is no use.
        put(&mut c, true);
        up.set(false);
        c.game(if g == Game::Poe1 { Game::Poe2 } else { Game::Poe1 });
        assert!(c.summary().is_none());
    }
}

/// A tool with a bar over the game.
struct Barred(Rc<Cell<bool>>);
impl Tool for Barred {
    fn id(&self) -> Id { "session-analytics" }
    fn look(&self, w: &World) -> Look { Look::of(w.facts, "session-analytics", "Sessions", false) }
    fn card(&self, _: &World, _: &Ink) -> gpui::AnyElement { unreachable!() }
    fn bar(&self, w: &World) -> Option<Bar> { self.0.get().then_some(Bar { at: None, again: Some(w.now + 1_000.) }) }
}
#[test]
fn a_bar_stands_there_as_long_as_its_tool_says() {
    for g in BOTH {
        let mut c = core(g);
        let up: Rc<Cell<bool>> = Default::default();
        let u = up.clone();
        let i = c.add(Box::new(move |_| Some(Box::new(Barred(u.clone())))));
        assert!(c.bars().is_empty() && !c.wanted());
        up.set(true);
        c.changed(i);
        assert!(c.bars().len() == 1 && c.wanted() && c.names().contains("session-analytics's bar"), "{g:?}");
        assert_eq!(c.next(), Some(T0 + 1_000.));
        at(&mut c, 1_000.);
        assert_eq!(c.next(), Some(T0 + 2_000.), "{g:?}: it goes on counting");
        // Where nobody sees it, it doesn't.
        c.state(false, false, false);
        assert!(c.next().is_none() && !c.wanted());
        c.state(true, false, true);
        assert!(c.bars().is_empty() && !c.wanted() && c.next().is_none());
        c.state(true, false, false);
        up.set(false);
        c.changed(i);
        assert!(c.bars().is_empty() && !c.wanted());
    }
}

#[test]
fn the_last_searches_come_with_the_first_and_go_until_the_next() {
    for g in BOTH {
        let mut c = core(g);
        let id = tools::past::ID;
        assert!(!ids(&c).contains(&id), "nothing was searched yet");
        let one = |ts: f64, price: Value| json!({ "slot": 0, "key": "k", "ts": ts, "league": "Standard", "name": "Massive Mitts", "refName": "Massive Mitts", "rarity": "Rare", "mods": "Life", "price": price });
        c.tell(id, "kept", &json!([one(T0, "4 div".into()), one(T0 - 1., Value::Null)]));
        // Nothing waits for you there: no chip.
        assert!(c.look(id).is_some_and(|l| l.price.is_none() && l.badge.is_none()));
        c.said();
        let past = |c: &mut Core| c.said().into_iter().filter_map(|e| if let PlayEvent::Past { ts, all } = e { Some((ts, all)) } else { None }).collect::<Vec<_>>();
        // A click on the icon is the last one, a line its own, the foot all of them.
        assert!(!c.press(id, true));
        assert_eq!(past(&mut c), [(T0, false)]);
        c.act(id, "open", &(T0 - 1.).to_string());
        assert_eq!(past(&mut c), [(T0 - 1., false)]);
        c.act(id, "all", "");
        assert_eq!(past(&mut c), [(T0, true)]);
        c.act(id, "dismiss", "");
        assert!(!ids(&c).contains(&id));
        c.tell(id, "kept", &json!([one(T0 + 1., "1 div / 12,000".into())]));
        assert!(ids(&c).contains(&id));
        // Put away for good it stays away.
        c.dismiss(id, For::Always);
        c.tell(id, "kept", &json!([one(T0 + 2., Value::Null)]));
        assert!(!ids(&c).contains(&id) && c.name(id) == tools::past::NAME);
    }
}
