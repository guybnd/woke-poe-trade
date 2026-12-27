//! What All tools, the layout pop-up and the first-run help do, in both games.
use super::*;
use gpui::{TestAppContext, VisualTestContext};
// Not gpui's own, which `super` brings along.
use std::prelude::v1::test;
use serde_json::json;
use woke_settings::{Book, Game};

const PRICES: &str = r#"{"lines":[{"type":"Currency","lines":[{"name":"Divine Orb","chaos":200},{"name":"Essence Dust","chaos":0.01}]},{"type":"UniqueAccessory","lines":[{"name":"Mageblood","variant":"4 Flasks","chaos":40000},{"name":"Mageblood","variant":"5 Flasks","chaos":90000}]},{"type":"Essence","lines":[{"name":"Deafening Essence of Woe","chaos":4}]}]}"#;

struct Open<'a> { dock: Entity<Dock>, settings: Shared, said: Rc<RefCell<Vec<String>>>, cx: &'a mut VisualTestContext }
impl Open<'_> {
    fn new<'a>(game: Game, cx: &'a mut TestAppContext, setup: impl FnOnce(&mut Settings)) -> Open<'a> {
        let mut s = Settings::new(game, Book::of(game).default.clone());
        s.migrate_dock();
        setup(&mut s);
        let settings: Shared = Rc::new(RefCell::new(s));
        let (shared, said) = (settings.clone(), Rc::new(RefCell::new(vec![])));
        let (dock, cx) = cx.add_window_view(|w, cx| Dock::new(shared, w, cx));
        let all = said.clone();
        cx.update(|_, cx| cx.subscribe(&dock, move |_, e: &DockEvent, _| all.borrow_mut().push(match e {
            DockEvent::Changed | DockEvent::Near(_) => return,
            DockEvent::Open { kind, .. } => format!("open {kind}"),
            DockEvent::Close { kind, .. } => format!("close {kind}"),
            DockEvent::Paste(item) => format!("paste {item}"),
            DockEvent::Settings(kind) => format!("settings {kind}"),
            DockEvent::Search(text) => format!("search {text}"),
            DockEvent::Peek { kind, .. } => format!("peek {kind}"),
            DockEvent::Updates => "updates".into(),
            DockEvent::Restart => "restart".into(),
            DockEvent::Page(v) => format!("{} {}", v["do"].as_str().unwrap(), v["arg"].as_str().unwrap()),
        })).detach());
        Open { dock, settings, said, cx }
    }
    fn act<R>(&mut self, f: impl FnOnce(&mut Dock, &mut Window, &mut Context<Dock>) -> R) -> R {
        let r = self.dock.update_in(self.cx, f);
        self.cx.run_until_parked();
        r
    }
    fn said(&self) -> Vec<String> { std::mem::take(&mut *self.said.borrow_mut()) }
    fn find(&mut self, text: &'static str) {
        self.act(|d, w, cx| d.show(Popup::Launcher, Point::default(), w, cx));
        self.act(|d, _, cx| d.find.update(cx, |f, cx| f.set(text, cx)));
        self.act(|d, _, cx| d.typed(cx));
    }
}
fn priced(o: &mut Open) {
    let book = PriceBook::read(PRICES.into(), "Test", o.settings.borrow().poe2(), 0.).unwrap();
    o.act(|d, _, cx| d.prices(Some(Arc::new(book)), None, cx));
}

fn enter_opens_the_right_one(game: Game, cx: &mut TestAppContext) {
    let mut o = Open::new(game, cx, |_| ());
    priced(&mut o);
    o.find("mageblood");
    o.act(|d, _, cx| d.open_first(cx));
    assert_eq!(o.said(), ["search Mageblood"]);
    // A price beats a tool that would first have to be placed.
    o.find("essence");
    assert_eq!(o.act(|d, _, cx| d.found(cx).iter().any(|g| !g.1.is_empty())), game == Game::Poe1, "the Essence scan");
    o.act(|d, _, cx| d.open_first(cx));
    assert_eq!(o.said(), ["search Essence Dust"]);
    // One that is placed beats a price; with no price the first tool opens.
    let id = o.settings.borrow_mut().place("woke-loot-filter");
    o.settings.borrow_mut().set_open(id, false);
    o.find("loot filter");
    o.act(|d, _, cx| d.open_first(cx));
    assert_eq!(o.said(), ["open woke-loot-filter"], "Enter says nothing of its key");
    // Open already: Enter brings it up, it never shuts it.
    o.find("loot filter");
    o.act(|d, _, cx| d.open_first(cx));
    assert_eq!(o.said(), ["open woke-loot-filter"]);
}
#[gpui::test]
fn enter_poe1(cx: &mut TestAppContext) { enter_opens_the_right_one(Game::Poe1, cx) }
#[gpui::test]
fn enter_poe2(cx: &mut TestAppContext) { enter_opens_the_right_one(Game::Poe2, cx) }

#[gpui::test]
fn an_update_fills_its_icon_and_then_restarts(cx: &mut TestAppContext) {
    let mut o = Open::new(Game::Poe2, cx, |_| ());
    let fetching = |p| Some(Update::Fetching { version: "2.0.3".into(), part: p });
    o.act(|d, _, cx| d.set_update(fetching(None), cx));
    o.act(|d, _, _| d.tip = Some(Tip { name: "Downloading 2.0.3".into(), open: false, keys: None, at: Bounds::default() }));
    o.act(|d, _, cx| d.set_update(fetching(Some(0.4)), cx));
    assert_eq!(o.act(|d, _, _| d.tip.as_ref().unwrap().name.clone()), "Downloading 2.0.3 · 40%", "the tip counts along");
    o.act(|d, _, cx| d.update_clicked(cx));
    assert_eq!(o.said(), ["updates"], "nothing restarts before it's here");
    o.act(|d, _, cx| d.set_update(Some(Update::Ready { version: "2.0.3".into() }), cx));
    o.act(|d, _, cx| d.update_clicked(cx));
    assert_eq!(o.said(), ["restart"]);
    o.act(|d, _, cx| d.set_update(None, cx));
    o.act(|d, _, cx| d.update_clicked(cx));
    assert!(o.said().is_empty());
}

fn prices_need_the_market(game: Game, cx: &mut TestAppContext) {
    let mut o = Open::new(game, cx, |s| s.set_module("market", false));
    priced(&mut o);
    o.find("mageblood");
    assert_eq!(o.act(|d, _, _| d.priced.len()), 0);
    o.settings.borrow_mut().set_module("market", true);
    o.find("mageblood");
    assert_eq!(o.act(|d, _, _| d.priced.len()), 1);
    // The names are let go with the overlay.
    o.act(|d, _, cx| d.rest(cx));
    assert!(o.act(|d, _, _| d.names.is_none() && d.priced.is_empty()));
}
#[gpui::test]
fn market_poe1(cx: &mut TestAppContext) { prices_need_the_market(Game::Poe1, cx) }
#[gpui::test]
fn market_poe2(cx: &mut TestAppContext) { prices_need_the_market(Game::Poe2, cx) }

fn first_run(game: Game, cx: &mut TestAppContext) {
    let mut o = Open::new(game, cx, |s| s.value["woke"]["welcome"] = json!({ "due": true, "labelOpens": 3 }));
    let state = |o: &Open| o.settings.borrow().value["woke"]["welcome"].clone();
    o.act(|_, _, cx| cx.notify());
    assert!(o.act(|d, _, _| d.carded && !d.labelled));
    // Settings open doesn't end it, a tool does; the names wait for the next opening.
    o.act(|d, _, cx| { let t = d.settings.borrow().tabs().into_iter().find(|t| t.kind == "settings").unwrap(); d.toggle(&t, cx) });
    assert_eq!(state(&o)["due"], true);
    { let mut s = o.settings.borrow_mut(); let id = s.widget("settings")["wmId"].as_i64().unwrap(); s.set_open(id, false) }
    o.act(|d, _, cx| d.place("woke-loot-filter", cx));
    assert_eq!(state(&o)["due"], false);
    assert!(o.act(|d, _, _| !d.labelled));
    o.act(|d, _, cx| d.rest(cx));
    assert_eq!(state(&o)["labelOpens"], 3);
    // Here the dock stays drawn, so every rest is an opening's end.
    for left in [2, 1, 0, 0] {
        o.act(|d, _, cx| d.rest(cx));
        assert_eq!(state(&o)["labelOpens"], left);
    }
}
#[gpui::test]
fn first_run_poe1(cx: &mut TestAppContext) { first_run(Game::Poe1, cx) }
#[gpui::test]
fn first_run_poe2(cx: &mut TestAppContext) { first_run(Game::Poe2, cx) }

/// Only what was picked is told, by the look that is worn: also after it changed elsewhere.
fn looks_go_to_the_page(game: Game, cx: &mut TestAppContext) {
    let mut o = Open::new(game, cx, |_| ());
    let own = game == Game::Poe2;
    o.act(|_, _, cx| { let mut l = woke_ui::look::now(); l.ui_size = 155.; woke_ui::look::set(l, cx) });
    o.act(|d, _, cx| d.set_looks(Looks { poe2: own, size: 160 }, cx));
    o.act(|d, _, cx| d.set_looks(Looks { poe2: !own, size: 155 }, cx));
    assert_eq!(o.said(), ["ui-size 160", if own { "art poe1" } else { "art poe2" }]);
    o.act(|_, _, cx| woke_ui::look::set_art(own, if own { woke_ui::art::Set::Poe2 } else { woke_ui::art::Set::Poe1 }, cx));
    o.act(|d, _, cx| d.set_looks(Looks { poe2: !own, size: 155 }, cx));
    assert_eq!(o.said().last().unwrap(), if own { "art poe1" } else { "art poe2" }, "picked again after it was changed in another window");
}
#[test]
fn an_older_unit_still_counts() {
    let mut s = Settings::new(Game::Poe2, Book::of(Game::Poe2).default.clone());
    s.value["woke"]["priceUnit"] = Value::Null;
    s.value["woke"]["poe2"] = json!({ "smallUnit": "chaos" });
    assert_eq!(price_unit(&s), PriceUnit::Chaos);
    s.value["woke"]["priceUnit"] = json!({ "poe2": "ex" });
    assert_eq!(price_unit(&s), PriceUnit::Exalt);
}

#[gpui::test]
fn looks_poe1(cx: &mut TestAppContext) { looks_go_to_the_page(Game::Poe1, cx) }
#[gpui::test]
fn looks_poe2(cx: &mut TestAppContext) { looks_go_to_the_page(Game::Poe2, cx) }

fn the_old_search_opens_search(game: Game, cx: &mut TestAppContext) {
    let mut o = Open::new(game, cx, |_| ());
    o.act(|d, _, cx| { let t = d.settings.borrow().tabs().into_iter().find(|t| t.kind == OLD_SEARCH).unwrap(); d.toggle(&t, cx) });
    assert_eq!(o.said(), ["search "]);
    // What's new in a tool counts until it was read.
    o.settings.borrow_mut().value["woke"]["setupDone"] = true.into();
    let before = o.act(|d, _, _| d.news_count());
    assert!(before > 0);
    let all: Vec<Entry> = o.settings.borrow().launcher().into_iter().flat_map(|g| g.1).collect();
    for e in &all { o.act(|d, _, cx| { d.point_at(e, cx); assert_eq!(d.lit.as_ref(), Some(e)) }) }
    assert!(o.act(|d, _, _| d.news_count()) < before);
}
#[gpui::test]
fn search_and_news_poe1(cx: &mut TestAppContext) { the_old_search_opens_search(Game::Poe1, cx) }
#[gpui::test]
fn search_and_news_poe2(cx: &mut TestAppContext) { the_old_search_opens_search(Game::Poe2, cx) }

struct Over { play: Entity<crate::play::Play>, zoom: f32 }
impl Render for Over {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement { div().size_full().child(woke_ui::look::window(self.zoom, self.play.clone())) }
}
/// Where the mouse is ours, in the screen's pixels, with an icon and a pin up.
fn areas(game: Game, zoom: f32, cx: &mut TestAppContext) -> HashMap<u32, Bounds<DevicePixels>> {
    use crate::play::{Play, PlayEvent, Spot};
    let settings: Shared = Rc::new(RefCell::new(Settings::new(game, Book::of(game).default.clone())));
    let (over, cx) = cx.add_window_view(|_, cx| Over { play: cx.new(|cx| Play::new(settings, 0., cx)), zoom });
    let play = over.read_with(cx, |o, _| o.play.clone());
    let last = Rc::new(RefCell::new(vec![]));
    let kept = last.clone();
    cx.update(|_, cx| cx.subscribe(&play, move |_, e: &PlayEvent, _| if let PlayEvent::Areas(a) = e { *kept.borrow_mut() = a.clone() }).detach());
    play.update(cx, |p, cx| {
        p.state(true, false, false, cx);
        p.from_page(json!({ "icons": [{ "id": "campaign", "title": "Campaign", "show": true, "pinnable": true, "card": { "w": 200, "h": 100, "parts": [] } }] }), cx);
        p.with(cx, |c| c.pin("campaign", Some(crate::play::pins::Spot { x: 10., y: 10. })));
    });
    for _ in 0..4 { cx.update(|w, _| w.refresh()); cx.run_until_parked() }
    let all: HashMap<_, _> = last.borrow().iter().map(|a| (a.id, a.rect)).collect();
    assert!(all.contains_key(&Spot::Icon("campaign").number()) && all.contains_key(&Spot::Pin("campaign").number()), "{all:?}");
    all
}
/// Panel size and UI size: the icons grow with them and are clicked where they're seen; pins have a size of their own.
fn sizes(game: Game, cx: &mut TestAppContext) {
    use crate::play::Spot;
    let (one, big) = (areas(game, 1., cx), areas(game, 1.5, cx));
    let wide = |m: &HashMap<u32, Bounds<DevicePixels>>, s: Spot| m[&s.number()].size.width.0 as f32;
    let (icon, pin) = (Spot::Icon("campaign"), Spot::Pin("campaign"));
    assert!((wide(&big, icon) / wide(&one, icon) - 1.5).abs() < 0.05, "{one:?} {big:?}");
    assert!((wide(&big, pin) - wide(&one, pin)).abs() <= 2., "{one:?} {big:?}");
    let left = |m: &HashMap<u32, Bounds<DevicePixels>>| m[&pin.number()].origin.x.0;
    assert!((left(&one) - left(&big)).abs() <= 1);
}
#[gpui::test]
fn sizes_poe1(cx: &mut TestAppContext) { sizes(Game::Poe1, cx) }
#[gpui::test]
fn sizes_poe2(cx: &mut TestAppContext) { sizes(Game::Poe2, cx) }

/// Ctrl + V in All tools: an item goes to the price check as the app reads it, other text is searched.
#[gpui::test]
fn an_item_pasted_in_all_tools_is_checked(cx: &mut TestAppContext) {
    cx.update(woke_ui::text_input::bind_keys);
    for game in [Game::Poe1, Game::Poe2] {
        let mut o = Open::new(game, cx, |_| ());
        o.act(|d, _, _| d.reads(Some(Rc::new(|t: &str| t.strip_prefix("item ").map(Into::into)))));
        for (text, said, left) in [("item Kaom's Heart", vec!["paste Kaom's Heart"], None), ("chaos", vec![], Some("chaos"))] {
            o.act(|d, w, cx| d.show(Popup::Launcher, Point::default(), w, cx));
            o.cx.write_to_clipboard(ClipboardItem::new_string(text.into()));
            o.cx.simulate_keystrokes("ctrl-v");
            assert_eq!(o.said(), said, "{game:?}");
            assert_eq!(o.act(|d, _, cx| d.has_popup().then(|| d.find.read(cx).text().to_string())).as_deref(), left, "{game:?}");
        }
    }
}

/// Every tool this game offers, from All tools, the toolbar, its menu and its
/// key: switched off, not placed yet, placed and open. Each ends in a window or
/// a page the app has, never in "isn't in the native app yet".
fn every_tool_opens(game: Game, cx: &mut TestAppContext) {
    use woke_settings::{Action, dock::State, opens::{CAMPAIGN, Opens, opens}};
    let kinds: Vec<String> = Book::of(game).tools.iter().filter(|t| t.offered).map(|t| t.kind.clone()).collect();
    assert!(kinds.len() > 12 && kinds.iter().any(|k| k == CAMPAIGN), "{kinds:?}");
    let mut o = Open::new(game, cx, |_| ());
    let start = o.settings.borrow().value.clone();
    // What the overlay is asked for, and that it can do it.
    let went = |o: &Open, kind: &str, how: &str| {
        let said: Vec<String> = o.said().into_iter().filter(|s| !s.starts_with("peek ")).collect();
        for s in said.iter().filter_map(|s| s.strip_prefix("open ")) { assert_ne!(opens(s), Opens::Unknown, "{kind}, {how}") }
        assert!(said == [format!("open {kind}")] || said == [format!("settings {kind}")] && opens(kind) == Opens::Settings, "{kind}, {how}: {said:?}");
    };
    for kind in &kinds {
        let modules: Vec<String> = Book::of(game).modules.iter().filter(|m| m.widgets.contains(kind)).map(|m| m.id.clone()).collect();
        // Saved before its window ever filled it in, and after: the flag of a tool with no window is the page's to add.
        for (placed, skips, off) in [(false, false, false), (false, false, true), (true, false, false), (true, false, true), (true, true, false), (true, true, true)] {
            if skips && kind != CAMPAIGN { continue }
            let how = format!("placed {placed}, its own flag {skips}, off {off}");
            o.act(|d, _, cx| d.change(cx, |s| {
                s.value = start.clone();
                s.value["widgets"].as_array_mut().unwrap().retain(|w| w["wmType"] != **kind);
                if placed {
                    let id = s.place(kind);
                    if skips { s.widget_by_id(id).unwrap()["wmFlags"] = json!(["invisible-on-blur", "menu::skip"]) }
                }
                for m in &modules { s.set_module(m, !off) }
            }));
            o.said();
            let entry = o.settings.borrow().launcher().into_iter().flat_map(|g| g.1).find(|e| e.kind == *kind).unwrap_or_else(|| panic!("{kind} isn't in All tools, {how}"));
            assert_eq!(entry.state == State::Off, off, "{kind}, {how}");
            o.act(|d, _, cx| d.activate(&entry, cx));
            went(&o, kind, &how);
            // It is on the toolbar now, unless it is an icon over the game.
            let tab = o.settings.borrow().tabs().into_iter().find(|t| t.kind == *kind);
            assert_eq!(tab.is_none(), kind == CAMPAIGN, "{kind}, {how}");
            let Some(tab) = tab else { continue };
            o.act(|d, _, cx| d.toggle(&tab, cx));
            assert_eq!(o.said(), [format!("close {kind}")], "{how}");
            let tab = o.settings.borrow().tabs().into_iter().find(|t| t.kind == *kind).unwrap();
            o.act(|d, _, cx| d.toggle(&tab, cx));
            went(&o, kind, &how);
        }
    }
    // Each key that brings the overlay with it opens a window there is, of tools All tools doesn't list too.
    for t in Book::of(game).tools.iter().filter(|t| !t.keys.is_empty()) {
        o.act(|d, _, cx| d.change(cx, |s| {
            s.value = start.clone();
            for m in &Book::of(game).modules { s.set_module(&m.id, true) }
            let id = s.place(&t.kind);
            for (i, k) in t.keys.iter().enumerate() { s.widget_by_id(id).unwrap()[&k.prop] = format!("Ctrl + Alt + F{}", i + 1).into() }
        }));
        for s in o.settings.borrow().shortcuts() {
            if let Action::TriggerEvent { target, focus_overlay: Some(true) } = &s.action && let Some((of, _)) = woke_settings::keys::window_key(target, true) { assert_ne!(opens(of), Opens::Unknown, "{target}") }
        }
    }
    // A new player's first tools, and what's new in one.
    for kind in o.settings.borrow().menu()["starterPins"].as_array().into_iter().flatten().filter_map(|k| k.as_str()) { assert_ne!(opens(kind), Opens::Unknown, "{kind}") }
    for n in o.dock.read_with(o.cx, |d, _| d.news()) { assert_ne!(opens(&n.wm_type), Opens::Unknown, "what's new: {}", n.wm_type) }
    // A tool today's app doesn't have in this game is nowhere, also when an older settings file holds it.
    let gone = &Book::of(game).removed;
    assert!(gone.iter().any(|k| k == if game == Game::Poe2 { "woke-atlas-strategies" } else { "woke-runeshape-scan" }), "{gone:?}");
    o.act(|d, _, cx| d.change(cx, |s| {
        s.value = start.clone();
        for kind in gone {
            let id = s.place(kind);
            s.set_open(id, true);
            s.toggle_pin(id);
            for k in Book::of(game).tool(kind).map_or(&[][..], |t| &t.keys) { s.widget_by_id(id).unwrap()[&k.prop] = "Ctrl + Alt + F9".into() }
        }
    }));
    let s = o.settings.borrow();
    let (listed, rail) = (s.launcher(), s.rail());
    // Net worth is listed by hand while its reader is off.
    for kind in gone.iter().filter(|k| *k != woke_settings::NET_WORTH) {
        assert!(!listed.iter().any(|g| g.1.iter().any(|e| e.kind == *kind)), "{kind} in All tools");
        assert!(![&rail.fixed, &rail.pins, &rail.open].iter().any(|r| r.iter().any(|t| t.kind == *kind)), "{kind} on the toolbar");
    }
    assert!(!s.shortcuts().iter().any(|k| k.shortcut == "Ctrl + Alt + F9"), "a key of the other game's tool");
    // Only what nobody offers is unknown.
    assert_eq!((opens("woke-map-scan"), opens(""), opens("woke-loot-filter"), opens(CAMPAIGN)), (Opens::Unknown, Opens::Unknown, Opens::Filter, Opens::Settings));
}
#[gpui::test]
fn every_tool_opens_poe1(cx: &mut TestAppContext) { every_tool_opens(Game::Poe1, cx) }
#[gpui::test]
fn every_tool_opens_poe2(cx: &mut TestAppContext) { every_tool_opens(Game::Poe2, cx) }

/// Every name a tool has anywhere in the app finds it, on a new player's list and with all of them placed, and Enter opens
/// it. A tool of the other game stays unknown.
fn every_name_finds_its_tool(game: Game, cx: &mut TestAppContext) {
    let book = woke_settings::Book::of(game);
    let tools: Vec<_> = book.tools.iter().filter(|t| t.offered || ["woke-craft", "woke-stacked-decks"].contains(&t.kind.as_str()) && t.group != "Overlay").collect();
    let mut o = Open::new(game, cx, |s| for t in &tools { let id = s.place(&t.kind); s.set_open(id, false) });
    let mut by_another = 0;
    for t in &tools {
        for name in std::iter::once(&t.name).chain(&t.names).chain(&t.page) {
            o.find(name);
            assert!(o.act(|d, _, cx| d.found(cx).iter().flat_map(|g| &g.1).any(|e| e.kind == t.kind)), "{name}: {}", t.kind);
        }
        for name in t.names.iter().filter(|n| !t.name.contains(*n)) {
            o.find(name);
            o.act(|d, _, cx| d.open_first(cx));
            assert_eq!(o.said(), [format!("open {}", t.kind)], "{name}");
            by_another += 1;
        }
    }
    assert!(by_another >= if game == Game::Poe1 { 5 } else { 1 }, "{by_another}");
    for name in if game == Game::Poe1 { &["expedition solver"][..] } else { &["challenge guide", "lab layouts", "soul cores"] } {
        o.find(name);
        assert!(o.act(|d, _, cx| d.found(cx).iter().all(|g| g.1.is_empty())), "{name}");
    }
}
#[gpui::test]
fn every_name_poe1(cx: &mut TestAppContext) { every_name_finds_its_tool(Game::Poe1, cx) }
#[gpui::test]
fn every_name_poe2(cx: &mut TestAppContext) { every_name_finds_its_tool(Game::Poe2, cx) }
/// The Windows test opens a tool by its name in All tools: `name` of EVERY in its script. Each finds its own tool
/// first, with the titles the page gives them (testing/e2e/native-tool-names.spec.ts keeps those) and prices there.
fn the_windows_test_finds_its_tools(game: Game, cx: &mut TestAppContext) {
    let own = if game == Game::Poe2 { "2" } else { "1" };
    let titles: Value = serde_json::from_str(include_str!("../../../tools/test/titles.json")).unwrap();
    let titles = titles[format!("poe{own}")].as_object().unwrap();
    let script = include_str!("../../../tools/test/parts/tool-windows.mjs");
    let tools: Vec<(&'static str, &'static str)> = script.lines().filter_map(|l| {
        let (kind, rest) = l.strip_prefix("  ['woke-").and(l.strip_prefix("  ['"))?.split_once("', ")?;
        let quote = rest.chars().next().filter(|q| "'\"".contains(*q))?;
        let name = rest[1..].split_once(quote)?.0;
        let only = rest.trim_end_matches(',').strip_suffix(']')?.rsplit_once(", ").map_or("", |r| r.1);
        (!["1", "2"].contains(&only) || only == own).then_some((kind, name))
    }).collect();
    assert_eq!(tools.len(), titles.len(), "{tools:?}");
    let mut o = Open::new(game, cx, |s| for (kind, title) in titles {
        let id = s.widget(kind)["wmId"].as_i64().unwrap_or_else(|| s.place(kind));
        s.widget_by_id(id).unwrap()["wmTitle"] = title.clone();
        s.set_open(id, false);
    });
    priced(&mut o);
    for (kind, name) in tools {
        o.find(name);
        o.act(|d, _, cx| d.open_first(cx));
        assert_eq!(o.said(), [format!("open {kind}")], "{name}");
    }
    // Its two others: Campaign is found and opens its page of Settings; Settings has a button of its own and isn't.
    o.find("campaign");
    o.act(|d, _, cx| d.open_first(cx));
    assert_eq!(o.said(), ["open woke-campaign"]);
    assert_eq!(woke_settings::opens::opens("woke-campaign"), woke_settings::opens::Opens::Settings);
    o.find("settings");
    o.act(|d, _, cx| d.open_first(cx));
    assert_eq!(o.said(), [""; 0]);
}
#[gpui::test]
fn the_windows_test_poe1(cx: &mut TestAppContext) { the_windows_test_finds_its_tools(Game::Poe1, cx) }
#[gpui::test]
fn the_windows_test_poe2(cx: &mut TestAppContext) { the_windows_test_finds_its_tools(Game::Poe2, cx) }
