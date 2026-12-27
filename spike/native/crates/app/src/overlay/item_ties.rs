//! What an item's right-click menu and its tooltip by name reach in the app:
//! the stash's own search, Ctrl + Space, Market's watchlist, and the prices.
use super::Shown;
use woke_item_info::feature::{Do, ItemInfo, Place};
use woke_item_info::links::{Named, Site};
use woke_item_info::press::{self, Press};
use super::Overlay;
use crate::platform;
use gpui::{App, Context, Pixels, Point, WeakEntity};
use serde_json::{Value, json};
use std::rc::Rc;
use std::sync::Arc;
use std::time::Instant;
use std::cell::Cell;
use woke_panel::ties::{MenuTies, Stash, Ties, Undo};
use woke_panel::Names;
use woke_net::prices::units::PriceUnit;
use woke_ui::parts::item::Items;
use woke_ui::parts::price;
use woke_dock::Shared;
use woke_boss_runs::prefs::Prefs as BossRuns;
use woke_settings::Settings;

const MARKET: &str = "woke-market-tracker";
const SEARCH: &str = "woke-search";
const BOSS_RUNS: &str = "woke-boss-runs";

/// This game's watchlist: PoE 1's is the window's own, PoE 2 has one beside it.
fn watchlist(s: &Settings, poe2: bool) -> &Value { let w = s.widget(MARKET); if poe2 { &w["poe2"]["watchlist"] } else { &w["watchlist"] } }
fn set_watchlist(s: &mut Settings, poe2: bool, to: Value) {
    let Some(w) = s.widget_mut(MARKET) else { return };
    if !poe2 { w["watchlist"] = to } else if w["poe2"].is_object() { w["poe2"]["watchlist"] = to } else { w["poe2"] = json!({ "watchlist": to, "minChaos": 5, "typeFilter": "" }) }
}
fn same(w: &Value, kind: &str, name: &str, variant: &str) -> bool { w["type"] == kind && w["name"] == name && w["variant"].as_str().unwrap_or("") == variant }

const MENU_HINT: &str = "item-right-click";
fn hint_known(woke: &Value) -> bool { woke["hints"]["done"].as_array().is_some_and(|d| d.iter().any(|d| d == MENU_HINT)) }
thread_local! { /** This opening of the overlay counted already. */ static COUNTED: Cell<bool> = const { Cell::new(false) } }
pub(super) fn opened(on: bool) { if on { COUNTED.set(false) } }

/// "Prices in", on a right-clicked price of a tool's window.
struct Units { settings: Shared, overlay: WeakEntity<Overlay>, poe2: bool }
impl price::Units for Units {
    fn now(&self) -> &'static str { woke_choices::unit(&self.settings.borrow().value, self.poe2).coin(self.poe2) }
    fn poe2(&self) -> bool { self.poe2 }
    fn pick(&self, unit: &'static str, cx: &mut App) {
        let it = self.overlay.clone();
        cx.defer(move |cx| { let _ = it.update(cx, |o, cx| o.show_in(PriceUnit::of_coin(unit), cx)); });
    }
}
struct Menu { settings: Shared, overlay: WeakEntity<Overlay>, poe2: bool }
impl Menu {
    /// The window asking is in use until this is done.
    fn later(&self, cx: &mut App, f: impl FnOnce(&mut Overlay, &mut Context<Overlay>) + 'static) {
        let it = self.overlay.clone();
        cx.defer(move |cx| { let _ = it.update(cx, f); });
    }
}
impl MenuTies for Menu {
    fn stash(&self, name: &str) { platform::search_stash(&Value::from(name).to_string()) }
    fn search_keys(&self) -> Option<String> {
        let s = self.settings.borrow();
        let w = s.widget(SEARCH);
        (s.widget_on(SEARCH) && w.is_object()).then(|| w["hotkey"].as_str().unwrap_or("").into())
    }
    fn search(&self, name: &str, cx: &mut App) {
        let name = name.to_owned();
        self.later(cx, move |o, cx| { platform::open_overlay_now(); o.search_for(&name, cx) });
    }
    fn check(&self, item: woke_core::ParsedItem, listing: Option<String>, at: Point<Pixels>, cx: &mut App) {
        let it = self.overlay.clone();
        // Once the window asking is done: the check opens in it.
        cx.defer(move |cx| {
            let Some(win) = it.read_with(cx, |o, _| o.win).ok().flatten() else { return };
            let _ = win.update(cx, |_, w, cx| it.update(cx, |o, cx| {
                let at = (o.rect.x + (f32::from(at.x) * o.scale) as i32, o.rect.y + (f32::from(at.y) * o.scale) as i32);
                o.reprice = listing.map(|id| (id, Instant::now()));
                o.check_made(None, at, move |books, league| books.check_item(item, league), w, cx);
            }));
        });
    }
    fn trade(&self, url: &str, cx: &mut App) {
        let url = url.to_owned();
        self.later(cx, move |o, cx| o.open_link(&url, cx));
    }
    fn wiki(&self, plate: &str, cx: &mut App) {
        let plate = plate.to_owned();
        self.later(cx, move |o, cx| o.open_wiki(&plate, cx));
    }
    fn lookup(&self, site: &'static str, plate: &str, cx: &mut App) {
        let plate = plate.to_owned();
        self.later(cx, move |o, cx| o.look_up(site, &plate, cx));
    }
    fn watched(&self, kind: &str, name: &str, variant: &str) -> Option<bool> {
        let s = self.settings.borrow();
        if !s.widget_on(MARKET) || !s.widget(MARKET).is_object() { return None }
        Some(watchlist(&s, self.poe2).as_array().is_some_and(|l| l.iter().any(|w| same(w, kind, name, variant))))
    }
    /// Until it was used, and in twenty openings of the overlay at most (hints.ts).
    fn menu_hint(&self) -> bool {
        let mut s = self.settings.borrow_mut();
        let woke = &mut s.value["woke"];
        let hints = &woke["hints"];
        let shown = hints["shows"][MENU_HINT].as_i64().unwrap_or(0);
        let counted = COUNTED.get();
        if hints["off"] == true || hint_known(woke) || shown >= 20 && !counted { return false }
        if !counted && woke.is_object() {
            COUNTED.set(true);
            if !woke["hints"].is_object() { woke["hints"] = json!({}) }
            if !woke["hints"]["shows"].is_object() { woke["hints"]["shows"] = json!({}) }
            woke["hints"]["shows"][MENU_HINT] = (shown + 1).into();
        }
        true
    }
    fn menu_known(&self, cx: &mut App) {
        let mut s = self.settings.borrow_mut();
        let woke = &mut s.value["woke"];
        if hint_known(woke) || !woke.is_object() { return }
        if !woke["hints"].is_object() { woke["hints"] = json!({}) }
        match woke["hints"]["done"].as_array_mut() { Some(d) => d.push(MENU_HINT.into()), None => woke["hints"]["done"] = json!([MENU_HINT]) }
        drop(s);
        self.later(cx, |o, _| o.save_settings());
    }
    fn watch(&self, kind: &str, name: &str, variant: &str, on: bool, cx: &mut App) -> Undo {
        let (was, now) = {
            let s = self.settings.borrow();
            let was = watchlist(&s, self.poe2).clone();
            let mut now = was.as_array().cloned().unwrap_or_default();
            now.retain(|w| !same(w, kind, name, variant));
            if on { now.push(json!({ "type": kind, "name": name, "variant": variant })) }
            (if was.is_array() { was } else { json!([]) }, Value::from(now))
        };
        set_watchlist(&mut self.settings.borrow_mut(), self.poe2, now);
        self.later(cx, |o, cx| o.settings_changed_here(cx));
        let (settings, overlay, poe2) = (self.settings.clone(), self.overlay.clone(), self.poe2);
        // Its price alerts come back with it.
        Rc::new(move |cx| {
            set_watchlist(&mut settings.borrow_mut(), poe2, was.clone());
            let it = overlay.clone();
            cx.defer(move |cx| { let _ = it.update(cx, |o, cx| o.settings_changed_here(cx)); });
        })
    }
}

impl Overlay {
    /// As Item info's own wiki key opens it, on the side of the open check.
    fn open_wiki(&mut self, plate: &str, cx: &mut Context<Self>) {
        let at = match self.open.as_ref().map(|o| &o.shown) { Some(Shown::Window(c)) => c.at, Some(Shown::Card { mouse, .. }) => *mouse, _ => platform::mouse_now() };
        // Those are of the screen.
        let at = (at.0 - self.rect.x, at.1 - self.rect.y);
        if !self.item_info("open-wiki", plate, at, cx) { return }
        if self.open.is_some() && !self.pinned { self.close(cx) }
        self.shut_search(cx);
        platform::open_overlay_now();
    }
    /// A page of an item by its name, with the check in the way closed.
    fn look_up(&mut self, site: &str, plate: &str, cx: &mut Context<Self>) {
        let Some(site) = Site::of_name(site) else { return };
        let press = press::of(site.target(), plate, self.books.as_ref().map(|b| &*b.kit.data), self.game == woke_core::Game::Poe2, false);
        if let Press::No(why) = press { return self.note(why, cx) }
        self.press_info(press, None);
        self.shut_search(cx);
        if self.open.is_some() && !self.pinned { self.close(cx) }
        platform::open_overlay_now();
    }
    /// One of Item info's keys, with what it copied. `at`: the mouse, from the corner of the game. False: nothing opens.
    pub(super) fn item_info(&mut self, target: &str, text: &str, at: (i32, i32), cx: &mut Context<Self>) -> bool {
        let press = press::of(target, text, self.books.as_ref().map(|b| &*b.kit.data), self.game == woke_core::Game::Poe2, self.settings.borrow().module_on("map-mods"));
        match press {
            Press::No(why) => { self.say(format!("no page for the item of {target}")); self.say_note(why); self.note(why, cx); false }
            // As the map check's own key does it.
            Press::Map => { self.item_copied(woke_map_mods::feature::KIND, text, at); true }
            press => self.press_info(press, Some(f64::from(at.0) > f64::from(self.rect.w) / 2.)),
        }
    }
    /// The bookmarks key: no item, and the side it was on last.
    pub(super) fn saved_pages(&mut self, cx: &mut Context<Self>) {
        self.press_info(Press::Bookmarks, None);
        if !self.pinned { self.close(cx) }
    }
    /// A page of an item that one of today's tools asks for.
    pub(super) fn page_of(&mut self, site: &str, item: &serde_json::Value, right: Option<bool>, cx: &mut Context<Self>) {
        let Some(site) = Site::of_name(site) else { return };
        let text = |k: &str| item[k].as_str().unwrap_or_default().to_string();
        self.press_info(Press::Page(Named { name: text("name"), ref_name: text("refName"), text: text("text"), can_craft: item["craft"] == true }, site), right);
        if !self.pinned { self.close(cx) }
    }
    fn press_info(&self, press: Press, right: Option<bool>) -> bool {
        let Some(h) = self.host.features.get::<ItemInfo>() else { return false };
        h.act(Do::Press(press, right.map(|right| Place { right, screen: (f64::from(self.rect.w), f64::from(self.rect.h)) })));
        true
    }
    /// Items by name in the tools' windows: this game's, in the league played.
    /// None while the data of the game just started is being read.
    pub(super) fn know_items(&self) {
        woke_ui::parts::passive::set(woke_panel::item_tip::passive_tip);
        woke_ui::parts::item::set(self.books.as_ref().map(|b| Rc::new(Names { data: b.kit.data.clone(), league: self.played.league.to_string() }) as Rc<dyn Items>));
    }
    pub(super) fn lend(&self, cx: &mut Context<Self>) {
        self.know_items();
        price::set_units(Some(Rc::new(Units { settings: self.settings.clone(), overlay: cx.weak_entity(), poe2: self.game == woke_core::Game::Poe2 })));
        let menu = Menu { settings: self.settings.clone(), overlay: cx.weak_entity(), poe2: self.game == woke_core::Game::Poe2 };
        let (market, sources) = self.market.clone().unzip();
        // PoE 2: what stash sync read of the public tabs. Both are the saved copy, no call to the game's site.
        let files = self.host.clone();
        let bosses = BossRuns::read(self.settings.borrow().widget(BOSS_RUNS), false);
        let (host, op) = (self.host.clone(), if self.game == woke_core::Game::Poe2 { "poe2-stash" } else { "stash-cache" });
        let stash = Stash::new(move |league| super::checks::ask(&host, op, &json!({ "league": league })).filter(|v| op != "poe2-stash" || v["league"] == league));
        cx.set_global(Ties { market, sources, kit: self.books.as_ref().map(|b| b.kit.clone()), menu: Some(Rc::new(menu)), stash: Some(Arc::new(stash)), files: Some(Arc::new(move |op, args| super::checks::ask(&files, op, args))), bosses: Arc::new(bosses) });
    }
    /// The gear of the build in use, for what "Add a mod" offers.
    pub(super) fn offer_build(&mut self) {
        let poe2 = self.game == woke_core::Game::Poe2;
        let build = self.build_in_use().map(|b| Arc::new(move || woke_filter_ui::my_build::worn(&b, poe2)) as woke_panel::BuildGear);
        if let Some(b) = &self.books { b.kit.set_build(build) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn each_game_watches_its_own() {
        let mut s = Settings::new(woke_settings::Game::Poe1, json!({ "widgets": [{ "wmType": MARKET, "watchlist": [{ "type": "Beast", "name": "A" }] }] }));
        assert!(same(&watchlist(&s, false)[0], "Beast", "A", ""));
        assert!(watchlist(&s, true).is_null());
        set_watchlist(&mut s, true, json!([1]));
        assert_eq!((watchlist(&s, true), watchlist(&s, false)[0]["name"].as_str()), (&json!([1]), Some("A")));
        assert_eq!(s.widget(MARKET)["poe2"]["minChaos"], 5);
    }
}
