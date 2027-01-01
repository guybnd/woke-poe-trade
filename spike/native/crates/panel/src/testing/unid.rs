//! A unique not identified yet, and the Unidentified chip of a rolled one.
use super::*;
use gpui::VisualTestContext;
use serde_json::{Value, json};
use std::sync::atomic::{AtomicU32, Ordering};
use woke_core::Namespace;

fn a_rolled_unique_swaps(game: Game, name: &str, cx: &mut TestAppContext) {
    let searches = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let n = searches.clone();
    let site: Trade = Arc::new(move |_| { n.fetch_add(1, std::sync::atomic::Ordering::Relaxed); json(200, json!({ "id": "Q", "total": 0, "result": [] })) });
    let mut o = open_made(game, |data| {
        let info = data.items_by_ref(Namespace::Unique, name).and_then(|l| l.first().cloned()).unwrap();
        crate::by_name::made(data, &info).unwrap()
    }, site, |p, _| p.with_web(crate::Web { signs_in: true, ..Default::default() }), cx);
    let chip = |o: &mut Open, off: bool| o.panel.update(o.cx, |p, cx| {
        p.preset_mut().filters.unidentified.as_mut().unwrap().disabled = off;
        p.changed(cx);
        p.unid_clicked(cx);
    });
    assert!(o.panel.read_with(o.cx, |p, _| p.item().is_unidentified));
    o.panel.update(o.cx, |p, _| p.preset_mut().filters.trade.currency = Some("chaos".into()));
    chip(&mut o, true);
    o.until("the copy with its mods", |p, _| p.item().unid_unticked);
    o.panel.read_with(o.cx, |p, _| {
        assert!(!p.item().is_unidentified && !p.stats().is_empty());
        assert!(p.preset().filters.unidentified.unwrap().disabled, "the chip stays, off");
        assert!(p.web.signs_in && p.market.is_some());
        assert_eq!(p.currency().as_deref(), Some("chaos"), "the currency picked stays");
    });
    chip(&mut o, false);
    o.until("as it drops", |p, _| p.item().is_unidentified);
    // Clicked off and on again before the mods were read: nothing changes.
    chip(&mut o, true);
    chip(&mut o, false);
    o.cx.run_until_parked();
    std::thread::sleep(Duration::from_millis(50));
    o.cx.run_until_parked();
    assert!(o.panel.read_with(o.cx, |p, _| p.item().is_unidentified));
    assert_eq!(searches.load(std::sync::atomic::Ordering::Relaxed), 0, "no search is spent");
}

#[gpui::test]
fn a_rolled_unique_swaps_poe1(cx: &mut TestAppContext) { a_rolled_unique_swaps(Game::Poe1, "Impresence", cx) }

/// Rolled uniques' identified copies: their mods, rows and search, against today's app
/// (goldens/price/rolled-golden.ts).
#[test]
fn rolled_copies_as_today() {
    use std::io::Read;
    crate::item_tip::set_data_root(public());
    // With many mods, a flask, one of each game's timeless jewels, a base with runes, and with no mod to tell.
    let poe1 = ["The Unseen Hue", "Legacy of the Rose", "Vessel of Vinktar", "Lethal Pride", "Watcher's Eye"];
    let poe2 = ["Atziri's Splendour", "Cursecarver", "Darkness Enthroned", "Undying Hate", "Megalomaniac"];
    for (game, name, some) in [(Game::Poe1, "poe1", poe1), (Game::Poe2, "poe2", poe2)] {
        let data = game_data(game);
        let tables = Tables::load(&public().join("data"), game).unwrap();
        let mut text = String::new();
        let file = public().join(format!("../../spike/native/goldens/price/rolled-{name}.ndjson.gz"));
        flate2::read::GzDecoder::new(std::fs::File::open(file).unwrap()).read_to_string(&mut text).unwrap();
        let (mut n, mut wrong) = (0, vec![]);
        for g in text.lines().map(|l| serde_json::from_str::<Value>(l).unwrap()).filter(|g| some.iter().any(|s| g["name"] == *s)) {
            let list = data.items_by_ref(Namespace::Unique, g["name"].as_str().unwrap()).unwrap();
            let info = list.iter().find(|i| i.unique.as_ref().is_some_and(|u| g["base"] == u.base)).unwrap();
            let item = crate::by_name::rolled(&data, info, true);
            assert!(item.unid_unticked);
            let mods: Vec<Value> = item.new_mods.iter().flat_map(|m| &m.stats).map(|s| json!([s.stat.ref_, s.roll.as_ref().map(|r| r.value)])).collect();
            let made = create_presets(&data, &tables, &item, &Options::new("Mirage")).unwrap();
            let p = made.presets.iter().find(|p| p.id == made.active).unwrap();
            let rows: Vec<Value> = p.stats.iter().map(|s| json!([s.head().stat_ref, s.head().disabled])).collect();
            // The order of the names in a body, and 1 or 1.0, don't matter.
            fn plain(v: &Value) -> Value {
                match v {
                    Value::Number(n) => json!(n.as_f64()),
                    Value::Array(a) => a.iter().map(plain).collect(),
                    Value::Object(o) => Value::Object(o.iter().map(|(k, v)| (k.clone(), plain(v))).collect()),
                    v => v.clone(),
                }
            }
            for (what, mine) in [("mods", json!(mods)), ("rows", json!(rows)), ("search", woke_price::trade::search_body(&data, &p.filters, &p.stats).unwrap())] {
                if plain(&mine) != plain(&g[what]) { wrong.push(format!("{} {what}\n  mine  {mine}\n  today {}", g["name"], g[what])) }
            }
            n += 1;
        }
        assert!(n >= some.len(), "{n}");
        assert!(wrong.is_empty(), "{name}: {} of {n}\n{}", wrong.len(), wrong.join("\n"));
    }
}

fn draw(cx: &mut VisualTestContext) { for _ in 0..2 { cx.run_until_parked(); cx.update(|w, cx| { w.refresh(); w.draw(cx).clear(cx) }) } }

/// Until one is picked there is only the question: nothing is searched, by itself or when asked.
fn an_unread_unique_waits_for_the_pick(game: Game, text: &str, cx: &mut TestAppContext) {
    let asked = Arc::new(AtomicU32::new(0));
    let count = asked.clone();
    let mut o = open(game, text, Arc::new(move |r| { count.fetch_add(r.path.contains("/search/") as u32, Ordering::SeqCst); json(200, json!({ "id": "Q", "total": 0, "result": [] })) }), |p, cx| p.with_unid(cx), cx);
    assert!(o.panel.read_with(o.cx, |p, _| p.asks_which()));
    o.panel.update(o.cx, |p, cx| { p.begin_for(true, cx); p.search(false, false, cx); p.search(true, true, cx) });
    o.step("list");
    draw(o.cx);
    assert!(o.panel.read_with(o.cx, |p, _| p.listings.is_none()), "nothing on its way");
    assert!(o.cx.debug_bounds("filters").is_none(), "the bare base's filters");
    o.step("take");
    assert!(!o.panel.read_with(o.cx, |p, _| p.asks_which()));
    o.panel.update(o.cx, |p, cx| p.search(false, false, cx));
    o.until("the pick's search", |p, _| p.listings.is_some());
    draw(o.cx);
    assert!(o.cx.debug_bounds("filters").is_some());
    let end = Instant::now() + Duration::from_secs(20);
    while asked.load(Ordering::SeqCst) == 0 { assert!(Instant::now() < end, "never searched"); std::thread::sleep(Duration::from_millis(3)) }
}

#[gpui::test]
fn an_unread_unique_waits_for_the_pick_poe1(cx: &mut TestAppContext) { an_unread_unique_waits_for_the_pick(Game::Poe1, "Item Class: Rings\r\nRarity: Unique\r\nTwo-Stone Ring\r\n--------\r\nItem Level: 85\r\n--------\r\nUnidentified\r\n", cx) }

/// A price stands beside the unique it is for: the only one on the base by itself, one of several once picked. In both looks.
fn a_price_says_whose_it_is(game: Game, text: &str, name: &str, one: bool, cx: &mut TestAppContext) {
    let mut o = open(game, text, Arc::new(|_| json(200, json!({ "id": "Q", "total": 0, "result": [] }))), |p, cx| p.with_unid(cx), cx);
    assert_eq!(o.panel.read_with(o.cx, |p, _| p.asks_which()), !one);
    if !one {
        o.panel.update(o.cx, |p, cx| {
            let pick = p.data.items_by_ref(Namespace::Unique, name).unwrap()[0].clone();
            p.pick_unique(pick, cx);
        });
    }
    o.panel.read_with(o.cx, |p, _| assert_eq!((&*p.given_name(), &*p.heading()), (name, name)));
}
#[gpui::test]
fn a_price_says_whose_it_is_poe1(cx: &mut TestAppContext) {
    let real = include_str!("../../../../../../testing/fixtures/items/unique-mageblood-unid.txt");
    a_price_says_whose_it_is(Game::Poe1, real, "Mageblood", false, cx);
    a_price_says_whose_it_is(Game::Poe1, "Item Class: One Hand Axes\r\nRarity: Unique\r\nSuperior Butcher Axe\r\n--------\r\nItem Level: 85\r\n--------\r\nUnidentified\r\n", "Actum", true, cx);
}
#[gpui::test]
fn a_price_says_whose_it_is_poe2(cx: &mut TestAppContext) {
    a_price_says_whose_it_is(Game::Poe2, include_str!("../../../../../../testing/fixtures/poe2/UnidentifiedStuddedGreatclub.txt"), "Brain Rattler", true, cx);
}

/// The name's tooltip has the mods of the unique on this base, where another base of it has others.
fn its_name_shows_its_own_base(game: Game, class: &str, base: &str, line: &str, not: &str, cx: &mut TestAppContext) {
    let text = format!("Item Class: {class}\r\nRarity: Unique\r\n{base}\r\n--------\r\nItem Level: 80\r\n--------\r\nUnidentified\r\n");
    woke_ui::places::on();
    let mut o = open(game, &text, Arc::new(|_| json(200, json!({ "id": "Q", "total": 0, "result": [] }))), |p, cx| p.with_unid(cx), cx);
    crate::related::read_tips(&o.panel.read_with(o.cx, |p, _| p.data.clone()));
    o.step("tooltip");
    draw(o.cx);
    let at = o.cx.debug_bounds("plate-name").unwrap().center();
    o.cx.simulate_mouse_move(at, None, gpui::Modifiers::none());
    o.cx.executor().advance_clock(Duration::from_millis(600));
    o.cx.run_until_parked();
    let _ = woke_ui::places::taken();
    draw(o.cx);
    let said: Vec<String> = woke_ui::places::taken().into_iter().flatten().map(|p| p.0).collect();
    assert!(said.iter().any(|s| s.contains(line)) && !said.iter().any(|s| s.contains(not)), "{said:?}");
}
#[gpui::test]
fn its_name_shows_its_own_base_poe1(cx: &mut TestAppContext) { its_name_shows_its_own_base(Game::Poe1, "Boots", "Velour Boots", "increased Movement Speed", "Leviathan Greaves", cx) }
#[gpui::test]
fn its_name_shows_its_own_base_poe2(cx: &mut TestAppContext) { its_name_shows_its_own_base(Game::Poe2, "Jewels", "Emerald", "increased Spirit", "maximum Life", cx) }

/// Right after the app starts, what can't drop is still being read: the only one that can is taken then, and searched as
/// the check was opened. One of several is still yours to pick.
fn the_first_check_waits_for_the_rules(base: &str, class: &str, one: Option<&str>, open_as: Option<fn(&mut crate::Panel, &mut gpui::Context<crate::Panel>)>, cx: &mut TestAppContext) {
    let asked = Arc::new(AtomicU32::new(0));
    let count = asked.clone();
    let text = format!("Item Class: {class}\r\nRarity: Unique\r\n{base}\r\n--------\r\nItem Level: 80\r\n--------\r\nUnidentified\r\n");
    let mut o = open(Game::Poe2, &text, Arc::new(move |r| { count.fetch_add(r.path.contains("/search/") as u32, Ordering::SeqCst); json(200, json!({ "id": "Q", "total": 0, "result": [] })) }), move |p, cx| {
        assert!(p.kit.ruled_out.get().is_none());
        let mut p = p.with_unid(cx);
        assert!(p.asks_which());
        if let Some(ask) = open_as { ask(&mut p, cx) }
        p
    }, cx);
    o.until("the rules", |p, _| p.kit.ruled_out.get().is_some());
    o.cx.run_until_parked();
    assert_eq!(o.panel.read_with(o.cx, |p, _| (!p.asks_which()).then(|| p.given_name())).as_deref(), one);
    if open_as.is_some() && one.is_some() {
        o.until("its search", |p, _| p.listings.is_some());
        let end = Instant::now() + Duration::from_secs(20);
        while asked.load(Ordering::SeqCst) == 0 { assert!(Instant::now() < end, "never searched"); std::thread::sleep(Duration::from_millis(3)) }
        o.cx.run_until_parked();
        assert_eq!(asked.load(Ordering::SeqCst), 1);
    } else { assert!(o.panel.read_with(o.cx, |p, _| p.listings.is_none())) }
}
#[gpui::test]
fn the_first_check_waits_for_the_rules_poe2(cx: &mut TestAppContext) {
    the_first_check_waits_for_the_rules("Chain Tiara", "Helmets", Some("Sandstorm Visage"), Some(|p, cx| p.search(false, false, cx)), cx);
    the_first_check_waits_for_the_rules("Chain Tiara", "Helmets", Some("Sandstorm Visage"), Some(|p, cx| p.begin_for(true, cx)), cx);
    the_first_check_waits_for_the_rules("Chain Tiara", "Helmets", Some("Sandstorm Visage"), None, cx);
    the_first_check_waits_for_the_rules("Heavy Belt", "Belts", None, Some(|p, cx| p.begin_for(true, cx)), cx);
}
