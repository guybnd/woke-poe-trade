//! Item info's pages, tabs, keys and figures against today's app in both games
//! (goldens/item-info writes what it gives).
use flate2::read::GzDecoder;
use serde_json::{Value, json};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use woke_core::{Game, GameData};
use woke_item_info::links::{Keys, Named, Pressed, Site, Tab, inner, name_plate, pressed};
use woke_item_info::press::{self, Press, in_quotes};
use woke_price::maps::check::is_map_like;

fn native() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().find(|p| p.join("goldens").is_dir()).expect("spike folder").to_path_buf() }
const NAMES: [&str; 3] = ["wiki", "poedb", "coe"];
fn site(v: &Value) -> Site { Site::of_name(v.as_str().unwrap()).unwrap() }
fn tab(v: &Value) -> Tab { match v.as_str().unwrap() { "page" => Tab::Page, "bookmarks" => Tab::Bookmarks, _ => Tab::Site(site(v)) } }
fn word(t: Tab) -> &'static str { match t { Tab::Site(s) => NAMES[s as usize], Tab::Page => "page", Tab::Bookmarks => "bookmarks" } }
fn pages(n: &Named, poe2: bool) -> [Value; 2] {
    [json!(Site::ALL.map(|s| n.url(s, poe2))), json!(Site::ALL.map(|s| n.sites(Some(s)).iter().map(|s| NAMES[*s as usize]).collect::<Vec<_>>()))]
}
/// As Ctrl + Space asks: only a rarity and a name. A base has its Craft of Exile tab and a unique none, as there.
#[test]
fn by_a_name_alone() {
    for (game, base, unique, wiki, poedb) in [(Game::Poe1, "Sapphire Ring", "Mageblood", "https://www.poewiki.net/wiki/", "https://poedb.tw/us/"), (Game::Poe2, "Sapphire Ring", "Headhunter", "https://www.poe2wiki.net/wiki/", "https://poe2db.tw/us/")] {
        let data = GameData::load(&native().join("../../renderer/public"), game).unwrap();
        for (rarity, name) in [("Normal", base), ("Unique", unique), ("Currency", "Divine Orb")] {
            let poe2 = game == Game::Poe2;
            for (site, on) in [(Site::Wiki, wiki), (Site::Poedb, poedb)] {
                let Press::Page(n, s) = press::of(site.target(), &format!("Rarity: {rarity}\n{name}"), Some(&data), poe2, false) else { panic!("{name}") };
                assert_eq!((s, n.url(site, poe2)), (site, format!("{on}{}", name.replace(' ', "_"))));
                assert_eq!(n.can_craft, rarity == "Normal", "{name}");
            }
        }
    }
}
fn run(game: Game, name: &str) {
    let poe2 = game == Game::Poe2;
    let data = GameData::load(&native().join("../../renderer/public"), game).unwrap();
    let f = std::fs::File::open(native().join(format!("goldens/item-info/item-info-{name}.ndjson.gz"))).expect("goldens");
    let (mut items, mut plates, mut keyed) = (0, 0, 0);
    for line in BufReader::new(GzDecoder::new(f)).lines() {
        let g: Value = serde_json::from_str(&line.unwrap()).unwrap();
        if let Some(text) = g["text"].as_str() {
            let mine = woke_core::parse(&data, text).ok();
            assert_eq!(mine.is_some(), g["item"].is_object(), "{text}");
            let of = |target: &str| press::of(target, text, Some(&data), poe2, false);
            if let Some(item) = &mine {
                items += 1;
                let (t, n) = (&g["item"], Named::of(item, poe2));
                let [urls, tabs] = pages(&n, poe2);
                assert_eq!((n.name.as_str(), n.can_craft, &urls, &tabs), (t["name"].as_str().unwrap(), t["craft"] == true, &t["urls"], &t["tabs"]), "{text}");
                assert_eq!(is_map_like(item), t["map"] == true, "{text}");
                let Press::Card(card) = of(press::CARD) else { panic!("{text}") };
                let whole = |v: f64| v as i64;
                assert_eq!(json!([card.dps.map(|d| d.map(whole)), card.dust.map(whole)]), json!([t["dps"], t["dust"]]), "{text}");
                assert_eq!(card.unrated, !poe2 && t["map"] == true);
                assert_eq!(of("search-similar"), Press::Similar(n.name.clone()));
                assert_eq!(in_quotes(&n.name), t["similar"].as_str().unwrap());
                for (target, s) in [("open-wiki", Site::Wiki), ("open-poedb", Site::Poedb), ("open-craft-of-exile", Site::Coe)] { assert_eq!(of(target), Press::Page(n.clone(), s)) }
                assert_eq!(press::of(press::CARD, text, Some(&data), poe2, true) == Press::Map, card.unrated, "Map mods has the maps");
            } else {
                assert!(matches!(of(press::CARD), Press::No(_)) && matches!(of("search-similar"), Press::No(_)));
                assert_eq!(matches!(of("open-wiki"), Press::Page(..)), g["plate"].is_object(), "{text}");
            }
            let plate = name_plate(text).map(|n| { let [urls, tabs] = pages(&n, poe2); json!({ "name": n.name, "urls": urls, "tabs": tabs }) });
            plates += usize::from(plate.is_some());
            assert_eq!(plate.unwrap_or_default(), g["plate"], "{text}");
        } else if let Some(k) = g.get("inner") {
            assert_eq!(json!(k.as_str().and_then(inner)), g["is"], "{k}");
        } else {
            keyed += 1;
            let k = |n: &str| g["keys"][n].as_str().map(String::from);
            let keys = Keys { sites: NAMES.map(k), bookmarks: k("bookmarks") };
            let tabs: Vec<Site> = g["tabs"].as_array().unwrap().iter().map(site).collect();
            let does = pressed(g["key"].as_str().unwrap(), tab(&g["now"]), &tabs, &keys).map(|p| match p { Pressed::Out => json!({ "type": "popout" }), Pressed::To(t) => json!({ "type": "switch", "tab": word(t) }) });
            assert_eq!(does.unwrap_or_default(), g["does"], "{g}");
        }
    }
    println!("{items} items, {plates} plates, {keyed} keys");
    assert!(items > 60 && plates > 60 && keyed > 200);
}
#[test]
fn poe1() { run(Game::Poe1, "poe1") }
#[test]
fn poe2() { run(Game::Poe2, "poe2") }
#[test]
fn before_the_data_is_read() { for t in [press::CARD, "open-wiki", "search-similar"] { assert!(matches!(press::of(t, "Rarity: Unique\nMade Up Cord", None, false, true), Press::No(_))) } assert_eq!(press::of(press::BOOKMARKS, "", None, false, true), Press::Bookmarks) }
