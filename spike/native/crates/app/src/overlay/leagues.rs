//! Which league is priced in: last launch's until the game's list is read, then the pick.
use super::place::{load, save};
use super::{Checked, Open, Overlay, Shown};
use gpui::{Context, Window};
use std::time::Duration;
use woke_net::trade::leagues::{Leagues, Saved};
use woke_panel::{Banner, LeagueAct};

fn file(poe2: bool) -> &'static str { if poe2 { "poe2/leagues.json" } else { "poe1/leagues.json" } }

impl Overlay {
    pub(super) fn start_leagues(&mut self, poe2: bool, cx: &mut Context<Self>) {
        self.leagues = Some(Leagues::new(poe2, load::<Saved>(file(poe2)).unwrap_or_default()));
        self.leagues_read = false;
        self.league.clear();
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
                save(file(l.poe2), &l.saved);
                this.use_league(cx);
                Some(wait)
            });
            let Ok(Some(ms)) = wait else { return };
            cx.background_executor().timer(Duration::from_millis(ms.max(1000.) as u64)).await;
            let _ = this.update(cx, |this, cx| this.read_leagues(cx));
        }));
        self.stand(cx);
    }
    /// Prices in the picked league, once there is one.
    fn use_league(&mut self, cx: &mut Context<Self>) {
        let Some(l) = &self.leagues else { return };
        let (picked, start, poe2) = (l.selected().unwrap_or_default().to_string(), l.started_at(), l.poe2);
        // None: poe.ninja has no prices for it, and isn't asked.
        let priced = l.popular().map(String::from);
        if let Some((market, s)) = &mut self.market {
            s.leagues = l.list.iter().map(|l| l.id.clone()).collect::<Vec<_>>().into();
            s.league_start = start;
            if !picked.is_empty() {
                market.prices.set_league(priced.as_deref(), poe2);
                if picked != self.league { market.prices.want() }
            }
        }
        if picked != self.league {
            if self.log { println!("league: {picked}") }
            self.league = picked;
            // Once what is running now is done: the window can't be reached from here.
            if let Some(win) = self.win {
                let me = cx.weak_entity();
                cx.defer(move |cx| { let _ = win.update(cx, |_, w, cx| me.update(cx, |this, cx| this.start_over(w, cx))); });
            }
        }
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
        save(file(l.poe2), &l.saved);
        self.use_league(cx);
    }
    pub(super) fn league_act(&mut self, act: LeagueAct, cx: &mut Context<Self>) {
        match act {
            LeagueAct::Retry => self.read_leagues(cx),
            LeagueAct::Browser => self.open_link("https://www.pathofexile.com/api/leagues?type=main&realm=pc", cx),
            LeagueAct::Take | LeagueAct::Stay => {
                let Some(l) = &mut self.leagues else { return };
                l.settle_offer(act == LeagueAct::Take);
                save(file(l.poe2), &l.saved);
                self.use_league(cx);
            }
        }
    }
    /// The open window's check again, in the league now picked. It doesn't search by itself.
    fn start_over(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(Open { shown: Shown::Window(Checked { right, at, .. }), fade: Some(_), .. }) = &self.open else { return };
        let (right, at) = (*right, *at);
        let Some(books) = self.books.clone() else { return };
        let made = match &self.item { Some(i) => books.check_item((**i).clone(), &self.league), None => books.check(&self.text, &self.league) };
        let Some(checked) = self.make(made, None, right, at, cx) else { return };
        let events = self.hear(&checked, window, cx);
        self.last = Some(checked.clone());
        if let Some(open) = &mut self.open { (open.shown, open._events) = (Shown::Window(checked), events) }
        self.stand(cx);
        cx.notify();
    }
}
