//! "Add a mod": what is found by its name, what is usual on an item, and the search it makes.
use crate::world::root;
use serde_json::{Value, json};
use woke_core::{Game, GameData, ParsedItem, parse};
use woke_price::actions::runes::Pools;
use woke_price::add::{Blood, Gear, Hit, Index};
use woke_price::trade::search_body;
use woke_price::*;

fn trade() -> TradeOptions {
    TradeOptions { offline: false, online_in_league: false, merchant_only: true, listed: None, currency: None, league: "Standard".into(), collapse_listings: Collapse::Api, collapse_merchant: false }
}
struct Set { data: GameData, index: Index, pools: Option<Pools>, blood: Option<Blood> }
impl Set {
    fn new(game: Game) -> Set {
        let data = GameData::load(&root().join("renderer/public"), game).unwrap();
        let (index, files) = (Index::new(&data, false), root().join("renderer/public/data"));
        let poe2 = data.is_poe2();
        Set { index, pools: poe2.then(|| Pools::load(&files).unwrap()), blood: poe2.then(|| Blood::load(&files).unwrap()), data }
    }
    fn gear(&self, item: &ParsedItem) -> Gear { Gear::new(&self.data, item, self.pools.as_ref(), self.blood.as_ref().map(|b| (b, &self.index))) }
    /// Text, kind, and whether it is under "Not usually on this item".
    fn list(&self, item: &ParsedItem, q: &str, only: Option<AddedModKind>) -> Vec<(String, AddedModKind, bool)> {
        self.index.search(q, only, &self.gear(item), &[]).iter().map(|h| (self.index.entry(h).stat_ref.clone(), h.kind, h.unusual)).collect()
    }
    /// The stats a search asks for once this line is added.
    fn asked(&self, item: &ParsedItem, q: &str, only: Option<AddedModKind>, group: AddedGroupType) -> Value {
        let gear = self.gear(item);
        let hits: Vec<Hit> = self.index.search(q, only, &gear, &[]);
        let mut f = ItemFilters::new(trade());
        f.added_groups = vec![AddedGroup { id: 0, kind: group, min: None, max: None }];
        self.index.add(&self.data, item, &gear, &hits[0], &mut f, 0);
        search_body(&self.data, &f, &[]).unwrap()["query"]["stats"].clone()
    }
}
fn made(data: &GameData, class: &str, base: &str, mods: &str) -> ParsedItem {
    parse(data, &format!("Item Class: {class}\nRarity: Rare\nDoom Hold\n{base}\n--------\nItem Level: 79\n--------\n{mods}\n")).unwrap()
}
const LIFE: &str = "{ Prefix Modifier \"Rotund\" (Tier: 2) — Life }\n+150(150-174) to maximum Life";
const NAMES: [&str; 14] = ["Amethyst", "Basalt", "Bismuth", "Diamond", "Gold", "Granite", "Jade", "Quicksilver", "Ruby", "Sapphire", "Silver", "Stibnite", "Sulphur", "Topaz"];

#[test]
fn every_legacy_by_name_on_a_belt() {
    let s = Set::new(Game::Poe2);
    let belt = made(&s.data, "Belts", "Ornate Belt", LIFE);
    let list = s.list(&belt, "legacy", None);
    assert_eq!(list[..14], NAMES.map(|n| (format!("Legacy of {n}"), AddedModKind::Explicit, false)));
    assert!(list[14..].iter().all(|l| l.2), "{list:?}");
    assert_eq!(s.list(&belt, "legacy", Some(AddedModKind::Fractured)).len(), 14);
    let gear = s.gear(&belt);
    let ruby = &s.index.search("legacy ruby", None, &gear, &[])[0];
    assert_eq!(s.index.entry(ruby).grants(), Some("+60% to Fire Resistance, +5% to Maximum"));
    assert_eq!(s.asked(&belt, "legacy ruby", None, AddedGroupType::And), json!([{ "type": "and", "filters": [{ "id": "explicit.stat_264262054|9", "value": { "min": 1 }, "disabled": false }] }]));
    let not = s.asked(&belt, "legacy ruby", None, AddedGroupType::Not);
    assert!(not.to_string().contains(r#""id":"explicit.stat_264262054|9","value":{}"#), "{not}");
    // A ring can't get one.
    assert!(s.list(&made(&s.data, "Rings", "Ruby Ring", LIFE), "legacy", None).iter().all(|l| l.2));
    assert!(s.list(&made(&s.data, "Amulets", "Gold Amulet", LIFE), "legacy", None).iter().all(|l| l.2));
}

#[test]
fn an_anointment_is_an_amulets_and_sizes_go_by_size() {
    let s = Set::new(Game::Poe2);
    let ring = made(&s.data, "Rings", "Ruby Ring", LIFE);
    let amulet = made(&s.data, "Amulets", "Gold Amulet", LIFE);
    assert!(s.list(&ring, "allocates void", None).iter().all(|l| l.1 == AddedModKind::Explicit && l.2));
    let on = s.list(&amulet, "allocates void", None);
    assert_eq!(on[0], ("Allocates Void".into(), AddedModKind::Enchant, false));
    assert!(on.contains(&("Allocates Void".into(), AddedModKind::Explicit, true)));
    assert_eq!(s.asked(&amulet, "allocates void", None, AddedGroupType::And), json!([{ "type": "and", "filters": [{ "id": "enchant.stat_2954116742|3492", "value": {}, "disabled": false }] }]));
    // Some passives can only be anointed.
    assert_eq!(s.list(&amulet, "allocates despoliation", None).iter().map(|l| l.1).collect::<Vec<_>>(), [AddedModKind::Enchant]);
    // The site has Ruin as a mod, but not as a fractured one.
    let ruin = |kind| s.list(&ring, "allocates ruin", Some(kind)).iter().filter(|l| l.0 == "Allocates Ruin").count();
    assert_eq!((ruin(AddedModKind::Explicit), ruin(AddedModKind::Fractured)), (1, 0));
    // The site has this one, but not as a crafted mod.
    let jewel = |kind| s.list(&ring, "upgrades radius to medium", Some(kind)).len();
    assert_eq!((jewel(AddedModKind::Explicit), jewel(AddedModKind::Crafted)), (1, 0));
    let sizes: Vec<String> = s.list(&ring, "only affects passives", None).into_iter().map(|l| l.0).filter(|l| l.starts_with("Only affects")).collect();
    assert_eq!(sizes.len(), 8);
    assert!(sizes[0].contains("Very Small") && sizes[7].contains("Massive"), "{sizes:?}");
}

#[test]
fn a_temples_rooms_are_a_chronicles() {
    let s = Set::new(Game::Poe1);
    let text = std::fs::read_to_string(root().join("testing/fixtures/items/chronicle-atzoatl.txt")).unwrap();
    let book = parse(&s.data, &text).unwrap();
    assert_eq!(s.list(&book, "locus corruption", None)[0].0, "Has Room: Locus of Corruption (Tier 3)");
    assert!(s.asked(&book, "locus corruption", None, AddedGroupType::And).to_string().contains(r#""id":"pseudo.pseudo_temple_corruption_room_3","value":{"option":1"#));
    let belt = parse(&s.data, &std::fs::read_to_string(root().join("testing/fixtures/items/rare-belt-catalysed.txt")).unwrap()).unwrap();
    assert!(!s.list(&belt, "locus corruption", None).iter().any(|l| l.0.starts_with("Has Room")));
    // PoE 1 has a stat of its own for each notable.
    assert_eq!(s.list(&belt, "allocates acrimony", None)[0].0, "Allocates Acrimony");
}

/// Every mod a waystone can roll can be added to its search.
#[test]
fn waystone_mods_are_found() {
    let public = root().join("renderer/public");
    let data = GameData::load(&public, Game::Poe2).expect("game data");
    let ix = Index::new(&data, true);
    assert!(!ix.search("monster", None, &Gear::default(), &[]).is_empty());
    let mods: Value = serde_json::from_slice(&std::fs::read(public.join("data/poe2/waystone-mods.json")).unwrap()).unwrap();
    let mods = mods["waystone"].as_array().unwrap();
    // The trade site has one stat for more and less.
    let known = |l: &str| ix.of_line(l).or_else(|| ix.of_line(&l.replace(" less ", " more "))).is_some();
    let missing: Vec<&Value> = mods.iter().filter(|m| !m["lines"].as_array().unwrap().iter().any(|l| known(l.as_str().unwrap()))).collect();
    assert!(mods.len() > 40 && missing.is_empty(), "{} of {} not found: {missing:#?}", missing.len(), mods.len());
}

///

/// Two passives of one name are one line, found by either; a keystone at random says that it is.
#[test]
fn choices_of_one_name_are_one_line() {
    let data = GameData::load(&root().join("renderer/public"), Game::Poe2).unwrap();
    let ix = Index::new(&data, false);
    let item = made(&data, "Amulets", "Gold Amulet", LIFE);
    let gear = Gear::new(&data, &item, None, None);
    let find = |q: &str, name: &str, kind| {
        let hits: Vec<Hit> = ix.search(q, Some(kind), &gear, &[]).into_iter().filter(|h| ix.entry(h).stat_ref == name).collect();
        assert_eq!(hits.len(), 1, "{name}");
        hits.into_iter().next().unwrap()
    };
    let new = || ItemFilters::new(trade());
    let mut f = new();
    ix.add(&data, &item, &gear, &find("allocates strike true", "Allocates Strike True", AddedModKind::Enchant), &mut f, 0);
    assert_eq!(f.added_mods[0].options, [19183., 45177.]);
    let body = search_body(&data, &f, &[]).unwrap();
    let any = body["query"]["stats"].as_array().unwrap().iter().find(|s| s["type"] == "count").expect("either will do");
    assert_eq!((any["value"]["min"].as_f64(), any["filters"].as_array().unwrap().iter().map(|x| x["id"].as_str().unwrap()).collect::<Vec<_>>()), (Some(1.), vec!["enchant.stat_2954116742|19183", "enchant.stat_2954116742|45177"]));

    // As a mod too, now that the trade site has both as one.
    let mut f = new();
    ix.add(&data, &item, &gear, &find("allocates devastation", "Allocates Devastation", AddedModKind::Explicit), &mut f, 0);
    assert_eq!(f.added_mods[0].options, [1155., 48006.]);
    find("random keystone zealot", "Random keystone: Zealot's Oath", AddedModKind::Explicit);
}
