//! What the trade site found: the bar over the table, your own numbers, and a row for each price.
use woke_ui::places::Placed as _;
mod drawn;
use drawn::coin;
use super::Panel;
use super::travel::{Way, Ways, trade_links};
pub(crate) use super::listed::now_ms;
use super::item_menu::{self, Act, Entry, ItemMenu, MenuHost};
use super::listing_words as words;
use super::maps::rating_box;
use super::no_answer::{Slow, silent_strip};
use futures::StreamExt;
use gpui::{AnyElement, Context, FontWeight, Rgba, SharedString, Window, div, prelude::*, px, relative};
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use woke_choices::Seller;
use woke_core::parser::meta::ItemCategory;
use woke_net::Client;
use woke_net::client::Search;
use woke_net::prices::store::Prices;
use woke_net::prices::units::Rates;
use woke_net::table::columns::{self as cols, AddedRow, Column, ListedStats, RowRoll as ColumnRoll, StatRow, Tone};
use woke_net::table::currency::{self, View as Coins};
use woke_net::prices::worth::Worth;
use woke_net::table::insight::{self, Insight};
use woke_net::table::local::{self, Change, Check, Results};
use woke_net::table::rows::{self, AgeBand, AgeTone, Row};
use woke_net::table::tip::{RuneSlot, SocketDot, own_socket_dots, rune_slots, socket_dots, socket_summary};
use woke_net::trade::listing::{AccountStatus, Grouped, Listing};
use woke_net::trade::ask::NO_ANSWER;
use woke_net::trade::ratelimit::{wait_clock, wait_named};
use woke_net::trade::search::{ListingQuery, ListingSearch, MORE_PAGES, View};
use woke_price::filters::pseudo::totals::rule_parts;
use woke_price::maps::settings::Rating;
use woke_price::maps::valdo;
use woke_price::*;
use woke_ui::look;
use woke_ui::parts::look::PANEL_2;
use woke_ui::theme::*;
use woke_ui::widgets::{item_picture, picture, tip};

/// The trade site and today's prices, shared by every check.
#[derive(Clone)]
pub struct Market {
    pub client: Client,
    pub prices: Arc<Prices>,
}

const WAITING_ROWS: usize = 10;
/// Clicks on the currency this close together are searched for once.
const COINS_REST: Duration = Duration::from_millis(500);

/// The currency chip, over all of an item's searches.
#[derive(Default)]
pub(crate) struct PaidIn {
    /// What Any searches in, once known: no currency of its own, or two at once.
    mixed: Option<Option<String>>,
    /// Clicked, and searched for once the clicks rest: in which preset, from which currency, and to which.
    to: Option<(&'static str, Option<String>, Option<String>)>,
    turn: usize,
}
/// A list this short suggests a new search.
const SHORT_LIST: usize = 5;
/// Fewer white copies than this offer a search for any rarity.
const FEW_WHITES: f64 = 3.;

const STAT: f32 = 50.;
/// Wider for a long heading ("SOCKETS"), so it stays clear of the next.
fn stat_width(c: &Column) -> f32 { STAT.max(c.label.chars().count() as f32 * 7.2 + 9.) }
/// What a column can spare: four digits, or its heading.
fn stat_gives(c: &Column) -> f32 { stat_width(c) - 40f32.max(c.label.chars().count() as f32 * 7.2 + 9.) }
const NUMBER: f32 = 44.;
/// The quality column with its whole heading. "Q" where there is no room for it.
const QUALITY: f32 = 60.;
/// Under "+3" of the heading: free on every line, so a pointed-at seller's name may reach into it.
const MORE: f32 = 22.;
/// The most such a name gets on top of the time's own room.
const NAME: f32 = 50.;
/// How narrow the price and the tags can be with what stands in them now.
#[derive(Clone, Copy)]
struct Snug { amount: f32, yours: f32, price: f32, count: f32 }
impl Snug {
    /// Letters and digits are about `each` wide, the rest half that (the split tag has no space in it, so it adds less). Only words grow with the text size: pictures and gaps don't.
    fn of(t: &Table) -> Snug {
        let words = |s: &str, each: f32| s.chars().map(|c| if c.is_alphanumeric() || c == '\u{2248}' { each } else { each / 2. }).sum::<f32>();
        let still = |v: f32| v / look::widened();
        let (mut amount, mut yours, mut unit, mut tags) = (0f32, 0f32, 0f32, 0f32);
        for l in &t.lines {
            let x = &t.listings[l.row.members[0]].listing;
            amount = amount.max(words(&woke_net::client::number_text(x.price_amount), 8.4));
            yours = yours.max(l.yours.as_deref().map_or(0., |s| words(s, 6.8)));
            unit = unit.max(match coin(&x.price_currency) { Some((_, word)) => still(19.) + still(18.).max(words(word, 6.8)), None => words(&x.price_currency, 7.4) });
            tags = tags.max(t.tag(l.row.dropped, x).map_or(0., |(what, s)| words(s, 6.8).max(t.even(what)) + still(if what == Tag::Both { 13. } else { 15. })));
        }
        let (amount, yours) = (amount.min(36.), yours.min(75.));
        let price = still(19.) + amount + unit + if t.any_yours { still(3.) + yours } else { 0. };
        Snug { amount, yours, price, count: still(16. + t.ways.width(t.counts).max(0.)) + tags }
    }
}
/// How much the tags say where the table is still too wide for them.
#[derive(Clone, Copy, Default, PartialEq)]
enum Terse { #[default] No, /** Short words. */ Short, /** None: the line's tooltip has it all. */ Gone }
/// What a line's one tag is about.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Tag { LeftOut, Corrupted, Sanctified, Fractured, Desecrated, /** Fractured and desecrated: one chip, split. */ Both }
impl Table {
    /// A line's one tag, what matters most to a buyer: why it is left out of the price, then what ends crafting on it
    /// (corrupted, sanctified), then fractured, desecrated or both. The line's tooltip has all of them.
    fn tag(&self, dropped: Option<insight::DropReason>, x: &Listing) -> Option<(Tag, &'static str)> {
        let word = |long: &'static str, short: &'static str| if self.terse == Terse::Short { short } else { long };
        if self.terse == Terse::Gone { return None }
        if let Some(why) = dropped.and_then(|d| d.tag()) { return Some((Tag::LeftOut, why)) }
        if x.corrupted == Some(true) { return Some((Tag::Corrupted, if x.twice_corrupted { word("Twice Corrupted", "2\u{d7} Corr.") } else { word("Corrupted", "Corr.") })) }
        if x.sanctified { return Some((Tag::Sanctified, word("Sanctified", "Sanct."))) }
        match (x.fractured, x.desecrated) {
            (true, true) => Some((Tag::Both, word("Frac. Desec.", "F D"))),
            (true, _) => Some((Tag::Fractured, word("Fractured", "Frac."))),
            (_, true) => Some((Tag::Desecrated, word("Desecrated", "Desec."))),
            _ => None,
        }
    }
    /// The width every corrupted or sanctified tag takes beside a "Twice Corrupted", so that they line up. Not where it's tight.
    fn even(&self, what: Tag) -> f32 { if self.twice && self.snug.is_none() && matches!(what, Tag::Corrupted | Tag::Sanctified) { 98. } else { 0. } }
}
/// A seller with several rows gets one of these.
const SELLERS: [Rgba; 4] = [LOWER, MOD_VESTIGIAL, MOD_PSEUDO, MOD_FOULBORN];

/// How long a listing takes to fold away, or back in.
const FOLDS: Duration = Duration::from_millis(280);
/// A line that no longer fits the filters, on its way out: the table it is drawn from, and the listing over it.
struct Leaving { table: Arc<Table>, at: usize, id: String, above: Option<String>, since: Instant }
#[derive(Default)]
struct Folding { out: Vec<Leaving>, back: HashMap<String, Instant> }
/// How far it is, 0 to 1.
fn folded(since: Instant, now: Instant) -> f32 { woke_ui::parts::moves::ease((now.saturating_duration_since(since).as_secs_f32() / FOLDS.as_secs_f32()).min(1.)) }
impl Folding {
    fn follow(&mut self, was: Table, is: &Table, now: Instant) {
        let runs = |since: Instant| now.saturating_duration_since(since) < FOLDS;
        self.out.retain(|l| runs(l.since));
        self.back.retain(|_, since| runs(*since));
        let (before, after): (Vec<&str>, Vec<&str>) = (was.ids().collect(), is.ids().collect());
        for id in after.iter().filter(|id| !before.contains(id)) { self.back.insert(id.to_string(), now); }
        self.out.retain(|l| !after.contains(&l.id.as_str()));
        let gone: Vec<(usize, String, Option<String>)> = before.iter().enumerate().filter(|(_, id)| !after.contains(id)).map(|(i, id)| (i, id.to_string(), i.checked_sub(1).map(|i| before[i].to_owned()))).collect();
        if gone.is_empty() { return }
        let table = Arc::new(was);
        for (at, id, above) in gone { self.back.remove(&id); self.out.push(Leaving { table: table.clone(), at, id, above, since: now }) }
    }
}

struct Cell { text: SharedString, tone: Option<Tone> }
struct Line {
    row: Row,
    way: Way,
    cells: Vec<Cell>,
    in_range: bool,
    /// The price in the player's own unit, when the seller asked in another.
    yours: Option<SharedString>,
    /// A seller with several rows: their colour, and how many listings they have here.
    seller: Option<(Rgba, u32)>,
    /// Their cheapest, which the others fold under: whether those are shown.
    fold: Option<bool>,
    dots: Vec<SocketDot>,
    runes: Vec<RuneSlot>,
    /// A Valdo map's mods the profile rates.
    marks: Vec<(String, Rating)>,
}

/// Everything the table draws, worked out once per change.
#[derive(Default)]
pub(crate) struct Table {
    view: View,
    listings: Vec<Grouped>,
    lines: Vec<Line>,
    columns: Vec<Column>,
    /// How many of them fit.
    fit: usize,
    /// Filtered here.
    narrowed: bool,
    runes: usize,
    warnings: Vec<String>,
    /// Loaded, before the coins and tighter ranges take rows out.
    loaded: usize,
    terse: Terse,
    /// The least the tags' column can be.
    tags_need: f32,
    /// Taken out by a Valdo map's Has and Not.
    hidden: usize,
    /// "4 of 10 shown · 6 are 20 from the gem": what was left out as the trade site can't be asked for it.
    left_out: Option<String>,
    /// The room its rated mods take on a line.
    marks: f32,
    /// A rare searched with none of its mods: these can't price it.
    blank: bool,
    any_yours: bool,
    /// No quality on any of them, and no room for an empty column.
    no_quality: bool,
    no_sockets: bool,
    /// Set when the table is short of room.
    snug: Option<Snug>,
    counts: bool,
    tags: bool,
    twice: bool,
    /// What the widest of them takes beyond the usual "Corrupted".
    tags_more: f32,
    all_stale: bool,
    ways: Ways,
    /// Loaded beasts with the Blood Altar's keep mod.
    keeps: usize,
    /// Every row is a merchant's.
    all_shops: bool,
    /// Sellers with enough of them.
    bulk_sellers: usize,
    /// Those with fewer than asked for, but more than one.
    fewer: usize,
}

/// Room for a seller's name, when Settings has it on every line; short of room, its least.
const SELLER: f32 = 92.;
const SELLER_LEAST: f32 = 54.;
/// The button a word is said on, for a moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Spot { Bulk, Keep, Pricier, Again, /** Nothing says it: enough of the gem as it is asked for. */ Gem }
/// How many pages a gem's search loads by itself until enough of them fit.
const GEM_PAGES: usize = 3;
/// Why Load more brought nothing, and until when the trade site wants no more.
struct Stopped { why: String, until: Option<Instant> }

/// "20% keep" on a beast.
const KEEP: f32 = 66.;
/// The least room a line's rated mods get. They shrink to what the other columns leave; a tooltip has each whole.
const MARKS: f32 = 90.;
/// A rated mod's chip: about what its words take, at most 20em.
fn mark_width(label: &str) -> f32 { (label.chars().count() as f32 * 5.6 + 10.).min(220.) + 5. }

pub(crate) struct Listings {
    search: ListingSearch,
    query: ListingQuery,
    /// The numbers' columns, as the last search was made.
    columns: Vec<Column>,
    /// The rows as searched, to know when the table is of an older search.
    pub(crate) asked: serde_json::Value,
    /// When, by the PC's clock.
    pub(crate) made_at: f64,
    /// Its name in the player's own price checks.
    pub(crate) name: String,
    searched: Vec<StatRow>,
    /// What a gem's listings are looked through for. It stays while they are an older search's.
    gem: super::tooltip_gem::GemWant,
    /// How the filters now relate to that search.
    pub(crate) now: Results,
    /// What's picked of the two below, read by a loading that runs: it ends when its own is put off.
    want: Arc<Mutex<(bool, bool, u32)>>,
    /// Whether the listings before were looked at as Bulk, for when the trade site puts them back.
    before: Option<bool>,
    /// They're back: whether the search still to come was asked for as Bulk.
    to_come: Option<bool>,
    bulk: bool,
    /// How many a seller has at least while Bulk is on.
    least: u32,
    /// Sellers whose every listing is shown.
    open: HashSet<String>,
    /// Only beasts with a chance not to be used up.
    keep: bool,
    /// The currency was picked on the chip: it stays while the next answer is awaited.
    by_coin: bool,
    past: Option<f64>,
    note: Option<(Spot, SharedString)>,
    loading_more: bool,
    stopped: Option<Stopped>,
    wait: Option<(Instant, Duration)>,
    slow: Slow,
    table: Table,
    folding: Folding,
    /// Weighed with a divine's worth.
    pub(crate) rated: bool,
    /// The line under the mouse. Kept by line, not by seller: going from one straight to the next,
    /// the new one can hear of it before the old one does.
    pub(crate) over: Option<usize>,
}

impl Table {
    /// The first listing of each line.
    fn ids(&self) -> impl Iterator<Item = &str> { self.lines.iter().map(|l| self.listings[l.row.members[0]].listing.id.as_str()) }
}
impl Listings {
    /// As it was asked for, also while the ones before are still shown.
    pub(crate) fn is_bulk(&self) -> bool { self.to_come.unwrap_or(self.bulk) }
    fn new(search: ListingSearch, query: ListingQuery, columns: Vec<Column>, asked: serde_json::Value, name: String, searched: Vec<StatRow>) -> Listings {
        Listings {
            search, query, columns, asked, made_at: now_ms().round(), name, searched, gem: Default::default(), now: Results::Current, want: Arc::new(Mutex::new((false, false, 0))), before: None, to_come: None, bulk: false, least: 0, open: HashSet::new(), keep: false, by_coin: false, past: None, note: None, loading_more: false, stopped: None, wait: None, slow: Slow::new(), table: Table::default(), folding: Folding::default(), rated: false, over: None,
        }
    }
    /// Whose lines are lit.
    pub(crate) fn lit(&self) -> Option<&str> {
        let x = &self.table.listings[self.table.lines.get(self.over?)?.row.members[0]].listing;
        Some(x.account_name.as_str()).filter(|n| !x.is_mine && !n.is_empty())
    }
    #[cfg(test)]
    pub(crate) fn lines(&self) -> usize { self.table.lines.len() }
    pub(crate) fn league(&self) -> &str { &self.query.search.league }
    /// They were found by a search of before, at this time: one looked back at.
    pub(crate) fn then(&self) -> Option<f64> { self.table.view.then }
    pub(crate) fn found(&self) -> Option<&woke_net::trade::listing::SearchResult> { self.table.view.result.as_deref() }
    pub(crate) fn loaded(&self) -> &[Listing] { &self.table.view.listings }
    /// The trade site refused the newer search: these are of the one before.
    pub(crate) fn is_put_back(&self) -> bool { self.table.view.limit_old }
    /// Seconds until Load more can be pressed.
    pub(crate) fn more_wait(&self) -> f64 {
        self.stopped.as_ref().and_then(|s| s.until).map_or(0., |t| t.saturating_duration_since(Instant::now()).as_secs_f64().ceil())
    }
    /// Said beside Load more. A wait the trade site named shows on the button instead.
    pub(crate) fn more_failed(&self) -> Option<&str> {
        if self.table.view.page_no_answer { return Some(NO_ANSWER) }
        self.stopped.as_ref().filter(|s| s.until.is_none()).map(|s| s.why.as_str())
    }
    fn said(&self, spot: Spot) -> Option<gpui::Div> {
        self.note.as_ref().filter(|n| n.0 == spot).map(|n| div().ml(px(4.)).child(n.1.clone()))
    }
}

/// A search without its currency: the same for all of them.
fn any_currency(asked: &serde_json::Value) -> String {
    let mut asked = asked.clone();
    if let Some(price) = asked.pointer_mut("/query/filters/trade_filters/filters").and_then(|f| f.as_object_mut()) { price.remove("price"); }
    asked.to_string()
}

/// The rows a search is about: their places in this list are the ones its columns and checks go by.
fn stat_rows(stats: &[FilterOrGroup], poe2: bool) -> Vec<StatRow> {
    stats.iter().filter(|s| s.is_sent()).map(|s| {
        let r = s.head();
        StatRow {
            trade_id: r.trade_id.clone(), stat_ref: r.stat_ref.clone(), text: r.text.clone(), disabled: r.disabled,
            is_group: matches!(s, FilterOrGroup::Group(_)), not: r.not, has_option: r.option.is_some(), map_extra: r.map_extra,
            roll: r.roll.as_ref().map(|r| ColumnRoll { value: r.value, min: r.min, max: r.max, dp: r.dp, is_negated: r.is_negated, better: r.better }),
            total: parts(&r.stat_ref, poe2),
        }
    }).collect()
}
fn parts(stat: &str, poe2: bool) -> Option<Vec<(String, f64)>> {
    rule_parts(stat, poe2).map(|p| p.into_iter().map(|(r, n)| (r.to_string(), n)).collect())
}

/// A captured beast's chance not to be used up at the Blood Altar.
fn beast_keep(category: Option<&ItemCategory>, item: &serde_json::Value) -> Option<u32> {
    if category != Some(&ItemCategory::CapturedBeast) { return None }
    item.get("explicitMods")?.as_array()?.iter().find_map(|m| woke_net::related::beasts::keep_chance(&woke_net::table::tip::mod_text(m)))
}
fn values(data: &woke_core::GameData, item: &serde_json::Value, category: Option<&ItemCategory>, columns: &[Column]) -> Vec<Cell> {
    let stats = ListedStats::read(data, item, category);
    columns.iter().map(|c| {
        let v = c.value(item, &stats, data.is_poe2());
        Cell { text: c.text(v).into(), tone: c.tone(v) }
    }).collect()
}
fn joined(cells: &[Cell]) -> String {
    cells.iter().map(|c| c.text.as_ref()).collect::<Vec<_>>().join("|")
}

fn here_chip(range: String) -> gpui::Div {
    div().flex_none().ml(px(3.)).px(px(3.)).border_1().border_color(Rgba { a: 0.6, ..INFO }).num(XS).text_color(INFO).whitespace_nowrap().child(range)
}

fn mix(a: Rgba, b: Rgba, k: f32) -> Rgba {
    let m = |x: f32, y: f32| x * k + y * (1. - k);
    Rgba { r: m(a.r, b.r), g: m(a.g, b.g), b: m(a.b, b.b), a: 1. }
}

impl Panel {
    pub fn with_market(mut self, market: Market) -> Panel {
        self.frame.client = Some(market.client.clone());
        self.market = Some(market);
        self
    }
    pub(crate) fn rates(&self) -> Rates {
        self.market.as_ref().map(|m| m.prices.book().rates(self.kit.unit())).unwrap_or_default()
    }

    /// The trade site's request for the check as it stands.
    pub fn body(&self) -> Option<serde_json::Value> {
        let p = self.preset();
        woke_price::trade::search_body(&self.data, &p.filters, &p.stats).ok()
    }

    fn log_name(&self) -> String {
        let p = self.preset();
        let asked = woke_price::trade::search_request(&self.data, &p.filters, &p.stats).unwrap_or_default();
        super::check_log::log_key(&p.filters.trade.league, &asked)
    }

    pub(crate) fn columns(&self) -> Vec<Column> {
        let p = self.preset();
        let rows = stat_rows(&p.stats, self.data.is_poe2());
        let places: Vec<Option<u8>> = p.stats.iter().filter(|s| s.is_sent()).map(|s| s.head().roll.as_ref().and_then(|r| r.dp_places)).collect();
        let mut columns = cols::stat_columns_with_places(&rows, &places);
        // Listings show all their sockets, so yours are all counted there too.
        for c in columns.iter_mut().filter(|c| c.key.contains("|item.rune_sockets|")) { c.yours = self.item.rune_sockets.map(f64::from).or(c.yours) }
        let added: Vec<AddedRow> = p.filters.added_mods.iter().filter(|m| m.options.is_empty() && !woke_price::add_list::is_named(&m.trade_id)).map(|m| AddedRow {
            stat_ref: m.stat_ref.clone(), trade_id: m.trade_id.clone(), kind: format!("{:?}", m.kind).to_lowercase(), min: m.min, max: m.max, disabled: m.disabled, group: m.group,
            not_group: p.filters.added_groups.iter().any(|g| g.id == m.group && g.kind == AddedGroupType::Not), total: parts(&m.stat_ref, self.data.is_poe2()), reversed: m.reversed,
        }).collect();
        columns.extend(cols::added_columns(&self.data, &added, &rows, Some(&self.item)));
        columns
    }

    /// Searches by the ticked rows. Any wait the trade site asks for is kept by the client.
    pub fn search(&mut self, bulk: bool, fresh: bool, cx: &mut Context<Self>) { self.run_search(bulk, fresh, false, cx) }
    /// The trade site didn't answer: asks for what's missing. A search answered in the last few minutes isn't sent again.
    pub(crate) fn try_again(&mut self, cx: &mut Context<Self>) {
        let bulk = self.listings.as_ref().is_some_and(Listings::is_bulk);
        self.run_search(bulk, false, true, cx);
    }
    fn query_of(&self, body: &serde_json::Value, columns: &[Column], fresh: bool) -> ListingQuery {
        let trade = &self.preset().filters.trade;
        let (data, category, shown) = (self.data.clone(), self.item.category.clone(), columns.to_vec());
        ListingQuery {
            search: Search { body: body.clone(), league: trade.league.clone(), fresh, as_is: true },
            item: Arc::as_ptr(&self.item) as usize as u64,
            currency: trade.currency.clone(),
            collapse_merchant: trade.collapse_merchant,
            sellers_once: trade.counts_sellers_once(),
            same: Arc::new(move |a, b| {
                let of = |l: &Listing| (beast_keep(category.as_ref(), &l.listed_item), joined(&values(&data, &l.listed_item, category.as_ref(), &shown)));
                of(a) == of(b)
            }),
        }
    }
    fn new_search(&self, market: &Market, cx: &mut Context<Self>) -> ListingSearch {
        let (tell, mut heard) = futures::channel::mpsc::unbounded();
        cx.spawn(async move |this, cx| {
            while heard.next().await.is_some() {
                while heard.try_recv().is_ok() {}
                if this.update(cx, |this: &mut Panel, cx| this.recount(cx)).is_err() { break }
            }
        }).detach();
        ListingSearch::new(&market.client, move || { let _ = tell.unbounded_send(()); })
    }
    /// What this very search found another day, at `then`. The trade site isn't asked.
    pub(crate) fn show_past(&mut self, found: &woke_net::trade::listing::SearchResult, listings: Vec<Listing>, then: f64, cx: &mut Context<Self>) {
        let (Some(market), Some(body)) = (self.market.clone(), self.body()) else { return };
        let (columns, name) = (self.columns(), self.log_name());
        let (rows, query) = (stat_rows(self.stats(), self.data.is_poe2()), self.query_of(&body, &columns, false));
        self.chart_gives_way(cx);
        let search = self.new_search(&market, cx);
        search.put_back(&query, found.clone(), listings, then);
        self.tooltip.motion.searched();
        self.listings = Some(Listings { gem: self.gem_wants(), ..Listings::new(search, query, columns, body, name, rows) });
        self.recount(cx);
    }
    fn run_search(&mut self, bulk: bool, fresh: bool, again: bool, cx: &mut Context<Self>) {
        // A header number you emptied is off, though its box still has the keyboard. The one typed in goes first: its other end gives way.
        if let Some(id) = self.typed { self.left_box(id, cx) }
        for id in self.boxes.keys().copied().collect::<Vec<_>>() { self.left_box(id, cx) }
        if self.asks_which() { return if !bulk { self.asked_early(super::unid::Asked::Search) } }
        if self.answered_elsewhere(cx) { return }
        let by_coin = self.take_coins() || self.listings.as_ref().is_some_and(|l| l.by_coin);
        self.know_any();
        let (Some(market), Some(body)) = (self.market.clone(), self.body()) else { return };
        let (columns, name) = (self.columns(), self.log_name());
        let (rows, query) = (stat_rows(self.stats(), self.data.is_poe2()), self.query_of(&body, &columns, fresh));
        market.prices.want();
        market.client.count_as(woke_net::trade::allowance::type_label(&self.item));
        let keep = self.listings.as_ref().is_some_and(|l| l.keep);
        let before = self.listings.as_ref().filter(|l| !l.table.view.listings.is_empty()).map(|l| l.bulk).or_else(|| self.listings.as_ref().and_then(|l| l.before));
        self.chart_gives_way(cx);
        // The same verdict again is a new point when it's from a new search.
        self.log.last = None;
        let search = match self.listings.take() {
            Some(l) => l.search,
            None => self.new_search(&market, cx),
        };
        let least = self.kit.maps.bulk_least();
        if again { search.try_again(query.clone()) } else { search.search(query.clone()) }
        self.tooltip.motion.searched();
        self.listings = Some(Listings { gem: self.gem_wants(), before, keep, by_coin, bulk, least, want: Arc::new(Mutex::new((bulk, keep, least))), ..Listings::new(search, query, columns, body, name, rows) });
        self.recount(cx);
        self.count_up(cx);
        if bulk { self.load_enough(Spot::Bulk, cx) } else if keep { self.load_enough(Spot::Keep, cx) } else if !self.gem_wants().vaal.is_none() { self.load_enough(Spot::Gem, cx) }
    }

    fn six_sockets(&self) -> bool {
        use ItemCategory::*;
        !self.data.is_poe2() && matches!(self.item.category, Some(BodyArmour | Bow | Staff | Warstaff | TwoHandedAxe | TwoHandedMace | TwoHandedSword))
    }
    fn is_gem(&self) -> bool { self.item.category == Some(ItemCategory::Gem) }
    fn shows_level(&self) -> bool { self.preset().filters.item_level.as_ref().is_some_and(|f| !f.disabled) }
    fn shows_quality(&self) -> bool { self.is_gem() || self.preset().filters.quality.as_ref().is_some_and(|f| !f.disabled) }

    /// Works the table out again from what the search has loaded.
    /// The mods the loaded Valdo maps have are the ones "Add a mod" offers.
    fn note_valdo_mods(&mut self) {
        if !self.is_valdo() { return }
        let Some(l) = self.listings.as_ref() else { return };
        let lines: Vec<String> = l.search.view().listings.iter().flat_map(|x| valdo::listing_lines(&x.listed_item)).collect();
        if self.kit.maps.change(|set| valdo::remember(set, lines)) { self.map_facts() }
    }
    pub(crate) fn recount(&mut self, cx: &mut Context<Self>) {
        let Some(market) = self.market.clone() else { return };
        self.note_valdo_mods();
        let Some(l) = self.listings.as_mut() else { return };
        let poe2 = self.data.is_poe2();
        let view = l.search.view();
        // Refused for now, or not answered: the listings from before stay as they were looked at.
        if !view.fetching && view.result.is_some() && (view.limit_wait.is_some() || view.no_answer) && let Some(b) = l.before.take() {
            l.to_come = Some(l.bulk);
            l.bulk = b;
        }
        *l.want.lock().unwrap_or_else(|e| e.into_inner()) = (l.bulk, l.keep, l.least);
        let Some(l) = self.listings.as_ref() else { return };
        let grouped = l.search.grouped();
        let loaded = view.listings.len();
        let category = self.item.category.as_ref();
        let grouped: Vec<Grouped> = match &l.now {
            Results::Narrowed(checks) => grouped.into_iter().filter(|g| local::fits(checks, &g.listing.listed_item, &ListedStats::read(&self.data, &g.listing.listed_item, category), poe2)).collect(),
            _ => grouped,
        };
        // A Valdo map's Has and Not filter what's loaded: the trade site can't search its mods.
        let (hides, profile) = if self.is_valdo() {
            let set = self.kit.maps.set();
            (Some(self.maps.valdo.hides(&set)), Some(set.profile().clone()))
        } else { (None, None) };
        let hidden = hides.as_ref().map_or(0, |h| view.listings.iter().filter(|x| h.hides(&x.listed_item)).count());
        let grouped: Vec<Grouped> = match &hides { Some(h) if hidden > 0 => grouped.into_iter().filter(|g| !h.hides(&g.listing.listed_item)).collect(), _ => grouped };
        // Nor can it be asked how a gem got its level.
        let left_out = l.gem.left_out(view.listings.iter());
        let grouped: Vec<Grouped> = if left_out.is_some() { grouped.into_iter().filter(|g| l.gem.fits(&g.listing)).collect() } else { grouped };
        let keeps = view.listings.iter().filter(|x| beast_keep(category, &x.listed_item).is_some()).count();
        let grouped: Vec<Grouped> = if l.keep { grouped.into_iter().filter(|g| beast_keep(category, &g.listing.listed_item).is_some()).collect() } else { grouped };
        // Filtered here, the columns are the filters' own.
        let own = matches!(l.now, Results::Narrowed(_)).then(|| self.columns());
        let columns = own.as_deref().unwrap_or(&l.columns);
        let worth = Worth::of_listings(&market.prices.book(), self.kit.unit(), &l.query.search.league);
        let rated = worth.rates.divine.is_some();
        // As old as they were then, for a search looked back at.
        let now = view.then.unwrap_or_else(now_ms);
        let times: HashMap<String, u32> = grouped.iter().map(|g| (g.listing.id.clone(), g.listed_times)).collect();
        let plain: Vec<_> = grouped.iter().map(|g| g.listing.clone()).collect();
        // A seller with many listings doesn't move the price: only their cheapest counts.
        let once = l.query.sellers_once;
        let cheapest = |all: &[Listing]| -> Vec<Listing> { rows::cheapest_of_each(all, |x| worth.listing(x)).into_iter().map(|i| all[i].clone()).collect() };
        let found: Insight = if once { insight::build(&cheapest(&plain), |_| 1, &worth, now) } else { insight::build(&plain, |x| times.get(&x.id).copied().unwrap_or(1), &worth, now) };
        // Your place among all sellers, not among those of one currency, unless that is how you always search.
        // It stays as the same search in any currency found it.
        let one_coin = Coins::of(l.query.currency.as_deref()) != Coins::All && l.query.currency != self.kit.player().currency;
        let ranks = self.listed.is_shown().then(|| (any_currency(&l.asked), one_coin));
        let asks = (view.then.is_none() && !one_coin && !view.limit_old && self.listed.is_shown() && l.query.search.league == self.title).then(|| self.read_asks(&view, &grouped, &found.dropped, &l.now, &Worth::of_sales(&market.prices.book(), self.kit.unit(), &l.query.search.league), once));
        let mut listings = grouped.clone();
        let many = if l.bulk { rows::sellers(rows::of_bulk_sellers(&listings, 2)) } else { 0 };
        if l.bulk { listings = rows::of_bulk_sellers(&listings, l.least).into_iter().cloned().collect() }
        let bulk_sellers = if l.bulk { rows::sellers(&listings) } else { 0 };
        let fewer = many - bulk_sellers;

        let ways = Ways::read(&grouped, &listings, self.can_sign_in());
        let marked: Vec<Vec<(String, Rating)>> = listings.iter().map(|g| profile.as_ref().map_or(vec![], |p| valdo::marks(&g.listing.listed_item, p))).collect();
        let marks = marked.iter().map(|m| m.iter().take(3).map(|m| mark_width(&m.0)).sum::<f32>() + if m.len() > 3 { 22. } else { 0. }).fold(0., f32::max);
        let runes = if poe2 { listings.iter().map(|g| rune_slots(&g.listing.listed_item).len()).max().unwrap_or(0) } else { 0 };
        let runes = if runes > 0 { runes.max(self.item.rune_sockets.unwrap_or(0) as usize) } else { 0 };
        let (corrupted, sanctified, fractured, desecrated) = (|g: &Grouped| g.listing.corrupted == Some(true), |g: &Grouped| g.listing.sanctified, |g: &Grouped| g.listing.fractured, |g: &Grouped| g.listing.desecrated);
        let tags = listings.iter().any(|g| corrupted(g) || sanctified(g) || fractured(g) || desecrated(g) || found.dropped.contains_key(&g.listing.id));
        let twice = listings.iter().any(|g| corrupted(g) && g.listing.twice_corrupted);
        let tags_more = listings.iter().map(|g| match (corrupted(g) || sanctified(g) || found.dropped.contains_key(&g.listing.id), fractured(g), desecrated(g)) {
            (true, ..) => 0f32,
            (_, true, true) => 24.,
            (_, _, true) => 8.,
            _ => 0.,
        }).fold(if twice { 40. } else { 0. }, f32::max);
        let (gem, level, quality, stack) = (self.is_gem(), self.shows_level(), self.shows_quality(), self.item.stack_size.is_some());
        let mut width = 200. + if self.seller == Seller::No { 0. } else { SELLER as f64 };
        for on in [stack, level, gem, quality, self.six_sockets()] { if on { width += NUMBER as f64 } }
        if runes > 0 { width += 16. + 18. * runes as f64 }
        if tags { width += 60. }
        width += tags_more as f64;
        if keeps > 0 { width += KEEP as f64 }
        width += ways.sets_aside(listings.iter().any(|g| g.listed_times > 1));
        let marks = marks.min((self.room() - width as f32 - 6.).max(MARKS));
        width += marks as f64;
        let fit = cols::columns_that_fit(self.room() as f64, width, 1., columns.len()).min(columns.len());

        // Each has its own item and door, so only the same copies share a row: those came folded.
        let mut made = rows::group(&listings, now, &found.dropped, |g| g.listing.id.clone());
        if worth.rates.divine.is_some() { rows::sort_by_value(&mut made, |r| worth.listing(&listings[r.members[0]].listing)) }

        // One row for each seller, their cheapest. The rest fold under it.
        let counts = made.iter().any(|r| r.count > 1);
        let mut at: HashMap<&str, usize> = HashMap::new();
        let mut by_seller: Vec<Vec<Row>> = vec![];
        for row in made {
            let who = listings[row.members[0]].listing.account_name.as_str();
            match at.get(who).filter(|_| !who.is_empty()) {
                Some(n) => by_seller[*n].push(row),
                None => { at.insert(who, by_seller.len()); by_seller.push(vec![row]) }
            }
        }
        let mut tones = 0;
        let mut shown = vec![];
        for mut theirs in by_seller {
            if theirs.len() == 1 { shown.extend(theirs.pop().map(|r| (r, None, None))); continue }
            let seller = Some((SELLERS[tones % SELLERS.len()], theirs.iter().map(|r| r.count).sum::<u32>()));
            tones += 1;
            let open = l.open.contains(&listings[theirs[0].members[0]].listing.account_name);
            // Folded, the row says how many they have in all, not how many at this price.
            if !open { theirs.truncate(1); theirs[0].count = 1 }
            shown.extend(theirs.into_iter().enumerate().map(|(i, r)| (r, seller, (i == 0).then_some(open))));
        }
        let mut lines = vec![];
        for (row, seller, fold) in shown {
            let x = &listings[row.members[0]].listing;
            let in_range = found.range.as_ref().zip(found.prices.get(&x.id)).is_some_and(|(r, c)| row.dropped.is_none() && *c >= r.low && *c <= r.high);
            lines.push(Line {
                cells: values(&self.data, &x.listed_item, self.item.category.as_ref(), &columns[..fit]),
                in_range, seller, fold,
                yours: worth.your_unit(x.price_amount, &x.price_currency).map(Into::into),
                dots: if self.preset().filters.socket_colours.is_some() { socket_dots(&x.listed_item) } else { vec![] },
                runes: if runes > 0 { rune_slots(&x.listed_item) } else { vec![] },
                marks: marked[row.members[0]].clone(),
                way: ways.of(x), row,
            });
        }
        let blank = self.is_blank();
        // Listings found without a rare's mods say nothing about its price.
        let judged = if blank { insight::build(&[], |_| 1, &worth, now) } else { found.clone() };
        let warnings = if blank { vec!["No mods are selected, so these listings can’t price this rare. Select the mods that matter, then search.".into()] } else { judged.signals.iter().filter(|s| s.kind != insight::SignalKind::Old).map(|s| s.text.clone()).collect() };
        let mut table = Table {
            // By all of them, so that nothing moves aside when a seller's open.
            any_yours: listings.iter().any(|g| worth.your_unit(g.listing.price_amount, &g.listing.price_currency).is_some()), counts,
            all_stale: !lines.is_empty() && lines.iter().all(|l| l.row.band == AgeBand::Stale),
            columns: columns.to_vec(), view, listings, lines, fit, runes, warnings, tags, twice, tags_more, loaded, hidden, left_out, marks, ways, keeps, bulk_sellers, fewer,
            narrowed: false, all_shops: false, blank, snug: None, no_quality: false, no_sockets: false, terse: Terse::No, tags_need: 0.,
        };
        table.all_shops = table.listings.iter().all(|g| g.listing.has_fee);
        // With no mods to show there is room for how much is for sale at each price.
        if table.counts && table.fit == 0 { table.ways.bar(table.lines.iter().map(|l| l.row.count).max().unwrap_or(1)) }
        if self.used(&table) > self.room() { table.ways.bar(1) }
        if self.used(&table) > self.room() { table.ways.tighten() }
        table.tags_need = Snug::of(&table).count;
        // Still too wide for the names that were asked for: they go before your own coin's price.
        let names_need = self.used(&table) - (SELLER - SELLER_LEAST) - Self::gives(&table);
        if self.seller != Seller::No && names_need > self.room() { table.any_yours = false }
        // Long headings, sockets or big text: stat columns go to the "+3", even the first, before the time would be cut.
        let wide = |t: &Table| self.used(t) - Self::gives(t) > self.room();
        // Twice, as what stands in the tags depends on it.
        let snug = |t: &mut Table| for _ in 0..2 { t.snug = Some(Snug::of(t)) };
        table.no_quality = look::widened() > 1. && wide(&table) && table.listings.iter().all(|g| g.listing.quality.as_deref().unwrap_or_default().is_empty());
        while table.fit > 1 && wide(&table) { table.fit -= 1 }
        // The last one, and "Yours" with it, stays when the prices and tags can stand closer, or say less.
        let closer = |t: &mut Table| for terse in [Terse::No, Terse::Short] {
            if wide(t) && (terse == Terse::No || t.tags) {
                t.terse = terse;
                snug(t);
            }
        };
        closer(&mut table);
        if table.fit > 0 && wide(&table) {
            table.fit = 0;
            // The room it had may do for the whole words.
            (table.terse, table.snug) = (Terse::No, None);
            closer(&mut table);
        }
        // Never so wide that the time is cut.
        if table.any_yours && wide(&table) {
            (table.any_yours, table.terse) = (false, Terse::No);
            snug(&mut table);
            closer(&mut table);
        }
        // Big text on a weapon with sockets: the item's tooltip has its runes, nothing else says how old it is.
        if table.runes > 0 && wide(&table) { table.runes = 0 }
        // The same for its quality and its links, in a window made very narrow.
        if wide(&table) { (table.no_quality, table.no_sockets) = (true, true) }
        // A tag may reach into the gap after it, never into the next column: too wide even for that, there are none.
        let names = if self.seller == Seller::No { 0. } else { SELLER - SELLER_LEAST };
        let over = |t: &Table| self.used(t) - Self::gives(t) - names - self.room();
        if table.tags && over(&table) > 6. {
            table.terse = Terse::Gone;
            snug(&mut table);
        }
        let over = over(&table);
        if let Some(s) = table.snug.as_mut().filter(|_| over > 0. && table.tags) { s.count -= over.min(6.) }
        // Still too wide: the rated mods are cut shorter.
        let over = (self.used(&table) - self.room()).max(0.);
        table.marks -= over.min(table.marks);
        let (still, now_here) = (self.tooltip.motion.off(cx), cx.background_executor().now());
        let wait = table.view.limit_wait.as_deref().and_then(wait_named);
        let Some(l) = self.listings.as_mut() else { return };
        let narrowed = matches!(l.now, Results::Narrowed(_));
        table.narrowed = narrowed;
        let was = std::mem::replace(&mut l.table, table);
        l.rated = rated;
        // Only what the filters here take away or give back folds: a new search's listings come in.
        if (narrowed || was.narrowed) && !still && !l.table.view.fetching && l.table.columns.len() == was.columns.len() { l.folding.follow(was, &l.table, now_here) } else { l.folding = Folding::default() }
        let settled = l.table.view.result.is_some() && !l.table.view.fetching && l.table.view.then.is_none();
        let starts = wait.is_some() && l.wait.is_none();
        match wait {
            Some(s) if starts => l.wait = Some((Instant::now(), Duration::from_secs_f64(s as f64))),
            None => l.wait = None,
            _ => {}
        }
        self.wind_clock(cx);
        if starts { self.count_down(cx) }
        self.tell_mark(judged.range.as_ref().map(|r| r.fair).filter(|_| settled), cx);
        self.log_check(settled.then_some(&judged), cx);
        self.keep_past(settled.then_some(&judged), cx);
        if let Some((of, one_coin)) = ranks { self.listed.found_by(of, asks.is_some(), one_coin) }
        if let Some(asks) = asks { self.tell_asks(asks, cx) }
        self.tell_worth(settled.then_some(judged));
        cx.notify();
    }

    /// The search went out and nothing came back yet.
    fn unanswered(&self) -> bool { self.listings.as_ref().is_some_and(|l| l.table.view.fetching && l.table.view.listings.is_empty() && l.wait.is_none()) }
    /// A tick a second while it's unanswered, for the slow answer's clock.
    fn count_up(&self, cx: &mut Context<Self>) {
        let Some(began) = self.listings.as_ref().map(|l| l.slow.began) else { return };
        cx.spawn(async move |this, cx| loop {
            cx.background_executor().timer(Duration::from_secs(1)).await;
            let more = this.update(cx, |this, cx| {
                let more = this.unanswered() && this.listings.as_ref().is_some_and(|l| l.slow.began == began);
                if more { cx.notify() }
                more
            });
            if !more.unwrap_or(false) { break }
        }).detach();
    }

    /// Each line's tag.
    #[cfg(test)]
    pub(crate) fn tags_shown(&self) -> Vec<Option<&'static str>> { self.listings.as_ref().map_or(vec![], |l| l.table.lines.iter().map(|x| l.table.tag(x.row.dropped, &l.table.listings[x.row.members[0]].listing).map(|t| t.1)).collect()) }
    #[cfg(test)]
    pub(crate) fn open_sellers(&mut self, cx: &mut Context<Self>) {
        if let Some(l) = self.listings.as_mut() { l.open = l.table.listings.iter().map(|g| g.listing.account_name.clone()).collect() }
        self.recount(cx);
    }
    /// Asks the same once more; the first request stays open.
    #[cfg(test)]
    pub(crate) fn can_ask_again(&self) -> bool { self.listings.as_ref().is_some_and(|l| l.search.stage() == woke_net::trade::ask::Stage::Ready) }
    /// The trade site's wait is over: the next tick searches.
    #[cfg(test)]
    pub(crate) fn end_wait(&mut self) { if let Some(l) = self.listings.as_mut() { l.wait = Some((Instant::now(), Duration::ZERO)) } }
    #[cfg(test)]
    pub(crate) fn asks_shown(&self) -> Vec<f64> { self.listings.as_ref().map_or(vec![], |l| l.table.lines.iter().map(|x| l.table.listings[x.row.members[0]].listing.price_amount).collect()) }
    #[cfg(test)]
    pub(crate) fn is_silent(&self) -> bool { self.listings.as_ref().is_some_and(|l| l.table.view.no_answer) }
    #[cfg(test)]
    pub(crate) fn is_bulk(&self) -> bool { self.listings.as_ref().is_some_and(|l| l.bulk) }
    #[cfg(test)]
    pub(crate) fn loaded(&self) -> usize { self.listings.as_ref().map_or(0, |l| l.table.loaded) }
    #[cfg(test)]
    pub(crate) fn left_out(&self) -> Option<String> { self.listings.as_ref()?.table.left_out.clone() }
    #[cfg(test)]
    pub(crate) fn failure(&self) -> Option<String> { self.listings.as_ref()?.table.view.error.clone() }
    #[cfg(test)]
    pub(crate) fn said_on(&self, spot: Spot) -> Option<String> { self.listings.as_ref()?.note.as_ref().filter(|n| n.0 == spot).map(|n| n.1.to_string()) }
    #[cfg(test)]
    pub(crate) fn found_total(&self) -> Option<f64> { Some(self.listings.as_ref()?.table.view.result.as_ref()?.total) }
    pub(crate) fn ask_again(&mut self, cx: &mut Context<Self>) {
        let Some(l) = self.listings.as_mut() else { return };
        l.slow.pressed(l.search.ask_again());
        cx.notify();
    }

    /// The trade site's wait: a tick a second, then one search by itself.
    fn count_down(&self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| loop {
            cx.background_executor().timer(Duration::from_secs(1)).await;
            let more = this.update(cx, |this, cx| {
                cx.notify();
                let Some((from, all)) = this.listings.as_ref().and_then(|l| l.wait) else { return false };
                if from.elapsed() < all { return true }
                // As it was asked for, however the older listings are looked at meanwhile.
                let bulk = this.listings.as_ref().is_some_and(|l| l.to_come.unwrap_or(l.bulk && l.table.view.listings.is_empty()));
                this.search(bulk, false, cx);
                false
            });
            if !more.unwrap_or(false) { break }
        }).detach();
    }

    /// Says a word by the button, then takes it back.
    fn say_there(&mut self, spot: Spot, note: String, cx: &mut Context<Self>) {
        // The strip or the button under the listings says that one, for as long as it's so.
        let Some(l) = self.listings.as_mut().filter(|_| note != NO_ANSWER) else { return };
        let note = (spot, SharedString::from(note));
        l.note = Some(note.clone());
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_secs(if spot == Spot::Pricier { 4 } else { 3 })).await;
            let _ = this.update(cx, |this, cx| if let Some(l) = this.listings.as_mut().filter(|l| l.note.as_ref() == Some(&note)) { l.note = None; cx.notify() });
        }).detach();
    }
    fn after(&mut self, job: woke_net::Job<Option<String>>, then: impl FnOnce(&mut Panel, Option<String>, &mut Context<Self>) + 'static, cx: &mut Context<Self>) {
        let done = cx.background_spawn(async move { job.wait().unwrap_or_else(Some) });
        cx.spawn(async move |this, cx| {
            let note = done.await;
            let _ = this.update(cx, |this, cx| { then(this, note, cx); this.recount(cx) });
        }).detach();
    }

    /// Bulk and Keep Only filter what's loaded, so they load on until enough show.
    fn load_enough(&mut self, spot: Spot, cx: &mut Context<Self>) {
        let category = self.item.category.clone();
        let Some(l) = self.listings.as_ref() else { return };
        let (want, gem, collapse, same) = (l.want.clone(), l.gem, l.query.collapse_merchant, l.query.same.clone());
        let job = l.search.load_more(if spot == Spot::Gem { GEM_PAGES } else { usize::MAX }, move |v| {
            let (bulk, keep, least) = *want.lock().unwrap_or_else(|e| e.into_inner());
            // Put off meanwhile, or the search has to wait: these would be the older one's pages.
            if v.limit_wait.is_some() || !match spot { Spot::Bulk => bulk, Spot::Keep => keep, _ => !bulk } { return true }
            let all: Vec<Grouped> = woke_net::trade::listing::fold_seller_listings(&v.listings, collapse, &*same).into_iter()
                .filter(|g| gem.fits(&g.listing) && (!keep || beast_keep(category.as_ref(), &g.listing.listed_item).is_some())).collect();
            if bulk { rows::sellers(rows::of_bulk_sellers(&all, least)) >= rows::BULK_ENOUGH } else { rows::sellers(&all) >= currency::ENOUGH }
        });
        self.after(job, move |this, note, cx| {
            let still = this.listings.as_ref().is_some_and(|l| match spot { Spot::Bulk => l.bulk, Spot::Keep => l.keep, _ => false });
            if let Some(n) = note.filter(|_| still) { this.say_there(spot, n, cx) }
        }, cx);
    }
    pub(crate) fn toggle_bulk(&mut self, cx: &mut Context<Self>) {
        let Some(l) = self.listings.as_mut() else { return };
        (l.bulk, l.least) = (!l.bulk, self.kit.maps.bulk_least());
        l.note = None;
        let on = l.bulk;
        self.recount(cx);
        if on { self.load_enough(Spot::Bulk, cx) }
    }
    /// How many a bulk seller has at least: kept for every search. It loads nothing, and the listings follow.
    pub(crate) fn set_bulk_least(&mut self, n: f64, cx: &mut Context<Self>) {
        if !self.kit.maps.set_bulk_least(n) { return }
        if let Some(l) = self.listings.as_mut() { l.least = self.kit.maps.bulk_least(); self.recount(cx) }
        cx.notify();
    }
    /// Every seller with more than one, this time.
    pub(crate) fn show_fewer(&mut self, cx: &mut Context<Self>) {
        if let Some(l) = self.listings.as_mut() { l.least = 2 }
        self.recount(cx);
    }
    /// Shows a seller's other listings under their cheapest, or folds them.
    pub(crate) fn toggle_seller(&mut self, i: usize, cx: &mut Context<Self>) {
        let Some(l) = self.listings.as_mut() else { return };
        let Some(line) = l.table.lines.get(i).filter(|x| x.fold.is_some()) else { return };
        let who = l.table.listings[line.row.members[0]].listing.account_name.clone();
        if !l.open.remove(&who) { l.open.insert(who); }
        self.recount(cx);
    }
    pub(crate) fn toggle_keep(&mut self, cx: &mut Context<Self>) {
        let Some(l) = self.listings.as_mut() else { return };
        l.keep = !l.keep;
        l.note = None;
        let on = l.keep;
        self.recount(cx);
        if on { self.load_enough(Spot::Keep, cx) }
    }
    /// What the chip shows, and what Any is: the currency clicked to, before its search goes out too.
    pub(crate) fn coins(&self) -> (Coins, Option<&str>) {
        let now = self.preset().filters.trade.currency.as_deref();
        let asked = self.clicked_to().map_or(now, |t| t.as_deref());
        let shown = Coins::of(asked);
        (shown, if shown == Coins::All { asked } else { self.paid_in.mixed.as_ref().and_then(|m| m.as_deref()) })
    }
    /// The currency clicked to, unless another was picked elsewhere since or the preset is another.
    fn clicked_to(&self) -> Option<&Option<String>> {
        let (preset, from, to) = self.paid_in.to.as_ref()?;
        (*preset == self.presets.active && *from == self.preset().filters.trade.currency).then_some(to)
    }
    /// What Any goes back to: the last search in more than one currency, or how this item's checks start.
    fn know_any(&mut self) {
        let mixed = |c: &Option<String>| Coins::of(c.as_deref()) == Coins::All;
        let now = &self.preset().filters.trade.currency;
        if mixed(now) { self.paid_in.mixed = Some(now.clone()) }
        else if self.paid_in.mixed.is_none() { self.paid_in.mixed = Some(self.fresh(self.kit.player().start).and_then(|p| p.filters.trade.currency).filter(|c| mixed(&Some(c.clone())))) }
    }
    /// The next currency, searched for once the clicks rest. Any search before that takes it along.
    pub(crate) fn step_coins(&mut self, cx: &mut Context<Self>) {
        let (shown, mixed) = self.coins();
        let mixed = mixed.map(str::to_owned);
        let to = currency::next(shown, self.data.is_poe2(), mixed.as_deref());
        let now = self.preset().filters.trade.currency.clone();
        let to = to.tag().map(Into::into).or_else(|| mixed.clone());
        let turn = self.paid_in.turn + 1;
        self.paid_in = PaidIn { mixed: Some(mixed), to: Some((self.presets.active, now, to)), turn };
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(COINS_REST).await;
            let _ = this.update(cx, |this, cx| {
                if this.paid_in.turn != turn { return }
                let changed = this.clicked_to().is_some_and(|to| *to != this.preset().filters.trade.currency);
                if !changed { this.paid_in.to = None; return cx.notify() }
                if let Some(bulk) = this.listings.as_ref().map(Listings::is_bulk) { this.search(bulk, false, cx) }
            });
        }).detach();
    }
    /// The currency clicked to becomes the search's own.
    fn take_coins(&mut self) -> bool {
        let to = self.clicked_to().cloned();
        self.paid_in.to = None;
        let Some(to) = to else { return false };
        self.preset_mut().filters.trade.currency = to.clone();
        self.keep_currency(to);
        true
    }
    pub(crate) fn load_more(&mut self, cx: &mut Context<Self>) {
        let Some(l) = self.listings.as_mut().filter(|l| !l.loading_more && !l.table.view.fetching && l.more_wait() == 0.) else { return };
        (l.loading_more, l.stopped) = (true, None);
        let (job, began) = (l.search.load_more(MORE_PAGES, |_| false), l.slow.began);
        self.after(job, move |this, note, cx| {
            // A newer search has its own.
            let Some(l) = this.listings.as_mut().filter(|l| l.slow.began == began) else { return };
            l.loading_more = false;
            // The view keeps "no answer" itself: the next page that comes takes it away.
            let Some(why) = note.filter(|n| n != NO_ANSWER) else { return };
            let until = wait_named(&why).map(|s| Instant::now() + Duration::from_secs_f64(s));
            l.stopped = Some(Stopped { why, until });
            if until.is_some() { this.count_more(began, cx) }
        }, cx);
        cx.notify();
    }
    /// The trade site's wait on Load more: a tick a second. It loads nothing by itself.
    fn count_more(&self, began: Instant, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| loop {
            cx.background_executor().timer(Duration::from_secs(1)).await;
            let more = this.update(cx, |this, cx| { cx.notify(); this.listings.as_ref().is_some_and(|l| l.slow.began == began && l.more_wait() > 0.) });
            if !more.unwrap_or(false) { break }
        }).detach();
    }
    /// The round arrow. Results on screen don't turn into a wait: it says so and leaves them.
    pub(crate) fn refresh(&mut self, cx: &mut Context<Self>) {
        let (Some(l), Some(market)) = (self.listings.as_mut().filter(|l| !l.table.view.fetching), &self.market) else { return };
        l.note = None;
        match market.client.may_search() {
            Err(wait) => self.say_there(Spot::Again, wait, cx),
            // The pages too: a seller may have changed a price.
            Ok(()) => { let bulk = l.bulk; market.client.clear_trade_cache(); self.search(bulk, true, cx) }
        }
    }
    fn floor(&self) -> Option<currency::Floor> {
        let l = self.listings.as_ref()?;
        // Older listings under a wait are in the currency of their own search.
        if !l.table.view.source_capped || self.is_old() || l.is_put_back() { return None }
        currency::pricier_floor(&l.table.view.listings, l.query.currency.as_deref(), self.data.is_poe2(), l.past)
    }
    fn pricier(&mut self, cx: &mut Context<Self>) {
        let (Some(floor), Some(l)) = (self.floor(), self.listings.as_ref()) else { return };
        if l.table.view.fetching { return }
        let (job, began) = (l.search.load_pricier(l.query.clone(), floor.min), l.slow.began);
        if let Some(l) = self.listings.as_mut() { l.note = None }
        self.after(job, move |this, note, cx| {
            // A newer search has its own.
            let Some(l) = this.listings.as_mut().filter(|l| l.slow.began == began) else { return };
            match note.as_deref() {
                Some("none") => {
                    l.past = Some(floor.min);
                    this.say_there(Spot::Pricier, floor.none_new(), cx);
                }
                Some(n) => this.say_there(Spot::Pricier, n.into(), cx),
                None => {}
            }
        }, cx);
    }
    /// The search on the trade site: the answer on screen, or the filters as they are.
    pub(crate) fn trade_link(&self) -> Option<String> {
        let market = self.market.as_ref()?;
        let shown = self.listings.as_ref().filter(|l| !self.is_old() && !l.is_put_back());
        let id = shown.and_then(|l| l.table.view.result.as_ref()).map(|r| r.id.as_str());
        Some(woke_net::client::trade_link(&market.client.options(), &self.preset().filters.trade.league, &self.body()?, id))
    }
    /// For a click: the log says so when there is none.
    fn clicked_link(&self) -> Option<String> {
        let link = self.trade_link();
        if link.is_none() { woke_base::links::note(&format!("Trade was clicked, and there is no link: {}", if self.market.is_none() { "no trade site to ask" } else { "its search can't be made" })) }
        link
    }
    /// The check changed since its search.
    pub(crate) fn is_old(&self) -> bool {
        self.listings.as_ref().is_some_and(|l| !matches!(l.now, Results::Current))
    }
    /// The filters changed: the table is still right, filters what's loaded, or needs a new search.
    pub(crate) fn follow(&mut self, cx: &mut Context<Self>) {
        let Some(l) = self.listings.as_ref() else { return };
        let live = stat_rows(self.stats(), self.data.is_poe2());
        let now = local::compare(Some(&l.asked.to_string()), &l.searched, &live, |changes| self.body_with(changes));
        // Old listings aren't filtered as if they were today's: another filter asks for a new search.
        let now = if l.then().is_some() && matches!(now, Results::Narrowed(_)) { Results::Stale } else { now };
        let gem = if matches!(now, Results::Stale) { l.gem } else { self.gem_wants() };
        let recount = l.gem != gem || l.table.blank != self.is_blank() || matches!(l.now, Results::Narrowed(_)) || matches!(now, Results::Narrowed(_));
        if let Some(l) = self.listings.as_mut() { (l.now, l.gem) = (now, gem) }
        if recount { self.recount(cx) }
    }
    fn is_blank(&self) -> bool {
        let p = self.preset();
        actions::scope::is_blank_rare(&self.item, &p.filters, &p.stats)
    }
    fn body_with(&self, changes: &[Change]) -> Option<String> {
        if changes.is_empty() { return self.body().map(|b| b.to_string()) }
        let p = self.preset();
        let mut stats: Vec<_> = p.stats.iter().filter(|s| s.is_sent()).cloned().collect();
        for ch in changes {
            let row = stats[ch.row].head_mut();
            row.disabled = ch.disabled;
            if let Some(r) = &mut row.roll { (r.min, r.max) = (ch.min, ch.max) }
        }
        woke_price::trade::search_body(&self.data, &p.filters, &stats).ok().map(|b| b.to_string())
    }
    fn checks(&self) -> &[Check] {
        match self.listings.as_ref().map(|l| &l.now) { Some(Results::Narrowed(checks)) => checks, _ => &[] }
    }
    /// This row filters the loaded listings.
    pub(crate) fn filters_here(&self, id: RowId) -> bool {
        self.checks().iter().any(|c| self.stats().iter().filter(|s| s.is_sent()).nth(c.row).is_some_and(|s| s.head().id == id))
    }
    /// The tighter range on a column, for its header.
    fn range_here(&self, column: &Column) -> Option<String> {
        let place = |k: &str| k.split_once('|').map(|k| k.1.to_string());
        let check = self.checks().iter().find(|c| place(&c.column.key) == place(&column.key))?;
        let text = |v| column.text(Some(v));
        Some(match (check.min, check.max) {
            (Some(a), Some(b)) => format!("{}–{}", text(a), text(b)),
            (Some(a), None) => format!("≥{}", text(a)),
            (None, Some(b)) => format!("≤{}", text(b)),
            (None, None) => "has".into(),
        })
    }
    /// Loaded listings a Valdo map's Has and Not hide, of how many.
    pub(crate) fn hidden_by_valdo(&self) -> Option<(usize, usize)> {
        self.listings.as_ref().map(|l| (l.table.hidden, l.table.loaded))
    }
    /// Shown and loaded, while the table is filtered here.
    pub(crate) fn matched(&self) -> Option<(usize, usize, f64)> {
        let t = &self.listings.as_ref().filter(|l| matches!(l.now, Results::Narrowed(_)))?.table;
        Some((t.listings.len(), t.loaded, t.view.result.as_ref()?.total))
    }
    /// Only a new search can help: old listings, or few that fit with more to be found.
    pub(crate) fn search_glows(&self) -> bool {
        match self.matched() {
            Some((fit, loaded, total)) => fit < SHORT_LIST && (loaded as f64) < total,
            None => self.is_old(),
        }
    }

    pub(crate) fn ways(&self) -> impl Iterator<Item = &Way> {
        self.listings.iter().flat_map(|l| l.table.lines.iter().map(|l| &l.way))
    }
    /// None without listings.
    pub(crate) fn is_bulk_listing(&self) -> Option<bool> {
        self.listings.as_ref().map(|l| l.bulk)
    }

    fn any_rarity(&mut self, cx: &mut Context<Self>) {
        if let Some(r) = &mut self.preset_mut().filters.rarity { (r.value, r.disabled) = ("nonunique".into(), false) }
        self.search(false, false, cx);
    }
    /// Middle-click: the trade site's own whisper, for the seller of this line.
    fn copy_whisper(&mut self, i: usize, cx: &mut Context<Self>) {
        let Some((text, name)) = self.listings.as_ref().and_then(|l| { let x = &l.table.listings[l.table.lines.get(i)?.row.members[0]].listing; Some((x.whisper.clone()?, x.ign.clone())) }) else { return };
        self.say(if woke_ui::copy(text, cx) { format!("Whisper to {name} copied") } else { woke_ui::NOT_COPIED.into() }, cx);
    }
    /// Right-click: the listed item's menu, with its text for Path of Building.
    pub(crate) fn open_item_menu(&mut self, i: usize, at: gpui::Point<gpui::Pixels>, cx: &mut Context<Self>) {
        use woke_net::table::{pob::pob_text, tip::tip_item};
        let (Some(l), Some(market)) = (&self.listings, &self.market) else { return };
        let Some(t) = l.table.lines.get(i).and_then(|line| tip_item(&l.table.listings[line.row.members[0]].listing.listed_item)) else { return };
        let text = pob_text(&t);
        // Only a text the price check reads is offered.
        let read = woke_core::parse(&self.data, &text).ok();
        let info = read.as_ref().map_or(&self.item.info, |r| &r.info);
        let trade = &self.preset().filters.trade;
        let mut entry = Entry::new(&self.data, &market.client, &trade.league, info, !trade.merchant_only || trade.offline);
        entry.name = if t.name.is_empty() { t.base.clone() } else { t.name.clone() };
        entry.colour = match t.rarity { "UNIQUE" | "RELIC" => UNIQUE, "RARE" => RARE, "MAGIC" => MAGIC, _ => NORMAL };
        entry.kind = None;
        if let Some(r) = read { (entry.text, entry.check) = (Some(text), Some(Box::new(r))) }
        if let Some(t) = super::ties::menu(cx) { t.menu_known(cx) }
        self.item_menu = Some(ItemMenu { at, item: Some(entry), units: false });
        cx.notify();
    }
    fn everyone(&mut self, cx: &mut Context<Self>) {
        self.preset_mut().filters.trade.merchant_only = false;
        self.search(false, false, cx);
    }

}

impl MenuHost for Panel {
    fn item_menu(&mut self) -> &mut Option<ItemMenu> { &mut self.item_menu }
    fn act(&mut self, act: Act, item: Entry, cx: &mut Context<Self>) {
        self.menu = None;
        match act {
            Act::Price => if let Some(check) = item.check { cx.emit(super::PanelEvent::Check(check)) },
            Act::Trade => self.open_link(&item.trade, cx),
            _ => if let Some((words, undo)) = item_menu::copy_or_wiki(act, &item, cx) { self.say_with(words, undo, cx) },
        }
    }
    fn show_in(&mut self, unit: woke_net::prices::units::PriceUnit, cx: &mut Context<Self>) { self.pick_unit(unit, cx) }
}

impl Panel {
    /// Whether opening this check searches by itself: what's sold by name does,
    /// a rare waits for its mods to be picked, and a map is checked by habit.
    /// `wanted`: asked for inside the overlay, so no poe.ninja price stands in,
    /// and a base known by its name alone has no mods to pick first.
    pub fn searches_itself(&self, wanted: bool) -> bool {
        use ItemCategory::*;
        let item = &self.item;
        let player = self.kit.player();
        if !(if self.stays { player.auto_search_locked } else { player.auto_search }) || item.category == Some(Map) { return false }
        // A click on a name asks for what's sold; a base has no mods to pick first.
        let bulk = self.presets.active == "filters.preset_bulk";
        let by_name = item.rarity == Some(woke_core::parser::item::ItemRarity::Unique) || bulk || item.map_completion_reward.is_some()
            || matches!(item.category, Some(HeistContract | HeistBlueprint | SanctumRelic | Charm | Idol | Viscera))
            || (item.category.as_ref().and_then(woke_price::trade::category::trade_id).is_none() && item.info.ref_name != "Mercenary Warrant")
            || item.is_unidentified || item.is_veiled || (wanted && item.raw_text == "VIRTUAL_ITEM");
        // With nothing ticked it would only find the cheapest of its kind.
        let rare = player.rares_at_once && item.rarity == Some(woke_core::parser::item::ItemRarity::Rare) 
            && (self.stats().iter().any(|s| !s.head().disabled && s.head().hidden.is_none()) || self.preset().filters.linked_sockets.as_ref().is_some_and(|l| !l.disabled));
        (by_name || rare) && (wanted || !self.ninja_holds())
    }
    /// The listings are in, or the search ended another way.
    pub fn settled(&self) -> bool {
        self.listings.as_ref().is_some_and(|l| { let v = l.search.view(); !v.fetching && (v.result.is_some() || v.error.is_some() || v.limit_wait.is_some() || v.no_answer) })
    }
}
