//! One game is let go and the other loaded: its data, its prices, its tools. And the end of the app.
use super::*;

impl Overlay {
    /// The app ends, or starts again: only once its browsers are gone, so nobody swaps files under them. The pages' last changes are written first, 2.5 s at most.
    pub(super) fn end(&mut self, again: bool, cx: &mut Context<Self>) {
        platform::send(Cmd::Show(false));
        let host = self.host.clone();
        let written = cx.background_spawn(async move { host.before_quit() });
        cx.spawn(async move |this, cx| {
            written.await;
            // The page's answer came through here.
            let shut = this.update(cx, |this, cx| {
                this.save_settings();
                // However long a slow disk takes. Only one that refuses is given up on.
                this.host.setup.store_flushed();
                if this.host.setup.last_try(Duration::from_secs(1)) == woke_setup::End::Lost {
                    crate::tray::say("Your last settings weren't saved", "The settings file couldn't be written. Look whether the disk is full.");
                }
                crate::tray::end();
                // Its window's end is no fault now, and nobody waits to hear of it.
                this.tools.update(cx, |t, cx| t.shut(cx));
                this.web.update(cx, |w, _| w.close_trade());
                // Most are gone within a second. One left behind would keep the login's folder.
                cx.background_spawn(async { woke_web::end_all(BROWSERS) })
            });
            let Ok(shut) = shut else { return };
            let ended = shut.await;
            if ended > 0 { crate::faults::note(&format!("{ended} browser processes had to be ended")) }
            let _ = this.update(cx, |_, cx| {
                if again { crate::again::start() }
                cx.quit();
            });
        }).detach();
    }
    pub(super) fn load(&mut self, game: Game, window: &mut Window, cx: &mut Context<Self>) {
        let window = Window::window_handle(window);
        self.win = Some(window);
        if self.game != game {
            self.forget_filter(cx);
            self.marks_clear(cx);
            self.kept_clear(cx);
            // Nothing of the other game's is used for this one until its own data is in.
            self.search_away(cx);
            (self.last, self.carded, self.books, self.newer) = (None, None, None, None);
            // Its page is the other game's; a kept one starts again below.
            self.tools.update(cx, |t, cx| t.other_game(cx));
        }
        self.game = game;
        crate::performance::mark(if game == Game::Poe2 { "game poe2" } else { "game poe1" });
        self.settings.borrow_mut().game = settings_game(game);
        self.play.icons.update(cx, |p, cx| p.game(settings_game(game), cx));
        self.health_anew(cx);
        self.apply_settings(cx);
        self.connect(game == Game::Poe2, cx);
        self.read_back(cx);
        self.loads += 1;
        let load = self.loads;
        let books = cx.background_spawn(async move { let start = Instant::now(); (new_data::read(game), ms(start.elapsed())) });
        cx.spawn(async move |this, cx| {
            let (books, took) = books.await;
            // Its game closed meanwhile, or another one is loading.
            let late = move |this: &gpui::WeakEntity<Self>, cx: &mut gpui::AsyncApp| this.update(cx, |this, _| this.loads != load).unwrap_or(true);
            if late(&this, cx) {
                // The tools' page works on with no game. Another load starts it itself.
                let _ = this.update(cx, |this, cx| if !this.found { this.tools.update(cx, |t, cx| t.warm(cx)) });
                return
            }
            let warm = this.update(cx, |this, cx| match books {
                Ok(b) => { this.say(format!("data: read in {took:.1} ms")); crate::memory::step("item data"); this.use_books(b, cx); this.price_dock(cx); let warm = this.warm(game, cx); crate::memory::step("the first check made"); warm }
                Err(e) => { this.say(format!("data: {e}")); false }
            });
            if !warm.unwrap_or(false) {
                let _ = this.update(cx, |this, cx| this.saved_filter(cx));
                return
            }
            let _ = window.update(cx, |_, w, cx| w.draw(cx).clear(cx));
            crate::memory::step("the first check drawn");
            if late(&this, cx) { return }
            let _ = this.update(cx, |this, cx| {
                // A real check may have come first.
                if this.open.as_ref().is_some_and(|o| o.fade.is_none()) { this.open = None }
                this.say("ready".into());
                this.greeting = !this.titled;
                this.tools.update(cx, |t, cx| t.warm(cx));
                // What every tool's window is drawn with, read while nothing goes on, so the first one to open doesn't wait for it.
                cx.spawn(async move |this, cx| {
                    let mut wait = 10;
                    loop {
                        cx.background_executor().timer(Duration::from_secs(wait)).await;
                        if late(&this, cx) { return }
                        if !this.update(cx, |this, _| this.open.is_some() || this.active).unwrap_or(true) { break }
                        wait = 5;
                    }
                    let took = cx.background_spawn(async move { let start = Instant::now(); woke_ui::art::read_ahead(woke_ui::look::art(game == Game::Poe2)); ms(start.elapsed()) }).await;
                    let _ = this.update(cx, |this, _| this.say(format!("a window's pictures: read ahead in {took:.1} ms")));
                }).detach();
                cx.spawn(async move |this, cx| {
                    cx.background_executor().timer(Duration::from_secs(40)).await;
                    while let Some(left) = CALM.checked_sub(platform::since_key()).filter(|t| !t.is_zero()) { cx.background_executor().timer(left).await }
                    // What reading the item data and starting up left behind.
                    let _ = this.update(cx, |this, cx| this.give_back(cx));
                    cx.background_executor().timer(Duration::from_secs(20)).await;
                    let memory = cx.background_spawn(async { crate::memory::weigh_known() }).await;
                    let _ = this.update(cx, |this, _| this.say(format!("memory a minute after launch: {memory}")));
                }).detach();
                cx.notify();
                this.saved_filter(cx);
                this.look_for_data(cx);
                this.look_for_crash(cx);
                if let Some(b) = this.books.clone() {
                    let tiers = cx.background_spawn(async move { b.read_tiers() });
                    cx.spawn(async move |this, cx| if let Err(e) = tiers.await { let _ = this.update(cx, |this, _| this.say(format!("tiers: {e}"))); }).detach();
                }
            });
            let _ = window.update(cx, |_, w, cx| this.update(cx, |this, cx| this.greet(w, cx)));
        }).detach();
    }
    /// Someone looks at prices, or is about to: they are brought up to date, if it's time.
    pub(super) fn want_prices(&self) { if let Some((m, _)) = &self.market { m.prices.want() } }
    /// Prices stay fresh with no window open, while a tool that follows them is on.
    pub(super) fn keep_prices(&self) {
        let Some((market, _)) = &self.market else { return };
        let s = self.settings.borrow();
        // Today's widgets that ask for prices while they are hidden.
        let tools: &[&str] = if self.game == Game::Poe2 { &["woke-market-tracker", "woke-loot-filter", "woke-trade"] } else { &["woke-market-tracker", "woke-loot-filter", "woke-lab-gems", "woke-scarab-flip"] };
        market.prices.keep(tools.iter().any(|t| s.widget_on(t)));
    }
    pub(super) fn drop_market(&mut self) {
        let Some((market, _)) = self.market.take() else { return };
        // Windows and running work may hold it a while longer.
        market.prices.stop();
        if let Some(last) = market.prices.last() { let game = usize::from(last.poe2); self.prices[game] = Some(last) }
    }
    pub(super) fn host_game(&mut self, game: Game, client: Option<Client>, cx: &mut Context<Self>) {
        if self.found { self.host.play(game, client) } else { self.host.before_play(game, client) }
        self.hosted = Some(game);
        self.see_played();
        self.see_features(cx);
        if self.fill_entries(cx) { self.save_settings(); self.tools.read(cx).told(); self.apply_settings(cx) } else { self.follow_windows(cx) }
    }
    /// No game runs yet: the page and the prices start all the same, for the
    /// game today's app would pick, the one set in Settings or else the last
    /// played. Again when setup or Settings picks the other one.
    pub(super) fn before_game(&mut self, cx: &mut Context<Self>) {
        let setup = &self.host.setup;
        if self.found || self.titled || !setup.prefs().wizard_shown { return }
        let game = if setup.start(&[]) == woke_setup::Game::Poe2 { Game::Poe2 } else { Game::Poe1 };
        if self.market.is_some() && self.game == game { return }
        self.say(format!("no game yet: the tools start for {}", if game == Game::Poe2 { "PoE 2" } else { "PoE 1" }));
        if self.game != game {
            self.forget_filter(cx);
            self.search_away(cx);
            self.tools.update(cx, |t, cx| t.other_game(cx));
        }
        self.game = game;
        self.settings.borrow_mut().game = settings_game(game);
        self.play.icons.update(cx, |p, cx| p.game(settings_game(game), cx));
        self.health_anew(cx);
        self.apply_settings(cx);
        self.connect(game == Game::Poe2, cx);
        self.tools.update(cx, |t, cx| t.before_game(cx));
    }
    /// The league list, then prices in the league a new player starts in.
    pub(super) fn connect(&mut self, poe2: bool, cx: &mut Context<Self>) {
        self.drop_market();
        let game = self.game;
        if self.offline { return self.host_game(game, None, cx) }
        let (tell, mut heard) = mpsc::unbounded();
        let (told, clusters) = (tell.clone(), tell.clone());
        let market = match market(poe2, self.host.client(game), move || { let _ = tell.unbounded_send(()); }) { Ok(m) => m, Err(e) => { self.say(format!("trade: {e}")); return self.host_game(game, None, cx) } };
        let host = self.host.clone();
        let sources = sources(&market, move || { crate::boss_runs::looked_up(&host.features); let _ = told.unbounded_send(()); });
        crate::boss_runs::market_is(&market.client, &sources.unid, &market.prices);
        crate::scrying::market_is(&market.client, &self.host);
        self.web.update(cx, |w, _| w.connected(&market.client));
        self.host_game(game, Some(market.client.clone()), cx);
        self.clusters = Some(Clusters::new(&market.client, move || { let _ = clusters.unbounded_send(()); }));
        market.prices.go_on(self.prices[usize::from(poe2)].take());
        self.market = Some((market.clone(), sources));
        self.apply_choices(cx);
        self.keep_prices();
        cx.spawn(async move |this, cx| while heard.next().await.is_some() {
            while heard.try_recv().is_ok() {}
            let told = this.update(cx, |this: &mut Overlay, cx| {
                match this.open.as_ref().map(|o| &o.shown) {
                    Some(Shown::Window(Checked { view, side, .. })) => {
                        let side = side.clone();
                        view.clone().prices_changed(cx);
                        if let Some(s) = side { s.update(cx, |s, cx| s.refresh(cx)) }
                    }
                    Some(Shown::Card { card, side, .. }) => {
                        let side = side.clone();
                        card.clone().update(cx, |c, cx| c.prices_changed(cx));
                        side.update(cx, |s, cx| s.refresh(cx));
                    }
                    Some(Shown::Rule { .. } | Shown::Ready) | None => {}
                }
                this.loot_prices(cx);
                this.price_dock(cx);
                this.marks_know(cx);
                this.see_played();
                this.search_anew(cx);
            });
            if told.is_err() { break }
        }).detach();
        self.start_leagues(poe2, cx);
    }
}
