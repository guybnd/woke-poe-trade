//! The window over the game, and what a hotkey press does.
use crate::paths;
use crate::platform::{self, Action, Cmd, Event, Hold, Hotkey, Rect};
use futures::StreamExt;
use futures::channel::mpsc;
use gpui::{prelude::FluentBuilder as _, *};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::sync::Arc;
use std::time::{Duration, Instant};
use woke_core::parser::item::ItemRarity;
use woke_core::{BaseType, Game, GameData, Namespace, ParsedItem};
use woke_net::art::Pictures;
use woke_net::http::{Transport, WinHttp};
use woke_net::prices::store::Prices;
use woke_net::{Client, ClientOptions};
use woke_net::prices::history::History;
use woke_net::prices::lookup::is_unid_variable_unique;
use woke_net::prices::trust::CardChances;
use woke_net::prices::unid::UnidPrices;
use woke_panel::bulk_table::BulkTable;
use woke_panel::ninja::{About, InstantCard, NinjaEvent, Span, instant_area, instant_place};
use woke_panel::related::{CARD_GAP, Folds, SIDE_COLUMN, SIDE_WIDTH, Side, SideEvent};
use woke_panel::{Escape, Kit, Market, Panel, PanelEvent, Sources, is_retired};
use std::cell::Cell;
use std::rc::Rc;
use woke_price::actions::Tiers;
use woke_price::filters::{Check, Options, create_presets};
use woke_price::tables::Tables;

const CHECK: &str = "price-check";
/// The fade ends this long after the key press, unless drawing took too long.
const DUE: Duration = Duration::from_millis(115);
const FADE: (Duration, Duration) = (Duration::from_millis(50), Duration::from_millis(120));
/// How long the key again on the card's item means "live offers".
const AGAIN: Duration = Duration::from_secs(15);
/// The game's side panel is 986 wide at 1600 high.
const SIDE_PANEL: f32 = 986. / 1600.;
/// The circle on the checked item.
const CIRCLE: f32 = 80.;


/// One game's items and mods, read once.
pub struct Books { pub kit: Arc<Kit> }
impl Books {
    pub fn read(game: Game) -> Result<Books, String> {
        let data = GameData::load(&paths::data(), game).map_err(|e| format!("{e:?}"))?;
        let tables = Tables::load(&paths::data().join("data"), game).map_err(|e| format!("{e:?}"))?;
        Ok(Books { kit: Arc::new(Kit::new(Arc::new(data), tables, &paths::data().join("data"), &paths::kept().join(if game == Game::Poe2 { "poe2" } else { "poe1" }))) })
    }
    /// The mod tiers, for the menu and the wheel. Half the reading time, so not before "ready".
    pub fn read_tiers(&self) -> Result<(), String> {
        let game = if self.kit.data.is_poe2() { Game::Poe2 } else { Game::Poe1 };
        let tiers = Tiers::load(&paths::data().join("data"), game).map_err(|e| format!("{e:?}"))?;
        let _ = self.kit.tiers.set(tiers);
        Ok(())
    }
    /// The item text as an open check.
    pub fn check(&self, text: &str, league: &str) -> Result<Check, String> {
        self.check_item(woke_core::parse(&self.kit.data, text).map_err(|e| e.as_str().to_string())?, league)
    }
    /// A check of an item known by name only: a unique as it drops, anything else as a stack of one.
    /// Today's also lists a unique's mods from its tooltip data.
    fn check_named(&self, info: &Arc<BaseType>, league: &str) -> Result<Check, String> {
        if info.namespace != Namespace::Unique {
            let (rarity, class) = if info.namespace == Namespace::DivinationCard { ("Divination Card", "Divination Cards") } else { ("Currency", "Stackable Currency") };
            return self.check(&format!("Item Class: {class}\nRarity: {rarity}\n{}\n--------\nStack Size: 1/1\n", info.ref_name), league);
        }
        let base = info.unique.as_ref().and_then(|u| self.kit.data.items_by_ref(Namespace::Item, &u.base)?.first().cloned());
        let mut item = ParsedItem { rarity: Some(ItemRarity::Unique), category: base.as_ref().and_then(|b| Some(b.craftable.as_ref()?.category.clone())), unique_base: base, is_unidentified: true, ..ParsedItem::from_info(info.clone()) };
        item.is_unidentified = is_unid_variable_unique(&item, self.kit.data.is_poe2());
        self.check_item(item, league)
    }
    /// The same for an item made from its name.
    pub fn check_item(&self, item: ParsedItem, league: &str) -> Result<Check, String> {
        let mut presets = create_presets(&self.kit.data, &self.kit.tables, &item, &Options::new(league)).map_err(|e| e.to_string())?;
        for p in presets.presets.iter_mut().filter(|p| p.id != "filters.preset_bulk") { self.kit.choices.apply(&mut p.stats) }
        Ok(Check { item: Arc::new(item), presets })
    }
}

/// The trade client and price book of one game.
pub fn market(poe2: bool, changed: impl Fn() + Send + Sync + 'static) -> Result<Market, String> {
    let client = Client::new(ClientOptions { poe2, ..Default::default() })?;
    let prices = Prices::new(&client, paths::kept(), paths::data().join("data"), changed);
    Ok(Market { client, prices: Arc::new(prices) })
}

/// The window and the list beside it.
#[derive(Clone)]
struct Checked {
    panel: Entity<Panel>,
    side: Option<Entity<Side>>,
    /// On that side of the screen; the list stands towards the middle.
    right: bool,
    /// Where the item was checked.
    at: (i32, i32),
}

/// What stands on screen for a check.
enum Shown {
    Window(Checked),
    /// poe.ninja's price beside the mouse, for what it prices exactly.
    Card { card: Entity<InstantCard>, mouse: (i32, i32), size: Rc<Cell<Size<Pixels>>>, side: Entity<Side>, side_size: Rc<Cell<Size<Pixels>>>, tracked: Option<Rect>, text: String, focus: bool, since: Instant },
}
/// `fade` is none for the unseen check that readies fonts and pictures.
struct Open { shown: Shown, fade: Option<Duration>, _events: Vec<Subscription> }

pub struct Overlay {
    books: Option<Arc<Books>>,
    market: Option<(Market, Sources)>,
    league: String,
    /// The instant card's range, as last left.
    span: Span,
    /// Where the last whisper came from, to say so if it never went out.
    whisper: Option<WeakEntity<BulkTable>>,
    keys: FocusHandle,
    /// The window stays open while you play, see-through with the mouse off it.
    pinned: bool,
    /// The mouse is on the pinned window; the overlay has the keyboard.
    hovered: bool,
    active: bool,
    /// The last check in the window, for the key with nothing under the mouse.
    last: Option<Checked>,
    /// The side list's groups the player keeps open or folded.
    folds: Arc<Folds>,
    rect: Rect,
    scale: f32,
    /// The player clicked into the overlay, so the game taking focus back closes it.
    used: bool,
    open: Option<Open>,
    count: usize,
    log: bool,
    /// Never calls the trade site or poe.ninja, for tests.
    offline: bool,
}

impl Overlay {
    fn heard(&mut self, e: Event, window: &mut Window, cx: &mut Context<Self>) {
        match e {
            Event::GameFound { title } => {
                self.say(format!("game: {title}"));
                self.load(if title.contains('2') { Game::Poe2 } else { Game::Poe1 }, window, cx);
            }
            Event::GameRect { rect, scale } => { self.rect = rect; self.scale = scale; cx.notify() }
            Event::GameGone => { self.close(cx); self.last = None; self.books = None; self.market = None }
            Event::Focus { game, overlay } => {
                self.active = overlay;
                if overlay { self.used = true } else if game && std::mem::take(&mut self.used) && !self.pinned { self.close(cx) }
                cx.notify();
            }
            Event::ItemText { target: CHECK, focus_overlay, text, at, pressed } => self.check(&text, at, focus_overlay, pressed, window, cx),
            Event::HideExclusive => if !self.pinned { self.close(cx) },
            Event::InZone(on) => self.hover(on, cx),
            Event::ItemFailed { target: CHECK, .. } => self.reopen(window, cx),
            Event::ChatFailed => if let Some(t) = self.whisper.take() { let _ = t.update(cx, |t, cx| t.not_sent(cx)); },
            Event::Log(line) => self.say(line),
            Event::HotkeysFailed(keys) => self.say(format!("hotkeys taken: {}", keys.join(", "))),
            _ => {}
        }
    }
    fn say(&self, line: String) {
        if self.log { println!("{line}") }
    }

    fn load(&mut self, game: Game, window: &mut Window, cx: &mut Context<Self>) {
        let window = Window::window_handle(window);
        self.connect(game == Game::Poe2, cx);
        let books = cx.background_spawn(async move { Books::read(game).map(Arc::new) });
        cx.spawn(async move |this, cx| {
            let books = books.await;
            let warm = this.update(cx, |this, cx| match books {
                Ok(b) => { this.books = Some(b); this.warm(game, cx) }
                Err(e) => { this.say(format!("data: {e}")); false }
            });
            if !warm.unwrap_or(false) { return }
            let _ = window.update(cx, |_, w, cx| w.draw(cx).clear(cx));
            let _ = this.update(cx, |this, cx| {
                // A real check may have come first.
                if this.open.as_ref().is_some_and(|o| o.fade.is_none()) { this.open = None }
                this.say("ready".into());
                cx.notify();
                if let Some(b) = this.books.clone() {
                    let tiers = cx.background_spawn(async move { b.read_tiers() });
                    cx.spawn(async move |this, cx| if let Err(e) = tiers.await { let _ = this.update(cx, |this, _| this.say(format!("tiers: {e}"))); }).detach();
                }
            });
        }).detach();
    }

    /// The league list, then prices in the league a new player starts in.
    fn connect(&mut self, poe2: bool, cx: &mut Context<Self>) {
        self.market = None;
        if self.offline { return }
        let (tell, mut heard) = mpsc::unbounded();
        let told = tell.clone();
        let market = match market(poe2, move || { let _ = tell.unbounded_send(()); }) { Ok(m) => m, Err(e) => return self.say(format!("trade: {e}")) };
        let sources = sources(&market, move || { let _ = told.unbounded_send(()); });
        self.market = Some((market.clone(), sources));
        cx.spawn(async move |this, cx| while heard.next().await.is_some() {
            while heard.try_recv().is_ok() {}
            let told = this.update(cx, |this: &mut Overlay, cx| {
                match this.open.as_ref().map(|o| &o.shown) {
                    Some(Shown::Window(Checked { panel, side, .. })) => {
                        let side = side.clone();
                        panel.clone().update(cx, |p, cx| p.prices_changed(cx));
                        if let Some(s) = side { s.update(cx, |s, cx| s.refresh(cx)) }
                    }
                    Some(Shown::Card { card, side, .. }) => {
                        let side = side.clone();
                        card.clone().update(cx, |c, cx| c.prices_changed(cx));
                        side.update(cx, |s, cx| s.refresh(cx));
                    }
                    None => {}
                }
            });
            if told.is_err() { break }
        }).detach();
        let client = market.client.clone();
        let list = cx.background_spawn(async move { client.leagues().wait() });
        cx.spawn(async move |this, cx| {
            let list = list.await;
            let _ = this.update(cx, |this, _| match list {
                Ok(l) => {
                    let ids: Vec<String> = l.iter().map(|l| l.id.clone()).collect();
                    let Some(league) = woke_net::trade::leagues::fallback(&ids, None) else { return };
                    market.prices.set_league(Some(&league), poe2);
                    market.prices.want();
                    this.say(format!("league: {league}"));
                    if let Some((_, s)) = &mut this.market { s.leagues = ids.into(); s.league_start = l.iter().find(|l| l.id == league).and_then(|l| l.start_at) }
                    this.league = league;
                }
                Err(e) => this.say(format!("leagues: {e}")),
            });
        }).detach();
    }

    /// Draws a sample item unseen, so the first real check is as quick as the next.
    fn warm(&mut self, game: Game, cx: &mut Context<Self>) -> bool {
        let Some(books) = self.books.clone().filter(|_| self.open.is_none()) else { return false };
        let text = if game == Game::Poe2 { include_str!("warm-poe2.txt") } else { include_str!("warm-poe1.txt") }.replace('\r', "");
        let Ok(check) = books.check(&text, &self.league) else { return false };
        let panel = cx.new(|cx| Panel::new(books.kit.clone(), check, self.league.clone(), cx));
        let events = cx.subscribe(&panel, |_, _, _, _| ());
        self.open = Some(Open { shown: Shown::Window(Checked { panel, side: None, right: false, at: (0, 0) }), fade: None, _events: vec![events] });
        cx.notify();
        true
    }

    fn check(&mut self, text: &str, at: (i32, i32), focus: bool, pressed: Instant, window: &mut Window, cx: &mut Context<Self>) {
        let copied = pressed.elapsed();
        let Some(books) = self.books.clone() else { return };
        // The key again on the card's own item asks for live offers.
        let again = matches!(&self.open, Some(Open { shown: Shown::Card { text: t, since, .. }, .. }) if t == text && since.elapsed() < AGAIN);
        let check = match books.check(text, &self.league) {
            Ok(c) => c,
            Err(e) => return self.say(format!("not priced: {e}")),
        };
        window.focus(&self.keys, cx);
        if !again && !self.pinned && let Some(about) = self.instant(&books, &check) {
            return self.open_card(about, text, at, focus, pressed, copied, window, cx);
        }
        self.open_window(check, at, focus, again, pressed, copied, window, cx);
    }

    fn about(&self, books: &Books, item: &Arc<ParsedItem>) -> Option<About> {
        let (market, sources) = self.market.clone()?;
        Some(About {
            item: item.clone(), data: books.kit.data.clone(), market, league: self.league.clone(), unit: books.kit.unit(), league_start: sources.league_start, chances: sources.chances,
        })
    }
    /// The list beside a check, and what its clicks do.
    fn side(&self, about: About, card: bool, window: &mut Window, cx: &mut Context<Self>) -> (Entity<Side>, Subscription) {
        let folds = self.folds.clone();
        let side = cx.new(|cx| Side::new(about, folds, card, cx));
        let events = self.hear_side(&side, window, cx);
        (side, events)
    }
    fn hear_side(&self, side: &Entity<Side>, window: &mut Window, cx: &mut Context<Self>) -> Subscription {
        cx.subscribe_in(side, window, |this: &mut Overlay, _, e: &SideEvent, w, cx| match e {
            SideEvent::Check(item) => this.check_related(item, w, cx),
            SideEvent::Keystone(id) => if let Some(Open { shown: Shown::Window(c), .. }) = &this.open {
                c.panel.clone().update(cx, |p, cx| p.pick_keystone(id, cx));
            },
            SideEvent::Laid => cx.notify(),
        })
    }
    /// A related item in the window, with a search, where the first was checked.
    fn check_related(&mut self, item: &ParsedItem, window: &mut Window, cx: &mut Context<Self>) {
        let at = match self.open.as_ref().map(|o| &o.shown) {
            Some(Shown::Window(c)) => c.at,
            Some(Shown::Card { mouse, card, .. }) => { let at = *mouse; self.span = card.read(cx).span(); at }
            None => return,
        };
        let Some(books) = self.books.clone() else { return };
        match books.check_item(item.clone(), &self.league) {
            Ok(check) => self.open_window(check, at, true, true, Instant::now(), Duration::ZERO, window, cx),
            Err(e) => self.say(format!("not priced: {e}")),
        }
    }

    /// Whether poe.ninja's price beside the mouse is the whole answer.
    fn instant(&self, books: &Books, check: &Check) -> Option<About> {
        let about = self.about(books, &check.item)?;
        if is_retired(&check.item, &about.data, &self.league) { return None }
        if !InstantCard::answers(&about) { return None }
        // A card nobody prices yet still says what its set gives.
        let card = check.item.info.namespace == Namespace::DivinationCard && !about.market.prices.book().is_empty();
        (card || about.found().is_some()).then_some(about)
    }

    #[allow(clippy::too_many_arguments)]
    fn open_card(&mut self, about: About, text: &str, at: (i32, i32), focus: bool, pressed: Instant, copied: Duration, window: &mut Window, cx: &mut Context<Self>) {
        let span = self.span;
        let (side, side_events) = self.side(about.clone(), true, window, cx);
        let card = cx.new(|cx| { let c = InstantCard::new(about, span, vec![]); c.load(cx); c });
        let events = cx.subscribe_in(&card, window, |this: &mut Overlay, _, e: &NinjaEvent, w, cx| match e {
            NinjaEvent::Search => this.live(false, w, cx),
            NinjaEvent::Check(item) => this.check_named(item, w, cx),
        });
        let shown = Shown::Card { card, mouse: at, size: Default::default(), side, side_size: Default::default(), tracked: None, text: text.into(), focus, since: Instant::now() };
        self.show(shown, vec![events, side_events], pressed, copied, window);
        if focus { platform::send(Cmd::OpenOverlay) }
        cx.notify();
    }

    fn listen(&self, panel: &Entity<Panel>, cx: &mut Context<Self>) -> Subscription {
        cx.subscribe(panel, |this: &mut Overlay, _, e, cx| match e {
            PanelEvent::Close => this.shut(cx),
            PanelEvent::Pin => this.set_pinned(!this.pinned, cx),
            PanelEvent::Chat { text, from } => { this.whisper = Some(from.clone()); platform::send(Cmd::Chat(text.clone())) }
        })
    }

    /// From the card to the window, with a search.
    fn live(&mut self, by_key: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(Open { shown: Shown::Card { text, mouse, focus, card, .. }, .. }) = &self.open else { return };
        let (text, at, focus) = (text.clone(), *mouse, *focus);
        self.span = card.read(cx).span();
        let Some(Ok(check)) = self.books.clone().map(|b| b.check(&text, &self.league)) else { return };
        let now = Instant::now();
        // A click already gave the overlay the mouse; only a key needs the window tracked.
        self.open_window(check, at, focus || !by_key, true, now, Duration::ZERO, window, cx);
    }

    /// From a card's reward to its own price check.
    fn check_named(&mut self, item: &Arc<BaseType>, window: &mut Window, cx: &mut Context<Self>) {
        let Some(Open { shown: Shown::Card { mouse, .. }, .. }) = &self.open else { return };
        let at = *mouse;
        let Some(Ok(check)) = self.books.clone().map(|b| b.check_named(item, &self.league)) else { return };
        self.open_window(check, at, true, false, Instant::now(), Duration::ZERO, window, cx);
    }

    fn show(&mut self, shown: Shown, events: Vec<Subscription>, pressed: Instant, copied: Duration, window: &mut Window) {
        let fade = DUE.saturating_sub(pressed.elapsed()).clamp(FADE.0, FADE.1);
        self.count += 1;
        self.open = Some(Open { shown, fade: Some(fade), _events: events });
        let built = pressed.elapsed();
        if self.log {
            window.on_next_frame(move |_, _| println!("check: copied {:.1} ms, built {:.1} ms, first frame {:.1} ms, shown {:.1} ms",
                ms(copied), ms(built), ms(pressed.elapsed()), ms(pressed.elapsed() + fade)));
        }
        platform::send(Cmd::Show(true));
    }

    #[allow(clippy::too_many_arguments)]
    fn open_window(&mut self, check: Check, at: (i32, i32), focus: bool, live: bool, pressed: Instant, copied: Duration, window: &mut Window, cx: &mut Context<Self>) {
        let Some(books) = self.books.clone() else { return };
        let league = self.league.clone();
        let market = self.market.clone();
        let pinned = self.pinned;
        let side = self.about(&books, &check.item).map(|about| self.side(about, false, window, cx));
        let panel = cx.new(|cx| {
            let mut panel = Panel::new(books.kit.clone(), check, league, cx);
            if let Some((m, s)) = market { panel = panel.with_market(m).with_prices(s, cx) }
            panel.set_pinned(pinned, cx);
            if live { panel.search(false, false, cx) } else { panel.begin(cx) }
            panel
        });
        let mut events = vec![self.listen(&panel, cx)];
        let side = side.map(|(side, heard)| {
            events.push(heard);
            // "Prices in" is picked in the window; the list follows.
            let (kit, list) = (books.kit.clone(), side.clone());
            events.push(cx.observe(&panel, move |_, _, cx| list.update(cx, |s, cx| s.set_unit(kit.unit(), cx))));
            side
        });
        // On the item's side of the screen, beside the game's own panel.
        let right = at.0 > self.rect.x + self.rect.w / 2;
        let checked = Checked { panel, side, right, at };
        self.last = Some(checked.clone());
        self.show(Shown::Window(checked), events, pressed, copied, window);
        if focus { platform::send(Cmd::OpenOverlay) } else if self.pinned {
            platform::send(Cmd::Zone(Some(self.area(right))));
        } else {
            platform::send(Cmd::Track { from: at, area: self.reach(right, at.0), close_px: 40. * self.scale as f64, hold: Hold::Ctrl });
        }
        cx.notify();
    }

    fn set_pinned(&mut self, on: bool, cx: &mut Context<Self>) {
        let Some(Open { shown: Shown::Window(Checked { panel, right, .. }), .. }) = &self.open else { return };
        let (panel, right) = (panel.clone(), *right);
        self.pinned = on;
        panel.update(cx, |p, cx| p.set_pinned(on, cx));
        platform::send(Cmd::StopTrack);
        // Unpinned by a click the overlay is in use, so the game taking focus back closes it.
        (self.used, self.hovered) = (!on || self.used, true);
        platform::send(Cmd::Zone(on.then(|| self.area(right))));
        cx.notify();
    }
    /// Resting the mouse on a pinned window hands it the mouse; leaving gives it back.
    fn hover(&mut self, on: bool, cx: &mut Context<Self>) {
        self.hovered = on;
        cx.notify();
        if !on { if self.active { platform::send(Cmd::FocusGame) } return }
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_millis(250)).await;
            let _ = this.update(cx, |this, _| if this.pinned && this.hovered { platform::send(Cmd::OpenOverlay) });
        }).detach();
    }
    /// The key with no item under the mouse: the last check comes back as it was left, to be used.
    fn reopen(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.open.is_some() { return }
        let Some(checked) = self.last.clone() else { return };
        window.focus(&self.keys, cx);
        let mut events = vec![self.listen(&checked.panel, cx)];
        if let Some(side) = &checked.side { events.push(self.hear_side(side, window, cx)) }
        self.show(Shown::Window(checked), events, Instant::now(), Duration::ZERO, window);
        platform::send(Cmd::OpenOverlay);
        cx.notify();
    }

    /// How far from the screen's edge the window stands, unscaled.
    fn gap(&self) -> f32 { self.rect.h as f32 / self.scale * SIDE_PANEL }
    /// The window's place on the screen in real pixels.
    fn area(&self, right: bool) -> Rect {
        let (gap, w) = ((self.gap() * self.scale) as i32, (woke_panel::WIDTH * self.scale) as i32);
        let x = if right { self.rect.x + self.rect.w - gap - w } else { self.rect.x + gap };
        Rect { x, y: self.rect.y, w, h: self.rect.h }
    }

    /// The window's place with the list beside it, or moving onto that would close them.
    /// It ends short of where the item was checked, which stays the game's.
    fn reach(&self, right: bool, from: i32) -> Rect {
        let mut a = self.area(right);
        let (column, clear) = ((SIDE_COLUMN * self.scale) as i32, (40. * self.scale) as i32);
        if right {
            let edge = if from < a.x { (a.x - column).max(from + clear) } else { a.x - column };
            let grow = (a.x - edge).max(0);
            (a.x, a.w) = (a.x - grow, a.w + grow);
        } else {
            let end = a.x + a.w;
            let edge = if from > end { (end + column).min(from - clear) } else { end + column };
            a.w += (edge - end).max(0);
        }
        a
    }

    /// The instant card or its lists are laid out: the mouse can move into them from the item.
    fn placed(&mut self, screen: Size<Pixels>, cx: &mut Context<Self>) {
        let (scale, rect) = (self.scale, self.rect);
        let Some(Open { shown: Shown::Card { mouse, size, side, side_size, .. }, .. }) = &self.open else { return };
        let mouse = point(px((mouse.0 - rect.x) as f32 / scale), px((mouse.1 - rect.y) as f32 / scale));
        let (at, _, whole) = beside(mouse, size.get(), side_size.get(), screen);
        side.clone().update(cx, |s, cx| s.set_reach(size.get().height, cx));
        let area = instant_area(mouse, at, whole);
        let real = |v: Pixels| (f32::from(v) * scale) as i32;
        let area = Rect { x: rect.x + real(area.origin.x), y: rect.y + real(area.origin.y), w: real(area.size.width), h: real(area.size.height) };
        if let Some(Open { shown: Shown::Card { mouse, tracked, focus, .. }, .. }) = &mut self.open && !*focus && tracked.as_ref() != Some(&area) {
            platform::send(Cmd::Track { from: *mouse, area, close_px: 40. * scale as f64, hold: Hold::Ctrl });
            *tracked = Some(area);
        }
        cx.notify();
    }

    fn close(&mut self, cx: &mut Context<Self>) {
        let Some(was) = self.open.take() else { return };
        if let Shown::Card { card, .. } = &was.shown { self.span = card.read(cx).span() }
        self.used = false;
        if std::mem::take(&mut self.pinned) {
            platform::send(Cmd::Zone(None));
            if let Shown::Window(Checked { panel, .. }) = &was.shown { panel.update(cx, |p, cx| p.set_pinned(false, cx)) }
        }
        platform::send(Cmd::StopTrack);
        platform::send(Cmd::Show(false));
        cx.notify();
    }
    /// Closed by the player: the game gets the keyboard back.
    fn shut(&mut self, cx: &mut Context<Self>) {
        self.close(cx);
        platform::send(Cmd::FocusGame);
    }
}

/// Where the prices beside the trade site's come from.
pub fn sources(market: &Market, changed: impl Fn() + Send + Sync + 'static) -> Sources {
    let weights = include_str!("../../../../../renderer/src/web/woke/stacked-decks/pl-weights.json");
    Sources {
        history: History::new(&market.client, &paths::kept()),
        unid: Arc::new(UnidPrices::new(&market.client, paths::kept(), changed)),
        chances: CardChances::read(weights).ok().map(Arc::new), league_start: None, leagues: Arc::new([]),
    }
}

/// The instant card with its lists beyond it: where both start, where the card
/// does, and their size together. Only the card's own height moves them up.
fn beside(mouse: Point<Pixels>, card: Size<Pixels>, side: Size<Pixels>, screen: Size<Pixels>) -> (Point<Pixels>, Pixels, Size<Pixels>) {
    let more = if side.height > px(0.) { side.width + px(CARD_GAP) } else { px(0.) };
    let at = instant_place(mouse, size(card.width + more, card.height), screen);
    // Left of the mouse the card stays on the mouse's side.
    let x = if at.x < mouse.x { at.x + more } else { at.x };
    (at, x, size(card.width + more, card.height.max(side.height)))
}

fn ms(d: Duration) -> f64 { d.as_secs_f64() * 1000. }

impl Render for Overlay {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let gap = self.gap();
        let screen = window.viewport_size();
        let solid = if self.pinned && !self.active && !self.hovered { 0.45 } else { 1. };
        div().id("overlay").track_focus(&self.keys)
            .on_key_down(cx.listener(|this, e: &KeyDownEvent, w, cx| {
                let plain = !e.is_held && !e.keystroke.modifiers.modified();
                if plain && matches!(e.keystroke.key.as_str(), "space" | "enter") && matches!(&this.open, Some(Open { shown: Shown::Card { .. }, .. })) { this.live(true, w, cx) }
                // Enter searches wherever the keyboard is in the window; a box or a menu takes its own.
                if plain && e.keystroke.key == "enter" && let Some(Open { shown: Shown::Window(Checked { panel, .. }), .. }) = &this.open {
                    panel.clone().update(cx, |p, cx| if p.can_search() { p.submit(cx) });
                }
            })).key_context("Overlay").size_full().on_action(cx.listener(|this, _: &Escape, _, cx| this.shut(cx)))
            .children(self.open.as_ref().map(|o| {
                let place = match &o.shown {
                    Shown::Window(Checked { panel, side, right, at }) => {
                        let stand = |from: f32| div().absolute().top_0().when(*right, |d| d.right(px(from))).when(!right, |d| d.left(px(from)));
                        let half = CIRCLE / 2.;
                        // On the checked item, under the window, while the overlay has the mouse.
                        let circle = self.active.then(|| {
                            let (x, y) = ((at.0 - self.rect.x) as f32 / self.scale, (at.1 - self.rect.y) as f32 / self.scale);
                            div().absolute().left(px(x - half)).top(px(y - half)).size(px(CIRCLE)).rounded_full().bg(rgba(0xffffff59)).flex().items_center().justify_center()
                                .shadow(vec![BoxShadow { color: rgba(0x000000ff).into(), offset: point(px(0.), px(1.)), blur_radius: px(3.), spread_radius: px(0.), inset: false }])
                                .child(div().size(px(20.)).rounded_full().bg(rgba(0xffffff80)))
                        });
                        div().absolute().size_full().children(circle).child(stand(gap).bottom_0().w(px(woke_panel::WIDTH)).child(panel.clone()))
                            .children(side.clone().map(|s| stand(gap + woke_panel::WIDTH).w(px(SIDE_WIDTH)).child(s)))
                    }
                    Shown::Card { card, mouse, size, side, side_size, .. } => {
                        let mouse = point(px((mouse.0 - self.rect.x) as f32 / self.scale), px((mouse.1 - self.rect.y) as f32 / self.scale));
                        let (at, x, _) = beside(mouse, size.get(), side_size.get(), screen);
                        let lists = if at.x < mouse.x { at.x } else { x + size.get().width + px(CARD_GAP) };
                        // Their sizes are known once laid out: they move then, the card still unseen, and the mouse is tracked into them.
                        let measure = |size: &Rc<Cell<Size<Pixels>>>| {
                            let (size, overlay) = (size.clone(), cx.entity().downgrade());
                            canvas(move |b, w, cx| {
                                if size.get() == b.size { return }
                                size.set(b.size);
                                w.defer(cx, move |_, cx| { let _ = overlay.update(cx, |this, cx| this.placed(screen, cx)); });
                            }, |_, _, _, _| ()).absolute().size_full()
                        };
                        div().absolute().size_full().child(div().absolute().left(x).top(at.y).child(card.clone()).child(measure(size)))
                            .child(div().absolute().left(lists).top(at.y).child(side.clone()).child(measure(side_size)))
                    }
                };
                let Some(fade) = o.fade else { return place.into_any_element() };
                place.with_animation(("fade", self.count), Animation::new(fade).with_easing(ease_out_quint()), move |d, t| d.opacity(t * solid)).into_any_element()
            }))
    }
}

/// Fonts, art, and where item pictures come from.
pub fn start(offline: bool, cx: &mut App) {
    woke_ui::init(&paths::assets(), cx);
    woke_panel::item_tip::set_data_root(paths::data());
    let http = if offline { None } else { WinHttp::new(woke_net::client::USER_AGENT).ok().map(|h| Arc::new(h) as Arc<dyn Transport>) };
    let pictures = Pictures { dir: paths::kept().join("pictures"), http };
    woke_ui::art::set_fetch(move |url| pictures.get(url));
}

pub fn run(args: &[String]) {
    let after = |flag: &str| args.iter().position(|a| a == flag).and_then(|i| args.get(i + 1)).cloned();
    let log = args.iter().any(|a| a == "--log");
    let offline = args.iter().any(|a| a == "--offline");
    // A stand-in window's title, for tests.
    let titles = after("--title").map_or_else(|| vec!["Path of Exile".into(), "Path of Exile 2".into()], |t| vec![t]);
    gpui_platform::application().run(move |cx| {
        start(offline, cx);
        cx.bind_keys([KeyBinding::new("escape", Escape, Some("Overlay"))]);
        let (tx, mut heard) = mpsc::unbounded();
        let opening = cx.open_window(WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds(point(px(0.), px(0.)), size(px(1280.), px(800.))))),
            titlebar: None, focus: false, show: false, kind: WindowKind::PopUp, is_movable: false,
            window_background: WindowBackgroundAppearance::Transparent, ..Default::default()
        }, move |_, cx| cx.new(|cx| Overlay {
            span: Span::Day, whisper: None, keys: cx.focus_handle(), pinned: false, hovered: false, active: false, last: None, folds: Arc::new(Folds::open(&paths::kept())), books: None, market: None, offline, league: "Standard".into(), rect: Rect { x: 0, y: 0, w: 1920, h: 1200 }, scale: 1., used: false, open: None, count: 0, log,
        }));
        cx.spawn(async move |cx| {
            let win = opening.await.expect("overlay window");
            let handle = win.update(cx, |_, w, _| match HasWindowHandle::window_handle(w).map(|h| h.as_raw()) {
                Ok(RawWindowHandle::Win32(h)) => h.hwnd.get(),
                _ => 0,
            }).unwrap_or(0);
            platform::start(titles, move |e| { let _ = tx.unbounded_send(e); });
            platform::send(Cmd::Overlay(handle));
            let copy = |keys: &str, focus_overlay, keep_mods| Hotkey { keys: keys.into(), action: Action::CopyItem { target: CHECK, focus_overlay }, keep_mods };
            platform::send(Cmd::Hotkeys(vec![copy("Ctrl + D", false, true), copy("Ctrl + Alt + D", true, false)]));
            while let Some(e) = heard.next().await {
                if win.update(cx, |this, w, cx| this.heard(e, w, cx)).is_err() { break }
            }
        }).detach();
    });
}
