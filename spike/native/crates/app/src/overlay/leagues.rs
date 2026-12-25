//! Which league is priced in: last launch's until the game's list is read, then the pick.
use super::{Ask, Checked, Open, Overlay, Shown, View, settings_game};
use gpui::{Context, Window};
use std::time::Duration;
use woke_net::trade::leagues::Leagues;
use woke_settings::played::Played;
use woke_panel::{Banner, LeagueAct};

impl Overlay {
    pub(super) fn start_leagues(&mut self, poe2: bool, cx: &mut Context<Self>) {
        self.leagues = Some(Leagues::new(poe2, woke_choices::league(&self.settings.borrow().value, poe2)));
        self.leagues_read = false;
        self.played = Played::new(settings_game(self.game), "");
        self.use_league(cx);
        self.read_leagues(cx);
    }
    /// Reads the list now, and again when the answer says to.
    fn read_leagues(&mut self, cx: &mut Context<Self>) {
        let Some((market, _)) = &self.market else { return };
        let client = market.client.clone();
        self.asking = true;
        self.reading = Some(cx.spawn(async move |this, cx| {
            let answer = client.leagues().await;
            let now = client.now();
            let wait = this.update(cx, |this, cx| {
                this.asking = false;
                let read = this.leagues_read;
                this.leagues_read |= answer.is_ok();
                let Some(l) = &mut this.leagues else { return None };
                if let Err(e) = &answer && this.log { println!("leagues: {e}") }
                // Computers that start together don't all ask together.
                let spread = (now / 7.).fract();
                let wait = if read { l.checked(answer, now, spread) } else { l.loaded(answer, now, spread) };
                this.keep_league(cx);
                this.use_league(cx);
                Some(wait)
            });
            let Ok(Some(ms)) = wait else { return };
            cx.background_executor().timer(Duration::from_millis(ms.max(1000.) as u64)).await;
            let _ = this.update(cx, |this, cx| this.read_leagues(cx));
        }));
        self.stand(cx);
    }
    /// Settings, the setup window and the pages read the league from the settings.
    fn keep_league(&mut self, cx: &mut Context<Self>) {
        let Some(l) = &self.leagues else { return };
        if !woke_choices::keep_league(&mut self.settings.borrow_mut().value, l.poe2, &l.saved) { return }
        self.save_settings();
        self.tools.read(cx).told();
    }
    /// The settings changed: a league picked there is the one priced in.
    pub(super) fn follow_league(&mut self, cx: &mut Context<Self>) {
        let Some(l) = &mut self.leagues else { return };
        let theirs = woke_choices::league(&self.settings.borrow().value, l.poe2);
        // The list was refreshed in Settings and has one more: read here too, once for each new name.
        let new = theirs.list.iter().any(|id| !l.list.iter().any(|m| m.id == *id) && !self.leagues_seen.contains(id));
        let picked = theirs.league_id;
        if new && self.leagues_read && !self.asking {
            self.leagues_seen = theirs.list;
            let me = cx.weak_entity();
            cx.defer(move |cx| { let _ = me.update(cx, |this, cx| this.read_leagues(cx)); });
        }
        // None there is a page that hasn't read the list yet.
        if picked.is_none() || picked == l.saved.league_id { return }
        l.saved.league_id = picked;
        self.use_league(cx);
    }
    /// Prices in the picked league, once there is one.
    fn use_league(&mut self, cx: &mut Context<Self>) {
        let Some(l) = &self.leagues else { return };
        let leagues: Vec<String> = l.list.iter().map(|l| l.id.clone()).collect();
        let start = l.started_at();
        let played = self.now_played();
        let other = !played.same_place(&self.played);
        if let Some((market, s)) = &mut self.market {
            s.leagues = leagues.into();
            s.league_start = start;
            if !played.league.is_empty() {
                market.prices.play(&played);
                if other { market.prices.want() }
            }
        }
        if other {
            if self.log { println!("league: {}", played.league) }
            self.played = played;
            self.know_items();
            self.marks_clear(cx);
            // From one private league to another no price changes, which else tells the filter.
            self.loot_prices(cx);
            // Once what is running now is done: the window can't be reached from here.
            if let Some(win) = self.win {
                let me = cx.weak_entity();
                cx.defer(move |cx| { let _ = win.update(cx, |_, w, cx| me.update(cx, |this, cx| this.league_changed(w, cx))); });
            }
        }
        self.see_played();
        self.league_play(cx);
        self.stand(cx);
    }
    pub(super) fn banner(&self) -> Option<Banner> {
        let l = self.leagues.as_ref()?;
        if let (Some(offer), Some(selected)) = (&l.offer, l.selected()) { return Some(Banner::Offer { offer: offer.clone(), selected: selected.into() }) }
        match (l.list.is_empty(), l.error.is_some()) {
            (true, _) if self.asking => Some(Banner::Loading),
            (true, true) => Some(Banner::Failed),
            (false, true) => Some(Banner::Stale),
            _ => None,
        }
    }
    pub(super) fn pick_league(&mut self, id: &str, cx: &mut Context<Self>) {
        let Some(l) = &mut self.leagues else { return };
        l.saved.league_id = Some(id.into());
        self.keep_league(cx);
        self.use_league(cx);
    }
    pub(super) fn league_act(&mut self, act: LeagueAct, cx: &mut Context<Self>) {
        match act {
            LeagueAct::Retry => self.read_leagues(cx),
            LeagueAct::Browser => self.open_link("https://www.pathofexile.com/api/leagues?type=main&realm=pc", cx),
            LeagueAct::Take | LeagueAct::Stay => {
                let Some(l) = &mut self.leagues else { return };
                l.settle_offer(act == LeagueAct::Take);
                self.keep_league(cx);
                self.use_league(cx);
            }
        }
    }
    /// The check on screen, and the last one, which the keys bring back, learn of the league now picked. They stay
    /// as they were, in the league they were checked in, and search nothing. One there was no league for is made now.
    fn league_changed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let up = match &self.open { Some(Open { shown: Shown::Window(c), fade: Some(_), .. }) => Some(c.clone()), _ => None };
        let (league, sources) = (self.played.league.to_string(), self.market.as_ref().map(|(_, s)| s.clone()));
        let mut told: Option<gpui::EntityId> = None;
        for c in up.iter().chain(&self.last) {
            let View::Check(p) = &c.view else { continue };
            if league.is_empty() || told.replace(p.entity_id()) == Some(p.entity_id()) { continue }
            let (start, leagues) = sources.as_ref().map_or((None, Default::default()), |s| (s.league_start, s.leagues.clone()));
            p.update(cx, |p, cx| p.set_league(&league, start, leagues, cx));
            if let Some(s) = &c.side { s.update(cx, |s, cx| s.set_league(&league, start, cx)) }
        }
        let seen = up.is_some();
        if let Some(c) = up.as_ref().filter(|c| !league.is_empty() && matches!(c.view, View::Check(_))) {
            self.judge_checked(c, window, cx);
            return cx.notify();
        }
        // The small card's item is checked anew as it comes back.
        let shut = self.last.clone().filter(|c| self.carded.is_none() && self.item.is_some() && (league.is_empty() || matches!(c.view, View::Odd(_))));
        let Some(Checked { view, right, at, .. }) = up.or(shut) else { return };
        let unit = match &view { View::Check(p) => Some(p.read(cx).currency()), View::Odd(_) => None };
        let Some(books) = self.books.clone() else { return };
        let made = match &self.item { Some(i) => books.check_in(i.clone(), &league, unit), None => books.check(&self.text, &league) };
        // On screen without a league, it is a new check now.
        let ask = if seen && self.item.is_some() && matches!(view, View::Odd(_)) { Ask::Itself } else { Ask::No };
        let Some(checked) = self.make(made, ask, !seen || self.active || self.pinned, right, at, cx) else { return };
        self.last = Some(checked.clone());
        if !seen { return }
        self.judge_checked(&checked, window, cx);
        let events = self.hear(&checked, window, cx);
        if let Some(open) = &mut self.open { (open.shown, open._events) = (Shown::Window(checked), events) }
        self.stand(cx);
        cx.notify();
    }
}
