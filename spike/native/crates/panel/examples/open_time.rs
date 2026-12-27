//! How long a price check takes to open: reading the item, making the window and
//! its first drawing. `open_time [rounds]`, a release build, animations off, nothing online.
use gpui::*;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};
use woke_core::{Game, GameData, parse};
use woke_net::http::{Request, Response, Transport};
use woke_net::prices::history::History;
use woke_net::prices::store::Prices;
use woke_net::prices::unid::UnidPrices;
use woke_net::{Client, ClientOptions};
use woke_panel::{Kit, Market, Panel, Sources};
use woke_price::filters::{Check, Options, create_presets};
use woke_price::tables::Tables;

struct Saved(PathBuf);
impl Transport for Saved {
    fn send(&self, req: &Request) -> Result<Response, String> {
        let file = if req.path.contains("/dense/overviews") { Some("http/poe.ninja/poe1/api/economy/current/dense/overviews.json".to_owned()) }
            else if req.path.starts_with("/poe2") { req.path.split("type=").nth(1).and_then(|k| k.split('&').next()).map(|k| format!("poe2-ninja/{k}.json")) } else { None };
        match file.and_then(|f| std::fs::read(self.0.join(f)).ok()) {
            Some(body) => Ok(Response { status: 200, body, ..Default::default() }),
            None => Ok(Response { status: 404, ..Default::default() }),
        }
    }
}
struct Bare(Option<Entity<Panel>>);
impl Render for Bare {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement { div().size_full().children(self.0.clone()) }
}
struct Shop { game: Game, kit: Arc<Kit>, market: Market, sources: Sources, items: Vec<(String, String)> }

const ONE: [&str; 9] = ["rare-ring", "rare-body-armour-tiers", "unique-headhunter", "unique-watchers-eye", "map-rare-t16", "rare-cluster-large", "unique-forbidden-flame-unnatural-strength", "unique-mageblood-unid", "gem-transfigured"];
const TWO: [&str; 8] = ["RareItem", "HighDamageRareItem", "UniqueItem", "UniqueMageblood", "UnidentifiedUnique", "RareWaystoneT15Corrupted", "RareRubyJewel", "SkillGemSockets"];

fn main() {
    let rounds: usize = std::env::args().nth(1).and_then(|n| n.parse().ok()).unwrap_or(60);
    let public = PathBuf::from(std::env::var_os("WOKE_NATIVE_DATA").expect("WOKE_NATIVE_DATA"));
    let assets = PathBuf::from(std::env::var_os("WOKE_NATIVE_ASSETS").expect("WOKE_NATIVE_ASSETS"));
    let fixtures = public.join("../../testing/fixtures");
    let kept = std::env::temp_dir().join(format!("woke-open-time-{}", std::process::id()));
    woke_panel::item_tip::set_data_root(public.clone());
    woke_panel::set_moving(false);
    let shops: Vec<Shop> = [(Game::Poe1, "items", &ONE[..]), (Game::Poe2, "poe2", &TWO[..])].into_iter().map(|(game, dir, names)| {
        let (data, folder, league) = (Arc::new(GameData::load(&public, game).unwrap()), public.join("data"), "Standard");
        let kit = Arc::new(Kit::new(data, Tables::load(&folder, game).unwrap(), &folder, &kept));
        kit.read_unid_rules();
        let client = Client::with(ClientOptions { poe2: game == Game::Poe2, ..Default::default() }, Box::new(Saved(fixtures.clone())), Box::new(woke_net::client::SystemClock::default()));
        let prices = Prices::new(&client, kept.clone(), folder, || {});
        prices.play(&woke_settings::played::Played::new(if game == Game::Poe2 { woke_settings::Game::Poe2 } else { woke_settings::Game::Poe1 }, league));
        while prices.book().is_empty() { std::thread::sleep(Duration::from_millis(10)) }
        let sources = Sources { history: History::new(&client, &kept), unid: Arc::new(UnidPrices::new(&client, kept.clone(), || {})), chances: None, league_start: None, leagues: Arc::new([league.into()]) };
        let items = names.iter().map(|n| (n.to_string(), std::fs::read_to_string(fixtures.join(dir).join(format!("{n}.txt"))).unwrap())).collect();
        Shop { game, kit, market: Market { client, prices: Arc::new(prices) }, sources, items }
    }).collect();
    gpui_platform::application().run(move |cx| {
        woke_ui::init(assets.as_ref(), cx);
        let opening = cx.open_window(WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds(point(px(0.), px(0.)), size(px(woke_panel::WIDTH), px(900.))))),
            titlebar: None, focus: false, show: false, kind: WindowKind::PopUp, ..Default::default()
        }, |_, cx| cx.new(|_| Bare(None)));
        cx.spawn(async move |cx| {
            let win: AnyWindowHandle = opening.await.unwrap().into();
            let mut all: Vec<Vec<f64>> = vec![vec![], vec![]];
            for shop in &shops {
                for (name, text) in &shop.items {
                    let mut times: Vec<[f64; 3]> = vec![];
                    for round in 0..rounds + 5 {
                        let t = win.update(cx, |view, w, cx| {
                            let start = Instant::now();
                            let item = Arc::new(parse(&shop.kit.data, text).unwrap());
                            let presets = create_presets(&shop.kit.data, &shop.kit.tables, &item, &Options::new("Standard")).unwrap();
                            let read = start.elapsed();
                            let panel = cx.new(|cx| more(Panel::new(shop.kit.clone(), Check { item, presets }, "Standard".into(), cx), cx).with_unid(cx).with_market(shop.market.clone()).with_prices(shop.sources.clone(), cx));
                            let made = start.elapsed();
                            view.downcast::<Bare>().unwrap().update(cx, |b, cx| { b.0 = Some(panel); cx.notify() });
                            w.draw(cx).clear(cx);
                            [read, made - read, start.elapsed() - made].map(|d| d.as_secs_f64() * 1000.)
                        }).unwrap();
                        if round >= 5 { times.push(t) }
                        // What it left for later runs before the next one.
                        cx.background_executor().timer(Duration::from_millis(4)).await;
                    }
                    let mid = |of: &dyn Fn(&[f64; 3]) -> f64, part: f64| { let mut v: Vec<f64> = times.iter().map(of).collect(); v.sort_by(f64::total_cmp); v[((v.len() - 1) as f64 * part) as usize] };
                    println!("{:?} {name}: read {:.2}, make {:.2}, first drawing {:.2}, all {:.2} ms (quickest {:.2}, 90% under {:.2})", shop.game,
                        mid(&|t| t[0], 0.5), mid(&|t| t[1], 0.5), mid(&|t| t[2], 0.5), mid(&|t| t.iter().sum(), 0.5), mid(&|t| t.iter().sum(), 0.), mid(&|t| t.iter().sum(), 0.9));
                    all[usize::from(shop.game == Game::Poe2)].push(mid(&|t| t.iter().sum(), 0.5));
                }
            }
            for (game, v) in ["PoE 1", "PoE 2"].iter().zip(&all) { println!("{game}: {:.2} ms on average over {} items", v.iter().sum::<f64>() / v.len() as f64, v.len()) }
            cx.update(|cx| cx.quit());
        }).detach();
    });
}

/// What the app also hands the window.
fn more(p: Panel, cx: &mut Context<Panel>) -> Panel {
    p.with_searches(std::rc::Rc::new(|edit, _| { edit(&mut serde_json::json!({ "entries": [] })); }), cx).with_saved(Arc::new(|_| None)).with_art(Arc::new(|_| serde_json::json!({ "ranked": null })))
        .with_docs(Arc::new(|_, _| None), true)
}
