//! Draws the marks over test screenshots, off screen, on the readings and the
//! prices today's page had: `over <goldens/over's output> <out folder> [part of a name]`.
//! Needs WOKE_NATIVE_ASSETS (tools/assets/pack.mjs).
use gpui::*;
use serde_json::{Value, json};
use std::cell::RefCell;
use std::collections::HashMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use woke_over::{Over, Sources};
use woke_settings::{Book, Game, Settings};

struct Stage { game: Option<Arc<RenderImage>>, over: Entity<Over> }
impl Render for Stage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().relative().bg(rgb(0)).children(self.game.clone().map(|g| img(g).absolute().top_0().left_0().size_full())).child(self.over.clone())
    }
}
fn repo(more: &str) -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..").join(more) }
fn screen(name: &str) -> (Arc<RenderImage>, u32, u32) {
    let mut p = image::open(repo("testing/fixtures/screens").join(format!("{name}.png"))).unwrap().into_rgba8();
    for p in p.chunks_exact_mut(4) { p.swap(0, 2) }
    let (w, h) = (p.width(), p.height());
    (Arc::new(RenderImage::new(vec![image::Frame::new(p)])), w, h)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (today, out, only) = (PathBuf::from(&args[1]), PathBuf::from(&args[2]), args.get(3).cloned().unwrap_or_default());
    std::fs::create_dir_all(&out).unwrap();
    let mut read = vec![];
    brotli_decompressor::Decompressor::new(std::fs::File::open(repo("spike/native/goldens/screen/today.json.br")).unwrap(), 1 << 16).read_to_end(&mut read).unwrap();
    let read: Value = serde_json::from_slice(&read).unwrap();
    let scene = |name: &str| read["scenes"].as_array().unwrap().iter().find(|s| s["name"] == name).cloned().unwrap_or_default();
    let page = |name: &str| std::fs::read(today.join(name)).ok().map(|b| serde_json::from_slice::<Value>(&b).unwrap());
    let had = page("essence.json").unwrap_or_else(|| json!({ "prices": null, "shots": [] }));
    let saved = Value::Array(vec![had["prices"].clone()]).to_string();
    let icons: HashMap<String, String> = std::fs::read_to_string(repo("renderer/public/data/en/items.ndjson")).unwrap().lines()
        .filter_map(|l| { let v: Value = serde_json::from_str(l).ok()?; Some((v["refName"].as_str()?.into(), v["icon"].as_str()?.into())) }).collect();
    woke_ui::art::set_fetch(|url| std::fs::read(repo("testing/fixtures/icons").join(url.split_once("poecdn.com/")?.1)).ok());
    let assets = PathBuf::from(std::env::var_os("WOKE_NATIVE_ASSETS").expect("WOKE_NATIVE_ASSETS"));
    let sources = move || Sources {
        ask: Arc::new({ let saved = saved.clone(); move |op, _| (op == "market-latest").then(|| Ok(saved.clone())) }),
        settings: Rc::new(RefCell::new(Settings::new(Game::Poe1, Book::of(Game::Poe1).default.clone()))),
        book: Rc::new(|| None), unid: Rc::new(|_| None), unit: Rc::new(Default::default), tip: Rc::new(|_| None), icon: Rc::new({ let icons = icons.clone(); move |n| icons.get(n).map(|i| i.clone().into()) }), marks: Arc::default(), file: Arc::new(|_| None),
    };
    let mut shots: Vec<Shot> = had["shots"].as_array().unwrap().iter().filter(|s| s["name"].as_str().unwrap().contains(&only)).map(|shot| {
        let (name, kind) = (shot["name"].as_str().unwrap().to_owned(), shot["kind"].as_str().unwrap());
        let (img, w, h) = screen(&name);
        let feed: Box<dyn Fn(&mut Over, &mut Context<Over>)> = if kind == "card" {
            let lines = scene(&name)["is"]["lines"].clone();
            let at = json!({ "x": shot["cursor"]["x"].as_f64().unwrap_or(0.) / w as f64, "y": shot["cursor"]["y"].as_f64().unwrap_or(0.) / h as f64 });
            Box::new(move |o, cx| for data in [json!({ "type": "state", "running": true }), json!({ "type": "reading", "reading": { "lines": lines, "at": at } })] { o.heard(&json!({ "topic": "essence-scan", "data": data }), cx); })
        } else {
            let answer = json!({ "labels": scene(&format!("{name} (all labels)"))["is"] });
            Box::new(move |o, cx| o.labels(&answer, cx))
        };
        Shot { file: format!("{name}-{kind}.png"), img, size: size(px(w as f32), px(h as f32)), feed }
    }).collect();
    // What the page tells the native app to draw: a tree, and a big hit.
    let trees = page("trees.json").unwrap_or_else(|| json!({}));
    let hit = json!({ "kind": "deck-hit", "hit": { "name": "The Doctor", "art": null, "chaos": 900, "deck": 2, "result": 894.5, "chaosText": "5 div", "resultText": "+5 div", "sample": true } });
    let told = trees.as_object().unwrap().iter().map(|(name, what)| (name.clone(), name.clone(), what.clone())).chain([("popup".into(), "area-mods-real-1".into(), hit)]);
    shots.extend(told.filter(|(file, ..)| file.contains(&only)).map(|(file, name, what)| {
        let (img, w, h) = screen(&name);
        Shot { file: format!("{file}.png"), img, size: size(px(w as f32), px(h as f32)), feed: Box::new(move |o, cx| o.told(&what, cx)) }
    }));
    if !shots.is_empty() { draw(&assets, &out, sources, shots) }
    // Expedition: the same screens, with the player's list and weights of each run.
    let feed = |t: &str| serde_json::from_slice::<Value>(&std::fs::read(repo("testing/fixtures/poe2-ninja").join(format!("{t}.json"))).unwrap()).unwrap();
    let blocks: Vec<String> = ["Currency", "Runes"].iter().map(|t| woke_net::prices::poe2::dense_block(t, &woke_net::prices::poe2::exchange_rows(t, &feed(t)).unwrap(), |_| vec![], false)).collect();
    let text = format!("{{\"currencyOverviews\":[{}],\"itemOverviews\":[]}}", blocks.join(","));
    let book = Arc::new(woke_net::prices::book::PriceBook::read(text, "Dawn of the Hunt", true, 1.).unwrap());
    for set in ["plain", "carried"] {
        let Ok(had) = std::fs::read(today.join(format!("expedition-{set}.json"))) else { continue };
        let had: Value = serde_json::from_slice(&had).unwrap();
        let mut value = Book::of(Game::Poe2).default.clone();
        let mut w = json!({ "wmId": 99, "wmType": "woke-runeshape-scan", "weights": {}, "carried": [], "glyphs": [], "showPrices": true, "showRumours": true });
        for (k, v) in had[0]["set"].as_object().unwrap() { w[k] = v.clone() }
        value["widgets"].as_array_mut().unwrap().push(w);
        let book = book.clone();
        let from = move || { let book = book.clone(); Sources {
            ask: Arc::new(|_, _| None), settings: Rc::new(RefCell::new(Settings::new(Game::Poe2, value.clone()))),
            book: Rc::new(move || Some(book.clone())), unid: Rc::new(|_| None), unit: Rc::new(Default::default), tip: Rc::new(|_| None), icon: Rc::new(|_| None), marks: Arc::default(),
            file: Arc::new(|f| std::fs::read_to_string(repo("renderer/public/data").join(f)).ok()),
        } };
        let shots: Vec<Shot> = had.as_array().unwrap().iter().filter(|s| s["name"].as_str().unwrap().contains(&only)).map(|shot| {
            let file = shot["file"].as_str().unwrap();
            let (img, w, h) = screen(file);
            let at = if file.contains("island") { format!("{file} 684,961").replace("-1440p", "") } else { file.to_owned() };
            let data = scene(&at)["is"]["data"].clone();
            assert!(!data.is_null(), "{at}");
            Shot { file: format!("{}.png", shot["name"].as_str().unwrap()), img, size: size(px(w as f32), px(h as f32)), feed: Box::new(move |o, cx| for data in [json!({ "type": "state", "running": true }), json!({ "type": "reading", "reading": { "data": data } })] { o.heard(&json!({ "topic": "runeshape-scan", "data": data }), cx); }) }
        }).collect();
        if !shots.is_empty() { draw(&assets, &out, from, shots) }
    }
}

/// `WOKE_LOOK=140,50`: the text size and how solid the grounds are, in percent.
fn worn() -> woke_ui::look::Look {
    let of = std::env::var("WOKE_LOOK").unwrap_or("100,100".into());
    let (text, opacity) = of.split_once(',').expect("two numbers");
    woke_ui::look::Look::read(|k| match k { "woke.textScale" => Some(text), "woke.panelOpacity" => Some(opacity), _ => None })
}
struct Shot { file: String, img: Arc<RenderImage>, size: Size<Pixels>, feed: Box<dyn Fn(&mut Over, &mut Context<Over>)> }
impl Shot {
    fn show(&self, stage: &mut Stage, cx: &mut Context<Stage>) {
        stage.game = Some(self.img.clone());
        stage.over.update(cx, |o, cx| { o.clear(cx); (self.feed)(o, cx) });
        cx.notify();
    }
}

/// With the software drawing of the machine's Vulkan, no screen needed.
#[cfg(target_os = "linux")]
fn draw(assets: &Path, out: &Path, sources: impl Fn() -> Sources + 'static, shots: Vec<Shot>) {
    let text = Arc::new(gpui_renderer_wgpu::CosmicTextSystem::new("Inter"));
    for shot in shots {
        let mut cx = HeadlessAppContext::with_platform(text.clone(), Arc::new(()), gpui_platform::current_headless_renderer);
        cx.allow_parking();
        cx.update(|cx| { woke_ui::init(assets, cx); woke_ui::look::set(worn(), cx) });
        let from = sources();
        let marks = from.marks.clone();
        let win = cx.open_window(shot.size, |_, cx| { let over = cx.new(|cx| Over::new(from, cx)); cx.new(|_| Stage { game: None, over }) }).unwrap();
        cx.simulate_window_scale_factor_change(win.into(), std::env::var("WOKE_SCALE").ok().and_then(|s| s.parse().ok()).unwrap_or(1.));
        cx.update_window(win.into(), |view, _, cx| view.downcast::<Stage>().unwrap().update(cx, |s, cx| shot.show(s, cx))).unwrap();
        for _ in 0..4 {
            cx.run_until_parked();
            cx.update_window(win.into(), |_, w, cx| { w.refresh(); w.draw(cx).clear(cx) }).unwrap();
        }
        // `WOKE_HOVER=640,400`: the mouse rests there, over the open overlay.
        if let Some((x, y)) = std::env::var("WOKE_HOVER").ok().and_then(|v| { let (x, y) = v.split_once(',')?; Some((x.parse::<f32>().ok()?, y.parse::<f32>().ok()?)) }) {
            cx.update_window(win.into(), |view, _, cx| view.downcast::<Stage>().unwrap().update(cx, |s, cx| s.over.update(cx, |o, cx| o.open(true, cx)))).unwrap();
            for step in 0..3 {
                let e = MouseMoveEvent { position: point(px(x + step as f32), px(y)), ..Default::default() };
                cx.update_window(win.into(), |_, w, cx| { w.refresh(); w.draw(cx).clear(cx); w.dispatch_event(PlatformInput::MouseMove(e), cx) }).unwrap();
                cx.run_until_parked();
                cx.advance_clock(std::time::Duration::from_secs(1));
                cx.run_until_parked();
            }
            cx.update_window(win.into(), |_, w, cx| { w.refresh(); w.draw(cx).clear(cx) }).unwrap();
        }
        let img = cx.capture_screenshot(win.into()).unwrap();
        img.save(out.join(&shot.file)).unwrap();
        let places: Vec<[i32; 4]> = marks.places().iter().map(|r| [r.x, r.y, r.w, r.h]).collect();
        std::fs::write(out.join(&shot.file).with_extension("json"), json!(places).to_string()).unwrap();
        println!("{} {}x{}", shot.file, img.width(), img.height());
    }
}
#[cfg(not(target_os = "linux"))]
fn draw(assets: &Path, out: &Path, sources: impl Fn() -> Sources + 'static, shots: Vec<Shot>) {
    let (assets, out) = (assets.to_owned(), out.to_owned());
    gpui_platform::application().run(move |cx| {
        woke_ui::init(&assets, cx);
        let over = cx.new(|cx| Over::new(sources(), cx));
        let opening = cx.open_window(WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds(point(px(0.), px(0.)), size(px(1920.), px(1080.))))),
            titlebar: None, focus: false, show: false, kind: WindowKind::PopUp, ..Default::default()
        }, |_, cx| cx.new(|_| Stage { game: None, over }));
        cx.spawn(async move |cx| {
            let win: AnyWindowHandle = opening.await.unwrap().into();
            for shot in shots {
                win.update(cx, |view, w, cx| { w.resize(shot.size); view.downcast::<Stage>().unwrap().update(cx, |s, cx| shot.show(s, cx)) }).unwrap();
                for wait in [250, 100, 60] {
                    cx.background_executor().timer(std::time::Duration::from_millis(wait)).await;
                    win.update(cx, |_, w, cx| { w.refresh(); w.draw(cx).clear(cx) }).unwrap();
                }
                let img = win.update(cx, |_, w, _| w.render_to_image()).unwrap().unwrap();
                img.save(out.join(&shot.file)).unwrap();
                println!("{} {}x{}", shot.file, img.width(), img.height());
            }
            cx.update(|cx| cx.quit());
        }).detach();
    });
}
