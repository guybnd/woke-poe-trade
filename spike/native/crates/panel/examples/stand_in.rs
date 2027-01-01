//! The price check for tools/test on a PC without Windows: `stand_in <poe1|poe2> <settings.json> <kept folder> <shots folder>`.
//! It hears the lines `press.exe ... drive` hears and says where its things are
//! as the app does, so that parts/price-check.mjs can be tried here first. What
//! the app itself adds (hotkeys in a game, the window's place, what is kept after
//! a restart) isn't in it, nor the tools' page. Its answers are the app's own saved ones, crates/net/src/saved.rs.
#[cfg(not(target_os = "linux"))]
fn main() { println!("On Windows the app itself is tried.") }
#[cfg(target_os = "linux")]
fn main() { linux::main() }

#[cfg(target_os = "linux")]
#[path = "../../pages/src/docs.rs"]
mod docs;
#[cfg(target_os = "linux")]
mod linux {
    use gpui::prelude::FluentBuilder as _;
    use gpui::*;
    use std::cell::RefCell;
    use std::path::{Path, PathBuf};
    use std::rc::Rc;
    use std::sync::Arc;
    use std::time::{Duration, Instant};
    use woke_choices::{Choices, Ticks};
    use woke_core::{Game, GameData, Namespace, ParsedItem, parse};
    use woke_net::prices::{history::History, store::Prices, trust::CardChances, unid::UnidPrices};
    use woke_net::saved::Saved;
    use woke_net::trade::leagues::Leagues;
    use woke_net::{Client, ClientOptions};
    use woke_panel::ninja::{About, InstantCard, NinjaEvent, Span};
    use woke_panel::related::{Folds, Side, SideEvent};
    use woke_panel::{Escape, Kit, Market, Panel, PanelEvent, Sources};
    use woke_price::filters::{Check, create_presets};
    use woke_price::actions::Tiers;
    use woke_price::tables::Tables;
    use woke_ui::kept::KeptTips;

    /// In its own pixels; real ones are twice as many.
    const SCREEN: (f32, f32) = (1600., 900.);

    enum Shown { Window(Entity<Panel>, Option<Entity<Side>>), Card(Entity<InstantCard>, Entity<Side>) }
    /// The menu's ways out of the check only say that they were taken.
    struct Menu;
    thread_local! { static WATCHED: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(vec![]) } }
    impl woke_panel::ties::MenuTies for Menu {
        fn stash(&self, name: &str) { println!("  app: stash search: {name}") }
        fn search_keys(&self) -> Option<String> { Some("Ctrl + Space".into()) }
        fn search(&self, name: &str, _: &mut App) { println!("  app: search: {name}") }
        fn wiki(&self, plate: &str, _: &mut App) { println!("  app: wiki: {}", plate.replace('\n', " / ")) }
        fn watched(&self, _: &str, name: &str, _: &str) -> Option<bool> { Some(WATCHED.with_borrow(|w| w.iter().any(|n| n == name))) }
        fn menu_hint(&self) -> bool { true }
        fn menu_known(&self, _: &mut App) {}
        fn watch(&self, _: &str, name: &str, _: &str, on: bool, _: &mut App) -> woke_panel::ties::Undo {
            let was = WATCHED.with_borrow(Vec::clone);
            WATCHED.with_borrow_mut(|w| { w.retain(|n| n != name); if on { w.push(name.into()) } });
            Rc::new(move |_| WATCHED.set(was.clone()))
        }
        fn check(&self, _: woke_core::ParsedItem, _: Option<String>, _: gpui::Point<gpui::Pixels>, _: &mut App) {}
        fn trade(&self, _: &str, _: &mut App) {}
        fn lookup(&self, what: &'static str, name: &str, _: &mut App) { println!("  app: {what}: {name}") }
    }
    type Ask = Arc<dyn Fn(&str, &serde_json::Value) -> Option<serde_json::Value> + Send + Sync>;
    /// What the app's other parts keep in its folder, from their own files, without the site.
    fn files(kept: PathBuf, poe2: bool) -> Ask {
        let stores = woke_background::Background::new(kept.clone(), if poe2 { woke_background::Game::Poe2 } else { woke_background::Game::Poe1 }, Arc::new(|_: &str, _: serde_json::Value| ()));
        Arc::new(move |op, args| match op {
            "stash-cache" | "poe2-stash" => {
                let dir = kept.join(if poe2 { "woke-personal-poe2/poe2-stash" } else { "woke-personal/stash" });
                serde_json::from_slice(&std::fs::read(dir.join(format!("{}.json", args["league"].as_str()?))).ok()?).ok()
            }
            "trade-history" => Some(serde_json::json!({ "sales": [] })),
            _ => crate::docs::answer(&kept, op, args).or_else(|| stores.answer(op, args))?.ok(),
        })
    }
    struct Stand {
        kit: Arc<Kit>, market: Market, sources: Sources, league: String, leagues: Leagues, settings: Rc<RefCell<serde_json::Value>>,
        shown: Option<Shown>, last: RefCell<Option<(String, Option<String>)>>, right: bool, at: Point<Pixels>, text: String, asked: Instant, pinned: bool, /** The window has the keyboard, not the game. */ active: bool, files: Ask, tips: Entity<KeptTips>, keys: FocusHandle, heard: Vec<Subscription>, folds: Arc<Folds>,
    }
    impl Stand {
        fn make(&self, item: ParsedItem) -> Result<Check, String> {
            let item = Arc::new(item);
            // The same item as last time keeps the currency picked for it.
            let last = self.last.borrow().clone().filter(|l| l.0 == item.info.ref_name).map(|l| l.1);
            let mut presets = create_presets(&self.kit.data, &self.kit.tables, &item, &self.kit.player().options(&self.league, last)).map_err(|e| e.to_string())?;
            for p in presets.presets.iter_mut().filter(|p| p.id != "filters.preset_bulk") { self.kit.choices.apply(&mut p.stats) }
            Ok(Check { item, presets })
        }
        fn about(&self, item: &Arc<ParsedItem>) -> About {
            About { item: item.clone(), data: self.kit.data.clone(), market: self.market.clone(), league: self.league.clone(), unit: self.kit.unit(), league_start: None, chances: self.sources.chances.clone(), own: Default::default(), unid: None }
        }
        fn close(&mut self, cx: &mut Context<Self>) {
            if let Some(Shown::Window(p, _)) = &self.shown { let p = p.read(cx); *self.last.borrow_mut() = Some((p.item().info.ref_name.clone(), p.currency())) }
            (self.shown, self.pinned, self.active) = (None, false, false);
            self.heard.clear();
            self.tips.update(cx, |t, cx| t.opened(false, cx));
            cx.notify();
        }
        fn check(&mut self, text: String, at: Point<Pixels>, live: bool, w: &mut Window, cx: &mut Context<Self>) {
            self.close(cx);
            println!("  app: check: copied 0.1 ms, built 0.1 ms");
            (self.at, self.right, self.text) = (at, f32::from(at.x) > SCREEN.0 / 2., text.clone());
            let made = match parse(&self.kit.data, &text).map_err(|e| e.as_str().to_string()).and_then(|i| self.make(i)) { Ok(c) => c, Err(e) => return println!("  app: not priced: {e}") };
            let about = self.about(&made.item);
            let card = made.item.info.namespace == Namespace::DivinationCard;
            if !live && self.kit.player().ninja_card && InstantCard::answers(&about) && (card || about.found().is_some()) {
                w.focus(&self.keys, cx);
                let (folds, one) = (self.folds.clone(), about.clone());
                let side = cx.new(|cx| Side::new(one, folds, true, cx));
                let it = cx.new(|cx| { let mut c = InstantCard::new(about, Span::Week); c.load(cx); let ask = self.files.clone(); c.read_saved(Arc::new(move |args| ask("market-series", &args)), cx); c });
                self.heard.push(cx.subscribe_in(&it, w, |this, _, e: &NinjaEvent, w, cx| match e {
                    NinjaEvent::Search => { let (t, at) = (this.text.clone(), this.at); this.check(t, at, true, w, cx) }
                    NinjaEvent::ItemMenu { name, at, units } => if let Some(Shown::Card(_, side)) = &this.shown { side.clone().update(cx, |s, cx| s.menu_of(name, *at, *units, cx)) },
                    _ => {}
                }));
                self.hear_side(&side, w, cx);
                self.asked = Instant::now();
                self.shown = Some(Shown::Card(it, side));
            } else { self.window(made, w, cx) }
            self.active = self.shown.is_some();
            self.tips.update(cx, |t, cx| t.opened(true, cx));
        }
        fn window(&mut self, made: Check, w: &mut Window, cx: &mut Context<Self>) {
            self.heard.clear();
            w.focus(&self.keys, cx);
            let (kit, league, market, sources) = (self.kit.clone(), self.league.clone(), self.market.clone(), self.sources.clone());
            let settings = self.settings.clone();
            let searches: woke_panel::Searches = Rc::new(move |edit, _| {
                let mut s = settings.borrow_mut();
                if let Some(w) = s["widgets"].as_array_mut().and_then(|l| l.iter_mut().find(|w| w["wmType"] == "woke-trade-searches")) { edit(w); }
            });
            let left = if self.right { SCREEN.0 - 554. - woke_panel::WIDTH } else { 554. };
            let ask = self.files.clone();
            let saved: woke_panel::SavedPrices = Arc::new(move |args| ask("market-series", &args));
            let ask = self.files.clone();
            let shelf: woke_panel::docs::Shelf = Arc::new(move |op, args| ask(op, &args));
            let settings = self.settings.clone();
            let magic: woke_panel::KeepMagicBase = Rc::new(move |choice, groups, _| { woke_choices::keep_magic_base(&mut settings.borrow_mut(), choice, groups); });
            let panel = cx.new(|cx| {
                let mut p = Panel::new(kit, made, league, cx).with_unid(cx).with_saved(saved).with_docs(shelf, true).with_magic_base(magic).with_market(market).with_prices(sources, cx).with_searches(searches, cx);
                p.stays_open(true);
                p.frame.tall = Some(SCREEN.1 - 16.);
                p.frame.at.set(bounds(point(px(left), px(8.)), size(px(woke_panel::WIDTH), px(0.))));
                p.begin(cx);
                p
            });
            let about = self.about(panel.read(cx).item());
            let folds = self.folds.clone();
            let side = cx.new(|cx| Side::new(about, folds, false, cx));
            self.heard.push(cx.subscribe_in(&panel, w, |this, p, e: &PanelEvent, w, cx| match e {
                PanelEvent::Close => this.close(cx),
                PanelEvent::Pin => { this.pinned = !this.pinned; let on = this.pinned; p.update(cx, |p, cx| p.set_pinned(on, cx)) }
                PanelEvent::Check(i) => this.related(i, w, cx),
                PanelEvent::League(id) => {
                    this.leagues.saved.league_id = Some(id.clone());
                    this.league = this.leagues.selected().unwrap_or(id).to_string();
                    println!("  app: league: {}", this.league);
                    let again = (**p.read(cx).item()).clone();
                    if let Ok(c) = this.make(again) { this.window(c, w, cx) }
                }
                PanelEvent::Chat { text } => println!("  app: Whispered {text}"),
                PanelEvent::Unit(u) => this.kit.set_unit(*u),
                _ => println!("  app: another of the window's events"),
            }));
            self.hear_side(&side, w, cx);
            self.shown = Some(Shown::Window(panel, Some(side)));
            cx.notify();
        }
        fn related(&mut self, item: &ParsedItem, w: &mut Window, cx: &mut Context<Self>) {
            match self.make(item.clone()) { Ok(c) => self.window(c, w, cx), Err(e) => println!("  app: not priced: {e}") }
        }
        fn hear_side(&mut self, side: &Entity<Side>, w: &mut Window, cx: &mut Context<Self>) {
            self.heard.push(cx.subscribe_in(side, w, |this, _, e: &SideEvent, w, cx| match e { SideEvent::Check(i) => this.related(i, w, cx), SideEvent::Laid => cx.notify(),
                SideEvent::Unit(u) => {
                    this.kit.set_unit(*u);
                    match &this.shown {
                        Some(Shown::Card(c, s)) => { let (c, s) = (c.clone(), s.clone()); c.update(cx, |c, cx| c.set_unit(*u, cx)); s.update(cx, |s, cx| s.set_unit(*u, cx)); }
                        Some(Shown::Window(p, _)) => p.clone().update(cx, |p, cx| p.pick_unit(*u, cx)),
                        None => {}
                    }
                }
                SideEvent::Say(words, undo) => match &this.shown {
                    Some(Shown::Window(p, _)) => p.clone().update(cx, |p, cx| p.say_with(words.clone(), undo.clone(), cx)),
                    Some(Shown::Card(_, s)) => s.clone().update(cx, |s, cx| s.say(words.clone(), undo.clone(), cx)),
                    None => {}
                },
                _ => {} }));
        }
        fn escape(&mut self, w: &mut Window, cx: &mut Context<Self>) {
            let at = w.mouse_position();
            if self.tips.update(cx, |t, cx| t.escape(at, cx)) { return }
            if let Some(Shown::Window(p, _)) = &self.shown && p.clone().update(cx, |p, cx| p.back_out(w, cx)) { return }
            let side = match &self.shown { Some(Shown::Window(_, s)) => s.clone(), Some(Shown::Card(_, s)) => Some(s.clone()), None => None };
            if side.is_some_and(|s| s.update(cx, |s, cx| s.shut_menu(cx))) { return }
            // A pinned one stays, and the game has the keyboard.
            if self.pinned { self.active = false; self.tips.update(cx, |t, cx| t.opened(false, cx)) } else { self.close(cx) }
        }
    }
    impl Render for Stand {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div().id("overlay").track_focus(&self.keys).key_context("Overlay").size_full().bg(rgb(0x30363c)).text_color(woke_ui::theme::FG).font_family("Inter")
                .on_action(cx.listener(|this, _: &Escape, w, cx| this.escape(w, cx)))
                .on_key_down(cx.listener(|this, e: &KeyDownEvent, w, cx| {
                    if e.is_held || e.keystroke.modifiers.modified() { return }
                    match (&this.shown, e.keystroke.key.as_str()) {
                        (Some(Shown::Card(..)), "space" | "enter") => { let (t, at) = (this.text.clone(), this.at); this.check(t, at, true, w, cx) }
                        (Some(Shown::Window(p, _)), "enter") => p.clone().update(cx, |p, cx| if p.can_search() { p.submit(cx) }),
                        _ => {}
                    }
                }))
                .child(div().id("ground").absolute().top_0().left_0().size_full().when(self.shown.is_some(), |d| d.on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| if !this.pinned { this.close(cx) }))))
                .children(self.shown.as_ref().map(|s| match s {
                    Shown::Window(p, side) => {
                        let left = if self.right { SCREEN.0 - 554. - woke_panel::WIDTH } else { 554. };
                        let beside = if self.right { left - woke_panel::related::SIDE_WIDTH } else { left + woke_panel::WIDTH };
                        div().absolute().size_full().child(div().absolute().occlude().left(px(left)).top(px(8.)).w(px(woke_panel::WIDTH)).child(p.clone()))
                            .children(side.clone().map(|s| div().absolute().occlude().left(px(beside)).top(px(8.)).w(px(woke_panel::related::SIDE_WIDTH)).child(s)))
                    }
                    Shown::Card(c, side) => div().absolute().size_full().child(div().absolute().occlude().left(px(500.)).top(px(100.)).child(c.clone())).child(div().absolute().occlude().left(px(100.)).top(px(100.)).child(side.clone())),
                }))
                .children(self.tips.read(cx).busy().then(|| div().absolute().top_0().left_0().size_full().child(self.tips.clone())))
                .children(woke_ui::places::told())
        }
    }

    fn event(w: &mut Window, cx: &mut App, e: impl InputEvent) { w.dispatch_event(e.to_platform_input(), cx); }
    fn drawn(w: &mut Window, cx: &mut App) { w.refresh(); w.draw(cx).clear(cx) }
    /// One line of the test. The answer is what is told after "did <word>".
    fn act(line: &str, held: &mut Modifiers, item: &mut String, shots: &Path, stand: &Entity<Stand>, w: &mut Window, cx: &mut App) -> Vec<Late> {
        let (word, rest) = line.split_once(' ').unwrap_or((line, ""));
        let n: Vec<f32> = rest.split(' ').filter_map(|v| v.parse().ok()).collect();
        let real = |i: usize| point(px(n[i] / w.scale_factor()), px(n[i + 1] / w.scale_factor()));
        let mods = *held;
        let go = |to, pressed| Late::Move(to, pressed);
        match word {
            "move" => vec![go(real(0), false)],
            "click" => vec![go(real(0), false), Late::Down(MouseButton::Left), Late::Up(MouseButton::Left)],
            "right" => vec![go(real(0), false), Late::Down(MouseButton::Right), Late::Up(MouseButton::Right)],
            "drag" => { let (a, b) = (real(0), real(2)); [go(a, false), Late::Down(MouseButton::Left)].into_iter().chain((1..=10).map(|i| go(a + (b - a) * (i as f32 / 10.), true))).chain([Late::Up(MouseButton::Left)]).collect() }
            "wheel" => { let position = w.mouse_position(); event(w, cx, ScrollEvent { position, delta: ScrollDelta::Lines(point(0., n[0] / 40.)), modifiers: mods, touch_phase: TouchPhase::Moved, ..Default::default() }); vec![] }
            "down" | "up" => {
                let on = word == "down";
                match rest { "Alt" => held.alt = on, "Ctrl" => held.control = on, "Shift" => held.shift = on, _ => {} }
                event(w, cx, ModifiersChangedEvent { modifiers: *held, capslock: Capslock { on: false } });
                let alt = held.alt;
                stand.update(cx, |s, cx| s.tips.update(cx, |t, cx| t.alt(alt, cx)));
                vec![]
            }
            "key" => {
                let mut keys: Vec<&str> = rest.split('+').map(str::trim).collect();
                let last = keys.pop().unwrap_or("");
                match rest {
                    "Ctrl+Alt+D" | "Ctrl+D" => { let (text, at) = (item.clone(), w.mouse_position()); stand.update(cx, |s, cx| { let live = matches!(s.shown, Some(Shown::Card(..))) && s.text == text; s.check(text, at, live, w, cx) }) }
                    "Ctrl+P" => stand.update(cx, |s, cx| if let Some(Shown::Window(p, _)) = &s.shown { let p = p.clone(); s.pinned = !s.pinned; let on = s.pinned; p.update(cx, |p, cx| p.set_pinned(on, cx)); if !on && !s.active { s.close(cx) } }),
                    "Shift+Space" => stand.update(cx, |s, cx| s.close(cx)),
                    _ => {
                        let named = match last { "Back" => "backspace".into(), k => k.to_lowercase() };
                        w.dispatch_keystroke(Keystroke { modifiers: Modifiers { control: keys.contains(&"Ctrl"), shift: keys.contains(&"Shift"), alt: keys.contains(&"Alt"), ..Default::default() }, key_char: (named.len() == 1 && keys.is_empty()).then(|| named.clone()), key: named }, cx);
                    }
                }
                vec![]
            }
            "type" => { for c in rest.chars() { w.dispatch_keystroke(Keystroke { modifiers: Default::default(), key: if c == ' ' { "space".into() } else { c.to_lowercase().to_string() }, key_char: Some(c.to_string()) }, cx); } vec![] }
            "item" => { *item = std::fs::read_to_string(rest).unwrap_or_default().replace("\r\n", "\n"); vec![] }
            "shot" => { drawn(w, cx); let file = shots.join(format!("{rest}.png")); vec![Late::Say(match w.render_to_image() { Ok(i) if i.save(&file).is_ok() => "0 0".into(), _ => "none".into() })] }
            "front" => vec![Late::Say((!stand.read(cx).active).to_string())],
            // Its settings are written as they change: closing it does the rest.
            "end" => vec![Late::Say("true".into())],
            "got" | "sound" | "memory" => vec![],
            _ => vec![Late::Say("?".into())],
        }
    }
    enum Late { Move(Point<Pixels>, bool), Down(MouseButton), Up(MouseButton), Say(String) }

    pub fn main() {
        let args: Vec<String> = std::env::args().collect();
        let (poe2, kept, shots) = (args[1] == "poe2", PathBuf::from(&args[3]), PathBuf::from(&args[4]));
        let settings: serde_json::Value = serde_json::from_slice(&std::fs::read(&args[2]).expect("the settings")).unwrap();
        let env = |n: &str| PathBuf::from(std::env::var_os(n).unwrap_or_else(|| panic!("{n} isn't set")));
        let (public, assets, game) = (env("WOKE_NATIVE_DATA"), env("WOKE_NATIVE_ASSETS"), if poe2 { Game::Poe2 } else { Game::Poe1 });
        let icons = public.join("../../testing/fixtures/icons");
        woke_ui::art::set_fetch(move |url| std::fs::read(icons.join(url.split_once("poecdn.com/")?.1)).ok());
        woke_panel::item_tip::set_data_root(public.clone());
        woke_ui::places::on();
        let (tell, lines) = std::sync::mpsc::channel::<String>();
        std::thread::spawn(move || for l in std::io::stdin().lines().map_while(Result::ok) { let _ = tell.send(l); });

        let text = Arc::new(gpui_renderer_wgpu::CosmicTextSystem::new("IBM Plex Sans"));
        let mut cx = HeadlessAppContext::with_platform(text, Arc::new(()), gpui_platform::current_headless_renderer);
        cx.allow_parking();
        let (window, stand) = cx.update(|cx| {
            woke_ui::init(&assets, cx);
            cx.bind_keys([KeyBinding::new("escape", Escape, Some("Overlay")), KeyBinding::new("ctrl-w", Escape, Some("Overlay"))]);
            let files = public.join("data");
            let kit = Arc::new(Kit::new(Arc::new(GameData::load(&public, game).unwrap()), Tables::load(&files, game).unwrap(), &files, &kept));
            let _ = kit.tiers.set(Tiers::load(&files, game).unwrap());
            kit.read_unid_rules();
            kit.set_player(Choices::read(&settings, poe2));
            kit.choices.know(Ticks::read(&settings));
            let client = Client::with(ClientOptions { poe2, ..Default::default() }, Box::new(Saved::wanted().expect("WOKE_SAVED_WEB")), Box::new(woke_net::client::SystemClock::default()));
            let mut leagues = Leagues::new(poe2, woke_choices::league(&settings, poe2));
            let answer = client.leagues().wait();
            leagues.loaded(answer, client.now(), 0.);
            let league = leagues.selected().unwrap_or("Standard").to_string();
            println!("  app: league: {league}");
            let prices = Prices::new(&client, kept.clone(), files, || {});
            prices.play(&woke_settings::played::Played::new(if poe2 { woke_settings::Game::Poe2 } else { woke_settings::Game::Poe1 }, leagues.popular().unwrap_or_default()));
            prices.want();
            for _ in 0..200 { if !prices.book().is_empty() && !prices.is_loading() { break } std::thread::sleep(Duration::from_millis(20)) }
            let weights = include_str!("../../../../../renderer/src/web/woke/stacked-decks/pl-weights.json");
            let sources = Sources { history: History::new(&client, &kept), unid: Arc::new(UnidPrices::new(&client, kept.clone(), || {})), chances: CardChances::read(weights).ok().map(Arc::new), league_start: None, leagues: leagues.list.iter().map(|l| l.id.clone()).collect::<Vec<_>>().into() };
            let market = Market { client, prices: Arc::new(prices) };
            let f = self::files(kept.clone(), poe2);
            cx.set_global(woke_panel::ties::Ties { market: Some(market.clone()), sources: Some(sources.clone()), kit: Some(kit.clone()), menu: Some(Rc::new(Menu)), stash: Some(Arc::new(woke_panel::ties::Stash::new({ let f = f.clone(); move |l| f(if poe2 { "poe2-stash" } else { "stash-cache" }, &serde_json::json!({ "league": l })) }))),
                files: Some(f.clone()), bosses: woke_boss_runs::prefs::Prefs::read(settings["widgets"].as_array().and_then(|l| l.iter().find(|w| w["wmType"] == "woke-boss-runs")).unwrap_or(&serde_json::Value::Null), false).into() });
            let tips = KeptTips::host(cx);
            let folds = Arc::new(Folds::open(&kept));
            let stand = cx.new(|cx| Stand { kit, market, sources, league, leagues, settings: Rc::new(RefCell::new(settings)), shown: None, last: RefCell::default(), right: true, at: Default::default(), text: String::new(), asked: Instant::now(), pinned: false, active: false, files: f, tips, keys: cx.focus_handle(), heard: vec![], folds });
            (stand.clone(), stand)
        }).pipe(|(view, stand)| (cx.open_window(size(px(SCREEN.0), px(SCREEN.1)), move |_, _| view).unwrap(), stand));
        let window: AnyWindowHandle = window.into();
        let _ = window.update(&mut cx, |_, w, _| w.activate_window());
        println!("  app: ready");

        let (mut held, mut item, mut late, mut now, mut last, mut busy) = (Modifiers::default(), String::new(), std::collections::VecDeque::new(), Instant::now(), Instant::now(), None::<String>);
        loop {
            cx.run_until_parked();
            cx.advance_clock(std::mem::replace(&mut now, Instant::now()).elapsed());
            cx.run_until_parked();
            if busy.is_none() {
                match lines.try_recv() {
                    Ok(l) if l == "quit" => break,
                    Ok(l) => {
                        late.extend(window.update(&mut cx, |_, w, cx| { drawn(w, cx); act(&l, &mut held, &mut item, &shots, &stand, w, cx) }).unwrap());
                        busy = l.split(' ').next().map(str::to_string);
                    }
                    Err(std::sync::mpsc::TryRecvError::Disconnected) => break,
                    Err(_) => {}
                }
            }
            if let Some(word) = busy.clone() {
                let mut told = String::new();
                match late.pop_front() {
                    None => {}
                    Some(Late::Say(s)) => told = s,
                    Some(l) => { window.update(&mut cx, |_, w, cx| {
                        let position = w.mouse_position();
                        match l {
                            Late::Move(to, pressed) => event(w, cx, MouseMoveEvent { position: to, pressed_button: pressed.then_some(MouseButton::Left), modifiers: held }),
                            Late::Down(button) => event(w, cx, MouseDownEvent { button, position, modifiers: held, click_count: 1, first_mouse: false }),
                            Late::Up(button) => event(w, cx, MouseUpEvent { button, position, modifiers: held, click_count: 1 }),
                            Late::Say(_) => {}
                        }
                        drawn(w, cx);
                    }).unwrap(); }
                }
                if late.is_empty() { println!("did {word} {told}"); busy = None }
            }
            if last.elapsed() > Duration::from_millis(40) { last = Instant::now(); window.update(&mut cx, |_, w, cx| drawn(w, cx)).unwrap() }
            std::thread::sleep(Duration::from_millis(1));
        }
        std::process::exit(0);
    }
    trait Pipe: Sized { fn pipe<T>(self, f: impl FnOnce(Self) -> T) -> T { f(self) } }
    impl<T> Pipe for T {}
}
