//! What the game, its log and its hotkeys tell the overlay, and what each sets off.
use super::*;

impl Overlay {
    pub(super) fn heard(&mut self, e: Event, window: &mut Window, cx: &mut Context<Self>) {
        self.rig_heard(&e);
        match e {
            Event::GameFound { title } => {
                self.say(format!("game: {title}"));
                self.found = true;
                self.game_run(true, cx);
                self.load(self.game_of(&title), window, cx);
            }
            Event::GameRect { rect, scale } => { self.tools.update(cx, |t, _| t.placed(rect)); self.rect = rect; self.scale = scale; cx.notify() }
            Event::GameGone => { woke_ui::places::away(true); self.search_away(cx); self.game_run(false, cx); (self.found, self.active, self.in_game, self.greeting) = (false, false, false, false); self.filter_told_open(cx); self.see_tools(window.viewport_size(), cx); crate::features::overlay_is(false); self.see_played(); self.see_tray(); self.web.update(cx, |w, _| w.game_gone()); self.tools.update(cx, |t, cx| t.leave(cx)); self.close(cx); (self.last, self.carded) = (None, None); self.books = None; self.windows.update(cx, |w, cx| w.use_data(None, cx)); self.newer = None; self.loads += 1; self.forget_filter(cx); self.marks_clear(cx);
                // Prices go on, as today, and into the saved loot filter: what its open window was still waiting for, too.
                self.loot_prices(cx);
                self.price_dock(cx);
                self.marks_know(cx);
            }
            Event::Focus { game, overlay } => {
                if overlay { self.host.tabs().overlay_used(); self.want_prices() }
                // Gone from the overlay, the search goes with it; on its way there it stays.
                if !overlay && self.active { self.shut_search(cx) }
                if overlay != self.active { self.layers.turned(overlay, Instant::now()) }
                (self.active, self.in_game) = (overlay, game);
                woke_ui::places::away(!game && !overlay);
                self.keys_let_go();
                crate::features::overlay_is(overlay);
                self.host.features.told(woke_feature::topics::OVERLAY, &overlay.into());
                // Once it's drawn, and once more when the icons that only an open overlay has have moved the rest.
                if overlay { platform::knows_open() }
                self.mouse_again = overlay.then(|| cx.spawn(async move |this, cx| {
                    let mut was = None;
                    for wait in [40, 260] {
                        cx.background_executor().timer(Duration::from_millis(wait)).await;
                        let Ok(now) = this.update(cx, |this, cx| this.play.icons.read(cx).names()) else { return };
                        platform::mouse_again(was.as_ref().is_some_and(|was| *was != now));
                        was = Some(now);
                    }
                }));
                self.kept_opened(overlay, cx);
                self.filter_told_open(cx);
                crate::performance::in_game(game);
                self.marks_front(game || overlay, overlay, cx);
                self.tools.update(cx, |t, _| t.near(game || overlay));
                if self.lost.front(game || overlay, Instant::now()) { self.lost_note(cx) }
                if !overlay { self.shut_with_overlay(cx); self.drop_window(cx); self.dock.update(cx, |d, cx| d.rest(cx)) }
                // Nothing on it was clicked yet: Escape and the overlay's key work all the same.
                if overlay && self.search.up { self.search_focus(window, cx) } else if overlay && window.focused(cx).is_none() { window.focus(&self.keys, cx) }
                // A box on a pinned check lets go: only a click there asks for the keyboard again.
                if game && self.pinned { window.focus(&self.keys, cx) }
                // The mouse left the window while the overlay was on its way: nothing else would give the keyboard back.
                self.lent = std::mem::take(&mut self.boxed) && overlay || self.lent && overlay;
                if self.lent && self.pinned && !self.hovered { platform::send(Cmd::FocusGame) }
                // Opened by hand, one just unpinned stays as any other check does.
                if overlay && std::mem::take(&mut self.leaves) { self.feel() }
                // PoB may have saved it since.
                if overlay { crate::updates::used(); self.loot_build(true, cx) }
                if overlay { self.used = true } else if game && std::mem::take(&mut self.used) && !self.pinned { self.close(cx) }
                // Off to another program, a check goes too, unless it's pinned or has the trade site
                // beside it. The one that only readies the pictures isn't on screen.
                else if !game && !overlay && !self.pinned && !self.web.read(cx).has_trade() && matches!(&self.open, Some(Open { shown: Shown::Window(_) | Shown::Card { .. } | Shown::Rule { .. }, fade: Some(_), .. })) { self.close(cx) }
                // Only the dock was up: with the game in front there's nothing to show.
                self.playing(cx);
                if game { self.on_screen() }
                if game { self.greet(window, cx) }
                if game { self.show_trade(false, cx) } else if overlay && self.open.is_some() { self.show_trade(self.trade_seen(cx), cx) }
                self.see_tools(window.viewport_size(), cx);
                cx.notify();
            }
            // It came while this thread was stuck: `NotOpened` tells the player, and the game goes on.
            Event::ItemText { target, came, .. } | Event::Trigger { target, came, .. } | Event::ItemFailed { target, came, .. } if !platform::wanted(came) => {
                self.say(format!("the key for {target} came too late, so it does nothing"));
                if came.opening.is_none() { self.was_stuck(cx) }
            }
            Event::Busy(ms) => std::thread::sleep(Duration::from_millis(ms as u64)),
            Event::LetGo(n) => {
                if !self.active { self.shut_search(cx) }
                platform::heard_let_go(n)
            }
            Event::NotOpened { late } => {
                // What was made ready for it goes too, unless it's open as it was.
                if !self.active && !self.pinned && self.open.is_some() { self.close(cx) }
                if !self.active { self.shut_search(cx) }
                self.boxed = false;
                if late { self.was_stuck(cx) }
            }
            Event::ItemText { target, focus_overlay, text, at, pressed, .. } => {
                self.rig_hangs();
                // As in today's app, the page used last gets it: you check an item in a tab beside the game.
                if self.host.tabs().takes(|| game_actions::item_for_tab(&target, &text, at, focus_overlay, pressed)) { return }
                let corner = (self.rect.x, self.rect.y);
                self.item_copied(&target, &text, (at.0 - corner.0, at.1 - corner.1));
                let copy = |text: &str| game_actions::item(&target, text, at, corner, focus_overlay, pressed);
                match target.as_str() {
                    keys::PRICE_CHECK => { self.find_item(at, cx); self.check(&text, at, focus_overlay, pressed, window, cx); game_actions::hand(copy(&text)); }
                    keys::FILTER_RULE => { game_actions::hand(copy(&text)); self.open_rule(text, at, pressed, window, cx) }
                    t if woke_item_info::press::is_ours(t) => {
                        game_actions::hand(copy(&text));
                        let opens = self.item_info(t, &text, (at.0 - corner.0, at.1 - corner.1), cx);
                        // The overlay came up for a window that isn't coming.
                        if focus_overlay { if !opens { self.leave(cx) } else if !self.pinned { self.close(cx) } }
                    }
                    // A price check in the way closes: the tools don't show under one.
                    t if game_actions::drawn_here(t) => { game_actions::hand(copy(&text)); if focus_overlay && !self.pinned { self.close(cx) } }
                    _ => if !game_actions::hand(copy(&text)) { self.other(&target, cx) } else if focus_overlay && !self.pinned { self.close(cx) },
                }
            }
            Event::ItemFailed { target, at, .. } if self.host.tabs().takes(|| game_actions::no_item_for_tab(&target, at)) => {}
            Event::ItemFailed { target, held, .. } => {
                self.say(format!("no item text for {target}"));
                match missed::missed(&target, self.last_seen(), self.open.is_some(), held) {
                    Missed::Note(words) => { self.say_note(words); self.note(words, cx) }
                    Missed::Last => self.reopen(window, cx),
                    Missed::Nothing => {}
                }
            }
            Event::Trigger { target, focus_overlay, .. } => self.key_used(&target, focus_overlay, window, cx),
            Event::HideExclusive => if !self.pinned { self.close(cx) },
            Event::Ticks { best } => match self.check_seen(cx) { Some(p) => p.update(cx, |p, cx| p.tick_key(best, cx)), None => self.tell_tick_keys(cx) },
            Event::Wheel(up) => if let Some(p) = self.check_seen(cx) { p.update(cx, |p, cx| p.wheel_in_game(up, cx)) },
            Event::InZone(on) => self.hover(on, cx),
            // The dock's, once it asks for them (platform::set_hit_areas).
            Event::MouseOver(ids) => { self.carried_over(&ids, cx); self.play.icons.update(cx, |p, cx| p.mouse_over(&ids, cx)) }
            // A card of the dock may show prices.
            Event::Pressed { id, right } => { self.want_prices(); self.play.icons.update(cx, |p, cx| p.pressed(id, right, cx)) }
            Event::SiteKey => self.leave(cx),
            Event::KeyboardLost => self.play.icons.update(cx, |p, cx| p.keyboard_lost(cx)),
            // A tooltip left over the game takes the mouse while it's held. With the overlay open it hears the key itself.
            Event::Alt(on) => self.kept_alt(on, cx),
            Event::Peek(on) => { self.peek = on; cx.notify() }
            // For whoever asked with `platform::type_line`: Lost says it for everyone.
            Event::Line { number, sent: Ok(()) } => if self.host.chats.take(number) { self.host.features.sent(number, Ok(())) },
            Event::Line { .. } => {}
            Event::Lost(l) => self.line_lost(l, cx),
            Event::Log(line, at) => {
                let ago = at.elapsed();
                self.say(if ago >= platform::SLOW { format!("{line} (said {} ms ago)", ago.as_millis()) } else { line }); if self.notices.keys { cx.notify() } }
            Event::Key(line) => {
                crate::faults::log().key(&format!("info [app] {line}"));
                if self.log { println!("{line}") }
                if self.notices.keys { cx.notify() }
            }
            Event::KeyElsewhere(line) => { crate::faults::log().show(&line); if self.notices.keys { cx.notify() } }
            Event::HotkeysFailed(keys) => {
                self.host.setup.hotkeys_failed(keys.clone());
                self.keys_failed(keys, cx);
            }
        }
        self.playing(cx);
    }
    /// A tool's key, or the search's row for one.
    pub(super) fn key_used(&mut self, target: &str, focus_overlay: bool, window: &mut Window, cx: &mut Context<Self>) {
        woke_mechanics::ui::key_used(target);
        match target {
            keys::HIDE_ALL => self.hide_all(!self.hidden, cx),
            keys::PRICE_PIN => self.pin_pressed(window, cx),
            keys::SEARCH => self.toggle_search(window, cx),
            keys::BOOKMARKS => self.saved_pages(cx),
            keys::TREE => if let Some(h) = self.host.features.get::<woke_on_tree::feature::OnTree>() { h.act(woke_on_tree::feature::Do::Press) },
            t if t.strip_prefix("woke-loot-filter:").is_some_and(|id| id.parse::<i64>().is_ok()) => self.open_loot_at(None, window, cx),
            t if t.starts_with("woke-loot-filter:") => self.filter_key(t.rsplit(':').next().unwrap_or_default(), window, cx),
            t => match keys::window_key(t, focus_overlay).filter(|(kind, _)| READY.contains(kind)) {
                Some((kind, id)) if opens(kind) == Opens::Native => self.toggle_own(id, kind, window, cx),
                Some((_, id)) => self.toggle_tool(id, cx),
                None if self.marks_key(t, cx) || self.host.features.key(t) => {}
                None => if !game_actions::hand(game_actions::action(target, focus_overlay || self.active)) { self.other(target, cx) },
            },
        }
    }
    /// Once for all keys of one hang: they are all heard in one go.
    pub(super) fn was_stuck(&mut self, cx: &mut Context<Self>) {
        if self.stuck.replace(Instant::now()).is_none_or(|t| t.elapsed() > Duration::from_secs(2)) { self.note("Woke was stuck for a moment, so that key did nothing. Press it again.", cx) }
    }
    /// The page tells the player of the lines it named, and the note of all others: never both.
    pub(super) fn line_lost(&mut self, l: Lost, cx: &mut Context<Self>) {
        // Features say it of their own lines themselves.
        let theirs = l.asks.iter().filter(|w| matches!(w, Who::App(Some(n)) if {
            let theirs = self.host.chats.take(*n);
            if theirs { self.host.features.sent(*n, Err(match l.why() { Why::Away => woke_feature::Unsent::Away, Why::Busy => woke_feature::Unsent::Busy, Why::Held => woke_feature::Unsent::Held })) }
            theirs
        })).count();
        if theirs == l.asks.len() { return }
        // The native filter's own reload goes back to waiting, unless another filter was picked meanwhile.
        if l.asks.iter().any(|w| matches!(w, Who::App(_))) && let Some(f) = &self.filter {
            f.update(cx, |f, cx| if l.what.text() == loot::reload_line(&f.file()) { f.reload_dropped(cx) });
        }
        if let Some(Checked { view: View::Check(p), .. }) = &self.last { p.update(cx, |p, cx| p.line_lost(l.what.text(), cx)) }
        match lost_lines::who_tells(&l.asks, self.tools.read(cx).hears()) {
            Tell::Page(ids) => for id in ids { game_actions::hand(game_actions::chat_dropped(&l, &id)); },
            Tell::Note => if self.lost.lose(matches!(l.what, What::Stash(_)), l.what.text(), l.why(), Instant::now()) { self.lost_note(cx) },
        }
    }
    pub(super) fn lost_note(&mut self, cx: &mut Context<Self>) {
        let Some(n) = self.lost.note().map(str::to_owned) else { return };
        self.say_note(&n);
        self.note_at(n, lost_lines::SHOWN, woke_dock::play::notes::Place::Foot, None, cx);
    }
    /// A key of a tool that has no native window yet.
    pub(super) fn other(&mut self, target: &str, cx: &mut Context<Self>) {
        self.say(format!("no native window yet: {target}"));
        self.note("This tool isn't in the native app yet.", cx);
    }
    /// A window with a title of the player's own is the game picked in Settings.
    pub(super) fn game_of(&self, title: &str) -> Game {
        let prefs = self.host.setup.prefs();
        let two = match (woke_setup::game::of_title(title), prefs.game) {
            _ if self.titled => title.contains('2'),
            (Some(g), _) | (None, woke_setup::game::Choice::Fixed(g)) => g == woke_setup::Game::Poe2,
            _ => prefs.last_game == Some(woke_setup::Game::Poe2),
        };
        if two { Game::Poe2 } else { Game::Poe1 }
    }
    /// Map mods' settings, for its strips, and which tools have a part in the check.
    pub(super) fn know_maps(&self, cx: &mut Context<Self>) {
        let Some(b) = &self.books else { return };
        let tell = self.host.teller();
        b.kit.maps.on_change(move |was, now| { let _ = tell.unbounded_send(Word::MapMods(Box::new((was, now)))); });
        let (on, kept, off) = {
            let s = self.settings.borrow();
            (s.module_on("map-mods"), shared::read(s.widget(shared::KIND)), woke_panel::TOOLS.into_iter().filter(|t| !s.module_on(t)).collect())
        };
        // Ratings an older version kept beside the settings: once, and only where these have none.
        if on && !self.trial && let Some(old) = b.kit.maps.old() {
            let was = kept.clone().unwrap_or_default();
            let now = shared::bring(&was, &old, self.game == Game::Poe2);
            if now != was { let _ = self.host.teller().unbounded_send(Word::MapMods(Box::new((was, now)))); }
            b.kit.maps.brought();
        }
        let redraw = woke_panel::set_off(off);
        if let Some(Shown::Window(Checked { view: View::Check(p), .. })) = self.open.as_ref().map(|o| &o.shown) {
            p.clone().update(cx, |p, cx| { p.know_maps(on, kept.clone(), cx); if redraw { cx.notify() } });
        }
        b.kit.maps.know(on, kept);
    }
    /// A rating or the like from the price check: into the one set the Map mods page has too.
    pub(super) fn keep_maps(&mut self, was: &MapMods, now: &MapMods, cx: &mut Context<Self>) {
        let kept = crate::map_mods::keep(&mut self.settings.borrow_mut(), was, now);
        if matches!(kept, Kept::No) { return }
        self.save_settings();
        // New: its hotkeys go on.
        if matches!(kept, Kept::SetUp) { self.apply_settings(cx) } else { self.know_maps(cx) }
        self.tools.read(cx).told();
    }
    /// Always or Never from a mod's menu. Settings and today's pages have the same ones.
    pub(super) fn keep_tick(&mut self, row: &woke_price::StatFilter, choice: Option<bool>, cx: &mut Context<Self>) {
        {
            let value = &mut self.settings.borrow_mut().value;
            Ticks::read(value).set(value, row, choice);
        }
        self.save_settings();
        self.tools.read(cx).told();
    }
    /// How the price check looks, as Settings has it too.
    pub(super) fn keep_tooltip(&mut self, on: bool, cx: &mut Context<Self>) {
        if !woke_choices::keep_tooltip(&mut self.settings.borrow_mut().value, on) { return }
        self.save_settings();
        self.tools.read(cx).told();
    }
    /// The window's own settings, as Settings has them too.
    pub(super) fn keep_picks(&mut self, picks: &[woke_choices::Pick], cx: &mut Context<Self>) {
        let poe2 = self.game == Game::Poe2;
        if !woke_choices::keep_picks(&mut self.settings.borrow_mut().value, poe2, picks) { return }
        self.save_settings();
        // The box around the item goes at once.
        self.apply_prefs(cx);
        self.tools.read(cx).told();
    }
    pub(super) fn keep_tooltip_moves(&mut self, on: bool, cx: &mut Context<Self>) {
        if !woke_choices::keep_tooltip_moves(&mut self.settings.borrow_mut().value, on) { return }
        self.save_settings();
        self.tools.read(cx).told();
    }
    /// What is played, from the one list of leagues there is. The league list of the game before
    /// says nothing about this one.
    pub(super) fn now_played(&self) -> Played {
        let l = self.leagues.as_ref().filter(|l| l.poe2 == (self.game == Game::Poe2));
        // With nothing asked of the internet there is no list, and a check still needs a league.
        let none = if self.offline { "Standard" } else { "" };
        Played {
            game: settings_game(self.game), league: l.and_then(|l| l.selected()).unwrap_or(none).into(), priced: l.and_then(|l| l.popular()).map(Into::into),
            league_start: l.and_then(|l| l.started_at()).map(|t| t as i64), running: self.found,
        }
    }
    /// The features work for what is played now: the game, its league, and whether it runs.
    pub(super) fn see_played(&mut self) {
        if self.hosted != Some(self.game) { return }
        self.played = self.now_played();
        self.host.features.played(self.played.clone());
        if let Some((m, _)) = self.market.as_ref().filter(|_| self.leagues.as_ref().is_some_and(|l| l.poe2 == self.played.poe2())) { self.host.features.prices(m.prices.book()) }
    }
    /// The settings, for the features. Not before the host has this game too:
    /// one that starts asks for its files at once.
    pub(super) fn see_features(&self, cx: &mut Context<Self>) {
        if self.hosted != Some(self.game) { return }
        self.features_settings();
        if self.host.log_is_the_pages() { return }
        let host = self.host.clone();
        cx.background_spawn(async move { host.follow_log() }).detach();
    }
}
