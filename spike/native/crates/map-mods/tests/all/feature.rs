//! Map mods with no window open, in both games: a made-up app, real lists, real maps.
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use woke_feature::*;
use woke_map_mods::entry::Entry;
use woke_map_mods::feature::{CARD, Card, Count, Do, KIND, List, MapMods, Shown};
use woke_map_mods::token::Min;
use woke_map_mods::poe2::trials::Danger;
use woke_price::maps::settings::Rating;
use woke_settings::Game;

#[derive(Default)]
struct Fake { settings: Mutex<Arc<Value>>, did: Mutex<Vec<String>>, saves: Mutex<usize> }
impl App for Fake {
    fn settings(&self) -> Arc<Value> { self.settings.lock().unwrap().clone() }
    fn change(&self, f: &mut dyn FnMut(&mut Value)) { let mut s = self.settings.lock().unwrap(); let mut v = (**s).clone(); f(&mut v); if v != **s { *self.saves.lock().unwrap() += 1; *s = Arc::new(v) } }
    fn ask(&self, _: Option<Game>, op: &str, _: &Value) -> Asked { panic!("{op}") }
    fn read_back(&self, _: &str, _: Option<i64>, _: u64, _: u64) -> Vec<(String, Option<i64>)> { vec![] }
    fn chat(&self, _: &str) -> u32 { 0 }
    fn search_stash(&self, t: &str) { self.did(format!("stash {t}")) }
    fn sound(&self, _: Sound) {}
    fn open(&self, kind: &str, to: Value) { self.did(format!("open {kind} {to}")) }
    fn link(&self, url: &str) { self.did(format!("link {url}")) }
    fn alert(&self, _: &str, _: &str) {}
    fn tell_page(&self, _: &str, _: Value) {}
    fn data_root(&self, _: Game) -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../renderer/public") }
    fn log(&self, line: &str) { println!("log: {line}") }
}
impl Fake {
    fn did(&self, what: String) { self.did.lock().unwrap().push(what) }
    fn entry(&self, kind: &str) -> Value { self.settings()["widgets"].as_array().unwrap().iter().find(|w| w["wmType"] == kind).cloned().unwrap_or(Value::Null) }
}
struct Play { app: Arc<Fake>, all: Features, h: Handle<MapMods> }
impl Play {
    fn new(game: Game, widgets: Value, league: &str) -> Play { Play::made(game, widgets, league, MapMods::new) }
    fn made(game: Game, widgets: Value, league: &str, make: fn() -> MapMods) -> Play {
        let app = Arc::new(Fake::default());
        *app.settings.lock().unwrap() = Arc::new(json!({ "widgets": widgets, "woke": { "off": [] } }));
        let all = Features::new(app.clone(), Played::new(game, league));
        let h = all.add(make);
        let p = Play { app, all, h };
        p.told();
        p
    }
    fn told(&self) { self.all.settings(&|k| k == KIND || k == CARD) }
    fn until(&self, what: &str, f: impl Fn(&Shown) -> bool) -> Arc<Shown> {
        let end = Instant::now() + Duration::from_secs(60);
        loop {
            if let Some(s) = self.h.state() && f(&s) { return s }
            assert!(Instant::now() < end, "{what}: {:?} {}", self.app.did.lock().unwrap(), self.app.entry(KIND));
            std::thread::sleep(Duration::from_millis(5));
        }
    }
    /// Asked for, and the settings have it.
    fn does(&self, what: Do, f: impl Fn(&Entry) -> bool) -> Arc<Shown> { let name = format!("{what:?}"); self.h.act(what); self.until(&name, |s| s.entry.as_deref().is_some_and(&f)) }
    fn copy(&self, text: &str, x: f64) { self.all.told(topics::ITEM, &json!({ "target": KIND, "text": text, "position": { "x": x, "y": 300 }, "screen": { "w": 1920, "h": 1080 } })) }
}
const MAP: &str = include_str!("../../../../../../testing/fixtures/items/map-rare-t16.txt");
const WAYSTONE: &str = "Item Class: Waystones\nRarity: Rare\nGrim Route\nWaystone (Tier 15)\n--------\nRevives Available: 2 (augmented)\nItem Rarity: +56% (augmented)\nWaystone Drop Chance: +95% (augmented)\n--------\nItem Level: 80\n--------\n{ Suffix Modifier \"y\" }\n-5(-6--4)% maximum Player Resistances\n--------\nCan be used in a Map Device.";

#[test]
fn a_press_before_it_was_ever_used() {
    for (game, text) in [(Game::Poe1, MAP), (Game::Poe2, WAYSTONE)] {
        let p = Play::new(game, json!([]), "Mirage");
        assert!(p.until("starts", |_| true).entry.is_none());
        assert_eq!(p.app.settings()["widgets"], json!([]), "nothing is made until it's used");
        p.copy(text, 1700.);
        let s = p.until("card", |s| s.card.is_some());
        assert!(s.entry.is_some());
        match s.card.as_deref() { Some(Card::Map(_)) if game == Game::Poe1 => {} Some(Card::Waystone(c)) if game == Game::Poe2 => assert_eq!(c.lines.len(), 1), c => panic!("{c:?}") }
        assert_eq!(p.app.did.lock().unwrap()[..], [format!("open {CARD} null")]);
        // The mouse was over the inventory: the card is left of it.
        let at = p.app.entry(CARD)["anchor"].clone();
        assert_eq!((at["pos"].as_str(), at["x"].as_f64().map(f64::round)), (Some("cr"), Some(65.)));
        // Dragged by the player: it stays there from then on.
        p.app.change(&mut |v| for w in v["widgets"].as_array_mut().unwrap() { if w["wmType"] == CARD { w["anchor"]["x"] = 20.into() } });
        p.told();
        p.copy(text, 100.);
        p.until("again", |_| p.app.did.lock().unwrap().len() == 2);
        assert_eq!(p.app.entry(CARD)["anchor"]["x"], 20);
        // Made bigger it may stand elsewhere: that alone is no move.
        p.app.change(&mut |v| for w in v["widgets"].as_array_mut().unwrap() { if w["wmType"] == CARD { w["moved"] = false.into() } });
        p.told();
        p.copy(text, 1700.);
        p.until("placed", |_| p.app.entry(CARD)["anchor"]["pos"] == "cr");
        p.app.change(&mut |v| for w in v["widgets"].as_array_mut().unwrap() { if w["wmType"] == CARD { w["anchor"]["y"] = 44.into(); w["wokeSizes"] = json!({ "main": { "h": 300 } }) } });
        p.told();
        p.copy(text, 100.);
        p.until("other side", |_| p.app.entry(CARD)["anchor"]["pos"] == "cl");
        // The place is written before the card is opened: without this wait the fourth opening came after the cut.
        p.until("each press opened it", |_| p.app.did.lock().unwrap().len() == 4);
        p.app.did.lock().unwrap().truncate(2);
        // Another tool's copy isn't ours.
        p.all.told(topics::ITEM, &json!({ "target": "price-check", "text": "x", "position": { "x": 1, "y": 1 } }));
        p.copy("Item Class: Rings\nRarity: Rare\nA\nGold Ring", 100.);
        p.until("no map", |s| matches!(s.card.as_deref(), Some(Card::Nothing(_))));
        assert_eq!(p.app.did.lock().unwrap().len(), 3);
    }
}
#[test]
fn rated_on_the_card_in_the_window_and_in_the_price_check() {
    for (game, text) in [(Game::Poe1, MAP), (Game::Poe2, WAYSTONE)] {
        let list = if game == Game::Poe2 { List::Waystones } else { List::Maps };
        let p = Play::new(game, json!([]), "Mirage");
        p.copy(text, 100.);
        p.h.act(Do::Card(true));
        p.h.act(Do::Window(true));
        let s = p.until("plan", |s| s.plan.is_some() && s.card.is_some() && s.search(list).is_some());
        let (key, was) = match s.card.as_deref().unwrap() { Card::Map(c) => (c.check.mods[0].matcher.clone(), c.check.mods[0].rating), Card::Waystone(c) => (c.lines[0].family.as_ref().unwrap().key().to_owned(), c.lines[0].rating), c => panic!("{c:?}") };
        let to = if was == Rating::Good { Rating::Deadly } else { Rating::Good };
        let rated = |s: &Shown| match s.card.as_deref() { Some(Card::Map(c)) => c.check.mods.iter().find(|m| m.matcher == key).map(|m| m.rating), Some(Card::Waystone(c)) => Some(c.lines[0].rating), _ => None };
        let before = s.search(list).unwrap().text.clone();
        p.h.act(Do::RateCard(key.clone(), to));
        let s = p.until("card rated", |s| rated(s) == Some(to));
        // The window's list, its search and the paste key's text have it at once.
        assert_ne!(s.search(list).unwrap().text, before);
        assert_eq!(s.entry.as_ref().unwrap().paste(game == Game::Poe2), s.search(list).unwrap().text);
        // The window takes it off, the card shows it.
        p.h.act(Do::Rate(list, vec![key.clone()], Rating::Ok));
        p.until("window rated", |s| rated(s) == Some(Rating::Ok));
        // And the price check, which writes the settings itself.
        let own = p.app.entry(KIND);
        let was = woke_price::maps::shared::read(&own).unwrap();
        let mut now = was.clone();
        if game == Game::Poe2 { woke_price::maps::poe2::Tab::Waystone.ratings_mut(&mut now.poe2).rate(&[&key], Rating::Deadly) } else { now.profile_mut().ratings.rate(&[&key], Rating::Deadly) }
        p.app.change(&mut |v| for w in v["widgets"].as_array_mut().unwrap() { if w["wmType"] == KIND { woke_price::maps::shared::lay(&was, &now, w) } });
        p.told();
        p.until("price check rated", |s| rated(s) == Some(Rating::Deadly));
        // Nothing is written when nothing changed.
        let saves = *p.app.saves.lock().unwrap();
        for _ in 0..3 { p.told() }
        std::thread::sleep(Duration::from_millis(100));
        assert_eq!(*p.app.saves.lock().unwrap(), saves);
    }
}
/// Settings from when a tool could be added twice: each window has its own ratings, the card is the first's.
#[test]
fn a_second_one_has_its_own_ratings() {
    for (game, text, list) in [(Game::Poe1, MAP, List::Maps), (Game::Poe2, WAYSTONE, List::Waystones)] {
        let entry = |id: i64| json!({ "wmId": id, "wmType": KIND, "wmFlags": [], "wmWants": "hide" });
        let mut p = Play::new(game, json!([entry(3), entry(9)]), "Mirage");
        let mine = p.h.of(9);
        assert_eq!(p.h.of(3).state().is_some(), p.h.state().is_some());
        p.h.act(Do::Window(true));
        mine.act(Do::Window(true));
        let s = p.until("the first's plan", |s| s.plan.is_some() && s.search(list).is_some());
        let before = s.search(list).unwrap().text.clone();
        p.copy(text, 100.);
        let s = p.until("the card", |s| s.card.is_some());
        let key = match s.card.as_deref().unwrap() { Card::Map(c) => c.check.mods[0].matcher.clone(), Card::Waystone(c) => c.lines[0].family.as_ref().unwrap().key().to_owned(), c => panic!("{c:?}") };
        assert_eq!(p.app.did.lock().unwrap().iter().filter(|d| d.contains(CARD)).count(), 1, "one card");
        let first = p.app.entry(KIND);
        mine.act(Do::Rate(list, vec![key], Rating::Deadly));
        let once = std::mem::replace(&mut p.h, mine);
        p.until("the second's search", |s| s.search(list).is_some_and(|x| x.text != before));
        assert_eq!(p.app.entry(KIND), first, "the first is as it was");
        assert_eq!(once.state().unwrap().search(list).unwrap().text, before);
    }
}
#[test]
fn an_older_entry_is_filled_in_once_and_keeps_what_it_has() {
    for game in [Game::Poe1, Game::Poe2] {
        let old = json!({ "wmId": 4, "wmType": KIND, "wmFlags": [], "wmWants": "hide", "mine": "stays", "activeProfile": 7, "profiles": [{ "id": 7, "name": "Main", "ratings": {} }], "poe2": { "waystone": { "ratings": { "Own": "deadly" } } } });
        let p = Play::new(game, json!([old]), "Mirage");
        let s = p.until("filled", |s| s.entry.is_some());
        let w = p.app.entry(KIND);
        assert_eq!(s.entry.as_ref().unwrap().raw, w);
        assert_eq!((&w["mine"], &w["wmId"], &w["profiles"][0]["name"]), (&json!("stays"), &json!(4), &json!("Main")));
        if game == Game::Poe2 { assert!(w["poe2"]["tablet"]["ratings"].is_object() && w["poe2"]["trials"].is_object()); assert_eq!(w["poe2"]["waystone"]["ratings"]["Own"], "deadly") }
        else { assert!(w["profiles"][0]["mins"].is_object()) }
        // Settings loaded from an older copy, while it runs.
        p.app.change(&mut |v| v["widgets"] = json!([old]));
        p.told();
        p.until("filled again", |_| p.app.entry(KIND) == w);
    }
}
#[test]
fn what_the_window_changes() {
    let p = Play::new(Game::Poe1, json!([]), "Mirage");
    p.copy(MAP, 100.);
    p.h.act(Do::Window(true));
    p.does(Do::Min(Min::ALL[0], Some(70.9)), |e| e.min(Min::ALL[0]) == 70.);
    let s = p.does(Do::Any(true), |e| e.options(List::Maps.mode()).any);
    assert!(s.search(List::Maps).unwrap().text.contains("ops:"), "{}", s.search(List::Maps).unwrap().text);
    p.does(Do::Min(Min::ALL[0], None), |e| e.min(Min::ALL[0]) == 0.);
    p.does(Do::Bad(List::Heist, true), |e| e.options(List::Heist.mode()).bad && !e.options(List::Maps.mode()).bad);
    p.does(Do::Trim(List::Maps, true), |e| e.options(List::Maps.mode()).trim);
    p.does(Do::Weight("pack", 1.5), |e| e.raw["weights"]["pack"] == 1.5);
    let plan = p.until("plan", |s| s.plan.is_some()).plan.clone().unwrap();
    let row = plan.rows[0].key.clone();
    let had = plan.ticked.contains(&row);
    p.h.act(Do::PlanTick(row.clone()));
    p.until("ticked", |s| s.plan.as_ref().unwrap().ticked.contains(&row) != had);
    p.h.act(Do::PlanCount(Count::Need, 1.));
    p.until("need", |s| s.plan.as_ref().unwrap().counts.need == 1);
    p.h.act(Do::PlanTick(plan.rows[1].key.clone()));
    p.h.act(Do::Trade);
    p.until("trade", |_| p.app.did.lock().unwrap().iter().any(|d| d.starts_with("link https://www.pathofexile.com/trade/search/Mirage?q=") && d.contains("securable")));
    // The Regex library, made by the first save.
    let text = p.h.state().unwrap().search(List::Maps).unwrap().text.clone();
    for (n, words) in [(1, "Saved to the Regex Library"), (2, "Already in the Regex Library")] {
        p.h.act(Do::Save { name: "Maps: Main".into(), text: text.clone(), folder: "Maps" });
        let s = p.until("note", |s| s.note.as_ref().is_some_and(|x| x.n == n));
        assert_eq!(s.note.as_ref().unwrap().text, words);
        assert!(woke_map_mods::library::name_of(&s.settings, false, &text).is_some());
    }
}
#[test]
fn another_game_is_another_book() {
    let p = Play::new(Game::Poe1, json!([]), "");
    p.copy(MAP, 100.);
    p.h.act(Do::Window(true));
    p.until("poe1", |s| s.book.as_ref().is_some_and(|b| !b.poe2()) && s.plan.is_some());
    p.h.act(Do::PlanTick(p.h.state().unwrap().plan.as_ref().unwrap().rows[0].key.clone()));
    p.h.act(Do::Trade);
    p.all.played(Played::new(Game::Poe2, "Standard"));
    p.until("poe2", |s| s.poe2 && s.card.is_none() && s.book.as_ref().is_some_and(|b| b.poe2()) && s.search(List::Tablets).is_some() && s.search(List::Maps).is_none());
}

#[test]
fn a_profile_with_no_number_of_its_own_still_counts() {
    let entry = json!({ "wmId": 1, "wmType": KIND, "wmFlags": ["invisible-on-blur"], "anchor": { "pos": "tc", "x": 50, "y": 10 }, "activeProfile": "b", "aptImportedFinal": true,
        "profiles": [{ "id": 4, "name": "A", "ratings": {} }, { "id": "b", "name": "B", "ratings": { "Monsters are Hexproof": "deadly" } }, { "name": "C", "ratings": {} }] });
    let p = Play::new(Game::Poe1, json!([entry]), "Mirage");
    let s = p.until("read", |s| s.entry.is_some());
    let set = &s.entry.as_ref().unwrap().set;
    assert_eq!((set.profile().name.as_str(), set.profiles.iter().map(|p| p.id).collect::<Vec<_>>()), ("B", vec![4, 5, 6]));
    let s = p.does(Do::Rate(List::Maps, vec!["Monsters are Hexproof".into()], Rating::Good), |e| e.set.profile().ratings(woke_price::maps::settings::Mode::Maps).get("Monsters are Hexproof") == Some(Rating::Good));
    assert_eq!(s.entry.as_ref().unwrap().set.profile().name, "B");
    // Dragged or opened, the window's own place changes nothing of what was worked out.
    let book = p.app.entry(KIND);
    assert_eq!(book["profiles"][1]["name"], "B");
}

/// The game takes the key while there is something to paste, and no longer.
#[test]
fn the_paste_key_is_there_while_a_mod_is_rated() {
    for (game, list) in [(Game::Poe1, List::Maps), (Game::Poe2, List::Waystones)] {
        // As a new player has it, with a key picked. A text nobody rated for is made anew, as today's page does once it's open.
        let mut all = woke_settings::Book::of(game).default.clone();
        let (key, own) = if game == Game::Poe2 { ("Monsters deal #% of Damage as Extra Cold", json!({ "kind": "waystone", "regexText": { "waystone": "\"an own text\"", "tablet": "" } })) } else { ("Players are Cursed with Temporal Chains", Value::Null) };
        let w = json!({ "wmId": 77, "wmType": KIND, "wmTitle": "Map mods", "wmFlags": ["invisible-on-blur"], "wmWants": "hide", "hotkey": "Alt + M", "regexHotkey": "Ctrl + Alt + J", "regexText": "", "poe2": own });
        all["widgets"].as_array_mut().unwrap().retain(|w| w["wmType"] != KIND);
        all["widgets"].as_array_mut().unwrap().push(w);
        // The app waits 8 s before its first look.
        let p = Play::made(game, all["widgets"].clone(), "Mirage", || MapMods::new().first(Duration::from_millis(20)));
        let pastes = |p: &Play| { let mut now = all.clone(); now["widgets"] = p.app.settings()["widgets"].clone(); woke_settings::Settings::new(game, now).shortcuts().into_iter().find(|s| s.shortcut == "Ctrl + Alt + J").map(|s| format!("{:?}", s.action)) };
        let until = |what: &str, ok: &dyn Fn(Option<&str>) -> bool| {
            let end = Instant::now() + Duration::from_secs(60);
            while !ok(pastes(&p).as_deref()) { assert!(Instant::now() < end, "{game:?} {what}: {:?}", pastes(&p)); std::thread::sleep(Duration::from_millis(5)) }
        };
        // PoE 1's new player wants the maps with two bosses; in PoE 2 nothing is rated good yet, so there is no search.
        until("new", &|k| if game == Game::Poe2 { k.is_none() } else { k.is_some_and(|k| k.contains("two")) });
        p.h.act(Do::Rate(list, vec![key.into()], Rating::Good));
        // PoE 2's is the one that tools/test/parts/play-keys.mjs waits for.
        until("rated", &|k| k.is_some_and(|k| k.contains(if game == Game::Poe2 { "\"ra co" } else { "ins$|two" })));
        p.h.act(Do::Rate(list, vec![key.into(), "Area contains two Unique Bosses".into()], Rating::Ok));
        until("nothing rated good", &|k| k.is_none());
    }
}
#[test]
fn what_the_poe2_window_changes() {
    use woke_map_mods::search::Number;
    let p = Play::new(Game::Poe2, json!([]), "Dawn of the Hunt");
    p.copy(WAYSTONE, 100.);
    p.h.act(Do::Window(true));
    p.does(Do::Number(Number::Rarity, Some(40.)), |e| e.numbers() == [(Number::Rarity, 40.)]);
    p.does(Do::Tab("tablet"), |e| e.raw["poe2"]["kind"] == "tablet");
    // Another tab keeps the paste key's.
    p.does(Do::Tab("planner"), |e| e.raw["poe2"]["tab"] == "planner" && e.raw["poe2"]["kind"] == "tablet");
    p.does(Do::Remnant("A\nB".into(), Rating::Deadly), |e| e.set.poe2.expedition.ratings.get("A\nB") == Some(Rating::Deadly));
    let two = p.until("book", |s| s.book.is_some()).book.clone().unwrap();
    let trials = two.two().unwrap().trials.as_ref().unwrap();
    let key = trials.chaos[0].key();
    p.does(Do::Trial(key.clone(), Danger::Deadly), |e| e.raw["poe2"]["trials"]["ratings"][&key] != Value::Null);
    let plan = p.until("plan", |s| s.plan.is_some()).plan.clone().unwrap();
    p.h.act(Do::PlanTick(plan.rows[0].key.clone()));
    p.h.act(Do::PlanCount(Count::Tier, 15.));
    p.until("tier", |s| s.plan.as_ref().unwrap().tier == 15.);
    p.h.act(Do::Trade);
    p.until("trade", |_| p.app.did.lock().unwrap().iter().any(|d| d.starts_with("link https://www.pathofexile.com/trade2/search/poe2/Dawn%20of%20the%20Hunt?q=")));
}
/// How much you want a tablet mod: kept beside the ratings the price check reads.
#[test]
fn a_tablet_mod_you_must_have() {
    use woke_map_mods::tablets::{Level, Light};
    use woke_price::maps::settings::HIGH_VALUE;
    let p = Play::new(Game::Poe2, json!([]), "Dawn of the Hunt");
    p.copy(WAYSTONE, 100.);
    p.h.act(Do::Window(true));
    let (rarity, starter) = ("#% increased Rarity of Items found in Map", HIGH_VALUE[0]);
    let tablet = |e: &Entry| e.raw["poe2"]["tablet"].clone();
    p.does(Do::Level(rarity.into(), Level::Must), |e| e.tablet().level(rarity) == Level::Must && e.set.poe2.tablet.ratings.get(rarity) == Some(Rating::Good));
    // One of the starter set, taken off, stays off.
    p.does(Do::Level(starter.into(), Level::None), |e| e.tablet().level(starter) == Level::None && e.set.poe2.tablet.ratings.get(starter) != Some(Rating::Good));
    p.does(Do::Level(starter.into(), Level::Bad), |e| e.tablet().level(starter) == Level::Bad);
    // Rated as elsewhere it's plain Good, whatever it was here.
    p.does(Do::Rate(List::Tablets, vec![starter.into()], Rating::Good), |e| e.tablet().level(starter) == Level::Good);
    p.does(Do::Light(Light::Must), |e| tablet(e)["light"] == "must");
    let s = p.until("only the Must", |s| s.search(List::Tablets).is_some_and(|s| s.token(rarity).is_some() && s.token(starter).is_none()));
    let text = s.search(List::Tablets).unwrap().text.clone();
    assert_eq!(text.matches('"').count(), 2, "{text}");
}
/// A saved tablet search keeps the mods it was made of, for as long as it's in the library.
#[test]
fn a_saved_tablet_search_keeps_its_mods() {
    let p = Play::new(Game::Poe2, json!([]), "Dawn of the Hunt");
    p.copy(WAYSTONE, 100.);
    p.h.act(Do::Window(true));
    let made = |t: &str| json!({ "type": "Expedition", "picks": [t] });
    let kept = |e: &Entry| e.raw["poe2"]["tablet"]["made"].as_object().map(|o| o.keys().cloned().collect::<Vec<_>>()).unwrap_or_default();
    // One that was never saved leaves nothing.
    p.h.act(Do::Made("not there".into(), made("x")));
    for (name, text) in [("One", "\"a\""), ("Two", "\"b\"")] {
        p.h.act(Do::Save { name: name.into(), text: text.into(), folder: "Tablets" });
        p.does(Do::Made(text.into(), made(name)), |e| kept(e).iter().any(|k| k == text));
    }
    assert_eq!(kept(&p.until("both", |s| s.entry.is_some()).entry.clone().unwrap()), ["\"a\"", "\"b\""]);
}
