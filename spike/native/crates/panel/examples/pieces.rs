//! Pictures of the price check's pickers, tier tables, slow trade site, save box,
//! 24 h chart and best match, in both games: `pieces <out folder> [part of a name]`.
//! Nothing goes online. `LOOK_SET="woke.textScale=150 woke.density=compact"` draws them in another look.
use gpui::*;
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use woke_core::{Game, GameData, parse};
use woke_net::http::{Headers, Request, Response, Transport};
use woke_net::prices::history::History;
use woke_net::prices::store::Prices;
use woke_net::prices::unid::UnidPrices;
use woke_net::{Client, ClientOptions};
use woke_panel::ninja::{About, InstantCard, Span};
use woke_panel::related::{FilterTier, Folds, Side};
use woke_panel::{Kit, Market, Panel, Sources};
use woke_price::actions::Tiers;
use woke_price::filters::{Check, Options, create_presets};
use woke_price::tables::Tables;
use woke_ui::theme::*;

#[derive(Clone, Copy, PartialEq)]
enum Site { Sells, Silent }
struct Saved { fixtures: PathBuf, site: Site }
impl Transport for Saved {
    fn send(&self, req: &Request) -> Result<Response, String> {
        let headers = Headers::new([("X-Rate-Limit-Rules", "Ip"), ("X-Rate-Limit-Ip", "100:10:60"), ("X-Rate-Limit-Ip-State", "1:10:0")]);
        let ok = |v: Value| Ok(Response { status: 200, headers: headers.clone(), body: v.to_string().into_bytes() });
        if req.host.contains("pathofexile.com") {
            if self.site == Site::Silent { std::thread::sleep(Duration::from_secs(60)) }
            if req.path.contains("/search/") { return ok(json!({ "id": "Q", "total": 12, "result": (0..12).map(|i| format!("row{i}")).collect::<Vec<_>>() })) }
            let Some(ids) = req.path.split("/fetch/").nth(1) else { return ok(json!({})) };
            let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs() as i64;
            return ok(json!({ "result": ids.split('?').next().unwrap().split(',').map(|id| {
                let i: i64 = id[3..].parse().unwrap();
                let s = now - i * i * 1800 - 60;
                let (y, m, d) = woke_net::js::civil_from_days(s.div_euclid(86_400));
                json!({ "id": id, "item": { "ilvl": 84, "identified": true }, "listing": {
                    "indexed": format!("{y}-{m:02}-{d:02}T{:02}:{:02}:00Z", s / 3600 % 24, s / 60 % 60), "price": { "type": "~price", "amount": i + 1, "currency": "divine" },
                    "account": { "name": format!("seller{i}#1234"), "lastCharacterName": format!("Seller{i}"), "online": {} }, "whisper": "@x hi" } })
            }).collect::<Vec<_>>() }));
        }
        let file = if req.path.contains("/dense/overviews") { Some("http/poe.ninja/poe1/api/economy/current/dense/overviews.json".to_owned()) }
            else if req.path.starts_with("/poe2") && !req.path.contains("/details") { req.path.split("type=").nth(1).and_then(|k| k.split('&').next()).map(|k| format!("poe2-ninja/{k}.json")) } else { None };
        // Lineage gems and what opens a boss, from the prices another test reads.
        if let Some(ns) = [("type=LineageSupportGems", "GEM "), ("type=Fragments", "ITEM ")].iter().find(|(t, _)| req.path.starts_with("/poe2") && req.path.contains(t)).map(|k| k.1) {
            let all: Value = serde_json::from_slice(&std::fs::read(self.fixtures.join("price-readers/poe2.json")).unwrap()).unwrap();
            let rows: Vec<(&str, f64)> = all.as_object().unwrap().iter().filter_map(|(k, v)| Some((k.strip_prefix(ns)?, v.as_f64().or(v["tip"].as_f64())?))).filter(|(n, _)| ns == "GEM " || n.ends_with(" Fragment")).collect();
            return ok(json!({ "core": { "items": [], "rates": { "chaos": 14.05, "exalted": 404.3 }, "primary": "divine" }, "items": rows.iter().map(|(n, _)| json!({ "id": n, "name": n })).collect::<Vec<_>>(),
                "lines": rows.iter().map(|(n, c)| json!({ "id": n, "primaryValue": c / 14.05 })).collect::<Vec<_>>() }));
        }
        match file.and_then(|f| std::fs::read(self.fixtures.join(f)).ok()) {
            Some(body) => Ok(Response { status: 200, headers, body }),
            None => Ok(Response { status: 404, ..Default::default() }),
        }
    }
}

struct Bare(Option<AnyView>, f32);
impl Render for Bare {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().bg(woke_ui::look::Look::behind(0x30363c)).text_color(FG).font_family("Inter").child(div().h_full().w(px(self.1)).children(self.0.clone().map(|v| woke_ui::look::check(1., v))))
    }
}

const WARRANT: &str = "Item Class: Mercenary Warrants\nRarity: Normal\nMercenary Warrant\n--------\nMercenary Level: 84\nBuild: Bastion\n--------\nShield Crush\nGreater Pulverise\nGreater Fortify\nBrutality\nFaster Attacks\n--------\nDetermination\n--------\nDash";

struct Pushed(AnyView);
impl Render for Pushed {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement { div().size_full().flex().justify_end().child(div().w(px(460.)).child(self.0.clone())) }
}

/// The window with the list that stands beside it.
struct Pair(AnyView, AnyView);
impl Render for Pair {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().flex().child(div().flex_none().h_full().w(px(woke_panel::WIDTH)).child(self.0.clone())).child(div().flex_1().child(self.1.clone()))
    }
}
/// A step of the loot filter: the app draws its label with the filter's own look, here a plain one stands in.
fn step() -> FilterTier {
    let draw = |words: SharedString, scale: f32, _: bool| div().px(px(6.)).py(px(1.)).border_1().border_color(rgb(0xaf6025)).bg(rgb(0x1a1008)).text_color(rgb(0xaf6025)).text_size(px(12. * scale)).child(words).into_any_element();
    FilterTier { short: "Decent".into(), place: "Loot \u{203a} Uniques, Decent".into(), hidden: false, safety: false, goes: true, draw: std::rc::Rc::new(draw) }
}

/// `steps`: what a player would do. `mouse` rests there at the end.
struct Shot { name: &'static str, game: Game, item: String, site: Site, steps: &'static [&'static str], wait: u64, mouse: Option<(f32, f32)>, size: (f32, f32), card: bool }

fn shots(read: &dyn Fn(&str) -> String) -> Vec<Shot> {
    let unid = |class: &str, base: &str| format!("Item Class: {class}\nRarity: Unique\n{base}\n--------\nItem Level: 84\n--------\nUnidentified");
    let mut all = vec![];
    let mut add = |name, game, item: String, steps, wait| all.push(Shot { name, game, item, site: Site::Sells, steps, wait, mouse: None, size: (woke_panel::WIDTH, 900.), card: false });
    use Game::{Poe1, Poe2};
    add("poe1-picker-ring", Poe1, read("pickers/poe1/thread-of-hope.txt"), &[], 900);
    add("poe1-picker-megalomaniac", Poe1, read("pickers/poe1/megalomaniac.txt"), &["pick-type=heavy hitter"], 900);
    add("poe1-picker-cluster", Poe1, read("pickers/poe1/cluster-large-fire.txt"), &["pick=Master of Fire", "pick=Burning Bright"], 900);
    add("poe1-picker-keystone", Poe1, read("pickers/poe1/impossible-escape.txt"), &["pick-type=a"], 900);
    add("poe1-picker-forbidden", Poe1, read("items/unique-forbidden-flame-unnatural-strength.txt"), &["pick-type=en"], 900);
    add("poe1-mageblood", Poe1, read("items/unique-mageblood-4-flasks.txt"), &["legacies"], 900);
    add("poe2-picker-megalomaniac", Poe2, read("pickers/poe2/megalomaniac.txt"), &["pick-type=a"], 900);
    add("poe2-picker-kulemak", Poe2, read("pickers/poe2/grip-of-kulemak.txt"), &[], 900);
    add("poe2-picker-from-nothing", Poe2, read("pickers/poe2/from-nothing.txt"), &["pick-type=a"], 900);
    add("poe1-tiers", Poe1, read("items/rare-body-armour-tiers.txt"), &[], 900);
    add("poe2-tiers", Poe2, read("poe2/RareRingResLife.txt"), &[], 900);
    add("poe1-save", Poe1, read("items/rare-ring.txt"), &["save", "save-new=Rings to flip"], 900);
    add("poe1-save-replace", Poe1, read("items/rare-ring.txt"), &["save", "save-list"], 900);
    add("poe2-save", Poe2, read("poe2/RareRingResLife.txt"), &["save", "save-new=Rings to flip"], 900);
    add("poe1-24h", Poe1, read("items/unique-will-of-uul-netol.txt"), &["chart"], 900);
    add("poe2-24h", Poe2, read("poe2/UniqueMageblood.txt"), &["chart"], 900);
    add("poe1-24h-card", Poe1, read("items/currency-divine.txt"), &[], 900);
    // The mouse on a point of the card's line.
    let orb = |name: &str| format!("Item Class: Stackable Currency\r\nRarity: Currency\r\n{name}\r\n--------\r\nStack Size: 13/20\r\n--------\r\nx");
    add("poe1-point-card", Poe1, orb("Orb of Annulment"), &[], 900);
    add("poe2-point-card", Poe2, orb("Exalted Orb"), &[], 900);
    add("poe2-edge-point-card", Poe2, orb("Exalted Orb"), &[], 900);
    add("poe1-3d-card", Poe1, orb("Chaos Orb"), &[], 900);
    add("poe2-7d-card", Poe2, orb("Exalted Orb"), &[], 900);
    add("poe1-best-match", Poe1, unid("Jewels", "Crimson Jewel"), &[], 900);
    add("poe2-best-match", Poe2, unid("Belts", "Heavy Belt"), &[], 900);
    add("poe1-slow", Poe1, read("items/rare-body-armour-es.txt"), &["search"], 6500);
    add("poe2-slow", Poe2, read("poe2/RareRingResLife.txt"), &["search"], 6500);
    add("poe1-no-answer", Poe1, read("items/rare-body-armour-es.txt"), &["search"], 12_000);
    add("poe2-no-answer", Poe2, read("poe2/RareRingResLife.txt"), &["search"], 12_000);
    add("poe1-listed", Poe1, read("items/rare-ring.txt"), &["search"], 1500);
    add("poe1-listed-set", Poe1, read("items/rare-ring.txt"), &["search", "listed-pick=1", "listed-type=2", "listed-save"], 1500);
    add("poe2-listed", Poe2, read("poe2/RareRingResLife.txt"), &["search"], 1500);
    // The first of each pair fills the log the second one shows.
    for (game, first, then, path) in [(Poe1, "poe1-checks-first", "poe1-checks", "items/unique-will-of-uul-netol.txt"), (Poe2, "poe2-checks-first", "poe2-checks", "poe2/UniqueMageblood.txt")] {
        add(first, game, read(path), &["search"], 4000);
        add(then, game, read(path), &["search", "my-checks"], 1500);
    }
    add("poe1-menu", Poe1, read("items/rare-body-armour-tiers.txt"), &["menu=Life"], 900);
    add("poe2-menu", Poe2, read("poe2/HighDamageRareItem.txt"), &["menu=Damage"], 900);
    add("poe1-groups", Poe1, read("items/rare-body-armour-tiers.txt"), &["add=maximum life", "group=Count", "add=fire res", "type=cold res"], 900);
    add("poe1-map", Poe1, read("items/map-rare-t16-330.txt"), &["search"], 1500);
    add("poe1-map-nightmare", Poe1, read("items/map-nightmare-330.txt"), &[], 900);
    add("poe1-map-valdo", Poe1, read("items/map-valdo.txt"), &[], 900);
    add("poe1-temple", Poe1, read("items/chronicle-atzoatl.txt"), &[], 900);
    let jewel = || read("items/rare-cluster-large.txt");
    add("poe1-cluster-notables", Poe1, read("pickers/poe1/cluster-large-fire.txt"), &[], 900);
    add("poe1-cluster-title", Poe1, jewel(), &["cluster"], 900);
    add("poe1-cluster-typed", Poe1, jewel(), &["cluster=minion"], 900);
    add("poe1-cluster-picked", Poe1, jewel(), &["cluster=critical", "cluster-take"], 900);
    add("poe1-magic-menu", Poe1, read("items/magic-ring.txt"), &["scope", "magic-menu"], 900);
    add("poe2-magic-menu", Poe2, read("poe2/MagicRingLifeCast.txt"), &["scope", "magic-menu"], 900);
    add("poe1-magic-pin", Poe1, read("items/magic-ring.txt"), &["scope"], 900);
    add("poe2-magic-pin", Poe2, read("poe2/MagicRingLifeCast.txt"), &["scope"], 900);
    add("poe1-rolled-dropped", Poe1, "NAME::Impresence".into(), &[], 900);
    add("poe1-rolled-clicked", Poe1, "NAME::Impresence".into(), &["unid-chip"], 1200);
    add("poe2-rolled-dropped", Poe2, "NAME::Mageblood".into(), &[], 900);
    add("poe2-rolled-clicked", Poe2, "NAME::Mageblood".into(), &["unid-chip"], 1200);
    add("poe1-runes-gem", Poe1, WARRANT.into(), &[], 900);
    add("poe1-warrant-open", Poe1, WARRANT.into(), &["click=Shield Crush", "click=Faster Attacks", "fold=Not"], 900);
    add("poe2-runes", Poe2, read("poe2/HighDamageRareItem.txt"), &["hidden"], 900);
    add("poe1-side-step", Poe1, read("items/unique-carcass-jack-6l.txt"), &[], 1500);
    let fragment = "Item Class: Stackable Currency\nRarity: Currency\nWeathered Crisis Fragment\n--------\nStack Size: 1/10";
    for n in ["poe2-side-step-fragment", "poe2-side-step-fragment-why"] { add(n, Poe2, fragment.into(), &[], 1500) }
    for n in ["poe2-side-step-lineage", "poe2-side-step-lineage-tip"] { add(n, Poe2, read("poe2/LineageSupportGem.txt").replace("Ahn's Citadel", "Kaom's Madness"), &[], 1500) }
    add("poe1-side-step-open", Poe1, read("items/unique-carcass-jack-6l.txt"), &[], 1500);
    for s in &mut all {
        if s.name.contains("runes") {
            let at = std::env::var("WOKE_MOUSE").ok().and_then(|v| { let (x, y) = v.split_once(',')?; Some((x.parse().ok()?, y.parse().ok()?)) });
            (s.mouse, s.size) = (at.or(Some(if s.game == Poe1 { (250., 152.) } else { (415., 188.) })), (980., 900.));
        }
        if s.name.contains("side-step") { s.size = (822., 900.) }
        match s.name { "poe2-side-step-fragment-why" => s.mouse = Some((614., 545.)), "poe2-side-step-lineage-tip" => s.mouse = Some((638., 109.)), _ => {} }
        if s.name.contains("slow") || s.name.contains("no-answer") { s.site = Site::Silent }
        if s.name.ends_with("card") { (s.card, s.size) = (true, (460., 420.)) }
        if s.name.ends_with("point-card") { (s.mouse, s.size) = (Some((if s.name.contains("edge") { 700. } else { 200. }, 228.)), (980., 420.)) }
        if s.name.ends_with("tiers") {
            // `at=x,y` moves it for a new item or look.
            let at = std::env::var("WOKE_MOUSE").ok().and_then(|v| { let (x, y) = v.split_once(',')?; Some((x.parse().ok()?, y.parse().ok()?)) });
            (s.mouse, s.size) = (Some(at.unwrap_or(if s.game == Poe1 { (41., 389.) } else { (41., 257.) })), (980., 900.));
        }
    }
    all
}

/// Prices of the last days as the app would have saved them: a slow climb with a gap.
fn saved_day(q: Value) -> Option<Value> {
    let span = q["span"].as_f64()?;
    let n = (span / 1_800_000.) as usize;
    let end = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as f64;
    let times: Vec<f64> = (0..n).map(|i| end - (n - i) as f64 * 1_800_000.).collect();
    let mut prices: Vec<Value> = (0..n).map(|i| json!(9000. + 65. * i as f64 + if i % 7 < 3 { -300. } else { 0. })).collect();
    prices[8..20].fill(Value::Null);
    let of = q["names"][0].as_str()?;
    let rows: serde_json::Map<String, Value> = ["", "Organic Ring", "Utility Belt"].iter().map(|v| (format!("{of}\0{v}"), json!(prices))).collect();
    Some(json!({ "times": times, "rows": rows }))
}

fn with_files(p: Panel, docs: Option<woke_panel::docs::Shelf>) -> Panel { match docs { Some(d) => p.with_docs(d, true), None => p } }
static CHECKS: std::sync::Mutex<Value> = std::sync::Mutex::new(Value::Null);
/// Net worth's files, with this item for sale twice.
fn for_sale(text: &str, poe2: bool) -> woke_panel::docs::Shelf {
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    let at = lines.iter().position(|l| l.starts_with("Rarity:")).unwrap();
    let (name, base) = (lines[at + 1], lines[at + 2]);
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as u64;
    let row = |id: &str, amount: u32, x: u32| json!({ "id": id, "at": now - 7_200_000, "name": name, "typeLine": base, "baseType": base, "frameType": 2, "icon": "", "stack": 1, "price": { "amount": amount, "currency": "divine" }, "tab": { "name": "Shop", "x": x, "y": 4 } });
    let dir = if poe2 { "net-worth-poe2" } else { "net-worth" };
    let pending = json!({ "league": "Standard", "readAt": now - 600_000, "listings": [row("a", 9, 1), row("b", 12, 5)], "firstSeen": { "a": now - 7_200_000, "b": now - 7_200_000 } });
    let files = std::sync::Mutex::new(std::collections::HashMap::from([(format!("{dir}/Standard-pending"), pending)]));
    Arc::new(move |op, args| {
        let at = format!("{}/{}", args["collection"].as_str().unwrap_or(""), args["key"].as_str().unwrap_or(""));
        match op {
            "doc-get" | "doc-get-strict" if at == "price-log/checks" => Some(CHECKS.lock().unwrap().clone()),
            "doc-get" | "doc-get-strict" => Some(files.lock().unwrap().get(&at).cloned().unwrap_or_default()),
            "doc-put" if at == "price-log/checks" => {
                // As if this search had been checked five times over the last days.
                let last = args["value"].as_array().unwrap().last().unwrap().clone();
                *CHECKS.lock().unwrap() = (0..5).map(|i| { let mut e = last.clone(); e["ts"] = json!(now - (5 - i) * 90_000_000); e["fair"] = json!(last["fair"].as_f64().unwrap() * [0.8, 0.9, 0.86, 1.1, 1.][i as usize]); e }).collect();
                Some(json!(true))
            }
            "doc-put" => { files.lock().unwrap().insert(at, args["value"].clone()); Some(json!(true)) }
            "trade-history" => Some(json!({ "sales": [] })),
            _ => Some(json!({ "off": true })),
        }
    })
}

/// The last name on the list is the one the picture shows.
fn look(q: Value) -> Value {
    let names: Vec<&str> = q["candidates"].as_array().unwrap().iter().filter_map(|c| c["name"].as_str()).collect();
    json!({ "ranked": names.iter().rev().enumerate().map(|(i, n)| json!({ "name": n, "score": 0.95 - 0.1 * i as f64 })).collect::<Vec<_>>(), "sure": true })
}

/// Windows: a hidden window, as the app draws it.
#[cfg(not(target_os = "linux"))]
fn run(go: impl FnOnce(&mut App) + 'static) { gpui_platform::application().run(go) }
/// Linux: no display needed. Drawn by Vulkan (Mesa's software one will do).
#[cfg(target_os = "linux")]
fn run(go: impl FnOnce(&mut App) + 'static) {
    let text = Arc::new(gpui_renderer_wgpu::CosmicTextSystem::new("IBM Plex Sans"));
    let mut cx = HeadlessAppContext::with_platform(text, Arc::new(()), gpui_platform::current_headless_renderer);
    cx.allow_parking();
    cx.update(go);
    loop {
        cx.run_until_parked();
        // Threads that ask for prices and pictures don't follow this clock.
        std::thread::sleep(Duration::from_millis(10));
        cx.advance_clock(Duration::from_millis(10));
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (out, only) = (PathBuf::from(&args[1]), args.get(2).cloned().unwrap_or_default());
    std::fs::create_dir_all(&out).unwrap();
    let public = PathBuf::from(std::env::var_os("WOKE_NATIVE_DATA").expect("WOKE_NATIVE_DATA"));
    let assets = PathBuf::from(std::env::var_os("WOKE_NATIVE_ASSETS").expect("WOKE_NATIVE_ASSETS"));
    let fixtures = public.join("../../testing/fixtures");
    let kept = std::env::temp_dir().join(format!("woke-pieces-{}", std::process::id()));
    std::fs::create_dir_all(&kept).unwrap();
    woke_panel::item_tip::set_data_root(public.clone());
    woke_panel::set_moving(false);
    let folder = public.join("data");
    let kits: Vec<Arc<Kit>> = [Game::Poe1, Game::Poe2].into_iter().map(|game| {
        let kit = Arc::new(Kit::new(Arc::new(GameData::load(&public, game).unwrap()), Tables::load(&folder, game).unwrap(), &folder, &kept));
        kit.read_unid_rules();
        let _ = kit.tiers.set(Tiers::load(&folder, game).unwrap());
        kit
    }).collect();
    let icons = fixtures.join("icons");
    woke_ui::art::set_fetch(move |url| {
        // Pictures the fixtures lack, as the app would fetch them: WOKE_NATIVE_ART=<folder>.
        let at = url.split_once("poecdn.com/")?.1;
        std::fs::read(icons.join(at)).ok().or_else(|| std::fs::read(PathBuf::from(std::env::var_os("WOKE_NATIVE_ART")?).join(at.rsplit('/').next()?.split('?').next()?)).ok())
    });
    let list: Vec<Shot> = shots(&|name| std::fs::read_to_string(fixtures.join(name)).unwrap_or_else(|e| panic!("{name}: {e}"))).into_iter().filter(|s| s.name.contains(&only)).collect();
    run(move |cx| {
        woke_ui::init(assets.as_ref(), cx);
        woke_ui::look::set(woke_ui::look::Look::from_env(), cx);
        let opening = cx.open_window(WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds(point(px(0.), px(0.)), size(px(980.), px(900.))))),
            titlebar: None, focus: false, show: false, kind: WindowKind::PopUp, ..Default::default()
        }, |_, cx| cx.new(|_| Bare(None, woke_panel::WIDTH)));
        cx.spawn(async move |cx| {
            let win: AnyWindowHandle = opening.await.unwrap().into();
            for shot in &list {
                let kit = kits[usize::from(shot.game == Game::Poe2)].clone();
                let poe2 = shot.game == Game::Poe2;
                let client = Client::with(ClientOptions { poe2, ..Default::default() }, Box::new(Saved { fixtures: fixtures.clone(), site: shot.site }), Box::new(woke_net::client::SystemClock::default()));
                let prices = Prices::new(&client, kept.clone(), folder.clone(), || {});
                prices.play(&woke_settings::played::Played::new(if poe2 { woke_settings::Game::Poe2 } else { woke_settings::Game::Poe1 }, "Standard"));
                while prices.book().is_empty() { std::thread::sleep(Duration::from_millis(10)) }
                let sources = Sources { history: History::new(&client, &kept), unid: Arc::new(UnidPrices::new(&client, kept.clone(), || {})), chances: None, league_start: None, leagues: Arc::new(["Standard".into()]) };
                let market = Market { client, prices: Arc::new(prices) };
                let item = Arc::new(match shot.item.strip_prefix("NAME::") {
                    Some(name) => woke_panel::by_name::made(&kit.data, &kit.data.items_by_ref(woke_core::Namespace::Unique, name).unwrap()[0]).unwrap(),
                    None => parse(&kit.data, &shot.item).unwrap(),
                });
                let shelf = std::rc::Rc::new(std::cell::RefCell::new({
                    let mine = json!([{ "id": 1, "name": "Life ring, two resistances", "url": "https://www.pathofexile.com/trade/search/Standard/a", "category": "Leveling" }]);
                    json!({ "entries": mine, "poe2": { "entries": mine } })
                }));
                let docs = (shot.name.contains("listed") || shot.name.contains("checks")).then(|| for_sale(&shot.item, poe2));
                let panel = win.update(cx, |view, w, cx| {
                    w.resize(size(px(shot.size.0), px(shot.size.1)));
                    let stage = view.downcast::<Bare>().unwrap();
                    if shot.card {
                        let about = About { item, data: kit.data.clone(), market: market.clone(), league: "Standard".into(), unit: Default::default(), league_start: None, chances: None, own: Default::default(), unid: None };
                        // The sample's prices, moved to end at the item's own.
                        let book = market.prices.book();
                        let own = move |q: Value| {
                            let now = book.find(&woke_net::prices::book::Query::item(q["names"][0].as_str()?))?.row.chaos;
                            let mut all = saved_day(q)?;
                            for row in all["rows"].as_object_mut()?.values_mut() {
                                let last = row.as_array()?.last()?.as_f64()?;
                                for p in row.as_array_mut()? { if let Some(v) = p.as_f64() { *p = json!(v * now / last) } }
                                // The app was closed for some hours of today.
                                let n = row.as_array()?.len();
                                row.as_array_mut()?[n - 26..n - 12].fill(Value::Null);
                            }
                            Some(all)
                        };
                        let card = cx.new(|cx| { let mut c = InstantCard::new(about, if shot.name.contains("3d") { Span::ThreeDays } else if shot.name.contains("7d") { Span::Week } else { Span::Day }); c.load(cx); c.read_saved(Arc::new(own), cx); c });
                        stage.update(cx, |b, cx| { let card: AnyView = card.into();
                            // At the right edge of the window.
                            let card = if shot.name.contains("edge") { cx.new(|_| Pushed(card)).into() } else { card };
                            *b = Bare(Some(card), if shot.name.contains("edge") { 980. } else { 460. });
                            cx.notify()
                        });
                        return None;
                    }
                    let beside = shot.name.contains("side-step").then(|| {
                        let about = About { item: item.clone(), data: kit.data.clone(), market: market.clone(), league: "Standard".into(), unit: Default::default(), league_start: None, chances: None, own: Default::default(), unid: None };
                        std::fs::write(kept.join("side-folds.json"), json!({ "tier": shot.name.ends_with("open") }).to_string()).unwrap();
                        cx.new(|cx| Side::new(about, Arc::new(Folds::open(&kept)), false, cx))
                    });
                    let presets = create_presets(&kit.data, &kit.tables, &item, &Options::new("Standard")).unwrap();
                    let panel = cx.new(|cx| with_files(Panel::new(kit.clone(), Check { item, presets }, "Standard".into(), cx), docs)
                        .with_searches(std::rc::Rc::new(move |edit, _| { edit(&mut shelf.borrow_mut()); }), cx)
                        .with_saved(Arc::new(saved_day)).with_art(Arc::new(look)).with_unid(cx).with_market(market).with_prices(sources, cx));
                    let (all, wide): (AnyView, f32) = match beside {
                        Some(list) => {
                            let l = list.clone();
                            cx.spawn(async move |cx| { cx.background_executor().timer(Duration::from_millis(900)).await; let _ = cx.update(|cx| l.update(cx, |l, cx| l.set_filter_tier(Some(step()), cx))); }).detach();
                            (cx.new(|_| Pair(panel.clone().into(), list.into())).into(), shot.size.0)
                        }
                        None => (panel.clone().into(), woke_panel::WIDTH),
                    };
                    stage.update(cx, |b, cx| { *b = Bare(Some(all), wide); cx.notify() });
                    w.draw(cx).clear(cx);
                    Some(panel)
                }).unwrap();
                // The lists and prices come first, as they would for a player.
                cx.background_executor().timer(Duration::from_millis(700)).await;
                if let Some(panel) = &panel {
                    for step in shot.steps {
                        win.update(cx, |_, w, cx| { w.refresh(); w.draw(cx).clear(cx); panel.update(cx, |p, cx| p.show(step, w, cx)) }).unwrap();
                        cx.background_executor().timer(Duration::from_millis(60)).await;
                    }
                }
                cx.background_executor().timer(Duration::from_millis(shot.wait)).await;
                win.update(cx, |_, w, cx| { w.refresh(); w.draw(cx).clear(cx) }).unwrap();
                if let Some((x, y)) = shot.mouse {
                    win.update(cx, |_, w, cx| { w.dispatch_event(PlatformInput::MouseMove(MouseMoveEvent { position: point(px(x), px(y)), pressed_button: None, modifiers: Default::default() }), cx); }).unwrap();
                    cx.background_executor().timer(Duration::from_millis(1500)).await;
                }
                for _ in 0..2 {
                    win.update(cx, |_, w, cx| { w.refresh(); w.draw(cx).clear(cx) }).unwrap();
                    cx.background_executor().timer(Duration::from_millis(80)).await;
                }
                let img = win.update(cx, |_, w, _| w.render_to_image()).unwrap().unwrap();
                let file = out.join(format!("{}.png", shot.name));
                img.save(&file).unwrap();
                println!("{} {}x{}", file.display(), img.width(), img.height());
            }
            let _ = std::fs::remove_dir_all(&kept);
            // A silent site's requests are still asleep.
            std::process::exit(0);
        }).detach();
    });
}
