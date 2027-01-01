//! poe.ninja and the bulk exchange in the window: which of them answers a check
//! instead of a trade search, and where their parts sit.
use woke_ui::beside::Beside as _;
use woke_ui::places::Placed as _;
use super::bulk_table::{Ask, BulkEvent, BulkTable};
use super::ninja::{About, Kept, NinjaEvent, NinjaMark, NinjaVerdict, stack_value};
use super::saved_day::SavedPrices;
use super::rate_chip::{RateChip, RateEvent};
use super::{Panel, PanelEvent};
use gpui::{AnyElement, Context, Entity, Pixels, Point, Subscription, anchored, deferred, div, prelude::*, px};
use std::sync::Arc;
use woke_core::{GameData, ParsedItem};
use woke_net::prices::history::History;
use woke_net::prices::lookup::{hold_search, is_fixed_price, is_poe2_unid_unique, is_unid_unique_jewel, is_unid_variable_unique};
use woke_net::prices::trust::CardChances;
use woke_net::prices::unid::UnidPrices;
use woke_net::prices::units::PriceUnit;
use woke_price::actions::scope;
use woke_price::trade::bulk::{MapExchange, map_exchange};
use woke_ui::look;
use woke_ui::theme::*;
use woke_ui::widgets::tip;

/// What every check's price parts share, beside the market.
#[derive(Clone)]
pub struct Sources {
    pub history: History,
    pub unid: Arc<UnidPrices>,
    pub chances: Option<Arc<CardChances>>,
    pub league_start: Option<f64>,
    pub leagues: Arc<[String]>,
}

pub(crate) struct Parts {
    pub about: About,
    pub(crate) mark: Entity<NinjaMark>,
    rate: Entity<RateChip>,
    pub(crate) verdict: Entity<NinjaVerdict>,
    bulk: Option<(Entity<BulkTable>, Subscription)>,
    /// The bulk table shows a map's exchange entry, not the item's own.
    exchange: bool,
    /// Prices were still loading when the check opened: they decide whether it searches.
    waiting: bool,
    pub(crate) unit_menu: Option<Point<Pixels>>,
    chart: ChartKept,
    _events: [Subscription; 3],
    sources: Sources,
}

/// poe.ninja's chart as this check has it.
#[derive(Default)]
struct ChartKept {
    open: bool,
    /// It opened by itself, as you left it on another check: it goes with the first search.
    itself: bool,
    /// The check has begun, and didn't search by itself.
    may: bool,
}

/// PoE 1's exchange items the trade site dropped. The permanent leagues still trade them.
pub fn is_retired(item: &ParsedItem, data: &GameData, league: &str) -> bool {
    const PERMANENT: [&str; 4] = ["Standard", "Hardcore", "SSF Standard", "SSF Hardcore"];
    !data.is_poe2() && item.info.trade_retired == Some(true) && !PERMANENT.contains(&league)
}

fn is_priced_as_is(item: &ParsedItem, poe2: bool) -> bool {
    is_fixed_price(item, poe2) || is_unid_unique_jewel(item) || is_unid_variable_unique(item, poe2) || is_poe2_unid_unique(item, poe2)
}

impl Panel {
    pub fn with_prices(mut self, sources: Sources, cx: &mut Context<Self>) -> Panel {
        self.set_prices(sources, cx);
        self
    }
    /// The prices this app saved itself, for the chart's 24h view. Call it before `with_prices`.
    pub fn with_saved(mut self, saved: SavedPrices) -> Panel {
        self.saved = Some(saved);
        self
    }
    fn set_prices(&mut self, sources: Sources, cx: &mut Context<Self>) {
        let Some(market) = self.market.clone() else { return };
        let kept = sources.clone();
        self.leagues = sources.leagues.clone();
        self.frame.leagues = sources.leagues.clone();

        let (unit, poe2) = (self.kit.unit(), self.data.is_poe2());
        let about = About {
            item: self.item.clone(), data: self.data.clone(), market: market.clone(), league: self.preset().filters.trade.league.clone(),
            unit, league_start: sources.league_start, chances: sources.chances, own: Default::default(), unid: None,
        };
        let need = self.stack_wanted();
        let tagged = self.has_tag();
        let mark = cx.new(|cx| NinjaMark::new(about.clone(), sources.history, Kept::default(), cx));
        mark.read(cx).chart().update(cx, |c, cx| c.set_saved(self.saved.clone(), cx));
        let rate = cx.new(|_| RateChip::new(market, poe2, unit));
        let verdict = cx.new(|_| NinjaVerdict::new(about.clone(), Some(sources.unid), need, tagged));
        let events = [
            cx.observe(&mark, |this: &mut Panel, mark, cx| {
                let (open, searched) = (mark.read(cx).chart().read(cx).is_open(), this.listings.is_some());
                let Some(p) = this.parts.as_mut().filter(|p| p.chart.open != open) else { return };
                (p.chart.open, p.chart.itself) = (open, false);
                if !searched { this.kit.folds.keep_chart(open) }
            }),
            cx.subscribe(&verdict, |this: &mut Panel, _, e: &NinjaEvent, cx| match e { 
                NinjaEvent::Search => this.search(false, false, cx),
                NinjaEvent::UnitMenu(at) => if let Some(p) = &mut this.parts { p.unit_menu = Some(*at); cx.notify() },
                NinjaEvent::Check(_) | NinjaEvent::ItemMenu { .. } => {}
            }),
            cx.subscribe(&rate, |this: &mut Panel, _, e: &RateEvent, cx| match e {
                RateEvent::UnitMenu(at) => if let Some(p) = &mut this.parts { p.unit_menu = Some(*at); cx.notify() },
            }),
        ];
        self.weigh_nightmare(cx);
        self.parts = Some(Parts { about, mark, rate, verdict, bulk: None, exchange: false, waiting: false, unit_menu: None, chart: ChartKept::default(), _events: events, sources: kept });
        self.load_unknown(cx);
        self.reprice();
        self.load_chips(cx);
        self.unid_rows();
        self.width_changed(cx);
    }
    /// Kept to start the check over as a picked unique.
    pub(crate) fn sources(&self) -> Option<&Sources> { self.parts.as_ref().map(|p| &p.sources) }
    /// The item in the window now.
    pub fn item(&self) -> &Arc<ParsedItem> { &self.item }
    /// The parts again, for another item in this window.
    pub(crate) fn renew_prices(&mut self, cx: &mut Context<Self>) {
        if let Some(p) = self.parts.take() { self.set_prices(p.sources, cx) }
        self.forget_listed();
    }
    /// The window got wider or narrower.
    pub fn width_changed(&mut self, cx: &mut Context<Self>) {
        let width = self.frame.inner();
        if let Some(p) = &self.parts {
            p.mark.read(cx).chart().update(cx, |c, cx| c.set_width(width, cx));
        }
        if self.listings.is_some() { self.recount(cx) }
        cx.notify();
    }
    /// The rate shows as much as fits beside the league's name.
    pub(crate) fn fit_rate(&self, end: Pixels, cx: &mut Context<Self>) {
        if let Some(p) = &self.parts { p.rate.update(cx, |r, cx| { let fit = r.fit_before(end); r.set_fit(fit, cx) }) }
    }

    /// Nothing is still on its way: no search was needed, or the exchange answered.
    pub fn bulk_settled(&self, cx: &gpui::App) -> bool {
        match self.parts.as_ref().and_then(|p| p.bulk.as_ref()) { Some((b, _)) => !b.read(cx).loading(), None => self.listings.is_none() }
    }
    /// For drawing off screen: `chart`, `exchange` or `unit`.
    pub(crate) fn price_step(&mut self, step: &str, cx: &mut Context<Self>) {
        let map = self.map_exchange();
        match (step, &mut self.parts) {
            ("exchange", _) => self.open_bulk(map, cx),
            ("chart", Some(p)) => p.mark.update(cx, |m, cx| m.toggle(cx)),
            ("my-checks", Some(p)) => p.mark.update(cx, |m, cx| { m.toggle(cx); m.chart().update(cx, |c, cx| c.pick(woke_net::prices::history::ChartRange::Mine, cx)) }),
            ("online", _) => self.open_online(gpui::bounds(gpui::point(px(40.), px(296.)), gpui::size(px(0.), px(0.))), false, cx),
            ("unit", Some(p)) => p.unit_menu = Some(gpui::point(px(40.), px(36.))),
            _ => {}
        }
        cx.notify();
    }

    fn has_tag(&self) -> bool {
        self.item.info.trade_tag.as_ref().is_some_and(|t| !t.is_empty())
    }
    fn stack_wanted(&self) -> f64 {
        self.preset().filters.stack_size.as_ref().map_or(1., |s| s.value)
    }
    /// The exchange can answer this check: nothing is ticked that only a listing has.
    pub(crate) fn by_exchange(&self) -> bool {
        self.has_tag() && self.stats().iter().all(|s| s.head().disabled) && self.preset().filters.added_mods.iter().all(|m| m.disabled)
    }
    pub(crate) fn retired(&self) -> bool {
        is_retired(&self.item, &self.data, &self.title)
    }
    /// Nothing to search for: a dropped item, or a Chaos Orb, which trades in the game's own exchange.
    pub(crate) fn never_searches(&self) -> bool {
        self.retired() || (self.item.info.ref_name == "Chaos Orb" && self.kit.player().ninja_first && self.parts.as_ref().is_some_and(|p| p.about.found().is_some()))
    }
    pub(crate) fn map_exchange(&self) -> Option<MapExchange> {
        self.parts.as_ref()?;
        map_exchange(&self.item, self.data.is_poe2())
    }
    pub(crate) fn has_bulk(&self) -> bool {
        self.parts.as_ref().is_some_and(|p| p.bulk.is_some())
    }

    /// A new check: searches by itself, or shows poe.ninja's price and waits for a click.
    pub fn begin(&mut self, cx: &mut Context<Self>) { self.begin_for(false, cx) }
    /// `wanted`: asked for inside the overlay (a tool's list, a paste), where listings are wanted.
    pub fn begin_for(&mut self, wanted: bool, cx: &mut Context<Self>) {
        self.asked_early(super::unid::Asked::Begin(wanted));
        // `WOKE_NO_SEARCH`: a measurement asks the trade site nothing.
        if self.searches_itself(wanted) && std::env::var_os("WOKE_NO_SEARCH").is_none() {
            // Prices on their way might make the search unneeded.
            let loading = self.market.as_ref().is_some_and(|m| m.prices.is_loading() && m.prices.book().is_empty());
            if let Some(p) = &mut self.parts { p.chart.may = false }
            if loading && hold_search(self.kit.player().ninja_first, wanted, self.by_exchange(), is_priced_as_is(&self.item, self.data.is_poe2()), Some(1.)) && let Some(p) = &mut self.parts {
                p.waiting = true;
                return;
            }
            return self.search(false, false, cx);
        }
        if let Some(p) = &mut self.parts { p.chart.may = true }
        self.chart_again(cx);
    }
    /// Before a search poe.ninja's chart is open if you left it open, once there is a price to draw.
    fn chart_again(&mut self, cx: &mut Context<Self>) {
        if self.listings.is_some() || !self.kit.folds.chart() || self.price_verdict(cx).is_some() { return }
        let Some(p) = self.parts.as_mut().filter(|p| p.chart.may && !p.chart.open && p.about.near().is_some()) else { return };
        p.chart = ChartKept { open: true, itself: true, may: false };
        p.mark.update(cx, |m, cx| m.toggle(cx));
    }
    /// The first search takes its place.
    pub(crate) fn chart_gives_way(&mut self, cx: &mut Context<Self>) {
        let Some(p) = &mut self.parts else { return };
        p.chart.may = false;
        if !std::mem::take(&mut p.chart.itself) { return }
        p.chart.open = false;
        p.mark.update(cx, |m, cx| m.toggle(cx));
    }
    /// The price book changed.
    pub fn prices_changed(&mut self, cx: &mut Context<Self>) { self.take_prices(true, cx) }
    /// It is shown again: while it was shut nothing told it of prices. Its listings weighed again would count as a new
    /// check of yours, so only when a league change left them without a divine's worth, or with one.
    pub fn back_again(&mut self, cx: &mut Context<Self>) { self.opened += 1; self.take_prices(!self.is_weighed(), cx) }
    fn take_prices(&mut self, weigh: bool, cx: &mut Context<Self>) {
        self.unid_rows();
        self.weigh_nightmare(cx);
        let Some(p) = &mut self.parts else { return };
        p.mark.update(cx, |m, cx| m.refresh(cx));
        if let Some((bulk, _)) = &p.bulk { bulk.update(cx, |b, cx| b.refresh(cx)) }
        p.rate.update(cx, |_, cx| cx.notify());
        p.verdict.update(cx, |_, cx| cx.notify());
        // None come for a private league: then it waits for you.
        if p.waiting && !p.about.market.prices.is_loading() && p.about.market.prices.book().updated_at.is_some() {
            p.waiting = false;
            if p.about.found().is_none() && p.bulk.is_none() && self.listings.is_none() { self.search(false, false, cx) }
        }
        self.reprice();
        self.load_chips(cx);
        self.chart_again(cx);
        if weigh && self.listings.is_some() { self.recount(cx) }
        cx.notify();
    }

    /// Another league is picked in the app. The check stays as it was: its ticks, numbers and listings, and the
    /// league it searches in, which the button for who is asked then names. Nothing is searched.
    pub fn set_league(&mut self, league: &str, start: Option<f64>, leagues: Arc<[String]>, cx: &mut Context<Self>) {
        (self.leagues, self.frame.leagues) = (leagues.clone(), leagues.clone());
        if let Some(p) = &mut self.parts { (p.sources.league_start, p.sources.leagues) = (start, leagues) }
        if self.title == league { return cx.notify() }
        self.title = league.into();
        self.listed_elsewhere();
        self.read_league(cx);
        let who = self.who(true);
        if let Some((bulk, _)) = self.parts.as_ref().and_then(|p| p.bulk.as_ref()) { bulk.update(cx, |b, cx| b.set_who(who, cx)) }
        // One that waits for prices goes on waiting for them.
        let waits = self.parts.as_mut().is_some_and(|p| std::mem::take(&mut p.waiting));
        self.prices_changed(cx);
        if let Some(p) = &mut self.parts { p.waiting = waits }
    }
    /// poe.ninja's parts are of the league the check searches in.
    fn read_league(&mut self, cx: &mut Context<Self>) {
        let league = self.preset().filters.trade.league.clone();
        let Some(p) = &mut self.parts else { return };
        // When another one opened isn't known.
        let start = if league == self.title { p.sources.league_start } else if league == p.about.league { p.about.league_start } else { None };
        (p.about.league, p.about.league_start) = (league.clone(), start);
        p.mark.update(cx, |m, cx| m.set_league(&league, start, cx));
        p.verdict.update(cx, |v, cx| v.set_league(&league, start, cx));
    }
    /// The league to search in was picked in the check, or another of its searches is shown, which has its own.
    pub(crate) fn league_follows(&mut self, cx: &mut Context<Self>) {
        if self.parts.as_ref().is_none_or(|p| p.about.league == self.preset().filters.trade.league) { return }
        self.read_league(cx);
        self.load_chips(cx);
        self.reprice();
    }

    /// Asks the exchange when it can answer, or nothing at all. True: no trade search.
    pub(crate) fn answered_elsewhere(&mut self, cx: &mut Context<Self>) -> bool {
        if self.never_searches() { return true }
        let by_exchange = self.by_exchange();
        let Some(p) = &mut self.parts else { return false };
        (p.waiting, p.exchange) = (false, false);
        if !by_exchange { p.bulk = None; return false }
        // The exchange's answers leave the chart its place, as before a search.
        if let Some(p) = &mut self.parts { p.chart.may = true }
        self.open_bulk(None, cx);
        self.chart_again(cx);
        true
    }
    fn ask(&self, tag: String) -> Ask {
        let f = &self.preset().filters;
        Ask { tag, offline: f.trade.offline, online_in_league: f.trade.online_in_league, minimum: f.stack_size.as_ref().filter(|s| !s.disabled).map(|s| s.value) }
    }
    pub(crate) fn open_bulk(&mut self, map: Option<MapExchange>, cx: &mut Context<Self>) {
        let exchange = map.is_some();
        let Some(tag) = map.map(|m| m.tag).or_else(|| self.item.info.trade_tag.as_ref().map(|t| t.to_string())) else { return };
        let ask = self.ask(tag);
        let league = self.preset().filters.trade.league.clone();
        self.listings = None;
        let Some(p) = &mut self.parts else { return };
        p.exchange = exchange;
        if p.bulk.as_ref().is_some_and(|(t, _)| t.read(cx).league() != league) { p.bulk = None }
        let who = self.who(true);
        let Some(p) = &mut self.parts else { return };
        if let Some((table, _)) = &p.bulk { table.update(cx, |t, cx| { t.who = who; t.set_ask(ask, cx) }); return cx.notify() }
        let about = About { league: league.clone(), ..p.about.clone() };
        let signs_in = self.web.signs_in.then(|| self.web.signing_in.clone());
        let (builtin, by_account) = (self.web.builtin, self.seller == woke_choices::Seller::Account);
        let save = self.bulk_save(cx);
        let table = cx.new(|cx| { let mut t = BulkTable::new(about, ask, by_account, cx); t.builtin = builtin; t.signs_in = signs_in; t.save = save; t.who = who; t });
        let events = cx.subscribe(&table, |this: &mut Panel, _, e: &BulkEvent, cx| match e {
            BulkEvent::Whisper { text } => cx.emit(PanelEvent::Chat { text: text.clone() }),
            BulkEvent::OnlineMenu(at) => this.open_online(*at, true, cx),
            BulkEvent::OnlineHover(on, at) => this.hover_who(*on, true, *at, cx),
            BulkEvent::Back => this.search(false, false, cx),
            BulkEvent::Browse(url) => this.open_link(url, cx),
            BulkEvent::SignIn => cx.emit(PanelEvent::SignIn),
        });
        if let Some(p) = &mut self.parts { p.bulk = Some((table, events)) }
        cx.notify();
    }
    pub(crate) fn trade_changed(&mut self, cx: &mut Context<Self>) {
        self.league_follows(cx);
        if self.parts.as_ref().is_some_and(|p| p.exchange) {
            let map = self.map_exchange();
            self.open_bulk(map, cx);
        } else {
            self.search(false, false, cx);
        }
    }
    /// A click changed what is searched. A map's exchange answers don't depend on it.
    pub(crate) fn prices_follow(&mut self, cx: &mut Context<Self>) {
        let need = self.stack_wanted();
        let Some(p) = &mut self.parts else { return };
        if !p.exchange { p.bulk = None }
        p.verdict.update(cx, |v, cx| v.set_need(need, cx));
    }
    /// The listings' own price, for the mark's comparison.
    pub(crate) fn set_mine(&self, mine: Vec<woke_net::prices::history::Point>, cx: &mut Context<Self>) {
        if let Some(p) = &self.parts { p.mark.read(cx).chart().update(cx, |c, cx| c.set_mine(mine, cx)) }
    }
    pub(crate) fn tell_mark(&self, fair: Option<f64>, cx: &mut Context<Self>) {
        let Some(p) = &self.parts else { return };
        let f = self.preset();
        let fits = scope::ninja_fits(&self.item, &f.filters, &f.stats);
        p.mark.update(cx, |m, cx| m.set_listings(fair, fits, cx));
    }

    // ---- what is drawn ----

    /// The first thing in the window: what poe.ninja or the exchange says.
    /// poe.ninja answers it, so only a click spends a search.
    pub(crate) fn ninja_holds(&self) -> bool {
        self.kit.player().ninja_first && self.parts.as_ref().is_some_and(|p| p.about.found().is_some()) && (self.by_exchange() || is_priced_as_is(&self.item, self.data.is_poe2()))
    }
    pub(crate) fn price_verdict(&self, _: &Context<Self>) -> Option<AnyElement> {
        let p = self.parts.as_ref()?;
        if p.bulk.is_some() || !self.kit.player().ninja_first { return None }
        let fixed = is_priced_as_is(&self.item, self.data.is_poe2());
        p.about.found()?;
        let shown = if fixed { self.listings.is_none() } else { self.by_exchange() };
        shown.then(|| p.verdict.clone().into_any_element())
    }
    pub(crate) fn retired_note(&self) -> Option<AnyElement> {
        self.retired().then(|| div().flex().flex_col().mb(px(8.)).px(px(10.)).py(px(8.)).bg(WELL).border_1().border_color(CHIP_LINE).num(MD).text_color(DIM)
            .child(div().label(LG).text_color(FG).child("Retired Item"))
            .child("No longer on the trade site").into_any_element())
    }
    pub(crate) fn chart(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let chart = self.parts.as_ref()?.mark.read(cx).chart();
        chart.read(cx).is_open().then(|| chart.into_any_element())
    }
    pub(crate) fn rate_chip(&self) -> Option<AnyElement> {
        Some(self.parts.as_ref()?.rate.clone().into_any_element())
    }
    pub(crate) fn mark(&self) -> Option<AnyElement> {
        Some(self.parts.as_ref()?.mark.clone().into_any_element())
    }
    #[cfg(test)]
    pub(crate) fn chart_view<'a>(&self, cx: &'a gpui::App) -> Option<&'a super::chart::Chart> { Some(self.parts.as_ref()?.mark.read(cx).chart().read(cx)) }
    /// A chat line never went out, so nothing here says it did.
    pub fn line_lost(&self, text: &str, cx: &mut Context<Self>) {
        if let Some(bulk) = self.bulk_table() { bulk.update(cx, |b, cx| b.line_lost(text, cx)) }
    }
    pub(crate) fn bulk_table(&self) -> Option<gpui::Entity<BulkTable>> { Some(self.parts.as_ref()?.bulk.as_ref()?.0.clone()) }
    pub(crate) fn bulk(&self) -> Option<AnyElement> {
        Some(self.parts.as_ref()?.bulk.as_ref()?.0.clone().into_any_element())
    }
    pub(crate) fn stack_line(&self) -> Option<AnyElement> {
        let have = self.preset().filters.stack_size.as_ref()?.value;
        stack_value(&self.parts.as_ref()?.about, have)
    }
    pub(crate) fn exchange_help(map: &MapExchange) -> String {
        format!("Search the bulk exchange's {}: each seller once, with their stock, cheapest first. One exchange search. It can't filter by mods.", map.label)
    }
    /// "Exchange", for a map the bulk exchange lists.
    pub(crate) fn exchange_button(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let map = self.map_exchange()?;
        let help = Self::exchange_help(&map);
        Some(woke_ui::widgets::bevel("exchange").h(look::tall(26.)).child("Exchange").tooltip(tip(help))
            .on_click(cx.listener(move |this, _, _, cx| { let map = this.map_exchange(); this.open_bulk(map, cx) })).into_any_element())
    }

    /// "Prices in": the player's unit for this game, kept.
    pub(crate) fn unit_menu(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let p = self.parts.as_ref()?;
        let at = p.unit_menu?;
        let poe2 = self.data.is_poe2();
        let switch = super::item_menu::unit_switch(p.about.unit, poe2, Panel::pick_unit, cx);
        Some(deferred(anchored().position(at).snap_to_window_with_margin(px(8.)).child(self.frame.reaches(woke_ui::parts::moves::menu("menu comes", 
            woke_ui::widgets::on_sheet(div().placed("unit-menu").occlude().min_w(px(200.)).p(px(4.)).flex().flex_col()
                .body(MD).text_color(FG)
                .child(switch)).shuts_beside(cx, |this, cx| this.shut_unit_menu(cx)))))).with_priority(10).into_any_element())
    }
    pub(crate) fn shut_unit_menu(&mut self, cx: &mut Context<Self>) -> bool {
        let open = self.parts.as_mut().and_then(|p| p.unit_menu.take()).is_some();
        if open { cx.notify() }
        open
    }
    pub fn pick_unit(&mut self, unit: PriceUnit, cx: &mut Context<Self>) {
        self.kit.set_unit(unit);
        cx.emit(super::PanelEvent::Unit(unit));
        self.unid_rows();
        let Some(p) = &mut self.parts else { return };
        p.about.unit = unit;
        p.rate.update(cx, |r, cx| r.set_unit(unit, cx));
        p.mark.update(cx, |m, cx| m.set_unit(unit, cx));
        p.verdict.update(cx, |v, cx| v.set_unit(unit, cx));
        if let Some((bulk, _)) = &p.bulk { bulk.update(cx, |b, cx| b.set_unit(unit, cx)) }
        self.reprice();
        if self.listings.is_some() { self.recount(cx) }
        cx.notify();
    }
}
