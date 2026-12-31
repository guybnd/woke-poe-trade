//! The start of the app: what is read first, and the window over the game.
use super::*;

/// Above where any other note stands.
/// The internet, or a test's saved answers.
pub(super) fn internet(offline: bool) -> Option<Arc<dyn Transport>> {
    if offline { return None }
    crate::web::connection().ok()
}
/// Fonts, art, and where item pictures come from.
pub fn start(offline: bool, cx: &mut App) {
    woke_ui::init(&paths::assets(), cx);
    let http = internet(offline);
    let pictures = Pictures { dir: paths::kept().join("pictures"), http };
    woke_ui::art::set_fetch(move |url| pictures.get(url));
}
/// One file for both games, as today's.
pub(super) fn open_settings(host: &Host, game: Game) -> Settings {
    let mut s = Settings::new(settings_game(game), host.start_settings());
    s.reader = host.reader();
    s.migrate_dock();
    s
}
pub fn run(args: &[String]) {
    let after = |flag: &str| args.iter().position(|a| a == flag).and_then(|i| args.get(i + 1)).cloned();
    let log = args.iter().any(|a| a == "--log");
    let offline = args.iter().any(|a| a == "--offline");
    // Hotkeys for this run only, for tests: "--key price-check.wokePinKey=Ctrl + P".
    let set: Vec<(String, String, String)> = args.iter().enumerate().filter(|(_, a)| *a == "--key").filter_map(|(i, _)| {
        let (at, key) = args.get(i + 1)?.split_once('=')?;
        let (kind, prop) = at.split_once('.')?;
        Some((kind.into(), prop.into(), key.into()))
    }).collect();
    // A stand-in window's title, for tests.
    // `--title` ending in 2 is PoE 2's stand-in; "Woke 1|Woke 2" waits for either, as in play.
    let flag = |f: &str| args.iter().any(|a| a == f);
    // Setup opens by itself the first time, but not in a test.
    let (setup, test) = (flag("--setup"), offline || flag("--title") || flag("--no-setup"));
    let stand_in = after("--title");
    let listen: Vec<String> = args.iter().filter(|a| a.starts_with("--listen")).cloned().collect();
    let rigged = stand_in.is_some() && flag("--rig");
    // A run of the test script: over a stand-in by its title, or as a player starts it with `--test`.
    let told = stand_in.is_some() || flag(woke_home::TEST);
    let quits = told && !rigged && flag("--quits");
    if log && told { woke_ui::places::on() }
    gpui_platform::application().run(move |cx| {
        let _starting = crate::faults::Starting;
        crate::memory::step("the drawing library");
        start(offline, cx);
        crate::memory::step("fonts");
        cx.bind_keys([KeyBinding::new("escape", Escape, Some("Overlay")), KeyBinding::new("shift-escape", Escape, Some("Overlay")), KeyBinding::new("ctrl-w", Escape, Some("Overlay"))]);
        let (tx, mut heard) = mpsc::unbounded();
        let (word, mut words) = mpsc::unbounded();
        // A test over a stand-in quits it as the menu by the clock does, which a test hasn't got.
        if quits {
            let word = word.clone();
            woke_base::spawn("words typed in", move || for l in std::io::stdin().lines().map_while(Result::ok) { if l == "quit" && word.unbounded_send(Word::Quit).is_err() { return } });
        }
        if !test { crate::tray::start(word.clone()) }
        let tips = word.clone();
        hotkey::set_reader(platform::key_now);
        woke_ui::tips::heard_by(move || { let _ = tips.unbounded_send(Word::Tips); });
        let host = Host::new(word.clone(), !test, offline);
        #[cfg(any(feature = "test-build", feature = "wine-build"))]
        crate::made_up::listen(host.clone());
        crate::memory::step("the host of the pages");
        if !listen.is_empty() { let host = host.clone(); woke_base::spawn("page listener", move || host.listen(&listen)); }
        if !test { crate::admin::start(host.setup.clone(), word) }
        host.with_looks(|l| looks::first(l, cx));
        checks::keep_tip_days();
        let span = checks::first_span(|| host.setup.page_storage());
        let (first, sight, titled) = (host.clone(), host.clone(), stand_in.is_some());
        let own_title = host.setup.settings()["windowTitle"].as_str().unwrap_or("").to_string();
        let looked_for = own_title.clone();
        let opening = cx.open_window(WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds(point(px(0.), px(0.)), size(px(1280.), px(800.))))),
            titlebar: None, focus: false, show: false, kind: WindowKind::PopUp, is_movable: false,
            window_background: WindowBackgroundAppearance::Transparent, ..Default::default()
        }, move |window, cx| cx.new(|cx| {
            let mut settings = open_settings(&host, Game::Poe1);
            let windows = cx.new(|_| {
                let mut all = woke_window::Windows::new(false);
                crate::features::windows(&host, &mut all);
                woke_settings::opens::draws([all.kinds(), crate::features::NO_WINDOW.to_vec()].concat(), all.alone_kinds());
                all
            });
            // What was left open is there again with the overlay, never with a price check. What goes with the overlay went with it.
            let left = windows.read(cx);
            settings.start_open(|w| w["wmType"].as_str().is_some_and(|k| match opens(k) { Opens::Native => !left.alone_kinds().contains(&k) && !left.goes(w), Opens::Filter => true, _ => false }));
            for (kind, prop, key) in &set { if let Some(w) = settings.widget_mut(kind) { w[prop] = match key.as_str() { "" => serde_json::Value::Null, "true" => true.into(), key => key.into() } } }
            let first_place = settings.widget("price-check")["wokeWindow"].clone();
            let settings: Shared = Rc::new(std::cell::RefCell::new(settings));
            let dock = cx.new(|cx| Dock::new(settings.clone(), window, cx));
            let _dock = [
                cx.subscribe_in(&dock, window, |this: &mut Overlay, _, e: &DockEvent, w, cx| this.docked(e, w, cx)),
                // A box that had the keyboard is gone: Escape and the overlay's key still work.
                cx.on_focus_lost(window, |this: &mut Overlay, w, cx| { let to = this.front_focus(cx).unwrap_or_else(|| this.keys.clone()); w.focus(&to, cx) }),
            ];
            let play = play::new(settings.clone(), log && told, &host.features, || host.setup.page_storage(), window, cx);
            let pinned = host.with_looks(looks::pinned);
            play.icons.update(cx, |p, cx| p.pin_scale(pinned, cx));
            let kept = kept::new(cx);
            let search = search::new(window, cx);
            let marks = marks::new(host.clone(), settings.clone(), window, cx);
            let carried = carried::new(&host, settings.clone(), &marks.over, cx);
            let web = cx.new(Web::new);
            let _web = cx.subscribe(&web, |this: &mut Overlay, _, e: &WebEvent, cx| match e {
                WebEvent::SignIn(how) => this.signed_in(*how, cx),
                WebEvent::Note(words) => { this.say(words.to_string()); this.note_when_free(words, cx) }
                WebEvent::SignedOut => this.tools.read(cx).signed_out(),
                WebEvent::Log(line) => this.say(line.clone()),
            });
            let tools = cx.new(|cx| Tools::new(settings.clone(), host.clone(), cx));
            Overlay::join_sites(&tools, cx);
            crate::features::sites(&host.features, cx);
            let _tools = cx.subscribe_in(&tools, window, |this: &mut Overlay, _, e: &ToolsEvent, w, cx| this.tool_said(e, w, cx));
            let _windows = cx.subscribe(&windows, |this: &mut Overlay, _, e, cx| this.window_told(e, cx));
            let me = cx.weak_entity();
            let _own_key = hotkey::goes_ahead(move |k, cx| me.upgrade().is_some_and(|o| o.read(cx).is_own_key(k)), window, cx);
            Overlay {
                // One a line: every feature adds its own here.
                host,
                hosted: None,
                scans_on: None,
                found: false,
                titled,
                own_title,
                greeting: false,
                tools,
                _tools,
                _windows,
                _own_key,
                web,
                _web,
                signing_in: None,
                text: String::new(),
                place: place::saved_place(&first_place),
                drag: None,
                drawn: Rc::default(), beside_drawn: Rc::default(),
                leagues: None,
                leagues_read: false,
                leagues_seen: vec![],
                asking: false,
                reading: None,
                settings,
                trial: !set.is_empty(),
                dock,
                _dock,
                marks, carried,
                hidden: false,
                holding: Default::default(),
                play, kept,
                rig: rigged.then(rig::new),
                span,
                lost: LostLines::default(),
                keys: cx.focus_handle(),
                pinned: false,
                peek: false,
                told_keys: Default::default(),
                leaves: false, fades: None, covered: false, stays: false, in_game: false,
                boxed: false,
                lent: false,
                hovered: false,
                check_menu: None,
                rest: Default::default(),
                active: false,
                last: None,
                carded: None, past: None, outline: None,
                grows_from: None,
                folds: Arc::new(Folds::open(&paths::kept())),
                item: None,
                win: None,
                books: None,
                market: None,
                prices: [None, None],
                offline,
                played: Played::new(woke_settings::Game::Poe1, "Standard"),
                rect: Rect { x: 0, y: 0, w: 1920, h: 1200 },
                scale: 1.,
                used: false,
                open: None,
                game: Game::Poe1,
                windows,
                layers: Default::default(), sites_at: Default::default(),
                loot: None,
                undo: None,
                left: (0, None),
                typed: Default::default(),
                ties: Default::default(),
                health: Default::default(),
                search,
                loot_up: None, loot_left: true,
                loot_place: loot_window::saved_place(), steps_drawn: Rc::default(), filter_step: 0,
                loot_rest: None,
                stuck: None,
                unused: None,
                windows_used: Cell::default(),
                mouse_again: None,
                clusters: None,
                filter: None,
                areas: vec![],
                moved: false,
                rule: None,
                judged: None,
                reprice: None,
                flash: None,
                pricing: None,
                newer: None,
                leaving: Leaving::default(),
                loads: 0,
                notices: Default::default(),
                count: 0,
                log,
            }
        }));
        cx.spawn(async move |cx| {
            let starting = crate::faults::Starting;
            let win = opening.await.expect("overlay window");
            let handle = win.update(cx, |_, w, _| match HasWindowHandle::window_handle(w).map(|h| h.as_raw()) {
                Ok(RawWindowHandle::Win32(h)) => h.hwnd.get(),
                _ => 0,
            }).unwrap_or(0);
            let titles = stand_in.map_or_else(|| { let prefs = first.setup.prefs(); woke_setup::game::titles(&looked_for, prefs.game, prefs.last_game) }, |t| t.split('|').map(str::to_owned).collect());
            gpui::slow::tell(|line| platform::log(line));
            if let Some(card) = gpui_renderer_d3d11::card() { crate::faults::note(&format!("drawn by {card}")) }
            platform::start(titles, move |e| {
                // The item's picture is kept before anything is drawn over it.
                match (&e, sight.sight()) {
                    (Event::ItemText { text, at, .. }, Some(s)) => s.copied(text, *at),
                    (Event::ItemFailed { .. }, Some(s)) => s.copy_failed(),
                    _ => {}
                }
                let _ = tx.unbounded_send(e);
            });
            crate::performance::mark("overlay window created");
            crate::memory::step("the overlay's window");
            platform::calm(handle);
            platform::send(Cmd::Overlay(handle));
            let _ = win.update(cx, |this, w, cx| { this.apply_settings(cx); w.on_next_frame(|_, _| crate::memory::step("the overlay's first frame")) });
            crate::memory::step("the settings");
            crate::performance::mark("hotkeys ready");
            drop(starting);
            // To the starter: a new version that never gets here is left again.
            woke_install::guard::ready();
            // One that runs is found well before this.
            cx.spawn(async move |cx| {
                cx.background_executor().timer(FINDS).await;
                let _ = win.update(cx, |this, _, cx| this.before_game(cx));
            }).detach();
            cx.background_spawn(async move { if setup || !test && first.setup.wants_setup(false) { first.setup.open_setup() } }).detach();
            let told = win;
            cx.spawn(async move |cx| while let Some(w) = words.next().await {
                if told.update(cx, |this, _, cx| this.told(w, cx)).is_err() { break }
            }).detach();
            if rigged {
                let mut lines = rig::listen();
                cx.spawn(async move |cx| while let Some(l) = lines.next().await {
                    if told.update(cx, |this, w, cx| this.rig_told(&l, w, cx)).is_err() { break }
                }).detach();
            }
            while let Some(e) = heard.next().await {
                if win.update(cx, |this, w, cx| this.heard(e, w, cx)).is_err() { break }
            }
        }).detach();
    });
}

