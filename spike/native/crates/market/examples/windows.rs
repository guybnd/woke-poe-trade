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
use woke_dock::play::{Play as Dock, Spot};
use woke_market::ui::{DecksIcon, DecksWindow, DustWindow, FlipsWindow, MarketIcon, MarketWindow};
use woke_market::{Market, recorder::Recorder};
use woke_net::prices::book::PriceBook;
use woke_settings::{Game, Settings};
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
        use woke_net::prices::poe2::{dense_block, exchange_rows, item_rows};
        let page = |n: &str| -> Value { serde_json::from_str(&std::fs::read_to_string(fixtures().join(format!("poe2-ninja/{n}.json"))).unwrap()).unwrap() };
        let block = |kind: &str, rows: Vec<woke_net::prices::book::Row>| dense_block(kind, &rows, |r| if chance(&r.name) < 0.15 { vec![None, None, None, None, Some(0.), None, Some(4.)] } else { (0..7).map(|d| Some(((chance(&r.name) - 0.45) * 9. * f64::from(d) + (chance(&format!("{}{d}", r.name)) - 0.5) * 6.).round())).collect() }, false);
        let blocks: Vec<String> = [("Currency", "Currency"), ("Runes", "Runes"), ("Verisium", "Forgemarks")].iter().map(|(k, n)| block(k, exchange_rows(k, &page(n)).unwrap())).chain([("UniqueAccessory", "UniqueAccessories"), ("UniqueWeapon", "UniqueWeapons")].iter().map(|(k, n)| block(k, item_rows(k, &page(n)).unwrap()))).collect();
        return book(&format!("[{}]", blocks.join(",")), LEAGUE, true, now);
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
    let gems: Vec<Value> = names.iter().filter(|(ns, _)| ns == "GEM").step_by(4).flat_map(|(_, n)| ["20/20", "21/20c", "1/20"].map(|v| { let mut l = line(n, 300.); l["variant"] = v.into(); l["chaos"] = json!((chance(&format!("{n}{v}")).powi(4) * 3000.).ceil() / 10.); l })).collect();
    kinds.insert("SkillGem", gems);
    kinds.insert("Viscera", vec![json!({ "name": "Volatile Viscera", "variant": "Monsters in your Maps have a chance to be Beyond bosses", "chaos": 41, "graph": [0, 1, 4, 2, 6, 7, 9] })]);
    all.extend(kinds.into_iter().map(|(k, l)| json!({ "type": k, "lines": l })));
    book(&json!(all).to_string(), LEAGUE, false, now)
}
thread_local! { static SAVED: std::cell::RefCell<Option<Handle<Recorder>>> = const { std::cell::RefCell::new(None) } }
struct Play<F: Feature> { h: Handle<F>, r: Run, app: Arc<Fake>, all: Features, poe2: bool }
impl<F: Feature> Play<F> {
    fn new<B: Body>(out: PathBuf, poe2: bool, tag: &str, more: Value, feature: impl Fn() -> F + Send + Sync + 'static, window: impl Fn(woke_window::At, Handle<F>, &mut gpui::Window, &mut gpui::Context<B>) -> B + 'static, files: impl Fn(Option<Game>, &str, &Value) -> Asked + Send + Sync + 'static) -> Play<F> {
        let mut entry = B::first(poe2);
        for (k, v) in json!({ "wmId": 3, "wmType": B::KIND, "wmWants": "show", "anchor": { "pos": "tl", "x": 1, "y": 1 } }).as_object().unwrap().iter().chain(more.as_object().unwrap()) { entry[k] = v.clone() }
        let app = Fake::new(entry.clone(), json!({}), files);
        let all = Features::new(app.clone(), Played::new(game(poe2), LEAGUE));
        // The Market window tells when the last prices couldn't be saved.
        if B::KIND == woke_market::KIND { SAVED.with(|s| *s.borrow_mut() = Some(all.add(Recorder::default))) }
        let h = all.add(feature);
        all.settings(&on(B::KIND));
        all.prices(prices(poe2));
        let mut r = Run::new(out, tag, poe2, (1280., 1000.), vec![entry], { let h = h.clone(); move |a: &mut Windows| a.add(move |at, w, cx| window(at, h.clone(), w, cx)) });
        r.open(0, None);
        Play { h, r, app, all, poe2 }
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
    /// Its icon, over the game.
    fn dock(&mut self, kind: &str, icon: impl Fn(Handle<F>) -> Box<dyn woke_dock::play::Tool> + 'static) -> gpui::Entity<Dock> {
        let h = self.h.clone();
        let mut set = Settings::new(if self.poe2 { Game::Poe2 } else { Game::Poe1 }, json!({ "widgets": [{ "wmId": 3, "wmType": kind }] }));
        let id = set.book().modules.iter().find(|m| m.widgets.iter().any(|w| w == kind)).unwrap().id.clone();
        set.set_module(&id, true);
        self.r.with(|s, _, cx| {
            use gpui::AppContext as _;
            let d = cx.new(|cx| { let mut d = Dock::new(std::rc::Rc::new(std::cell::RefCell::new(set)), 0., cx); d.add(&h, move |h, _| Some(icon(h)), cx); d.state(true, false, false, cx); d });
            s.over = Some(d.clone().into());
            d
        })
    }
    fn mouse_on(&mut self, d: &gpui::Entity<Dock>, on: &[Spot]) { let all: Vec<u32> = on.iter().map(|s| s.number()).collect(); let d = d.clone(); self.r.with(|_, _, cx| d.update(cx, |d, cx| d.mouse_over(&all, cx))); self.r.settle() }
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
    use woke_market::deck_tool::{Do, KIND, Place};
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
    // Its card over the game: the cheap ones unfold, a card is left out and back, and what is
    // typed for one is kept by a press on New session, for the session it was typed for.
    let d = p.dock(KIND, |h| Box::new(DecksIcon(h)));
    p.mouse_on(&d, &[Spot::Icon("stacked-decks")]);
    p.r.wait("top-card");
    p.mouse_on(&d, &[Spot::Card("stacked-decks")]);
    assert!(p.h.state().unwrap().cheap, "as the window left it");
    p.r.shot("dock-open");
    p.r.click("cheap");
    p.until("folded", |s| !s.cheap);
    p.r.shot("dock-card");
    let is_out = |s: &woke_market::deck_tool::Shown, name: &str| s.now.as_ref().unwrap().summary.as_ref().unwrap().totals.rows.iter().any(|r| *r.name == *name && r.out);
    p.on(&first, "leave");
    p.until("out from the card", |s| is_out(s, &first));
    p.r.shot("dock-note");
    assert!(p.r.with(|_, _, cx| d.update(cx, |d, cx| d.undo_note(cx))), "its note has Undo");
    p.until("back by its note", |s| !is_out(s, &first));
    p.mouse_on(&d, &[Spot::Card("stacked-decks")]);
    p.r.click(&format!("price {first}"));
    p.write("55");
    p.r.shot("dock-typing");
    p.r.click("new");
    p.until("ended", |s| s.now.is_none() && s.saved == 9);
    p.h.act(Do::Open(Place::Window, Some("deck-now".into())));
    p.until("kept for it", |s| s.open.as_ref().is_some_and(|o| o.summary.totals.rows.iter().any(|r| r.name == first && r.mine && r.each == Some(55.))));
    p.end();
    let mut p = Play::new(out, false, "decks-none", json!({ "seenUntil": now }), Decks::default, DecksWindow::new, |_: Option<Game>, _: &str, _: &Value| Ok("[]".into()));
    p.until("read", |s| s.files == woke_market::deck_tool::Files::Read);
    p.r.shot("none");
    p.end();
}
/// What the app would have saved, and poe.ninja's pages of how much there is.
fn saved(poe2: bool) -> impl Fn(Option<Game>, &str, &Value) -> Asked + Send + Sync + 'static {
    let list = prices(poe2).list().clone();
    let now = woke_base::time::now_ms() as f64;
    move |_, op, a| {
        let was = |name: &str, seed: f64| 0.8 + 0.4 * chance(&format!("{name}{}", seed.round()));
        let item = |i: &woke_net::prices::list::Item, by: f64| json!({ "type": &*i.kind, "name": &*i.name, "variant": &*i.variant, "chaos": i.chaos * by });
        let divine = list.divine.map(|d| d * 0.96);
        Ok(match op {
            "market-save" => json!(null),
            "market-latest" => json!([]),
            "market-at" => json!({ "ts": a["ts"], "divine": divine, "items": list.items.iter().map(|i| item(i, if &*i.name == "Divine Orb" { 0.96 } else { was(&i.name, 1.) })).collect::<Vec<_>>() }),
            "market-daily-date" => json!([]),
            "market-daily-item" => json!(list.items.iter().filter(|i| a["type"] == *i.kind && a["name"] == *i.name && a["variant"] == *i.variant).flat_map(|i| (1..15).rev().map(|d| { let mut v = item(i, was(&i.name, f64::from(d)) - f64::from(d) * 0.02); let ts = now - f64::from(d) * 86_400_000.; v["ts"] = json!(ts); v["divine"] = json!(divine); v["date"] = json!(woke_net::prices::poe2::utc_day(ts)); v })).collect::<Vec<_>>()),
            "market-series" => {
                let n = (a["span"].as_f64().unwrap() / 1_800_000.) as i32;
                let rows: serde_json::Map<String, Value> = list.items.iter().filter(|i| a["type"] == *i.kind && chance(&i.name) > 0.2).map(|i| (format!("{}\0{}", i.name, i.variant), (0..n).map(|k| json!(i.chaos * (0.95 + 0.1 * chance(&format!("{}{k}", i.name))))).collect())).collect();
                json!({ "times": (0..n).map(|k| now - f64::from(n - k) * 1_800_000.).collect::<Vec<_>>(), "rows": rows })
            }
            "ninja-overview" => {
                let all: Vec<_> = list.items.iter().filter(|i| a["type"] == *i.kind).collect();
                if a["type"] == "Oil" { return Err("500".into()) }
                if a["of"] == "exchange" { json!({ "page": { "core": { "primary": "chaos" }, "items": all.iter().map(|i| json!({ "id": &*i.name, "name": &*i.name })).collect::<Vec<_>>(), "lines": all.iter().map(|i| json!({ "id": &*i.name, "volumePrimaryValue": i.chaos.sqrt() * chance(&format!("{}v", i.name)).powi(3) * 90_000. })).collect::<Vec<_>>() } }) }
                else { json!({ "page": { "lines": all.iter().map(|i| json!({ "name": &*i.name, "listingCount": (chance(&format!("{}v", i.name)).powi(3) * 900.).ceil(), "chaosValue": i.chaos })).collect::<Vec<_>>() } }) }
            }
            op => panic!("asked for {op}"),
        }.to_string())
    }
}
fn market(out: PathBuf, poe2: bool) {
    use woke_market::browse::Range;
    use woke_market::feature::{Do, Tab};
    use woke_market::map::View;
    let watch = json!([{ "type": "Currency", "name": "Divine Orb", "variant": "" }, { "type": "Currency", "name": "Mirror of Kalandra", "variant": "" }, { "type": "Currency", "name": "Exalted Orb", "variant": "" }]);
    let tool = if poe2 { json!({ "poe2": { "watchlist": watch, "minChaos": 5, "typeFilter": "" } }) } else { json!({ "watchlist": watch }) };
    let mut p = Play::new(out, poe2, "market", tool, Market::default, |at, h, w, cx| MarketWindow::new(at, h, SAVED.with(|s| s.borrow().clone().unwrap()), w, cx), saved(poe2));

    // Prices.
    p.until("the shelf", |s| s.shelf.is_some() && s.picks.tab == Tab::Prices);
    p.r.shot("prices");
    p.r.click("sort-name");
    p.until("by name", |s| s.picks.sort == woke_market::browse::Sort::Name && !s.picks.desc);
    p.r.click("sort-value");
    p.until("by value", |s| s.picks.sort == woke_market::browse::Sort::Value && s.picks.desc);
    p.r.key("shift-left");
    p.until("3 days", |s| s.picks.range == Range::D3);
    p.r.key("shift-left");
    p.until("saved prices", |s| s.picks.range == Range::D2 && s.shelf.as_ref().is_some_and(|x| !x.reading));
    p.r.shot("prices-saved");
    p.r.key("/");
    p.write(if poe2 { "rune" } else { "of" });
    p.r.settle();
    p.r.shot("prices-typed");
    let other = p.h.state().unwrap().shelf.as_ref().unwrap().groups.iter().flat_map(|g| &g.all).map(|c| c.kind.to_string()).find(|k| p.r.find(&format!("also-{k}")).is_some()).expect("hits elsewhere");
    p.r.click(&format!("also-{other}"));
    p.until("the other category", |s| *s.shelf.as_ref().unwrap().kind == *other);
    p.r.key("down");
    p.r.key("enter");
    p.r.shot("prices-menu");
    assert!(p.r.back(3), "the menu");
    p.r.key("/");
    assert!(p.r.back(3), "the word");
    for kind in if poe2 { ["UniqueWeapon", "UniqueAccessory", "Runes"] } else { ["SkillGem", "Viscera", "UniqueArmour"] } {
        p.r.click(&format!("cat-{kind}"));
        p.until(kind, |s| *s.shelf.as_ref().unwrap().kind == *kind && !s.shelf.as_ref().unwrap().reading);
        p.r.shot(&format!("prices-{kind}"));
    }
    if !poe2 { p.r.click("cat-SkillGem"); p.until("gems", |s| *s.shelf.as_ref().unwrap().kind == *"SkillGem"); p.r.click("gems"); p.until("only corrupted", |s| s.picks.gems == woke_market::moves::Corrupted::Only); }
    p.r.click("skip-thin");
    p.until("only sure", |s| s.picks.sure);
    p.r.key("/");
    p.write("zzz");
    p.r.settle();
    p.r.shot("prices-none");
    p.r.back(3);

    // Map.
    p.h.act(Do::Tab(Tab::Map));
    let s = p.until("tiles", |s| s.map.as_ref().is_some_and(|m| !m.reading && !m.tiles.is_empty()));
    p.r.shot("map");
    let first = s.map.as_ref().unwrap().tiles.iter().position(|t| matches!(t.what, woke_market::map::What::Item(_))).unwrap();
    p.r.click(&format!("tile-{first}"));
    p.until("picked", |s| s.map.as_ref().unwrap().picked.as_ref().is_some_and(|p| p.league.is_some()));
    let at = p.r.at("price-line");
    p.r.hover(at.center());
    p.r.shot("map-picked");
    p.h.act(Do::Pick(None));
    p.until("closed", |s| s.map.as_ref().unwrap().picked.is_none());
    p.h.act(Do::Map(View::Uniques));
    p.until("uniques", |s| s.picks.map == View::Uniques && s.map.as_ref().is_some_and(|m| !m.reading));
    p.r.shot("map-uniques");

    // Movers.
    p.h.act(Do::Tab(Tab::Movers));
    let s = p.until("movers", |s| !s.movers.is_empty());
    p.r.shot("movers");
    p.r.key("down");
    p.r.key("w");
    p.until("watched", |s| s.watched.len() == 4);
    p.r.key("/");
    p.write(if poe2 { "rune" } else { "essence of" });
    p.r.settle();
    p.r.shot("search");
    assert!(p.r.back(3));
    drop(s);

    // Watchlist.
    p.h.act(Do::Tab(Tab::Watchlist));
    p.until("lines", |s| s.picks.tab == Tab::Watchlist && s.watched.iter().filter(|r| r.line.is_some()).count() >= 3);
    p.r.shot("watchlist");
    p.r.click("alerts");
    p.r.shot("editor");
    p.r.click("above");
    p.write("1");
    p.r.key("enter");
    let s = p.until("an alert", |s| s.watched.iter().any(|r| r.watched.any()));
    p.r.click("below");
    p.write("0.5");
    assert!(p.r.back(3), "the box");
    p.r.settle();
    assert_eq!(p.h.state().unwrap().watched, s.watched, "Escape keeps nothing");
    assert!(p.r.back(3), "the editor");
    p.r.gone("editor");
    p.r.shot("alert");
    p.r.key("down");
    p.r.key("delete");
    p.until("not watched", |s| s.watched.len() == 3);
    p.r.click("note-undo");
    p.until("back", |s| s.watched.len() == 4);
    // The note about the others doesn't lie over the only one left: its alerts open with it still up.
    for left in (1..4).rev() { p.r.click("star"); p.until("one less", |s| s.watched.len() == left); p.r.settle() }
    p.r.at("note");
    p.r.click("alerts");
    p.r.wait("editor");
    p.r.shot("one-left");

    // Its card over the game: what is past an alert, and what a divine is worth.
    let mirror = ("Currency".into(), "Mirror of Kalandra".into(), "".into());
    if !p.h.state().unwrap().watched.iter().any(|r| *r.watched.name == *"Mirror of Kalandra") { p.h.act(Do::Watch(mirror)); }
    let s = p.until("the mirror", |s| s.watched.iter().any(|r| *r.watched.name == *"Mirror of Kalandra" && r.now.is_some()));
    for r in &s.watched { let w = &r.watched; p.h.act(Do::Alert((w.kind.clone(), w.name.clone(), w.variant.clone()), woke_market::alerts::Side::Below, Some(9_999_999.))); }
    p.until("the alerts", |s| s.watched.iter().all(|r| r.watched.any()));
    p.all.prices(prices(poe2));
    p.all.log_opened(woke_feature::log::Opened { path: "a".into(), poe2, id: 1, at: 0 });
    p.all.log_lines("a", &["2026/12/24 10:00:00 1 abc [DEBUG Client 1] Generating level 60 area \"HideoutLuxurious\" with seed 7", "2026/12/24 10:00:01 2 abc [INFO Client 1] : You have entered Luxurious Hideout."].map(String::from), |_| Some(woke_base::time::now_ms()), 1);
    p.until("past it", |s| s.home && s.past().any(|r| *r.watched.name == *"Mirror of Kalandra"));
    let d = p.dock(woke_market::KIND, |h| Box::new(MarketIcon(h)));
    p.mouse_on(&d, &[Spot::Icon("market")]);
    p.r.wait("past-Mirror of Kalandra");
    p.mouse_on(&d, &[Spot::Card("market")]);
    p.r.shot("dock-card");

    // From the search over the game: whatever was filtered.
    p.r.open(0, Some(json!({ "search": "divine orb" })));
    p.until("searched", |s| s.then.is_some());
    p.r.at("row-0");
    p.r.open(0, Some(json!({ "tab": "prices" })));
    p.until("prices", |s| s.picks.tab == Tab::Prices);
    p.end();
}
/// PoE 2 with a record of only 3 days: the days before are empty, not filled with the first price.
fn three_days(out: PathBuf) {
    use woke_market::browse::Range;
    use woke_market::feature::Do;
    use woke_net::prices::poe2::{self, PriceDays};
    let (now, day) = (woke_base::time::now_ms() as f64, 86_400_000.);
    let page = |n: &str| -> Option<Value> { serde_json::from_str(&std::fs::read_to_string(fixtures().join(format!("poe2-ninja/{n}.json"))).ok()?).ok() };
    let answers: Vec<_> = poe2::sources(LEAGUE, &[]).into_iter().map(|s| { let a = page(s.path.rsplit('=').next().unwrap()); (s, a) }).collect();
    let mut days = PriceDays { days: [2., 1.].map(|d| poe2::utc_day(now - d * day)).to_vec(), ..PriceDays::default() };
    let list = prices(true).list();
    // One in five was first seen yesterday.
    for i in &list.items { days.prices.insert(format!("{}|{}|{}", i.kind, i.name, i.variant), vec![(chance(&i.name) > 0.2).then_some(i.chaos * (0.8 + chance(&i.name) * 0.4)), Some(i.chaos * (0.85 + chance(&i.variant) * 0.3))]); }
    let text = poe2::overviews(LEAGUE, &answers, &mut Default::default(), &mut days, None, now).unwrap();
    let mut p = Play::new(out, true, "three-days", json!({}), Market::default, |at, h, w, cx| MarketWindow::new(at, h, SAVED.with(|s| s.borrow().clone().unwrap()), w, cx), saved(true));
    p.all.prices(book(&text, LEAGUE, true, now - 60_000.));
    p.h.act(Do::Category("UniqueWeapon".into()));
    let s = p.until("three days", |s| s.shelf.as_ref().is_some_and(|x| *x.kind == *"UniqueWeapon" && x.rows.iter().any(|r| r.short == Some(2))));
    let rows = &s.shelf.as_ref().unwrap().rows;
    assert!(rows.iter().all(|r| r.line.len() <= 3 && !woke_market::browse::note(r, Range::D7).contains("every day")));
    p.r.shot("week");
    p.h.act(Do::Range(Range::H24));
    p.until("a day", |s| s.picks.range == Range::H24 && s.shelf.as_ref().is_some_and(|x| !x.reading));
    p.r.shot("day");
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
    if is("market") { market(out.clone(), false) }
    if is("market2") { named(true); market(out.clone(), true) }
    if is("three-days") { three_days(out.clone()) }
    std::process::exit(0);
}
}
