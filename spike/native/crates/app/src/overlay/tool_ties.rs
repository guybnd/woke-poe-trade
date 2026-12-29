//! The tools and the dock: what opens them, what they ask of the app, and links and sign-ins from any of them.
use super::*;

impl Overlay {
    pub(super) fn docked(&mut self, e: &DockEvent, window: &mut Window, cx: &mut Context<Self>) {
        match e {
            DockEvent::Changed => {
                self.save_settings();
                self.apply_settings(cx);
                self.tools.read(cx).told();
            }
            DockEvent::Open { id, kind } => self.open_tool(Some(*id), kind, &serde_json::Value::Null, window, cx),
            DockEvent::Close { id, kind } if opens(kind) == Opens::Native => self.shut_from_dock(*id, cx),
            DockEvent::Close { id, kind } if READY.contains(&kind.as_str()) => self.tools.update(cx, |t, cx| t.set(*id, false, cx)),
            DockEvent::Close { kind, .. } => if kind == "woke-loot-filter" { self.shut_loot(cx) },
            DockEvent::Settings(kind) => self.open_settings(kind, cx),
            DockEvent::Search(text) => self.search_for(text, cx),
            DockEvent::Near(kind) => if kind == "woke-loot-filter" { self.filter_from_play("near", "", window, cx) },
            DockEvent::Peek { id, kind } => self.next_time(*id, kind, cx),
            DockEvent::Page(what) => self.dock_page(what, cx),
            DockEvent::Paste(text) => {
                let at = self.beside_dock(window, cx);
                self.check_asked(text.clone(), serde_json::Value::Null, at, window, cx);
            }
        }
        cx.notify();
    }
    /// The place of a check that no item on the screen is for.
    pub(super) fn beside_dock(&self, window: &Window, cx: &App) -> (i32, i32) { (self.rect.x + if self.dock.read(cx).stands_right(window) { self.rect.w } else { 0 }, self.rect.y) }
    /// Every way to open a tool ends here: `id` is its window's, when it has one saved.
    /// `to`: where in it, for a window of ours.
    pub(super) fn open_tool(&mut self, id: Option<i64>, kind: &str, to: &serde_json::Value, window: &mut Window, cx: &mut Context<Self>) {
        let id = id.or_else(|| self.settings.borrow().widget(kind)["wmId"].as_i64());
        match (opens(kind), id) {
            (Opens::Native, Some(id)) => return self.open_own(id, to, window, cx),
            (Opens::Search, _) => { if self.search.up { self.search_focus(window, cx) } else { self.open_search("", woke_search_box::By::Click, window, cx) } return }
            (Opens::Native, None) => { let id = self.new_own(kind, cx); return self.open_own(id, to, window, cx) }
            (Opens::Page, Some(id)) => return self.open_page_tool(id, cx),
            (Opens::Filter, _) => { self.open_loot_at(None, window, cx); return self.keys_here(cx) }
            _ => {}
        }
        // It has no window that could be open.
        if let Some(id) = id { self.settings.borrow_mut().set_open(id, false); self.save_settings() }
        if opens(kind) == Opens::Settings { self.open_settings(kind, cx) } else { self.other(kind, cx) }
    }
    /// The settings window, on the page of a tool that has no window of its own.
    pub(super) fn open_settings(&mut self, kind: &str, cx: &mut Context<Self>) {
        let page = self.settings.borrow().book().modules.iter().find(|m| m.widgets.iter().any(|w| w == kind)).map(|m| m.id.clone());
        self.settings_page(page.as_deref(), cx);
    }
    pub(super) fn settings_page(&mut self, page: Option<&str>, cx: &mut Context<Self>) { self.settings_at(serde_json::json!({ "page": page }), cx) }
    /// The settings window, at `{ "page" }`, `{ "page", "find" }` (a row on it) or `{ "widget" }` (the page of
    /// that tool). Once what is running now is done: the window can't be reached from here.
    pub(super) fn settings_at(&mut self, at: serde_json::Value, cx: &mut Context<Self>) {
        let (Some(win), Some(id)) = (self.win, self.settings.borrow().widget("settings")["wmId"].as_i64()) else { return };
        let me = cx.weak_entity();
        cx.defer(move |cx| { let _ = win.update(cx, |_, w, cx| me.update(cx, |this, cx| this.open_own(id, &at, w, cx))); });
    }
    /// What a page asks of the overlay.
    pub(super) fn asked(&mut self, said: &Said, window: &mut Window, cx: &mut Context<Self>) {
        if platform::page_asked(said) { return }
        match said {
            Said::OpenOverlay => platform::open_overlay_now(),
            Said::ShowMe { kind, spot, .. } if kind == "woke-loot-filter" => {
                self.open_loot_at(None, window, cx);
                if let Some(e) = &self.loot { e.update(cx, |e, cx| e.show_me(spot, cx)) }
            }
            Said::Search { text, typed: true } => self.search_letters(text, window, cx),
            Said::Search { text, .. } => self.open_search(text, woke_search_box::By::Click, window, cx),
            Said::FilterKey(what) => self.filter_key(what, window, cx),
            Said::ToolKey(target) => if !self.host.features.key(target) { self.other(target, cx) },
            Said::FilterTakes(items) => self.filter_takes(items.clone(), cx),
            Said::ShowMe { kind, id, tab, spot, saved } => self.open_tool(self.own_id(*id, kind), kind, &serde_json::json!({ "tab": tab, "spot": spot, "saved": saved }), window, cx),
            Said::Lookup { site, item, right } => self.page_of(site, item, *right, cx),
            Said::OpenNative { kind, id, to } => self.open_tool(self.own_id(*id, kind), kind, to, window, cx),
            Said::PriceCheck { clipboard, item, at, listing, .. } => {
                self.reprice = listing.clone().map(|id| (id, Instant::now()));
                let at = (self.rect.x + at[0] as i32, self.rect.y + at[1] as i32);
                self.check_asked(clipboard.clone(), item.clone(), at, window, cx);
            }
            Said::PickedFile => self.notices.left_open.pick(),
            Said::Look(all, heard) => self.host.page_looks(all, *heard),
            Said::Alert { title, body } => { self.say(format!("price alert: {title}: {body}")); crate::tray::say(title, body) }
            Said::Quit => self.end(false, cx),
            Said::Restart => self.end(true, cx),
            // Only which: it may hold what the player typed or copied.
            said => self.say(format!("not in the native app yet: {}", format!("{said:?}").split(|c: char| !c.is_alphanumeric()).next().unwrap_or_default())),
        }
    }
    /// News from the settings' keeper.
    pub(super) fn told(&mut self, word: Word, cx: &mut Context<Self>) {
        match word {
            Word::Settings => {
                {
                    let mut s = self.settings.borrow_mut();
                    // The setup window doesn't know which windows are open here.
                    let open: Vec<i64> = s.widgets().iter().filter(|w| w["wmWants"] == "show").filter_map(|w| w["wmId"].as_i64()).collect();
                    // As they are now: another save may have followed the one this is about.
                    s.value = self.host.take_settings(&s.value);
                    let all: Vec<i64> = s.widgets().iter().filter_map(|w| w["wmId"].as_i64()).collect();
                    for id in all { s.set_open(id, open.contains(&id)) }
                }
                self.apply_settings(cx);
                // "Price check window size" is one of them.
                self.stand(cx);
                self.tools.read(cx).told();
                self.dock.update(cx, |_, cx| cx.notify());
            }
            Word::Restart => self.end(true, cx),
            Word::Quit => self.end(false, cx),
            Word::OpenSettings => { platform::send(Cmd::OpenFromMenu); self.open_settings("settings", cx) }
            // It reads files and starts a browser.
            Word::OpenSetup => { let host = self.host.clone(); cx.background_spawn(async move { host.setup.open_setup() }).detach() }
            Word::Page(said) => match said {
                Said::Quit => self.end(false, cx),
                Said::Restart => self.end(true, cx),
                said => { platform::page_asked(&said); }
            },
            Word::OpenTab => { let host = self.host.clone(); cx.background_spawn(async move { host.open_tab() }).detach() }
            Word::TabLink => { let host = self.host.clone(); cx.background_spawn(async move { host.copy_tab_link() }).detach() }
            Word::OpenFolder => {
                use woke_pages::desk::Desk as _;
                // The settings are in its apt-data, the log beside that.
                if let Err(e) = woke_pages::desk::Windows.open_folder(&paths::kept()) { self.say(e) }
            }
            Word::ResetKey => {
                self.settings.borrow_mut().value["overlayKey"] = crate::tray::FIRST_KEY.into();
                self.save_settings();
                self.apply_settings(cx);
                self.tools.read(cx).told();
                crate::tray::say("Overlay key reset", &format!("Press {} in game to open the overlay.", crate::tray::FIRST_KEY));
            }
            Word::TakeOver => { woke_setup::takeover::ask(&paths::kept()); self.end(true, cx) }
            Word::Tips => if self.keep_tips() { self.save_settings(); self.tools.read(cx).told() },
            Word::Look => self.looks_changed(cx),
            Word::SetupWindow => setup::open(&self.host, cx),
            Word::ShutSetup => setup::shut(cx),
            Word::Prefs => { self.apply_prefs(cx); self.before_game(cx) }
            Word::Reader(on) => if std::mem::replace(&mut self.settings.borrow_mut().reader, on) != on {
                self.look_for_character(cx);
                self.apply_settings(cx);
                self.dock.update(cx, |_, cx| cx.notify());
            }
            Word::Update(state) => {
                let (fetching, waits) = (woke_install::update::fetching(&state), woke_install::update::waiting(&state));
                // Further along is its icon's alone: nothing else draws again for each percent.
                let only_further = fetching.as_ref().is_some_and(|f| f.1.is_some());
                let update = fetching.map(|(version, part)| serde_json::json!({ "version": version, "part": part })).or(waits.map(|(version, _)| serde_json::json!({ "version": version, "ready": true })));
                self.play.icons.update(cx, |p, cx| p.tell("update", "state", &update.unwrap_or_default(), cx));
                if only_further { return }
                self.notices.update = woke_install::update::waiting(&state).map(|(version, when)| notices::Update { version, when });
                self.notices.there_is = woke_install::update::there_is(&state).map(|(there, then)| (there.into(), then.into()));
                self.stand(cx);
                cx.notify();
            }
            Word::LogOpened => self.read_back(cx),
            Word::Zones(lines) => { self.moved = true; self.zones(&lines, cx); self.play.icons.update(cx, |p, cx| p.log(&lines, cx)) }
            Word::Scan(said) => self.marks_heard(&said, cx),
            Word::Signed(is) => self.signed(is, cx),
            Word::Account(who) => self.account_is(who, cx),
            Word::Character(status) => self.loot_character(&status, cx),
            Word::MapMods(c) => self.keep_maps(&c.0, &c.1, cx),
            Word::Over(what) => self.marks_told(&what, cx),
            // `to` is for a window of ours: a page opens as it was.
            Word::Open(kind, id, to) => self.open_later(self.own_id(id, &kind), &kind, to, cx),
            Word::Show(kind) => self.show_later(&kind, cx),
            Word::Marks(target) => { self.marks_key(&target, cx); }
            Word::Note(text, stays) => self.note_at(text, stays, woke_dock::play::notes::Place::Foot, None, cx),
            Word::PricesAgain => if let Some((m, _)) = &self.market { m.prices.again() },
            Word::Log(line) => self.say(line),
        }
    }
    /// A tool's own key: over the game it opens, and shuts again.
    pub(super) fn toggle_tool(&mut self, id: i64, cx: &mut Context<Self>) {
        let open = self.active && self.settings.borrow_mut().widget_by_id(id).is_some_and(|w| w["wmWants"] == "show") && self.windows_seen() && self.by_itself(cx).is_none();
        if open { self.tools.update(cx, |t, cx| t.set(id, false, cx)) } else { self.open_page_tool(id, cx) }
        if !open { platform::open_overlay_now() }
    }
    /// The other tools show beside the dock: not over a price check, unless that is pinned.
    pub(super) fn see_tools(&self, screen: Size<Pixels>, cx: &mut Context<Self>) {
        let on = self.dock_up();
        let loot = self.loot_up.as_ref().filter(|_| self.loot_seen(cx)).map(|_| self.loot_standing(screen));
        let menu = self.loot_up.as_ref().filter(|_| self.loot_seen(cx)).and_then(|w| w.editor.read(cx).popup_at(cx));
        let seen = self.windows_seen();
        let play = self.stays_seen();
        let aside = self.put_aside();
        let own = self.windows.update(cx, |w, cx| { w.put_aside(aside, cx); w.see_or_play(seen, play, cx); if seen { w.cover(cx) } else { vec![] } });
        if !own.is_empty() { self.windows_used.set(true) }
        // The page's windows make way for the scan area's box, all of them: it's moved anywhere.
        let area = self.area_drawn(cx).map(|_| Bounds::new(Point::default(), screen));
        let front = loot.into_iter().chain(area).chain(menu).chain(own).chain(self.dock.read(cx).popup_at().filter(|_| !self.hidden));
        let real = |b: Bounds<Pixels>| [b.origin.x, b.origin.y, b.size.width, b.size.height].map(|v| (f32::from(v) * self.scale).round() as i32);
        let (front, over) = (front.map(real).collect(), self.steps_at(cx).into_iter().chain(self.play.icons.read(cx).front().iter().copied()).map(real).collect());
        // Out of sight nothing draws that would say so. Opened again they are where they get drawn, not before.
        if !seen { woke_window::site::place(&[], cx); self.sites_at.borrow_mut().clear() }
        let sites = if seen { self.sites_at.borrow().clone() } else { vec![] };
        self.tools.update(cx, |t, cx| { t.under(front); t.under_always(over); let any = !sites.is_empty(); t.own(sites, !on); t.show(on || any, cx) });
    }
    pub(super) fn tool_said(&mut self, e: &ToolsEvent, window: &mut Window, cx: &mut Context<Self>) {
        match e {
            ToolsEvent::ToGame => self.leave(cx),
            // As in a site.
            ToolsEvent::Escape => if !self.window_back_out(window, cx) { self.escape(cx) },
            ToolsEvent::Changed => { self.see_typed(); self.save_settings(); self.apply_settings(cx); self.stand(cx); self.dock.update(cx, |_, cx| cx.notify()) }
            ToolsEvent::Saved => self.host.flushed(),
            ToolsEvent::Asked(said) => self.asked(said, window, cx),
            ToolsEvent::SitesReady => { self.page_is_up(cx); woke_window::site::ready(cx); cx.notify() }
            ToolsEvent::Site(id, heard) => self.site_said(*id, heard, window, cx),
            ToolsEvent::Link(url) => if woke_pages::desk::is_web(url) { woke_ui::open_link(url, cx) },
            ToolsEvent::Slow(name) => self.opening(name.as_deref(), cx),
            ToolsEvent::Dock(icons) => {
                if icons["kind"] == "notes" { return self.page_notes(icons, cx) }
                self.marks_told(icons, cx);
                // Not about the icons.
                if icons["kind"].is_string() { return self.playing(cx) }
                self.play.icons.update(cx, |p, cx| p.from_page(icons.clone(), cx));
            }
            ToolsEvent::Quiet => self.rest_after(Duration::ZERO, cx),
            ToolsEvent::Log(line) => self.say(line.clone()),
        }
        self.playing(cx);
    }
    /// The trade site beside the window, if the player wants that, else in their browser.
    pub(super) fn open_link(&mut self, url: &str, cx: &mut Context<Self>) {
        if !matches!(&self.open, Some(Open { shown: Shown::Window(_), .. })) || self.by_itself(cx).is_some() || !self.web.read(cx).for_panel().builtin { return woke_ui::open_link(url, cx) }
        let at = self.beside(cx);
        let seen = self.trade_seen(cx);
        self.web.update(cx, |w, _| w.browse(url, at, seen));
        if !seen { self.note("The trade site opens once you close the steps for your new filter.", cx) }
        // From a pinned check while you play: the site is there with the overlay only.
        if !self.active { platform::open_overlay_now() }
    }
    /// The sign-in ended: the listings it was for, if they still stand, are asked for again.
    pub(super) fn signed_in(&mut self, how: SignIn, cx: &mut Context<Self>) {
        let Some(panel) = self.signing_in.take().and_then(|p| p.upgrade()) else { return };
        if !matches!(&self.last, Some(Checked { view: View::Check(p), .. }) if *p == panel) { return }
        panel.update(cx, |p, cx| p.signed_in(how, cx));
        // The window that had the keyboard is gone.
        if self.open.is_some() && how == SignIn::Done { platform::open_overlay_now() }
    }
}
