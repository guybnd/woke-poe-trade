//! A price check from its key to its window: read, shown, pinned, opened again, and where it stands.
use super::*;

impl Overlay {
    /// A menu or list open over the check goes before the check itself.
    pub(super) fn check_back_out(&mut self, w: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(Open { shown: Shown::Window(c), .. }) = self.open.as_ref().filter(|_| !self.hidden && self.by_itself(cx).is_none() && !self.dock.read(cx).has_popup()) else { return false };
        c.view.back_out(w, cx) || self.shut_past(cx)
    }
    /// The check on screen, by its mods.
    pub(super) fn check_seen(&self, cx: &mut Context<Self>) -> Option<Entity<Panel>> {
        match self.open.as_ref()? { Open { shown: Shown::Window(Checked { view: View::Check(p), .. }), fade: Some(_), .. } if self.by_itself(cx).is_none() => Some(p.clone()), _ => None }
    }
    /// While a check is open the game under it gives up the two keys that tick its mods.
    pub(super) fn tell_tick_keys(&mut self, cx: &mut Context<Self>) {
        let keys = if self.check_seen(cx).is_some() { self.tick_keys() } else { Default::default() };
        if self.told_keys != keys { self.told_keys = keys.clone(); platform::send(Cmd::TickKeys(keys)) }
    }
    /// Draws a sample item unseen, so the first real check is as quick as the next.
    pub(super) fn warm(&mut self, game: Game, cx: &mut Context<Self>) -> bool {
        let Some(books) = self.books.clone().filter(|_| self.open.is_none()) else { return false };
        let text = if game == Game::Poe2 { include_str!("../warm-poe2.txt") } else { include_str!("../warm-poe1.txt") }.replace('\r', "");
        let Ok(check) = books.check(&text, &self.played.league) else { return false };
        let panel = cx.new(|cx| Panel::new(books.kit.clone(), check, self.played.league.to_string(), cx));
        let events = cx.subscribe(&panel, |_, _, _, _| ());
        self.open = Some(Open { shown: Shown::Window(Checked { view: View::Check(panel), side: None, right: false, at: (0, 0) }), fade: None, comes: None, _events: vec![events] });
        cx.notify();
        true
    }
    pub(super) fn check(&mut self, text: &str, at: (i32, i32), focus: bool, pressed: Instant, window: &mut Window, cx: &mut Context<Self>) {
        let copied = pressed.elapsed();
        let Some(books) = self.books.clone() else { return };
        // The key again on the card's own item asks for live offers.
        let again = matches!(&self.open, Some(Open { shown: Shown::Card { text: t, since, .. }, .. }) if t == text && since.elapsed() < AGAIN);
        let made = books.check(text, &self.played.league);
        if let Err(e) = &made { self.say(format!("not priced: {e}")) }
        window.focus(&self.keys, cx);
        if !again && !self.pinned && let Ok(check) = &made && let Some(about) = self.instant(&books, check) {
            return self.open_card(about, text, at, focus, pressed, copied, window, cx);
        }
        self.text = text.into();
        self.open_window(made, at, focus, if again { Ask::Now } else { Ask::Itself }, pressed, copied, window, cx);
    }
    pub(crate) fn about(&self, books: &Books, item: &Arc<ParsedItem>) -> Option<About> {
        let (market, sources) = self.market.clone()?;
        Some(About {
            item: item.clone(), data: books.kit.data.clone(), market, league: self.played.league.to_string(), unit: books.kit.unit(), league_start: sources.league_start, chances: sources.chances, own: Default::default(), unid: Some(sources.unid),
        })
    }
    /// The list beside a check, and what its clicks do.
    pub(super) fn side(&self, about: About, card: bool, window: &mut Window, cx: &mut Context<Self>) -> (Entity<Side>, Subscription) {
        let folds = self.folds.clone();
        let side = cx.new(|cx| Side::new(about, folds, card, cx));
        let events = self.hear_side(&side, window, cx);
        (side, events)
    }
    pub(super) fn hear_side(&self, side: &Entity<Side>, window: &mut Window, cx: &mut Context<Self>) -> Subscription {
        cx.subscribe_in(side, window, |this: &mut Overlay, side, e: &SideEvent, w, cx| match e {
            SideEvent::Check(item) => this.check_related(item, true, w, cx),
            SideEvent::Keystone(id) => if let Some(Open { shown: Shown::Window(c), .. }) = &this.open {
                if let View::Check(p) = c.view.clone() { p.update(cx, |p, cx| p.pick_keystone(id, cx)) }
            },
            SideEvent::Open(url) => this.open_link(url, cx),
            SideEvent::Laid => { this.placed(w.viewport_size(), cx); cx.notify() }
            SideEvent::GoToRule => this.go_to_rule(w, cx),
            SideEvent::Unit(unit) => this.show_in(*unit, cx),
            SideEvent::Say(words, undo) => if let Some(Open { shown: Shown::Window(Checked { view: View::Check(p), .. }), .. }) = &this.open { p.clone().update(cx, |p, cx| p.say_with(words.clone(), undo.clone(), cx)) } else { side.update(cx, |s, cx| s.say(words.clone(), undo.clone(), cx)) },
        })
    }
    /// A related item where the first was checked: in the window, with a search.
    /// `quick`: as its key would open it, so poe.ninja's price alone where that is the whole answer.
    pub(super) fn check_related(&mut self, item: &ParsedItem, quick: bool, window: &mut Window, cx: &mut Context<Self>) {
        let at = match self.open.as_ref().map(|o| &o.shown) {
            Some(Shown::Window(c)) => c.at,
            Some(Shown::Card { mouse, card, .. }) => { let at = *mouse; let span = card.read(cx).span(); self.keep_span(span); at }
            Some(Shown::Rule { .. } | Shown::Ready) | None => return,
        };
        let Some(books) = self.books.clone() else { return };
        let made = books.check_item(item.clone(), &self.played.league);
        if quick && !self.pinned && let Ok(check) = &made && let Some(about) = self.instant(&books, check) {
            self.web.update(cx, |w, _| w.close_trade());
            window.focus(&self.keys, cx);
            return self.open_card(about, "", at, true, Instant::now(), Duration::ZERO, window, cx);
        }
        match made {
            Ok(check) => self.open_window(Ok(check), at, true, Ask::Wanted, Instant::now(), Duration::ZERO, window, cx),
            Err(e) => self.say(format!("not priced: {e}")),
        }
    }
    /// Whether poe.ninja's price beside the mouse is the whole answer.
    pub(super) fn instant(&self, books: &Books, check: &Check) -> Option<About> {
        let about = self.about(books, &check.item)?;
        if !books.kit.player().ninja_card || is_retired(&check.item, &about.data, &self.played.league) { return None }
        if !InstantCard::answers(&about) { return None }
        // A card nobody prices yet still says what its set gives.
        let card = check.item.info.namespace == Namespace::DivinationCard && !about.market.prices.book().is_empty();
        (card || about.found().is_some()).then_some(about)
    }
    #[allow(clippy::too_many_arguments)]
    pub(super) fn open_card(&mut self, about: About, text: &str, at: (i32, i32), focus: bool, pressed: Instant, copied: Duration, window: &mut Window, cx: &mut Context<Self>) {
        let span = self.span;
        let (side, side_events) = self.side(about.clone(), true, window, cx);
        let item = about.item.clone();
        self.judge(item.clone(), None, Some(&side), window, cx);
        let saved = checks::saved_prices(&self.host);
        let card = cx.new(|cx| { let mut c = InstantCard::new(about, span); c.load(cx); c.read_saved(saved, cx); c });
        let events = cx.subscribe_in(&card, window, |this: &mut Overlay, _, e: &NinjaEvent, w, cx| match e {
            NinjaEvent::Search => this.live(false, w, cx),
            NinjaEvent::Check(item) => {
                let Some(Open { shown: Shown::Card { mouse, .. }, .. }) = &this.open else { return };
                this.check_named(item, *mouse, w, cx);
            }
            NinjaEvent::ItemMenu { name, at, units } => if let Some(Open { shown: Shown::Card { side, .. }, .. }) = &this.open { side.clone().update(cx, |s, cx| s.menu_of(name, *at, *units, cx)) },
            NinjaEvent::UnitMenu(_) => {}
        });
        self.carded = Some((text.into(), item.clone(), at, focus));
        let shown = Shown::Card { card, mouse: at, size: Default::default(), side, side_size: Default::default(), tracked: None, text: text.into(), item, focus, since: Instant::now() };
        self.show(shown, vec![events, side_events], pressed, copied, window, cx);
        if focus { platform::open_overlay_now() }
        cx.notify();
    }
    /// A place on the screen, on the overlay's window.
    pub(super) fn on_window(&self, at: (i32, i32)) -> Point<Pixels> { point(px((at.0 - self.rect.x) as f32 / self.scale), px((at.1 - self.rect.y) as f32 / self.scale)) }
    pub(super) fn keep_span(&mut self, span: Span) {
        if self.span != span { self.span = span; place::save(checks::SPAN, &span.word()) }
    }
    pub(super) fn listen(&self, view: &View, cx: &mut Context<Self>) -> Subscription {
        view.listen(cx, |this: &mut Overlay, e, cx| match e {
            PanelEvent::Grab { edge, at } => this.grab(*edge, *at, cx),
            PanelEvent::Dock => this.dock(cx),
            PanelEvent::League(id) => this.pick_league(id, cx),
            PanelEvent::Leagues(act) => this.league_act(*act, cx),
            PanelEvent::TourOver => this.tour_over(),
            PanelEvent::Unit(unit) => {
                if let Some(f) = &this.filter { f.update(cx, |f, cx| f.show_in(*unit, cx)) }
                this.keep_unit(*unit, cx)
            }
            PanelEvent::Tooltip(on) => this.keep_tooltip(*on, cx),
            PanelEvent::Picks(picks) => this.keep_picks(picks, cx),
            PanelEvent::AllSettings => this.settings_page(Some("price-check"), cx),
            PanelEvent::TooltipMoves(on) => this.keep_tooltip_moves(*on, cx),
            PanelEvent::Art(art) => this.keep_art(*art, cx),
            PanelEvent::Tick(row, choice) => this.keep_tick(row, *choice, cx),
            PanelEvent::Size(font) => this.size_check(*font, cx),
            PanelEvent::Close => this.shut(cx),
            PanelEvent::Craft { text, at, tag } => this.craft(text, *at, tag.as_deref(), cx),
            // `hear` has the window it needs.
            PanelEvent::Check(_) | PanelEvent::Uniques(_) | PanelEvent::MapMods | PanelEvent::Past | PanelEvent::PastKept => {}
            PanelEvent::Pin => this.set_pinned(!this.pinned, cx),
            PanelEvent::Browse(url) => this.open_link(url, cx),
            PanelEvent::SignIn => { this.signing_in = this.last.as_ref().and_then(|c| if let View::Check(p) = &c.view { Some(p.downgrade()) } else { None }); this.web.update(cx, |w, cx| w.sign_in(cx)); cx.notify() }
            PanelEvent::Chat { text } => platform::send_chat(text, None),
            PanelEvent::MenuMoved => this.menu_moved(cx),
        })
    }
    /// For the features: an item was copied, by the key of `target`. `at`: from the game's corner, on a `screen` of that size.
    pub(super) fn item_copied(&self, target: &str, text: &str, at: (i32, i32)) { self.item_tagged(target, text, at, None) }
    fn item_tagged(&self, target: &str, text: &str, at: (i32, i32), tag: Option<&str>) {
        self.host.features.told(woke_feature::topics::ITEM, &serde_json::json!({ "target": target, "tag": tag, "text": text, "position": { "x": at.0, "y": at.1 }, "screen": { "w": self.rect.w, "h": self.rect.h } }));
    }
    /// Craft on the checked item, as its own key's copy would open it. The tools don't show under a price check.
    pub(super) fn craft(&mut self, text: &str, at: Point<Pixels>, tag: Option<&str>, cx: &mut Context<Self>) {
        let at = ((f32::from(at.x) * self.scale) as i32, (f32::from(at.y) * self.scale) as i32);
        self.item_tagged("woke-craft-item", text, at, tag);
        if !game_actions::hand(game_actions::item("woke-craft-item", text, at, (0, 0), true, Instant::now())) && !game_actions::drawn_here("woke-craft-item") { return self.say("no tools to open Craft in".into()) }
        if !self.pinned { self.close(cx) }
        platform::open_overlay_now();
    }
    /// The small card's item as an open check.
    fn made_of(&self, text: &str, item: &Arc<ParsedItem>) -> Option<Result<Check, String>> {
        let books = self.books.as_ref()?;
        Some(if text.is_empty() { books.check_in(item.clone(), &self.played.league, None) } else { books.check(text, &self.played.league) })
    }
    /// From the card to the window, with a search.
    pub(super) fn live(&mut self, by_key: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(Open { shown: Shown::Card { text, item, mouse, focus, card, .. }, .. }) = &self.open else { return };
        let (text, item, at, focus) = (text.clone(), item.clone(), *mouse, *focus);
        let span = card.read(cx).span();
        self.keep_span(span);
        let Some(made) = self.made_of(&text, &item) else { return };
        self.text = text;
        let now = Instant::now();
        // A click already gave the overlay the mouse; only a key needs the window tracked.
        self.open_window(made, at, focus || !by_key, Ask::Now, now, Duration::ZERO, window, cx);
    }
    /// From a card's reward to its own price check.
    pub(super) fn check_named(&mut self, item: &Arc<BaseType>, at: (i32, i32), window: &mut Window, cx: &mut Context<Self>) {
        let item = item.clone();
        self.check_made(None, at, move |books, league| books.check_named(&item, league), window, cx);
    }
    /// For a tool's list, a menu or a paste: always the window, never the small card.
    pub(super) fn check_asked(&mut self, text: String, item: serde_json::Value, at: (i32, i32), window: &mut Window, cx: &mut Context<Self>) {
        // A copy that can't be read has a window of its own, a name only a note.
        let shown = item.is_null().then(|| text.clone());
        self.check_made(shown, at, move |books, league| books.check_asked(&text, &item, league), window, cx);
    }
    pub(super) fn check_made(&mut self, text: Option<String>, at: (i32, i32), make: impl FnOnce(&Books, &str) -> Result<Check, String> + Send + 'static, window: &mut Window, cx: &mut Context<Self>) {
        let Some(books) = self.books.clone() else { return };
        let (league, asked) = (self.played.league.to_string(), Instant::now());
        cx.spawn_in(window, async move |this, cx| {
            let made = cx.background_spawn(async move { make(&books, &league) }).await;
            let _ = this.update_in(cx, |this, w, cx| {
                if let Err(e) = &made { this.say(format!("not priced: {e}")); if text.is_none() { return this.note(e.clone(), cx) } }
                this.text = text.unwrap_or_default();
                w.focus(&this.keys, cx);
                this.open_window(made, at, true, Ask::Wanted, asked, Duration::ZERO, w, cx);
            });
        }).detach();
    }
    pub(super) fn show(&mut self, shown: Shown, events: Vec<Subscription>, pressed: Instant, copied: Duration, window: &mut Window, cx: &mut Context<Self>) {
        self.count += 1;
        // Another check: the list goes with the one it stood beside.
        self.shut_past(cx);
        if !matches!(shown, Shown::Ready) { self.shut_alone(None, cx) }
        self.layers.raise(Layer::Check);
        let (fade, grows) = (fade_now(), self.grows_from.take().filter(|_| matches!(shown, Shown::Window(_))));
        let comes = if matches!(shown, Shown::Rule { .. }) { Some(moves::opens()) } else if matches!(shown, Shown::Ready) { Some(moves::ready_comes()) } else { (!fade.is_zero()).then(|| grows.map_or_else(|| gpui::Moving::new().fade(SEEN, 1., fade, |t| 1. - (1. - t).powi(5)), moves::grows)) };
        // Nothing is left to play for when animations are switched on again.
        let comes = comes.filter(|_| !(matches!(shown, Shown::Window(_) | Shown::Card { .. }) && self.check_still()));
        self.open = Some(Open { shown, fade: Some(fade), comes, _events: events });
        let built = pressed.elapsed();
        // None without a key: a click made it.
        if !copied.is_zero() {
            crate::performance::took("Item hotkey → item text copied", copied);
            crate::performance::took("Item hotkey → price check ready to draw", built);
        }
        if self.log {
            println!("check: copied {:.1} ms, built {:.1} ms", ms(copied), ms(built));
            *MARKS.lock().unwrap_or_else(|e| e.into_inner()) = Some(vec![]);
            frames(8, pressed, window);
        }
        platform::send(Cmd::Show(true));
        self.tell_tick_keys(cx);
        if let Some(Open { shown: Shown::Window(_) | Shown::Card { .. } | Shown::Rule { .. }, .. }) = &self.open { crate::faults::note(&format!("shown {:.0} ms after the key", ms(built))) }
    }
    /// The loot filter's word on a window that shows: on a new check, and again on one that comes
    /// back, as another item may have been checked between.
    pub(super) fn judge_checked(&mut self, checked: &Checked, window: &mut Window, cx: &mut Context<Self>) {
        if let View::Check(p) = &checked.view { let item = p.read(cx).item().clone(); self.judge(item, Some(p), checked.side.as_ref(), window, cx) }
    }
    /// One that was shut heard of no prices since: those of a league just picked come later.
    pub(super) fn back_again(&mut self, checked: &Checked, window: &mut Window, cx: &mut Context<Self>) {
        match &checked.view { View::Check(p) => p.update(cx, |p, cx| p.back_again(cx)), odd => odd.prices_changed(cx) }
        if let Some(s) = &checked.side { s.update(cx, |s, cx| s.refresh(cx)) }
        self.judge_checked(checked, window, cx);
    }
    #[allow(clippy::too_many_arguments)]
    pub(super) fn open_window(&mut self, mut made: Result<Check, String>, at: (i32, i32), focus: bool, live: Ask, pressed: Instant, copied: Duration, window: &mut Window, cx: &mut Context<Self>) {
        // The same item as last time, closed since or not: the currency picked for it stays.
        if let (Ok(c), Some(books), Some(Checked { view: View::Check(p), .. })) = (&mut made, &self.books, &self.last) {
            let (was, now) = (p.read(cx).item().info.clone(), &c.item.info);
            let last = p.read(cx).currency();
            if was.namespace == now.namespace && was.ref_name == now.ref_name && last != c.presets.presets.first().and_then(|p| p.filters.trade.currency.clone())
                && let Ok(again) = books.check_in(c.item.clone(), &self.played.league, Some(last)) { *c = again }
        }
        self.item = made.as_ref().ok().map(|c| c.item.clone());
        // A new check: the last one's trade page goes.
        self.web.update(cx, |w, _| w.close_trade());
        // On the item's side of the screen, beside the game's own panel.
        let right = at.0 > self.rect.x + self.rect.w / 2;
        let back = match live { Ask::Back { locked } => Some(locked), _ => None };
        let Some(checked) = self.make(made, live, back.unwrap_or(focus), right, at, cx) else { return };
        // A Listed row's Reprice: this check is of that very listing.
        let reprice = self.reprice.take().filter(|(_, at)| at.elapsed() < REPRICE).map(|(id, _)| id);
        if let View::Check(p) = &checked.view { p.update(cx, |p, _| p.set_reprice(reprice)) }
        self.judge_checked(&checked, window, cx);
        let flash = self.flash.take().filter(|f| f.1.elapsed() < SAMPLE);
        // The first checks' tour would cover what a sample shows.
        if let (View::Check(p), Some((spot, _))) = (&checked.view, flash) { p.update(cx, |p, cx| p.flash(spot, cx)) }
        if let View::Check(p) = &checked.view && flash.is_none() && back.is_none() && { self.tips_here(cx); self.count_check() } { p.update(cx, |p, _| p.start_tour()) }
        let events = self.hear(&checked, window, cx);
        (self.last, self.carded) = (Some(checked.clone()), None);
        // By its key, the mouse is on the item.
        if !copied.is_zero() { self.grows_from = Some(self.on_window(at)) }
        self.show(Shown::Window(checked), events, pressed, copied, window, cx);
        self.stand(cx);
        // One before it, just unpinned, no longer goes with the mouse.
        if std::mem::take(&mut self.leaves) { self.feel() }
        if focus { platform::open_overlay_now() } else if self.pinned {
            self.feel();
        } else {
            platform::send(Cmd::Track { from: at, area: self.reach(right, at.0), also: self.check_menu, close_px: 40. * self.scale as f64, hold: self.hold(), rolls: self.check_seen(cx).is_some_and(|p| p.read(cx).will_offer_mine()) });
        }
        cx.notify();
    }
    /// The window with the list beside it, for an item that could be read.
    pub(super) fn make(&self, made: Result<Check, String>, live: Ask, stays: bool, right: bool, at: (i32, i32), cx: &mut Context<Self>) -> Option<Checked> {
        let view = self.make_view(made, live, stays, cx)?;
        let side = self.side_of(&view, cx);
        Some(Checked { view, side, right, at })
    }
    pub(super) fn side_of(&self, view: &View, cx: &mut Context<Self>) -> Option<Entity<Side>> {
        let View::Check(p) = view else { return None };
        let about = self.about(self.books.as_ref()?, &p.read(cx).item().clone())?;
        let folds = self.folds.clone();
        Some(cx.new(|cx| Side::new(about, folds, false, cx)))
    }
    /// What the window and its list say.
    pub(super) fn hear(&self, checked: &Checked, window: &mut Window, cx: &mut Context<Self>) -> Vec<Subscription> {
        let mut events = vec![self.listen(&checked.view, cx)];
        if let Some(side) = &checked.side { events.push(self.hear_side(side, window, cx)) }
        let View::Check(panel) = &checked.view else { return events };
        events.push(cx.subscribe_in(panel, window, |this: &mut Overlay, _, e: &PanelEvent, w, cx| match e {
            PanelEvent::Check(item) => this.check_related(item, false, w, cx),
            PanelEvent::Past => this.toggle_past(w, cx),
            PanelEvent::MapMods => this.open_tool(None, "woke-map-mods", &serde_json::Value::Null, w, cx),
            PanelEvent::Uniques(on) => if let Some(Open { shown: Shown::Window(Checked { side: Some(side), .. }), .. }) = &this.open { side.clone().update(cx, |s, cx| s.set_bases(on.clone(), cx)) },
            _ => {}
        }));
        let Some(books) = self.books.clone() else { return events };
        let mut shown = panel.read(cx).item().clone();
        events.push(cx.observe_in(panel, window, move |this, panel, w, cx| {
            let Some(Open { shown: Shown::Window(c), .. }) = &this.open else { return };
            let now = panel.read(cx).item().clone();
            if Arc::ptr_eq(&now, &shown) {
                // "Prices in" is picked in the window; the list follows.
                if let Some(s) = c.side.clone() { s.update(cx, |s, cx| s.set_unit(books.kit.unit(), cx)) }
                return;
            }
            // Another item in the same window (a unique was picked, a version): the list is for that one.
            shown = now;
            let view = c.view.clone();
            let side = this.side_of(&view, cx);
            let heard = side.as_ref().map(|s| this.hear_side(s, w, cx));
            this.judge(panel.read(cx).item().clone(), Some(&panel), side.as_ref(), w, cx);
            if let Some(Open { shown: Shown::Window(c), _events, .. }) = &mut this.open {
                c.side = side;
                _events.extend(heard);
                this.last = Some(c.clone());
            }
            cx.notify();
        }));
        events
    }
    /// The app's own calls, for the trade allowance under a check.
    pub(super) fn host_ask(&self) -> woke_panel::allowance::Ask {
        let host = self.host.clone();
        Arc::new(move |op, args| host.ask(op, args).and_then(Result::ok).and_then(|a| serde_json::from_str(&a).ok()))
    }
    /// The window for the item in `self.text`.
    /// `stays`: opened to be used, not only while the key is held.
    pub(super) fn make_view(&self, made: Result<Check, String>, live: Ask, stays: bool, cx: &mut Context<Self>) -> Option<View> {
        let kit = self.books.as_ref()?.kit.clone();
        let (league, market, pinned) = (self.played.league.to_string(), self.market.clone(), self.pinned);
        let web = self.web.read(cx).for_panel();
        let check = match made {
            Ok(c) if !league.is_empty() => c,
            other => {
                let (error, sources) = (other.err(), market.as_ref().map(|m| m.1.clone()));
                let ask = self.host_ask();
                let odd = cx.new(|cx| {
                    let mut odd = Odd::new(kit, &self.text, error.as_deref(), league, market.map(|m| m.0), sources.as_ref(), cx);
                    odd.frame.ask_with(ask);
                    odd.set_pinned(pinned, cx);
                    odd
                });
                return Some(View::Odd(odd));
            }
        };
        self.want_prices();
        let ask = self.host_ask();
        // The picture under the mouse at the key press, for which unique an unidentified one is.
        let host = self.host.clone();
        let art: woke_panel::ArtLook = Arc::new(move |args| host.ask("unid-art-guess", &args).and_then(Result::ok).and_then(|a| serde_json::from_str(&a).ok()).unwrap_or_default());
        let links = self.links(cx);
        let panel = cx.new(|cx| {
            let mut panel = Panel::new(kit, check, league, cx).with_web(web).with_art(art).with_unid(cx);
            panel = links.add(panel, cx);
            if let Some((m, s)) = market { panel = panel.with_market(m).with_prices(s, cx) }
            panel.frame.ask_with(ask);
            panel.set_pinned(pinned, cx);
            panel.stays_open(stays);
            match live { Ask::Now => panel.search(false, false, cx), Ask::Itself | Ask::Back { .. } => panel.begin(cx), Ask::Wanted => panel.begin_for(true, cx), Ask::No => {} }
            panel
        });
        // Also once the window is shut: a search is kept a moment after it was made.
        cx.subscribe(&panel, |this, _, e: &PanelEvent, cx| if matches!(e, PanelEvent::PastKept) { this.past_kept(cx) }).detach();
        Some(View::Check(panel))
    }
    /// The pin key: pins or unpins the window, or brings the last check back pinned.
    pub(super) fn pin_pressed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match self.open.as_ref().map(|o| &o.shown) {
            Some(Shown::Window(_)) => {
                self.set_pinned(!self.pinned, cx);
                // Unpinned from the game, nothing would close it later.
                if !self.pinned && !self.active { self.close(cx) }
            }
            Some(Shown::Card { text, item, mouse, card, .. }) => {
                let (text, item, at) = (text.clone(), item.clone(), *mouse);
                let span = card.read(cx).span();
                self.keep_span(span);
                let Some(made) = self.made_of(&text, &item) else { return };
                self.text = text;
                platform::send(Cmd::StopTrack);
                (self.pinned, self.hovered) = (true, false);
                self.open_window(made, at, false, Ask::Itself, Instant::now(), Duration::ZERO, window, cx);
            }
            Some(Shown::Rule { .. } | Shown::Ready) => {}
            None if self.carded.is_some() => {
                (self.pinned, self.hovered) = (true, false);
                self.uncard(false, window, cx);
            }
            None => {
                let Some(checked) = self.last.clone().filter(|_| self.last_seen()) else { return };
                self.back_again(&checked, window, cx);
                let events = self.hear(&checked, window, cx);
                self.show(Shown::Window(checked), events, Instant::now(), Duration::ZERO, window, cx);
                self.stand(cx);
                self.set_pinned(true, cx);
                self.hovered = false;
            }
        }
    }
    pub(super) fn set_pinned(&mut self, on: bool, cx: &mut Context<Self>) {
        let Some(Open { shown: Shown::Window(Checked { view, .. }), .. }) = &self.open else { return };
        let view = view.clone();
        self.lent &= on;
        (self.pinned, self.leaves) = (on, !on && !self.active);
        view.set_pinned(on, cx);
        // The dock goes with it, and an open menu of it would still take the next Escape.
        if !on { self.dock.update(cx, |d, cx| d.close_popup(cx)) }
        platform::send(Cmd::StopTrack);
        // Unpinned by a click the overlay is in use, so the game taking focus back closes it.
        (self.used, self.hovered) = (!on || self.used, true);
        self.feel();
        cx.notify();
    }
    /// Resting the mouse on a pinned window hands it the mouse, as today; leaving gives it
    /// back, unless you opened the overlay yourself. The keyboard stays the game's until a box to type in is clicked (`typed_in`).
    pub(super) fn hover(&mut self, on: bool, cx: &mut Context<Self>) {
        self.hovered = on;
        cx.notify();
        let Some(asked) = self.rest.mouse(on) else {
            if self.active && self.lent { self.say_who("left"); platform::send(Cmd::FocusGame) } else if self.leaves { return self.close(cx) }
            return self.feel()
        };
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_millis(250)).await;
            let _ = this.update(cx, |this, _| if this.rest.rested(asked) { this.feel() });
        }).detach();
    }
    /// A click on the pinned window while you play. In a box to type in the overlay gets the
    /// keyboard, once the click is over and the box is drawn; the game has it again when the
    /// mouse leaves the window.
    pub(super) fn typed_in(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.active || !self.rest.takes() || !self.pinned { return }
        cx.spawn_in(window, async move |this, cx| {
            cx.background_executor().timer(Duration::from_millis(50)).await;
            let _ = this.update_in(cx, |this, w, _| if !this.active && this.pinned && this.rest.takes() && w.context_stack().iter().any(|c| c.contains("Field")) { this.boxed = true; platform::open_overlay_now() });
        }).detach();
    }
    /// The key with no item under the mouse: the last check comes back as it was left, to be used.
    pub(super) fn reopen(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.carded.is_some() { return self.uncard(true, window, cx) }
        let Some(checked) = self.last.clone() else { return };
        window.focus(&self.keys, cx);
        self.back_again(&checked, window, cx);
        let events = self.hear(&checked, window, cx);
        self.show(Shown::Window(checked), events, Instant::now(), Duration::ZERO, window, cx);
        self.stand(cx);
        platform::open_overlay_now();
        cx.notify();
    }
    /// There is a check to bring back. One that couldn't be read is none, as today.
    pub(super) fn last_seen(&self) -> bool { self.carded.is_some() || self.last.is_some() && self.item.is_some() }
    /// The small card's item comes back as the window: the spot it was at is gone with the mouse.
    pub(super) fn uncard(&mut self, focus: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.books.is_none() { return }
        let Some((text, item, at, locked)) = self.carded.take() else { return };
        let Some(made) = self.made_of(&text, &item) else { return };
        self.text = text;
        window.focus(&self.keys, cx);
        self.open_window(made, at, focus, Ask::Back { locked }, Instant::now(), Duration::ZERO, window, cx);
    }
    /// How far from the screen's edge the window stands, unscaled.
    pub(super) fn gap(&self) -> f32 { self.rect.h as f32 / self.scale * SIDE_PANEL }
    /// The window's place with the list beside it, or moving onto that would close them.
    /// It ends short of where the item was checked, which stays the game's.
    pub(super) fn reach(&self, right: bool, from: i32) -> Rect {
        let (mut a, right) = (self.area(right), self.standing(right).right);
        let (column, clear) = ((SIDE_COLUMN * self.check_zoom() * self.scale) as i32, (40. * self.scale) as i32);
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
    /// The widest part of the screen beside the window and its list, for the trade site.
    pub(super) fn beside(&self, cx: &App) -> Rect {
        let (right, list) = match &self.open {
            Some(Open { shown: Shown::Window(c), .. }) => (c.right, self.past.is_some() || c.side.as_ref().is_some_and(|s| !s.read(cx).is_empty())),
            _ => (false, false),
        };
        let (all, window) = (self.rect, self.area(right));
        let column = if list { (SIDE_COLUMN * self.check_zoom() * self.scale) as i32 } else { 0 };
        let (mut before, mut after) = (window.x - all.x, all.x + all.w - window.x - window.w);
        *(if self.standing(right).right { &mut before } else { &mut after }) -= column;
        if before > after { Rect { w: before, ..all } } else { Rect { x: all.x + all.w - after, w: after, ..all } }
    }
    /// The instant card or its lists are laid out: the mouse can move into them from the item.
    pub(super) fn placed(&mut self, screen: Size<Pixels>, cx: &mut Context<Self>) {
        let (scale, rect) = (self.scale, self.rect);
        let Some(Open { shown: Shown::Card { mouse, size, side, side_size, .. }, .. }) = &self.open else { return };
        let mouse = point(px((mouse.0 - rect.x) as f32 / scale), px((mouse.1 - rect.y) as f32 / scale));
        let on = drawn::beside(mouse, size.get(), side_size.get(), px(CARD_GAP * look::now().ui_zoom()), screen);
        side.clone().update(cx, |s, cx| s.set_reach(size.get().height / look::now().ui_zoom(), cx));
        let mut area = instant_area(mouse, on.all.origin, on.all.size);
        // A menu open on it counts as the card, wherever it reaches.
        if let Some(at) = side.read(cx).menu_at() {
            let room = Size::new(px(430.), px(200.));
            area = area.union(&Bounds::new(point(at.x.min(screen.width - room.width).max(px(0.)), at.y.min(screen.height - room.height).max(px(0.))), room));
        }
        let hold = self.hold();
        let real = |v: Pixels| (f32::from(v) * scale) as i32;
        let area = Rect { x: rect.x + real(area.origin.x), y: rect.y + real(area.origin.y), w: real(area.size.width), h: real(area.size.height) };
        if let Some(Open { shown: Shown::Card { mouse, tracked, focus, .. }, .. }) = &mut self.open && !*focus && tracked.as_ref() != Some(&area) {
            platform::send(Cmd::Track { from: *mouse, area, also: None, close_px: 40. * scale as f64, hold, rolls: false });
            *tracked = Some(area);
        }
        cx.notify();
    }
}
