//! The loot filter's window, its key over an item, and the prices it is written with.
use super::*;

impl Overlay {
    /// New prices for the filter: at once into its open window, else into the
    /// file it was last saved to, once they've settled.
    pub(super) fn loot_prices(&mut self, cx: &mut Context<Self>) {
        let Some((market, sources)) = self.market.clone() else { return };
        if self.loot_off() { return }
        let clusters = self.clusters.clone();
        let (league, game, filter, root) = (self.played.league.to_string(), self.game, self.filter.clone(), self.root());
        let folder = self.loot_folder();
        let (build, data) = (self.build_in_use(), self.books.as_ref().map(|b| b.kit.data.clone()));
        let wait = if filter.is_some() { Duration::from_millis(500) } else { SETTLE };
        self.pricing = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(wait).await;
            let saved = filter.is_none();
            // One that is still being saved has the newest settings.
            while saved && this.update(cx, |this, cx| this.leaving.has(loot::game_of(game), cx)).unwrap_or(false) { cx.background_executor().timer(Duration::from_millis(200)).await }
            let made = cx.background_spawn(async move {
                let disk = loot::disk(game, Some(&folder));
                // Nothing saved: nothing to keep, and nothing read.
                if saved && !disk.dir.join("settings.json").exists() { return Ok(None) }
                let mut m = loot::market_of(&market.prices.book(), clusters.as_ref(), &league, sources.league_start);
                if !saved { return Ok(Some(m)) }
                // Without the build it was saved with, a filter isn't written.
                let data = data.or_else(|| build.as_ref().and_then(|_| new_data::read(game).ok()).map(|b| b.kit.data.clone()));
                m.build = match (build, data) { (None, _) => Some(None), (Some(b), Some(d)) => Some(woke_filter_ui::my_build::read(&b, &d, game == Game::Poe2).map(Arc::new)), _ => None };
                woke_filter_ui::keep_written(&root, &disk, loot::game_of(game), &m).map(|_| None)
            }).await;
            match (made, filter) {
                (Ok(Some(m)), Some(f)) => f.update(cx, |f, cx| f.set_market(m, cx)),
                (Err(e), _) => { let _ = this.update(cx, |this, _| this.say(format!("loot filter: {e}"))); }
                _ => {}
            }
        }));
    }
    pub(super) fn forget_filter(&mut self, cx: &mut Context<Self>) {
        if self.loot_up.take().is_some() { self.loot_open(false) }
        // The dock hears of the next one.
        self.play.filter = None;
        // A save that isn't written yet still is.
        self.search_forget_loot();
        if let Some(f) = self.filter.take() { self.leaving.let_go(f, cx) }
        (self.loot, self.rule, self.judged, self.pricing) = (None, None, None, None);
        self.areas.clear();
    }
    pub(crate) fn disk(&self) -> Disk { loot::disk(self.game, Some(&self.loot_folder())) }
    /// The loot filter, read when something first asks for it.
    pub(crate) fn filter(&mut self, cx: &mut Context<Self>) -> Entity<Filter> {
        if let Some(f) = &self.filter { return f.clone() }
        if let Some(f) = self.leaving.take(loot::game_of(self.game), cx) {
            self.filter = Some(f.clone());
            self.watch_filter(&f, cx);
            self.loot_prices(cx);
            self.loot_opened(&f, cx);
            f.update(cx, |f, cx| for (id, level) in &self.areas { f.entered(id, *level, cx) });
            return f
        }
        let f = loot::filter(self.root(), self.disk(), self.game, self.books.as_ref().map(|b| b.kit.data.clone()), cx);
        if let Some(b) = &self.books { let unit = b.kit.unit(); f.update(cx, |f, cx| f.show_in(unit, cx)) }
        self.filter = Some(f.clone());
        self.watch_filter(&f, cx);
        self.loot_prices(cx);
        // With its window in sight they show in there, with their Undo.
        cx.subscribe(&f, |this, f, e: &FilterEvent, cx| {
            // One that only finishes its last save, for a game that closed.
            if this.filter.as_ref() != Some(&f) { return }
            let (words, back) = match e { FilterEvent::Toast(w) | FilterEvent::Steps(w) => (w, None), FilterEvent::Switched(w, b) => (w, Some(*b)), _ => return };
            if this.active && this.loot_seen(cx) && this.loot_up.as_ref().is_some_and(|w| w.small.is_none()) { return }
            this.say(words.to_string());
            if matches!(e, FilterEvent::Steps(_)) { return this.note_at(words.clone(), woke_filter_ui::STEPS_STAY, woke_dock::play::notes::Place::Foot, None, cx) }
            this.note_back(words.clone(), back, cx);
        }).detach();
        self.loot_opened(&f, cx);
        // Where you've been since the start.
        f.update(cx, |f, cx| for (id, level) in &self.areas { f.entered(id, *level, cx) });
        f
    }
    /// Started in the middle of an area: the log's end says which.
    pub(super) fn read_back(&mut self, cx: &mut Context<Self>) {
        self.moved = false;
        let host = self.host.clone();
        let tail = cx.background_spawn(async move {
            let said: serde_json::Value = serde_json::from_str(&host.ask("game-log-tail", &serde_json::json!({}))?.ok()?).ok()?;
            Some(said["lines"].as_array()?.iter().filter_map(|l| l.as_str().map(String::from)).collect::<Vec<_>>())
        });
        cx.spawn(async move |this, cx| if let Some(lines) = tail.await {
            let _ = this.update(cx, |this, cx| if !this.moved { this.play.icons.update(cx, |p, cx| p.read_back(&lines, cx)) });
        }).detach();
    }
    /// A filter you saved is read at the start: its icon says when it needs you.
    pub(super) fn saved_filter(&mut self, cx: &mut Context<Self>) {
        if !self.loot_off() && self.disk().dir.join("settings.json").exists() { self.filter(cx); }
    }
    /// Lines of the game's log that name an area: the filter follows your maps.
    pub(super) fn zones(&mut self, lines: &[String], cx: &mut Context<Self>) {
        for (id, level) in lines.iter().filter_map(|l| area_of(l)) {
            // Your last three maps decide, and towns lie between them.
            if self.areas.len() == 12 { self.areas.remove(0); }
            self.areas.push((id.into(), level));
            match &self.filter {
                Some(f) => f.update(cx, |f, cx| f.entered(id, level, cx)),
                // It hears of this one as it opens.
                None => self.saved_filter(cx),
            }
        }
    }
    /// The item card's hotkey: what the filter does with the item under the mouse.
    pub(super) fn open_rule(&mut self, text: String, at: (i32, i32), pressed: Instant, window: &mut Window, cx: &mut Context<Self>) {
        let copied = pressed.elapsed();
        self.close(cx);
        let parsed = self.books.as_ref().and_then(|b| woke_core::parse(&b.kit.data, &text).ok()).map(Arc::new);
        let filter = self.filter(cx);
        let card = self.rule.get_or_insert_with(|| loot::card(filter, cx)).clone();
        let right = at.0 > self.rect.x + self.rect.w / 2;
        card.update(cx, |c, cx| { c.right = right; c.show(text, parsed, cx) });
        window.focus(&card.focus_handle(cx), cx);
        let events = cx.subscribe_in(&card, window, |this: &mut Overlay, _, e: &CardEvent, w, cx| match e {
            CardEvent::Close => this.shut(cx),
            CardEvent::Open(to) => this.open_loot_at(to.clone(), w, cx),
        });
        self.show(Shown::Rule { card, right }, vec![events], pressed, copied, window, cx);
        platform::open_overlay_now();
        cx.notify();
    }
    /// Tips stay away from a fight.
    pub(super) fn tips_here(&self, cx: &App) {
        use woke_dock::play::zone::Kind;
        let zone = self.play.icons.read(cx).core().world.zone.kind;
        woke_ui::tips::place(self.active, matches!(zone, None | Some(Kind::Town | Kind::Hideout)));
    }
    /// The item card's key pressed here, where no item is under the mouse: what to do instead.
    pub(super) fn filter_hint(&self, pressed: &gpui::Keystroke, window: &Window, cx: &mut Context<Self>) {
        let Some(f) = self.filter.clone() else { return };
        // A box being typed in keeps its keys.
        let here = |h: gpui::FocusHandle| h.is_focused(window);
        let typing = window.context_stack().iter().any(|c| c.contains("Field"));
        let in_ = |h: gpui::FocusHandle| !typing && h.contains_focused(window, cx);
        let in_editor = self.loot_up.as_ref().is_some_and(|w| here(self.keys.clone()) || in_(w.editor.focus_handle(cx)));
        let on_card = matches!(&self.open, Some(Open { shown: Shown::Rule { card, .. }, .. }) if in_(card.focus_handle(cx)));
        if !in_editor && !on_card { return }
        f.update(cx, |f, cx| {
            let Some(k) = f.hotkey("sampleHotkey").filter(|k| hotkey::is(pressed, k)).map(str::to_owned) else { return };
            cx.emit(woke_filter_ui::FilterEvent::Toast(format!("Click into the game first, hover the item, then press {k}.").into()));
        });
    }
    /// The filter's keys that open nothing: stricter, looser, and load it again.
    pub(super) fn filter_key(&mut self, what: &str, window: &mut Window, cx: &mut Context<Self>) {
        let by = match what {
            "stricter" => 1,
            "looser" => -1,
            _ if loot::in_game() => return self.reload_key(window, cx),
            _ => return self.note("The native app's loot filters aren't in the game's folder yet.", cx),
        };
        let filter = self.filter(cx);
        cx.spawn_in(window, async move |this, cx| {
            let tick = Duration::from_millis(50);
            // The first press reads the filter; one being saved goes first.
            for _ in 0..200 {
                if filter.update(cx, |f, _| f.ready() && !f.saving) { break }
                cx.background_executor().timer(tick).await;
            }
            let Some((words, back)) = filter.update(cx, |f, cx| (f.ready() && !f.saving).then(|| f.step(by, cx))) else { return };
            let _ = this.update(cx, |this, _| this.say(words.clone()));
            let undo = back.map(|(level, paused)| Back { level, paused });
            let said = words.clone();
            let _ = this.update(cx, |this, cx| this.note_back(words.into(), undo, cx));
            let Some(back) = back else { return };
            let Ok(mine) = this.update(cx, |this, _| { this.filter_step += 1; this.filter_step }) else { return };
            while filter.update(cx, |f, _| f.saving) { cx.background_executor().timer(tick).await }
            if this.update(cx, |this, _| this.filter_step != mine).unwrap_or(true) { return }
            let failed = filter.update(cx, |f, cx| f.error.is_some().then(|| f.step_back(back, cx)));
            if let Some(words) = failed { let _ = this.update(cx, |this, cx| this.note(words, cx)); return }
            // The step made a new file, or the game still can't see one: how to use it.
            let Some(hint) = filter.update(cx, |f, _| f.new_file_hint()) else { return };
            let dot = if said.ends_with('.') { "" } else { "." };
            let _ = this.update(cx, |this, cx| this.note_back(format!("{said}{dot} {hint}").into(), undo, cx));
        }).detach();
    }
    /// Lights the loot filter's icon on the dock, or puts it out.
    pub(super) fn loot_open(&self, open: bool) {
        let mut s = self.settings.borrow_mut();
        if let Some(id) = s.widget("woke-loot-filter")["wmId"].as_i64() { s.set_open(id, open) }
    }
    /// How it lies among the others, by its entry in the settings: while that says it's open, and the tool is on.
    pub(super) fn loot_lies(&self) -> Option<i64> {
        let s = self.settings.borrow();
        let w = s.widget("woke-loot-filter");
        (w["wmWants"] == "show" && s.widget_on("woke-loot-filter")).then(|| w["wmZorder"].as_i64().unwrap_or(0))
    }
    /// Its window was left open when the app last ended: it is there again as the overlay first comes, between the
    /// others as it lay (`Settings::lie_so`).
    pub(crate) fn loot_back(&mut self, cx: &mut Context<Self>) {
        // With a tool picked while you played it waits for the next time.
        if self.layers.aside(Layer::Loot) { return }
        let Some(win) = self.win.filter(|_| std::mem::take(&mut self.loot_left) && self.loot_up.is_none()) else { return };
        // Switched off since, or shut: its icon counts it as shut too.
        if self.loot_lies().is_none() { return self.loot_open(false) }
        let me = cx.weak_entity();
        cx.defer(move |cx| { let _ = win.update(cx, |_, w, cx| me.update(cx, |this, cx| {
            let Some(z) = this.loot_lies().filter(|_| this.loot_up.is_none()) else { return };
            let over = this.layers.over_the_filter(|l| matches!(l, Layer::Tool(id) if this.settings.borrow_mut().widget_by_id(id).and_then(|w| w["wmZorder"].as_i64()).unwrap_or(0) > z));
            this.open_loot_at(None, w, cx);
            for l in &over { this.raise(*l, cx) }
            if !over.is_empty() && let Some(to) = this.front_focus(cx) { w.focus(&to, cx) }
        })); });
    }
    /// The loot filter's window: as it was left, or on a rule's own page.
    pub(crate) fn open_loot_at(&mut self, to: Option<(woke_filter_ui::altf::Rule, Option<woke_loot::rows::Row>)>, window: &mut Window, cx: &mut Context<Self>) {
        self.lent = false;
        // A pinned check stays beside it. One that isn't has the overlay to itself, so it goes, as today.
        if !self.pinned { self.close(cx) }
        let editor = match self.loot.clone() {
            Some(e) => e,
            None => {
                let filter = self.filter(cx);
                let e = loot::editor(filter, window, cx);
                // The help page's sample: the item card on a Chaos Orb.
                let this = cx.weak_entity();
                e.update(cx, |e, cx| e.show_samples(Rc::new(move |text, w, cx| { let _ = this.update(cx, |this, cx| { let at = (this.rect.x, this.rect.y); this.open_rule(text.to_string(), at, Instant::now(), w, cx) }); }), cx));
                self.loot = Some(e.clone());
                e
            }
        };
        self.loot_open(true);
        if let Some((rule, row)) = &to { editor.update(cx, |e, cx| e.go_to(rule, row.as_ref(), cx)) }
        window.focus(&editor.focus_handle(cx), cx);
        let _events = cx.subscribe(&editor, |this: &mut Overlay, _, e, cx| match e {
            EditorEvent::Close => this.shut_loot(cx),
            EditorEvent::Small => { let small = this.loot_up.as_ref().is_some_and(|w| w.small.is_none()); this.small_loot(small, cx) }
            EditorEvent::OwnSize => this.own_size_loot(cx),
            EditorEvent::Bar(e) => { let z = this.panel_zoom(); this.grab_loot(None, &MouseDownEvent { position: e.position * z, ..e.clone() }, cx) } // heard in its own pixels
        });
        // Already on screen: it doesn't fade in again.
        // Asked for on purpose: a title bar alone isn't what was asked for.
        self.small_loot(false, cx);
        self.loot_rest = None;
        let _showing = self.filter(cx).update(cx, |f, cx| f.show(cx));
        self.shut_alone(None, cx);
        self.layers.raise(Layer::Loot);
        self.loot_up = Some(LootWindow { editor, next_time: None, small: None, _showing, _events });
        self.loot_told(cx);
        platform::open_overlay_now();
        cx.notify();
    }
}
