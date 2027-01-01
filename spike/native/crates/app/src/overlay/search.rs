//! The Ctrl + Space search in the overlay: what opens and shuts it, what it is
//! given to search, and what it asks for (crates/search-box draws it). It lies
//! over all else and has the overlay to itself, so while it's up nothing under
//! it is drawn or hears a key. Its entry in the settings never says "open".
use super::*;
use serde_json::{Value, json};
use woke_dock::play::notes::{Own, Place};
use woke_filter_ui::Showing;
use woke_filter_ui::takes::InSearch;
use woke_net::http::Request;
use woke_net::prices::book::PriceBook;
use woke_net::prices::exchange::{Exchange, KEEP};
use woke_net::prices::unid::Shop;
use woke_net::prices::worth::Worth;
use woke_search::world::World;
use woke_search::{Reading, Search};
use woke_search_box::{By, Event as Asks, Given, KIND, SearchBox, Shelf, Unid};
use woke_search_rows::{Offers, Ran};
use woke_sessions::feature::{Do as Maps, Sessions};
use woke_ui::parts::On;

/// Its lists stay ready this long after it was last open.
const KEPT: Duration = Duration::from_secs(300);
/// Asked for while a game's data is still being read: opened as that is in, but not later than this.
const WAITS: Duration = Duration::from_secs(5);
/// How soon poe.ninja is asked again after it failed.
const RETRY: Duration = Duration::from_secs(60);
/// The overlay is up by then, or it was refused.
const COMES: Duration = Duration::from_secs(2);
/// As ui/ui-size.ts.
const UI_SIZES: (f32, f32, f32) = (70., 160., 5.);
const SIZE_NOTE: Duration = Duration::from_millis(1800);
/// What `by_itself` says while the search is up: the number of no window.
pub(super) const ALONE: i64 = -1;

/// The Currency Exchange's numbers, for one league.
#[derive(Default)]
struct Rates { league: String, now: Reading<Exchange>, /** When the last read ended. */ read: Option<Instant>, task: Option<Task<()>> }
impl Rates {
    fn fresh(&self) -> bool { self.read.is_some_and(|t| t.elapsed() < if let Reading::Read(_) = self.now { Duration::from_millis(KEEP as u64) } else { RETRY }) }
}
/// Its entry as today's page makes it (search/widget.ts), its key only if nothing else has it.
fn place_search(s: &mut Settings) {
    const KEY: &str = "Ctrl + Space";
    fn has(v: &Value) -> bool { match v { Value::String(s) => s == KEY, Value::Array(a) => a.iter().any(has), Value::Object(o) => o.values().any(has), _ => false } }
    let taken = has(&s.value);
    s.place(KIND);
    let Some(w) = s.widget_mut(KIND) else { return };
    (w["wmZorder"], w["wmFlags"], w["anchor"]) = ("exclusive".into(), json!(["hide-on-blur", "menu::skip"]), json!({ "pos": "tc", "x": 50, "y": 16 }));
    w["hotkey"] = if taken { Value::Null } else { KEY.into() };
}
pub(super) struct Searching {
    view: Entity<SearchBox>,
    /// It is open: seen as soon as the overlay is.
    pub up: bool,
    search: Option<Arc<Search>>,
    shelf: Option<Arc<Shelf>>,
    offers: Vec<Arc<dyn Offers>>,
    exchange: Rates,
    /// PoE 2: what your loot filter does with an item, and what keeps it built meanwhile.
    loot: Arc<InSearch>,
    loot_seen: Option<(Entity<Filter>, Showing, Subscription)>,
    /// PoE 2: every map you ran, as Sessions has them, and what hears of more.
    ran: Option<Arc<Vec<Ran>>>,
    ran_seen: Option<Task<()>>,
    /// For the trade site's addresses, with no market.
    client: Option<Client>,
    waits: Option<(String, By, Instant)>,
    /// What the Undo of its last note does.
    undo: Option<On<()>>,
    rest: Option<Task<()>>,
    /// The overlay is on its way up for it.
    comes: Option<Task<()>>,
    _heard: Subscription,
}
pub(super) fn new(window: &mut Window, cx: &mut Context<Overlay>) -> Searching {
    let view = cx.new(|cx| SearchBox::new(window, cx));
    let _heard = cx.subscribe_in(&view, window, |this: &mut Overlay, _, e: &Asks, w, cx| this.search_asks(e, w, cx));
    Searching { view, up: false, search: None, shelf: None, offers: vec![], exchange: Rates::default(), loot: Arc::default(), loot_seen: None, ran: None, ran_seen: None, client: None, waits: None, undo: None, rest: None, comes: None, _heard }
}

impl Overlay {
    /// It is up and drawn.
    pub(super) fn search_seen(&self) -> bool { self.search.up && self.active && !self.hidden }
    pub(super) fn search_drawn(&self) -> Option<Entity<SearchBox>> { self.search_seen().then(|| self.search.view.clone()) }
    pub(super) fn search_focus(&self, w: &mut Window, cx: &mut Context<Self>) { self.search.view.update(cx, |b, cx| b.focus(w, cx)) }
    pub(super) fn search_handle(&self, cx: &App) -> FocusHandle { self.search.view.read(cx).typing(cx) }
    /// Escape goes one step back in it.
    pub(super) fn search_back_out(&mut self, cx: &mut Context<Self>) -> bool {
        if !self.search_seen() { return false }
        self.search.view.update(cx, |b, cx| b.back_out(cx));
        true
    }

    // ---- open and shut ----

    /// Its own key: over the game it opens, and shuts again.
    pub(super) fn toggle_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.search_seen() { return self.search.view.update(cx, |b, cx| b.shut(true, cx)) }
        if !self.active { self.settings.borrow_mut().key_known(KIND); }
        self.open_search("", By::Key, window, cx)
    }
    pub(super) fn open_search(&mut self, text: &str, by: By, window: &mut Window, cx: &mut Context<Self>) {
        let start = Instant::now();
        if !self.settings.borrow().widget_on(KIND) { return self.say("search: not opened, it's switched off".into()) }
        self.lent = false;
        // The filter isn't touched before that either: it would be made without the game's items.
        if self.books.is_none() {
            self.search.waits = Some((text.into(), by, start));
            return self.say("search: it opens once the game's data is read".into())
        }
        self.search_loot(cx);
        self.search_ran(cx);
        let Some(given) = self.search_given() else { return };
        // It takes the keyboard, so it has to be seen.
        if self.hidden { self.hide_all(false, cx) }
        self.search.waits = None;
        // One thing at a time over the game: what has the overlay to itself goes, and a check that isn't pinned.
        if !self.pinned { self.close(cx) }
        self.pages_give_way(cx);
        self.shut_alone(None, cx);
        self.dock.update(cx, |d, cx| d.close_popup(cx));
        (self.search.up, self.search.rest) = (true, None);
        self.typed.see(crate::typed::Up::Search);
        self.search.view.update(cx, |b, cx| { b.give(given, cx); b.open(text, by, window, cx) });
        if let Some((m, _)) = &self.market { m.prices.look() }
        self.keys_here(cx);
        if !self.active {
            platform::open_overlay_now();
            // Refused, with another program in front: it doesn't wait for the next time the overlay opens.
            self.search.comes = Some(cx.spawn(async move |this, cx| {
                cx.background_executor().timer(COMES).await;
                let _ = this.update(cx, |this, cx| if !this.active { this.shut_search(cx) });
            }));
        }
        if self.log {
            let this = cx.weak_entity();
            window.on_next_frame(move |_, cx| { let _ = this.update(cx, |this, _| this.say(format!("search: first drawn after {:.1} ms", ms(start.elapsed())))); });
        }
        cx.notify();
    }
    /// Letters typed while the page had the keyboard, one at a time.
    pub(super) fn search_letters(&mut self, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        if self.search_seen() { return self.search.view.update(cx, |b, cx| b.more(text, cx)) }
        let before = self.search.waits.take().filter(|w| w.1 == By::Letters && w.2.elapsed() < WAITS).map_or(String::new(), |w| w.0);
        self.open_search(&(before + text), By::Letters, window, cx)
    }
    /// The same, from where there is no window at hand.
    pub(super) fn search_later(&mut self, text: String, by: By, cx: &mut Context<Self>) {
        let Some(win) = self.win else { return self.say("search: not opened, no game yet".into()) };
        let me = cx.weak_entity();
        cx.defer(move |cx| { let _ = win.update(cx, |_, w, cx| me.update(cx, |this, cx| this.open_search(&text, by, w, cx))); });
    }
    /// It makes way for something else, or the overlay goes.
    pub(super) fn shut_search(&mut self, cx: &mut Context<Self>) {
        self.search.waits = None;
        if self.search.up { self.search.view.update(cx, |b, cx| b.shut(false, cx)); self.search_shut(cx) }
    }
    fn search_shut(&mut self, cx: &mut Context<Self>) {
        self.search.up = false;
        self.typed.see(crate::typed::Up::Free);
        // A page may have written that it's open.
        let shown = self.settings.borrow().widget(KIND)["wmWants"] == "show";
        if shown {
            if let Some(w) = self.settings.borrow_mut().widget_mut(KIND) { w["wmWants"] = "hide".into() }
            self.save_settings();
            self.tools.read(cx).told();
        }
        // Its lists are some megabytes nobody uses meanwhile.
        self.search.rest = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(KEPT).await;
            let _ = this.update(cx, |this, cx| if !this.search.up { this.search_let_go(cx) });
        }));
        cx.notify();
    }
    fn search_let_go(&mut self, cx: &mut Context<Self>) {
        self.search.view.update(cx, |b, cx| b.take_away(cx));
        (self.search.search, self.search.shelf, self.search.rest) = (None, None, None);
        self.search.offers.clear();
        self.search_forget_loot();
        self.search_forget_ran();
    }
    pub(super) fn search_forget_loot(&mut self) {
        self.search.loot_seen = None;
        self.search.loot.forget();
    }
    /// The game closed or another one is starting: nothing of the old one's is searched.
    pub(super) fn search_away(&mut self, cx: &mut Context<Self>) {
        self.shut_search(cx);
        self.search_let_go(cx);
        (self.search.client, self.search.exchange) = (None, Rates::default());
    }

    // ---- what it searches ----

    /// None: the game's data isn't in yet.
    fn search_given(&mut self) -> Option<Arc<Given>> {
        let books = self.books.clone()?;
        let poe2 = books.kit.data.is_poe2();
        let book = self.market.as_ref().map_or_else(|| Arc::new(PriceBook::empty(&self.played.league, poe2)), |(m, _)| m.prices.book());
        let client = match &self.market { Some((m, _)) => m.client.clone(), None => match &self.search.client { Some(c) => c.clone(), None => client(poe2).inspect_err(|e| self.say(format!("search: {e}"))).ok()? } };
        // Its own entry, for one that never had it.
        if self.settings.borrow().widget(KIND).is_null() { place_search(&mut self.settings.borrow_mut()) }
        let s = &mut self.search;
        if self.market.is_none() { s.client = Some(client.clone()) }
        if s.search.as_ref().is_none_or(|had| !Arc::ptr_eq(&had.world.data, &books.kit.data)) { s.search = Some(Arc::new(Search::new(World::new(books.kit.data.clone(), &books.root)))) }
        if s.shelf.as_ref().is_none_or(|had| !Arc::ptr_eq(&had.book, &book)) { s.shelf = Some(Shelf::new(book)) }
        if s.offers.is_empty() { 
            s.offers = crate::features::searches(&self.host.features);
            s.offers.push(s.loot.clone());
        }
        // Old numbers, or a failure of a while ago: the search asks again.
        let exchange = if self.market.is_none() || self.played.league.is_empty() { Reading::Failed } else if *s.exchange.league == *self.played.league && s.exchange.fresh() { s.exchange.now.clone() } else { Reading::Waiting };
        let settings = { let s = self.settings.borrow(); let mut c = Settings::new(s.game, s.value.clone()); c.reader = s.reader; c };
        let (league, start) = (self.played.league.to_string(), self.played.league_start.map(|t| t as f64));
        let unid: Arc<dyn Fn(&str) -> Unid + Send + Sync> = match &self.market {
            None => Arc::new(|_| Unid::Unknown),
            Some((_, sources)) => {
                let (quotes, league) = (sources.unid.clone(), league.clone());
                Arc::new(move |name| match quotes.get(&league, start, name) {
                    was if quotes.is_pending(name) => Unid::Asked { was: was.and_then(|q| q.chaos) },
                    Some(q) => q.chaos.map_or(Unid::TooFew { at: q.ts }, |chaos| Unid::Sells { chaos, listings: q.listings as usize, at: q.ts }),
                    None => quotes.too_few(&league, start, name).map_or(Unid::Unknown, |at| Unid::TooFew { at }),
                })
            }
        };
        let market = settings.widget_on(MARKET) && settings.widget(MARKET).is_object();
        Some(Arc::new(Given {
            search: self.search.search.clone()?, shelf: self.search.shelf.clone()?, offers: self.search.offers.clone(), exchange, unid, league, client, market,
            loading: self.market.as_ref().is_some_and(|(m, _)| m.prices.is_loading()), unit: books.kit.unit(), league_start: start,
            ran: self.search.ran.clone(),
            everyone: !Choices::read(&settings.value, poe2).merchant_only, craft: self.craft_key(), ui_size: look::now().ui_size as u32, version: crate::updates::version().into(),
            saved: Some(super::checks::saved_prices(&self.host)),
            settings: Arc::new(settings),
        }))
    }
    /// PoE 2: the maps you ran, read from Sessions' files while the search is about, and each new one.
    fn search_ran(&mut self, cx: &mut Context<Self>) {
        if self.game != Game::Poe2 { return self.search_forget_ran() }
        if self.search.ran_seen.is_some() { return }
        let Some(of) = self.host.features.get::<Sessions>() else { return };
        let mut rings = of.watch();
        of.act(Maps::Ran(true));
        self.search.ran_seen = Some(cx.spawn(async move |this, cx| while rings.next().await.is_some() {
            let ran = of.state().filter(|s| s.poe2).and_then(|s| s.ran.clone());
            let new = |had: &Option<Arc<Vec<Ran>>>| match (had, &ran) { (Some(a), Some(b)) => !Arc::ptr_eq(a, b), (None, None) => false, _ => true };
            if this.update(cx, |this, cx| if new(&this.search.ran) { this.search.ran = ran.clone(); this.search_anew(cx) }).is_err() { break }
        }));
    }
    fn search_forget_ran(&mut self) {
        self.search.ran = None;
        if self.search.ran_seen.take().is_some() && let Some(of) = self.host.features.get::<Sessions>() { of.act(Maps::Ran(false)) }
    }
    /// PoE 2: your loot filter has its say, once it's read. Never set up, it has none.
    fn search_loot(&mut self, cx: &mut Context<Self>) {
        if self.game != Game::Poe2 || self.loot_off() || self.filter.is_none() && !self.disk().dir.join("settings.json").exists() {
            return self.search_forget_loot()
        }
        let filter = self.filter(cx);
        if self.search.loot_seen.as_ref().is_none_or(|s| s.0 != filter) {
            self.search.loot.forget();
            let showing = filter.update(cx, |f, cx| f.show(cx));
            let heard = cx.observe(&filter, |this, f, cx| if this.tell_loot(&f, cx) { this.search_anew(cx) });
            self.search.loot_seen = Some((filter.clone(), showing, heard));
        }
        self.tell_loot(&filter, cx);
    }
    /// Its newest build, and the area you're in. True when either is another now.
    fn tell_loot(&self, filter: &Entity<Filter>, cx: &App) -> bool {
        let f = filter.read(cx);
        f.job().is_some_and(|job| self.search.loot.tell(job, f.area_level(), f.currency().on))
    }
    /// Something it searches is another now.
    pub(super) fn search_anew(&mut self, cx: &mut Context<Self>) {
        if let Some((text, by, at)) = self.search.waits.take_if(|_| self.books.is_some()) && at.elapsed() < WAITS { self.search_later(text, by, cx) }
        if !self.search.up || self.books.is_none() { return }
        self.search_loot(cx);
        if let Some(g) = self.search_given() { self.search.view.update(cx, |b, cx| b.give(g, cx)) }
    }
    /// The Currency Exchange's numbers. What failed isn't kept.
    fn read_exchange(&mut self, cx: &mut Context<Self>) {
        let Some((m, _)) = &self.market else { return };
        let (league, e) = (self.played.league.to_string(), &mut self.search.exchange);
        if e.league != league { *e = Rates { league: league.clone(), ..Rates::default() } }
        if league.is_empty() || e.task.is_some() || e.fresh() { return }
        let client = m.client.clone();
        let read = cx.background_spawn({ let league = league.clone(); async move {
            Exchange::read(&league, |path| {
                let r = client.send(&Request::get("poe.ninja", path))?;
                if r.ok() { r.json() } else { Err(format!("HTTP {}", r.status)) }
            })
        } });
        e.task = Some(cx.spawn(async move |this, cx| {
            let read = read.await;
            let _ = this.update(cx, |this, cx| {
                if this.search.exchange.league != league { return }
                (this.search.exchange.task, this.search.exchange.read) = (None, Some(Instant::now()));
                this.search.exchange.now = match read { Ok(x) => Reading::Read(Arc::new(x)), Err(e) => { this.say(format!("exchange: {e}")); Reading::Failed } };
                this.search_anew(cx);
            });
        }));
    }

    // ---- what it asks for ----

    fn search_asks(&mut self, e: &Asks, window: &mut Window, cx: &mut Context<Self>) {
        match e {
            Asks::Shut { game } => {
                // Opened again meanwhile, it's still up.
                if self.search.up && !self.search.view.read(cx).is_up() { self.search_shut(cx) }
                if *game && !self.search.up && self.active { self.leave(cx) }
            }
            Asks::Keep(change) => {
                if let Some(w) = self.settings.borrow_mut().widget_mut(KIND) { change(w) }
                self.save_settings();
                self.tools.read(cx).told();
                self.search_anew(cx);
            }
            Asks::Tool(id) => {
                let kind = self.settings.borrow_mut().widget_by_id(*id).and_then(|w| w["wmType"].as_str().map(String::from));
                if let Some(kind) = kind { self.open_tool(Some(*id), &kind, &Value::Null, window, cx) }
            }
            Asks::Kind(kind) if opens(kind) == Opens::Page && self.settings.borrow().widget(kind).is_null() => self.note("Place that window from the dock first.", cx),
            Asks::Kind(kind) => self.open_tool(None, kind, &Value::Null, window, cx),
            Asks::Open { tool, id } => {
                self.open_tool(None, tool, &json!({ "saved": id }), window, cx);
                if opens(tool) == Opens::Page { self.ask_rail("open-saved", &json!({ "tool": tool, "id": id }).to_string(), cx) }
            }
            Asks::Settings { page, find } => self.settings_at(json!({ "page": page, "find": find }), cx),
            Asks::Updates => {
                self.settings_at(json!({ "page": "install", "find": "Version" }), cx);
                if let Some(h) = self.host.features.get::<woke_settings_window::feature::Options>() { h.act(woke_settings_window::feature::Do::Ask("update-check", Value::Null)) }
            }
            Asks::Send(target) => self.key_used(target, false, window, cx),
            Asks::Size(by) => self.size_all(*by, cx),
            Asks::Report => self.settings_at(json!({ "report": true }), cx),
            Asks::Discord => woke_ui::open_link("https://discord.gg/XrUcvXrt4e", cx),
            Asks::CheckText(text) => { let at = self.beside_dock(window, cx); self.check_asked(text.clone(), Value::Null, at, window, cx) }
            // As if it was copied in the game: Craft opens by itself.
            Asks::Craft { info, .. } => {
                self.shut_search(cx);
                if let Some(h) = self.host.features.get::<woke_craft::feature::Craft>() { h.act(woke_craft::feature::Do::Entry(info.clone())) }
            }
            Asks::Market(name) => self.open_tool(None, MARKET, &json!({ "search": name }), window, cx),
            Asks::Exchange => self.read_exchange(cx),
            Asks::Unid(name) => if let (Some((m, sources)), Some(b)) = (&self.market, &self.books) {
                let book = m.prices.book();
                let worth = Worth::from_book(&book, b.kit.unit(), &book.league);
                sources.unid.ask(&Shop { data: b.kit.data.clone(), league: self.played.league.to_string(), worth }, name);
                self.search_anew(cx);
            },
            Asks::Say(words, undo) => {
                if undo.is_some() { self.search.undo = undo.clone() }
                self.note_at(words.clone(), Duration::from_millis(woke_dock::play::notes::STAYS as u64), Place::Foot, undo.is_some().then_some(Own::Search), cx);
            }
        }
    }
    /// For what a page still does: it starts for it if need be.
    fn ask_rail(&mut self, what: &str, arg: &str, cx: &mut Context<Self>) { self.tools.update(cx, |t, cx| t.ask_page(&json!({ "id": "rail", "do": what, "arg": arg }), true, cx)) }
    /// The Undo of its last note.
    pub(super) fn undo_search(&mut self, cx: &mut Context<Self>) {
        let (Some(undo), Some(win)) = (self.search.undo.take(), self.win) else { return };
        cx.defer(move |cx| { let _ = win.update(cx, |_, w, cx| undo((), w, cx)); });
    }
    /// UI size, a step at a time.
    fn size_all(&mut self, by: i32, cx: &mut Context<Self>) {
        let (least, most, step) = UI_SIZES;
        let size = (look::now().ui_size + by as f32 * step).clamp(least, most);
        self.keep_look(look::UI_SIZE, &size.to_string(), cx);
        self.note_at(format!("UI size {size}%"), SIZE_NOTE, Place::Foot, None, cx);
        self.search_anew(cx);
    }
}
const MARKET: &str = "woke-market-tracker";
