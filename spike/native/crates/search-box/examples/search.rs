//! The search box off screen, on Linux with no display: worked with the keys and
//! the mouse in both games, and drawn to pictures.
//! `cargo run -p woke-search-box --example search -- <out folder> [query ...]`
//! With queries it only draws those.
#[cfg(target_os = "linux")]
#[path = "../../window/examples/stage/mod.rs"]
mod stage;

#[cfg(target_os = "linux")]
mod play {
    use super::stage::Run;
    use gpui::{prelude::*, *};
    use serde_json::Value;
    use std::io::{BufRead, BufReader};
    use std::path::{Path, PathBuf};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
    use std::time::{Duration, Instant};
    use woke_core::data::{Game as Data, GameData};
    use woke_net::prices::book::PriceBook;
    use woke_search::world::World;
    use woke_search::{Reading, Search};
    use woke_search_box::{By, Event, Given, SearchBox, Shelf, Unid};
    use woke_search_rows::saved::{Keeps, Saved, SavedItems};
    use woke_settings::{Game, Settings};

    /// As if each thing had cost 50 chaos at the start of Market's range.
    fn saved_half(ask: Value) -> Option<Value> {
        let name = ask["names"][0].as_str()?;
        Some(serde_json::json!({ "times": [0], "rows": { format!("{name}\0"): [50.] } }))
    }
    /// The Regex library's own, off the settings.
    struct Regexes;
    impl Keeps for Regexes {
        fn kept(&self, cx: &woke_search_rows::Cx) -> Vec<Saved> { (cx.tool)(woke_regex_library::KIND).map_or(vec![], |t| woke_regex_library::search_box::kept(&woke_regex_library::list::Library::read(&t, cx.poe2))) }
    }
    /// Atlas strategies' own, the same way.
    struct Strategies;
    impl Keeps for Strategies {
        fn kept(&self, cx: &woke_search_rows::Cx) -> Vec<Saved> { (cx.tool)(woke_atlas::KIND).map_or(vec![], |t| woke_atlas::search_box::kept(&woke_atlas::strategies::Library::read(&t))) }
    }
    /// Voices' counts were asked for.
    static LOOKED: AtomicBool = AtomicBool::new(false);
    /// Three hours went by since.
    static LATER: AtomicBool = AtomicBool::new(false);
    fn asked_at() -> f64 { woke_base::time::now_ms() as f64 - if LATER.load(Relaxed) { 3. * 3_600_000. } else { 60_000. } }
    /// Nothing here goes out.
    struct Nobody;
    impl woke_net::http::Transport for Nobody { fn send(&self, _: &woke_net::http::Request) -> Result<woke_net::http::Response, String> { Err("off".into()) } }
    struct Play { r: Run, b: Entity<SearchBox>, given: Given, told: std::rc::Rc<std::cell::RefCell<Vec<Event>>> }
    fn copy(g: &Given) -> Given {
        Given { search: g.search.clone(), settings: g.settings.clone(), shelf: g.shelf.clone(), loading: g.loading, unit: g.unit, league: g.league.clone(), league_start: g.league_start, offers: g.offers.clone(), unid: g.unid.clone(), ran: g.ran.clone(), exchange: g.exchange.clone(), client: g.client.clone(), everyone: g.everyone, craft: g.craft.clone(), market: g.market, saved: g.saved.clone(), ui_size: g.ui_size, version: g.version.clone() }
    }
    impl Play {
        fn new(out: &Path, game: &str, public: &Path) -> Play {
            let poe2 = game == "poe2";
            let file = std::fs::File::open(Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../goldens/search/found-{game}.ndjson.gz"))).expect("goldens");
            let mut first: Value = serde_json::from_str(&BufReader::new(flate2::read::GzDecoder::new(file)).lines().next().unwrap().unwrap()).unwrap();
            let data = Arc::new(GameData::load(public, if poe2 { Data::Poe2 } else { Data::Poe1 }).unwrap());
            let league = first["league"].as_str().unwrap().to_string();
            let now = woke_base::time::now_ms() as f64;
            // The saved prices have no Voices in PoE 2.
            let mut prices = first["prices"].as_str().unwrap().to_string();
            if poe2 { prices = prices.replacen("{\"overviews\":[", r#"{"overviews":[{"type":"UniqueJewel","lines":[{"name":"Voices","variant":"Sapphire","chaos":110000,"graph":[0,2,4,5,8,12,11],"list":33}]},"#, 1) }
            let book = PriceBook::read(prices.into(), &league, poe2, now).unwrap();
            woke_ui::parts::item::set(Some(std::rc::Rc::new(woke_panel::Names { data: data.clone(), league: league.clone() })));
            woke_panel::related::read_tips(&data);
            let mut settings = Settings::new(if poe2 { Game::Poe2 } else { Game::Poe1 }, first["settings"].take());
            if settings.widget_mut("woke-search").is_none() { settings.value["widgets"].as_array_mut().unwrap().push(serde_json::json!({ "wmType": "woke-search", "wmId": 9001 })) }
            settings.widget_mut("woke-search").unwrap()["hotkey"] = "Ctrl + Space".into();
            if let (Ok(r), Some(m)) = (std::env::var("RANGE"), settings.widget_mut("woke-market-tracker")) { m["priceRange"] = r.into() }
            let given = Given {
                search: Arc::new(Search::new(World::new(data, public))), settings: Arc::new(settings), shelf: Shelf::new(Arc::new(book)), loading: false, unit: Default::default(), league, league_start: None,
                offers: { let mut all: Vec<Arc<dyn woke_search_rows::Offers>> = vec![Arc::new(SavedItems(vec![Arc::new(Regexes), Arc::new(Strategies)]))]; all.extend(woke_mechanics::offers::all()); all.extend(woke_boss_runs::offers::all()); all }, unid: Arc::new(|n| match n {
                    _ if !LOOKED.load(Relaxed) => Unid::Unknown,
                    // Voices' counts: two looked up, one on its way.
                    "Voices, 2 sockets" => Unid::Sells { chaos: 61_000., listings: 21, at: asked_at() },
                    "Voices, 3 sockets" => Unid::Sells { chaos: 240_000., listings: 9, at: asked_at() },
                    "Voices, 4 sockets" if LATER.load(Relaxed) => Unid::TooFew { at: asked_at() },
                    "Voices, 4 sockets" => Unid::Asked { was: None },
                    "Voices" => Unid::Sells { chaos: 92_000., listings: 14, at: asked_at() },
                    _ => Unid::Unknown,
                }), ran: Some(Arc::new(vec![])), exchange: Reading::Waiting,
                client: woke_net::Client::on(woke_net::client::ClientOptions { poe2, ..Default::default() }, Arc::new(Nobody), Default::default()), everyone: false, craft: Some("Alt + C".into()), market: true, saved: Some(Arc::new(saved_half)), ui_size: 100, version: "1.0.0".into(),
            };
            let told: std::rc::Rc<std::cell::RefCell<Vec<Event>>> = Default::default();
            let mut r = Run::new(out.into(), game, poe2, (1920., 1080.), vec![], |_| {});
            let (first, told2) = (Arc::new(copy(&given)), told.clone());
            let b = r.with(|s, w, cx| {
                let b = cx.new(|cx| SearchBox::new(w, cx));
                b.update(cx, |b, cx| b.give(first, cx));
                cx.subscribe(&b, move |_, _, e: &Event, _| told2.borrow_mut().push(match e {
                    Event::Shut { game } => Event::Shut { game: *game }, Event::Keep(f) => Event::Keep(f.clone()), Event::Say(t, u) => Event::Say(t.clone(), u.clone()), Event::Tool(id) => Event::Tool(*id),
                    Event::CheckText(t) => Event::CheckText(t.clone()), Event::Kind(k) => Event::Kind(k.clone()), Event::Market(n) => Event::Market(n.clone()), Event::Exchange => Event::Exchange, Event::Unid(n) => Event::Unid(n.clone()), _ => Event::Updates,
                })).detach();
                s.over = Some(b.clone().into());
                b
            });
            Play { r, b, given, told }
        }
        /// As the app: a change to the settings is made, and a new `Given` handed over.
        fn keep(&mut self) {
            let all: Vec<Event> = std::mem::take(&mut *self.told.borrow_mut());
            let mut left = vec![];
            for e in all {
                if let Event::Keep(f) = e {
                    let mut s = Settings::new(self.given.settings.game, self.given.settings.value.clone());
                    f(s.widget_mut("woke-search").unwrap());
                    self.given.settings = Arc::new(s);
                    let g = Arc::new(copy(&self.given));
                    let b = self.b.clone();
                    self.r.with(|_, _, cx| b.update(cx, |b, cx| b.give(g, cx)));
                } else { left.push(e) }
            }
            *self.told.borrow_mut() = left;
            self.r.settle();
        }
        fn open(&mut self, text: &str, by: By) { let b = self.b.clone(); self.r.with(|_, w, cx| b.update(cx, |b, cx| b.open(text, by, w, cx))); self.found() }
        /// Waits for the search under way.
        fn found(&mut self) {
            let end = Instant::now() + Duration::from_secs(20);
            loop {
                self.r.settle();
                let b = self.b.clone();
                if self.r.with(|_, _, cx| b.read(cx).at_rest(cx)) { return self.r.settle() }
                assert!(Instant::now() < end, "never found");
            }
        }
        fn shut(&mut self) { let b = self.b.clone(); self.r.with(|_, _, cx| b.update(cx, |b, cx| b.shut(true, cx))); self.keep() }
        fn picked(&mut self) -> String { let b = self.b.clone(); self.r.with(|_, _, cx| b.read(cx).picked_name()) }
        fn typed(&mut self, text: &'static str) { for c in text.split("") { if !c.is_empty() { self.r.key(if c == " " { "space" } else { c }) } } self.found() }
    }

    pub fn main() {
        let mut args = std::env::args().skip(1);
        let out = PathBuf::from(args.next().expect("search <out folder> [query ...]"));
        let queries: Vec<String> = args.collect();
        let public = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../../renderer/public");
        let icons = public.join("../../testing/fixtures/icons");
        woke_ui::art::set_fetch(move |url| std::fs::read(icons.join(url.split_once("poecdn.com/")?.1)).ok());
        woke_panel::item_tip::set_data_root(public.clone());
        for game in ["poe1", "poe2"] {
            let mut p = Play::new(&out, game, &public);
            if queries == ["--time"] { time(&mut p, game, &public); std::mem::forget(p); continue }
            let all: Vec<&str> = if !queries.is_empty() { queries.iter().map(String::as_str).collect() } else if game == "poe1" {
                vec!["", "?", "headhunter", "mageblood", "divine", "leather belt", "lightning strike", "vaal grace", "watcher's eye", "the doctor", "glimpse of chaos", "craiceann", "fire resistance", "life gem", "50d/c", "vendor recipe", "shaper", "settings", "oriath", "boots", "zzqx"]
            } else { vec!["", "?", "headhunter", "ingenuity", "fireball", "divine", "heavy belt", "iron rune", "waystone", "arbiter", "life", "voices", "split personality", "from nothing", "zzqx"] };
            for q in all {
                p.open(q, By::Click);
                p.r.shot(&q.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect::<String>());
                p.shut();
            }
            if game == "poe2" && (queries.is_empty() || queries == ["voices"]) { voices(&mut p) }
            if queries.is_empty() { work(&mut p, game == "poe2") }
            p.told.borrow_mut().clear();
            std::mem::forget(p);
        }
    }
    /// From the key to the box drawn, before the graphics card shows it, in ms: cold first, with nothing read or made yet, then 11 more.
    fn time(p: &mut Play, game: &str, public: &Path) {
        let (mut took, mut first) = (vec![], vec![]);
        for i in 0..12 {
            if i == 0 {
                p.given.search = Arc::new(Search::new(World::new(p.given.data().clone(), public)));
                p.given.shelf = Shelf::new(p.given.shelf.book.clone());
            }
            let (g, b) = (Arc::new(copy(&p.given)), p.b.clone());
            let mut parts = vec![];
            if i == 0 {
                // What the search itself takes of it, on data as cold.
                let mut cold = copy(&p.given);
                (cold.search, cold.shelf) = (Arc::new(Search::new(World::new(p.given.data().clone(), public))), Shelf::new(p.given.shelf.book.clone()));
                let t = Instant::now(); cold.shelf.prices(); parts.push(format!("prices {:?}", t.elapsed()));
                let t = Instant::now(); cold.stock(); parts.push(format!("stock {:?}", t.elapsed()));
                let t = Instant::now(); cold.find("", Default::default()); parts.push(format!("find {:?}", t.elapsed()));
                let t = Instant::now(); cold.find("", Default::default()); parts.push(format!("again {:?}", t.elapsed()));
            }
            let from = Instant::now();
            // The box is drawn at once, and what it found a moment later.
            let seen = std::rc::Rc::new(std::cell::Cell::new(0.));
            let drawn = seen.clone();
            p.r.with(|_, w, cx| {
                b.update(cx, |b, cx| { b.give(g, cx); b.open("", By::Click, w, cx) });
                w.defer(cx, move |w, cx| { w.draw(cx).clear(cx); drawn.set(from.elapsed().as_secs_f64() * 1000.) });
            });
            first.push(format!("{:.1}", seen.get()));
            parts.push(format!("opened and found {:?}", from.elapsed()));
            p.r.release(point(px(0.), px(0.)));
            if i == 0 { for part in &parts { print!("{part} ") } println!() }
            took.push(format!("{:.1}", from.elapsed().as_secs_f64() * 1000.));
            p.found();
            p.shut();
        }
        println!("{game} native: the box {} ms; with what it found {} ms", first.join(" "), took.join(" "));
    }
    /// The keys and the mouse.
    /// One click asks trade for every version and an unidentified copy. An hour later it offers to again.
    fn voices(p: &mut Play) {
        p.open("voices", By::Click);
        p.told.borrow_mut().clear();
        p.r.click("fetch");
        let asked: Vec<String> = p.told.borrow().iter().filter_map(|e| if let Event::Unid(n) = e { Some(n.clone()) } else { None }).collect();
        assert_eq!(asked, ["Voices", "Voices, 4 sockets", "Voices, 3 sockets", "Voices, 2 sockets"], "the last asked for is looked up first");
        LOOKED.store(true, Relaxed);
        p.shut();
        p.open("voices", By::Click);
        p.r.shot("voices-fetched");
        LATER.store(true, Relaxed);
        p.shut();
        p.open("voices", By::Click);
        p.r.shot("voices-old");
        p.told.borrow_mut().clear();
        p.r.click("fetch");
        assert_eq!(p.told.borrow().iter().filter(|e| matches!(e, Event::Unid(_))).count(), 4, "all of them are old");
        p.shut();
        LOOKED.store(false, Relaxed);
    }
    fn work(p: &mut Play, poe2: bool) {
        p.open("", By::Letters);
        p.typed("headhunter");
        assert!(p.picked().contains("Headhunter"), "{}", p.picked());
        p.r.shot("typed");
        // What it cost before, on its week or on its version.
        { let week = p.r.names().iter().any(|n| n == "week"); let at = p.r.at(if week { "week" } else { "price-0" }).center(); p.r.hover(at); p.r.later(Duration::from_secs(1)); }
        p.r.shot("tooltip");
        p.shut();
        // The skill a unique gives opens its own tooltip from the unique's.
        let skills: &[(&str, &str, &str)] = if poe2 { &[("hallowed monarch", "Holyflame Link", "skill"), ("fidelio", "Curtain Call", "item-skill"), ("bone wand", "Bone Blast", "base-skill")] } else { &[("allelopathy", "Blight", "skill"), ("bubonic trail", "Death Walk", "item-skill")] };
        for (item, skill, shot) in skills {
            p.open(item, By::Click);
            { let at = p.r.at(&format!("skill {skill}")).center(); p.r.hover(at); p.r.later(Duration::from_secs(1)); }
            p.r.shot(shot);
            p.shut();
        }
        // In a tooltip over a row, the same with Alt held.
        let (base, skill) = if poe2 { ("lavish crown", "Holyflame Link") } else { ("satin gloves", "Blight") };
        p.open(base, By::Click);
        println!("{base}: {:?}", p.r.names().into_iter().filter(|n| n.starts_with("on-base")).collect::<Vec<_>>());
        for i in 0..6 {
            let Some(row) = p.r.names().into_iter().find(|n| *n == format!("on-base {i}")) else { break };
            let at = p.r.at(&row).center();
            p.r.hover(at); p.r.later(Duration::from_secs(1));
            if !p.r.names().iter().any(|n| *n == format!("skill {skill}")) { p.r.hover(point(px(1.), px(1.))); continue }
            let word = p.r.at(&format!("skill {skill}")).center();
            for _ in 0..2 { p.r.hover_with(word, gpui::Modifiers::alt()); p.r.later(Duration::from_millis(300)); }
            p.r.shot("alt-skill");
            break
        }
        p.r.hover(point(px(1.), px(1.)));
        p.shut();
        // A click on another version's plate changes the tooltip over it.
        for (item, row, shot) in if poe2 { [("matsya", "price-1", "version")] } else { [("impresence", "price-2", "version")] } {
            p.open(item, By::Click);
            if p.r.names().iter().any(|n| n == row) { p.r.click(row); p.r.settle(); p.r.shot(shot) } else { println!("{item}: no {row}") }
            p.shut();
        }
        // An underlined word says what it means: on a unique, a base, what lies under a unique, a rune and a gem.
        let words: &[(&str, &str, &str)] = if poe2 { &[("greentusk", "Parried", "unique"), ("gemini bow", "Projectile", "base"), ("iron rune", "Physical", "rune"), ("fireball", "Projectile", "gem")] } else { &[("tawm", "Onslaught", "unique")] };
        for (item, _, shot) in words {
            p.open(item, By::Click);
            let all: Vec<String> = p.r.names().into_iter().filter(|n| n.starts_with("keyword ")).collect();
            println!("{item}: {all:?}");
            if let Some(first) = all.first() { let at = p.r.at(first).center(); p.r.hover(at); p.r.later(Duration::from_secs(1)); p.r.shot(&format!("word-{shot}")) }
            p.shut();
        }
        p.open("", By::Letters);
        p.typed("headhunter");
        p.r.key("down");
        let second = p.picked();
        assert!(second != "Headhunter", "{second}");
        p.r.key("up");
        p.r.key("ctrl-right");
        p.r.key("ctrl-left");
        p.r.key("ctrl-p");
        p.keep();
        if !poe2 { p.r.wait("pins"); p.r.shot("pinned") }
        p.r.click("groups");
        p.r.settle();
        p.r.shot("cog");
        p.r.key("enter");
        p.told.borrow_mut().clear();
        // After a click on a row the next letter still goes behind the others.
        p.open("", By::Click);
        p.typed("zzq");
        p.r.click(if poe2 { "row l:web:poe2wiki" } else { "row l:web:poewiki" });
        p.r.settle();
        p.typed("x");
        assert!(p.picked().contains("\"zzqx\""), "{}", p.picked());
        // It is dragged by its bar, and sized by an edge.
        let from = { let b = p.r.at("find"); point(b.left() + px(6.), b.center().y) };
        p.r.drag(from, point(from.x + px(80.), from.y + px(60.)));
        p.keep();
        let anchor = p.given.settings.widget("woke-search")["anchor"].clone();
        assert!(anchor["y"].as_f64().unwrap() > 16., "{anchor}");
        // Esc's own way out, and what was typed is in Recent the next time.
        p.shut();
        p.open("", By::Key);
        p.r.shot("recent");
        assert!(!p.picked().is_empty());
        p.shut();
    }
}
#[cfg(target_os = "linux")]
fn main() { play::main() }
#[cfg(not(target_os = "linux"))]
fn main() {}
