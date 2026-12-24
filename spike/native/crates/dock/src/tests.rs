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
            DockEvent::Changed => return,
            DockEvent::Open { kind, .. } => format!("open {kind}"),
            DockEvent::Close { kind, .. } => format!("close {kind}"),
            DockEvent::Paste(item) => format!("paste {item}"),
            DockEvent::Settings(kind) => format!("settings {kind}"),
            DockEvent::Search(text) => format!("search {text}"),
            DockEvent::Peek { kind, .. } => format!("peek {kind}"),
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

fn looks_go_to_the_page(game: Game, cx: &mut TestAppContext) {
    let mut o = Open::new(game, cx, |_| ());
    o.act(|d, _, cx| d.page_looks(&json!({ "art": "poe1", "size": 155 }), cx));
    let now = Looks { poe2: false, size: 155 };
    o.act(|d, _, cx| d.set_looks(Looks { size: 160, ..now }, cx));
    o.act(|d, _, cx| d.set_looks(Looks { poe2: true, size: 160 }, cx));
    assert_eq!(o.said(), ["ui-size 160", "art poe2"]);
}
fn a_look_the_page_never_said(game: Game, cx: &mut TestAppContext) {
    let mut o = Open::new(game, cx, |_| ());
    // A theme picked before the page is up must not put its size back to 100.
    let poe2 = game == Game::Poe1;
    o.act(|d, _, cx| d.set_looks(Looks { poe2, size: 100 }, cx));
    assert_eq!(o.said(), [if poe2 { "art poe2" } else { "art poe1" }]);
}
#[gpui::test]
fn unsaid_poe1(cx: &mut TestAppContext) { a_look_the_page_never_said(Game::Poe1, cx) }
#[gpui::test]
fn unsaid_poe2(cx: &mut TestAppContext) { a_look_the_page_never_said(Game::Poe2, cx) }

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
