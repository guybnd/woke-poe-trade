//! The windows of Market and the small price tools off screen, worked as a
//! player does: `windows <out folder> [tool]`. On Linux. A step that finds
//! nothing, or does nothing, fails it.
#[cfg(not(target_os = "linux"))]
fn main() {}
#[cfg(target_os = "linux")]
#[path = "../../window/examples/stage/mod.rs"]
mod stage;
#[cfg(target_os = "linux")]
#[path = "../tests/common/mod.rs"]
mod common;
#[cfg(target_os = "linux")]
fn main() { linux::main() }
#[cfg(target_os = "linux")]
mod linux {
use super::common::{Fake, book, game, on};
use super::stage::Run;
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};
use woke_feature::{Asked, Feature, Features, Handle, Played};
use woke_market::dust::Disenchant;
use woke_market::Flips;
use woke_market::deck_tool::Decks;
use woke_market::ui::{DecksWindow, DustWindow, FlipsWindow};
use woke_net::prices::book::PriceBook;
use woke_settings::Game;
use woke_window::{Body, Windows};

const LEAGUE: &str = "Mirage";
fn fixtures() -> PathBuf { PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../../testing/fixtures") }
fn public() -> PathBuf { PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../../renderer/public") }
/// A number of its own for each name, from 0 to 1.
fn chance(name: &str) -> f64 { (name.bytes().fold(7u32, |h, b| (h ^ u32::from(b)).wrapping_mul(16_777_619)) >> 8) as f64 / (1u32 << 24) as f64 }
/// Prices for everything the tools are about: made up in PoE 1, by the real
/// names, and in PoE 2 those poe.ninja gave of a real league.
fn prices(poe2: bool) -> Arc<PriceBook> {
    let now = woke_base::time::now_ms() as f64 - 5. * 60_000.;
    if poe2 {
        let pages: Vec<Value> = ["Currency", "Runes"].iter().map(|n| { let p: Value = serde_json::from_str(&std::fs::read_to_string(fixtures().join(format!("poe2-ninja/{n}.json"))).unwrap()).unwrap(); json!({ "type": n, "lines": p["lines"] }) }).collect();
        return book(&json!(pages).to_string(), LEAGUE, true, now);
    }
    let graph = |n: &str| { let c = chance(n); if c < 0.1 { json!([null, null, null, 0, 1, null, 3]) } else { (0..7).map(|d| ((c - 0.45) * 12. * f64::from(d) + (chance(&format!("{n}{d}")) - 0.5) * 8.).round()).collect() } };
    let line = |n: &str, most: f64| json!({ "name": n, "chaos": (most * chance(n).powi(4) * 100.).ceil() / 100. + 0.1, "graph": graph(n) });
    let mut all = vec![json!({ "type": "Currency", "lines": [{ "name": "Divine Orb", "chaos": 182, "graph": [0, 1, 2, 2, 3, 4, 5] }, { "name": "Exalted Orb", "chaos": 12, "graph": [0, 0, 1, 0, 0, 2, 1] }, { "name": "Mirror of Kalandra", "chaos": 90_000, "graph": [0, 1, 1, 2, 2, 3, 4] }, { "name": "Stacked Deck", "chaos": 3.1, "graph": [0, 2, 3, 1, 4, 6, 5] }, { "name": "Primal Crystallised Lifeforce", "chaos": 0.03 }, { "name": "Vivid Crystallised Lifeforce", "chaos": 0.02 }, { "name": "Wild Crystallised Lifeforce", "chaos": 0.03 }, { "name": "Fertile Catalyst", "chaos": 0.6 }] })];
    let mut uniques: std::collections::BTreeMap<&str, Vec<Value>> = Default::default();
    for u in woke_net::dust::uniques(&public()).unwrap() { uniques.entry(if u.jewellery { "UniqueAccessory" } else if u.cells > 5 { "UniqueWeapon" } else { "UniqueArmour" }).or_default().push(line(&u.name, 900.)) }
    all.extend(uniques.into_iter().map(|(k, l)| json!({ "type": k, "lines": l })));
    let names: Vec<(String, String)> = std::fs::read_to_string(public().join("data/en/items.ndjson")).unwrap().lines().filter_map(|l| { let v: Value = serde_json::from_str(l).ok()?; Some((v["namespace"].as_str()?.into(), v["refName"].as_str().or(v["name"].as_str())?.into())) }).collect();
    let mut kinds: std::collections::BTreeMap<&str, Vec<Value>> = Default::default();
    for f in &woke_market::flips::FAMILIES { kinds.entry(f.kind).or_default().extend(names.iter().filter(|(ns, n)| ns == "ITEM" && f.has(n)).map(|(_, n)| line(n, 40.))) }
    kinds.insert("DivinationCard", names.iter().filter(|(ns, _)| ns == "DIVINATION_CARD").map(|(_, n)| line(n, if n == "The Doctor" { 9000. } else { 60. })).collect());
    all.extend(kinds.into_iter().map(|(k, l)| json!({ "type": k, "lines": l })));
    book(&json!(all).to_string(), LEAGUE, false, now)
}
struct Play<F: Feature> { h: Handle<F>, r: Run, app: Arc<Fake>, all: Features }
impl<F: Feature> Play<F> {
    fn new<B: Body>(out: PathBuf, poe2: bool, tag: &str, more: Value, feature: impl Fn() -> F + Send + Sync + 'static, window: impl Fn(woke_window::At, Handle<F>, &mut gpui::Window, &mut gpui::Context<B>) -> B + 'static, files: impl Fn(Option<Game>, &str, &Value) -> Asked + Send + Sync + 'static) -> Play<F> {
        let mut entry = B::first(poe2);
        for (k, v) in json!({ "wmId": 3, "wmType": B::KIND, "wmWants": "show", "anchor": { "pos": "tl", "x": 1, "y": 1 } }).as_object().unwrap().iter().chain(more.as_object().unwrap()) { entry[k] = v.clone() }
        let app = Fake::new(entry.clone(), json!({}), files);
        let all = Features::new(app.clone(), Played::new(game(poe2), LEAGUE));
        let h = all.add(feature);
        all.settings(&on(B::KIND));
        all.prices(prices(poe2));
        let mut r = Run::new(out, tag, poe2, (1280., 1000.), vec![entry], { let h = h.clone(); move |a: &mut Windows| a.add(move |at, w, cx| window(at, h.clone(), w, cx)) });
        r.open(0, None);
        Play { h, r, app, all }
    }
    /// The feature works on a thread of its own: waits for what it did.
    fn until(&mut self, what: &str, f: impl Fn(&F::State) -> bool) -> Arc<F::State> {
        let end = Instant::now() + Duration::from_secs(8);
        loop {
            if let Some(s) = self.h.state().filter(|s| f(s)) { self.r.settle(); return s }
            assert!(Instant::now() < end, "{}: never: {what}", self.r.tag);
            self.r.settle();
        }
    }
    fn write(&mut self, text: &str) { for c in text.chars() { self.r.key(Box::leak(c.to_string().into_boxed_str())) } }
    /// A click on a part of a card's row.
    fn on(&mut self, name: &str, part: &str) {
        let row = self.r.at(&format!("card-{name}"));
        self.r.hover(row.center());
        let at = self.r.all(part).into_iter().find(|b| row.contains(&b.center())).unwrap_or_else(|| panic!("no {part} on {name}"));
        self.r.left(at.center());
    }
    fn end(self) { assert!(self.all.stop(Duration::from_secs(5))); assert_eq!(*self.app.logged.lock().unwrap(), Vec::<String>::new()); println!("{}: all steps", self.r.tag); std::mem::forget(self.r) }
}
fn dust(out: PathBuf) {
    let counts = |_: Option<Game>, op: &str, a: &Value| -> Asked { assert_eq!(op, "ninja-overview"); Ok(json!({ "page": { "lines": if a["type"] == "UniqueArmour" { json!([{ "name": "Tabula Rasa", "listingCount": 4 }, { "name": "Goldrim", "listingCount": 1204 }]) } else { json!([]) } } }).to_string()) };
    let mut p = Play::new(out, false, "dust", json!({}), Disenchant::default, DustWindow::new, counts);
    let s = p.until("ranked", |s| s.rows.len() > 100);
    p.r.shot("list");
    let all = s.rows.len();
    p.r.key("/");
    p.write("tabula");
    p.until("found", |s| s.rows.len() == 1);
    p.r.click("bought");
    p.until("ticked", |s| s.bought.len() == 1);
    p.r.click("count-listings");
    p.until("counted", |s| s.counts.is_some());
    p.r.shot("found");
    p.r.click("clear-ticked");
    p.until("cleared", |s| s.bought.is_empty());
    p.r.click("note-undo");
    p.until("back", |s| s.bought.len() == 1);
    p.r.key("/");
    assert!(p.r.back(3));
    p.until("all again", |s| s.rows.len() == all);
    // A limit is typed in its chip: Enter keeps it, Escape doesn't.
    p.r.click("most-chaos");
    p.write("10");
    p.r.key("enter");
    p.until("cheap", |s| s.rows.len() < all && s.filters.most_chaos == Some(10.));
    p.r.click("least-dust");
    p.write("7");
    assert!(p.r.back(3));
    p.r.settle();
    assert_eq!(p.h.state().unwrap().filters.least_dust, 0.);
    p.r.click("rank");
    p.h.act(woke_market::dust::Do::Rank(woke_market::dust::Rank::Gold));
    p.until("with gold", |s| s.filters.rank == woke_market::dust::Rank::Gold);
    p.r.right("row-0");
    p.r.shot("menu");
    p.end();
}
fn flips(out: PathBuf) {
    use woke_market::flip_tool::{Do, View};
    use woke_market::flips::{By, FAMILIES, Flip};
    // How much each trades is on poe.ninja's exchange page.
    let feeds = |_: Option<Game>, op: &str, a: &Value| -> Asked {
        assert_eq!(op, "ninja-overview");
        let names: Vec<String> = prices(false).list().items.iter().filter(|i| Some(&*i.kind) == a["type"].as_str()).map(|i| i.name.to_string()).collect();
        Ok(json!({ "page": { "core": { "rates": { "divine": 0.0055 } }, "items": names.iter().enumerate().map(|(i, n)| json!({ "id": i.to_string(), "name": n })).collect::<Vec<_>>(), "lines": names.iter().enumerate().map(|(i, n)| json!({ "id": i.to_string(), "primaryValue": 1. + chance(n) * 9., "volumePrimaryValue": chance(&format!("{n}v")).powi(3) * 4000. })).collect::<Vec<_>>() } }).to_string())
    };
    let mut p = Play::new(out, false, "flips", json!({}), Flips::default, FlipsWindow::new, feeds);
    p.until("priced", |s| s.at.is_some() && s.table.is_some());
    for f in FAMILIES.iter().filter(|f| p.h.state().unwrap().families.contains(f)).collect::<Vec<_>>() {
        p.h.act(Do::Family(f.id));
        for m in f.methods {
            p.h.act(Do::Method(m.how));
            p.until(f.id, |s| s.family == f && s.method.how == m.how && s.table.is_some());
            p.r.shot(&format!("{}-{}", f.id, m.id()));
        }
    }
    p.h.act(Do::Family("fossils"));
    p.h.act(Do::Method(woke_market::flips::How::Harvest("Wild")));
    let s = p.until("fossils", |s| s.family.id == "fossils" && s.table.as_ref().is_some_and(|t| matches!(t.flip, Flip::Pool(_))));
    if !s.table.as_ref().unwrap().buy.is_empty() { p.r.click("sort-price"); p.until("by price", |s| s.sort.by == By::Price && s.sort.desc); }
    for v in [View::Odds, View::Rare] { if s.views().contains(&v) { p.h.act(Do::View(v)); p.until("another view", |s| s.view == v); p.r.shot(v.id()) } }
    p.end();
}
fn decks(out: PathBuf) {
    use woke_market::deck_tool::Do;
    // By how often each comes, so most are cheap.
    let weights: Value = serde_json::from_str(&std::fs::read_to_string(public().join("../src/web/woke/stacked-decks/pl-weights.json")).unwrap()).unwrap();
    let all: Vec<(String, f64)> = weights["weights"].as_object().unwrap().iter().map(|(n, w)| (n.clone(), w.as_f64().unwrap())).collect();
    let sum: f64 = all.iter().map(|c| c.1).sum();
    let draws = move |n: usize, seed: &str| -> Vec<String> { (0..n).map(|i| { let mut at = chance(&format!("{i}{seed}{i}")) * sum; all.iter().find(|c| { at -= c.1; at <= 0. }).unwrap_or(&all[0]).0.clone() }).collect() };
    let now = woke_base::time::now_ms();
    let mut mine = draws(140, "now");
    mine[90] = "The Doctor".into();
    let saved: Vec<Value> = (1..9).map(|i: i64| {
        let l = draws(60 + 47 * i as usize, &format!("s{i}"));
        let mut cards: std::collections::BTreeMap<&str, i64> = Default::default();
        for d in &l { *cards.entry(d).or_default() += 1 }
        let cards: Vec<Value> = cards.into_iter().map(|(n, q)| json!({ "name": n, "qty": q, "chaos": (chance(n).powi(4) * 60. * (0.8 + i as f64 / 10.) * 10.).round() / 10. })).collect();
        json!({ "id": format!("deck-{i}"), "league": LEAGUE, "startedAt": now - i * 86_400_000, "endedAt": now - i * 86_400_000 + 2_700_000 + i * 1_500_000, "decks": l.len(), "deckChaos": 3. , "divine": 180, "cards": cards, "draws": l })
    }).collect();
    let files = move |_: Option<Game>, op: &str, _: &Value| -> Asked { Ok(if op == "deck-sessions-list" { json!(saved).to_string() } else { "true".into() }) };
    let session = json!({ "session": { "id": "deck-now", "league": LEAGUE, "startedAt": now - 1_800_000, "lastAt": now - 90_000, "draws": mine, "deckChaos": 3.1, "divine": 182 }, "seenUntil": now, "cheapUnder": 100 });
    let mut p = Play::new(out.clone(), false, "decks", session, Decks::default, DecksWindow::new, files);
    let s = p.until("counted", |s| s.saved == 8 && s.now.as_ref().is_some_and(|n| n.summary.as_ref().is_some_and(|s| s.luck.is_some())));
    p.r.shot("session");
    let sum = s.now.as_ref().unwrap().summary.clone().unwrap();
    let first = sum.totals.rows[0].name.clone();
    // Left out, and back by its note.
    let row = p.r.at(&format!("card-{first}"));
    p.r.hover(row.center());
    p.r.shot("over");
    p.on(&first, "leave");
    p.until("left out", |s| s.now.as_ref().unwrap().summary.as_ref().unwrap().totals.rows.iter().chain(&s.now.as_ref().unwrap().summary.as_ref().unwrap().totals.cheap).any(|r| r.name == first && r.out));
    p.r.shot("out");
    p.r.click("note-undo");
    p.until("back", |s| s.now.as_ref().unwrap().summary.as_ref().unwrap().totals.rows[0].name == first);
    // A price of your own: typed, kept by Enter, dropped by Escape.
    p.on(&first, "price");
    p.r.shot("typing");
    p.write("77");
    assert!(p.r.back(3));
    p.r.settle();
    assert_eq!(p.h.state().unwrap().now, s.now, "Escape keeps nothing");
    p.on(&first, "price");
    p.write("77");
    p.r.key("enter");
    p.until("my price", |s| s.now.as_ref().unwrap().summary.as_ref().unwrap().totals.rows.iter().any(|r| r.mine && r.each == Some(77.)));
    p.r.click("cheap");
    p.r.right(&format!("card-{first}"));
    p.r.shot("menu");
    assert!(p.r.back(3), "the menu");
    // Past sessions.
    p.r.with(|s, w, cx| s.all.update(cx, |a, cx| { let e = s.entries[0].clone(); a.open(&e, Some(&json!({ "tab": "past" })), Duration::ZERO, w, cx) }));
    p.until("the list", |s| s.past.is_some());
    p.r.shot("past");
    p.r.key("down");
    p.r.key("enter");
    p.until("opened", |s| s.open.is_some());
    p.r.shot("opened");
    p.r.click("remove");
    p.until("removed", |s| s.open.is_none() && s.saved == 7);
    p.r.click("note-undo");
    p.until("back", |s| s.saved == 8);
    // A new one is counted anew, in its own tab.
    p.h.act(Do::New);
    p.until("ended", |s| s.now.is_none() && s.saved == 9);
    p.end();
    let mut p = Play::new(out, false, "decks-none", json!({ "seenUntil": now }), Decks::default, DecksWindow::new, |_: Option<Game>, _: &str, _: &Value| Ok("[]".into()));
    p.until("read", |s| s.files == woke_market::deck_tool::Files::Read);
    p.r.shot("none");
    p.end();
}
pub fn main() {
    let mut args = std::env::args().skip(1);
    let out = PathBuf::from(args.next().expect("windows <out folder> [tool]"));
    let only = args.next();
    let public = public();
    let icons = fixtures().join("icons");
    woke_ui::art::set_fetch(move |url| std::fs::read(icons.join(url.split_once("poecdn.com/")?.1)).ok());
    woke_panel::item_tip::set_data_root(public.clone());
    let named = |poe2: bool| {
        let data = Arc::new(woke_core::data::GameData::load(&public, if poe2 { woke_core::Game::Poe2 } else { woke_core::Game::Poe1 }).unwrap());
        woke_ui::parts::item::set(Some(std::rc::Rc::new(woke_panel::Names { data, league: LEAGUE.into() })));
    };
    let is = |n: &str| only.as_deref().is_none_or(|o| o == n);
    named(false);
    if is("dust") { dust(out.clone()) }
    if is("decks") { decks(out.clone()) }
    if is("flips") { flips(out.clone()) }
    std::process::exit(0);
}
}
