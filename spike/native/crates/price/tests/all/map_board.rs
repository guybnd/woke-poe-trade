//! The search box of maps and waystones: what each click asks the trade site for.
use crate::world::root;
use serde_json::{Value, json};
use std::sync::LazyLock;
use woke_core::parser::item::ItemRarity;
use woke_core::parser::meta::ItemCategory;
use woke_core::{Game, GameData, Namespace, ParsedItem, parse};
use woke_price::maps::board::{self, Facts, With};
use woke_price::maps::catalog::{Catalog, Sort, Tab};
use woke_price::maps::check::{MapCheck, check};
use woke_price::maps::poe2::WaystoneMods;
use woke_price::maps::settings::{MapMods, Rating, Template};
use woke_price::maps::strip::{At, Strip};
use woke_price::maps::State;
use woke_price::tables::Tables;
use woke_price::trade::search_body;
use woke_price::*;

struct Books { data: GameData, tables: Tables, mods: Option<WaystoneMods>, list: Catalog }
fn books(game: Game) -> Books {
    let public = root().join("renderer/public");
    let data = GameData::load(&public, game).unwrap();
    let mods = data.is_poe2().then(|| WaystoneMods::read(&std::fs::read(public.join("data/poe2/waystone-mods.json")).unwrap()).unwrap());
    let list = match &mods { Some(m) => Catalog::poe2(&data, m), None => Catalog::poe1(&data) };
    Books { tables: Tables::load(&public.join("data"), game).unwrap(), data, mods, list }
}
static ONE: LazyLock<Books> = LazyLock::new(|| books(Game::Poe1));
static TWO: LazyLock<Books> = LazyLock::new(|| books(Game::Poe2));

struct Open { b: &'static Books, item: ParsedItem, preset: FilterPreset, active: String, check: MapCheck, strip: Strip, set: MapMods }
impl Open {
    fn of(b: &'static Books, item: ParsedItem, set: MapMods) -> Open {
        let opts = Options { map_search: true, ..Options::new("Standard") };
        let made = create_presets(&b.data, &b.tables, &item, &opts).unwrap();
        let active = made.active.to_owned();
        assert!(board::is_shown(&item, b.data.is_poe2(), &set));
        let preset = made.presets.into_iter().find(|p| p.id != "filters.preset_bulk").expect("a preset with rows");
        let check = if b.data.is_poe2() { board::no_check() } else { check(&b.data, &item, &set) };
        let mut o = Open { b, item, preset, active, check, strip: Strip::default(), set };
        o.with(|s, at, w, set| s.open_board(at, w, set, &|_| false));
        o
    }
    fn copied(b: &'static Books, file: &str, set: MapMods) -> Open {
        let text = std::fs::read_to_string(root().join("testing/fixtures").join(file)).unwrap().replace('\r', "");
        Open::of(b, parse(&b.data, &text).unwrap(), set)
    }
    /// As Ctrl search makes one.
    fn named(b: &'static Books, name: &str, set: MapMods) -> Open {
        let info = b.data.items_by_ref(Namespace::Item, name).unwrap().remove(0);
        let map_tier = (name == "Map").then_some(16.);
        Open::of(b, ParsedItem { category: Some(ItemCategory::Map), rarity: Some(ItemRarity::Normal), item_level: Some(86.), map_tier, ..ParsedItem::from_info(info) }, set)
    }
    fn with<R>(&mut self, f: impl FnOnce(&mut Strip, &mut At, &With, &mut MapMods) -> R) -> R {
        let with = With { list: &self.b.list, families: self.b.mods.as_ref() };
        f(&mut self.strip, &mut At { data: &self.b.data, item: &self.item, check: &self.check, preset: &mut self.preset }, &with, &mut self.set)
    }
    fn facts(&mut self) -> Facts { self.with(|s, at, w, set| s.board(at, w, set)) }
    fn farm(&mut self, id: &str) { self.with(|s, at, w, set| s.pick_farm(at, w, set, id, &|_| false)) }
    fn put(&mut self, text: &str, to: State) {
        let m = self.b.list.mods.iter().find(|m| m.text.contains(text)).unwrap_or_else(|| panic!("no mod {text}"));
        self.with(|s, at, _, _| s.set_mod(at, m, to))
    }
    fn query(&self) -> Value { search_body(&self.b.data, &self.preset.filters, &self.preset.stats).unwrap()["query"].take() }
    /// The ids searched for, and those left out. Disabled ones don't count.
    fn asks(&self, kind: &str) -> Vec<String> {
        let q = self.query();
        let groups = q["stats"].as_array().unwrap().iter().filter(|g| g["type"] == kind && g["disabled"] != true);
        groups.flat_map(|g| g["filters"].as_array().unwrap()).filter(|f| f["disabled"] != true).map(|f| f["id"].as_str().unwrap().to_owned()).collect()
    }
    /// The numbers asked for in the map part of the query.
    fn numbers(&self) -> Value {
        let mut all = self.query()["filters"]["map_filters"]["filters"].take();
        // "Not blighted" is no number.
        if let Some(o) = all.as_object_mut() { o.retain(|k, v| k != "map_tier" && v["option"] != "false"); }
        if all.is_null() { json!({}) } else { all }
    }
    fn lit(&mut self) -> Vec<&'static str> { self.facts().tiles.iter().filter(|t| t.on).map(|t| t.label).collect() }
}
fn id_of(b: &Books, text: &str) -> String { b.list.mods.iter().find(|m| m.text.contains(text)).unwrap().trade_id[0].clone() }

/// The button that asks for nothing: PoE 2 has none, there a saved one goes off again.
fn off(b: &Books) -> &'static str { if b.data.is_poe2() { board::NONE } else { "goal-any" } }
/// PoE 2 calls it Ignited Ground.
fn burning(b: &Books) -> &'static str { if b.data.is_poe2() { "Ignited Ground" } else { "Burning Ground" } }

const BY_NAME: [(&LazyLock<Books>, &str); 2] = [(&ONE, "Map"), (&TWO, "Waystone (Tier 15)")];

#[test]
fn a_mod_goes_to_must_have_and_to_never() {
    for ((b, name), text) in BY_NAME.into_iter().zip(["Hexproof", "Elemental Penetration"]) {
        let text = if b.data.is_poe2() { "Monster Damage Penetrates" } else { text };
        let id = id_of(b, text);
        let mut o = Open::named(b, name, MapMods::default());
        o.put(text, State::Has);
        assert_eq!((o.asks("and"), o.asks("not").len(), o.facts().must.len()), (vec![id.clone()], 0, 1), "{name}");
        // The same button of the list twice adds nothing twice.
        o.put(text, State::Has);
        o.put(text, State::Not);
        assert_eq!((o.asks("and").len(), o.asks("not"), o.facts().never.len()), (0, vec![id], 1), "{name}");
        let pick = o.facts().never[0].pick.unwrap();
        o.with(|s, at, _, _| s.move_pick(at, pick, State::Any));
        assert_eq!((o.asks("and").len(), o.asks("not").len(), o.preset.filters.added_mods.len()), (0, 0, 0), "{name}");
    }
}

#[test]
fn eight_mods_lets_corrupted_ones_in() {
    for (b, name) in BY_NAME {
        let mut o = Open::named(b, name, MapMods::default());
        o.with(|s, at, _, _| s.toggle_many(at));
        let q = o.query();
        let count = q["stats"][0]["filters"].as_array().unwrap().iter().find(|f| f["id"] == "pseudo.pseudo_number_of_affix_mods").cloned().unwrap();
        assert_eq!((count["value"]["min"].as_f64(), o.facts().many), (Some(8.), Some(true)), "{name}: {count}");
        assert!(q["filters"]["misc_filters"]["filters"]["corrupted"].is_null(), "{name}");
        o.with(|s, at, _, _| s.toggle_many(at));
        assert_eq!((o.asks("and").len(), o.facts().many), (0, Some(false)), "{name}");
    }
}

#[test]
fn a_farming_button_asks_for_its_numbers() {
    let mut o = Open::named(&ONE, "Map", MapMods::default());
    o.farm("goal-currency");
    // A Tier 16 has no More Currency of its own; a Tier 17 has.
    assert_eq!(o.lit(), ["Rarity", "Pack"]);
    assert_eq!(o.set.farms.goal, woke_price::maps::settings::Goal::Currency);
    o.preset.filters.map_tier.as_mut().unwrap().value = 17.;
    o.farm("goal-currency");
    assert_eq!(o.lit(), ["Rarity", "Pack", "Currency"]);
    o.farm("goal-any");
    assert!(o.lit().is_empty());
}

/// A better one than your own is looked for: the wheel, a drag and typing go over its number, and Revives stay from one to six.
#[test]
fn a_number_goes_over_the_maps_own() {
    for (b, file, label) in [(&ONE, "items/map-rare-t16-330.txt", "Drops"), (&TWO, "poe2/RareWaystoneT15Corrupted.txt", "Waystones")] {
        let mut o = Open::copied(b, file, MapMods::default());
        let tile = |o: &mut Open| o.facts().tiles.iter().find(|t| t.label == label).cloned().unwrap();
        let own = tile(&mut o).value.unwrap();
        o.with(|s, at, _, _| s.drag_min(at, label, own));
        assert!(o.with(|s, at, _, _| s.wheel(at, label, true)), "{file}");
        assert_eq!((tile(&mut o).on, tile(&mut o).min), (true, Some(own + 1.)), "{file}");
        assert_eq!(o.with(|s, at, _, _| s.type_min(at, label, Some(own + 30.))), Some(own + 30.), "{file}");
        assert!(o.numbers().as_object().unwrap().values().any(|v| v["min"] == own + 30.), "{file}: {}", o.numbers());
        o.with(|s, at, _, _| s.drag_min(at, label, -5.));
        assert_eq!(tile(&mut o).min, Some(0.), "{file}");
        // Nothing found: this is the one to lower first.
        o.with(|s, at, _, _| s.drag_min(at, label, own * 3.));
        let f = o.facts();
        assert_eq!(board::lower_first(&f.tiles, b.data.is_poe2()).map(|t| t.label), Some(label), "{file}");
    }
    let mut o = Open::copied(&TWO, "poe2/RareWaystoneT15Corrupted.txt", MapMods::default());
    for (n, min) in [(9., 6.), (0., 1.), (3., 3.)] {
        o.with(|s, at, _, _| s.drag_min(at, "Revives", n));
        assert_eq!(o.facts().tiles.iter().find(|t| t.label == "Revives").unwrap().min, Some(min));
    }
}

#[test]
fn the_list_goes_by_what_a_mod_adds() {
    let set = MapMods::default();
    let list = &TWO.list;
    for &by in Sort::of(true) {
        let Sort::Adds(label) = by else { panic!("{by:?}") };
        let mut hits = list.list("", Tab::All, &set);
        list.sort(&mut hits, by, &set);
        let all: Vec<f64> = hits.iter().map(|i| list.mods[*i].added(label)).collect();
        assert!(all[0] > 0. && all.is_sorted_by(|a, b| a >= b), "{label}: {all:?}");
    }
    assert_eq!(Sort::first(true, ["Revives", "Pack", "Effect"]), Sort::Adds("Pack"));
    assert_eq!((Sort::first(true, []), Sort::first(false, ["Pack"])), (Sort::Adds("Rarity"), Sort::Name));
    let mut set = MapMods::default();
    let key = |t: &str| ONE.list.mods.iter().find(|m| m.text.contains(t)).unwrap().key.clone();
    let ratings = &mut set.profile_mut().ratings;
    ratings.rate(&[&key("Hexproof")], Rating::Good);
    ratings.rate(&[&key("Chilled Ground")], Rating::Deadly);
    let mut hits = ONE.list.list("", Tab::All, &set);
    ONE.list.sort(&mut hits, Sort::Rating, &set);
    let rated = |i: usize| ONE.list.rating(&ONE.list.mods[i], &set);
    assert_eq!((rated(hits[0]), rated(*hits.last().unwrap())), (Rating::Good, Rating::Deadly));
}

#[test]
fn a_saved_button_brings_the_whole_search_back() {
    for ((b, name), (must, never, label)) in BY_NAME.into_iter().zip([("Hexproof", "Chilled Ground", "Drops"), ("Monster Damage Penetrates", "Chilled Ground", "Effect")]) {
        let mut o = Open::named(b, name, MapMods::default());
        o.put(must, State::Has);
        o.put(never, State::Not);
        o.with(|s, at, _, _| { s.press_tile(at, label); s.type_min(at, label, Some(33.)); s.toggle_many(at) });
        let want = (o.asks("and"), o.asks("not"), o.numbers(), o.query()["filters"].take());
        o.with(|s, at, w, set| s.save_farm(at, w, set, "Mine", 5));
        let id = o.facts().farms.last().unwrap().id.clone();
        // On another check it's a click away, and the settings keep it whole.
        let kept: MapMods = serde_json::from_value(serde_json::to_value(&o.set).unwrap()).unwrap();
        assert_eq!(kept, o.set, "{name}");
        let mut again = Open::named(b, name, kept);
        assert!(again.asks("and").is_empty(), "{name}: blank until it's clicked");
        again.farm(&id);
        assert_eq!((again.asks("and"), again.asks("not"), again.numbers(), again.query()["filters"].take()), want, "{name}");
        // The next button takes its mods out again, and leaves one put in by hand.
        again.put(burning(b), State::Not);
        again.farm(off(b));
        assert_eq!((again.facts().must.len(), again.facts().never.len(), again.facts().many), (0, 1, Some(false)), "{name}");
    }
}

/// PoE 2's built-in buttons are gone: one that was changed is a saved search now.
#[test]
fn a_changed_button_of_poe2_is_a_saved_search() {
    let mut set = MapMods::default();
    set.poe2.farms.goal = woke_price::maps::settings::Goal::Pack;
    set.poe2.farms.farm_templates.push(Template { id: "goal-rarity".into(), name: "Rarity".into(), on: vec!["Rarity".into()], min: [("Rarity".to_owned(), 60.)].into(), ..Default::default() });
    let mut o = Open::copied(&TWO, "poe2/RareWaystoneT15Corrupted.txt", set);
    let plain = Open::copied(&TWO, "poe2/RareWaystoneT15Corrupted.txt", MapMods::default()).query();
    let farms = o.facts().farms;
    assert_eq!(farms.iter().map(|f| (f.name.as_str(), f.goal, f.on)).collect::<Vec<_>>(), [("Rarity", None, false)]);
    assert_eq!(o.query(), plain, "the goal picked before does nothing now");
    // This one has 56.
    o.farm("goal-rarity");
    assert_eq!((o.lit(), o.facts().farms[0].on, o.facts().tiles[0].min), (vec!["Rarity"], true, Some(60.)));
    o.farm(board::NONE);
    assert_eq!((o.query(), o.facts().farms[0].on), (plain, false));
}

#[test]
fn my_unwanted_mods_all_go_to_never() {
    for (b, name) in BY_NAME {
        let mut set = MapMods::default();
        let key = |t: &str| b.list.mods.iter().find(|m| m.text.contains(t)).unwrap().key.clone();
        let (one, two) = (key("Chilled Ground"), key(burning(b)));
        if b.data.is_poe2() { set.poe2.waystone.ratings.rate(&[&one, &two], Rating::Deadly) } else { set.profile_mut().ratings.rate(&[&one, &two], Rating::Deadly) }
        let mut o = Open::named(b, name, set);
        assert_eq!(o.facts().unwanted, (2, 2), "{name}");
        o.with(|s, at, w, set| { let set = set.clone(); s.never_unwanted(at, w, &set) });
        assert_eq!((o.asks("not").len() >= 2, o.facts().unwanted, o.facts().never.len()), (true, (2, 0), 2), "{name}");
        assert_eq!(o.b.list.list("", Tab::Unwanted, &o.set).len(), 2, "{name}");
    }
}

#[test]
fn a_copied_one_lists_its_own_mods() {
    let mut o = Open::copied(&TWO, "poe2/RareWaystoneT15Corrupted.txt", MapMods::default());
    let f = o.facts();
    let all: Vec<&str> = f.must.iter().chain(&f.never).chain(&f.own).map(|r| r.text.as_str()).collect();
    assert_eq!(all.len(), 8, "{all:?}");
    assert!(all.contains(&"22% more Monster Life") && f.own.iter().all(|r| r.pick.is_some() && r.key.is_some()), "{all:?}");
    assert_eq!(f.tiles.iter().map(|t| t.value).collect::<Vec<_>>(), [Some(56.), Some(15.), Some(125.), Some(23.), Some(13.), Some(0.)]);
    let life = f.own.iter().find(|r| r.text.contains("Monster Life")).unwrap().pick.unwrap();
    let before = o.asks("not").len();
    o.with(|s, at, _, _| s.move_pick(at, life, State::Not));
    assert_eq!((o.asks("not").len(), o.facts().never.len()), (before + 1, 1));
    // The list marks the map's own row, and adds no second one.
    o.put("more Monster Life", State::Any);
    assert_eq!((o.asks("not").len(), o.preset.filters.added_mods.len()), (before, 0));

    // The one ending in "more" is a plain copy, which has no mods to read: its numbers still show.
    for (file, mods) in [("map-rare-t16", 6), ("map-originator-t16", 3), ("map-originator-more", 0), ("map-citadel", 2)] {
        let mut o = Open::copied(&ONE, &format!("items/{file}.txt"), MapMods::default());
        let f = o.facts();
        assert_eq!(f.own.len() + f.must.len() + f.never.len(), mods, "{file}: {:?}", f.own);
        assert!(f.kinds.is_some() && f.base.is_some(), "{file}");
        assert!(f.tiles.iter().filter(|t| t.on).all(|t| t.value.is_some_and(|v| t.min.unwrap() <= v)), "{file}: {:?}", f.tiles);
    }
}

/// A number set by hand is asked for as it was set, on whatever map: more than it has too. One left alone goes by the map.
#[test]
fn a_saved_number_stays_as_it_was_set() {
    let mut o = Open::named(&ONE, "Map", MapMods::default());
    o.with(|s, at, w, set| {
        s.press_tile(at, "Drops");
        s.type_min(at, "Drops", Some(500.));
        s.press_tile(at, "Div Cards");
        s.save_farm(at, w, set, "Rich", 5);
    });
    let id = o.facts().farms.last().unwrap().id.clone();
    let mut o = Open::copied(&ONE, "items/map-rare-t16-330.txt", o.set.clone());
    assert!(o.facts().farms.iter().any(|f| f.id == id && f.on), "remembered for the next map");
    let f = o.facts();
    let tile = |l: &str| f.tiles.iter().find(|t| t.label == l).unwrap();
    assert_eq!((tile("Drops").min, tile("Div Cards").on), (Some(500.), false));
    // Any is the map as it was made.
    let mut plain = Open::copied(&ONE, "items/map-rare-t16-330.txt", MapMods::default());
    o.farm("goal-any");
    assert_eq!(o.query(), plain.query());
    assert_eq!(o.facts().tiles, plain.facts().tiles);
    // Saved from a copied one: Rarity by hand, the rest as they were.
    let file = "poe2/RareWaystoneT15Corrupted.txt";
    let mut o = Open::copied(&TWO, file, MapMods::default());
    o.with(|s, at, _, _| { s.drag_min(at, "Rarity", 40.); if at.preset.stats.iter().any(|f| f.head().trade_id[0] == "item.map_pack_size" && f.head().disabled) { s.press_tile(at, "Pack") } });
    o.with(|s, at, w, set| s.save_farm(at, w, set, "Mine", 5));
    let t = o.set.poe2.farms.farm_templates[0].clone();
    assert_eq!((t.min_pct.contains_key("Rarity"), t.min_pct.contains_key("Pack"), t.min["Rarity"]), (false, true, 40.));
}
