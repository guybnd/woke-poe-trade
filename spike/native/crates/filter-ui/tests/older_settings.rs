//! Settings saved before a new number came, opened by the app that has it. Both games.
#[path = "../../loot/tests/common/mod.rs"]
mod common;
use common::*;
use gpui::{Entity, TestAppContext};
use serde_json::Value;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;
use woke_filter_ui::{Disk, Filter, Market};
use woke_loot::compose::Snapshot;
use woke_loot::tuning::Game;

fn open(dir: &Path, game: Game, cx: &mut TestAppContext) -> Entity<Filter> {
    let two = game == Game::Poe2;
    let public = renderer().join("public");
    let data = Arc::new(woke_core::GameData::load(&public, if two { woke_core::Game::Poe2 } else { woke_core::Game::Poe1 }).unwrap());
    let set = prices::live();
    let snap = if two { Snapshot { divine: Some(prices::divine2()), two: set.two, ..Snapshot::default() } } else { Snapshot { divine: Some(174.), items: set.items, ..Snapshot::default() } };
    let market = Market { prices: Some(Arc::new(snap)), league: "Standard".into(), at: Some(woke_filter_ui::store::now()), ..Market::default() };
    let filter = cx.update(|cx| Filter::open(public, Disk::for_game(&dir.join("kept"), game, dir.join("the game's")), game, Some(data), market, cx));
    settle(&filter, cx);
    filter
}
fn settle(f: &Entity<Filter>, cx: &mut TestAppContext) {
    for _ in 0..20_000 {
        cx.run_until_parked();
        if f.read_with(cx, |f, _| f.was_built() && f.settled()) { return }
        std::thread::sleep(Duration::from_millis(1));
    }
    panic!("never settled: {:?}", f.read_with(cx, |f, _| f.error.clone()));
}
/// Takes the number out wherever chancing settings are kept, as 2.0.1 wrote them. How many had it.
fn without(v: &mut Value) -> usize {
    match v {
        Value::Object(m) => m.iter_mut().map(|(k, v)| usize::from(k == "chancing" && v.as_object_mut().is_some_and(|c| c.shift_remove("chase").is_some())) + without(v)).sum(),
        Value::Array(l) => l.iter_mut().map(without).sum(),
        _ => 0,
    }
}
fn yours(f: &Entity<Filter>, cx: &TestAppContext) -> Value {
    let all = f.read_with(cx, |f, _| f.cfg.save());
    ["presets", "edits", "rules", "buildRules"].into_iter().map(|k| (k.to_string(), all[k].clone())).collect::<serde_json::Map<_, _>>().into()
}

/// A saved filter with chancing settings of your own: they all stay, the new number is 50, nothing
/// counts as unsaved, and the file follows by itself.
#[gpui::test]
fn chancing_settings_from_before_the_second_number(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    for game in [Game::Poe1, Game::Poe2] {
        let two = game == Game::Poe2;
        let dir = std::env::temp_dir().join(format!("woke-older-settings-{}-{two}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("the game's")).unwrap();
        let f = open(&dir, game, cx);
        f.update(cx, |f, cx| f.edit(cx, |c| {
            let c = &mut c.presets.chancing;
            (c.div, c.off, c.extra) = (3., vec!["Heavy Belt".into()], vec!["Siege Axe".into()]);
        }));
        settle(&f, cx);
        f.update(cx, |f, cx| f.save(cx));
        settle(&f, cx);
        let (mut was, name) = (yours(&f, cx), f.read_with(cx, |f, _| f.file()));
        drop(f);
        cx.run_until_parked();

        let kept = dir.join("kept/loot").join(if two { "poe2" } else { "poe1" }).join("settings.json");
        let mut old: Value = serde_json::from_slice(&std::fs::read(&kept).unwrap()).unwrap();
        // In the settings and in what the last save wrote.
        assert!(without(&mut old) >= 2, "{game:?}: {old}");
        old["savedDefaultsSig"] = "what 2.0.1 shipped".into();
        std::fs::write(&kept, old.to_string()).unwrap();

        let f = open(&dir, game, cx);
        f.read_with(cx, |f, _| {
            let c = &f.cfg.presets.chancing;
            assert_eq!((c.on, c.div, c.chase), (true, 3., 50.), "{game:?}");
            assert_eq!((c.off.as_slice(), c.extra.as_slice()), (&["Heavy Belt".into()][..], &["Siege Axe".into()][..]), "{game:?}");
            assert!(!f.dirty(), "{game:?}: an update counts as a change of yours");
        });
        let mut now = yours(&f, cx);
        assert_eq!((without(&mut was), without(&mut now)), (1, 1));
        assert_eq!(now, was, "{game:?}: something else changed");
        // Written again with what the update brings: the belt you left out stays out.
        let text = std::fs::read_to_string(dir.join("the game's").join(name)).unwrap();
        let rule = text.split("\nShow").find(|b| b.contains("$type->woke->chancing $tier->chase"));
        if two { assert!(rule.is_none()) } else {
            let rule = rule.expect("no rule for one dear unique");
            assert!(rule.contains("\"Leather Belt\"") && !rule.contains("\"Heavy Belt\""), "{rule}");
        }
        drop(f);
        cx.run_until_parked();
        let _ = std::fs::remove_dir_all(&dir);
    }
}
