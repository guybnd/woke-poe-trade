//! The window over the game, and what a hotkey press does.
use crate::paths;
use crate::platform::{self, Action, Cmd, Event, Hold, Hotkey, Rect};
use futures::StreamExt;
use futures::channel::mpsc;
use gpui::{prelude::FluentBuilder as _, *};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::sync::Arc;
use std::time::{Duration, Instant};
use woke_core::{Game, GameData};
use woke_net::art::Pictures;
use woke_net::http::{Transport, WinHttp};
use woke_net::prices::store::Prices;
use woke_net::{Client, ClientOptions};
use woke_panel::{Escape, Kit, Market, Panel, PanelEvent};
use woke_price::actions::Tiers;
use woke_price::filters::{Check, Options, create_presets};
use woke_price::tables::Tables;

const CHECK: &str = "price-check";
/// The fade ends this long after the key press, unless drawing took too long.
const DUE: Duration = Duration::from_millis(115);
const FADE: (Duration, Duration) = (Duration::from_millis(50), Duration::from_millis(120));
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

/// `fade` is none for the unseen check that readies fonts and pictures.
struct Open { panel: Entity<Panel>, right: bool, fade: Option<Duration>, _events: Subscription }

pub struct Overlay {
    books: Option<Arc<Books>>,
    market: Option<Market>,
    league: String,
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
            Event::GameGone => { self.close(cx); self.books = None; self.market = None }
            Event::Focus { game, overlay } => {
                if overlay { self.used = true } else if game && std::mem::take(&mut self.used) { self.close(cx) }
            }
            Event::ItemText { target: CHECK, focus_overlay, text, at, pressed } => self.check(&text, at, focus_overlay, pressed, window, cx),
            Event::HideExclusive => self.close(cx),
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
        let market = match market(poe2, || ()) { Ok(m) => m, Err(e) => return self.say(format!("trade: {e}")) };
        self.market = Some(market.clone());
        let client = market.client.clone();
        let list = cx.background_spawn(async move { client.leagues().wait() });
        cx.spawn(async move |this, cx| {
            let list = list.await;
            let _ = this.update(cx, |this, _| match list {
                Ok(l) => {
                    let ids: Vec<String> = l.into_iter().map(|l| l.id).collect();
                    let Some(league) = woke_net::trade::leagues::fallback(&ids, None) else { return };
                    market.prices.set_league(Some(&league), poe2);
                    market.prices.want();
                    this.say(format!("league: {league}"));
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
        self.open = Some(Open { panel, right: false, fade: None, _events: events });
        cx.notify();
        true
    }

    fn check(&mut self, text: &str, at: (i32, i32), focus: bool, pressed: Instant, window: &mut Window, cx: &mut Context<Self>) {
        let copied = pressed.elapsed();
        let Some(books) = self.books.clone() else { return };
        let check = match books.check(text, &self.league) {
            Ok(c) => c,
            Err(e) => return self.say(format!("not priced: {e}")),
        };
        let league = self.league.clone();
        let market = self.market.clone();
        let panel = cx.new(|cx| {
            let mut panel = Panel::new(books.kit.clone(), check, league, cx);
            if let Some(m) = market { panel = panel.with_market(m) }
            if panel.searches_itself() { panel.search(false, false, cx) }
            panel
        });
        let events = cx.subscribe(&panel, |this: &mut Overlay, _, e, cx| match e { PanelEvent::Close => this.shut(cx) });
        let fade = DUE.saturating_sub(pressed.elapsed()).clamp(FADE.0, FADE.1);
        // On the item's side of the screen, beside the game's own panel.
        let right = at.0 > self.rect.x + self.rect.w / 2;
        self.count += 1;
        self.open = Some(Open { panel, right, fade: Some(fade), _events: events });
        let built = pressed.elapsed();
        if self.log {
            window.on_next_frame(move |_, _| println!("check: copied {:.1} ms, built {:.1} ms, first frame {:.1} ms, shown {:.1} ms",
                ms(copied), ms(built), ms(pressed.elapsed()), ms(pressed.elapsed() + fade)));
        }
        platform::send(Cmd::Show(true));
        if focus { platform::send(Cmd::OpenOverlay) } else {
            platform::send(Cmd::Track { from: at, area: self.area(right), close_px: 40. * self.scale as f64, hold: Hold::Ctrl });
        }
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

    fn close(&mut self, cx: &mut Context<Self>) {
        if self.open.take().is_none() { return }
        self.used = false;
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

fn ms(d: Duration) -> f64 { d.as_secs_f64() * 1000. }

impl Render for Overlay {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let gap = self.gap();
        div().id("overlay").key_context("Overlay").size_full().on_action(cx.listener(|this, _: &Escape, _, cx| this.shut(cx)))
            .children(self.open.as_ref().map(|o| {
                let place = div().absolute().top_0().bottom_0().w(px(woke_panel::WIDTH)).when(o.right, |d| d.right(px(gap))).when(!o.right, |d| d.left(px(gap)))
                    .child(o.panel.clone());
                let Some(fade) = o.fade else { return place.into_any_element() };
                place.with_animation(("fade", self.count), Animation::new(fade).with_easing(ease_out_quint()), |d, t| d.opacity(t)).into_any_element()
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
        }, move |_, cx| cx.new(|_| Overlay {
            books: None, market: None, offline, league: "Standard".into(), rect: Rect { x: 0, y: 0, w: 1920, h: 1200 }, scale: 1., used: false, open: None, count: 0, log,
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
