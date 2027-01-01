//! What the marks say in a test (`marks read`, `marks say`) for the pictures of the
//! Windows test script, on what today's app read off them: its made-up app says the
//! same. Made with `node tools/test/fake/said.mjs`, which gives it the tools' settings of
//! tools/reads/scenes.mjs: `{ poe1: [widget], poe2: [widget] }`. A `## <picture>` before each.
use gpui::{AppContext as _, HeadlessAppContext, NoopTextSystem};
use serde_json::{Value, json};
use std::cell::RefCell;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use woke_over::{Over, Sources};
use woke_settings::{Book, Game, Settings};

fn repo(more: &str) -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..").join(more) }

fn main() {
    let mut read = vec![];
    brotli_decompressor::Decompressor::new(std::fs::File::open(repo("spike/native/goldens/screen/today.json.br")).unwrap(), 1 << 16).read_to_end(&mut read).unwrap();
    let read: Value = serde_json::from_slice(&read).unwrap();
    let scene = |name: &str| read["scenes"].as_array().unwrap().iter().find(|s| s["name"] == name).unwrap_or_else(|| panic!("no {name}"))["is"].clone();
    // Prices as tools/test/parts/over.mjs has them.
    let kinds = ["Anger", "Doubt", "Woe", "Spite", "Hatred", "Greed", "Envy", "Misery", "Rage", "Scorn", "Dread"];
    let items: Vec<Value> = kinds.iter().flat_map(|k| [("Weeping", 1), ("Wailing", 2), ("Screaming", 3)].map(|(t, chaos)| json!({ "type": "Essence", "name": format!("{t} Essence of {k}"), "chaos": chaos }))).collect();
    let saved = json!([{ "ts": 5, "divine": 200, "items": items }]).to_string();
    let rows = woke_net::prices::poe2::exchange_rows("Currency", &serde_json::from_slice(&std::fs::read(repo("testing/fixtures/poe2-ninja/Currency.json")).unwrap()).unwrap()).unwrap();
    let text = format!("{{\"currencyOverviews\":[{}],\"itemOverviews\":[]}}", woke_net::prices::poe2::dense_block("Currency", &rows, |_| vec![], false));
    let book = Arc::new(woke_net::prices::book::PriceBook::read(text, "Standard", true, 1.).unwrap());
    let tools: Value = serde_json::from_str(&std::env::args().nth(1).expect("the tools' settings")).unwrap();
    woke_ui::places::on();
    let play = |game: Game, name: &str, feed: &dyn Fn(&mut Over, &mut gpui::Context<Over>)| {
        println!("## {name}");
        let mut value = Book::of(game).default.clone();
        let widgets = value["widgets"].as_array_mut().unwrap();
        for (id, tool) in tools[if game == Game::Poe1 { "poe1" } else { "poe2" }].as_array().unwrap().iter().enumerate() {
            widgets.retain(|w| w["wmType"] != tool["wmType"]);
            let mut tool = tool.clone();
            tool["wmId"] = json!(900 + id);
            widgets.push(tool);
        }
        let (saved, book) = (saved.clone(), book.clone());
        let from = Sources {
            ask: Arc::new(move |op, _| (op == "market-latest").then(|| Ok(saved.clone()))), settings: Rc::new(RefCell::new(Settings::new(game, value))),
            book: Rc::new(move || (game == Game::Poe2).then(|| book.clone())), unid: Rc::new(|_| None), unit: Rc::new(Default::default), tip: Rc::new(|_| None), icon: Rc::new(|_| None), marks: Arc::default(),
            file: Arc::new(|f| std::fs::read_to_string(repo("renderer/public/data").join(f)).ok()),
        };
        let mut cx = HeadlessAppContext::new(Arc::new(NoopTextSystem::new()));
        let window = cx.open_window(gpui::size(gpui::px(1600.), gpui::px(900.)), move |_, cx| cx.new(|cx| Over::new(from, cx))).unwrap();
        let over = window.root(&mut cx).unwrap();
        cx.update_entity(&over, |o, cx| feed(o, cx));
        cx.run_until_parked();
        let _ = cx.update_window(window.into(), |_, w, cx| w.draw(cx).clear(cx));
        cx.run_until_parked();
        let _ = cx.update_window(window.into(), |_, w, cx| w.draw(cx).clear(cx));
    };
    for n in ["17", "18", "20", "23", "two"] {
        let answer = json!({ "labels": scene(&format!("essence-real-{n} (all labels)")) });
        play(Game::Poe1, &format!("essence-real-{n}"), &|o, cx| o.labels(&answer, cx));
    }
    for n in ["17", "20"] {
        let is = scene(&format!("essence-real-{n}"));
        play(Game::Poe1, &format!("essence-real-{n} card"), &|o, cx| for data in [json!({ "type": "state", "running": true }), json!({ "type": "reading", "reading": { "lines": is["lines"], "at": { "x": 0.6, "y": 0.2 } } })] { o.heard(&json!({ "topic": "essence-scan", "data": data }), cx); });
    }
    for (picture, name) in [("runeshape-combos-1080p", ""), ("runeshape-combos-1440p-orbs", ""), ("runeshape-rumours", ""), ("runeshape-map-tooltip", ""), ("runeshape-island-panel-1440p", "runeshape-island-panel 684,961")] {
        let is = scene(if name.is_empty() { picture } else { name });
        play(Game::Poe2, picture, &|o, cx| for data in [json!({ "type": "state", "running": true }), json!({ "type": "reading", "reading": is })] { o.heard(&json!({ "topic": "runeshape-scan", "data": data }), cx); });
    }
}
