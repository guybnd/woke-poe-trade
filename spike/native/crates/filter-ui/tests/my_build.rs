//! What the filter reads of a Path of Building build, against today's
//! useBuildRuleInput (goldens/loot/build.golden.ts). Both games.
use serde_json::Value;
use std::path::Path;
use std::sync::Arc;
use woke_filter_ui::my_build::{Gems, Live, Progress, input};

fn as_today(game: &str) {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    let (public, poe2) = (here.join("../../../../renderer/public"), game == "poe2");
    let mut text = String::new();
    std::io::Read::read_to_string(&mut flate2::read::GzDecoder::new(std::fs::File::open(here.join(format!("../../goldens/loot/build-{game}.json.gz"))).unwrap()), &mut text).unwrap();
    let all: Value = serde_json::from_str(&text).unwrap();
    let data = woke_core::GameData::load(&public, if poe2 { woke_core::Game::Poe2 } else { woke_core::Game::Poe1 }).unwrap();
    let gems = (!poe2).then(Gems::load);
    let (cases, mut wrong) = (all["cases"].as_array().unwrap(), vec![]);
    assert!(cases.len() > 2000);
    let title = |v: &Value| v.as_str().map(str::to_string);
    for (i, c) in cases.iter().enumerate() {
        let now = Progress { level: c["level"].as_i64(), act: c["act"].as_i64(), skill_set: title(&c["pick"]["skillSet"]), item_set: title(&c["pick"]["itemSet"]), quest_points: c["quest"].as_i64() };
        let live = c["live"]["have"].as_i64().map(|have| { let under = c["live"]["under"].as_u64().unwrap(); Live { have, points: Arc::new(move |ids: &[u64]| ids.iter().filter(|x| **x < under).count() as i64) } });
        let got = serde_json::to_value(input(all["xmls"][c["x"].as_u64().unwrap() as usize].as_str().unwrap(), c["rel"].as_str().unwrap(), &now, live.as_ref(), gems, &data, poe2)).unwrap();
        if got != c["input"] { wrong.push(format!("{i}: build {} level {} act {} pick {} quest {} live {}\n  ours  {got}\n  today {}", c["x"], c["level"], c["act"], c["pick"], c["quest"], c["live"], c["input"])) }
    }
    assert!(wrong.is_empty(), "{} of {} differ\n{}", wrong.len(), cases.len(), wrong[..wrong.len().min(8)].join("\n"));
}
#[test]
fn poe1() { as_today("poe1") }
#[test]
fn poe2() { as_today("poe2") }

/// Each rare and magic piece a build wears reads as an item of its game, with its mods: what "Add a mod" offers.
#[test]
fn worn_gear_reads_as_items() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    for (folder, game) in [("pob", woke_core::Game::Poe1), ("pob-poe2", woke_core::Game::Poe2)] {
        let data = woke_core::GameData::load(&here.join("../../../../renderer/public"), game).unwrap();
        let (mut read, mut with_mods) = (0, 0);
        for file in std::fs::read_dir(here.join("../../../../testing/fixtures").join(folder)).unwrap() {
            let path = file.unwrap().path();
            let using = woke_filter_ui::my_build::Using { rel: "a.xml".into(), xml: Arc::new(move || std::fs::read_to_string(&path).map_err(|e| e.to_string())), now: Progress::default(), live: None };
            for (slot, text) in woke_filter_ui::my_build::worn(&using, game == woke_core::Game::Poe2) {
                let item = woke_core::parse(&data, &text).unwrap_or_else(|e| panic!("{slot}: {}\n{text}", e.as_str()));
                read += 1;
                with_mods += !item.stats_by_type.is_empty() as usize;
            }
        }
        println!("{folder}: {read} pieces, {with_mods} with mods");
        // The PoE 1 showcase has a ring with none.
        assert!(with_mods >= 2 && read - with_mods <= (folder == "pob") as usize, "{folder}: {with_mods} of {read}");
    }
}
