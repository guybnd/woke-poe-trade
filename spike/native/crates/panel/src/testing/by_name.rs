//! Items by name in the tools' own windows (`woke_ui::parts::item`).
use super::*;
use crate::item_menu::Names;
use crate::ties::{MenuTies, Ties, Undo};
use gpui::{App, IntoElement, Pixels, Point, Render, Window, div, point, px};
use gpui::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;
use woke_ui::parts::on;
use woke_ui::parts::item::{Items, Named};
use woke_ui::parts::popup::{Did, Entry, Popups, item as line};

type Log = Rc<RefCell<Vec<String>>>;
struct Menu(Log);
impl Menu { fn say(&self, t: String) { self.0.borrow_mut().push(t) } }

impl MenuTies for Menu {
    fn stash(&self, name: &str) { self.say(format!("stash {name}")) }
    fn search_keys(&self) -> Option<String> { None }
    fn search(&self, _: &str, _: &mut App) {}
    fn check(&self, i: woke_core::ParsedItem, listing: Option<String>, _: Point<Pixels>, _: &mut App) { self.say(format!("check {}{}", i.info.ref_name, listing.map_or(String::new(), |l| format!(" of {l}")))) }
    fn trade(&self, url: &str, _: &mut App) { self.say(format!("trade {url}")) }
    fn wiki(&self, _: &str, _: &mut App) {}
    fn lookup(&self, _: &'static str, _: &str, _: &mut App) {}
    fn watched(&self, _: &str, _: &str, _: &str) -> Option<bool> { Some(false) }
    fn menu_hint(&self) -> bool { false }
    fn menu_known(&self, _: &mut App) {}
    fn watch(&self, kind: &str, name: &str, variant: &str, on: bool, _: &mut App) -> Undo {
        self.say(format!("watch {kind}/{name}/{variant} {on}"));
        let log = self.0.clone();
        Rc::new(move |_| log.borrow_mut().push("undone".into()))
    }
}

struct Host(Entity<Popups>);
impl Render for Host { fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement { div().size_full().child(self.0.clone()) } }

/// Its market and data are lent as the app does.
fn lent(game: Game, cx: &mut TestAppContext) -> (Rc<Names>, Log) {
    let o = open(game, &item(game, if game == Game::Poe2 { "RareItem" } else { "rare-ring" }), empty(), |p, _| p, cx);
    let (kit, market) = o.panel.read_with(o.cx, |p, _| (p.kit.clone(), p.market.clone()));
    let log = Log::default();
    let menu = Rc::new(Menu(log.clone()));
    let data = kit.data.clone();
    o.cx.update(|_, cx| cx.set_global(Ties { market, sources: None, kit: Some(kit), menu: Some(menu), stash: None, files: None, bosses: Default::default() }));
    (Rc::new(Names { data, league: "Standard".into() }), log)
}

fn the_menu_works(game: Game, name: &'static str, kind: &'static str, cx: &mut TestAppContext) {
    let (names, log) = lent(game, cx);
    woke_ui::places::on();
    let (host, cx) = cx.add_window_view(|_, cx| Host(cx.new(|_| Popups::alone())));
    let popups = host.read_with(cx, |h, _| h.0.clone());
    let notes: Rc<RefCell<Vec<(String, Option<on_undo::Undo>)>>> = Rc::default();
    let heard = notes.clone();
    let _sub = cx.update(|_, cx| cx.subscribe(&popups, move |_, d: &Did, _| heard.borrow_mut().push((d.0.to_string(), d.1.clone()))));
    let (l, p) = (log.clone(), popups.clone());
    let of = Named::new(name).kind(Some(kind));
    let press = |cx: &mut VisualTestContext, button: &'static str| {
        let (l, of) = (l.clone(), of.clone());
        cx.update(|w, cx| names.menu(&of, vec![Entry::from(line("Hide it", on(move |(), _, _| l.borrow_mut().push("hidden".into()))))], point(px(40.), px(40.)), &p, w, cx));
        cx.run_until_parked();
        let (all, scale) = (woke_ui::places::taken()[0].clone(), cx.update(|w, _| w.scale_factor()));
        let [x, y, w, h] = all.iter().rev().find(|a| a.0 == button).unwrap_or_else(|| panic!("no {button}: {all:?}")).1;
        cx.simulate_click(point(px((x + w / 2) as f32 / scale), px((y + h / 2) as f32 / scale)), Default::default());
        assert!(!p.read_with(cx, |p, _| p.any()), "{button} closes it");
    };
    press(cx, "Price");
    press(cx, "Trade");
    press(cx, "Stash");
    press(cx, "Watch");
    let said = notes.borrow().last().cloned().unwrap();
    assert_eq!(said.0, format!("Watching {name} in Market"));
    cx.update(|w, cx| said.1.unwrap()((), w, cx));
    press(cx, "Copy");
    assert_eq!(cx.read_from_clipboard().and_then(|c| c.text()).as_deref(), Some(name));
    let got = log.borrow().clone();
    assert_eq!((got[0].as_str(), got[2].as_str(), got[3].as_str(), got[4].as_str()), (format!("check {name}").as_str(), format!("stash {name}").as_str(), format!("watch {kind}/{name}/ true").as_str(), "undone"));
    assert!(got[1].starts_with(if game == Game::Poe2 { "trade https://www.pathofexile.com/trade2/search/poe2/Standard" } else { "trade https://www.pathofexile.com/trade/search/Standard" }), "{}", got[1]);
    // Its tooltip draws.
    cx.update(|w, cx| { names.tip(&Named::new(name).kind(Some(kind)), w, cx); });
}

mod on_undo { pub type Undo = woke_ui::parts::On<()>; }

#[gpui::test]
fn the_menu_works_poe1(cx: &mut TestAppContext) { the_menu_works(Game::Poe1, "Windscream", "UniqueArmour", cx) }
