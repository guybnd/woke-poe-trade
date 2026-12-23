//! Draws the poe.ninja and bulk exchange parts off screen, from saved answers:
//! `prices <out folder> [part of a picture's name]`. Nothing goes online.
use gpui::*;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;
use woke_core::{Game, GameData, parse};
use woke_net::client::Clock;
use woke_net::http::{Headers, Request, Response, Transport};
use woke_net::prices::history::{ChartRange, History, Point as Reading};
use woke_net::prices::store::Prices;
use woke_net::prices::trust::CardChances;
use woke_net::prices::unid::UnidPrices;
use woke_net::prices::units::PriceUnit;
use woke_net::table::bulk::Side;
use woke_net::{Client, ClientOptions};
use woke_panel::bulk_table::{Ask, BulkTable};
use woke_panel::ninja::{About, InstantCard, Kept, NinjaMark, NinjaVerdict, Span, stack_value};
use woke_panel::rate_chip::{Fit, RateChip};
use woke_panel::{Kit, Market, Odd, Panel, Sources};
use woke_price::filters::{Check, Options, create_presets};
use woke_price::tables::Tables;
use woke_ui::theme::*;

const DAY: f64 = 86_400_000.;
/// When the saved Covens history was read.
const POE1_NOW: f64 = 1_796_320_800_000.; // 2026-12-03 18:00 UTC
const POE2_NOW: f64 = 1_796_666_400_000.; // 2026-12-07 18:00 UTC

/// As testing/e2e/merc-warrant.spec.ts writes one: the parser's format, not a copy from the game.
const WARRANT: &str = "Item Class: Mercenary Warrants\nRarity: Normal\nMercenary Warrant\n--------\nMercenary Level: 84\nBuild: Bastion\n--------\nShield Crush\nGreater Pulverise\nGreater Fortify\nBrutality\nFaster Attacks\n--------\nDetermination\n--------\nDash";

#[derive(Clone)]
struct StillClock(f64, Arc<AtomicU64>);
impl Clock for StillClock {
    fn now(&self) -> f64 { self.1.load(Ordering::SeqCst) as f64 }
    fn wall(&self) -> f64 { self.0 + self.now() }
    fn sleep(&self, ms: f64) {
        self.1.fetch_add(ms.ceil() as u64, Ordering::SeqCst);
        std::thread::yield_now();
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Site { Offers, Empty, Busy, Slow, SideFails, Saved, /** Trade searches find listings. */ Listed, /** The same, with half the allowance used. */ Half, /** Then refused. */ Locked }

fn iso(ts: f64) -> String {
    let s = (ts / 1000.) as i64;
    let (y, m, d) = woke_net::js::civil_from_days(s.div_euclid(86_400));
    format!("{y}-{m:02}-{d:02}T{:02}:{:02}:00Z", s / 3600 % 24, s / 60 % 60)
}

/// serde_json sorts keys; the price book reads poe.ninja's own order.
fn in_order(v: &Value) -> String {
    const FIRST: [&str; 6] = ["type", "name", "variant", "chaos", "graph", "lines"];
    match v {
        Value::Object(o) => {
            let mut keys: Vec<&String> = o.keys().collect();
            keys.sort_by_key(|k| FIRST.iter().position(|f| f == k).unwrap_or(9));
            format!("{{{}}}", keys.iter().map(|k| format!("{}:{}", json!(k), in_order(&o[*k]))).collect::<Vec<_>>().join(","))
        }
        Value::Array(a) => format!("[{}]", a.iter().map(in_order).collect::<Vec<_>>().join(",")),
        _ => v.to_string(),
    }
}

/// Answers from testing/fixtures; anything else is a 404.
struct Saved { fixtures: PathBuf, site: Site, now: f64 }
impl Saved {
    fn file(&self, path: &str) -> Option<Vec<u8>> { std::fs::read(self.fixtures.join(path)).ok() }

    /// Offers in the shape of the saved exchange answer, spread like a real market.
    fn offers(&self, have: &[String]) -> Value {
        // currency, asks, for, stock, minutes ago, status
        let rows: &[(&str, f64, f64, f64, f64, &str)] = &[
            ("chaos", 7., 1., 14., 12., ""), ("chaos", 7., 1., 60., 45., "afk"), ("chaos", 15., 2., 40., 200., ""), ("chaos", 8., 1., 5., 1500., ""),
            ("chaos", 8., 1., 140., 30., ""), ("chaos", 8., 1., 22., 4000., "afk"), ("chaos", 17., 2., 300., 90., ""), ("chaos", 9., 1., 1200., 11_000., ""),
            ("chaos", 10., 1., 35., 700., ""), ("chaos", 12., 1., 8., 20., ""), ("chaos", 400., 1., 3., 20., ""),
            ("divine", 1., 24., 240., 25., ""), ("divine", 1., 23., 92., 300., ""), ("divine", 2., 45., 450., 1600., "afk"), ("divine", 1., 20., 20., 50., ""),
            ("exalted", 1., 1., 60., 25., ""), ("exalted", 11., 10., 200., 90., ""), ("exalted", 6., 5., 45., 1700., "afk"),
        ];
        let result: serde_json::Map<String, Value> = rows.iter().filter(|r| have.iter().any(|h| h == r.0)).enumerate().map(|(i, r)| {
            let (id, at) = (format!("ex{i:02}"), iso(self.now - r.4 * 60_000.));
            (id.clone(), json!({ "id": id, "item": null, "listing": {
                "indexed": at, "account": { "name": format!("seller{i}#1234"), "lastCharacterName": format!("SellerChar{i}"), "online": if r.5 == "afk" { json!({ "status": "afk" }) } else { json!({}) } },
                "offers": [{ "exchange": { "currency": r.0, "amount": r.1, "whisper": format!("{{0}} {}", r.0) }, "item": { "currency": "x", "amount": r.2, "stock": r.3, "id": id, "whisper": "{0} Ambush Scarab of Containment" } }],
                "whisper": format!("@SellerChar{i} Hi, I'd like to buy your {{0}} for my {{1}} in Covens.")
            } }))
        }).collect();
        let total = if self.site == Site::SideFails { 400 } else { result.len() };
        json!({ "id": "Q", "total": total, "result": result })
    }

    fn body(&self, req: &Request) -> Option<Vec<u8>> {
        let path = req.path.as_str();
        let has = |t: &str| path.contains(t);
        if has("/search/") { return Some(json!({ "id": "S", "total": 1234, "result": (0..12).map(|i| format!("row{i}")).collect::<Vec<_>>() }).to_string().into_bytes()) }
        if has("/fetch/") {
            // price, coin, hours ago
            let rows = [(1.5, "divine", 0.2), (310., "chaos", 3.), (2., "divine", 30.), (355.5, "chaos", 200.), (2.25, "divine", 5.), (7., "exalted", 1.), (3., "divine", 60.), (3., "divine", 400.)];
            let made = |(i, (amount, coin, hours)): (usize, &(f64, &str, f64))| json!({ "id": format!("row{i}"), "listing": {
                "method": "psapi", "indexed": iso(self.now - hours * 3_600_000.), "whisper": format!("@Seller{i} Hi"), "account": { "name": format!("seller{i}#1234"), "lastCharacterName": format!("Seller{i}"), "online": {} },
                "price": { "type": "~price", "amount": amount, "currency": coin },
            }, "item": { "name": "Doom Shell", "typeLine": "Astral Plate", "baseType": "Astral Plate", "frameType": 2, "ilvl": 80 + i, "identified": true, "explicitMods": [format!("+{} to maximum Life", 90 + i)] } });
            return Some(json!({ "result": rows.iter().enumerate().map(made).collect::<Vec<_>>() }).to_string().into_bytes());
        }
        if let Some(body) = &req.body {
            let have: Vec<String> = serde_json::from_str::<Value>(body).ok()?["query"]["have"].as_array()?.iter().filter_map(|h| h.as_str().map(String::from)).collect();
            return match self.site {
                Site::Saved => self.file("http/www.pathofexile.com/api/trade/exchange/_any.post.json"),
                Site::Empty => Some(json!({ "id": "Q", "total": 0, "result": {} }).to_string().into_bytes()),
                _ => Some(self.offers(&have).to_string().into_bytes()),
            };
        }
        if has("/details?") {
            let id = path.split("&id=").nth(1)?;
            let league = if path.starts_with("/poe2") {
                if has("Aldur") { "poe2-runes-of-aldur" } else { "poe2-forbidden-rites" }
            } else if has("Allflame") { "allflame" } else { "covens" };
            return self.file(&format!("ninja-history/{league}-{id}.json"));
        }
        if has("/dense/overviews") {
            // The real feed names a unique's base; the stand-in file leaves it out.
            let text = String::from_utf8(self.file("http/poe.ninja/poe1/api/economy/current/dense/overviews.json")?).ok()?;
            let mut all: Value = serde_json::from_str(&text).ok()?;
            for line in all["itemOverviews"].as_array_mut()?.iter_mut().flat_map(|b| b["lines"].as_array_mut().unwrap()) {
                let (name, base, graph) = match line["name"].as_str() {
                    Some("Headhunter") => ("Headhunter", "Leather Belt", json!([0, -9.31, -17.08, -16.83, -19.56, -24.99, -29.36])),
                    Some("Watcher's Eye") => ("Watcher's Eye", "Prismatic Jewel", json!([0, 1, 3, 2, 4, 6, 8])),
                    _ => continue,
                };
                *line = json!({ "name": name, "variant": base, "chaos": line["chaos"], "graph": graph });
            }
            return Some(in_order(&all).into_bytes());
        }
        let kind = path.split("type=").nth(1)?.split('&').next()?;
        self.file(&format!("poe2-ninja/{kind}.json"))
    }
}
impl Transport for Saved {
    fn send(&self, req: &Request) -> Result<Response, String> {
        if let Some(body) = &req.body {
            if self.site == Site::SideFails && body.contains("[\"chaos\"]") { return Ok(Response { status: 500, ..Default::default() }) }
            if self.site == Site::Slow { std::thread::sleep(Duration::from_secs(4)) }
            if self.site == Site::Busy { return Ok(Response { status: 429, headers: Headers::new([("Retry-After", "42")]), body: b"{}".to_vec() }) }
        }
        let (rules, state) = match self.site {
            Site::Half | Site::Locked if req.path.contains("/search/") => ("15:60:60,60:300:1800", "3:60:0,31:300:0"),
            Site::Locked if req.path.contains("/fetch/") => return Ok(Response { status: 429, headers: Headers::new([("Retry-After", "130"), ("X-Rate-Limit-Rules", "Ip"), ("X-Rate-Limit-Ip", "12:4:10,16:12:300"), ("X-Rate-Limit-Ip-State", "4:4:0,17:12:130")]), body: b"{}".to_vec() }),
            _ => ("100:10:60", "1:10:0"),
        };
        let headers = [("X-Rate-Limit-Rules", "Ip"), ("X-Rate-Limit-Ip", rules), ("X-Rate-Limit-Ip-State", state)];
        Ok(match self.body(req) {
            Some(body) => Response { status: 200, headers: Headers::new(headers), body },
            None => Response { status: 404, ..Default::default() },
        })
    }
}

/// One game's data with its prices loaded.
struct Shop { data: Arc<GameData>, league: &'static str, fixtures: PathBuf, public: PathBuf, chances: Arc<CardChances>, now: f64, kept: PathBuf }
impl Shop {
    fn new(public: &Path, fixtures: &Path, kept: &Path, poe2: bool) -> Self {
        let game = if poe2 { Game::Poe2 } else { Game::Poe1 };
        let weights = std::fs::read_to_string(public.join("data/stacked-decks/pl-weights.json")).unwrap_or_else(|_| "{\"weights\":{}}".into());
        Shop {
            data: Arc::new(GameData::load(public, game).unwrap()), league: if poe2 { "Forbidden Rites" } else { "Covens" }, fixtures: fixtures.into(),
            public: public.into(), chances: Arc::new(CardChances::read(&weights).unwrap()), now: if poe2 { POE2_NOW } else { POE1_NOW }, kept: kept.into(),
        }
    }
    fn about(&self, site: Site, text: &str) -> About {
        About {
            item: Arc::new(parse(&self.data, text).unwrap_or_else(|_| panic!("can't read {text}"))), data: self.data.clone(), market: self.market(site),
            league: self.league.into(), unit: PriceUnit::default(), league_start: None, chances: Some(self.chances.clone()),
        }
    }
    fn market(&self, site: Site) -> Market {
        let clock = StillClock(self.now, Arc::default());
        let options = ClientOptions { poe2: self.data.is_poe2(), ..Default::default() };
        let client = Client::with(options, Box::new(Saved { fixtures: self.fixtures.clone(), site, now: self.now }), Box::new(clock));
        let prices = Prices::new(&client, self.kept.clone(), self.public.join("data"), || {});
        prices.set_league(Some(self.league), self.data.is_poe2());
        for _ in 0..200 {
            if !prices.book().is_empty() { break }
            std::thread::sleep(Duration::from_millis(20));
        }
        Market { client, prices: Arc::new(prices) }
    }
    fn item(&self, name: &str) -> String {
        std::fs::read_to_string(self.fixtures.join(format!("items/{name}.txt"))).unwrap()
    }
}

/// The window's inside, or bare ground for what floats beside it.
struct Stage { parts: Vec<Part>, inside: bool }
enum Part { View(AnyView), Window(AnyView), Wide(AnyView, f32), Stack(About, f64), Text(String) }
impl Render for Stage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let parts: Vec<AnyElement> = self.parts.iter().map(|p| match p {
            Part::View(v) => v.clone().into_any_element(),
            Part::Window(v) => div().w(px(woke_panel::WIDTH)).h_full().child(v.clone()).into_any_element(),
            Part::Wide(v, width) => div().w(px(*width)).h_full().child(v.clone()).into_any_element(),
            Part::Stack(a, n) => stack_value(a, *n).unwrap_or_else(|| div().child("no stack line").into_any_element()),
            Part::Text(t) => div().num(XS).text_color(FAINT).my(px(6.)).children(t.lines().map(|l| div().child(l.to_string()))).into_any_element(),
        }).collect();
        let ground = div().size_full().bg(rgb(0x30363c)).text_color(FG).font_family("Inter");
        if self.inside {
            ground.child(div().w(px(woke_panel::WIDTH)).h_full().overflow_hidden().bg(PANEL_SOLID).px(px(27.)).py(px(12.)).children(parts))
        } else {
            ground.p(px(20.)).flex().flex_wrap().items_start().content_start().gap(px(24.)).children(parts)
        }
    }
}

type Made = (Vec<Part>, bool);
struct Shot { name: &'static str, size: (f32, f32), wait: u64, make: Box<dyn Fn(&mut Window, &mut App) -> Made> }

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (out, only) = (PathBuf::from(&args[1]), args.get(2).cloned().unwrap_or_default());
    std::fs::create_dir_all(&out).unwrap();
    let public = PathBuf::from(std::env::var_os("WOKE_NATIVE_DATA").expect("WOKE_NATIVE_DATA"));
    let assets = PathBuf::from(std::env::var_os("WOKE_NATIVE_ASSETS").expect("WOKE_NATIVE_ASSETS"));
    let fixtures = public.join("../../testing/fixtures");
    let kept = out.join("kept");
    // Yesterday's answers would hide a change in what is asked.
    let _ = std::fs::remove_file(kept.join("ninja-daily.json"));
    std::fs::create_dir_all(&kept).unwrap();
    let one = Arc::new(Shop::new(&public, &fixtures, &kept, false));
    let two = Arc::new(Shop::new(&public, &fixtures, &kept, true));
    let shots = shots(one, two, kept);
    let full = size(px(1240.), px(800.));
    let icons = fixtures.join("icons");
    woke_ui::art::set_fetch(move |url| std::fs::read(icons.join(url.split_once("poecdn.com/")?.1)).ok());
    gpui_platform::application().run(move |cx| {
        woke_ui::init(assets.as_ref(), cx);
        let opening = cx.open_window(WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds(point(px(0.), px(0.)), full))),
            titlebar: None, focus: false, show: false, kind: WindowKind::PopUp, ..Default::default()
        }, |_, cx| cx.new(|_| Stage { parts: vec![], inside: true }));
        cx.spawn(async move |cx| {
            let win: AnyWindowHandle = opening.await.unwrap().into();
            for shot in shots.iter().filter(|s| s.name.contains(&only)) {
                let s = size(px(shot.size.0), px(shot.size.1));
                win.update(cx, |view, w, cx| {
                    w.resize(s);
                    let (parts, inside) = (shot.make)(w, cx);
                    view.downcast::<Stage>().unwrap().update(cx, |st, cx| { (st.parts, st.inside) = (parts, inside); cx.notify() });
                }).unwrap();
                // Twice: a hover card is placed by where its owner was drawn.
                for wait in [shot.wait, 60] {
                    cx.background_executor().timer(Duration::from_millis(wait)).await;
                    win.update(cx, |_, w, cx| { w.refresh(); w.draw(cx).clear(cx) }).unwrap();
                }
                let img = win.update(cx, |_, w, _| w.render_to_image()).unwrap().unwrap();
                let file = out.join(format!("{}.png", shot.name));
                img.save(&file).unwrap();
                println!("{} {}x{}", file.display(), img.width(), img.height());
            }
            cx.update(|cx| cx.quit());
        }).detach();
    });
}

fn shots(one: Arc<Shop>, two: Arc<Shop>, kept: PathBuf) -> Vec<Shot> {
    let mut all: Vec<Shot> = vec![];
    let mut add = |name, size, wait, make: Box<dyn Fn(&mut Window, &mut App) -> Made>| all.push(Shot { name, size, wait, make });

    // Instant cards: (picture, PoE 2, item)
    let own = |name: &str, stack: &str| format!("Item Class: Stackable Currency\r\nRarity: Currency\r\n{name}\r\n--------\r\nStack Size: {stack}\r\n--------\r\nx");
    let rune = "Item Class: Augment\r\nRarity: Currency\r\nBody Rune\r\n--------\r\nStack Size: 1/10".to_string();
    let cards: Vec<(&'static str, bool, String)> = vec![
        ("card-currency-stack", false, own("Orb of Annulment", "14/20")), ("card-divine", false, one.item("currency-divine")), ("card-chaos", false, one.item("currency-chaos")),
        ("card-div-card", false, one.item("card-the-doctor")), ("card-scarab", false, one.item("scarab-ambush-containment-329")), ("card-gem", false, one.item("gem-enlighten")),
        ("card-beast", false, one.item("beast-craicic-vassal")), ("card-no-price", false, one.item("card-the-calling")),
        ("card-poe2-currency", true, own("Orb of Alchemy", "12/20")), ("card-poe2-divine", true, own("Divine Orb", "3/10")), ("card-poe2-exalted", true, own("Exalted Orb", "20/20")), ("card-poe2-rune", true, rune.clone()),
    ];
    for (name, poe2, text) in cards {
        let shop = if poe2 { two.clone() } else { one.clone() };
        add(name, (820., 420.), 60, Box::new(move |_, cx| {
            let about = shop.about(Site::Empty, &text);
            println!("{name}: answers {}, {:?}", InstantCard::answers(&about), about.found().map(|f| (f.row.name, f.row.chaos)));
            (vec![Part::View(cx.new(|_| InstantCard::new(about, Span::Week, vec![])).into())], false)
        }));
    }

    // The held search's card and the stack line.
    let shop = (one.clone(), two.clone());
    add("held", (460., 780.), 60, Box::new(move |_, cx| {
        let (one, two) = &shop;
        let mut parts = vec![];
        for (shop, text, need) in [(one, own("Orb of Annulment", "14/20"), 14.), (one, one.item("card-the-doctor"), 2.), (one, one.item("currency-chaos"), 1.), (two, own("Orb of Alchemy", "12/20"), 12.), (two, own("Exalted Orb", "20/20"), 20.)] {
            let about = shop.about(Site::Empty, &text);
            parts.push(Part::View(cx.new(|_| NinjaVerdict::new(about.clone(), None, need, true)).into()));
            parts.push(Part::Stack(about, need));
        }
        (parts, true)
    }));
    let (shop, dir) = (one.clone(), kept.clone());
    add("held-unid", (460., 330.), 60, Box::new(move |_, cx| {
        let mut parts = vec![];
        for quoted in [false, true] {
            let mut about = shop.about(Site::Empty, &shop.item("unique-watchers-eye"));
            let mut item = (*about.item).clone();
            (item.is_unidentified, item.unique_base) = (true, Some(item.info.clone()));
            about.item = Arc::new(item);
            let store = dir.join(if quoted { "quoted" } else { "none" });
            std::fs::create_dir_all(&store).unwrap();
            if quoted {
                let quote = json!({ "Covens": { "Watcher's Eye": { "chaos": 45, "listings": 12, "ts": shop.now - 2. * 3_600_000. } } });
                std::fs::write(store.join("unid-prices.json"), quote.to_string()).unwrap();
            }
            let unid = Arc::new(UnidPrices::new(&about.market.client, store, || {}));
            unid.set_league(shop.data.clone(), shop.league, None, 180.);
            parts.push(Part::View(cx.new(|_| NinjaVerdict::new(about, Some(unid), 1., false)).into()));
        }
        (parts, true)
    }));

    // The mark and its chart.
    type Chart = (&'static str, bool, &'static str, Option<ChartRange>, Option<f32>, bool);
    let charts: [Chart; 7] = [
        ("chart-league", false, "unique-headhunter", Some(ChartRange::League), None, false), ("chart-league-hover", false, "card-the-doctor", Some(ChartRange::League), Some(0.5), false),
        ("chart-league-past-today", false, "card-the-doctor", Some(ChartRange::League), Some(0.97), false), ("chart-week", false, "unique-headhunter", Some(ChartRange::Week), Some(0.4), false),
        ("chart-day", false, "unique-headhunter", Some(ChartRange::Day), Some(0.7), true), ("chart-mine", false, "rare-ring", Some(ChartRange::Mine), None, true),
        ("chart-poe2", true, "Chaos Orb", Some(ChartRange::League), Some(0.6), false),
    ];
    for (name, poe2, item, range, hover, more) in charts {
        let (shop, kept) = (if poe2 { two.clone() } else { one.clone() }, kept.clone());
        let text = if poe2 { own(item, "4/20") } else { shop.item(item) };
        add(name, (820., 230.), 700, Box::new(move |_, cx| {
            let about = shop.about(Site::Empty, &text);
            let (now, chaos) = (shop.now, about.found().map_or(100., |f| f.row.chaos));
            let line = |n: usize, step: f64| (0..n).map(|i| Reading { ts: now - (n - 1 - i) as f64 * step, chaos: chaos * (1. + 0.06 * (i as f64 * 0.9).sin()) }).collect::<Vec<_>>();
            let saved = if more { Kept { day: line(40, 1_800_000.), mine: line(5, DAY * 1.3) } } else { Kept::default() };
            let mark = cx.new(|cx| NinjaMark::new(about.clone(), History::new(&about.market.client, &kept), saved, cx));
            let chart = mark.read(cx).chart();
            mark.update(cx, |m, cx| m.set_listings(about.near().map(|f| f.row.chaos * 1.4), true, cx));
            mark.update(cx, |m, cx| m.toggle(cx));
            chart.update(cx, |c, cx| { if let Some(r) = range { c.pick(r, cx) } c.point_at(hover, cx) });
            let said = mark.read(cx).hover_text(cx);
            (vec![Part::View(mark.into()), Part::View(chart.into()), Part::Text(said)], true)
        }));
    }
    let (shop, dir) = (one.clone(), kept.clone());
    add("mark-states", (460., 480.), 60, Box::new(move |_, cx| {
        let mut parts = vec![];
        for (item, times, fits) in [("unique-headhunter", 1.02, true), ("unique-headhunter", 0.6, true), ("unique-headhunter", 1., false), ("rare-ring", 1., true)] {
            let about = shop.about(Site::Empty, &shop.item(item));
            let mine = (0..4).map(|i| Reading { ts: shop.now - (3 - i) as f64 * DAY, chaos: 50. + i as f64 * 5. }).collect();
            let kept = if item == "rare-ring" { Kept { mine, ..Default::default() } } else { Kept::default() };
            let mark = cx.new(|cx| NinjaMark::new(about.clone(), History::new(&about.market.client, &dir), kept, cx));
            mark.update(cx, |m, cx| m.set_listings(about.near().map(|f| f.row.chaos * times), fits, cx));
            let said = mark.read(cx).hover_text(cx);
            parts.extend([Part::View(mark.into()), Part::Text(said)]);
        }
        (parts, true)
    }));

    // The bulk exchange.
    let scarab = one.item("scarab-ambush-containment-329").replace("3/20", "20/20");
    let ask = |tag: &str| Ask { tag: tag.into(), ..Default::default() };
    type Bulk = (&'static str, bool, String, Ask, Site, Option<Side>, u64, f32);
    let bulks: Vec<Bulk> = vec![
        ("bulk", false, scarab.clone(), ask("ambush-scarab-of-containment"), Site::Offers, Some(Side::Chaos), 500, 700.),
        ("bulk-divine-side", false, scarab.clone(), ask("ambush-scarab-of-containment"), Site::Offers, Some(Side::Divine), 500, 480.),
        ("bulk-saved-answer", false, one.item("currency-divine"), ask("divine"), Site::Saved, None, 500, 480.),
        ("bulk-side-fails", false, scarab.clone(), ask("ambush-scarab-of-containment"), Site::SideFails, Some(Side::Chaos), 500, 300.),
        ("bulk-loading", false, scarab.clone(), ask("ambush-scarab-of-containment"), Site::Slow, None, 60, 420.),
        ("bulk-busy", false, scarab.clone(), ask("ambush-scarab-of-containment"), Site::Busy, None, 500, 300.),
        ("bulk-empty", false, scarab, ask("ambush-scarab-of-containment"), Site::Empty, None, 500, 300.),
        ("bulk-map", false, one.item("map-rare-t16"), ask("map-16"), Site::Offers, Some(Side::Chaos), 500, 560.),
        ("bulk-poe2", true, own("Orb of Annulment", "10/20"), ask("annul"), Site::Offers, Some(Side::Exalt), 500, 480.),
    ];
    for (name, poe2, text, ask, site, side, wait, high) in bulks {
        let shop = if poe2 { two.clone() } else { one.clone() };
        add(name, (460., high), wait, Box::new(move |_, cx| {
            let about = shop.about(site, &text);
            let table = cx.new(|cx| BulkTable::new(about, ask.clone(), false, cx));
            if let Some(side) = side {
                let t = table.clone();
                cx.spawn(async move |cx| {
                    cx.background_executor().timer(Duration::from_millis(250)).await;
                    cx.update(|cx| {
                        t.update(cx, |t, cx| t.pick_side(side, cx));
                        println!("{name}: {:?}", t.read(cx).verdict().read(cx).detail());
                    });
                }).detach();
            }
            let verdict = table.read(cx).verdict();
            (vec![Part::View(verdict.into()), Part::View(table.into())], true)
        }));
    }

    // The whole window, with its price parts: (picture, PoE 2, item, answers, steps)
    type Whole = (&'static str, bool, String, Site, &'static [&'static str]);
    let whole: Vec<Whole> = vec![
        ("window-held", false, own("Orb of Annulment", "14/20"), Site::Offers, &[]),
        ("window-chaos", false, one.item("currency-chaos"), Site::Offers, &[]), ("window-retired", false, one.item("fragment-sacrifice-at-dawn"), Site::Offers, &[]),
        ("window-map", false, one.item("map-rare-t16"), Site::Offers, &["online"]), ("window-map-exchange", false, one.item("map-rare-t16"), Site::Offers, &["exchange"]),
        ("window-chart", false, one.item("card-the-doctor"), Site::Offers, &["chart"]),
        ("window-poe2-held", true, rune, Site::Offers, &["online"]), ("window-poe2-bulk", true, own("Orb of Annulment", "10/20"), Site::Offers, &[]),
    ];
    for (name, poe2, text, site, steps) in whole {
        let (shop, kept) = (if poe2 { two.clone() } else { one.clone() }, kept.clone());
        add(name, (500., 900.), 700, Box::new(move |w, cx| {
            let About { item, data, market, league, chances, .. } = shop.about(site, &text);
            let tables = Tables::load(&shop.public.join("data"), if poe2 { Game::Poe2 } else { Game::Poe1 }).unwrap();
            let presets = create_presets(&data, &tables, &item, &Options::new(&league)).unwrap();
            let kit = Arc::new(Kit::new(data, tables, &shop.public.join("data"), &kept.join("kit")));
            let sources = Sources {
                history: History::new(&market.client, &kept), unid: Arc::new(UnidPrices::new(&market.client, kept.join("none"), || {})), chances, league_start: None, leagues: Arc::from([league.clone(), "Standard".into(), "Hardcore".into()]),
            };
            let panel = cx.new(|cx| Panel::new(kit, Check { item, presets }, league, cx).with_market(market).with_prices(sources, cx));
            panel.update(cx, |p, cx| { p.begin(cx); for s in steps { p.show(s, w, cx) } });
            (vec![Part::Window(panel.into())], false)
        }));
    }

    // What is round a check, and checks that aren't one: (picture, PoE 2, item, answers, league, steps)
    type Framed = (&'static str, bool, String, Site, &'static str, &'static [&'static str]);
    let read = |path: &str| std::fs::read_to_string(one.fixtures.join(format!("{path}.txt"))).unwrap();
    let (armour, poe2_rare) = (one.item("rare-body-armour-tiers"), read("poe2/HighDamageRareItem"));
    let magic = "Item Class: Belts\r\nRarity: Magic\r\nStout Something of Nowhere\r\n--------\r\nItem Level: 80\r\n--------\r\n+20 to maximum Life\r\n";
    let shaped = "Item Class: Amulets\r\nRarity: Unique\r\nOnyx Amulet\r\n--------\r\nRequirements:\r\nLevel: 20\r\n--------\r\nItem Level: 85\r\n--------\r\n+12 to all Attributes (implicit)\r\n--------\r\nUnidentified\r\n";
    let framed: Vec<Framed> = vec![
        ("frame-wide", false, armour.clone(), Site::Listed, "Covens", &["wide", "search"]), ("frame-wide-poe2", true, poe2_rare.clone(), Site::Listed, "Forbidden Rites", &["wide", "search"]),
        ("frame-short", false, own("Orb of Annulment", "14/20"), Site::Offers, "Covens", &["moved"]),
        ("frame-look", false, armour.clone(), Site::Listed, "Covens", &["look"]), ("frame-look-poe2", true, poe2_rare.clone(), Site::Listed, "Forbidden Rites", &["look"]),
        ("frame-league", false, armour.clone(), Site::Listed, "Hardcore Covens of the Long Name", &["league"]), ("frame-league-poe2", true, poe2_rare.clone(), Site::Listed, "Conquerors of Wraeclast", &["league"]),
        ("frame-allowance", false, armour.clone(), Site::Half, "Covens", &["search", "allowance"]), ("frame-allowance-poe2", true, poe2_rare.clone(), Site::Locked, "Forbidden Rites", &["search", "allowance"]),
        ("frame-offer", false, armour.clone(), Site::Listed, "Standard", &["offer"]), ("frame-stale", true, poe2_rare.clone(), Site::Listed, "Forbidden Rites", &["stale"]),
        ("frame-failed", false, armour.clone(), Site::Listed, "", &["failed"]), ("frame-loading", true, poe2_rare.clone(), Site::Listed, "", &["loading"]),
        ("frame-tour-mods", false, armour.clone(), Site::Listed, "Covens", &["search", "tour"]), ("frame-tour-listings", false, armour, Site::Listed, "Covens", &["search", "tour", "later:next"]),
        ("frame-tour-ninja", true, own("Orb of Annulment", "10/20"), Site::Offers, "Forbidden Rites", &["tour"]),
        ("odd-quest", false, read("quest-items/baleful-gem"), Site::Empty, "Covens", &[]), ("odd-quest-poe2", true, read("quest-items/poe2-sacrificial-heart"), Site::Empty, "Forbidden Rites", &[]),
        ("odd-quest-none", false, "Item Class: Quest Items\r\nRarity: Quest\r\nBrand New Relic\r\n--------\r\n".into(), Site::Empty, "Covens", &[]),
        ("odd-quest-failed", true, read("quest-items/poe2-sacrificial-heart"), Site::Empty, "Forbidden Rites", &["later:failed-notes"]),
        ("odd-new-unique", false, read("items-new-league/unique"), Site::Listed, "Covens", &[]), ("odd-new-unique-poe2", true, read("items-new-league/unique"), Site::Listed, "Forbidden Rites", &[]),
        ("odd-new-gem", false, read("items-new-league/gem-transfigured"), Site::Listed, "Covens", &[]), ("odd-new-fails", false, read("items-new-league/unique"), Site::Busy, "Covens", &[]),
        ("odd-unknown", false, magic.into(), Site::Empty, "Covens", &[]), ("odd-unreadable", true, "Not an item at all\r\nJust some words\r\n".into(), Site::Empty, "Forbidden Rites", &[]),
        ("unid-pick", false, one.item("unique-mageblood-unid"), Site::Listed, "Covens", &[]), ("unid-taken", false, one.item("unique-mageblood-unid"), Site::Listed, "Covens", &["take", "list"]),
        ("unid-pick-poe2", true, read("poe2/UnidentifiedUnique"), Site::Listed, "Forbidden Rites", &[]), ("unid-taken-poe2", true, read("poe2/UnidentifiedUnique"), Site::Listed, "Forbidden Rites", &["take", "list"]),
        ("unid-influence", false, format!("{shaped}--------\r\nShaper Item\r\nElder Item\r\n"), Site::Listed, "Covens", &[]),
        ("warrant", false, WARRANT.into(), Site::Listed, "Covens", &[]),
    ];
    for (name, poe2, text, site, league, steps) in framed {
        let (shop, kept) = (if poe2 { two.clone() } else { one.clone() }, kept.clone());
        let width = if steps.contains(&"wide") { 640. } else { woke_panel::WIDTH };
        add(name, (width + 40., 900.), 900, Box::new(move |w, cx| {
            let market = shop.market(site);
            let tables = Tables::load(&shop.public.join("data"), if poe2 { Game::Poe2 } else { Game::Poe1 }).unwrap();
            let kit = Arc::new(Kit::new(shop.data.clone(), tables, &shop.public.join("data"), &kept.join(if poe2 { "kit2" } else { "kit" })));
            kit.read_unid_rules();
            let sources = Sources {
                history: History::new(&market.client, &kept), unid: Arc::new(UnidPrices::new(&market.client, kept.join("none"), || {})), chances: None, league_start: None, leagues: Arc::from([shop.league.into(), "Standard".into(), "Hardcore".into()]),
            };
            let item = parse(&shop.data, &text);
            println!("{name}: {:?}", item.as_ref().map(|i| i.info.name.clone()).map_err(|e| e.as_str()));
            let item = match item {
                Ok(item) if !league.is_empty() => item,
                other => {
                    let error = other.err().map(|e| e.as_str());
                    let odd = cx.new(|cx| Odd::new(kit, &text, error, league.into(), Some(market), Some(&sources), cx));
                    let o = odd.clone();
                    odd.update(cx, |o, cx| for s in steps.iter().filter(|s| !s.starts_with("later:")) { o.show(s, cx) });
                    cx.spawn(async move |cx| {
                        cx.background_executor().timer(Duration::from_millis(500)).await;
                        cx.update(|cx| o.update(cx, |o, cx| { println!("{name}: settled {}", o.settled()); for s in steps.iter().filter_map(|s| s.strip_prefix("later:")) { o.show(s, cx) } }));
                    }).detach();
                    return (vec![Part::Window(odd.into())], false);
                }
            };
            let presets = create_presets(&shop.data, &kit.tables, &item, &Options::new(league)).unwrap();
            let panel = cx.new(|cx| Panel::new(kit, Check { item: Arc::new(item), presets }, league.into(), cx).with_unid(cx).with_market(market).with_prices(sources, cx));
            panel.update(cx, |p, cx| { if !name.starts_with("unid") && name != "warrant" { p.begin(cx) } for s in steps.iter().filter(|s| !s.starts_with("later:")) { p.show(s, w, cx) } });
            let (p, win) = (panel.clone(), w.window_handle());
            cx.spawn(async move |cx| {
                cx.background_executor().timer(Duration::from_millis(500)).await;
                // Drawn once first: a step can go by where things stand.
                let _ = win.update(cx, |_, w, cx| {
                    for s in steps.iter().filter_map(|s| s.strip_prefix("later:")) {
                        for _ in 0..2 { w.refresh(); w.draw(cx).clear(cx) }
                        p.update(cx, |p, cx| p.show(s, w, cx));
                    }
                });
            }).detach();
            (vec![Part::Wide(panel.into(), width)], false)
        }));
    }

    // The title bar's rate.
    add("rate", (700., 400.), 60, Box::new(move |_, cx| {
        let mut parts = vec![];
        for (shop, unit, fit, open) in [(&one, PriceUnit::default(), Fit::Full, true), (&two, PriceUnit::default(), Fit::Full, true), (&two, PriceUnit::Chaos, Fit::Short, true)] {
            let about = shop.about(Site::Empty, "Item Class: Stackable Currency\r\nRarity: Currency\r\nChaos Orb");
            let chip = cx.new(|_| RateChip::new(about.market, about.data.is_poe2(), unit));
            chip.update(cx, |c, cx| { c.set_fit(fit, cx); c.show_ladder(open, cx) });
            parts.push(Part::View(chip.into()));
            parts.push(Part::Text(" ".repeat(50)));
        }
        (parts, false)
    }));
    all
}
