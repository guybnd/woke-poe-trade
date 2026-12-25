//! The builds window off screen with real builds in a folder of its own, in both
//! games: `builds_window <out folder> [poe1|poe2]`. On Linux. It's worked as a
//! player does, and a step that does nothing fails it.
#[cfg(not(target_os = "linux"))]
fn main() {}
#[cfg(target_os = "linux")]
#[path = "../tests/made/mod.rs"]
mod made;
#[cfg(target_os = "linux")]
#[path = "../../window/examples/stage/mod.rs"]
mod stage;
#[cfg(target_os = "linux")]
fn main() { linux::main() }
#[cfg(target_os = "linux")]
mod linux {
use super::made::{self, public, two};
use super::stage;
use gpui::{point, px};
use serde_json::{Value, json};
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;
use woke_builds::feature::{Do, KIND, Look, Shown};
use woke_builds::ui::BuildsWindow;
use woke_net::prices::book::PriceBook;
use woke_settings::Game;

struct Off;
impl woke_net::http::Transport for Off { fn send(&self, _: &woke_net::http::Request) -> Result<woke_net::http::Response, String> { Err("off".into()) } }
struct Clock(std::time::Instant);
impl woke_net::client::Clock for Clock { fn now(&self) -> f64 { self.0.elapsed().as_secs_f64() * 1000. } fn wall(&self) -> f64 { 1.79e12 } fn sleep(&self, ms: f64) { std::thread::sleep(Duration::from_secs_f64(ms / 1000.)) } }

/// Some of the uniques have a price, made up from their names.
fn book(poe2: bool, uniques: &[String]) -> Arc<PriceBook> {
    let line = |name: &str, chaos: f64| format!("{{\"name\":{},\"chaos\":{chaos},\"graph\":[0,0,0,0,0,0,0]}}", json!(name));
    let named: Vec<String> = uniques.iter().filter(|n| n.len() % 5 != 0).map(|n| line(n, (n.len() * n.len()) as f64)).collect();
    let all = [("Currency", vec![line("Divine Orb", 150.), line("Exalted Orb", 2.)]), ("UniqueArmours", named)].into_iter().map(|(k, all)| format!("{{\"type\":\"{k}\",\"lines\":[{}]}}", all.join(","))).collect::<Vec<_>>();
    Arc::new(PriceBook::read(format!("{{\"live\":true,\"overviews\":[{}]}}", all.join(",")), "Mirage", poe2, woke_base::time::now_ms() as f64).unwrap())
}
struct Play { r: stage::Run, m: made::Run }
impl Play {
    fn new(out: &str, game: Game, tag: &str, files: &[(&str, usize)], mine: Value, me: Value, data: &Arc<woke_core::GameData>) -> Play {
        let (poe2, m) = (two(game), made::run(tag, game, files, mine, me));
        let mut entry = <BuildsWindow as woke_window::Body>::first(poe2);
        for (k, v) in json!({ "wmId": 5, "wmType": KIND, "wmWants": "show" }).as_object().unwrap() { entry[k] = v.clone() }
        let h = m.h.clone();
        let mut r = stage::Run::new(out.into(), if poe2 { "poe2" } else { "poe1" }, poe2, (1600., 1000.), vec![entry], move |a| a.add(move |at, w, cx| BuildsWindow::new(at, h.clone(), None, w, cx)));
        let client = woke_net::Client::with(woke_net::client::ClientOptions { poe2, ..Default::default() }, Box::new(Off), Box::new(Clock(std::time::Instant::now())));
        let prices = Arc::new(woke_net::prices::store::Prices::new(&client, m.app.dir.join("kept"), public().join("data"), || {}));
        r.with(|_, _, cx| cx.set_global(woke_panel::ties::Ties { market: Some(woke_panel::Market { client, prices }), ..Default::default() }));
        let data = data.clone();
        r.with(|s, _, cx| s.all.update(cx, |a, cx| a.use_data(Some(data), cx)));
        r.open(0, None);
        Play { r, m }
    }
    #[track_caller]
    fn until(&mut self, what: &str, f: impl Fn(&Shown) -> bool) -> Arc<Shown> { let s = self.m.until(what, f); self.r.settle(); s }
    fn tab(&mut self, words: &str) { self.r.click(words); self.r.settle() }
    /// The rest of a long tab too.
    fn shots(&mut self, name: &str) {
        self.r.shot(name);
        let b = self.r.at("detail-body");
        self.r.wheel(b.center(), -30.);
        self.r.settle();
        self.r.shot(&format!("{name}-end"));
        self.r.wheel(b.center(), 60.);
    }
    /// Until the tree is drawn as it's asked for now.
    fn drawn(&mut self) { for _ in 0..6 { std::thread::sleep(Duration::from_millis(60)); self.r.settle() } }
    /// Its tree, beside the build: moved, stretched, searched and compared.
    fn tree(&mut self) {
        self.r.click("open-tree");
        let map = self.r.wait("tree-map");
        self.drawn();
        self.r.shot("tree");
        self.r.click("totals");
        self.r.wait("tree-side");
        self.drawn();
        self.r.shot("tree-totals");
        let map2 = self.r.at("tree-map");
        assert!(map2.size.width < map.size.width, "the totals stand beside the tree");
        for _ in 0..6 { self.r.wheel(map2.center(), 1.) }
        self.drawn();
        let mut met = 0;
        'all: for y in 1..12 { for x in 1..12 {
            self.r.hover(map2.origin + point(map2.size.width * (x as f32 / 12.), map2.size.height * (y as f32 / 12.)));
            if self.r.any("tree-node") { met += 1; if met == 3 { break 'all } }
        } }
        assert!(met > 0, "no passive under the mouse");
        // It shows its tooltip at once, with the mouse at rest or moving.
        let at = self.r.with(|_, w, _| w.mouse_position());
        self.r.hover(at);
        self.r.later(Duration::from_millis(50));
        self.r.shot("tree-node");
        self.r.hold(map2.center(), map2.center() + point(px(150.), px(80.)));
        self.r.shot("tree-held");
        self.r.release(map2.center() + point(px(150.), px(80.)));
        self.drawn();
        self.r.shot("tree-moved");
    }
}

pub fn main() {
    let out = std::env::args().nth(1).expect("builds_window <out folder>");
    let only = std::env::args().nth(2);
    let icons = public().join("../../testing/fixtures/icons");
    woke_ui::art::set_fetch(move |url| std::fs::read(icons.join(url.split_once("poecdn.com/")?.1)).ok());
    woke_panel::item_tip::set_data_root(public());
    woke_ui::parts::passive::set(woke_panel::item_tip::passive_tip);
    for game in [Game::Poe1, Game::Poe2] {
        let (poe2, tag) = (two(game), if two(game) { "poe2" } else { "poe1" });
        if only.as_deref().is_some_and(|o| o != tag) { continue }
        let data = Arc::new(woke_core::GameData::load(&public(), if poe2 { woke_core::Game::Poe2 } else { woke_core::Game::Poe1 }).unwrap());
        woke_ui::parts::item::set(Some(Rc::new(woke_panel::Names { data: data.clone(), league: "Mirage".into() })));
        let me = json!({ "charName": "Sela", "level": 24, "act": 3, "className": "", "gemsGot": [] });

        let mut p = Play::new(&out, game, "none", &[], json!({}), me.clone(), &data);
        p.r.wait("import-first");
        p.r.shot("builds-empty");
        std::mem::forget(p);

        let files = [("a.xml", 0), ("Boss killer.xml", 1), ("League start/Karui.xml", 2), ("League start/Second try.xml", 1)];
        let mut p = Play::new(&out, game, "list", &files, json!({ "activeBuild": "a.xml", "pinned": ["Boss killer.xml"], "tradeFolders": { "a.xml": "Karui" }, "myNotes": { "a.xml": "Buy boots with speed.\nSwap to Karui at level 70." } }), me, &data);
        // It opens on the one in use.
        let s = p.until("open", |s| s.builds.len() == 4 && s.open().is_some() && s.passives.is_some());
        p.shots("levelling");
        p.tab("Gear");
        p.until("costs", |s| s.costs.is_some());
        let uniques: Vec<String> = s.open().unwrap().d.item_sets.iter().flat_map(|x| &x.slots).map(|x| &x.item).filter(|i| i.unique()).map(|i| i.name.clone()).collect();
        p.m.all.prices(book(poe2, &uniques));
        p.until("priced", |s| s.rates.divine.is_some());
        p.shots("gear");
        for t in ["Filter", "Notes", "Trades"] { p.tab(t); p.shots(&t.to_lowercase()) }
        p.tab("Leveling");
        p.tree();
        let _ = (Do::ReadCharacter, point(px(0.), px(0.)), PathBuf::new(), matches!(s.picked.as_ref().unwrap().1, Look::Is(_)));
        std::mem::forget(p);
        println!("{tag}: all steps");
    }
    std::process::exit(0);
}
}
