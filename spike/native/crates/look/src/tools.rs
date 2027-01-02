//! The tools' windows, in the frame the app gives them, with a made-up app around them.
use crate::Ask;
use gpui::*;
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock, Weak};
use woke_feature::{App as Around, Asked, Feature, Features, Handle, Played, Sound};
use woke_settings::Game;
use woke_window::{At, Body, Told, Windows};

const LEAGUE: &str = "Mirage";

/// The app: its settings are kept in memory, and what a tool asks it to do is only said.
/// What the app's files and its background answer.
type Answers = Box<dyn Fn(&str, &Value) -> Option<Value> + Send + Sync>;
struct Fake { settings: Mutex<Arc<Value>>, all: OnceLock<Weak<Features>>, public: PathBuf, answers: Answers }
impl Around for Fake {
    fn settings(&self) -> Arc<Value> { woke_base::lock(&self.settings).clone() }
    fn change(&self, f: &mut dyn FnMut(&mut Value)) {
        { let mut s = woke_base::lock(&self.settings); let mut v = (**s).clone(); f(&mut v); *s = Arc::new(v) }
        // As the app does, from another thread.
        let all = self.all.get().cloned();
        std::thread::spawn(move || if let Some(a) = all.and_then(|a| a.upgrade()) { a.settings(&|_| true) });
    }
    fn ask(&self, _: Option<Game>, op: &str, args: &Value) -> Asked { (self.answers)(op, args).map(|v| v.to_string()).ok_or_else(|| format!("{op}: not in the preview")) }
    /// What the game's log had before: `[line, when]` each.
    fn read_back(&self, _: &str, _: Option<i64>, _: u64, _: u64) -> Vec<(String, Option<i64>)> { (self.answers)("log-lines", &Value::Null).and_then(|v| serde_json::from_value(v).ok()).unwrap_or_default() }
    fn chat(&self, text: &str) -> u32 { println!("chat: {text}"); 0 }
    fn search_stash(&self, text: &str) { println!("stash search: {text}") }
    fn sound(&self, _: Sound) {}
    fn open(&self, kind: &str, to: Value) { println!("opens {kind} {to}") }
    fn link(&self, url: &str) { println!("link: {url}") }
    fn alert(&self, title: &str, body: &str) { println!("alert: {title}: {body}") }
    fn tell_page(&self, _: &str, _: Value) {}
    fn data_root(&self, _: Game) -> PathBuf { self.public.clone() }
    fn log(&self, line: &str) { println!("log: {line}") }
}
/// The price unit, as the app keeps it.
struct Unit(Arc<Fake>, bool);
impl woke_ui::parts::price::Units for Unit {
    fn now(&self) -> &'static str { woke_choices::unit(&self.0.settings(), self.1).coin(self.1) }
    fn poe2(&self) -> bool { self.1 }
    fn pick(&self, unit: &'static str, _: &mut App) { self.0.change(&mut |s| { woke_choices::keep_unit(s, self.1, woke_net::prices::units::PriceUnit::of_coin(unit)); }) }
}

struct Desk { all: Entity<Windows>, entry: Value, _features: Arc<Features> }
impl Render for Desk {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let all = self.all.read(cx);
        div().size_full().relative().children(all.open_ones().filter_map(|id| all.frame(id).cloned()).collect::<Vec<_>>())
    }
}
/// `base`: the player's settings but for the tool's own entry. `window`: makes the tool's window.
fn desk<F: Feature, B: Body>(ask: &Ask, base: Value, answers: Answers, feature: impl Fn() -> F + Send + Sync + 'static, ready: impl FnOnce(&Features), window: impl Fn(At, Handle<F>, &mut Window, &mut Context<B>) -> B + 'static, w: &mut Window, cx: &mut App) -> AnyView {
    let mut entry = B::first(ask.poe2);
    if !entry.is_object() { entry = json!({}) }
    for (k, v) in json!({ "wmId": 9001, "wmType": B::KIND, "wmWants": "show", "anchor": { "pos": "tl", "x": 2, "y": 2 } }).as_object().unwrap() { entry[k] = v.clone() }
    let mut settings = base;
    let widgets = settings["widgets"].as_array_mut().expect("widgets");
    widgets.retain(|x| x["wmType"] != B::KIND);
    widgets.push(entry.clone());
    let fake = Arc::new(Fake { settings: Mutex::new(Arc::new(settings)), all: OnceLock::new(), public: ask.public.clone(), answers });
    let all = Arc::new(Features::new(fake.clone(), Played::new(if ask.poe2 { Game::Poe2 } else { Game::Poe1 }, LEAGUE)));
    let _ = fake.all.set(Arc::downgrade(&all));
    let h = all.add(feature);
    all.settings(&|_| true);
    ready(&all);
    woke_ui::parts::price::set_units(Some(std::rc::Rc::new(Unit(fake, ask.poe2))));
    let poe2 = ask.poe2;
    let windows = cx.new(|_| { let mut a = Windows::new(poe2); a.add(move |at, w, cx| window(at, h.clone(), w, cx)); a });
    let desk = cx.new(|cx| {
        cx.observe(&windows, |_, _, cx| cx.notify()).detach();
        cx.subscribe_in(&windows, w, |s: &mut Desk, all, e: &Told, w, cx| match *e {
            Told::Kept(id) => { let mut entry = s.entry.take(); all.read(cx).keep(id, &mut entry, cx); s.entry = entry }
            // Closed, there would be nothing to look at.
            Told::Shut { .. } | Told::Away(_) => { let e = s.entry.clone(); all.update(cx, |a, cx| { a.open(&e, None, w, cx); }) }
            _ => {}
        }).detach();
        Desk { all: windows.clone(), entry: entry.clone(), _features: all }
    });
    windows.update(cx, |a, cx| { a.see(true, cx); a.open(&entry, None, w, cx) });
    desk.into()
}
#[allow(dead_code)]
fn plain() -> Value { json!({ "widgets": [], "woke": { "off": [] } }) }
#[allow(dead_code)]
fn nothing() -> Answers { Box::new(|_, _| None) }

/// So that a row that names an item has its tooltip.
#[cfg(any(feature = "map-mods", feature = "market", feature = "boss-runs", feature = "net-worth", feature = "trades"))]
fn items(ask: &Ask) { woke_ui::parts::item::set(Some(std::rc::Rc::new(woke_panel::Names { data: ask.data(), league: LEAGUE.into() }))) }

/// poe.ninja's rows of a real day, from the tests' own files.
#[cfg(any(feature = "market", feature = "boss-runs", feature = "net-worth", feature = "trades"))]
fn prices(ask: &Ask) -> Arc<woke_net::prices::book::PriceBook> {
    use woke_net::prices::poe2::{dense_block, exchange_rows, item_rows};
    let fixtures = ask.public.join("../../testing/fixtures");
    let json = |p: &str| -> Value { serde_json::from_slice(&std::fs::read(fixtures.join(p)).unwrap_or_else(|e| panic!("{p}: {e}"))).expect(p) };
    // The week behind a price, made of its name: always the same one.
    let week = |name: &str| -> Vec<Option<f64>> { let n = name.bytes().fold(7u32, |h, b| h.wrapping_mul(31).wrapping_add(b.into())); (0..7u32).map(|d| Some((f64::from(n % 19) - 8.) * f64::from(d) / 6. + f64::from((n >> (d * 3)) % 5))).collect() };
    let text = if ask.poe2 {
        let page = |n: &str| json(&format!("poe2-ninja/{n}.json"));
        let money = [("Currency", "Currency"), ("Runes", "Runes"), ("Verisium", "Forgemarks")].map(|(k, n)| dense_block(k, &exchange_rows(k, &page(n)).expect(n), |r| week(&r.name), false));
        let uniques = [("UniqueAccessory", "UniqueAccessories"), ("UniqueWeapon", "UniqueWeapons"), ("UniqueFlask", "UniqueFlasks")].map(|(k, n)| dense_block(k, &item_rows(k, &page(n)).expect(n), |r| week(&r.name), false));
        // Of the prices another test reads: lineage gems, and what opens a boss.
        let more = |ns: &str, kind: &str, wanted: &dyn Fn(&str) -> bool| {
            let all = json("price-readers/poe2.json");
            let lines: Vec<String> = all.as_object().expect("prices").iter().filter_map(|(k, v)| { let n = k.strip_prefix(ns)?.trim_start(); wanted(n).then_some(())?; Some(format!("{{\"name\":{},\"chaos\":{},\"graph\":{}}}", json!(n), v.as_f64().or(v["tip"].as_f64())?, json!(week(n)))) }).collect();
            format!("{{\"type\":\"{kind}\",\"lines\":[{}]}}", lines.join(","))
        };
        let opens = |n: &str| woke_net::boss2::opened_by(n).next().is_some();
        let more = [more("GEM", "LineageSupportGems", &|_| true), more("ITEM", "Fragments", &opens), more("UNIQUE", "UniqueArmours", &|_| true)];
        format!("[{}]", money.into_iter().chain(uniques).chain(more).collect::<Vec<_>>().join(","))
    } else {
        let mut kinds: std::collections::BTreeMap<String, Vec<String>> = Default::default();
        for i in json("drops/poe1-prices.json")["items"].as_array().expect("items") {
            let (kind, name, variant) = (i[0].as_str().unwrap(), i[1].as_str().unwrap(), i[2].as_str().unwrap());
            // Written by hand: the reader looks for its words in this order.
            let variant = if variant.is_empty() { String::new() } else { format!("\"variant\":{},", json!(variant)) };
            kinds.entry(kind.into()).or_default().push(format!("{{\"name\":{},{variant}\"chaos\":{},\"graph\":{}}}", json!(name), i[3], json!(week(name))));
        }
        format!("{{\"live\":true,\"overviews\":[{}]}}", kinds.iter().map(|(k, l)| format!("{{\"type\":\"{k}\",\"lines\":[{}]}}", l.join(","))).collect::<Vec<_>>().join(","))
    };
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as f64;
    Arc::new(woke_net::prices::book::PriceBook::read(text, LEAGUE, ask.poe2, now - 60_000.).expect("prices"))
}

#[cfg(feature = "map-mods")]
pub fn map_mods(ask: &Ask, w: &mut Window, cx: &mut App) -> AnyView {
    items(ask);
    desk(ask, plain(), nothing(), woke_map_mods::feature::MapMods::new, |_| {}, woke_map_mods::ui::MapModsWindow::new, w, cx)
}
#[cfg(feature = "market")]
pub fn market(ask: &Ask, w: &mut Window, cx: &mut App) -> AnyView {
    items(ask);
    let book = prices(ask);
    fn saved(op: &str, _: &Value) -> Option<Value> { Some(match op { "market-save" => Value::Null, "market-latest" | "market-daily-date" | "market-daily-item" => json!([]), _ => return None }) }
    // Made before the window, which looks back in what it saved.
    let past = std::rc::Rc::new(std::cell::OnceCell::new());
    let mine = past.clone();
    let ready = move |a: &Features| { let _ = past.set(a.add(woke_market::Recorder::default)); a.settings(&|_| true); a.prices(book) };
    desk(ask, plain(), Box::new(saved), woke_market::Market::default, ready, move |at, h, w, cx| woke_market::ui::MarketWindow::new(at, h, mine.get().expect("the saved prices").clone(), w, cx), w, cx)
}
#[cfg(feature = "boss-runs")]
pub fn boss_runs(ask: &Ask, w: &mut Window, cx: &mut App) -> AnyView {
    use woke_boss_runs::{feature::{BossRuns, Outside}, prices::Quote};
    struct Trade(PathBuf);
    impl Outside for Trade {
        fn uniques(&self) -> Option<Vec<u8>> { std::fs::read(self.0.join("data/poe2/uniques.json")).ok() }
        // One of each: fresh, old, too few, looked up just now, and never asked.
        fn quote(&self, _: &Played, name: &str) -> Option<Quote> {
            let ago = match name { "Mageblood" | "Prism of Belief" => 2., "Impossible Escape" | "Controlled Metamorphosis" => 14., _ => return None };
            Some(Quote { chaos: 2100., listings: 84., at: woke_base::time::now_ms() as f64 - ago * 3_600_000. })
        }
        fn too_few(&self, _: &Played, name: &str) -> Option<f64> { (name == "Morior Invictus").then(|| woke_base::time::now_ms() as f64 - 2. * 3_600_000.) }
        fn is_asked(&self, name: &str) -> bool { name == "Megalomaniac" }
        fn check(&self, _: &Played, _: &str) {}
        fn look_up(&self, _: &Played, _: &[String]) {}
        fn stop(&self) {}
        fn unid_page(&self, _: &Played, _: &str) -> Option<String> { None }
    }
    items(ask);
    let (book, public) = (prices(ask), ask.public.clone());
    desk(ask, plain(), nothing(), move || BossRuns::new(Arc::new(Trade(public.clone()))), move |a| a.prices(book), |at, h, w, cx| woke_boss_runs::ui::BossRunsWindow::new(h, at, w, cx), w, cx)
}
/// The settings of a new player, as today's app writes them.
#[cfg(feature = "settings")]
pub fn settings(ask: &Ask, w: &mut Window, cx: &mut App) -> AnyView {
    use std::io::BufRead;
    let file = ask.public.join(format!("../../spike/native/goldens/options/controls-{}.ndjson.gz", if ask.poe2 { "poe2" } else { "poe1" }));
    let file = flate2::read::GzDecoder::new(std::fs::File::open(&file).unwrap_or_else(|e| panic!("{}: {e}", file.display())));
    let first: Value = serde_json::from_str(&std::io::BufReader::new(file).lines().next().unwrap().unwrap()).unwrap();
    fn answers(op: &str, args: &Value) -> Option<Value> {
        Some(match op {
            "setup-prefs" => json!({ "stashReader": true, "poe2StashSync": true }),
            "looks" => json!({}),
            "setup-prefs-set" | "looks-set" => args.clone(),
            "path-stat" => json!({ "exists": true, "isDir": false }),
            "hotkey-failures" => json!({ "failed": [] }),
            "app-log" => json!("12:00 started\n12:01 all is well"),
            "setup-game-logs" => json!([]),
            "updater" => json!({ "state": "initial" }),
            "leagues-of" => if args["game"] == "poe2" { json!([{ "id": "Standard" }, { "id": "Forbidden Rites" }]) } else { json!([{ "id": "Standard" }, { "id": "Mirage" }]) },
            _ => return None,
        })
    }
    desk(ask, first["base"].clone(), Box::new(answers), woke_settings_window::feature::Options::new, |_| {}, woke_settings_window::ui::SettingsWindow::new, w, cx)
}

/// A stash that grew over three evenings.
#[cfg(feature = "net-worth")]
pub fn net_worth(ask: &Ask, w: &mut Window, cx: &mut App) -> AnyView {
    use std::sync::atomic::{AtomicI64, Ordering::SeqCst};
    use std::time::{Duration, Instant};
    use woke_net_worth::feature::{NetWorth, Outside};
    use woke_core::{GameData, data::Namespace};
    struct Rest { data: Arc<GameData>, public: PathBuf, now: Arc<AtomicI64> }
    impl Outside for Rest {
        fn data(&self, _: Game) -> Option<Arc<GameData>> { Some(self.data.clone()) }
        fn areas(&self) -> Option<woke_play::areas::Table> { woke_play::areas::Table::read(&std::fs::read(self.public.join("data/poe2/areas.json")).ok()?).ok() }
        fn client(&self, _: Game) -> Option<woke_net::client::Client> { None }
        fn unid(&self, _: &str, _: &str, _: Option<i64>) -> Option<f64> { None }
        fn now(&self) -> i64 { match self.now.load(SeqCst) { 0 => now(), at => at } }
    }
    fn now() -> i64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as i64 }
    // Name, how many at first, and how many more with each read.
    const ONE: [(&str, i64, i64); 9] = [("Divine Orb", 42, 3), ("Chaos Orb", 840, 23), ("Exalted Orb", 40, 1), ("Orb of Annulment", 22, 2), ("Ancient Orb", 41, 0), ("Sacred Orb", 3, 0), ("Ambush Scarab of Containment", 31, -1), ("The Doctor", 1, 0), ("Boundless Realms", 14, 1)];
    const TWO: [(&str, i64, i64); 6] = [("Divine Orb", 12, 1), ("Exalted Orb", 140, 9), ("Chaos Orb", 60, 4), ("Orb of Annulment", 9, 1), ("Vaal Orb", 33, 2), ("Regal Orb", 80, 5)];
    items(ask);
    let (book, data, poe2, at) = (prices(ask), ask.data(), ask.poe2, Arc::new(AtomicI64::new(0)));
    let stash = Arc::new(Mutex::new(Value::Null));
    let docs: Arc<Mutex<std::collections::HashMap<String, Value>>> = Default::default();
    let points: Arc<Mutex<Vec<Value>>> = Default::default();
    let read = { let data = data.clone(); move |k: i64, at: i64| {
        let art = |name: &str| [Namespace::Item, Namespace::DivinationCard].iter().find_map(|ns| data.items_by_ref(*ns, name)).map(|b| b[0].icon.clone()).unwrap_or_default();
        if poe2 {
            let items: Vec<Value> = TWO.iter().enumerate().map(|(i, (name, n, more))| json!({ "id": format!("i{i}"), "name": "", "typeLine": name, "baseType": name, "frameType": 5, "category": "currency", "icon": art(name), "stack": n + more * k, "tab": if i < 4 { "Money" } else { "Dump" }, "x": i, "y": 0, "ask": null, "indexed": at - 3_600_000, "readAt": at })).collect();
            return json!({ "league": LEAGUE, "readAt": at, "running": false, "phase": null, "progress": null, "waiting": 0, "unseen": 0, "error": null, "excluded": [], "nextSyncAt": null, "resumeAt": null, "readOnce": [], "items": items });
        }
        let items: Vec<Value> = ONE.iter().map(|(name, n, more)| json!({ "name": "", "typeLine": name, "baseType": name, "frame": if data.items_by_ref(Namespace::DivinationCard, name).is_some() { 6 } else { 5 }, "stack": n + more * k, "icon": art(name), "ilvl": 0 })).collect();
        json!({ "league": LEAGUE, "account": "me#1", "skipped": 0, "tabs": [{ "id": "t0", "name": "Money", "type": "CurrencyStash", "colour": null, "readAt": at, "items": items[..6] }, { "id": "t1", "name": "Dump", "type": "QuadStash", "colour": null, "readAt": at, "items": items[6..] }] })
    } };
    let answers = { let (stash, docs, points) = (stash.clone(), docs.clone(), points.clone()); move |op: &str, args: &Value| {
        let doc = || format!("{}/{}", args["collection"].as_str().unwrap_or(""), args["key"].as_str().unwrap_or(""));
        Some(match op {
            "doc-get" | "doc-get-strict" => woke_base::lock(&docs).get(&doc()).cloned().unwrap_or(Value::Null),
            "doc-put" => { woke_base::lock(&docs).insert(doc(), args["value"].clone()); json!(true) }
            "stash-cache" | "poe2-stash" => woke_base::lock(&stash).clone(),
            "stash-reader-config" => json!({ "running": false }),
            "market-daily-prices" => json!({ "dates": [], "rows": {} }),
            "trade-history" => json!({ "league": args["league"], "readAt": 1, "sales": [], "error": null }),
            "poe2-sync-exclusions" => json!({ "excluded": [], "options": [] }),
            "poe2-stash-history" => { let mut p = woke_base::lock(&points); if args["point"].is_object() { p.push(args["point"].clone()) } json!({ "version": 1, "points": *p }) }
            _ => return None,
        })
    } };
    let (clock, public) = (at.clone(), ask.public.clone());
    desk(ask, plain(), Box::new(answers), move || NetWorth::new(Arc::new(Rest { data: data.clone(), public: public.clone(), now: clock.clone() })), move |all| {
        all.prices(book);
        const HOUR: i64 = 3_600_000;
        for k in 0..9i64 {
            let when = now() - (2 - k / 3) * 24 * HOUR - (2 - k % 3) * HOUR / 2;
            at.store(when, SeqCst);
            let said = read(k, when);
            *woke_base::lock(&stash) = said.clone();
            if poe2 { all.told("poe2-stash", &said) } else { all.told("stash-reader", &json!({ "running": false, "progress": null, "league": LEAGUE, "account": "me#1", "lastReadAt": when, "waiting": 0, "error": null })) }
            // Each read counts before the next one comes; a view with fewer of them is still one to look at.
            let end = Instant::now() + Duration::from_secs(1);
            while Instant::now() < end && !(if poe2 { woke_base::lock(&points).len() as i64 > k } else { woke_base::lock(&docs).get(&format!("net-worth/{LEAGUE}-glance")).is_some_and(|g| g["at"] == when) }) { std::thread::sleep(Duration::from_millis(2)) }
        }
        at.store(0, SeqCst);
    }, |at, h, w, cx| woke_net_worth::ui::NetWorthWindow::new(at, h, None, w, cx), w, cx)
}

#[cfg(feature = "trades")]
#[path = "../../trades/tests/all/shop.rs"]
#[allow(dead_code)]
mod shop;
/// Three buyers of a ring listed for too little, a stack of divines, and a ring you buy.
#[cfg(feature = "trades")]
pub fn trades(ask: &Ask, w: &mut Window, cx: &mut App) -> AnyView {
    use woke_feature::log::Opened;
    use woke_trades::{feature::{Around, Trades}, ui::TradesWindow};
    items(ask);
    struct Rest { data: Arc<woke_core::GameData>, client: woke_net::Client }
    impl woke_trades::feature::Outside for Rest {
        fn data(&self, _: Game) -> Option<Arc<woke_core::GameData>> { Some(self.data.clone()) }
        fn client(&self, _: bool) -> Option<woke_net::Client> { Some(self.client.clone()) }
    }
    let shop = shop::Shop { poe2: ask.poe2, ..Default::default() };
    let rest = Arc::new(Rest { data: ask.data(), client: shop.client() });
    let ring = json!({ "id": "own", "name": "Storm Circle", "typeLine": "Iron Ring", "baseType": "Iron Ring", "frameType": 2, "icon": "", "price": { "amount": 15, "currency": shop.unit() }, "tab": { "name": "~b/o 15", "x": 0, "y": 15 }, "tip": shop::ring("own") });
    let now = woke_base::time::now_ms();
    let (poe2, unit) = (ask.poe2, shop.unit());
    let place = "stash tab \"~b/o 15\"; position: left 1, top 16";
    let asks = format!("Hi, I would like to buy your Storm Circle Iron Ring listed for 15 {unit} in {LEAGUE} ({place})");
    let lines = [format!("@From Tarnmoor: {asks}"), format!("@From Kessa_Bolt: {asks}"), format!("@From AToBong: {asks}"),
        format!("@From OrbHaulier: Hi, I'd like to buy your 10 Divine Orb for my 3950 {} in {LEAGUE}.", if poe2 { "Exalted Orb" } else { "Chaos Orb" }),
        format!("@To FrostLedger: Hi, I would like to buy your Dream Fragments Sapphire Ring listed for 8 {unit} in {LEAGUE} (stash tab \"Sell\"; position: left 4, top 2)")];
    // A little ahead of the clock: an age that counts seconds never comes to rest for a picture.
    let lines: Vec<Value> = lines.iter().enumerate().map(|(i, l)| { let at = now + 50_000 + i as i64 * 1000; json!([format!("2026/12/27 17:00:0{i} {at} cff94598 [INFO Client 21088] {l}"), at]) }).collect();
    let answers: Answers = Box::new(move |op, _| match op {
        "log-lines" => Some(json!(lines)),
        "offer-history-list" | "trades-list" => Some(json!([])),
        "doc-get" => Some(json!({ "league": LEAGUE, "readAt": now - 7_200_000, "listings": [ring] })),
        "doc-get-strict" => Some(Value::Null),
        "doc-put" => Some(json!(true)),
        _ => None,
    });
    let around = Around::new(now - 300_000);
    let prices = prices(ask);
    desk(ask, plain(), answers, move || Trades::new(around.clone()).with(rest.clone()), |all| {
        all.prices(prices);
        all.log_opened(Opened { path: "log".into(), poe2, id: 1, at: 10 });
    }, TradesWindow::new, w, cx)
}
