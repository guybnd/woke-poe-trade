//! The Craft window off screen with real items, in both games: `craft_window <out folder> [poe1|poe2] [window|currencies|changes|bench|replace|sockets|outcomes|essences|skills|marks]`.
//! On Linux. It's worked as a player does, and a step that does nothing fails it.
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
use std::io::Read;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use woke_craft::bench::{Bench, View};
use woke_craft::feature::{Craft, Do, Edit, KIND, State, TARGET};
use woke_craft::ui::CraftWindow;
use woke_feature::*;
use woke_net::prices::book::PriceBook;
use woke_settings::Game;
use woke_ui::parts::{item::Named, popup::{Entry, Popups, open_menu}};

fn here(to: &str) -> PathBuf { PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(to) }
fn public() -> PathBuf { here("../../../../renderer/public") }

#[derive(Default)]
struct Fake { settings: Mutex<Arc<Value>> }
impl App for Fake {
    fn settings(&self) -> Arc<Value> { self.settings.lock().unwrap().clone() }
    fn change(&self, f: &mut dyn FnMut(&mut Value)) { let mut s = self.settings.lock().unwrap(); let mut v = (**s).clone(); f(&mut v); *s = Arc::new(v) }
    fn ask(&self, _: Option<Game>, op: &str, _: &Value) -> Asked { panic!("{op}") }
    fn read_back(&self, _: &str, _: Option<i64>, _: u64, _: u64) -> Vec<(String, Option<i64>)> { vec![] }
    fn chat(&self, _: &str) -> u32 { 0 }
    fn search_stash(&self, _: &str) {}
    fn sound(&self, _: Sound) {}
    fn open(&self, _: &str, _: Value) {}
    fn link(&self, _: &str) {}
    fn alert(&self, _: &str, _: &str) {}
    fn tell_page(&self, _: &str, _: Value) {}
    fn data_root(&self, _: Game) -> PathBuf { public() }
    fn log(&self, line: &str) { println!("log: {line}") }
}
struct Items(woke_panel::Names);
impl woke_ui::parts::item::Items for Items {
    fn picture(&self, of: &Named) -> Option<String> { self.0.picture(of) }
    fn tip(&self, of: &Named, w: &mut gpui::Window, cx: &mut gpui::App) -> gpui::AnyView { self.0.tip(of, w, cx) }
    fn is(&self, what: woke_ui::parts::item::Is, name: &str) -> bool { self.0.is(what, name) }
    fn bases(&self, unique: &str) -> Vec<String> { self.0.bases(unique) }
    fn menu(&self, _: &Named, more: Vec<Entry>, at: gpui::Point<gpui::Pixels>, popups: &gpui::Entity<Popups>, _: &mut gpui::Window, cx: &mut gpui::App) { open_menu("item-menu", more, at, popups, cx) }
}
fn copies(poe2: bool) -> Vec<String> {
    let mut out = String::new();
    flate2::read::GzDecoder::new(std::fs::File::open(here("../../goldens").join(if poe2 { "parser-poe2.ndjson.gz" } else { "parser-poe1.ndjson.gz" })).unwrap()).read_to_string(&mut out).unwrap();
    out.lines().skip(1).map(|l| serde_json::from_str::<Value>(l).unwrap()["text"].as_str().unwrap().to_owned()).collect()
}
fn find(all: &[String], has: &[&str], not: &[&str]) -> String { all.iter().find(|t| has.iter().all(|h| t.contains(h)) && !not.iter().any(|n| t.contains(n))).unwrap_or_else(|| panic!("no item with {has:?}")).clone() }

struct Play { h: Handle<Craft>, r: Run, all: Features, app: Arc<Fake> }
impl Play {
    fn new(out: PathBuf, poe2: bool, screen: (f32, f32)) -> Play {
        let game = if poe2 { Game::Poe2 } else { Game::Poe1 };
        let app = Arc::new(Fake::default());
        let mut entry = <CraftWindow as woke_window::Body>::first(poe2);
        for (k, v) in json!({ "wmId": 3, "wmType": KIND, "wmWants": "show" }).as_object().unwrap() { entry[k] = v.clone() }
        *app.settings.lock().unwrap() = Arc::new(json!({ "widgets": [entry] }));
        let all = Features::new(app.clone(), Played::new(game, "Mirage"));
        let h = all.add(move || Craft::with(Some(7), Duration::from_secs(70)));
        all.settings(&|_| true);
        let text = json!([{ "type": "Currency", "lines": [{ "name": "Divine Orb", "chaos": 200 }, { "name": "Exalted Orb", "chaos": 10 }, { "name": "Orb of Annulment", "chaos": 24 }, { "name": "Orb of Alteration", "chaos": 0.2 }] }]).to_string();
        all.prices(Arc::new(PriceBook::read(text, "Mirage", poe2, 1e12).unwrap()));
        let mut r = Run::new(out, if poe2 { "poe2" } else { "poe1" }, poe2, screen, vec![entry], { let h = h.clone(); move |a| a.add(move |at, w, cx| CraftWindow::new(at, h.clone(), w, cx)) });
        r.open(0, None);
        Play { h, r, all, app }
    }
    fn until(&mut self, what: &str, f: impl Fn(&State) -> bool) -> Arc<State> {
        let end = Instant::now() + Duration::from_secs(20);
        loop {
            if let Some(s) = self.h.state().filter(|s| f(s)) { self.r.settle(); return s }
            assert!(Instant::now() < end, "{}: {what}", self.r.tag);
            std::thread::sleep(Duration::from_millis(2));
            // The window may have more to send once it hears of what was done.
            self.r.settle();
        }
    }
    fn b(&self) -> Arc<Bench> { self.h.state().unwrap().bench.clone().unwrap() }
    /// Does it, and waits for the item it makes.
    fn makes(&mut self, what: &str, f: impl FnOnce(&mut Run)) -> Arc<Bench> { let rev = self.b().rev; f(&mut self.r); self.until(what, |s| s.bench.as_ref().is_some_and(|b| b.rev != rev)).bench.clone().unwrap() }
    fn hand(&mut self, what: &str, f: impl FnOnce(&mut Run), is: impl Fn(&Bench) -> bool) -> Arc<Bench> { f(&mut self.r); self.until(what, |s| s.bench.as_ref().is_some_and(|b| is(b))).bench.clone().unwrap() }
    fn copy(&mut self, text: &str) -> Arc<Bench> {
        let run = self.h.state().and_then(|s| s.bench.as_ref().map(|b| b.run));
        self.all.told(topics::ITEM, &json!({ "target": TARGET, "text": text, "position": { "x": 5, "y": 5 }, "screen": { "w": 1280, "h": 720 } }));
        self.until("read", |s| s.bench.as_ref().is_some_and(|b| Some(b.run) != run)).bench.clone().unwrap()
    }
    /// How long one drawing takes with the mouse moving on it: the middle of some. A move draws twice.
    fn speed(&mut self, what: &str) {
        let at = self.r.at("card").center();
        let mut all: Vec<f64> = (0..15).map(|n| { let from = Instant::now(); self.r.hover(gpui::point(at.x + gpui::px(n as f32), at.y)); from.elapsed().as_secs_f64() * 500. }).collect();
        all.sort_by(f64::total_cmp);
        println!("{} {what}: drawn in {:.1} ms (worst {:.1})", self.r.tag, all[7], all[14]);
    }
}

fn mid(b: gpui::Bounds<gpui::Pixels>) -> gpui::Point<gpui::Pixels> { b.center() }
fn off(p: gpui::Point<gpui::Pixels>, x: f32, y: f32) -> gpui::Point<gpui::Pixels> { gpui::point(p.x + gpui::px(x), p.y + gpui::px(y)) }

/// `part`: one of them only, so they can run at the same time.
fn play(out: PathBuf, poe2: bool, part: Option<&str>) {
    let all = copies(poe2);
    let mut p = Play::new(out, poe2, (1920., 1080.));
    let body = &["Item Class: Body Armours", "{ Prefix Modifier"];
    let not = &["Corrupted", "Mirrored", "Unidentified", "Fractured", "fractured", "desecrated"];
    let rolls = |t: &String| t.lines().any(|l| woke_craft::rolls::rolls(l).iter().any(|r| r.hi - r.lo > 5. * r.step) && l.contains('('));
    let rare = all.iter().find(|t| t.contains(body[0]) && t.contains("Rarity: Rare") && t.contains(body[1]) && !not.iter().any(|n| t.contains(n)) && rolls(t)).expect("a rare with rolls").clone();
    let on = |x: &str| part.is_none_or(|p| p == x);
    if on("window") { window(&mut p, &all, &rare) }
    if on("currencies") { if poe2 { poe2_only(&mut p, &all) } catalysts(&mut p, poe2, &all) }
    if on("changes") { replaces(&mut p, &rare); corrupts(&mut p, &all); corrupted(&mut p, &rare) }
    if on("bench") && !poe2 { bench(&mut p, &rare, &all) }
    if on("replace") { by_hand(&mut p, &rare); if poe2 { let sword = find(&all, &["Critical", "Attacks per Second", "Rarity: Rare", "{ Prefix"], not); numbers(&mut p, &sword) } }
    if on("runes") && poe2 { runes(&mut p) }
    if on("sockets") { sockets(&mut p, poe2) }
    if on("outcomes") { outcomes(&mut p, poe2, &all) }
    if on("essences") { essences(&mut p, poe2, &rare, &all) }
    if on("marks") { marks(&mut p, poe2, &all) }
    if on("skills") { skills(&mut p, poe2, &all) }
    let _ = &p.app;
}
/// Into the search: its middle can be one of its buttons.
fn type_in(p: &mut Play) { let at = p.r.at("mod-search"); p.r.left(gpui::point(at.left() + gpui::px(60.), at.center().y)) }
/// The sockets from every way in, runes past what the game allows, one changed for another, and what a search finds.
fn sockets(p: &mut Play, poe2: bool) {
    p.h.act(Do::Start(if poe2 { "Sapphire Ring" } else { "Coral Ring" }.into(), 81));
    p.until("a ring", |s| s.bench.is_some());
    p.r.shot("implicit");
    assert!(p.r.find("implicits").is_some());
    let base = if poe2 { "Massive Mitts" } else { "Titan Gauntlets" };
    p.h.act(Do::Start(base.into(), 81));
    p.until("gloves", |s| s.bench.as_ref().is_some_and(|b| b.item.base == base));
    let h = p.h.clone();
    p.makes("rare", |_| h.act(Do::Rarity(woke_craft::item::Rarity::Rare)));
    if p.b().pick.is_some() { p.h.act(Do::LetGo); p.until("let go", |s| s.bench.as_ref().is_some_and(|b| b.pick.is_none())); }
    p.r.shot("start");
    assert!(p.r.find("implicits").is_none() && p.r.find("tab-Sockets").is_some() == poe2);
    let look = |p: &mut Play, word: &str| {
        if p.r.find("clear").is_some() { p.r.click("clear") }
        type_in(p);
        for k in word.chars() { p.r.key(k.to_string().leak()) }
        p.r.settle();
        p.r.shot(&format!("search-{word}"));
    };
    if !poe2 { look(p, "cannot"); look(p, "life"); return }
    let to_mods = |p: &mut Play| { p.r.click("tab-Modifiers"); p.until("the mods", |s| s.bench.as_ref().is_some_and(|b| b.view == View::Mods)); };
    let to_sockets = |p: &mut Play, from: &str| { p.r.click(from); p.until("the sockets", |s| s.bench.as_ref().is_some_and(|b| b.view == View::Sockets)); };
    to_sockets(p, "tab-Sockets"); to_mods(p);
    to_sockets(p, "runes"); to_mods(p);
    let had = p.b().item.sockets;
    to_sockets(p, if had > 0 { "free-0" } else { "next-0" });
    p.r.shot("sockets");
    // One after the other, more than the game's three.
    let put = |p: &mut Play, rune: &str| { let at = p.r.at(&format!("rune-{rune}")); let all = p.r.all("put"); all.into_iter().find(|b| b.top() < at.center().y && b.bottom() > at.center().y && b.left() > at.left() && b.right() <= at.right() + gpui::px(1.)).expect("its button").center() };
    for r in ["Serle's Triumph", "Perfect Body Rune", "Perfect Desert Rune", "Perfect Storm Rune"] { let at = put(p, r); p.makes(r, |x| x.left(at)); }
    assert_eq!((p.b().item.sockets, p.b().item.runes.len()), (4, 4));
    p.r.shot("four");
    assert!(p.r.find("next-0").is_some());
    p.r.click("socket-1");
    p.r.hover(gpui::point(gpui::px(700.), gpui::px(8.)));
    p.r.settle();
    p.r.shot("change");
    let at = put(p, "Perfect Iron Rune");
    let b = p.makes("another in its place", |r| r.left(at));
    assert_eq!((b.item.runes.iter().map(|r| &**r).collect::<Vec<_>>(), b.item.sockets), (vec!["Serle's Triumph", "Perfect Iron Rune", "Perfect Desert Rune", "Perfect Storm Rune"], 4));
    p.r.shot("changed");
    look(p, "serl");
    assert!(p.r.find("rune-Serle's Triumph").is_some());
    to_mods(p);
    p.r.settle();
    p.r.shot("search-serl-mods");
    assert!(p.r.find("rune-Serle's Triumph").is_some());
    look(p, "life");
    p.r.click("clear");
}
/// What the currency in hand does is at the top, on a unique and in the mods' lists.
fn outcomes(p: &mut Play, poe2: bool, all: &[String]) {
    let hold = |p: &mut Play, id: &str| { let h = p.h.clone(); p.hand(id, |_| h.act(Do::PickUp(id.into())), |b| b.held && b.action().is_some_and(|a| &*a.id == id)); p.r.settle() };
    let unique = if poe2 { include_str!("../../../../../testing/fixtures/poe2/UniqueBriskwrapCorrupted3Sockets.txt").to_owned() } else { find(all, &["Rarity: Unique", "Item Class: Body Armours", "{ Unique"], &["Corrupted", "Unidentified", "Mirrored"]) };
    p.copy(&unique);
    p.r.shot("unique");
    for id in if poe2 { &["cultivate", "architect"][..] } else { &["vaal"][..] } {
        hold(p, id);
        p.r.shot(&format!("unique-{id}"));
        let name = p.b().action().unwrap().name.clone();
        let its = p.r.at(&format!("block-{name}"));
        // What isn't in sight has no place.
        assert!(p.r.find("rolls-head").is_none_or(|o| o.top() > its.top()) && p.b().blocks.iter().filter(|b| *b.currency != *name).all(|b| p.r.find(&format!("block-{}", b.currency)).is_none_or(|o| o.top() > its.top())), "{id}");
    }
    hold(p, "divine");
    if poe2 {
        p.h.act(Do::LetGo);
        p.until("let go", |s| s.bench.as_ref().is_some_and(|b| b.pick.is_none()));
        p.r.click("free-0");
        p.until("the sockets", |s| s.bench.as_ref().is_some_and(|b| b.view == View::Sockets));
        p.r.settle();
        p.r.shot("unique-sockets");
        let top = p.r.at("sockets-head").top();
        assert!(p.r.find("rolls-head").is_none_or(|o| o.top() > top));
    }
    let rare = find(all, &["Item Class: Body Armours", "Rarity: Rare", "{ Prefix"], &["Corrupted", "Mirrored", "Unidentified", "Fractured", "fractured", "desecrated"]);
    p.copy(&rare);
    // One whose modifier only it gives: those stand last in the list.
    let b = p.b();
    let key = b.lists.iter().flat_map(|l| &l.rows).map(|r| &r.of.key).filter(|k| woke_craft::rows::essences_for(k, &b.pool).iter().any(|x| b.essences.iter().any(|e| e.1 && e.0.essence == x.essence))).last().expect("an essence with a modifier of its own").clone();
    let h = p.h.clone();
    p.hand("an essence", |_| h.act(Do::EssenceOf(key)), |b| b.held && b.pick.as_ref().is_some_and(|p| p.essence.is_some()));
    p.r.settle();
    p.r.shot("essence");
    assert!(p.r.find("given").is_some());
    for id in ["annul", "chaos"] { hold(p, id); p.r.shot(id) }
}
/// What the currency in hand would do to each mod stands on the item: those that can go and how likely, the one a Whittling takes, the side it adds to.
fn marks(p: &mut Play, poe2: bool, all: &[String]) {
    use woke_craft::pool::Gen;
    let hold = |p: &mut Play, id: &str, omens: &[&'static str]| {
        let h = p.h.clone();
        if p.b().pick.is_some() { h.act(Do::LetGo); p.until("let go", |s| s.bench.as_ref().is_some_and(|b| b.pick.is_none())); }
        p.hand(id, |_| h.act(Do::PickUp(id.into())), |b| b.held && b.action().is_some_and(|a| &*a.id == id));
        for o in omens { p.hand(o, |_| h.act(Do::Omen(o)), |b| b.omens.iter().any(|x| x.1 && x.0.name == *o)); }
        p.r.settle();
        let b = p.b();
        assert!(b.shows.fates.iter().all(|f| p.r.find(&format!("fate-{}", f.at)).is_some()), "{id}: each mark is drawn");
        println!("{} {id} {omens:?}: {:?} {:?}", p.r.tag, b.shows.fates, b.shows.adding);
        p.r.shot(&format!("marks-{}{}{}", if &*b.item.class == "Rings" { "ring-" } else if b.item.rarity == woke_craft::item::Rarity::Unique { "unique-" } else { "" }, id.replace(':', "-"), omens.iter().map(|o| format!("-{}", o.rsplit(' ').nth(if o.contains("Sinistral") || o.contains("Dextral") { 1 } else { 0 }).unwrap().to_lowercase())).collect::<String>()));
    };
    let not = ["Corrupted", "Mirrored", "Unidentified", "Fractured", "fractured", "desecrated"];
    if poe2 {
        let listed: Vec<Value> = serde_json::from_str(include_str!("../tests/all/listed.json")).unwrap();
        let sword = listed.iter().find(|l| l["base"] == "Greatsword").unwrap()["text"].as_str().unwrap().replace("{class}", "Item Class: Two Hand Swords");
        p.copy(&sword);
        for (id, omens) in [("chaos", &["Omen of Whittling"][..]), ("chaos", &["Omen of Dextral Erasure", "Omen of Whittling"]), ("chaos", &[]), ("annul", &["Omen of Sinistral Annulment"])] { hold(p, id, omens) }
        let sword = find(all, &["Attacks per Second", "Rarity: Rare", "{ Prefix", "{ Suffix"], &not);
        p.copy(&sword);
        for (id, omens) in [("fracture", &[][..]), ("chaos", &["Omen of Whittling"]), ("bone:preserved-jawbone", &[]), ("forge-iron", &[])] { hold(p, id, omens) }
        let ring = find(all, &["Item Class: Rings", "Rarity: Rare", "{ Prefix", "Fire Resistance"], &not);
        p.copy(&ring);
        for id in ["exalt", "flux-chaos", "catalyst", "annul", "fracture"] { hold(p, id, &[]) }
        // An omen under the mouse, not on yet.
        hold(p, "chaos", &[]);
        let at = mid(p.r.at("omen-Omen of Whittling"));
        p.r.hover(at);
        p.r.settle();
        assert!(p.r.find("level-0").is_some() && p.b().omens.iter().all(|o| !o.1), "tried, not on");
        p.r.shot("marks-hover-whittling");
        p.r.hover(gpui::point(gpui::px(2.), gpui::px(2.)));
        p.r.settle();
        assert!(p.r.find("level-0").is_none(), "as before");
        hold(p, "chaos", &["Omen of Whittling"]);
        // Its catalyst quality stays in sight beside the levels.
        for id in ["catalyst", "chaos"] { hold(p, id, &[]); if id == "catalyst" { let (h, rev) = (p.h.clone(), p.b().rev); p.makes("quality", |_| h.act(Do::On(rev, Edit::Slam(None)))); } }
        hold(p, "chaos", &["Omen of Whittling"]);
        // Two of the lowest level, either of which can go.
        p.copy(&sword);
        let b = p.b();
        let on = |m: &woke_craft::pool::CraftMod| b.item.mods.iter().any(|x| x.data.as_ref().is_some_and(|d| d.family == m.family));
        let low: Vec<_> = b.pool.mods.iter().filter(|m| m.level == 1 && m.side == Gen::Suffix && !on(m)).fold(vec![], |mut l: Vec<std::sync::Arc<woke_craft::pool::CraftMod>>, m| { if l.len() < 2 && l.iter().all(|x| x.family != m.family) { l.push(m.clone()) } l });
        for m in low { let (h, rev) = (p.h.clone(), p.b().rev); p.makes("low", |_| h.act(Do::On(rev, Edit::Add(m, Default::default())))); }
        hold(p, "chaos", &["Omen of Whittling"]);
        p.r.shot("marks-tied");
        let amulet = find(all, &["Item Class: Amulets", "Rarity: Unique"], &["Corrupted", "Mirrored", "Unidentified"]);
        p.copy(&amulet);
        // One of the catalysts that does something for it.
        let ids: Vec<String> = p.b().rail.iter().flat_map(|o| o.grades.iter()).map(|g| g.id.to_string()).filter(|id| id.starts_with("catalyst")).collect();
        let fits = ids.into_iter().find(|id| { let b = p.b(); let a = woke_craft::actions::action(b.item.game, id).unwrap(); !woke_craft::fates::fates(&b.item, &b.pool, None, &woke_craft::engine::outcome(&b.item, &b.pool, a, &[])).is_empty() }).expect("a catalyst for it");
        hold(p, &fits, &[]);
        return
    }
    let rare = all.iter().find(|t| t.contains("Item Class: Body Armours") && t.contains("Rarity: Rare") && t.contains("{ Prefix") && !not.iter().any(|n| t.contains(n))).unwrap();
    p.copy(rare);
    for id in ["exalt", "annul", "chaos", "bench:three"] { hold(p, id, &[]) }
    // A bench modifier that locks a side.
    let b = p.b();
    if b.item.mods.iter().filter(|m| m.side == Gen::Suffix).count() > 2 { let at = b.item.mods.iter().position(|m| m.side == Gen::Suffix).unwrap(); let (h, rev) = (p.h.clone(), b.rev); p.makes("room", |_| h.act(Do::On(rev, Edit::TakeOff(at)))); }
    hold(p, "bench", &[]);
    let b = p.b();
    let m = b.pool.bench.iter().find(|m| &*m.text == "Prefix Modifiers cannot be changed").expect("the bench's lock").clone();
    let (h, rev) = (p.h.clone(), b.rev);
    p.makes("locked", |_| h.act(Do::On(rev, Edit::Add(m, woke_craft::edits::Comes { crafted: true, ..Default::default() }))));
    for id in ["annul", "divine", "scour"] { hold(p, id, &[]) }
}
/// The essences' list beside their icon: open on hover, one picked, the icon stays at it, the wheel, the keys and the search.
fn essences(p: &mut Play, poe2: bool, rare: &str, all: &[String]) {
    p.copy(rare);
    if p.b().pick.is_some() { p.h.act(Do::LetGo); p.until("let go", |s| s.bench.as_ref().is_some_and(|b| b.pick.is_none())); }
    let away = |p: &mut Play| { p.r.hover(gpui::point(gpui::px(2.), gpui::px(2.))); p.r.later(Duration::from_millis(400)); assert!(p.r.find("rail-menu").is_none(), "the list shuts") };
    let open = |p: &mut Play| { let at = mid(p.r.at("orb-essences")); p.r.hover(at); p.r.later(Duration::from_millis(300)); p.r.wait("rail-menu"); };
    assert!(p.r.find("essences-head").is_none(), "nothing of them under the item");
    open(p);
    p.r.shot("list");
    p.speed("the essences' list");
    open(p);
    // Nothing picked yet: a click leaves the list, and takes nothing.
    p.r.click("orb-essences");
    assert!(p.r.find("rail-menu").is_some() && p.b().pick.is_none());
    let b = p.b();
    let rank = if poe2 { "Perfect" } else { "Screaming" };
    let e = b.essences.iter().find(|e| e.1 && woke_craft::rows::essence_rank(&e.0.essence) == rank && p.r.find(&format!("ess-{}-{}", e.0.side.word(), e.0.essence)).is_some()).expect("one the item takes").0.clone();
    let id = format!("ess-{}-{}", e.side.word(), e.essence);
    let to = mid(p.r.at(&id));
    p.r.hover(to);
    let has = |b: &Bench, name: &str| b.held && b.pick.as_ref().and_then(|x| x.essence.as_ref()).is_some_and(|x| &*x.essence == name);
    p.hand("an essence", |r| r.click(&id), |b| has(b, &e.essence));
    away(p);
    p.r.shot("held");
    p.h.act(Do::LetGo);
    p.until("let go", |s| s.bench.as_ref().is_some_and(|b| b.pick.is_none()));
    // The icon is at it now: a click takes it, the wheel another rank.
    p.hand("the same again", |r| r.click("orb-essences"), |b| has(b, &e.essence));
    let at = mid(p.r.at("orb-essences"));
    p.hand("another rank", |r| r.wheel(at, -1.), |b| b.held && !has(b, &e.essence));
    p.h.act(Do::LetGo);
    p.until("let go", |s| s.bench.as_ref().is_some_and(|b| b.pick.is_none()));
    away(p);
    // By keyboard: Tab to the icon from the one over it, Enter for the list, Tab into it, Enter takes one.
    let last = format!("orb-{}", p.b().rail.last().expect("a currency").id);
    let other = all.iter().find(|t| t.contains("Item Class: Body Armours") && t.contains("Rarity: Normal") && !t.contains("Corrupted") && !t.contains("Unidentified")).expect("a white one").clone();
    let stops = (10..60).find(|n| {
        p.r.click(&last);
        p.h.act(Do::LetGo);
        p.r.settle();
        for _ in 0..*n { p.r.key("tab") }
        p.r.key("enter");
        p.r.settle();
        let open = p.r.find("essence-list").is_some();
        if !open { p.r.key("escape"); p.copy(&other); p.copy(rare); }
        open
    });
    assert!(stops.is_some(), "the keyboard never got there");
    p.r.key("tab");
    p.r.shot("keys");
    // A press beside it shuts it.
    p.r.click("mod-search");
    assert!(p.r.find("rail-menu").is_none(), "a press beside the list shuts it");
    for _ in 0..stops.unwrap() { if p.r.find("rail-menu").is_some() { break } p.r.click(&last); p.h.act(Do::LetGo); p.r.settle(); for _ in 0..stops.unwrap() { p.r.key("tab") } p.r.key("enter"); p.r.settle(); }
    p.r.key("tab");
    p.hand("by keyboard", |r| r.key("enter"), |b| b.held && b.pick.as_ref().is_some_and(|x| x.essence.is_some()));
    assert!(p.r.find("rail-menu").is_none());
    p.h.act(Do::LetGo);
    p.until("let go", |s| s.bench.as_ref().is_some_and(|b| b.pick.is_none()));
    type_in(p);
    for k in if poe2 { ["b", "o", "d", "y"] } else { ["r", "e", "e", "d"] } { p.r.key(k) }
    p.r.settle();
    p.r.shot("search-essence");
    assert!(p.r.find("essences-head").is_some(), "a search shows the essences it finds");
    p.r.click("clear");
    // An item that takes some now, and a white one.
    for (name, rarity) in [("magic", "Rarity: Magic"), ("normal", "Rarity: Normal")] {
        let Some(t) = all.iter().find(|t| t.contains("Item Class: Body Armours") && t.contains(rarity) && !["Corrupted", "Mirrored", "Unidentified"].iter().any(|n| t.contains(n))) else { continue };
        p.copy(t);
        open(p);
        p.r.shot(name);
        away(p);
    }
}
/// Scrolls the suffixes down until the words are whole in sight: what isn't has no place.
fn in_sight(p: &mut Play, words: &str) -> gpui::Bounds<gpui::Pixels> {
    for _ in 0..40 {
        if let Some(at) = p.r.find(words).filter(|b| b.bottom() < gpui::px(980.)) { return at }
        p.r.wheel(gpui::point(gpui::px(1500.), gpui::px(700.)), -3.);
        p.r.settle();
    }
    p.r.shot("not-in-sight");
    panic!("{}: {words} never came in sight", p.r.tag)
}
/// A rune's modifiers: apart, and among the item's own once it is in.
fn runes(p: &mut Play) {
    p.until("bases", |s| s.bases.is_some());
    p.h.act(Do::Start("Stocky Mitts".into(), 82));
    p.until("gloves", |s| s.bench.as_ref().is_some_and(|b| b.item.base == "Stocky Mitts"));
    p.h.act(Do::Rarity(woke_craft::item::Rarity::Rare));
    p.until("rare", |s| s.bench.as_ref().is_some_and(|b| b.item.rarity == woke_craft::item::Rarity::Rare));
    if p.b().pick.is_some() { p.h.act(Do::LetGo); p.until("let go", |s| s.bench.as_ref().is_some_and(|b| b.pick.is_none())); }
    p.r.shot("rune-out");
    let rev = p.b().rev;
    p.h.act(Do::Rune("Katla's Gloom".into()));
    p.until("the rune", |s| s.bench.as_ref().is_some_and(|b| b.rev != rev));
    p.r.settle();
    p.r.shot("rune-in");
    // A listed sword whose rune's modifier raises the others; then an Aldur's rune in it.
    let listed: Vec<Value> = serde_json::from_str(include_str!("../tests/all/listed.json")).unwrap();
    let sword = listed.iter().find(|l| l["base"] == "Greatsword").unwrap()["text"].as_str().unwrap().replace("{class}", "Item Class: Two Hand Swords");
    p.copy(&sword);
    p.r.settle();
    p.r.shot("rune-raises");
    use woke_craft::pool::Gen;
    p.h.act(Do::Start("Dread Longsword".into(), 82));
    p.until("a sword", |s| s.bench.as_ref().is_some_and(|b| b.item.base == "Dread Longsword"));
    let mut b = p.b();
    for (g, end) in [(Gen::Prefix, " Fire Damage"), (Gen::Prefix, " Cold Damage"), (Gen::Suffix, "Attack Speed")] {
        let m = b.pool.mods.iter().filter(|m| m.side == g && m.text.ends_with(end) && m.level <= 60).max_by_key(|m| m.level).unwrap().clone();
        let (h, rev) = (p.h.clone(), b.rev);
        b = p.makes("fill it", |_| h.act(Do::On(rev, Edit::Add(m, Default::default()))));
    }
    p.r.settle();
    p.r.shot("aldur-out");
    let h = p.h.clone();
    p.makes("Aldur", |_| h.act(Do::Rune("Ire of Aldur".into())));
    p.r.settle();
    p.r.shot("aldur-in");
}
/// A mod that gives a skill shows its tooltip from anywhere on its row, in the lists and on the item; a word of the game's its meaning.
fn skills(p: &mut Play, poe2: bool, all: &[String]) {
    use woke_craft::pool::Gen;
    let gives = |t: &str| t.contains("upported by") || t.starts_with("Grants Skill") || t.contains("Trigger Level");
    if !poe2 {
        let mut tried = all.iter().filter(|t| t.contains("Rarity: Rare") && ["Shaper Item", "Elder Item", "Hunter Item", "Warlord Item", "Redeemer Item", "Crusader Item"].iter().any(|i| t.contains(i)) && !["Corrupted", "Mirrored", "Unidentified"].iter().any(|n| t.contains(n))).take(25);
        let text = loop {
            let b = p.copy(tried.next().expect("an influenced item with a support"));
            if let Some(r) = Gen::BOTH.into_iter().flat_map(|g| &b.lists[g].rows).find(|r| gives(&r.of.text)) { break r.of.text.split('\n').next().unwrap().to_owned() }
        };
        println!("poe1: {text}");
        let at = in_sight(p, &text);
        p.r.hover(at.center());
        p.r.later(Duration::from_secs(1));
        p.r.shot("skill-row");
        return
    }
    p.h.act(Do::Start("Stellar Amulet".into(), 82));
    let b = p.until("an amulet", |s| s.bench.as_ref().is_some_and(|b| b.item.base == "Stellar Amulet")).bench.clone().unwrap();
    println!("poe2: {:?}", b.blood.iter().map(|x| &x.text).collect::<Vec<_>>());
    let n = b.blood.iter().position(|x| gives(&x.text)).expect("one that grants a skill");
    let text = b.blood[n].text.clone();
    p.h.act(Do::Fold(woke_craft::feature::Fold::Part(woke_craft::focus::Part::Blood)));
    let at = in_sight(p, &text);
    // Right of its words, where the row has nothing.
    p.r.hover(gpui::point(at.right() + gpui::px(40.), at.center().y));
    p.r.later(Duration::from_secs(1));
    p.r.shot("skill-row");
    let word = p.r.names().into_iter().find(|n| n.starts_with("keyword ")).expect("a word with a meaning");
    println!("poe2: {word}");
    let at = in_sight(p, &word);
    p.r.hover(at.center());
    p.r.later(Duration::from_secs(1));
    p.r.shot("word");
    let b = p.makes("the skill on it", |r| r.click(&text));
    assert!(b.item.mods.iter().any(|m| m.lines.iter().any(|l| l.contains("Grants Skill"))));
    let card = p.r.at("mod-0");
    p.r.hover(gpui::point(card.left() + gpui::px(60.), card.center().y));
    p.r.later(Duration::from_secs(1));
    p.r.shot("skill-on-item");
    p.speed("with a skill on it");
}
/// The item with no room left.
fn full(p: &mut Play, text: &str) -> Arc<Bench> {
    use woke_craft::{pool::Gen, rows::State as Row};
    let mut b = p.copy(text);
    while let Some(m) = Gen::BOTH.into_iter().filter(|g| b.room(*g, false)).find_map(|g| Some(b.lists[g].rows.iter().find(|r| r.of.state == Row::Can)?.of.tiers.iter().filter(|t| !t.too_high).last()?.data.clone())) {
        let (h, rev) = (p.h.clone(), b.rev);
        b = p.makes("fill it", |_| h.act(Do::On(rev, Edit::Add(m, Default::default()))));
    }
    b
}
/// A mod replaced without a drag: a tier clicked, then the mod it goes in place of; and "Replace with…" on the mod. Then the ways to get one.
fn by_hand(p: &mut Play, rare: &str) {
    use woke_craft::{pool::Gen, rows::{Lock, State as Row}};
    let b = full(p, rare);
    let from = b.at;
    let r = b.lists[Gen::Prefix].rows.iter().map(|r| &r.of).find(|r| r.state == Row::Blocked && r.lock == Some(Lock::Full) && r.tiers.len() > 1 && r.tiers.iter().any(|t| !t.too_high)).unwrap().clone();
    let t = r.tiers.iter().find(|t| !t.too_high).unwrap().data.clone();
    let name = format!("tier-{}-{}", r.key, t.tier);
    p.r.click(r.text.split('\n').next().unwrap());
    p.r.wait(&name);
    p.r.click(&name);
    p.r.settle();
    let on = woke_craft::edits::fits(&b.item, &t, Default::default()).on;
    assert!(on.len() > 1 && on.iter().all(|k| p.r.find(&format!("replace-{k}")).is_some()), "the ones it can replace light up");
    // Esc puts it down, and so does a right-click.
    assert!(p.r.back(3));
    assert!(!p.r.any("replace-"), "nothing is in hand");
    p.r.click(&name);
    p.r.right("item-name");
    assert!(!p.r.any("replace-"), "nothing is in hand");
    p.r.click(&name);
    p.r.settle();
    p.speed("a mod in hand");
    // A press on a lit mod's rolls is for the mod in hand too.
    let (rev, bar) = (p.b().rev, mid(p.r.at(&format!("replace-{}", on[0]))));
    p.r.hover(bar);
    p.r.settle();
    assert!(!p.r.any("roll-"), "no roll to set by mistake");
    assert_eq!(p.b().rev, rev);
    // The numbers it would leave, wherever one of its own counts; nothing moves for it.
    let still = p.r.at(&format!("replace-{}", on[0]));
    let mut differs = 0;
    for k in &on { let to = mid(p.r.at(&format!("replace-{k}"))); p.r.hover(to); p.r.settle(); let n = p.r.all("differs").len(); if n > differs { differs = n; p.r.shot("pick-up") } }
    assert!(differs > 0, "one of a body armour's prefixes counts in its numbers");
    assert_eq!(p.r.at(&format!("replace-{}", on[0])), still);
    assert_eq!(p.b().rev, b.rev);
    let to = mid(p.r.at(&format!("replace-{}", on[1])));
    let b = p.makes("click to replace", |r| r.left(to));
    assert_eq!((b.item.mods.len(), b.item.mods[on[1]].data.as_ref().map(|d| d.text.clone())), (6, Some(t.text.clone())));
    p.r.settle();
    assert!(!p.r.any("replace-"));
    // From the item.
    for g in Gen::BOTH {
        p.h.act(Do::Go(from));
        p.until("back", |s| s.bench.as_ref().is_some_and(|b| b.at == from));
        let at = p.b().item.mods.iter().position(|m| m.side == g).unwrap();
        let n = woke_craft_card_order(&p.b()).iter().position(|x| *x == at).unwrap();
        p.r.right(&format!("mod-{n}"));
        p.r.click("Replace With…");
        p.r.wait("in-place");
        let rows = p.r.all("instead");
        assert!(rows.len() > 3 && p.r.find("not-here").is_some());
        p.r.hover(mid(rows[1]));
        p.r.settle();
        p.r.shot(&format!("replace-with-{}", g.word()));
        let was = p.b().item.mods[at].lines.clone();
        let b = p.makes("one click swaps it", |r| r.left(mid(rows[1])));
        assert!(b.item.mods.len() == 6 && b.item.mods[at].lines != was && b.item.mods[at].side == g);
        p.r.settle();
        assert!(p.r.find("in-place").is_none(), "the lists show everything again");
    }
    // The ways to get the first of the list.
    let b = p.b();
    let r = b.lists[Gen::Prefix].rows.iter().find(|r| r.of.state != Row::Special && r.of.tiers.len() > 1).unwrap();
    p.r.right(r.of.text.split('\n').next().unwrap());
    p.r.wait("way-0");
    p.r.settle();
    p.r.shot("ways");
    p.hand("picked up", |r| r.click("way-0"), |b| b.held);
    assert!(p.r.find("ways").is_none());
    p.h.act(Do::LetGo);
    p.until("let go", |s| s.bench.as_ref().is_some_and(|b| b.pick.is_none()));
}
/// A weapon's numbers as one of its prefixes would go.
fn numbers(p: &mut Play, sword: &str) {
    let b = full(p, sword);
    let at = b.item.mods.iter().position(|m| m.side == woke_craft::pool::Gen::Prefix && !m.fractured).unwrap();
    let n = woke_craft_card_order(&b).iter().position(|x| *x == at).unwrap();
    p.r.right(&format!("mod-{n}"));
    p.r.click("Replace With…");
    p.r.wait("in-place");
    let rows = p.r.all("instead");
    let Some(to) = rows.iter().take(12).map(|r| mid(*r)).find(|to| { p.r.hover(*to); p.r.settle(); !p.r.all("differs").is_empty() }) else { panic!("none changes the damage") };
    p.r.hover(to);
    p.r.shot("replace-weapon");
}
/// PoE 1's crafting bench and Harvest: their menus, in hand, and used.
fn bench(p: &mut Play, rare: &str, all: &[String]) {
    use woke_craft::pool::Gen;
    p.copy(rare);
    for g in Gen::BOTH { while p.b().slots[g].used > 1 { let (rev, at) = (p.b().rev, p.b().item.mods.iter().position(|m| m.side == g).unwrap()); p.h.act(Do::On(rev, Edit::TakeOff(at))); p.until("room", |s| s.bench.as_ref().is_some_and(|b| b.rev != rev)); } }
    p.r.shot("bench-not-held");
    under(p, "bench", "bench");
    p.r.shot("bench-held");
    let many = Gen::BOTH.into_iter().flat_map(|g| p.b().crafts[g].iter().map(|r| r.of.clone()).collect::<Vec<_>>()).find(|r| r.text == "Can have up to 3 Crafted Modifiers").unwrap();
    let rev = p.b().rev;
    p.h.act(Do::On(rev, Edit::Add(many.tiers[0].data.clone(), woke_craft::edits::Comes { crafted: true, ..Default::default() })));
    p.until("three", |s| s.bench.as_ref().is_some_and(|b| b.rev != rev));
    p.r.shot("bench-crafted");
    under(p, "bench", "bench:three");
    p.r.shot("bench-reroll");
    under(p, "harvest", "harvest:with-life");
    p.r.shot("harvest-held");
    p.makes("reforged", |r| r.click("use"));
    p.r.shot("harvest-used");
    under(p, "harvest", "harvest:add-defences");
    p.r.shot("harvest-add");
    let ring = find(all, &["Item Class: Rings", "Rarity: Rare", "Fire Resistance", "{ Prefix"], &["Corrupted", "Mirrored", "Unidentified", "Crafted"]);
    p.copy(&ring);
    under(p, "harvest", "harvest:resistance-fire-cold");
    p.r.shot("harvest-turn");
}
/// From scratch, the lists, the card, what is in hand.
fn window(p: &mut Play, all: &[String], rare: &String) {
    let not = &["Corrupted", "Mirrored", "Unidentified"];
    // From scratch: a type, its bases, one of them, and Start.
    p.r.wait("start");
    p.r.shot("scratch");
    p.r.click("craft-type");
    p.r.wait("type-Ring");
    p.r.shot("types");
    p.r.click("type-Ring");
    p.r.wait("base-0");
    p.r.shot("bases");
    for k in ["s", "a", "p", "p"] { p.r.key(k) }
    p.r.settle();
    assert_eq!(p.r.all("base-1").len(), 0, "one base has sapp in it");
    p.r.click("base-0");
    p.r.wait("scratch-card");
    p.r.shot("scratch-picked");
    p.r.click("quick-86");
    p.r.click("start");
    let s = p.until("started", |s| s.bench.is_some());
    let b = s.bench.clone().unwrap();
    assert_eq!((&*b.item.base, b.item.level, b.item.mods.len()), ("Sapphire Ring", 86, 0));

    let b = p.copy(rare);
    // What the Windows test goes by (tools/test/parts/craft-windows.mjs).
    let step = p.r.at("step-0");
    assert!(step.contains(&mid(p.r.at("step-now"))));
    let orbs = p.r.all("Divine Orb").len();
    let at = mid(p.r.at("orb-divine"));
    p.r.hover(at);
    p.r.later(Duration::from_millis(900));
    assert!(p.r.all("Divine Orb").len() > orbs, "its tooltip has its name");
    p.r.hover(gpui::point(gpui::px(2.), gpui::px(2.)));
    p.r.later(Duration::from_millis(900));
    assert_eq!(p.r.all("Divine Orb").len(), orbs);
    let (list, words) = (p.r.at("prefixes"), p.r.all("row"));
    assert!(words.iter().any(|b| list.contains(&mid(*b))), "rows of the prefixes");
    p.r.shot("rare");
    p.speed("a rare");
    // Its level: a tick, the wheel over the box (once it rests), and the search.
    p.r.click("ilvl-tick-75");
    p.until("level 75", |s| s.bench.as_ref().is_some_and(|b| b.item.level == 75));
    let at = mid(p.r.at("ilvl-box"));
    p.r.wheel(at, 1.);
    p.r.wheel(at, 1.);
    assert_eq!(p.b().item.level, 75, "it waits for the wheel to rest");
    p.r.later(Duration::from_millis(450));
    p.until("level 77", |s| s.bench.as_ref().is_some_and(|b| b.item.level == 77));
    // Levels one after another are one step.
    p.makes("undo", |r| r.key("ctrl-z"));
    assert!(p.b().item.level == b.item.level);
    // A row opens its tiers; one is added, seen on the card, and taken off again.
    let row = b.lists.iter().flat_map(|l| &l.rows).find(|r| r.of.state == woke_craft::rows::State::Can && r.of.tiers.len() > 1 && r.addable == false && !r.of.tiers[0].too_high);
    println!("a row to open: {:?}", row.map(|r| &r.of.text));
    let mods = b.item.mods.len();
    let mut on = None;
    for g in woke_craft::pool::Gen::BOTH { if on.is_none() && b.room(g, false) { on = b.lists[g].rows.iter().find(|r| r.of.state == woke_craft::rows::State::Can && r.of.tiers.len() > 1 && r.of.tiers.iter().any(|t| !t.too_high)).map(|r| (r.of.key.clone(), r.of.text.clone(), r.of.tiers.iter().find(|t| !t.too_high).unwrap().data.tier)) } }
    let (key, text, tier) = on.expect("a row with tiers");
    let first = woke_craft::text::no_range(&text).to_owned();
    p.r.click(&text.split('\n').next().unwrap().to_owned());
    let tier = format!("tier-{key}-{tier}");
    p.r.wait(&tier);
    p.r.shot("tiers");
    let b = p.makes("add a tier", |r| r.click(&tier));
    assert_eq!(b.item.mods.len(), mods + 1, "{first}");
    p.r.shot("added");
    let last = b.item.mods.len() - 1;
    let n = woke_craft_card_order(&b).iter().position(|x| *x == last).unwrap();
    // A click on it leads to its row; a right-click opens its menu.
    p.r.click(&format!("mod-{n}"));
    p.r.settle();
    p.r.shot("led");
    let on = mid(p.r.at("tier-on"));
    p.r.hover(on);
    p.r.shot("tier-remove");
    p.r.right(&format!("mod-{n}"));
    p.r.wait("Remove It");
    p.r.shot("menu");
    let b = p.makes("fracture", |r| r.click("Fracture"));
    assert!(b.item.mods[last].fractured);
    p.r.shot("fractured");
    p.r.right(&format!("mod-{n}"));
    let b = p.makes("remove", |r| r.click("Remove It"));
    assert_eq!(b.item.mods.len(), mods);
    p.h.act(Do::Go(0));
    p.until("at its start", |s| s.bench.as_ref().is_some_and(|b| b.at == 0));

    // A fractured mod the lists don't know (a belt's "bonuses gained from right Equipped Ring") has the menu too.
    let line = "18(15-20)% increased bonuses gained from right Equipped Ring (fractured)";
    let mut seen = false;
    let odd: Vec<&str> = rare.lines().map(|l| if !seen && l.contains('(') && !l.starts_with('{') && woke_craft::rolls::rolls(l).len() == 1 { seen = true; line } else { l }).chain(["--------", "Fractured Item"]).collect();
    let b = p.copy(&odd.join("\n"));
    let at = b.item.mods.iter().position(|m| m.fractured).expect("the fractured mod");
    assert!(b.item.mods[at].data.is_none());
    let n = woke_craft_card_order(&b).iter().position(|x| *x == at).unwrap();
    p.r.right(&format!("mod-{n}"));
    p.r.wait("Remove Fracture");
    p.r.shot("menu-fractured");
    let b2 = p.makes("remove the fracture", |r| r.click("Remove Fracture"));
    assert!(!b2.item.fractured && b2.item.mods.len() == b.item.mods.len());
    p.r.right(&format!("mod-{n}"));
    let b2 = p.makes("remove", |r| r.click("Remove It"));
    assert_eq!(b2.item.mods.len(), b.item.mods.len() - 1);
    p.copy(rare);

    // Its first number with a range, dragged and turned with the wheel.
    let b = p.b();
    let found = b.item.mods.iter().enumerate().find_map(|(at, m)| m.lines.iter().enumerate().find_map(|(j, l)| { let r = woke_craft::rolls::rolls(l); r.iter().position(|r| r.hi - r.lo > 3. * r.step).map(|k| (at, j, k, r[k])) })).expect("a roll");
    let name = format!("roll-{}-{}-{}", found.0, found.1, found.2);
    let now = move |b: &Bench| woke_craft::rolls::rolls(&b.item.mods[found.0].lines[found.1])[found.2].now;
    let bar = p.r.at(&name);
    p.r.hold(mid(bar), gpui::point(bar.right() + gpui::px(30.), bar.center().y));
    p.r.shot("rolling");
    let b = p.makes("roll", |r| r.release(gpui::point(bar.right() + gpui::px(30.), bar.center().y)));
    assert_eq!(now(&b), found.3.hi);
    let bar = mid(p.r.at(&name));
    for _ in 0..3 { p.r.wheel(bar, -1.) }
    p.until("three down", move |s| s.bench.as_ref().is_some_and(|b| now(b) == found.3.hi - 3. * found.3.step));
    assert_eq!(p.b().steps.len(), 2, "one step for all of them");
    let b = p.b();
    let card = p.r.at("card");
    p.r.left(gpui::point(card.center().x, card.top() + gpui::px(80.)));
    assert_eq!(p.b().rev, b.rev, "nothing in hand: a click does nothing to it");
    p.makes("undo", |r| r.click("undo"));

    // A currency in hand: 1, the item, Space, Escape, and a click with it on the card.
    let b = p.hand("pick up the first", |r| r.key("1"), |b| b.held);
    println!("held {}", b.action().unwrap().name);
    let card = p.r.at("card").center();
    p.r.hover(card);
    p.r.shot("held");
    p.speed("held");
    let was = p.b().rev;
    p.r.key("shift-space");
    p.r.settle();
    assert_eq!((p.b().rev, p.b().held), (was, true), "Shift + Space is the overlay's key, not a craft");
    let b = p.makes("slam", |r| r.left(card));
    println!("{}", b.steps[b.at].note);
    p.r.shot("used");
    if b.can_use { p.makes("space", |r| r.key("space")); }
    assert!(p.r.back(3), "Escape puts it down");
    p.until("down", |s| s.bench.as_ref().is_some_and(|b| !b.held && b.pick.is_some()));
    assert!(!p.r.back(3), "then it's the window's");
    p.r.right("picked");
    p.until("let go", |s| s.bench.as_ref().is_some_and(|b| b.pick.is_none()));
    p.r.click("log-head");
    p.r.shot("log");
    p.r.click("log-0");
    p.until("the log leads back", |s| s.bench.as_ref().is_some_and(|b| b.at == 0));

    // A Divine Orb in hand shows the totals, a Vaal Orb its outcomes.
    p.hand("divine", |r| r.click("orb-divine"), |b| b.held);
    p.until("totals", |s| s.divine.is_some());
    p.r.shot("divine");
    p.hand("vaal", |r| r.click("orb-vaal"), |b| b.held && b.view == woke_craft::bench::View::Corrupting);
    p.r.shot("vaal");
    p.speed("a Vaal Orb");
    p.h.act(Do::LetGo);
    p.until("let go", |s| s.bench.as_ref().is_some_and(|b| b.pick.is_none()));

    // The search narrows both sides and the essences.
    type_in(p);
    for k in ["l", "i", "f", "e"] { p.r.key(k) }
    p.r.settle();
    p.r.shot("search");
    assert!(p.b().view == woke_craft::bench::View::Mods && p.b().at == 0, "keys go to the search");
    p.r.click("clear");
    p.r.click("filter-On item");
    p.r.settle();
    p.r.shot("filter");
    p.r.click("filter-All");

    // The bar between the two: dragged, and back.
    let bar = mid(p.r.at("split"));
    p.r.drag(bar, off(bar, -90., 0.));
    let s = p.until("narrower", |s| s.left.is_some());
    assert!((255. ..275.).contains(&s.left.unwrap()), "{:?}", s.left);
    p.r.shot("narrow");
    let bar = mid(p.r.at("split"));
    p.r.press(gpui::MouseButton::Left, bar, 2, Default::default());
    p.until("as it was", |s| s.left.is_none());

    let amulet = find(all, &["Item Class: Amulets", "Rarity: Rare", "{ Prefix"], not);
    p.copy(&amulet);
    p.r.click("anoint-head");
    p.r.click("anoint-head");
    p.r.shot("amulet");
    let unique = find(all, &["Item Class: Body Armours", "Rarity: Unique", "{ Unique Modifier"], not);
    let b = p.copy(&unique);
    p.r.shot("unique");
    assert!(b.stacked());
    p.speed("a unique");
    let sword = find(all, &["Critical", "Attacks per Second", "Rarity: Rare", "{ Prefix"], not);
    p.copy(&sword);
    p.r.shot("weapon");
    p.speed("a weapon");
}
/// Picks one from the menu of its icon, which opens under the mouse.
fn under(p: &mut Play, icon: &str, id: &str) {
    p.h.act(Do::LetGo);
    p.until("let go", |s| s.bench.as_ref().is_some_and(|b| b.pick.is_none()));
    let at = mid(p.r.at(&format!("orb-{icon}")));
    p.r.hover(at);
    p.r.later(Duration::from_millis(300));
    p.r.wait("rail-menu");
    let entry = format!("menu-{id}");
    let to = mid(p.r.at(&entry));
    p.r.hover(to);
    p.r.later(Duration::from_millis(400));
    p.r.shot(&format!("menu-{icon}"));
    p.hand(id, |r| r.click(&entry), |b| b.held && b.action().is_some_and(|a| &*a.id == id));
    p.r.hover(gpui::point(gpui::px(2.), gpui::px(2.)));
    p.r.later(Duration::from_millis(400));
    assert!(p.r.find("rail-menu").is_none(), "the menu shuts");
}
/// A tier from the list dragged on an item: added while there's room, then in place of the mod it's dropped on.
fn replaces(p: &mut Play, rare: &str) {
    use woke_craft::{pool::Gen, rows::{Lock, State as Row}};
    let mut b = p.copy(rare);
    // Its first tier the item level lets on, from an open row.
    let tier = |p: &mut Play, b: &Bench, g: Gen, is: &dyn Fn(&woke_craft::rows::ModRow) -> bool| {
        let r = b.lists[g].rows.iter().map(|r| &r.of).find(|r| is(r) && r.tiers.len() > 1 && r.tiers.iter().any(|t| !t.too_high)).expect("a row to drag from").clone();
        let t = r.tiers.iter().find(|t| !t.too_high).unwrap().data.clone();
        let name = format!("tier-{}-{}", r.key, t.tier);
        if p.r.find(&name).is_none() { p.r.click(r.text.split('\n').next().unwrap()); }
        p.r.wait(&name);
        (mid(p.r.at(&name)), t, format!("tier-{}-1", r.key))
    };
    let mut first = true;
    while let Some(g) = Gen::BOTH.into_iter().find(|g| b.room(*g, false)) {
        let (from, t, top) = tier(p, &b, g, &|r| r.state == Row::Can);
        // Off its mods: on one of them it would go in its place.
        let to = mid(p.r.at("item-name"));
        p.r.hold(from, to);
        if std::mem::take(&mut first) { p.r.settle(); p.r.wait("drop-add"); p.r.shot("drag-add"); }
        b = p.makes("drop to add", |r| r.release(to));
        assert!(b.item.mods.iter().any(|m| m.data.as_ref().is_some_and(|d| d.text == t.text)), "{}", t.text);
        // Its tiers shut again: the next row is in sight.
        let shut = p.r.at(&top);
        p.r.left(gpui::point(shut.left() + gpui::px(60.), shut.top() - gpui::px(20.)));
        p.r.settle();
        assert!(p.r.find(&top).is_none(), "its row is shut");
    }
    let (from, t, _) = tier(p, &b, Gen::Prefix, &|r| r.state == Row::Blocked && r.lock == Some(Lock::Full));
    let mods = b.item.mods.len();
    let on = woke_craft::edits::fits(&b.item, &t, Default::default()).on;
    let at = on[1];
    let n = woke_craft_card_order(&b).iter().position(|x| *x == at).unwrap();
    let to = mid(p.r.at(&format!("mod-{n}")));
    p.r.hold(from, to);
    p.r.settle();
    assert!(on.iter().all(|k| p.r.find(&format!("replace-{k}")).is_some()) && p.r.find("drop-add").is_none());
    p.r.shot("drag-replace");
    let b = p.makes("drop to replace", |r| r.release(to));
    assert_eq!((b.item.mods.len(), b.item.mods[at].data.as_ref().map(|d| d.text.clone())), (mods, Some(t.text.clone())));
    p.r.settle();
    assert!(!p.r.any("replace-"), "nothing is dragged");
    p.r.shot("replaced");
}
/// A rare as it's corrupted: what that could have done stays in sight, and so it does in a copy.
fn corrupted(p: &mut Play, rare: &str) {
    p.copy(rare);
    p.h.act(Do::LetGo);
    p.until("let go", |s| s.bench.as_ref().is_some_and(|b| b.pick.is_none()));
    p.hand("vaal", |r| r.click("orb-vaal"), |b| b.held);
    p.makes("vaal", |r| r.key("space"));
    p.h.act(Do::LetGo);
    let b = p.until("its outcomes", |s| s.bench.as_ref().is_some_and(|b| b.pick.is_none() && b.view == woke_craft::bench::View::Corrupting)).bench.clone().unwrap();
    assert_eq!(b.blocks.last().map(|x| x.currency), Some("Vaal Orb"));
    p.r.shot("corrupted");
    p.r.click("block-Vaal Orb");
    p.r.settle();
    p.r.shot("corrupted-vaal");
}
/// The card's order of the item's mods: prefixes, then suffixes.
fn woke_craft_card_order(b: &Bench) -> Vec<usize> { let mut o: Vec<usize> = (0..b.item.mods.len()).collect(); o.sort_by_key(|n| b.item.mods[*n].side == woke_craft::pool::Gen::Suffix); o }
/// What a Vaal Orb does to a few items only, before and after.
fn corrupts(p: &mut Play, all: &[String]) {
    let poe2 = p.r.tag == "poe2";
    let data = woke_core::data::GameData::load(&public(), if poe2 { woke_core::Game::Poe2 } else { woke_core::Game::Poe1 }).unwrap();
    let press = |p: &mut Play, orb: &str, name: &str, f: &dyn Fn(&Bench) -> bool| {
        p.h.act(Do::LetGo);
        p.until("let go", |s| s.bench.as_ref().is_some_and(|b| b.pick.is_none()));
        p.hand(orb, |r| r.click(&format!("orb-{orb}")), |b| b.held);
        p.r.shot(&format!("{name}-held"));
        // Not drawn until it's the one looked for: that can take hundreds.
        let next = |p: &Play, d: Do| {
            let rev = p.b().rev;
            p.h.act(d);
            let end = Instant::now() + Duration::from_secs(20);
            while p.b().rev == rev { assert!(Instant::now() < end, "{orb}"); std::thread::sleep(Duration::from_micros(200)) }
            p.b()
        };
        for _ in 0..3000 {
            if f(&next(p, Do::Use)) { p.r.settle(); p.r.shot(&format!("{name}-after")); return }
            next(p, Do::Step(-1));
        }
        panic!("{orb}: never")
    };
    let unique = |p: &mut Play, name: &str| {
        p.h.act(Do::Entry(data.items_by_ref(woke_core::Namespace::Unique, name).unwrap()[0].clone()));
        p.until(name, |s| s.bench.as_ref().is_some_and(|b| b.item.name == name));
    };
    unique(p, "Headhunter");
    if poe2 {
        press(p, "vaal", "headhunter", &|b| b.item.enchant.as_ref().is_some_and(|e| e.starts_with("When stealing")));
        unique(p, "Guiding Palm of the Heart");
        press(p, "vaal", "palm", &|b| b.item.name == "Palm of the Dreamer");
    } else {
        press(p, "volatile", "volatile", &|b| b.item.gone.is_some());
        p.copy(&find(all, &["Item Class: Jewels", "Rarity: Rare", "Cobalt Jewel", "{ Prefix"], &["Corrupted", "Mirrored", "Unidentified"]));
        press(p, "vaal", "jewel-vaal", &|b| b.item.rarity == woke_craft::item::Rarity::Unique);
    }
}
/// Bones and the Well, runes, omens, Liquid Emotions.
fn poe2_only(p: &mut Play, all: &[String]) {
    let rare = find(all, &["Item Class: Body Armours", "Rarity: Rare", "{ Prefix Modifier"], &["Corrupted", "Mirrored", "Unidentified", "Fractured", "fractured", "desecrated"]);
    p.copy(&rare);
    p.r.click("tab-Sockets");
    p.r.wait("socket-more");
    p.r.shot("runes");
    let b = p.makes("a socket", |r| r.click("socket-more"));
    let rune = format!("rune-{}", b.runes.iter().find(|r| r.group == woke_craft::runes::RuneGroup::Special).or(b.runes.first()).unwrap().name);
    let at = mid(p.r.at(&rune));
    p.r.hover(at);
    p.r.settle();
    p.r.shot("rune-hover");
    let puts: Vec<_> = p.r.all("put");
    let put = puts.into_iter().find(|b| b.top() < at.y && b.bottom() > at.y).unwrap();
    let b = p.makes("socket it", |r| r.left(mid(put)));
    assert_eq!(b.item.runes.len(), 1);
    p.r.shot("socketed");
    // A bone, and the Well of Souls.
    p.hand("bone", |r| r.click("orb-bone"), |b| b.held);
    p.r.shot("bone");
    let card = mid(p.r.at("card"));
    p.makes("desecrate", |r| r.left(card));
    p.r.wait("well-draw");
    p.r.click("well-draw");
    p.r.wait("well-opt-2");
    p.r.shot("well");
    let b = p.makes("keep one", |r| r.click("well-opt-1"));
    assert!(b.item.mods.iter().all(|m| !m.unrevealed));
    p.r.shot("kept");
    // An omen for the exalt in hand.
    p.h.act(Do::Go(0));
    p.hand("exalt", |r| r.click("orb-exalt"), |b| b.held);
    let omen = p.b().omens[0].0.name;
    p.hand("omen", |r| r.click(&format!("omen-{omen}")), |b| b.omens[0].1);
    p.r.shot("omen");
    p.h.act(Do::LetGo);
    let jewel = find(all, &["Item Class: Jewels", "Rarity: Rare", "{ Prefix"], &["Corrupted", "Mirrored", "Unidentified"]);
    p.copy(&jewel);
    p.r.shot("jewel");
    // An Altered Collarbone on a ring: its otherworldly mods.
    let ring = find(all, &["Item Class: Rings", "Rarity: Rare", "{ Prefix"], &["Corrupted", "Mirrored", "Unidentified", "desecrated", "Desecrated"]);
    p.copy(&ring);
    p.hand("collarbone", |r| r.click("orb-bone"), |b| b.held);
    // Its menu, open while the mouse was on it, lies over the grades until it shuts.
    let off = mid(p.r.at("item-name"));
    p.r.hover(off);
    p.r.later(Duration::from_millis(400));
    p.hand("altered", |r| r.click("grade-O"), |b| b.action().is_some_and(|a| a.otherworldly));
    p.r.shot("otherworldly");
    // Putrefaction on it: six unrevealed ones, the first at the Well.
    p.hand("putrefaction", |r| r.click("omen-Omen of Putrefaction"), |b| b.omens.iter().any(|o| o.1));
    p.r.shot("putrefaction-held");
    p.makes("putrefy", |r| r.click("use"));
    p.hand("the Well", |r| r.click("well-draw"), |b| b.well.as_ref().is_some_and(|w| w.shown.is_some()));
    p.r.shot("putrefaction-after");
    // An Orb of Chance on a white amulet, and with an Omen of the Ancients.
    p.h.act(Do::Start("Stellar Amulet".into(), 82));
    p.until("an amulet", |s| s.bench.as_ref().is_some_and(|b| b.item.base == "Stellar Amulet" && b.steps.len() == 1));
    p.hand("chance", |r| r.click("orb-chance"), |b| b.held);
    p.r.shot("chance-held");
    p.hand("the Ancients", |r| r.click("omen-Omen of the Ancients"), |b| b.omens.iter().any(|o| o.1));
    p.makes("chance", |r| r.click("use"));
    p.r.shot("chance-after");
    // A flux on a ring with three resistances: the ones it can turn are marked.
    p.copy(include_str!("../../../../../testing/fixtures/poe2/RareRingResLife.txt"));
    under(p, "flux", "flux-chaos");
    p.r.shot("flux-held");
    p.makes("turned", |r| r.click("use"));
    p.r.shot("flux-after");
    // An exceptional base from the strip: 30% quality and three sockets.
    p.h.act(Do::Start("Grand Regalia".into(), 82));
    p.until("a regalia", |s| s.bench.as_ref().is_some_and(|b| b.item.base == "Grand Regalia" && b.steps.len() == 1));
    p.makes("30%", |r| r.click("quality-set-30"));
    p.makes("three sockets", |r| r.click("sockets-set-3"));
    p.r.shot("exceptional");
    // A sword: its weights are worked out. An Infuser on one past its maximum quality.
    let sword = p.h.state().unwrap().bases.as_ref().unwrap().all.iter().find(|b| b.category == "One Hand Sword").unwrap().name.clone();
    p.h.act(Do::Start(sword.clone(), 82));
    p.until("a sword", |s| s.bench.as_ref().is_some_and(|b| b.item.base == sword && b.steps.len() == 1));
    p.r.shot("estimated");
    p.h.act(Do::PickUp("infuse-blacksmith".into()));
    p.until("an infuser", |s| s.bench.as_ref().is_some_and(|b| b.held));
    p.makes("infused", |r| r.key("space"));
    p.until("another", |s| s.bench.as_ref().is_some_and(|b| b.held && b.item.quality > 20));
    p.r.shot("infuser-held");
}
/// A copied ring with catalyst quality, then a catalyst of another type in hand and used, and one picked in the strip.
fn catalysts(p: &mut Play, poe2: bool, all: &[String]) {
    if poe2 { p.copy(include_str!("../../../../../testing/fixtures/poe2/RareRingResLife.txt")); } else { p.copy(&find(all, &["Quality (Attribute Modifiers): +20%", "Heavy Belt", "of the Lynx", "Fecund"], &[])); }
    p.until("a catalysed item", |s| s.bench.as_ref().is_some_and(|b| b.item.catalyst.is_some() && b.steps.len() == 1));
    let to = if poe2 { "Fire" } else { "Resistance" };
    let first = p.b().rail.iter().find(|o| &*o.id == "catalyst").unwrap().grades[0].id.to_string();
    under(p, "catalyst", &first);
    p.hand("its type", |r| r.click(&format!("grade-{to}")), |b| b.action().is_some_and(|a| a.element == Some(to)));
    p.r.shot("catalyst-held");
    p.makes("used", |r| r.click("use"));
    p.r.shot("catalyst-used");
    p.h.act(Do::Catalyst(Some(to)));
    p.makes("20%", |r| r.click("quality-set-20"));
    p.r.shot("catalyst-full");
}
pub fn main() {
    let mut args = std::env::args().skip(1);
    let out = PathBuf::from(args.next().expect("craft_window <out folder> [poe1|poe2]"));
    let (only, part) = (args.next(), args.next());
    let icons = here("../../../../testing/fixtures/icons");
    woke_ui::art::set_fetch(move |url| std::fs::read(icons.join(url.split_once("poecdn.com/")?.1)).ok().or_else(|| { use std::io::Write; let to = PathBuf::from(std::env::var_os("CRAFT_ART")?); let name = url.replace(['/', ':', '?'], "_"); std::fs::read(to.join(&name)).ok().or_else(|| { let _ = writeln!(std::fs::OpenOptions::new().create(true).append(true).open(to.join("want.txt")).ok()?, "{url} {name}"); None }) }));
    woke_panel::item_tip::set_data_root(public());
    for poe2 in [false, true] {
        if only.as_deref().is_some_and(|o| (o == "poe2") != poe2) { continue }
        let data = Arc::new(woke_core::data::GameData::load(&public(), if poe2 { woke_core::Game::Poe2 } else { woke_core::Game::Poe1 }).unwrap());
        woke_ui::parts::item::set(Some(std::rc::Rc::new(Items(woke_panel::Names { data, league: "Mirage".into() }))));
        play(out.clone(), poe2, part.as_deref());
    }
    println!("done");
    // The threads of the graphics driver outlive main.
    std::process::exit(0)
}
}
