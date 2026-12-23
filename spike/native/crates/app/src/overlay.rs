//! The window over the game, and what a hotkey press does.
use crate::paths;
use crate::web::{Web, WebEvent};
use crate::platform::{self, Action, Cmd, Event, Hold, Hotkey, Rect};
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
use woke_panel::{Escape, Kit, Market, Panel, PanelEvent, SignIn, Sources, is_retired};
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
        let item = woke_core::parse(&self.kit.data, text).map_err(|e| e.as_str().to_string())?;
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
    Window { panel: Entity<Panel>, right: bool },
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
    last: Option<(Entity<Panel>, bool)>,
    rect: Rect,
    scale: f32,
    /// The player clicked into the overlay, so the game taking focus back closes it.
    used: bool,
    open: Option<Open>,
    count: usize,
    log: bool,
    /// Never calls the trade site or poe.ninja, for tests.
    offline: bool,
    web: Entity<Web>,
    /// Whose "Sign in" door was clicked.
    signing_in: Option<WeakEntity<Panel>>,
    _web: Subscription,
}

impl Overlay {
    fn heard(&mut self, e: Event, window: &mut Window, cx: &mut Context<Self>) {
        match e {
            Event::GameFound { title } => {
                self.say(format!("game: {title}"));
                self.load(if title.contains('2') { Game::Poe2 } else { Game::Poe1 }, window, cx);
            }
            Event::GameRect { rect, scale } => { self.rect = rect; self.scale = scale; cx.notify() }
            Event::GameGone => { self.web.update(cx, |w, _| w.game_gone()); self.close(cx); self.last = None; self.books = None; self.market = None }
            Event::Focus { game, overlay } => {
                self.active = overlay;
                if overlay { self.used = true } else if game && std::mem::take(&mut self.used) && !self.pinned { self.close(cx) }
                if game { self.web.read(cx).show_trade(false) } else if overlay && self.open.is_some() { self.web.read(cx).show_trade(true) }
                if self.pinned { cx.notify() }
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
        self.web.update(cx, |w, _| w.connected(&market.client));
        self.market = Some((market.clone(), sources));
        cx.spawn(async move |this, cx| while heard.next().await.is_some() {
            while heard.try_recv().is_ok() {}
            let told = this.update(cx, |this: &mut Overlay, cx| {
                match this.open.as_ref().map(|o| &o.shown) {
                    Some(Shown::Window { panel, .. }) => panel.clone().update(cx, |p, cx| p.prices_changed(cx)),
                    Some(Shown::Card { card, .. }) => card.clone().update(cx, |_, cx| cx.notify()),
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
        self.open = Some(Open { shown: Shown::Window { panel, right: false }, fade: None, _events: events });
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

    fn listen(&self, panel: &Entity<Panel>, cx: &mut Context<Self>) -> Subscription {
        cx.subscribe(panel, |this: &mut Overlay, panel, e, cx| match e {
            PanelEvent::Close => this.shut(cx),
            PanelEvent::Pin => this.set_pinned(!this.pinned, cx),
            PanelEvent::Browse(url) => {
                let at = this.beside();
                this.web.update(cx, |w, _| w.browse(url, at));
            }
            PanelEvent::SignIn => { this.signing_in = Some(panel.downgrade()); this.web.update(cx, |w, cx| w.sign_in(cx)); cx.notify() }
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
    fn open_window(&mut self, check: Check, at: (i32, i32), focus: bool, live: bool, pressed: Instant, copied: Duration, window: &mut Window, cx: &mut Context<Self>) {
        let Some(books) = self.books.clone() else { return };
        let league = self.league.clone();
        let market = self.market.clone();
        let pinned = self.pinned;
        // A new check: the last one's trade page goes.
        let web = self.web.update(cx, |w, _| { w.close_trade(); w.for_panel() });
        let panel = cx.new(|cx| {
            let mut panel = Panel::new(books.kit.clone(), check, league, cx).with_web(web);
            if let Some((m, s)) = market { panel = panel.with_market(m).with_prices(s, cx) }
            panel.set_pinned(pinned, cx);
            if live { panel.search(false, false, cx) } else { panel.begin(cx) }
            panel
        });
        let events = self.listen(&panel, cx);
        // On the item's side of the screen, beside the game's own panel.
        let right = at.0 > self.rect.x + self.rect.w / 2;
        self.last = Some((panel.clone(), right));
        self.show(Shown::Window { panel, right }, events, pressed, copied, window);
        if focus { platform::send(Cmd::OpenOverlay) } else if self.pinned {
            platform::send(Cmd::Zone(Some(self.area(right))));
        } else {
            platform::send(Cmd::Track { from: at, area: self.area(right), close_px: 40. * self.scale as f64, hold: Hold::Ctrl });
        }
        cx.notify();
    }

    fn set_pinned(&mut self, on: bool, cx: &mut Context<Self>) {
        let Some(Open { shown: Shown::Window { panel, right }, .. }) = &self.open else { return };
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
        let Some((panel, right)) = self.last.clone() else { return };
        window.focus(&self.keys, cx);
        let events = self.listen(&panel, cx);
        self.show(Shown::Window { panel, right }, events, Instant::now(), Duration::ZERO, window);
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

    /// The rest of the screen's width beside the window, for the trade site.
    fn beside(&self) -> Rect {
        let right = matches!(&self.open, Some(Open { shown: Shown::Window { right: true, .. }, .. }));
        let (all, window) = (&self.rect, self.area(right));
        if right { Rect { w: window.x - all.x, ..all.clone() } } else { Rect { x: window.x + window.w, w: all.x + all.w - window.x - window.w, ..all.clone() } }
    }

    /// The sign-in ended: the listings it was for, if they still stand, are asked for again.
    fn signed_in(&mut self, how: SignIn, cx: &mut Context<Self>) {
        let Some(panel) = self.signing_in.take().and_then(|p| p.upgrade()) else { return };
        if self.last.as_ref().is_none_or(|(p, _)| *p != panel) { return }
        panel.update(cx, |p, cx| p.signed_in(how, cx));
        // The window that had the keyboard is gone.
        if self.open.is_some() && how == SignIn::Done { platform::send(Cmd::OpenOverlay) }
    }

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
        self.web.read(cx).show_trade(false);
        if let Shown::Card { card, .. } = &was.shown { self.span = card.read(cx).span() }
        self.used = false;
        if std::mem::take(&mut self.pinned) {
            platform::send(Cmd::Zone(None));
            if let Shown::Window { panel, .. } = &was.shown { panel.update(cx, |p, cx| p.set_pinned(false, cx)) }
        }
        platform::send(Cmd::StopTrack);
        platform::send(Cmd::Show(false));
        cx.notify();
    }
    /// Closed by the player: the game gets the keyboard back.
    fn shut(&mut self, cx: &mut Context<Self>) {
        self.web.update(cx, |w, _| w.close_trade());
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
        let gap = self.gap();
        let screen = window.viewport_size();
        let solid = if self.pinned && !self.active && !self.hovered { 0.45 } else { 1. };
        div().id("overlay").track_focus(&self.keys)
            .on_key_down(cx.listener(|this, e: &KeyDownEvent, w, cx| {
                let plain = !e.is_held && !e.keystroke.modifiers.modified();
                if plain && matches!(e.keystroke.key.as_str(), "space" | "enter") && matches!(&this.open, Some(Open { shown: Shown::Card { .. }, .. })) { this.live(true, w, cx) }
                // Enter searches wherever the keyboard is in the window; a box or a menu takes its own.
                if plain && e.keystroke.key == "enter" && let Some(Open { shown: Shown::Window { panel, .. }, .. }) = &this.open {
                    panel.clone().update(cx, |p, cx| if p.can_search() { p.submit(cx) });
                }
            })).key_context("Overlay").size_full().on_action(cx.listener(|this, _: &Escape, _, cx| this.shut(cx)))
            .children(self.open.as_ref().map(|o| {
                let place = match &o.shown {
                    Shown::Window { panel, right } => div().absolute().top_0().bottom_0().w(px(woke_panel::WIDTH)).when(*right, |d| d.right(px(gap))).when(!right, |d| d.left(px(gap)))
                        .child(panel.clone()),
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
        }, move |_, cx| cx.new(|cx| {
            let web = cx.new(Web::new);
            let _web = cx.subscribe(&web, |this: &mut Overlay, _, e: &WebEvent, cx| match e {
                WebEvent::SignIn(how) => this.signed_in(*how, cx),
                WebEvent::Log(line) => this.say(line.clone()),
            });
            Overlay {
            web, _web, signing_in: None,
            span: Span::Day, whisper: None, keys: cx.focus_handle(), pinned: false, hovered: false, active: false, last: None, books: None, market: None, offline, league: "Standard".into(), rect: Rect { x: 0, y: 0, w: 1920, h: 1200 }, scale: 1., used: false, open: None, count: 0, log,
        }}));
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
