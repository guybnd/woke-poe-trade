//! The builds window off screen with real builds in a folder of its own, in both
//! games: `builds_window <out folder> [poe1|poe2]`. On Linux. It's worked as a
//! player does, and a step that does nothing fails it. `SAME=<folder of builds>`
//! only takes pictures of each tab with those, to hold against today's app with
//! the same: testing/fixtures/pob for PoE 1, testing/fixtures/pob-poe2 for PoE 2.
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
use gpui::{AppContext as _, point, px};
use serde_json::{Value, json};
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;
use woke_builds::feature::{Do, KIND, Look, Shown};
use woke_builds::ui::{BuildIcon, BuildsWindow};
use woke_dock::play::{Play as Dock, Spot};
use woke_on_tree::feature::{No, OnTree, Outside, Sources};
use woke_net::prices::book::PriceBook;
use woke_settings::{Game, Settings};

#[derive(Default)]
struct Over(std::sync::Mutex<Vec<Value>>);
impl Outside for Over { fn draw(&self, what: Value) { self.0.lock().unwrap().push(what) } fn say(&self, _: &str, _: Duration) {} }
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
    /// The tooltip of a weapon says what it does.
    fn weapon(&mut self, poe2: bool) {
        let (base, chance) = if poe2 { ("Adherent Bow", "Hit") } else { ("Recurve Bow", "Strike") };
        let item = format!("Rarity: RARE\nGrim Song\n{base}\nQuality: 12\nSockets: G-G-G\nLevelReq: 58\nImplicits: 1\n{{tags:attack}}25% increased Critical {chance} Chance\n120% increased Physical Damage\nAdds 12 to 24 Physical Damage\nAdds 3 to 88 Lightning Damage\nAdds 10 to 18 Fire Damage\n14% increased Attack Speed");
        std::fs::write(self.m.app.dir.join("builds/w.xml"), format!(r#"<PathOfBuilding{two}><Build level="70" className="Ranger" ascendClassName="None"/><Items activeItemSet="1"><Item id="1">{item}</Item><ItemSet id="1"><Slot name="Weapon 1" itemId="1"/></ItemSet></Items></PathOfBuilding{two}>"#, two = if poe2 { "2" } else { "" })).unwrap();
        self.pick("w.xml");
        self.until("numbers", |s| s.weapons.is_some());
        self.tab("Gear");
        let at = self.r.at("Grim Song");
        self.r.hover(at.center());
        self.r.later(Duration::from_secs(1));
        self.r.shot("weapon");
    }
    fn pick(&mut self, rel: &str) { self.m.h.act(Do::Pick(Some(rel.into()))); self.until("picked", |s| s.open().is_some_and(|o| o.rel == rel)); }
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
    /// Over the game: the build's icon with its card and menu, and what they do.
    fn icon(&mut self) {
        let poe2 = two(self.m.game);
        self.r.with(|s, _, cx| { s.order = vec![]; cx.notify() });
        let mut set = Settings::new(self.m.game, json!({ "widgets": [{ "wmId": 5, "wmType": KIND }] }));
        let id = set.book().modules.iter().find(|m| m.widgets.iter().any(|w| w == KIND)).unwrap().id.clone();
        set.set_module(&id, true);
        let seen = Arc::new(Over::default());
        let from = Sources { build: woke_builds::drawn::source(self.m.h.clone()), atlas: Arc::new(|| Err(No::Picked(String::new()))) };
        let out = seen.clone();
        let tree = self.m.all.add(move || OnTree::new(out.clone(), from.clone()));
        self.m.set(|_| {});
        let (h, t) = (self.m.h.clone(), tree.clone());
        let d = self.r.with(|s, _, cx| {
            let d = cx.new(|cx| {
                let mut d = Dock::new(Rc::new(std::cell::RefCell::new(set)), 0., cx);
                let also = t.clone();
                let n = d.add(&h, move |h, _| Some(Box::new(BuildIcon::new(h, t.clone()))), cx);
                d.also(n, &also, cx);
                d.state(true, false, false, cx);
                d
            });
            s.over = Some(d.clone().into());
            d
        });
        let look = |p: &mut Play| { let d = d.clone(); p.r.with(|_, _, cx| d.read(cx).core().look("pob-builds").map(|l| (l.title.clone(), l.menu.iter().map(|c| (c.label.clone(), c.checked)).collect::<Vec<_>>()))) };
        let on = |p: &mut Play, all: &[Spot]| { let (d, all) = (d.clone(), all.iter().map(|s| s.number()).collect::<Vec<_>>()); p.r.with(|_, _, cx| d.update(cx, |d, cx| d.mouse_over(&all, cx))); p.r.settle() };
        self.r.settle();
        let row = |on| if poe2 { vec![] } else { vec![("Draw on the game's tree (Alt + T)".to_string(), on)] };
        assert_eq!(look(self), Some(("a".into(), row(false))));
        on(self, &[Spot::Icon("pob-builds")]);
        self.r.wait("who");
        on(self, &[Spot::Card("pob-builds")]);
        self.r.shot("icon-card");
        assert_eq!(self.r.find("draw").is_none(), poe2);
        if poe2 {
            // A click opens the window: its tree isn't read off the screen.
            self.act(&d, "game-click");
            self.opened();
            return
        }
        // The tree is open in the game.
        *self.m.app.screen.lock().unwrap() = Some(made::screen("passive-tree-real-zoomed-out.png"));
        self.r.click("draw");
        self.r.gone("who");
        self.wait_for("drawn", || tree.state().is_some_and(|s| s.on.is_some()));
        assert_eq!(look(self).unwrap().1, row(true));
        assert!(seen.0.lock().unwrap().last().unwrap()["marks"].is_object());
        on(self, &[]);
        on(self, &[Spot::Icon("pob-builds")]);
        self.r.wait("who");
        on(self, &[Spot::Card("pob-builds")]);
        self.r.shot("icon-card-drawn");
        assert!(self.r.find("new").is_none());
        self.act(&d, "tree");
        self.wait_for("away", || tree.state().is_some_and(|s| s.on.is_none()));
        assert_eq!(look(self).unwrap().1, row(false));
        // No tree there: a click on the icon opens the window.
        *self.m.app.screen.lock().unwrap() = Some(made::screen("area-mods-real-1.png"));
        self.act(&d, "game-click");
        self.opened();
        // Another character brings its build: said over the game, with its way back.
        self.m.set(|s| s["widgets"][0]["followChars"] = json!({ "Bram": "Boss killer.xml" }));
        self.m.set(|s| s["widgets"][1]["state"]["charName"] = json!("Bram"));
        self.until("followed", |s| s.active() == Some("Boss killer.xml"));
        self.r.settle();
        self.r.shot("icon-followed");
        assert_eq!(look(self).unwrap().0, "Boss killer");
        assert!(self.r.with(|_, _, cx| d.update(cx, |d, cx| d.with(cx, |c| c.undo(None)))));
        self.until("taken back", |s| s.active() == Some("a.xml"));
    }
    fn act(&mut self, d: &gpui::Entity<Dock>, act: &str) { self.r.with(|_, _, cx| d.update(cx, |d, cx| d.with(cx, |c| c.act("pob-builds", act, "")))); self.r.settle() }
    fn wait_for(&mut self, what: &str, f: impl Fn() -> bool) { let from = std::time::Instant::now(); while !f() { assert!(from.elapsed() < Duration::from_secs(10), "{what}"); std::thread::sleep(Duration::from_millis(5)) } self.r.settle() }
    fn opened(&mut self) { let app = self.m.app.clone(); self.wait_for("opened", || app.opened.lock().unwrap().iter().any(|o| o.0 == KIND)); app.opened.lock().unwrap().clear() }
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

        let mut p = Play::new(&out, game, "weapon", &[("w.xml", 0)], json!({}), me.clone(), &data);
        if let Ok(from) = std::env::var("SAME") {
            for f in std::fs::read_dir(from).unwrap() { let f = f.unwrap(); std::fs::copy(f.path(), p.m.app.dir.join("builds").join(f.file_name())).unwrap(); }
            std::fs::remove_file(p.m.app.dir.join("builds/w.xml")).unwrap();
            let one = if poe2 { "Flameblast Gemling.xml" } else { "Showcase.xml" };
            if poe2 { p.m.set(|s| s["widgets"][1]["poe2"]["state"]["charName"] = json!("")) }
            p.m.h.act(Do::Refresh { anew: false }); p.until("there", |s| s.builds.len() > 1);
            p.m.h.act(Do::Use(one.into())); p.pick(one); p.until("numbers", |s| s.passives.is_some());
            p.shots("same-levelling");
            for t in ["Gear", "Filter", "Notes", "Trades"] { p.tab(t); p.shots(&format!("same-{}", t.to_lowercase())) }
            if poe2 { p.tab("Character"); p.until("yours", |s| s.character.against.is_some()); p.shots("same-character"); }
            p.r.click("open-tree"); p.r.wait("tree-map"); p.drawn(); p.r.click("totals"); p.drawn(); p.r.shot("same-tree");
            continue
        }
        p.weapon(poe2);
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
        p.tab("Notes");
        // Under the line it has, too, the box takes the keyboard.
        let b = p.r.at("my-notes");
        p.r.left(gpui::point(b.center().x, b.bottom() - px(4.)));
        p.r.key("x");
        p.r.later(Duration::from_secs(2));
        p.until("a note typed", |s| s.mine()["myNotes"]["a.xml"].as_str().is_some_and(|n| n.contains('x')));
        p.r.click("regex-new");
        assert!(p.r.wait("regex-add").size.width > px(0.));
        p.pick("Boss killer.xml");
        assert!(!p.r.any("regex-add"), "a regex for another build");
        p.pick("a.xml");
        p.tab("Leveling");
        if !poe2 {
            p.r.click("more-nodes");
            assert!(!p.r.any("more-nodes"));
            p.pick("Boss killer.xml");
            p.pick("a.xml");
            assert!(p.r.any("more-nodes"), "folded again");
        }
        p.tree();
        let _ = (Do::ReadCharacter, point(px(0.), px(0.)), PathBuf::new(), matches!(s.picked.as_ref().unwrap().1, Look::Is(_)));
        p.icon();
        std::mem::forget(p);
        println!("{tag}: all steps");
    }
    std::process::exit(0);
}
}
