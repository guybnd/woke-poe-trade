//! Skip, careful or run on real maps, by your ratings (goldens/price/maps-poe1).
use crate::world::{ONE, lines, root, same};
use serde_json::json;
use woke_core::parse;
use woke_price::maps::check;
use woke_price::maps::poe2::{self, WaystoneMods};
use woke_price::maps::settings::{MapMods, Rating, Ratings};

fn verdict(v: check::Verdict) -> &'static str { match v { check::Verdict::Skip => "skip", check::Verdict::Careful => "careful", check::Verdict::Run => "run" } }

#[test]
fn poe1_maps() {
    let data = &ONE.data;
    let mut wrong = 0;
    for g in lines("maps-poe1").filter(|g| g["text"].is_string()) {
        let item = parse(data, g["text"].as_str().unwrap()).ok().expect("item");
        let mut set = MapMods::default();
        for round in ["fresh", "rated"] {
            if round == "rated" {
                let all: Vec<(String, Rating)> = serde_json::from_value(g["ratings"].clone()).expect("ratings");
                *set.profile_mut().ratings_mut(check::mode_of(&item)) = Ratings(all);
            }
            let r = check::check(data, &item, &set);
            let mine = json!({
                "verdict": verdict(r.verdict), "unsure": r.unsure(), "mods": r.mods.iter().map(|m| json!([m.matcher, m.text, m.rating])).collect::<Vec<_>>(),
                "juice": r.juice, "props": r.props, "unknown": r.unknown,
            });
            if !same(&mine, &g[round]) { wrong += 1; println!("{} {round}\n  mine  {mine}\n  today {}", g["id"], g[round]) }
        }
    }
    assert_eq!(wrong, 0);
}

/// PoE 2: two copied tablets, by the same ratings.
#[test]
fn a_good_and_a_bad_tablet() {
    let read = |f: &str| std::fs::read(root().join(f)).unwrap();
    let mods = WaystoneMods::read(&read("renderer/public/data/poe2/waystone-mods.json")).unwrap();
    let mut set = MapMods::default();
    set.poe2.tablet.ratings.rate(&["Monsters have #% increased Effectiveness"], Rating::Deadly);
    let said = |file: &str| {
        let text = String::from_utf8(read(&format!("testing/fixtures/poe2/{file}.txt"))).unwrap();
        let r = poe2::read(&text, &mods, &set.poe2).expect("a tablet");
        let bad: Vec<String> = r.mods.iter().filter(|m| m.2 == Rating::Deadly).map(|m| m.1.unwrap().key().to_owned()).collect();
        (verdict(r.verdict), r.headline, bad)
    };
    assert_eq!(said("TabletRareRemnant"), ("run", "Nothing you marked Bad".into(), vec![]));
    assert_eq!(said("TabletCorruptedFiveMods"), ("skip", "1 mod your build can't run".into(), vec!["Monsters have #% increased Effectiveness".into()]));
}
