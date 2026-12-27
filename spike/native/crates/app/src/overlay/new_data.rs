//! Newer items and mods while the app runs, for a new league: asked for, tried
//! out and read away from this thread, and used at a moment nothing is open.
//! An open check keeps the data it was made with.
use super::{Ask, Books, Checked, Overlay, internet};
use crate::paths;
use gpui::{AppContext as _, Context};
use std::path::PathBuf;
use std::sync::{Arc, LazyLock};
use std::time::Duration;
use woke_core::Game;
use woke_filter_ui::store::now;
use woke_live::{FIRST_CHECK_MS, FIRST_LOOK_MS, SAMPLES, Sets, next_check};
use woke_net::http::Transport;
use woke_panel::View;

/// How often it looks whether it's time, or whether nothing is open.
const TICK: Duration = Duration::from_secs(30);
const QUIET: Duration = Duration::from_secs(2);

static SETS: LazyLock<Sets> = LazyLock::new(|| {
    // Only asked for once a check is due.
    let http: LazyLock<Option<Arc<dyn Transport>>> = LazyLock::new(|| internet(false));
    Sets::new(&paths::data(), &paths::kept(), Arc::new(move |r| http.as_ref().ok_or("No connection")?.send(r)))
});

/// The newest data there is, for the start. The app's own whenever that one doesn't read.
pub(super) fn read(game: Game) -> Result<Arc<Books>, String> {
    let newer = SETS.now(game).and_then(|set| match Books::read_at(set.root.clone(), Some(set.clone()), game) {
        Ok(b) => Some(b),
        Err(_) => { SETS.drop_set(&set); None }
    });
    newer.map_or_else(|| Books::read(game), Ok).map(Arc::new)
}
/// The same for a set just made: all of it read, so the next check is as quick as the last.
fn ready(set: woke_live::Set, game: Game) -> Result<Arc<Books>, String> {
    let books = Books::read_at(set.root.clone(), Some(set), game)?;
    books.read_tiers()?;
    books.check(&SAMPLES[usize::from(game == Game::Poe2)].replace('\r', ""), "Standard")?;
    Ok(Arc::new(books))
}

impl Overlay {
    /// The folder the data in use is from.
    pub(super) fn root(&self) -> PathBuf { self.books.as_ref().map_or_else(paths::data, |b| b.root.clone()) }
    pub(super) fn use_books(&mut self, books: Arc<Books>, cx: &mut Context<Self>) {
        // What tooltips and charts read of the last data goes with it.
        woke_panel::item_tip::set_data_root(books.root.clone());
        woke_panel::chart::read_patches(cx);
        if let Some((market, _)) = &self.market { market.prices.read_from(books.root.join("data")) }
        if crate::features::data_is(super::settings_game(self.game), &books.root) { self.host.features.told(woke_feature::topics::DATA, &serde_json::Value::Null) }
        if let Some(set) = &books.set { self.say(format!("data: version {}", set.version)) }
        crate::items::are(&books.kit.data);
        self.windows.update(cx, |w, cx| w.use_data(Some(books.kit.data.clone()), cx));
        self.books = Some(books);
        self.apply_choices(cx);
        self.offer_build();
        self.search_anew(cx);
    }

    /// Asks now and then for as long as this game runs.
    pub(super) fn look_for_data(&mut self, cx: &mut Context<Self>) {
        let (game, offline) = (self.game, self.offline);
        self.newer = Some(cx.spawn(async move |this, cx| {
            // A download of the last run, or one from before an update of the app.
            cx.background_executor().timer(Duration::from_millis(FIRST_LOOK_MS as u64)).await;
            let Ok(set) = this.update(cx, |this, _| this.books.as_ref().and_then(|b| b.set.clone())) else { return };
            let sound = cx.background_spawn(async move { set.is_none_or(|s| { let ok = SETS.is_sound(&s); if !ok { SETS.drop_set(&s) } ok }) }).await;
            if !Self::take_new_data(&this, game, false, !sound, cx).await || offline { return }
            cx.background_executor().timer(Duration::from_millis((FIRST_CHECK_MS - FIRST_LOOK_MS) as u64)).await;
            loop {
                let asked = now();
                if !Self::take_new_data(&this, game, true, false, cx).await { return }
                // The league can be picked, or its start become known, in between.
                loop {
                    cx.background_executor().timer(TICK).await;
                    let Ok(start) = this.update(cx, |this, _| this.market.as_ref().and_then(|(_, s)| s.league_start)) else { return };
                    // The clock can be set back too.
                    if now() >= next_check(start, asked) || now() < asked { break }
                }
            }
        }));
    }

    /// False once the overlay is gone. `ask`: GitHub first. `damaged`: what is
    /// in use can't stay, whatever there is in its place.
    async fn take_new_data(this: &gpui::WeakEntity<Self>, game: Game, ask: bool, damaged: bool, cx: &mut gpui::AsyncApp) -> bool {
        let Ok(in_use) = this.update(cx, |this, _| this.books.as_ref().and_then(|b| Some(b.set.as_ref()?.version))) else { return false };
        let made = cx.background_spawn(async move {
            let asked = if ask { SETS.download(game) } else { Ok(()) };
            // A failed download leaves the last one, which may not be in use yet.
            let set = SETS.fresh(game, in_use.filter(|_| !damaged));
            (asked, set)
        }).await;
        let mut said: Vec<String> = [made.0.err(), made.1.as_ref().err().cloned()].into_iter().flatten().collect();
        let set = made.1.ok().flatten();
        let gone = this.update(cx, |this, _| for e in said.drain(..) { this.say(format!("new data: {e}")) }).is_err();
        if gone { return false }
        if set.is_none() && !damaged { return true }
        loop {
            // Read once nothing is open: an open window can still change what the player keeps.
            let Ok(quiet) = this.update(cx, |this, cx| this.quiet(cx).then_some(this.count)) else { return false };
            let Some(count) = quiet else { cx.background_executor().timer(QUIET).await; continue };
            let from = set.clone();
            let books = cx.background_spawn(async move {
                match from.map(|s| (ready(s.clone(), game), s)) {
                    Some((Ok(b), _)) => Ok(b),
                    Some((Err(e), s)) => { SETS.refuse(game, &s); Err(e) }
                    None => Books::read(game).and_then(|b| b.read_tiers().map(|_| Arc::new(b))),
                }
            }).await;
            let taken = this.update(cx, |this, cx| match books {
                Err(e) => { this.say(format!("new data: {e}")); true }
                Ok(b) if this.count == count && this.quiet(cx) => { this.change_books(b, cx); true }
                Ok(_) => false,
            });
            match taken { Ok(false) => {} Ok(true) => return true, Err(_) => return false }
        }
    }
    /// Nothing is open, and the loot filter isn't being saved.
    fn quiet(&self, cx: &gpui::App) -> bool { self.open.is_none() && !self.search.up && self.loot_up.is_none() && self.books.is_some() && self.filter.as_ref().is_none_or(|f| { let f = f.read(cx); f.settled() && f.new_file_steps().is_none() }) }

    fn change_books(&mut self, books: Arc<Books>, cx: &mut Context<Self>) {
        self.use_books(books, cx);
        self.price_dock(cx);
        // The last check, for the key with nothing under the mouse: by the new data too.
        if let Some(Checked { view: View::Check(p), right, at, .. }) = self.last.take() && let Some(books) = self.books.clone() {
            let made = match &self.item { Some(i) => books.check_in(i.clone(), &self.played.league, Some(p.read(cx).currency())), None => books.check(&self.text, &self.played.league) };
            self.last = self.make(made, Ask::No, true, right, at, cx);
        }
        // Read again; the saved file gets the new items now.
        let areas = std::mem::take(&mut self.areas);
        // Settled, and the game still runs: not one to finish and go on with, but one to read anew.
        self.filter = None;
        self.forget_filter(cx);
        self.areas = areas;
        self.saved_filter(cx);
        self.loot_prices(cx);
        cx.notify();
    }
}
