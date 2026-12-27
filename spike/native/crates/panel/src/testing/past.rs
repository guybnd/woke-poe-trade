//! Past searches: kept after a search, and shown again as they were without asking the trade site.
use super::*;
use gpui::AppContext as _;
use crate::past::{PastEvent, PastList, item_again, item_words, read_all, read_one, sample};
use serde_json::json;
use std::sync::atomic::{AtomicUsize, Ordering};
use woke_price::filters::kept::Kept;

fn body(p: &woke_price::FilterPreset, data: &GameData) -> Option<serde_json::Value> { woke_price::trade::search_body(data, &p.filters, &p.stats).ok() }

/// Written down and read again, every search of an item asks what it asked, whatever was ticked.
fn asks_the_same(game: Game, names: &[&str]) {
    let data = game_data(game);
    let tables = Tables::load(&public().join("data"), game).unwrap();
    for name in names {
        let it = Arc::new(parse(&data, &item(game, name)).unwrap());
        let made = create_presets(&data, &tables, &it, &Options { map_search: true, ..Options::new("Standard") }).unwrap();
        for all in [false, true] {
            for p in &made.presets {
                let mut p = p.clone();
                if all { for s in &mut p.stats { s.head_mut().disabled = false } }
                let words = serde_json::to_string(&(item_words(&it), Kept::of(&p))).unwrap();
                let (words, kept): (serde_json::Value, Kept) = serde_json::from_str(&words).unwrap();
                let again = Arc::new(item_again(&data, &words).unwrap_or_else(|| panic!("{name} again")));
                let mut presets = create_presets(&data, &tables, &again, &Options { map_search: true, ..Options::new("Standard") }).unwrap();
                assert!(kept.put(&again, &mut presets), "{name}: {}", p.id);
                let now = presets.presets.iter().find(|n| n.id == presets.active).unwrap();
                assert_eq!(body(now, &data), body(&p, &data), "{name}: {}", p.id);
                let sources = |p: &woke_price::FilterPreset| p.stats.iter().flat_map(|s| s.rows()).map(|r| r.sources.len()).collect::<Vec<_>>();
                assert_eq!(sources(now), sources(&p), "{name}: {}", p.id);
            }
        }
    }
}
#[test]
fn a_kept_search_asks_the_same_poe1() { asks_the_same(Game::Poe1, &["rare-ring", "unique-headhunter", "gem-enlighten", "map-rare-t16", "map-valdo", "rare-cluster-large", "rare-sword-ele-chaos", "unique-mageblood-4-flasks", "magic-flask", "unique-forbidden-flame-unnatural-strength"]) }
#[test]
fn a_kept_search_asks_the_same_poe2() { asks_the_same(Game::Poe2, &["RareItem", "UniqueItem", "RareMap", "BowThreeAugments", "TabletMagic", "SkillGemSockets", "UniqueMageblood", "RareStaffSanctified"]) }

#[test]
fn an_item_known_by_its_name_is_made_again() {
    let data = game_data(Game::Poe1);
    let it = crate::by_name::asked(&data, "VIRTUAL_ITEM", &json!({ "info": { "refName": "Two-Stone Ring", "namespace": "ITEM" }, "itemLevel": 84, "rarity": "Rare" })).unwrap();
    let again = item_again(&data, &item_words(&it)).unwrap();
    assert_eq!((again.info.ref_name.as_str(), again.item_level, again.rarity), ("Two-Stone Ring", Some(84.), it.rarity));
}

fn site(asked: Arc<AtomicUsize>) -> Trade {
    Arc::new(move |req| {
        asked.fetch_add(1, Ordering::SeqCst);
        let Some(ids) = req.path.split("/fetch/").nth(1) else { return json(200, json!({ "id": "Q", "total": 12, "result": (0..12).map(|i| format!("r{i}")).collect::<Vec<_>>() })) };
        json(200, json!({ "result": ids.split('?').next().unwrap().split(',').map(|id| json!({
            "id": id, "item": { "ilvl": 84, "identified": true }, "listing": { "indexed": "2026-12-24T01:00:00Z", "hideout_token": "a-pass", "price": { "type": "~price", "amount": 5, "currency": "chaos" }, "account": { "name": format!("{id}#1"), "online": { "league": "Standard" } } }
        })).collect::<Vec<_>>() }))
    })
}

fn looked_back_at(game: Game, name: &str, cx: &mut TestAppContext) {
    let (asked, shelf) = (Arc::new(AtomicUsize::new(0)), sample::shelf());
    let kept = shelf.clone();
    let mut o = open(game, &item(game, name), site(asked.clone()), move |p, _| p.with_docs(kept, false), cx);
    // Another number than it opens with.
    let row = o.panel.read_with(o.cx, |p, _| p.stats().iter().map(|s| s.head()).find(|r| r.roll.is_some() && r.hidden.is_none()).unwrap().id);
    o.panel.update(o.cx, |p, cx| { p.row_mut(row).unwrap().disabled = false; p.row_mut(row).unwrap().roll.as_mut().unwrap().min = Some(3.); p.search(false, false, cx) });
    o.until("its listings", |p, _| p.settled() && p.loaded() == 12);
    let body = o.panel.read_with(o.cx, |p, _| p.body());
    let end = Instant::now() + Duration::from_secs(20);
    while read_all(&shelf, game == Game::Poe2).is_empty() {
        assert!(Instant::now() < end, "never kept");
        o.cx.executor().advance_clock(Duration::from_secs(3));
        o.cx.run_until_parked();
        std::thread::sleep(Duration::from_millis(5));
    }
    let all = read_all(&shelf, game == Game::Poe2);
    assert_eq!(all.len(), 1);
    // A pass to someone's hideout is never written down.
    let whole = shelf("doc-get", json!({ "collection": "price-past", "key": format!("{}-0", if game == Game::Poe2 { "poe2" } else { "poe1" }) })).unwrap();
    assert!(!whole.to_string().contains("a-pass") && whole["listings"].as_array().unwrap().len() == 12);

    let sent = asked.load(Ordering::SeqCst);
    let (kit, market) = o.panel.read_with(o.cx, |p, _| (p.kit.clone(), p.market.clone().unwrap()));
    let list = o.cx.update(|w, cx| cx.new(|cx| PastList::new(kit.clone(), shelf.clone(), w, cx)));
    let heard = Arc::new(std::sync::Mutex::new(vec![]));
    let tell = heard.clone();
    let _s = o.cx.update(|_, cx| cx.subscribe(&list, move |_, e: &PastEvent, _| tell.lock().unwrap().push(match e { PastEvent::Show(_) => "show", PastEvent::Leave => "leave", PastEvent::Pick(_) => "pick", PastEvent::Close => "close" })));
    let settle = |o: &mut Open, want: &[&str]| {
        let end = Instant::now() + Duration::from_secs(20);
        while *heard.lock().unwrap() != want {
            assert!(Instant::now() < end, "{:?}, not {want:?}", heard.lock().unwrap());
            o.cx.executor().advance_clock(Duration::from_millis(200));
            o.cx.run_until_parked();
            std::thread::sleep(Duration::from_millis(3));
        }
    };
    list.update(o.cx, |l, cx| l.point(&all[0], true, cx));
    settle(&mut o, &["show"]);
    list.update(o.cx, |l, cx| l.point(&all[0], false, cx));
    settle(&mut o, &["show", "leave"]);
    list.update(o.cx, |l, cx| l.pick(&all[0], cx));
    settle(&mut o, &["show", "leave", "pick"]);

    let past = read_one(&kit, &shelf, all[0].clone()).unwrap();
    let docs = shelf.clone();
    let panel = o.cx.update(|_, cx| cx.new(|cx| { let mut p = Panel::new(kit, past.check.clone(), "Standard".into(), cx).with_docs(docs, false).with_market(market); p.put_past(&past, false, cx); p }));
    let mut back = Open { panel, cx: o.cx };
    back.cx.run_until_parked();
    assert_eq!(back.panel.read_with(back.cx, |p, _| (p.loaded(), p.is_old(), p.can_search())), (12, false, false));
    assert_eq!(back.panel.read_with(back.cx, |p, _| p.body()), body);
    assert!(back.panel.read_with(back.cx, |p, _| p.listings.as_ref().unwrap().then().is_some()));
    assert_eq!(asked.load(Ordering::SeqCst), sent, "looking back asks nothing");
    // Searched again it is a search like any other.
    back.panel.update(back.cx, |p, cx| p.search(false, true, cx));
    back.until("new listings", |p, _| p.settled() && p.listings.as_ref().unwrap().then().is_none());
    assert!(asked.load(Ordering::SeqCst) > sent);
}
#[gpui::test]
fn looked_back_at_poe1(cx: &mut TestAppContext) { looked_back_at(Game::Poe1, "rare-ring", cx) }
#[gpui::test]
fn looked_back_at_poe2(cx: &mut TestAppContext) { looked_back_at(Game::Poe2, "RareRingResLife", cx) }
