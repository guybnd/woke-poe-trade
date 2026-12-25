//! The Jewel searcher's window off screen in both games, with the app's own data and a build of the
//! tests: `jewels_window <out folder>`. On Linux. A step that does nothing fails it.
#[cfg(not(target_os = "linux"))]
fn main() {}
#[cfg(target_os = "linux")]
#[path = "../../window/examples/stage/mod.rs"]
mod stage;
#[cfg(target_os = "linux")]
fn main() { linux::main() }
#[cfg(target_os = "linux")]
mod linux {
use super::stage::Run;
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock, Weak};
use std::time::{Duration, Instant};
use woke_core::GameData;
use woke_feature::*;
use woke_jewels::feature::{EYE, FORBIDDEN, Got, Jewels, KIND, Outside, Scope, Shown};
use woke_jewels::timeless::query::Price;
use woke_jewels::ui::{EyeWindow, JewelWindow};
use woke_net::client::{Client, ClientOptions, SystemClock};
use woke_net::http::{Headers, Request, Response, Transport};
use woke_settings::Game;

fn repo() -> PathBuf { PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../..") }
const BUILD: &str = "Showcase.xml";

#[derive(Default)]
struct Fake { settings: Mutex<Arc<Value>>, all: OnceLock<Weak<Features>>, /** Builds of the tests' own. */ made: Mutex<HashMap<String, String>> }
impl App for Fake {
    fn settings(&self) -> Arc<Value> { self.settings.lock().unwrap().clone() }
    fn change(&self, f: &mut dyn FnMut(&mut Value)) {
        { let mut s = self.settings.lock().unwrap(); let mut v = (**s).clone(); f(&mut v); *s = Arc::new(v) }
        // As the app does, from another thread.
        let all = self.all.get().unwrap().clone();
        std::thread::spawn(move || if let Some(a) = all.upgrade() { a.settings(&|_| true) });
    }
    fn ask(&self, _: Option<Game>, op: &str, a: &Value) -> Asked {
        assert_eq!(op, "pob-xml");
        if let Some(x) = self.made.lock().unwrap().get(a["relPath"].as_str().unwrap()) { return Ok(json!(x).to_string()) }
        std::fs::read_to_string(repo().join("testing/fixtures/pob").join(a["relPath"].as_str().unwrap())).map(|x| json!(x).to_string()).map_err(|e| e.to_string())
    }
    fn data_root(&self, _: Game) -> PathBuf { repo().join("renderer/public") }
    fn read_back(&self, _: &str, _: Option<i64>, _: u64, _: u64) -> Vec<(String, Option<i64>)> { vec![] }
    fn chat(&self, _: &str) -> u32 { 0 }
    fn search_stash(&self, _: &str) {}
    fn sound(&self, _: Sound) {}
    fn open(&self, _: &str, _: Value) {}
    fn link(&self, _: &str) {}
    fn alert(&self, _: &str, _: &str) {}
    fn tell_page(&self, _: &str, _: Value) {}
    fn log(&self, line: &str) { println!("log: {line}") }
}
/// The trade site: five of whatever is asked for, from 90 chaos up; of seeds one of each asked for, but the third.
#[derive(Default)]
struct TradeSite { asked: Mutex<Value> }
impl Transport for TradeSite {
    fn send(&self, r: &Request) -> Result<Response, String> {
        let body = match &r.body {
            Some(b) => {
                let q: Value = serde_json::from_str(b).unwrap();
                let filters = q["query"]["stats"][0]["filters"].as_array().unwrap().len();
                *self.asked.lock().unwrap() = q;
                json!({ "id": "Q", "total": filters.max(5), "result": (0..filters.max(5)).map(|i| format!("i{i}")).collect::<Vec<_>>() })
            }
            None => {
                let asked = self.asked.lock().unwrap();
                let filters = asked["query"]["stats"][0]["filters"].as_array().unwrap();
                let ids = r.path.split("fetch/").nth(1).unwrap().split('?').next().unwrap();
                json!({ "result": ids.split(',').map(|id| {
                    let i: usize = id[1..].parse().unwrap();
                    let seed = filters.get(i).filter(|_| i != 2).map_or(Value::Null, |f| f["value"]["min"].clone());
                    json!({ "id": id, "item": { "ilvl": 80, "explicitMods": [format!("Commanded leadership over {seed} warriors under Kaom")] }, "listing": { "indexed": "2026-12-21T11:00:00Z", "price": { "amount": 90 + 40 * i, "currency": "chaos" }, "account": { "name": format!("s{i}"), "lastCharacterName": "c", "online": {} } } })
                }).collect::<Vec<_>>() })
            }
        };
        Ok(Response { status: 200, headers: Headers::new([("X-Rate-Limit-Rules", "Ip"), ("X-Rate-Limit-Ip", "100:10:60"), ("X-Rate-Limit-Ip-State", "1:10:0")]), body: body.to_string().into_bytes() })
    }
}
struct Site { data: [Arc<GameData>; 2], clients: [Client; 2] }
impl Outside for Site {
    fn data(&self, game: Game) -> Option<Arc<GameData>> { Some(self.data[game as usize].clone()) }
    fn client(&self, poe2: bool) -> Option<Client> { Some(self.clients[usize::from(poe2)].clone()) }
}

struct Play { r: Run, h: Handle<Jewels>, app: Arc<Fake>, _all: Arc<Features> }
impl Play {
    fn until(&mut self, what: &str, f: impl Fn(&Shown) -> bool) -> Arc<Shown> {
        let end = Instant::now() + Duration::from_secs(20);
        loop {
            self.r.settle();
            if let Some(s) = self.h.state().filter(|s| f(s)) { self.r.settle(); return s }
            assert!(Instant::now() < end, "{what}");
            std::thread::sleep(Duration::from_millis(2));
        }
    }
    fn saved(&self) -> Value { self.app.settings()["widgets"][0].clone() }
    fn words(&mut self, field: impl AsRef<str>, text: &str) {
        self.r.click(field.as_ref());
        self.r.key("ctrl-a");
        self.r.key("backspace");
        for c in text.chars() { self.r.key(Box::leak(if c == ' ' { "space".into() } else { c.to_string() }.into_boxed_str())) }
        self.r.settle();
    }
}

fn play(out: PathBuf, site: &Arc<Site>, poe2: bool) -> Play {
    let (game, tag, league) = if poe2 { (Game::Poe2, "poe2", "Standard") } else { (Game::Poe1, "poe1", "Mirage") };
    let data = site.data[usize::from(poe2)].clone();
    woke_ui::parts::item::set(Some(std::rc::Rc::new(woke_panel::Names { data: data.clone(), league: league.into() })));
    let app = Arc::new(Fake::default());
    let mut entry = <JewelWindow as woke_window::Body>::first(poe2);
    for (k, v) in json!({ "wmId": 3, "wmType": KIND, "wmWants": "show" }).as_object().unwrap() { entry[k] = v.clone() }
    let mut eye = <EyeWindow as woke_window::Body>::first(poe2);
    for (k, v) in json!({ "wmId": 7, "wmType": EYE, "wmWants": "hide" }).as_object().unwrap() { eye[k] = v.clone() }
    *app.settings.lock().unwrap() = Arc::new(json!({ "widgets": [entry, { "wmId": 4, "wmType": "woke-pob-builds", "activeBuild": BUILD, "buildsDir": "" }, { "wmId": 5, "wmType": FORBIDDEN, "source": "pob", "pickClass": "Witch" }, { "wmId": 6, "wmType": "woke-trade-searches", "wmTitle": "Trade searches", "entries": [] }, eye.clone()], "woke": { "off": ["pob-builds"] } }));
    let all = Arc::new(Features::new(app.clone(), Played::new(game, league)));
    app.all.set(Arc::downgrade(&all)).ok().unwrap();
    let h = all.add({ let s = site.clone(); move || Jewels::new(s.clone()) });
    all.settings(&|_| true);
    let text = json!([{ "type": "Currency", "lines": [{ "name": "Divine Orb", "chaos": 200 }] }, { "type": "ForbiddenJewel", "lines": [{ "name": "Shaper of Flames", "chaos": 90, "variant": "Flame" }, { "name": "Shaper of Flames", "chaos": 150, "variant": "Flesh" }] }]).to_string();
    all.prices(Arc::new(woke_net::prices::book::PriceBook::read(text, league, poe2, 1e12).unwrap()));
    let (mine, asks, a) = (h.clone(), site.clone(), app.clone());
    let mut r = Run::new(out, tag, poe2, (1280., 1000.), vec![entry, eye], move |w| {
        let searches: woke_panel::save_box::Searches = std::rc::Rc::new(move |f, _| a.change(&mut |s| { f(&mut s["widgets"][3]); }));
        let (h2, asks2, searches2) = (h.clone(), asks.clone(), searches.clone());
        w.add(move |at, w, cx| JewelWindow::new(at, h.clone(), None, asks.clone(), Some(searches.clone()), w, cx));
        w.add(move |at, w, cx| EyeWindow::new(at, h2.clone(), None, asks2.clone(), Some(searches2.clone()), w, cx));
    });
    r.with(|s, _, cx| s.all.update(cx, |a, cx| a.use_data(Some(data), cx)));
    Play { r, h: mine, app, _all: all }
}

fn megalo(p: &mut Play, poe2: bool) {
    p.until("notables", |s| matches!(s.megalo, Got::Is(_)));
    if !poe2 {
        p.until("the build", |s| s.build(BUILD).is_some_and(|b| b.get().is_some()));
        p.r.wait("build-name");
        p.r.shot("megalo-build");
        p.r.click("source");
        p.r.shot("megalo-source");
        p.r.click("Tags only");
        p.until("tags only", |s| s.tool["source"] == "none");
        assert_eq!(p.app.settings()["widgets"][2]["source"], "pob");
    }
    p.r.click("add-tags");
    p.r.wait("tag-browser");
    p.r.shot("megalo-browse");
    p.words("find-tag", "phys");
    p.r.click("add-Physical");
    p.until("a tag", |s| s.tool["edits"].as_object().is_some_and(|e| !e.is_empty()));
    p.r.click("add-tags");
    p.r.gone("tag-browser");
    p.r.wait("group-Physical");
    p.r.shot("megalo-tag");
    p.r.click("tick-Physical");
    p.until("ticked", |s| s.tool["picks"].as_object().is_some_and(|e| !e.is_empty()));
    p.r.shot("megalo-ticked");
    // One of them a must, and out again.
    let name = if poe2 { "Shattered Crystal" } else { "Battle-Hardened" };
    let _ = name;
    p.r.click("Weight");
    p.until("by weight", |s| s.tool["mode"] == "weight");
    p.r.click("save-search");
    p.r.wait("save-box");
    p.r.shot("megalo-save");
    assert!(p.r.back(3));
    p.r.gone("save-box");
    let list = p.r.at("jewels").center();
    p.r.wheel(list, -100.);
    p.r.click("others");
    p.r.wait("group-Fits none of your tags");
    p.r.shot("megalo-others");
}

fn pale(p: &mut Play) {
    p.r.click("Pale Sovereign");
    p.until("affinities", |s| matches!(s.pale, Got::Is(_)));
    p.r.click("tag-Attack");
    p.until("a tag", |s| s.tool["pale"]["tags"] == json!(["Attack"]));
    p.r.click("tag-Physical");
    p.until("two tags", |s| s.tool["pale"]["tags"] == json!(["Attack", "Physical"]));
    p.r.click("M-Crushing");
    p.r.click("M-Boast");
    p.r.click("G-Assault");
    p.until("ticks", |s| s.tool["pale"]["picks"] == json!(["Moderate|Crushing", "Moderate|Boast", "Greater|Assault"]));
    p.r.click("open-Crushing");
    p.r.click("open-Assault");
    p.r.wait("drill-G-Assault");
    p.r.shot("pale");
    p.r.click("Any");
    p.until("any", |s| s.tool["pale"]["mode"] == "any");
    p.words("find-affinity", "skulk");
    p.r.wait("M-Skulking");
    p.r.shot("pale-search");
    p.r.click("clear-picks");
    p.until("cleared", |s| s.tool["pale"]["picks"] == json!([]));
}

fn rare(p: &mut Play, poe2: bool) {
    let game = if poe2 { "poe2" } else { "poe1" };
    let own = move |s: &Shown| s.tool["rare"][game].clone();
    p.r.click("Rare jewels");
    p.until("the mods", |s| matches!(s.rare, Got::Is(_)));
    p.r.click("tag-Critical");
    p.until("a tag", |s| own(s)["tags"].as_array().is_some_and(|t| t.contains(&json!("Critical"))));
    p.r.click("tag-Attack");
    p.r.shot("rare");
    let first = |s: &Shown| s.rare.get().unwrap().pools[0].iter().find(|m| m.prefix && m.tags.contains(&"Attack")).unwrap().key.clone();
    let key = first(&p.h.state().unwrap());
    let id = move |what: &str| -> &'static str { Box::leak(format!("{what}-{key}").into_boxed_str()) };
    p.r.click(id("tick"));
    p.until("wanted", |s| own(s)["picks"].as_object().is_some_and(|x| x.values().any(|v| v["on"] == true && v["must"] == false)));
    p.r.click(id("tick"));
    p.until("a must", |s| own(s)["picks"].as_object().is_some_and(|x| x.values().any(|v| v["must"] == true)));
    p.words(id("min").to_string() + "-box", "9");
    p.r.key("enter");
    p.until("its least", |s| own(s)["picks"].as_object().is_some_and(|x| x.values().any(|v| v["min"] == 9)));
    p.r.shot("rare-must");
    p.r.click("saved");
    p.r.wait("saved-list");
    for l in ["x", "y"] { p.r.key(l) }
    p.r.shot("rare-saving");
    p.r.click("save-set");
    p.until("saved", |s| s.tool["rare"]["saved"].as_object().is_some_and(|x| x.values().any(|v| v[0]["name"] == "xy")));
    p.r.wait("saved-count");
    p.r.click("clear-picks");
    p.until("cleared", |s| own(s)["picks"] == json!({}));
    p.r.click("saved");
    p.r.click("saved-xy");
    p.until("back", |s| own(s)["picks"].as_object().is_some_and(|x| x.len() == 1));
    p.words("find-mod", "attack speed");
    p.r.wait("search-note");
    p.r.shot("rare-search");
    p.words("find-mod", "");
    p.r.click("show-all");
    p.until("all tags", |s| own(s)["tags"] == json!([]));
    p.r.click(if poe2 { "Time-Lost" } else { "Abyss" });
    p.until("the other", |s| own(s)["pool"] == "alt");
    p.r.click("Count");
    p.until("count", |s| own(s)["mode"] == "count");
    p.r.shot("rare-alt");
}

fn forbidden(p: &mut Play) {
    p.r.click("Forbidden Flame and Flesh");
    p.until("the notables", |s| matches!(s.pairs, Got::Is(_)));
    p.r.shot("forbidden");
    p.r.click("source");
    p.r.click("Pick a class");
    p.until("a class", |s| s.forbidden["source"] == "class");
    p.r.wait("pair-Bastion of Elements");
    p.r.click("ask-Bastion of Elements");
    p.until("a price", |s| s.pairs.get().unwrap().iter().any(|n| matches!(s.pair(n.node, woke_base::time::now_ms()), Some(woke_jewels::feature::Pair::Is { .. }))));
    p.r.wait("total-Bastion of Elements");
    p.r.click("class");
    p.r.click("Ranger");
    p.until("another", |s| s.forbidden["pickClass"] == "Ranger");
    p.r.open(0, Some(json!({ "saved": "forbidden:Bone Barrier" })));
    p.r.settle();
    p.r.wait("back");
    p.r.shot("forbidden-focus");
    p.r.click("back");
    p.r.gone("back");
    assert_eq!(p.saved()["tab"], "forbidden");
}

/// As timeless-seeds.spec.ts makes them: the Showcase build with Lethal Pride 15191 and every passive in its ring.
const SOCKET: u64 = 26725;
fn ring_build() -> String {
    let p = woke_builds::passives::Passives::load(&repo().join("renderer/public"), false).unwrap();
    let at = p.nodes[&SOCKET].clone();
    use woke_builds::passives::Kind;
    let ring = p.nodes.values().filter(|n| n.id < 0x10000 && matches!(n.kind, Kind::Notable | Kind::Small | Kind::Key) && (n.x - at.x).hypot(n.y - at.y) < 1800.).map(|n| n.id.to_string());
    let nodes = std::iter::once(SOCKET.to_string()).chain(ring).collect::<Vec<_>>().join(",");
    with_jewel("Lethal Pride\nTimeless Jewel\nRadius: Large\nImplicits: 0\nCommanded leadership over 15191 warriors under Kaom\nPassives in radius are Conquered by the Karui\nHistoric", &nodes, SOCKET)
}
fn with_jewel(item: &str, nodes: &str, socket: u64) -> String {
    let xml = std::fs::read_to_string(repo().join("testing/fixtures/pob").join(BUILD)).unwrap();
    xml.replacen("<ItemSet id=\"1\"", &format!("<Item id=\"9\">\nRarity: UNIQUE\n{item}\n</Item>\n<ItemSet id=\"1\""), 1)
        .replacen("<Spec title=\"Endgame\">", &format!("<Spec title=\"Endgame\" nodes=\"{nodes}\"><Sockets><Socket nodeId=\"{socket}\" itemId=\"9\"/></Sockets>"), 1)
}
/// The same as an Assassin with Reclaimed Malevolence 6696, and nothing but the way from its socket to the Shadow's start.
const ZORATH_SOCKET: u64 = 41263;
const OPPORTUNISTIC: u64 = 19083;
fn zorath_build() -> String {
    let p = woke_builds::passives::Passives::load(&repo().join("renderer/public"), false).unwrap();
    let file: Value = serde_json::from_slice(&std::fs::read(repo().join("renderer/public/data/tree/timeless.json")).unwrap()).unwrap();
    let asc = file["asc"].as_array().unwrap().iter().find(|a| a[0] == "Assassin").unwrap();
    let start = asc[1].as_u64().unwrap();
    let links: HashMap<u64, Vec<u64>> = file["nodes"].as_array().unwrap().iter().map(|n| (n[0].as_u64().unwrap(), n[3].as_array().unwrap().iter().map(|x| x.as_u64().unwrap()).collect())).collect();
    use woke_builds::passives::Kind;
    let beside: HashSet<u64> = p.nodes.values().flat_map(|n| if n.id == start { n.out.clone() } else if n.out.contains(&start) { vec![n.id] } else { vec![] }).collect();
    let on = |id: &u64| p.nodes.get(id).is_some_and(|n| matches!(n.kind, Kind::Small | Kind::Notable | Kind::Key | Kind::Jewel));
    let (mut from, mut order, mut i) = (HashMap::from([(ZORATH_SOCKET, 0)]), vec![ZORATH_SOCKET], 0);
    while !beside.contains(&order[i]) { let id = order[i]; for n in links.get(&id).into_iter().flatten().filter(|n| on(n)) { if !from.contains_key(n) { from.insert(*n, id); order.push(*n) } } i += 1 }
    let (mut at, mut way) = (order[i], vec![]);
    while at != 0 { way.push(at.to_string()); at = from[&at] }
    let other = asc[3].as_array().unwrap().iter().map(|n| n.as_u64().unwrap()).find(|n| *n != OPPORTUNISTIC).unwrap();
    way.extend([start, OPPORTUNISTIC, other].map(|n| n.to_string()));
    with_jewel("Reclaimed Malevolence\nAssembled Eye Jewel\nImplicits: 0\nBinding 6696 souls to phylacteries to sustain Zorath", &way.join(","), ZORATH_SOCKET)
        .replacen("className=\"Witch\" ascendClassName=\"Elementalist\"", "className=\"Shadow\" ascendClassName=\"Assassin\"", 1)
}
fn use_build(p: &mut Play, name: &str, xml: String) {
    p.app.made.lock().unwrap().insert(name.into(), xml);
    let n = name.to_string();
    p.app.change(&mut |s| s["widgets"][1]["activeBuild"] = json!(n));
    p.until("the build", |s| s.build(name).is_some_and(|b| b.get().is_some()));
}
/// The seeds listed, from the top.
fn listed(p: &mut Play, all: &[u32]) {
    let at: Vec<f32> = all.iter().map(|n| f32::from(p.r.at(&format!("seed-{n}")).top())).collect();
    assert!(at.is_sorted(), "{all:?}: {at:?}");
}
fn timeless(p: &mut Play) {
    p.app.change(&mut |s| s["widgets"][0]["source"] = json!("pob"));
    use_build(p, "Juggernaut.xml", ring_build());
    p.r.click("Timeless");
    p.until("the rings", |s| matches!(s.rings, Got::Is(_)));
    p.r.wait("Lethal Pride");
    p.r.wait("Strength of Blood");
    p.r.wait("Near Stamina (yours)");
    for id in ["jewel", "conqueror", "socket"] { p.r.click(id); p.r.shot(&format!("timeless-{id}")); p.r.click(id) }
    p.words("add-stat", "damage");
    p.r.wait("options");
    p.r.shot("timeless-options");
    p.words("add-stat", "double damage");
    p.r.key("enter");
    p.until("a stat", |s| s.tool["timeless"]["wants"]["karui"].as_array().is_some_and(|w| w.len() == 1));
    p.words("add-stat", "to strength");
    p.r.key("enter");
    p.until("two", |s| s.tool["timeless"]["wants"]["karui"].as_array().is_some_and(|w| w.len() == 2) && s.scan.is_some() && s.scanning.is_none());
    p.r.wait("own-seed-15191");
    p.r.shot("timeless-seeds");
    // What another seed under the mouse gives, beside it; the window stays as it is.
    let row = p.r.at("seed-11690").center();
    let tall = p.r.at("jewels").size;
    p.r.hover(row);
    p.r.settle();
    assert_eq!(p.r.at("jewels").size, tall);
    p.r.shot("timeless-hover");
    // A click elsewhere closes the list of stats, and one on its box opens it again.
    p.r.click("add-stat");
    p.r.wait("options");
    p.r.click("must-1");
    p.r.gone("options");
    p.until("a must", |s| s.tool["timeless"]["wants"]["karui"][1]["must"] == true);
    p.words("worth-0-box", "300");
    p.r.key("enter");
    p.until("a worth", |s| s.tool["timeless"]["wants"]["karui"][0]["weight"] == 300);
    p.r.settle();
    // As today's lists them (timeless-seeds.spec.ts' picture).
    listed(p, &[17960, 16338, 12291, 14406, 16220, 10686, 12995, 15469, 15140, 10331, 10666, 11323, 11381, 12452]);
    p.r.click("price");
    p.until("prices", |s| s.seed(&scope(), 17960, woke_base::time::now_ms()).is_some_and(|x| matches!(x, Price::Listed(_))));
    p.r.wait("price-17960");
    // A passive of the ring says what the seed makes of it.
    let ring = p.r.at("ring");
    p.r.hover(ring.center() + gpui::point(gpui::px(-1.), gpui::px(-22.)));
    p.r.settle();
    assert!(p.r.any("ring-node"), "nothing under the mouse");
    p.r.hover(ring.center() + gpui::point(gpui::px(0.), gpui::px(-21.)));
    p.r.later(Duration::from_millis(600));
    p.r.shot("timeless-priced");
    // No build: every passive an Abyss jewel's seed reaches.
    p.r.click("source");
    p.r.click("Tags only");
    p.r.click("jewel");
    p.r.click("Destructive Aspiration");
    p.until("another jewel", |s| s.tool["timeless"]["jewel"] == "amanamu" && s.tool["source"] == "none");
    p.words("add-stat", "maximum life");
    p.r.key("enter");
    p.until("its seeds", |s| s.scan.as_ref().is_some_and(|x| x.0.jewel == woke_jewels::timeless::engine::Jewel::Amanamu) && s.scanning.is_none());
    p.r.wait("seeds");
    p.r.shot("timeless-abyss");
    let list = p.r.at("jewels").center();
    for _ in 0..20 { p.r.wheel(list, -10.) }
    p.r.click("more");
    p.r.shot("timeless-more");
    // Zorath's follows your way to the start.
    p.app.change(&mut |s| { s["widgets"][0]["source"] = json!("pob"); s["widgets"][0]["timeless"] = json!({ "wants": {} }) });
    use_build(p, "Zorath.xml", zorath_build());
    p.r.wait("Reclaimed Malevolence");
    p.words("add-stat", "from below");
    p.r.key("enter");
    p.until("Zorath's", |s| s.scan.as_ref().is_some_and(|x| x.0.jewel == woke_jewels::timeless::engine::Jewel::Zorath) && s.scanning.is_none());
    p.r.wait("own-seed-6696");
    let mine = p.r.at("own-pick-6696").center();
    p.r.hover(mine);
    p.r.later(Duration::from_millis(900));
    p.r.shot("timeless-zorath");
    p.r.click("Keep my ascendancy");
    p.r.wait("nothing");
    p.r.click("remove-0");
    p.r.gone("want-0");
    p.r.click("add-stat");
    p.r.click("option-0");
    p.until("another stat", |s| s.scan.as_ref().is_some_and(|x| !x.0.keys.is_empty()) && s.scanning.is_none());
    p.r.wait("seeds");
    p.r.shot("timeless-kept");
    p.r.click("trade-site");
}
/// The Showcase build with Grace and Hatred on, and a Vaal Haste, which is no aura.
fn eye(p: &mut Play) {
    p.r.open(1, None);
    let xml = std::fs::read_to_string(repo().join("testing/fixtures/pob").join(BUILD)).unwrap();
    let skill = "<Skill enabled=\"true\" label=\"\" slot=\"Body Armour\">";
    assert!(xml.contains(skill));
    let gem = |n: &str| format!("<Gem enabled=\"true\" nameSpec=\"{n}\" level=\"20\" quality=\"0\"/>");
    use_build(p, "Auras.xml", xml.replace(skill, &format!("{skill}{}{}{}", gem("Grace"), gem("Hatred"), gem("Vaal Haste"))));
    let grace = "mod-+#% chance to Suppress Spell Damage while affected by Grace";
    p.until("the mods", |s| matches!(s.mods, Got::Is(_)));
    p.r.wait("group-Grace");
    p.r.wait("aura-Hatred");
    assert!(!p.r.any("aura-Haste"));
    p.r.wait("Auras · 2 auras");
    p.r.shot("eye");
    // One off, another on, by the keyboard.
    p.r.click("aura-Hatred");
    p.until("off", |s| s.eye["offAuras"] == json!(["Hatred"]));
    p.r.gone("group-Hatred");
    p.r.click("add-open");
    p.r.wait("add-Hatred");
    p.r.shot("eye-adding");
    for l in ["p", "r"] { p.r.key(l) }
    p.r.settle();
    p.r.gone("add-Hatred");
    p.r.key("down");
    p.r.key("enter");
    p.until("typed", |s| s.eye["auras"] == json!(["Precision"]));
    p.r.wait("group-Precision");
    // The list stays for the next one, which is clicked.
    p.r.click("add-Hatred");
    p.until("back", |s| s.eye["offAuras"] == json!([]));
    p.r.key("escape");
    p.r.wait("add-open");
    p.r.gone("add-list");
    // Two mods, one with a lowest roll.
    p.r.click(grace);
    p.until("one", |s| s.eye["picks"].as_array().unwrap().len() == 1);
    let least = grace.replacen("mod-", "least-", 1) + "-box";
    p.words(&least, "14");
    p.r.key("enter");
    p.until("its roll", |s| s.eye["picks"][0]["min"] == 14);
    p.r.wait("1 of 1");
    p.r.click("mod-Damage Penetrates #% Cold Resistance while affected by Hatred");
    p.r.wait("2 of 2");
    p.r.wait("Price check");
    let line = p.r.at(&grace.replacen("mod-", "line-", 1)).center();
    p.r.hover(line);
    p.r.later(Duration::from_millis(900));
    p.r.shot("eye-picked");
    let need = p.r.at("need");
    p.r.left(gpui::point(need.left() + gpui::px(12.), need.center().y));
    p.until("one of them", |s| s.eye["atLeast"] == 1);
    p.r.wait("Search on trade");
    p.r.shot("eye-some");
    // Kept under a name, cleared and loaded.
    p.r.click("saved");
    p.r.wait("saved-list");
    for l in ["x", "y"] { p.r.key(l) }
    p.r.click("save-set");
    p.until("kept", |s| s.eye["saved"][0]["name"] == "xy" && s.eye["saved"][0]["auras"] == json!(["Hatred", "Grace", "Precision"]));
    p.r.click("clear-picks");
    p.until("cleared", |s| s.eye["picks"] == json!([]) && s.eye["atLeast"].is_null());
    p.r.click("aura-Precision");
    p.r.click("saved");
    p.r.click("saved-xy");
    p.until("loaded", |s| s.eye["picks"].as_array().unwrap().len() == 2 && s.eye["atLeast"] == 1);
    p.r.wait("group-Precision");
    // A menu that was just shut by the same press stays shut.
    std::thread::sleep(Duration::from_millis(450));
    p.r.click("saved");
    p.r.shot("eye-saved");
    p.r.wait("remove-xy");
    p.r.click("remove-xy");
    p.until("gone", |s| s.eye["saved"] == json!([]));
    p.r.back(7);
    p.r.gone("saved-list");
    // From the search: that mod, with its aura.
    p.r.open(1, Some(json!({ "saved": "mod:Damage Penetrates #% Lightning Resistance while affected by Wrath" })));
    p.until("asked for", |s| s.eye["auras"].as_array().unwrap().contains(&json!("Wrath")) && s.eye["picks"].as_array().unwrap().len() == 3);
    p.r.open(1, Some(json!({ "saved": "aura:Clarity" })));
    p.r.wait("group-Clarity");
    p.r.settle();
    p.r.shot("eye-search");
    p.r.click("save-search");
    p.r.wait("save-box");
    assert!(p.r.back(7));
    p.app.change(&mut |s| s["widgets"][1]["activeBuild"] = json!(BUILD));
}
/// How long each step takes until the window has it: testing/perf/jewels-speed.spec.ts times today's. Off screen the
/// work of other threads runs on this one too, so it's the worst case.
fn speed(p: &mut Play, poe2: bool) {
    p.app.change(&mut |s| { s["widgets"][0]["source"] = json!("none"); s["widgets"][2]["source"] = json!("class"); s["widgets"][4]["auras"] = json!(["Grace", "Hatred"]); s["widgets"][1]["activeBuild"] = Value::Null });
    p.r.settle();
    enum Go { Open(usize), Click(&'static str), Key(&'static str) }
    use Go::*;
    let grace = format!("mod-{}", "+#% chance to Suppress Spell Damage while affected by Grace");
    let one = |p: &mut Play, name: &str, go: Go, there: &str| {
        std::thread::sleep(Duration::from_millis(450));
        p.r.settle();
        let at = if let Click(what) = go { p.r.at(what).center() } else { Default::default() };
        let start = Instant::now();
        match go { Open(i) => p.r.open_now(i, None), Click(_) => p.r.left(at), Key(k) => p.r.key(k) }
        let pressed = start.elapsed();
        let (mut longest, mut drawn) = (Duration::ZERO, false);
        while !drawn {
            let (now, took) = p.r.once(there);
            (drawn, longest) = (now, longest.max(took));
            assert!(start.elapsed() < Duration::from_secs(20), "{name}");
            if !drawn { std::thread::sleep(Duration::from_millis(1)); p.r.with(|_, _, _| ()) }
        }
        println!("{} {name:<24} there {:7.1}  the press itself {:5.1}  longest drawing {:6.1}", p.r.tag, start.elapsed().as_secs_f64() * 1000., pressed.as_secs_f64() * 1000., longest.as_secs_f64() * 1000.);
    };
    one(p, "open, first time", Open(0), "add-tags");
    one(p, "all the tags", Click("add-tags"), "tag-browser");
    one(p, "Rare jewels", Click("Rare jewels"), "Prefixes");
    p.words("find-mod", "");
    one(p, "its search", Key("a"), "search-note");
    if poe2 { return one(p, "Pale Sovereign", Click("Pale Sovereign"), "tag-Attack") }
    one(p, "Forbidden", Click("Forbidden Flame and Flesh"), "pair-Bastion of Elements");
    one(p, "Timeless", Click("Timeless"), "ring");
    p.words("add-stat", "double damag");
    one(p, "a stat typed", Key("e"), "option-0");
    one(p, "its seeds", Key("enter"), "seeds");
    one(p, "Watcher's Eye", Open(1), &grace);
}
fn scope() -> Scope { Scope { jewel: woke_jewels::timeless::engine::Jewel::Karui, conquerors: vec!["kaom".into()], max_div: None } }

pub fn main() {
    let out = PathBuf::from(std::env::args().nth(1).expect("jewels_window <out folder>"));
    let only = std::env::args().nth(2).unwrap_or_default();
    let (public, icons) = (repo().join("renderer/public"), repo().join("testing/fixtures/icons"));
    woke_ui::art::set_fetch(move |url| std::fs::read(icons.join(url.split_once("poecdn.com/")?.1)).ok());
    woke_panel::item_tip::set_data_root(public.clone());
    let data = [woke_core::Game::Poe1, woke_core::Game::Poe2].map(|g| Arc::new(GameData::load(&public, g).unwrap()));
    let clients = [false, true].map(|poe2| Client::with(ClientOptions { poe2, ..Default::default() }, Box::new(TradeSite::default()), Box::new(SystemClock::default())));
    let site = Arc::new(Site { data, clients });
    for poe2 in [false, true] {
        let mut p = play(out.clone(), &site, poe2);
        if !poe2 && (only.is_empty() || only == "eye") { eye(&mut p) }
        if only == "eye" { println!("eye: done"); continue }
        if only == "speed" { speed(&mut p, poe2); std::mem::forget(p); continue }
        p.r.open(0, None);
        if only.is_empty() || only == "megalo" { megalo(&mut p, poe2) }
        if poe2 && (only.is_empty() || only == "pale") { pale(&mut p) }
        if !poe2 && (only.is_empty() || only == "forbidden") { forbidden(&mut p) }
        if only.is_empty() || only == "rare" { rare(&mut p, poe2) }
        if !poe2 && (only.is_empty() || only == "timeless") { timeless(&mut p) }
        println!("{}: done", p.r.tag);
    }
}
}
