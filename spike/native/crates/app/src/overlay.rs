//! The window over the game, and what a hotkey press does.
use crate::paths;
use crate::platform::{self, Action, Cmd, Event, Hold, Hotkey, Rect};
mod leagues;
mod place;
use futures::StreamExt;
use futures::channel::mpsc;
use gpui::{prelude::FluentBuilder as _, *};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::sync::Arc;
use std::time::{Duration, Instant};
use woke_core::{Game, GameData, Namespace};
use woke_net::art::Pictures;
use woke_net::http::{Transport, WinHttp};
use woke_net::prices::store::Prices;
use woke_net::{Client, ClientOptions};
use woke_net::prices::history::History;
use woke_net::prices::trust::CardChances;
use woke_net::prices::unid::UnidPrices;
use woke_panel::bulk_table::BulkTable;
use woke_panel::ninja::{About, InstantCard, NinjaEvent, Span, instant_area, instant_place};
use woke_core::parser::item::ItemRarity;
use woke_core::parser::meta::ItemCategory;
use woke_net::trade::leagues::Leagues;
use woke_panel::{Escape, Kit, Market, Odd, Panel, PanelEvent, Sources, UNSUPPORTED, View, is_retired};
use woke_price::frame::{Hints, Position};
use std::cell::Cell;
use std::rc::Rc;
use woke_price::actions::Tiers;
use woke_price::filters::{Check, Options, create_presets};
use woke_price::tables::Tables;

const CHECK: &str = "price-check";
const PIN: &str = "price-check-pin";
/// The fade ends this long after the key press, unless drawing took too long.
const DUE: Duration = Duration::from_millis(115);
const FADE: (Duration, Duration) = (Duration::from_millis(50), Duration::from_millis(120));
/// How long the key again on the card's item means "live offers".
const AGAIN: Duration = Duration::from_secs(15);
/// The game's side panel is 986 wide at 1600 high.
const SIDE_PANEL: f32 = 986. / 1600.;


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
        self.kit.read_unid_rules();
        Ok(())
    }
    /// The item text as an open check.
    pub fn check(&self, text: &str, league: &str) -> Result<Check, String> {
        let item = woke_core::parse(&self.kit.data, text).map_err(|e| e.as_str().to_string())?;
        if item.category == Some(ItemCategory::Sentinel) && item.rarity != Some(ItemRarity::Unique) { return Err(UNSUPPORTED.into()) }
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

/// What stands on screen for a check.
enum Shown {
    /// `right`: on that side of the screen.
    Window { view: View, right: bool },
    /// poe.ninja's price beside the mouse, for what it prices exactly.
    Card { card: Entity<InstantCard>, mouse: (i32, i32), size: Rc<Cell<Size<Pixels>>>, tracked: Option<Rect>, text: String, focus: bool, since: Instant },
}
/// `fade` is none for the unseen check that readies fonts and pictures.
struct Open { shown: Shown, fade: Option<Duration>, _events: Subscription }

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
    last: Option<(View, bool)>,
    /// The window's item, as copied.
    text: String,
    /// Where the player dragged the window, and the drag now.
    place: Option<Position>,
    drag: Option<place::Drag>,
    drawn: Rc<Cell<Bounds<Pixels>>>,
    leagues: Option<Leagues>,
    /// The list was read this launch; it is being asked for now.
    leagues_read: bool,
    asking: bool,
    reading: Option<Task<()>>,
    hints: Hints,
    pin_key: Option<String>,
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
                if !overlay { self.drop_window(cx) }
                if overlay { self.used = true } else if game && std::mem::take(&mut self.used) && !self.pinned { self.close(cx) }
                if self.pinned { cx.notify() }
            }
            Event::ItemText { target: CHECK, focus_overlay, text, at, pressed } => self.check(&text, at, focus_overlay, pressed, window, cx),
            Event::HideExclusive => if !self.pinned { self.close(cx) },
            Event::InZone(on) => self.hover(on, cx),
            Event::Trigger { target: PIN } => self.pin_pressed(window, cx),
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
                    Some(Shown::Window { view, .. }) => view.clone().prices_changed(cx),
                    Some(Shown::Card { card, .. }) => card.clone().update(cx, |_, cx| cx.notify()),
                    None => {}
                }
            });
            if told.is_err() { break }
        }).detach();
        self.start_leagues(poe2, cx);
    }

    /// Draws a sample item unseen, so the first real check is as quick as the next.
    fn warm(&mut self, game: Game, cx: &mut Context<Self>) -> bool {
        let Some(books) = self.books.clone().filter(|_| self.open.is_none()) else { return false };
        let text = if game == Game::Poe2 { include_str!("warm-poe2.txt") } else { include_str!("warm-poe1.txt") }.replace('\r', "");
        let Ok(check) = books.check(&text, &self.league) else { return false };
        let panel = cx.new(|cx| Panel::new(books.kit.clone(), check, self.league.clone(), cx));
        let events = cx.subscribe(&panel, |_, _, _, _| ());
        self.open = Some(Open { shown: Shown::Window { view: View::Check(panel), right: false }, fade: None, _events: events });
        cx.notify();
        true
    }

    fn check(&mut self, text: &str, at: (i32, i32), focus: bool, pressed: Instant, window: &mut Window, cx: &mut Context<Self>) {
        let copied = pressed.elapsed();
        let Some(books) = self.books.clone() else { return };
        // The key again on the card's own item asks for live offers.
        let again = matches!(&self.open, Some(Open { shown: Shown::Card { text: t, since, .. }, .. }) if t == text && since.elapsed() < AGAIN);
        let made = books.check(text, &self.league);
        if let Err(e) = &made { self.say(format!("not priced: {e}")) }
        window.focus(&self.keys, cx);
        if !again && !self.pinned && let Ok(check) = &made && let Some(about) = self.instant(&books, check) {
            return self.open_card(about, text, at, focus, pressed, copied, window, cx);
        }
        self.text = text.into();
        self.open_window(made, at, focus, again, pressed, copied, window, cx);
    }

    /// Whether poe.ninja's price beside the mouse is the whole answer.
    fn instant(&self, books: &Books, check: &Check) -> Option<About> {
        let (market, sources) = self.market.clone()?;
        let data = books.kit.data.clone();
        if is_retired(&check.item, &data, &self.league) { return None }
        let about = About {
            item: check.item.clone(), data, market, league: self.league.clone(), unit: books.kit.unit(), league_start: sources.league_start, chances: sources.chances,
        };
        if !InstantCard::answers(&about) { return None }
        // A card nobody prices yet still says what its set gives.
        let card = check.item.info.namespace == Namespace::DivinationCard && !about.market.prices.book().is_empty();
        (card || about.found().is_some()).then_some(about)
    }

    #[allow(clippy::too_many_arguments)]
    fn open_card(&mut self, about: About, text: &str, at: (i32, i32), focus: bool, pressed: Instant, copied: Duration, window: &mut Window, cx: &mut Context<Self>) {
        let span = self.span;
        let card = cx.new(|_| InstantCard::new(about, span, vec![]));
        let events = cx.subscribe_in(&card, window, |this: &mut Overlay, _, e: &NinjaEvent, w, cx| match e { NinjaEvent::Search => this.live(false, w, cx) });
        let shown = Shown::Card { card, mouse: at, size: Default::default(), tracked: None, text: text.into(), focus, since: Instant::now() };
        self.show(shown, events, pressed, copied, window);
        if focus { platform::send(Cmd::OpenOverlay) }
        cx.notify();
    }

    fn listen(&self, view: &View, cx: &mut Context<Self>) -> Subscription {
        view.listen(cx, |this: &mut Overlay, e, cx| match e {
            PanelEvent::Grab { edge, at } => this.grab(*edge, *at, cx),
            PanelEvent::Dock => this.dock(cx),
            PanelEvent::League(id) => this.pick_league(id, cx),
            PanelEvent::Leagues(act) => this.league_act(*act, cx),
            PanelEvent::TourOver => this.tour_over(),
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
        let Some(made) = self.books.clone().map(|b| b.check(&text, &self.league)) else { return };
        self.text = text;
        let now = Instant::now();
        // A click already gave the overlay the mouse; only a key needs the window tracked.
        self.open_window(made, at, focus || !by_key, true, now, Duration::ZERO, window, cx);
    }

    fn show(&mut self, shown: Shown, events: Subscription, pressed: Instant, copied: Duration, window: &mut Window) {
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
    fn open_window(&mut self, made: Result<Check, String>, at: (i32, i32), focus: bool, live: bool, pressed: Instant, copied: Duration, window: &mut Window, cx: &mut Context<Self>) {
        let Some(view) = self.make_view(made, Some(live), cx) else { return };
        if let View::Check(p) = &view && self.count_check() { p.update(cx, |p, _| p.start_tour()) }
        let events = self.listen(&view, cx);
        // On the item's side of the screen, beside the game's own panel.
        let right = at.0 > self.rect.x + self.rect.w / 2;
        self.last = Some((view.clone(), right));
        self.show(Shown::Window { view, right }, events, pressed, copied, window);
        self.stand(cx);
        if focus { platform::send(Cmd::OpenOverlay) } else if self.pinned {
            platform::send(Cmd::Zone(Some(self.area(right))));
        } else {
            platform::send(Cmd::Track { from: at, area: self.area(right), close_px: 40. * self.scale as f64, hold: Hold::Ctrl });
        }
        cx.notify();
    }

    /// The window for the item in `self.text`. `live`: searches at once; none: not even by itself.
    fn make_view(&self, made: Result<Check, String>, live: Option<bool>, cx: &mut Context<Self>) -> Option<View> {
        let kit = self.books.as_ref()?.kit.clone();
        let (league, market, pinned) = (self.league.clone(), self.market.clone(), self.pinned);
        let check = match made {
            Ok(c) if !league.is_empty() => c,
            other => {
                let (error, sources) = (other.err(), market.as_ref().map(|m| m.1.clone()));
                let odd = cx.new(|cx| {
                    let mut odd = Odd::new(kit, &self.text, error.as_deref(), league, market.map(|m| m.0), sources.as_ref(), cx);
                    odd.set_pinned(pinned, cx);
                    odd
                });
                return Some(View::Odd(odd));
            }
        };
        Some(View::Check(cx.new(|cx| {
            let mut panel = Panel::new(kit, check, league, cx).with_unid(cx);
            if let Some((m, s)) = market { panel = panel.with_market(m).with_prices(s, cx) }
            panel.set_pinned(pinned, cx);
            match live { Some(true) => panel.search(false, false, cx), Some(false) => panel.begin(cx), None => {} }
            panel
        })))
    }

    /// The pin key: pins or unpins the window, or brings the last check back pinned.
    fn pin_pressed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match self.open.as_ref().map(|o| &o.shown) {
            Some(Shown::Window { .. }) => {
                self.set_pinned(!self.pinned, cx);
                // Unpinned from the game, nothing would close it later.
                if !self.pinned && !self.active { self.close(cx) }
            }
            Some(Shown::Card { text, mouse, card, .. }) => {
                let (text, at) = (text.clone(), *mouse);
                self.span = card.read(cx).span();
                let Some(made) = self.books.clone().map(|b| b.check(&text, &self.league)) else { return };
                self.text = text;
                platform::send(Cmd::StopTrack);
                self.pinned = true;
                self.open_window(made, at, false, false, Instant::now(), Duration::ZERO, window, cx);
            }
            None => {
                let Some((view, right)) = self.last.clone() else { return };
                let events = self.listen(&view, cx);
                self.show(Shown::Window { view, right }, events, Instant::now(), Duration::ZERO, window);
                self.stand(cx);
                self.set_pinned(true, cx);
                self.hovered = false;
            }
        }
    }

    fn set_pinned(&mut self, on: bool, cx: &mut Context<Self>) {
        let Some(Open { shown: Shown::Window { view, right }, .. }) = &self.open else { return };
        let (view, right) = (view.clone(), *right);
        self.pinned = on;
        view.set_pinned(on, cx);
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
        let Some((view, right)) = self.last.clone() else { return };
        window.focus(&self.keys, cx);
        let events = self.listen(&view, cx);
        self.show(Shown::Window { view, right }, events, Instant::now(), Duration::ZERO, window);
        self.stand(cx);
        platform::send(Cmd::OpenOverlay);
        cx.notify();
    }

    /// How far from the screen's edge the window stands, unscaled.
    fn gap(&self) -> f32 { self.rect.h as f32 / self.scale * SIDE_PANEL }


    /// The instant card is laid out: the mouse can move into it from the item.
    fn placed(&mut self, area: Bounds<Pixels>, cx: &mut Context<Self>) {
        let (scale, rect) = (self.scale, self.rect);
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
        (self.used, self.drag) = (false, None);
        if let Shown::Window { view: View::Check(p), .. } = &was.shown && p.read(cx).tour_seen() { self.tour_over() }
        if std::mem::take(&mut self.pinned) {
            platform::send(Cmd::Zone(None));
            if let Shown::Window { view, .. } = &was.shown { view.set_pinned(false, cx) }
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

fn ms(d: Duration) -> f64 { d.as_secs_f64() * 1000. }

impl Render for Overlay {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let screen = window.viewport_size();
        let solid = if self.pinned && !self.active && !self.hovered { 0.45 } else { 1. };
        div().id("overlay").track_focus(&self.keys)
            .on_key_down(cx.listener(|this, e: &KeyDownEvent, w, cx| {
                let plain = !e.is_held && !e.keystroke.modifiers.modified();
                if plain && matches!(e.keystroke.key.as_str(), "space" | "enter") && matches!(&this.open, Some(Open { shown: Shown::Card { .. }, .. })) { this.live(true, w, cx) }
                // Enter searches wherever the keyboard is in the window; a box or a menu takes its own.
                if plain && e.keystroke.key == "enter" && let Some(Open { shown: Shown::Window { view: View::Check(panel), .. }, .. }) = &this.open {
                    panel.clone().update(cx, |p, cx| if p.can_search() { p.submit(cx) });
                }
            })).key_context("Overlay").size_full().on_action(cx.listener(|this, _: &Escape, _, cx| this.shut(cx)))
            .children(self.open.as_ref().map(|o| {
                let place = match &o.shown {
                    Shown::Window { view, right } => {
                        let (f, drawn) = (self.standing(*right), self.drawn.clone());
                        div().absolute().left(px(f.left as f32)).top(px(f.top as f32)).w(px(f.width as f32)).when(self.place.is_none(), |d| d.bottom_0())
                            .child(view.draw()).child(canvas(move |b, _, _| drawn.set(b), |_, _, _, _| ()).absolute().top_0().left_0().size_full())
                    }
                    Shown::Card { card, mouse, size, .. } => {
                        let mouse = point(px((mouse.0 - self.rect.x) as f32 / self.scale), px((mouse.1 - self.rect.y) as f32 / self.scale));
                        let at = instant_place(mouse, size.get(), screen);
                        let (size, overlay) = (size.clone(), cx.entity().downgrade());
                        // Its size is known once laid out: it moves then, still unseen, and the mouse is tracked into it.
                        div().absolute().left(at.x).top(at.y).child(card.clone()).child(canvas(move |b, w, cx| {
                            if size.get() == b.size { return }
                            size.set(b.size);
                            let area = instant_area(mouse, instant_place(mouse, b.size, screen), b.size);
                            w.defer(cx, move |_, cx| { let _ = overlay.update(cx, |this, cx| this.placed(area, cx)); });
                        }, |_, _, _, _| ()).absolute().size_full())
                    }
                };
                let Some(fade) = o.fade else { return place.into_any_element() };
                place.with_animation(("fade", self.count), Animation::new(fade).with_easing(ease_out_quint()), move |d, t| d.opacity(t * solid)).into_any_element()
            })).children(self.drag_ears(cx))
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
    // Not set on its own, as in today's app: "--pin-key Ctrl + P", or kept from last time.
    let pin_key = after("--pin-key").inspect(|k| place::save("pin-key.json", k)).or_else(|| place::load::<String>("pin-key.json")).filter(|k| !k.is_empty());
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
        }, { let pin_key = pin_key.clone(); move |_, cx| cx.new(|cx| Overlay {
            text: String::new(), place: place::saved_place(), drag: None, drawn: Rc::default(), leagues: None, leagues_read: false, asking: false, reading: None, hints: place::load("tour.json").unwrap_or_default(), pin_key,
            span: Span::Day, whisper: None, keys: cx.focus_handle(), pinned: false, hovered: false, active: false, last: None, books: None, market: None, offline, league: "Standard".into(), rect: Rect { x: 0, y: 0, w: 1920, h: 1200 }, scale: 1., used: false, open: None, count: 0, log,
        }) });
        cx.spawn(async move |cx| {
            let win = opening.await.expect("overlay window");
            let handle = win.update(cx, |_, w, _| match HasWindowHandle::window_handle(w).map(|h| h.as_raw()) {
                Ok(RawWindowHandle::Win32(h)) => h.hwnd.get(),
                _ => 0,
            }).unwrap_or(0);
            platform::start(titles, move |e| { let _ = tx.unbounded_send(e); });
            platform::send(Cmd::Overlay(handle));
            let copy = |keys: &str, focus_overlay, keep_mods| Hotkey { keys: keys.into(), action: Action::CopyItem { target: CHECK, focus_overlay }, keep_mods };
            let mut keys = vec![copy("Ctrl + D", false, true), copy("Ctrl + Alt + D", true, false)];
            keys.extend(pin_key.map(|keys| Hotkey { keys, action: Action::Trigger { target: PIN, focus_overlay: false }, keep_mods: false }));
            platform::send(Cmd::Hotkeys(keys));
            while let Some(e) = heard.next().await {
                if win.update(cx, |this, w, cx| this.heard(e, w, cx)).is_err() { break }
            }
        }).detach();
    });
}
