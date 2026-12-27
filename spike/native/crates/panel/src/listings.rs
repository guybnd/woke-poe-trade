//! What the trade site found: the bar over the table, your own numbers, and a row for each price.
use woke_ui::places::Placed as _;
use super::Panel;
use super::travel::{Way, Ways, trade_links};
use super::listed::now_ms;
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
    /// Letters and digits are about `each` wide, the rest half that. Only words grow with the text size: pictures and gaps don't.
    fn of(t: &Table) -> Snug {
        let words = |s: &str, each: f32| s.chars().map(|c| if c.is_alphanumeric() || c == '\u{2248}' { each } else { each / 2. }).sum::<f32>();
        let still = |v: f32| v / look::widened();
        let (mut amount, mut yours, mut unit, mut tags) = (0f32, 0f32, 0f32, 0f32);
        for l in &t.lines {
            let x = &t.listings[l.row.members[0]].listing;
            amount = amount.max(words(&woke_net::client::number_text(x.price_amount), 8.4));
            yours = yours.max(l.yours.as_deref().map_or(0., |s| words(s, 6.8)));
            unit = unit.max(match coin(&x.price_currency) { Some((_, word)) => still(19.) + still(18.).max(words(word, 6.8)), None => words(&x.price_currency, 7.4) });
            let [fix, corrupt] = t.chips(l.row.dropped.and_then(|d| d.tag()), x);
            tags = tags.max(fix.map_or(0., |s| words(s, 6.8) + still(15.)) + corrupt.map_or(0., |s| words(s, 6.8).max(t.even()) + still(15.)));
        }
        let (amount, yours) = (amount.min(36.), yours.min(75.));
        let price = still(19.) + amount + unit + if t.any_yours { still(3.) + yours } else { 0. };
        Snug { amount, yours, price, count: still(16. + t.ways.width(t.counts).max(0.)) + tags }
    }
}
/// How much of the tags is left out where the table is still too wide for them.
#[derive(Clone, Copy, Default, PartialEq, PartialOrd)]
enum Terse { #[default] No, /** One a line: a row left out of the price says why, not that it is corrupted. */ One, /** And short words. */ Short }
impl Table {
    /// A line's tags: why it is left out of the price, and that it is corrupted.
    fn chips(&self, fix: Option<&'static str>, x: &woke_net::trade::listing::Listing) -> [Option<&'static str>; 2] {
        let short = self.terse == Terse::Short;
        let corrupt = (x.corrupted == Some(true) && (fix.is_none() || self.terse == Terse::No)).then_some(match (x.twice_corrupted, short) {
            (true, false) => "Twice Corrupted", (true, true) => "2\u{d7} Corr.", (false, false) => "Corrupted", (false, true) => "Corr.",
        });
        [fix, corrupt]
    }
    /// The width every corrupted tag takes beside a "Twice Corrupted", so that they line up. Not where it's tight.
    fn even(&self) -> f32 { if self.twice && self.snug.is_none() { 98. } else { 0. } }
}
/// A seller with several rows gets one of these.
const SELLERS: [Rgba; 4] = [LOWER, MOD_VESTIGIAL, MOD_PSEUDO, MOD_FOULBORN];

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
    runes: usize,
    warnings: Vec<String>,
    /// Loaded, before the coins and tighter ranges take rows out.
    loaded: usize,
    /// Taken out by a Valdo map's Has and Not.
    terse: Terse,
    /// The least the tags' column can be.
    tags_need: f32,
    hidden: usize,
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
    all_stale: bool,
    ways: Ways,
    /// Loaded beasts with the Blood Altar's keep mod.
    keeps: usize,
    /// Every row is a merchant's.
    all_shops: bool,
    /// Priced in the coin picked, and sellers with two or more.
    in_coin: usize,
    bulk_sellers: usize,
    /// Those with fewer than asked for, but more than one.
    fewer: usize,
}

/// Room for a seller's name, when Settings has it on every line; short of room, its least.
const SELLER: f32 = 92.;
const SELLER_LEAST: f32 = 54.;
/// The button a word is said on, for a moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Spot { Bulk, Coins, Keep, Pricier, Again }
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
    /// Its name in the player's own price checks.
    pub(crate) name: String,
    searched: Vec<StatRow>,
    /// How the filters now relate to that search.
    pub(crate) now: Results,
    /// What's picked of the three below, read by a loading that runs: it ends when its own is put off.
    want: Arc<Mutex<(bool, bool, Coins, u32)>>,
    /// How the listings before were looked at, for when the trade site puts them back.
    before: Option<(bool, Coins)>,
    /// They're back: whether the search still to come was asked for as Bulk.
    to_come: Option<bool>,
    bulk: bool,
    /// How many a seller has at least while Bulk is on.
    least: u32,
    /// Sellers whose every listing is shown.
    open: HashSet<String>,
    /// Only beasts with a chance not to be used up.
    keep: bool,
    coins: Coins,
    past: Option<f64>,
    note: Option<(Spot, SharedString)>,
    loading_more: bool,
    stopped: Option<Stopped>,
    wait: Option<(Instant, Duration)>,
    slow: Slow,
    table: Table,
    /// Weighed with a divine's worth.
    pub(crate) rated: bool,
    /// The line under the mouse. Kept by line, not by seller: going from one straight to the next,
    /// the new one can hear of it before the old one does.
    pub(crate) over: Option<usize>,
}

impl Listings {
    /// Whose lines are lit.
    pub(crate) fn lit(&self) -> Option<&str> {
        let x = &self.table.listings[self.table.lines.get(self.over?)?.row.members[0]].listing;
        Some(x.account_name.as_str()).filter(|n| !x.is_mine && !n.is_empty())
    }
    #[cfg(test)]
    pub(crate) fn lines(&self) -> usize { self.table.lines.len() }
    pub(crate) fn league(&self) -> &str { &self.query.search.league }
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

/// Words on hover for a cell without its own.
fn told(id: &'static str, words: impl Into<SharedString>, cell: AnyElement) -> AnyElement {
    let words: SharedString = words.into();
    div().placed(id).relative().tooltip(tip(words)).child(cell).children(super::flash::mark(if id == "head-listed" { "seller-hover" } else { "" })).into_any_element()
}
fn here_chip(range: String) -> gpui::Div {
    div().flex_none().ml(px(3.)).px(px(3.)).border_1().border_color(Rgba { a: 0.6, ..INFO }).num(XS).text_color(INFO).whitespace_nowrap().child(range)
}

fn coin(currency: &str) -> Option<(&'static str, &'static str)> {
    match currency {
        "chaos" => Some(("chaos.png", "c")),
        "divine" => Some(("divine.png", "div")),
        "exalted" => Some(("exa.png", "ex")),
        _ => None,
    }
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
    pub(crate) fn body(&self) -> Option<serde_json::Value> {
        let p = self.preset();
        woke_price::trade::search_body(&self.data, &p.filters, &p.stats).ok()
    }

    fn log_name(&self) -> String {
        let p = self.preset();
        let asked = woke_price::trade::search_request(&self.data, &p.filters, &p.stats).unwrap_or_default();
        super::check_log::log_key(&p.filters.trade.league, &asked)
    }

    fn columns(&self) -> Vec<Column> {
        let p = self.preset();
        let rows = stat_rows(&p.stats, self.data.is_poe2());
        let places: Vec<Option<u8>> = p.stats.iter().filter(|s| s.is_sent()).map(|s| s.head().roll.as_ref().and_then(|r| r.dp_places)).collect();
        let mut columns = cols::stat_columns_with_places(&rows, &places);
        let added: Vec<AddedRow> = p.filters.added_mods.iter().filter(|m| m.options.is_empty()).map(|m| AddedRow {
            stat_ref: m.stat_ref.clone(), trade_id: m.trade_id.clone(), kind: format!("{:?}", m.kind).to_lowercase(), min: m.min, max: m.max, disabled: m.disabled, group: m.group,
            not_group: p.filters.added_groups.iter().any(|g| g.id == m.group && g.kind == AddedGroupType::Not), total: parts(&m.stat_ref, self.data.is_poe2()),
        }).collect();
        columns.extend(cols::added_columns(&self.data, &added, &rows, Some(&self.item)));
        columns
    }

    /// Searches by the ticked rows. Any wait the trade site asks for is kept by the client.
    pub fn search(&mut self, bulk: bool, fresh: bool, cx: &mut Context<Self>) { self.run_search(bulk, fresh, false, cx) }
    /// The trade site didn't answer: asks for what's missing. A search answered in the last few minutes isn't sent again.
    pub(crate) fn try_again(&mut self, cx: &mut Context<Self>) {
        let bulk = self.listings.as_ref().is_some_and(|l| l.to_come.unwrap_or(l.bulk));
        self.run_search(bulk, false, true, cx);
    }
    fn run_search(&mut self, bulk: bool, fresh: bool, again: bool, cx: &mut Context<Self>) {
        // A header number you emptied is off, though its box still has the keyboard.
        for id in self.boxes.keys().copied().collect::<Vec<_>>() { self.left_box(id, cx) }
        if self.asks_which() || self.answered_elsewhere(cx) { return }
        let (Some(market), Some(body)) = (self.market.clone(), self.body()) else { return };
        let (columns, name) = (self.columns(), self.log_name());
        let p = self.preset();
        let rows = stat_rows(&p.stats, self.data.is_poe2());
        let trade = p.filters.trade.clone();
        let (data, category, shown) = (self.data.clone(), self.item.category.clone(), columns.clone());
        let query = ListingQuery {
            search: Search { body: body.clone(), league: trade.league.clone(), fresh, as_is: true },
            item: Arc::as_ptr(&self.item) as usize as u64,
            currency: trade.currency.clone(),
            collapse_merchant: trade.collapse_merchant,
            sellers_once: trade.counts_sellers_once(),
            same: Arc::new(move |a, b| {
                let of = |l: &woke_net::trade::listing::Listing| (beast_keep(category.as_ref(), &l.listed_item), joined(&values(&data, &l.listed_item, category.as_ref(), &shown)));
                of(a) == of(b)
            }),
        };
        market.prices.want();
        market.client.count_as(woke_net::trade::allowance::type_label(&self.item));
        let keep = self.listings.as_ref().is_some_and(|l| l.keep);
        let before = self.listings.as_ref().filter(|l| !l.table.view.listings.is_empty()).map(|l| (l.bulk, l.coins));
        self.chart_gives_way(cx);
        // The same verdict again is a new point when it's from a new search.
        self.log.last = None;
        let search = match self.listings.take() {
            Some(l) => l.search,
            None => {
                let (tell, mut heard) = futures::channel::mpsc::unbounded();
                cx.spawn(async move |this, cx| {
                    while heard.next().await.is_some() {
                        while heard.try_recv().is_ok() {}
                        if this.update(cx, |this: &mut Panel, cx| this.recount(cx)).is_err() { break }
                    }
                }).detach();
                ListingSearch::new(&market.client, move || { let _ = tell.unbounded_send(()); })
            }
        };
        let least = self.kit.maps.bulk_least();
        if again { search.try_again(query.clone()) } else { search.search(query.clone()) }
        self.listings = Some(Listings {
            search, query, columns, asked: body, name, searched: rows, now: Results::Current, want: Arc::new(Mutex::new((bulk, keep, Coins::All, least))), before, to_come: None, bulk, least, open: HashSet::new(), keep, coins: Coins::All, past: None, note: None, loading_more: false, stopped: None, wait: None, slow: Slow::new(), table: Table::default(), rated: false, over: None,
        });
        self.recount(cx);
        self.count_up(cx);
        if bulk { self.load_enough(Spot::Bulk, cx) }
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
            (l.bulk, l.coins) = b;
        }
        *l.want.lock().unwrap_or_else(|e| e.into_inner()) = (l.bulk, l.keep, l.coins, l.least);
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
        let keeps = view.listings.iter().filter(|x| beast_keep(category, &x.listed_item).is_some()).count();
        let grouped: Vec<Grouped> = if l.keep { grouped.into_iter().filter(|g| beast_keep(category, &g.listing.listed_item).is_some()).collect() } else { grouped };
        // Filtered here, the columns are the filters' own.
        let own = matches!(l.now, Results::Narrowed(_)).then(|| self.columns());
        let columns = own.as_deref().unwrap_or(&l.columns);
        let worth = Worth::of_listings(&market.prices.book(), self.kit.unit(), &l.query.search.league);
        let rated = worth.rates.divine.is_some();
        let now = now_ms();
        let times: HashMap<String, u32> = grouped.iter().map(|g| (g.listing.id.clone(), g.listed_times)).collect();
        let plain: Vec<_> = grouped.iter().map(|g| g.listing.clone()).collect();
        // A seller with many listings doesn't move the price: only their cheapest counts.
        let once = l.query.sellers_once;
        let cheapest = |all: &[Listing]| -> Vec<Listing> { rows::cheapest_of_each(all, |x| worth.listing(x)).into_iter().map(|i| all[i].clone()).collect() };
        let found: Insight = if once { insight::build(&cheapest(&plain), |_| 1, &worth, now) } else { insight::build(&plain, |x| times.get(&x.id).copied().unwrap_or(1), &worth, now) };
        let asks = (self.listed.is_shown() && l.query.search.league == self.title).then(|| self.read_asks(&view, &grouped, &found.dropped, &l.now, &Worth::of_sales(&market.prices.book(), self.kit.unit(), &l.query.search.league), once));
        let coins = if currency::has_choice(l.query.currency.as_deref(), poe2) { l.coins } else { Coins::All };
        let mut listings: Vec<Grouped> = grouped.iter().filter(|g| coins.holds(&g.listing.price_currency)).cloned().collect();
        let in_coin = listings.len();
        let many = if l.bulk { rows::sellers(rows::of_bulk_sellers(&listings, 2)) } else { 0 };
        if l.bulk { listings = rows::of_bulk_sellers(&listings, l.least).into_iter().cloned().collect() }
        let bulk_sellers = if l.bulk { rows::sellers(&listings) } else { 0 };
        let fewer = many - bulk_sellers;

        let ways = Ways::read(&grouped, &listings, self.can_sign_in());
        let marked: Vec<Vec<(String, Rating)>> = listings.iter().map(|g| profile.as_ref().map_or(vec![], |p| valdo::marks(&g.listing.listed_item, p))).collect();
        let marks = marked.iter().map(|m| m.iter().take(3).map(|m| mark_width(&m.0)).sum::<f32>() + if m.len() > 3 { 22. } else { 0. }).fold(0., f32::max);
        let runes = if poe2 { listings.iter().map(|g| rune_slots(&g.listing.listed_item).len()).max().unwrap_or(0) } else { 0 };
        let runes = if runes > 0 { runes.max(self.item.rune_sockets.unwrap_or(0) as usize) } else { 0 };
        let tags = listings.iter().any(|g| g.listing.corrupted == Some(true) || found.dropped.contains_key(&g.listing.id));
        let twice = listings.iter().any(|g| g.listing.corrupted == Some(true) && g.listing.twice_corrupted);
        let (gem, level, quality, stack) = (self.is_gem(), self.shows_level(), self.shows_quality(), self.item.stack_size.is_some());
        let mut width = 200. + if self.seller == Seller::No { 0. } else { SELLER as f64 };
        for on in [stack, level, gem, quality, self.six_sockets()] { if on { width += NUMBER as f64 } }
        if runes > 0 { width += 16. + 18. * runes as f64 }
        if tags { width += 60. }
        if twice { width += 40. }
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
        let warnings = if blank { vec!["No mods are ticked, so these listings can’t price this rare. Tick the mods that matter, then search.".into()] } else { judged.signals.iter().filter(|s| s.kind != insight::SignalKind::Old).map(|s| s.text.clone()).collect() };
        let mut table = Table {
            // By all of them, so that nothing moves aside when a seller's open.
            any_yours: listings.iter().any(|g| worth.your_unit(g.listing.price_amount, &g.listing.price_currency).is_some()), counts,
            all_stale: !lines.is_empty() && lines.iter().all(|l| l.row.band == AgeBand::Stale),
            columns: columns.to_vec(), view, listings, lines, fit, runes, warnings, tags, twice, loaded, hidden, marks, ways, keeps, in_coin, bulk_sellers, fewer,
            all_shops: false, blank, snug: None, no_quality: false, no_sockets: false, terse: Terse::No, tags_need: 0.,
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
        let closer = |t: &mut Table| for terse in [Terse::No, Terse::One, Terse::Short] {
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
        // A long tag may reach into the empty start of the number after it.
        let names = if self.seller == Seller::No { 0. } else { SELLER - SELLER_LEAST };
        let over = self.used(&table) - Self::gives(&table) - names - self.room();
        if let Some(s) = table.snug.as_mut().filter(|_| over > 0. && table.tags) { s.count -= over.min(if table.runes > 0 { 6. } else { 28. }) }
        // Still too wide: the rated mods are cut shorter.
        let over = (self.used(&table) - self.room()).max(0.);
        table.marks -= over.min(table.marks);
        let wait = table.view.limit_wait.as_deref().and_then(wait_named);
        let Some(l) = self.listings.as_mut() else { return };
        (l.table, l.rated) = (table, rated);
        let settled = l.table.view.result.is_some() && !l.table.view.fetching;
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

    /// Asks the same once more; the first request stays open.
    #[cfg(test)]
    pub(crate) fn can_ask_again(&self) -> bool { self.listings.as_ref().is_some_and(|l| l.search.stage() == woke_net::trade::ask::Stage::Ready) }
    #[cfg(test)]
    pub(crate) fn open_sellers(&mut self, cx: &mut Context<Self>) {
        if let Some(l) = self.listings.as_mut() { l.open = l.table.listings.iter().map(|g| g.listing.account_name.clone()).collect() }
        self.recount(cx);
    }
    #[cfg(test)]
    pub(crate) fn asks_shown(&self) -> Vec<f64> { self.listings.as_ref().map_or(vec![], |l| l.table.lines.iter().map(|x| l.table.listings[x.row.members[0]].listing.price_amount).collect()) }
    /// The trade site's wait is over: the next tick searches.
    #[cfg(test)]
    pub(crate) fn end_wait(&mut self) { if let Some(l) = self.listings.as_mut() { l.wait = Some((Instant::now(), Duration::ZERO)) } }
    #[cfg(test)]
    pub(crate) fn is_silent(&self) -> bool { self.listings.as_ref().is_some_and(|l| l.table.view.no_answer) }
    #[cfg(test)]
    pub(crate) fn is_bulk(&self) -> bool { self.listings.as_ref().is_some_and(|l| l.bulk) }
    #[cfg(test)]
    pub(crate) fn loaded(&self) -> usize { self.listings.as_ref().map_or(0, |l| l.table.loaded) }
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

    /// Bulk and the currency chip filter what's loaded, so they load on until enough show.
    fn load_enough(&mut self, spot: Spot, cx: &mut Context<Self>) {
        let category = self.item.category.clone();
        let Some(l) = self.listings.as_ref() else { return };
        let (want, picked, collapse, same) = (l.want.clone(), l.coins, l.query.collapse_merchant, l.query.same.clone());
        let job = l.search.load_more(usize::MAX, move |v| {
            let (bulk, keep, coins, least) = *want.lock().unwrap_or_else(|e| e.into_inner());
            // Put off meanwhile, or the search has to wait: these would be the older one's pages.
            if v.limit_wait.is_some() || !match spot { Spot::Bulk => bulk, Spot::Keep => keep, _ => coins == picked } { return true }
            let all: Vec<Grouped> = woke_net::trade::listing::fold_seller_listings(&v.listings, collapse, &*same).into_iter()
                .filter(|g| coins.holds(&g.listing.price_currency) && (!keep || beast_keep(category.as_ref(), &g.listing.listed_item).is_some())).collect();
            if bulk { rows::sellers(rows::of_bulk_sellers(&all, least)) >= rows::BULK_ENOUGH } else { rows::sellers(&all) >= currency::ENOUGH }
        });
        self.after(job, move |this, note, cx| {
            let still = this.listings.as_ref().is_some_and(|l| match spot { Spot::Bulk => l.bulk, Spot::Keep => l.keep, _ => l.coins == picked });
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
    fn step_coins(&mut self, cx: &mut Context<Self>) {
        let poe2 = self.data.is_poe2();
        let Some(l) = self.listings.as_mut() else { return };
        l.coins = currency::next(l.coins, poe2, l.query.currency.as_deref());
        l.note = None;
        let on = l.coins != Coins::All;
        self.recount(cx);
        if on { self.load_enough(Spot::Coins, cx) }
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
        if !l.table.view.source_capped || self.is_old() { return None }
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
        let shown = self.listings.as_ref().filter(|_| !self.is_old());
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
        let recount = l.table.blank != self.is_blank() || matches!(l.now, Results::Narrowed(_)) || matches!(now, Results::Narrowed(_));
        if let Some(l) = self.listings.as_mut() { l.now = now }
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

    fn small(&self, id: &'static str, on: bool) -> gpui::Stateful<gpui::Div> {
        div().placed(id).flex().flex_none().items_center().h(look::tall(19.)).px(px(6.)).border_1().rounded(px(3.)).label(XS).cursor_pointer()
            .border_color(if on { GOLD } else { CHIP_LINE }).text_color(if on { GOLD_HI } else { DIM }).hover(|s| s.text_color(FG))
    }
    pub(crate) fn icon(text: &'static str, size: f32) -> gpui::Div {
        div().font_family(ICONS).font_weight(FontWeight(900.)).text_size(px(size)).child(text)
    }

    pub(crate) fn trade_button(&self, cx: &mut Context<Self>) -> AnyElement {
        let (inside, outside) = (cx.weak_entity(), cx.weak_entity());
        let links = trade_links(24., self.web.builtin, move |cx| { let _ = inside.update(cx, |this, cx| if let Some(url) = this.clicked_link() { this.open_link(&url, cx) }); },
            move |cx| { let _ = outside.update(cx, |this, cx| if let Some(url) = this.clicked_link() { woke_ui::open_link(&url, cx) }); });
        div().flex().flex_none().child(links).children(self.save_button(24., cx)).into_any_element()
    }
    pub(crate) fn ways(&self) -> impl Iterator<Item = &Way> {
        self.listings.iter().flat_map(|l| l.table.lines.iter().map(|l| &l.way))
    }
    /// None without listings.
    pub(crate) fn is_bulk_listing(&self) -> Option<bool> {
        self.listings.as_ref().map(|l| l.bulk)
    }
    fn bar(&self, l: &Listings, cx: &mut Context<Self>) -> AnyElement {
        let v = &l.table.view;
        let shown = v.listings.len() as f64;
        let plus = |r: &woke_net::trade::listing::SearchResult| if r.inexact { "+" } else { "" };
        let count = div().placed("count").tooltip(tip(words::count(v.result.as_ref().map(|r| (r.total, r.inexact)), v.listings.len(), v.no_answer))).flex().items_baseline().gap(px(3.)).flex_none().min_w(px(56.)).num(px(12.)).map(|d| match &v.result {
            None => d.text_color(FAINT).child("…"),
            Some(r) if r.total > shown => d.child(div().font_weight(FontWeight::SEMIBOLD).child(format!("{shown}")))
                .child(div().text_size(XS).text_color(FAINT).child(format!("/ {}{}", r.total, plus(r)))),
            Some(r) => d.child(div().font_weight(FontWeight::SEMIBOLD).child(format!("{}{}", r.total, plus(r)))),
        });
        let count = count.children(woke_ui::places::word(|| v.result.as_ref().map_or("…".into(), |r| format!("{shown} of {}{} found", r.total, plus(r)))));
        let bar = div().flex().items_center().gap(px(5.)).h(look::tall(24.)).mb(px(8.)).label(SM).whitespace_nowrap().child(count);
        // Until the answer: the dots alone.
        if v.result.is_none() { return bar.into_any_element() }
        let (who, narrow) = self.who(false);
        let bar = bar.child(div().placed("who").debug_selector(|| "who".into()).relative().child(super::online::keeps_spot(&self.who_at)).flex().items_center().gap(px(4.)).min_w_0().px(px(4.)).cursor_pointer().text_color(if narrow { WARN } else { DIM }).hover(|s| s.text_color(FG))
                .child(Self::icon("\u{f1da}", 10.)).children(woke_ui::places::word(|| who.to_string())).child(div().truncate().child(who))
                .on_hover(cx.listener(|this, on: &bool, _, cx| this.hover_who(*on, false, this.who_at.get(), cx)))
                .on_mouse_down(gpui::MouseButton::Left, cx.listener(|this, _, _, cx| this.open_online(this.who_at.get(), false, cx))));
        let poe2 = self.data.is_poe2();
        let cur = l.query.currency.as_deref();
        bar.child(self.small("bulk-only", l.bulk).tooltip(tip(words::bulk(l.bulk, v.more_pages, if l.bulk { l.least } else { self.kit.maps.bulk_least() }))).child("Bulk").children(l.said(Spot::Bulk))
                .on_scroll(cx.listener(|this, e: &gpui::ScrollEvent, _, cx| this.wheel_bulk(e, cx)))
                .on_click(cx.listener(|this, _, _, cx| this.toggle_bulk(cx))))
            .when(currency::has_choice(cur, poe2), |d| {
                let coins: Vec<&str> = ["chaos", "divine", "exalted"].into_iter().filter(|c| (poe2 || *c != "exalted") && l.coins.holds(c)).collect();
                d.child(self.small("coins", l.coins != Coins::All).px(px(3.)).tooltip(tip(currency::title(l.coins, cur, poe2)))
                    .child(div().flex().justify_center().w(px(if poe2 { 29. } else { 21. })).children(coins.into_iter().enumerate().filter_map(|(i, c)| {
                        Some(div().when(i > 0, |d| d.ml(px(-5.))).child(picture(coin(c)?.0, 13.)))
                    })))
                    .children(l.said(Spot::Coins))
                    .on_click(cx.listener(|this, _, _, cx| this.step_coins(cx))))
            })
            .when(self.item.category == Some(ItemCategory::CapturedBeast), |d| d.child(self.small("keep-only", l.keep).gap(px(4.))
                .tooltip(tip("Show only the loaded listings with a chance not to be consumed at the Blood Altar. The trade site can't search for this mod, so this filters the listings already loaded."))
                .child(Self::icon("\u{f1b8}", 9.)).child("Keep only").on_click(cx.listener(|this, _, _, cx| this.toggle_keep(cx)))))
            .when_some(self.floor(), |d, from| d.child(self.small("pricier", false).tooltip(tip(words::pricier(&from))).child("Pricier").children(l.said(Spot::Pricier))
                .on_click(cx.listener(|this, _, _, cx| this.pricier(cx)))))
            // Said after the last one was found: the button is gone by then.
            .when(self.floor().is_none(), |d| d.children(l.said(Spot::Pricier).map(|n| n.num(XS).text_color(DIM))))
            .when_some(self.map_exchange(), |d, map| d.child(self.small("exchange-now", false).tooltip(tip(Self::exchange_help(&map))).child("Exchange")
                .on_click(cx.listener(|this, _, _, cx| { let map = this.map_exchange(); this.open_bulk(map, cx) }))))
            .child(div().flex_1())
            .child(div().placed("again").h(look::tall(20.)).min_w(px(20.)).flex().items_center().justify_center().text_color(DIM).cursor_pointer().hover(|s| s.text_color(FG))
                .tooltip(tip("Search again: results are otherwise kept for 5 minutes")).child(Self::icon("\u{f2f1}", 11.)).children(l.said(Spot::Again).map(|n| n.num(XS)))
                .on_click(cx.listener(|this, _, _, cx| this.refresh(cx))))
            .child(self.trade_button(cx))
            .into_any_element()
    }

    /// The table's width, in columns of the usual text size: with bigger text fewer fit.
    fn room(&self) -> f32 { self.frame.inner() / look::widened() }

    /// Whether the quality column has its whole heading, with the seller's name still at its widest: under "+3" the name has room already.
    fn says_quality(&self, t: &Table) -> bool { self.shows_quality() && !t.no_quality && self.used_least(t) + QUALITY - NUMBER + if t.columns.len() > t.fit { NAME - MORE } else { NAME } <= self.room() + Self::gives(t) }
    /// The width of every column, the time's at its least.
    fn used(&self, t: &Table) -> f32 { self.used_least(t) + if self.says_quality(t) { QUALITY - NUMBER } else { 0. } }
    fn used_least(&self, t: &Table) -> f32 {
        let numbers = [self.item.stack_size.is_some(), self.shows_level(), self.is_gem(), self.shows_quality() && !t.no_quality, self.six_sockets() && !t.no_sockets].into_iter().filter(|on| *on).count();
        Self::price_width(t) + Self::count_width(t) + NUMBER * numbers as f32 + Self::runes_width(t) + t.columns[..t.fit].iter().map(stat_width).sum::<f32>()
            + if t.columns.len() > t.fit { MORE } else { 0. } + 56. + if self.seller == Seller::No { 0. } else { SELLER }
    }
    /// The stat columns shown, whether your own coin's price is, and whether it all fits.
    #[cfg(test)]
    pub(crate) fn table_fits(&self) -> Option<(usize, bool, bool)> {
        let t = &self.listings.as_ref()?.table;
        (!t.lines.is_empty()).then(|| (t.fit, t.any_yours, self.used(t) - Self::gives(t) <= self.room() + 0.01))
    }
    fn price_width(t: &Table) -> f32 {
        t.snug.map_or(98. + if t.any_yours { 79. } else { 0. }, |s| s.price)
    }
    /// What the price can spare: at the usual text size only your own coin's price has room to.
    fn price_gives(t: &Table) -> f32 { if t.snug.is_none() && (t.any_yours || look::widened() > 1.) { 28. } else { 0. } }
    /// What all of them can spare on a table that is too wide.
    fn gives(t: &Table) -> f32 { Self::price_gives(t) + Self::count_gives(t) + t.columns[..t.fit].iter().map(stat_gives).sum::<f32>() }
    /// For the name of a seller pointed at: what the table can do without, on every line alike.
    fn name_room(&self, t: &Table) -> f32 { (self.room() - self.used(t) + Self::gives(t)).clamp(0., NAME) }
    /// What the tags can.
    fn count_gives(t: &Table) -> f32 { if t.tags && t.snug.is_none() { (Self::count_width(t) - t.marks - if t.keeps > 0 { KEEP } else { 0. } - t.tags_need).clamp(0., 28.) } else { 0. } }
    /// The sockets are pictures, which don't grow with the text; the heading does.
    fn runes_width(t: &Table) -> f32 {
        let all = 16. + 18. * t.runes as f32;
        if t.runes == 0 { 0. } else if t.snug.is_some() { (all / look::widened()).max(46.) } else { all }
    }
    fn count_width(t: &Table) -> f32 { t.snug.map_or(21. + t.ways.width(t.counts) + if t.tags { 62. } else { 0. }, |s| s.count) + if t.twice && t.snug.is_none() { 40. } else { 0. } + if t.keeps > 0 { KEEP } else { 0. } + t.marks }

    /// The table's other columns, in order: a cell of each for one line. `fade` leaves the last
    /// one out: a time says how old it is in its full colour.
    fn cells(&self, t: &Table, fade: f32, first: AnyElement, second: AnyElement, number: impl Fn(&str) -> AnyElement, stats: Vec<AnyElement>, last: AnyElement) -> gpui::Div {
        let (price, count) = (Self::price_width(t), Self::count_width(t));
        let slot = |w: f32, e: AnyElement| div().flex_none().opacity(fade).w(look::wide(w)).h_full().flex().items_center().child(e);
        // Short of room, the two widest and the numbers give some, on every line alike, so the time stays in.
        let give = |w: f32, less: f32, e: AnyElement| slot(w, e).flex_shrink(177. / w).min_w(look::wide(w - less));
        let mut d = div().flex().items_center().w_full().h(look::tall(24.))
            .child(give(price, Self::price_gives(t), first)).child(give(count, Self::count_gives(t), second));
        for (on, what) in [(self.item.stack_size.is_some(), "stack"), (self.shows_level(), "level"), (self.is_gem(), "gem"), (self.shows_quality() && !t.no_quality, "quality"), (self.six_sockets() && !t.no_sockets, "sockets")] {
            if on { d = d.child(give(if what == "quality" && self.says_quality(t) { QUALITY } else { NUMBER }, if self.seller == Seller::No || what == "sockets" { 0. } else { 10. }, number(what))) }
        }
        if t.runes > 0 { d = d.child(slot(Self::runes_width(t), number("runes"))) }
        d.children(stats.into_iter().zip(&t.columns[..t.fit]).map(|(s, c)| give(stat_width(c), stat_gives(c), s))).when(t.columns.len() > t.fit, |d| d.child(div().flex_none().w(look::wide(MORE))))
            .child(div().debug_selector(|| "last-cell".into()).flex_1().min_w(look::wide(if self.seller == Seller::No { 54. + self.name_room(t) } else { 54. + SELLER_LEAST })).h_full().flex().items_center().justify_end().child(last))
    }

    fn head(&self, t: &Table) -> AnyElement {
        let word = |s: &str| div().relative().num(XS).font_weight(FontWeight::MEDIUM).text_color(FAINT).whitespace_nowrap().children(woke_ui::places::word(|| s)).child(s.to_uppercase()).into_any_element();
        let right = |s: AnyElement| div().w_full().flex().justify_end().px(px(4.)).child(s).into_any_element();
        let stats = t.columns[..t.fit].iter().enumerate().map(|(i, c)| {
            div().placed(("head", i)).w_full().flex().justify_end().px(px(4.)).tooltip(tip(c.title.clone())).child(word(&c.label)).children(self.range_here(c).map(|r| here_chip(r.clone()).placed(("here", i)).tooltip(tip(format!("Filtered here: {r}"))))).into_any_element()
        }).collect();
        let hidden = t.columns.len() - t.fit;
        let names = self.seller != Seller::No;
        // Left of the last column.
        let more = (hidden > 0).then(|| {
            let titles = t.columns[t.fit..].iter().map(|c| c.title.as_str()).collect::<Vec<_>>().join("\n");
            div().placed("more-stats").absolute().top_0().bottom_0().items_center().map(|d| if names { d.right(relative(1.)) } else { d.right(look::wide(58.)) }).num(XS).text_color(ACCENT).tooltip(tip(titles)).flex().child(format!("+{hidden}"))
                .children(t.columns[t.fit..].iter().enumerate().filter_map(|(i, c)| self.range_here(c).map(|r| here_chip(format!("{} {r}", c.label)).placed(("here-more", i)).tooltip(tip(format!("{}: filtered here, {r}", c.title))))))
        });
        let (inside, outside) = if names { (more, None) } else { (None, more) };
        div().relative().bg(PANEL_2).child(self.cells(t, 1., right(word("Price")), div().into_any_element(), |w| match w {
            "runes" => told("head-runes", "Augment sockets, with the rune or soul core in each. A hollow ring is an empty socket.", right(word("Runes"))),
            // Longer than its column: it starts over the empty end of the one before.
            "sockets" => div().w_full().flex().justify_end().child(div().flex_none().child(told("head-sockets", "Sockets. Gold: all six linked. Blue: six sockets, not all linked.", right(word("Sockets"))))).into_any_element(),
            _ => right(word(match w { "stack" => "Stock", "level" => "iLvl", "gem" => "Level", _ if self.says_quality(t) => "Quality", _ => "Q" })),
        }, stats, div().when(names, |d| d.relative().w_full().h_full().flex().items_center().justify_between().children(inside).child(div().pl(px(8.)).child(word("Seller")))).child(told("head-listed", "One row for each seller: their cheapest. A row with a count opens to that seller's other listings.", div().px(px(8.)).child(word("Listed")).into_any_element())).into_any_element()).h(look::tall(21.)).border_b_1().border_color(LINE_STRONG))
            .children(outside).children(self.mark_spot(woke_price::frame::Stop::Listings)).into_any_element()
    }

    fn dots(dots: &[SocketDot]) -> AnyElement {
        div().flex().items_center().px(px(6.)).children(dots.iter().enumerate().map(|(i, d)| div().size(px(7.)).rounded_full()
            .ml(px(if i == 0 { 0. } else if d.link { 2. } else { 5. }))
            .bg(match d.colour.as_str() { "r" => c(0xc8413a), "g" => c(0x6cb33f), "b" => c(0x4f7fd8), "w" => c(0xe8e4da), _ => DIM }))).into_any_element()
    }

    fn own(&self, t: &Table) -> AnyElement {
        let num = |s: String| div().w_full().flex().justify_end().px(px(4.)).num(MD).font_weight(FontWeight::SEMIBOLD).child(s).into_any_element();
        let stats = t.columns[..t.fit].iter().enumerate().map(|(i, c)| match c.yours {
            Some(v) => num(woke_net::client::number_text(v)),
            None => div().placed(("own-none", i)).w_full().flex().justify_end().px(px(4.)).num(MD).text_color(DIM).child("–").tooltip(tip("Your item hasn't got this mod")).into_any_element(),
        }).collect();
        let linked = self.item.sockets.as_ref().and_then(|s| s.linked).filter(|n| *n > 0);
        self.cells(t, 1., div().px(px(8.)).num(SM).font_weight(FontWeight::SEMIBOLD).text_color(ACCENT).child("Yours").into_any_element(), div().into_any_element(), |w| match w {
            "level" => num(self.item.item_level.map(|n| n.to_string()).unwrap_or_default()),
            "sockets" if self.preset().filters.socket_colours.is_some() => told("own-sockets", format!("Your sockets: {}", linked.map(|n| format!("{n}L")).unwrap_or_default()), Self::dots(&own_socket_dots(self.item.sockets.as_ref().map_or("", |s| s.layout.as_str())))),
            "sockets" => div().px(px(8.)).num(MD).font_weight(FontWeight::BOLD).text_color(if linked == Some(6) { GOLD_HI } else { DIM }).child(linked.map(|n| format!("{n}L")).unwrap_or_default()).into_any_element(),
            "runes" => told("own-runes", format!("Your item: {} augment sockets", self.item.rune_sockets.unwrap_or(0)), div().px(px(8.)).num(MD).font_weight(FontWeight::BOLD).text_color(DIM).child(self.item.rune_sockets.filter(|n| *n > 0).map(|n| format!("{n}S")).unwrap_or_default()).into_any_element()),
            _ => div().into_any_element(),
        }, stats, div().into_any_element()).placed("own").tooltip(tip("Orange: their number is higher than yours. Blue: lower. The further from yours, the stronger the colour.")).bg(ACCENT_SOFT).border_b_1().border_color(LINE_SOFT).into_any_element()
    }

    /// Under the item's tooltip.
    fn sold_by(&self, l: &Listings, line: &Line) -> String {
        let of = &l.table.listings[line.row.members[0]];
        let mut words = if of.listing.is_mine { "Your own listing".to_owned() } else { format!("Sold by {}", of.listing.account_name.split('#').next().unwrap_or("")) };
        if let Some((_, n)) = line.seller { words += &format!(", with {n} listings here") }
        if let Some(open) = line.fold { words += if open { ". Click to fold them." } else { ". Click to see them all." } }
        // What the verdict makes of a row, where the item itself has less to say.
        if !super::item_tip::has_item_tip(&self.data, &of.listing.listed_item) && let Some(more) = line.row.title(of) { words = format!("{words}\n{more}") }
        words
    }

    fn listing_line(&self, l: &Listings, i: usize, cx: &mut Context<Self>) -> AnyElement {
        let t = &l.table;
        let line = &t.lines[i];
        let x = &t.listings[line.row.members[0]].listing;
        let chip = |s: &'static str, w: f32| div().flex_none().when(w > 0., |d| d.w(look::wide(w)).flex().justify_center()).px(px(4.)).border_1().border_color(DOWN).rounded(px(2.)).num(px(9.5)).line_height(px(14.)).font_weight(FontWeight::SEMIBOLD).text_color(DOWN).whitespace_nowrap().child(s.to_uppercase());
        let found = coin(&x.price_currency);
        let amount = woke_net::client::number_text(x.price_amount);
        let (amount_wide, yours_wide) = t.snug.map_or((36., 75.), |s| (s.amount, s.yours));
        let price = div().relative().w_full().flex().items_center().justify_end().gap(px(3.)).px(px(8.)).num(MD).whitespace_nowrap()
            .children(woke_ui::places::word(|| format!("asks {} {}", woke_net::client::number_text(x.price_amount), x.price_currency)))
            .child(div().min_w(look::wide(amount_wide)).flex().justify_end().font_weight(FontWeight::MEDIUM).when(line.in_range, |d| d.text_color(ACCENT))
                .when(currency::strikes_ask(&x.price_currency, self.data.is_poe2()), |d| d.line_through()).child(amount))
            .map(|d| match found {
                Some((file, word)) => d.child(picture(file, 16.)).child(div().min_w(px(18.)).label(SM).text_color(DIM).child(word)),
                None => d.child(div().num(SM).text_color(DIM).child(x.price_currency.clone())),
            })
            .when(t.any_yours, |d| d.child(div().w(look::wide(yours_wide)).num(SM).text_color(DIM).opacity(0.8).children(line.yours.clone())));
        let [fix, corrupt] = t.chips(line.row.dropped.and_then(|d| d.tag()), x);
        let covered = t.ways.covers_tags(&line.way, l.over == Some(i));
        let second = div().flex().items_center().gap(px(5.)).px(px(8.)).when(!line.marks.is_empty(), |d| d.w_full().overflow_hidden())
            .child(self.way(i, &line.way, x.has_note, t.ways, l.over == Some(i), t.counts.then_some(line.row.count), cx))
            .children(fix.map(|s| chip(s, 0.).when(covered, |d| d.invisible())))
            .children(corrupt.map(|s| chip(s, t.even()).when(covered, |d| d.invisible())))
            .children(beast_keep(self.item.category.as_ref(), &x.listed_item).map(|n| div().placed(("keep", i)).flex_none().px(px(4.)).border_1().border_color(UP).rounded(px(2.)).num(px(9.5)).line_height(px(14.)).font_weight(FontWeight::SEMIBOLD).text_color(UP).whitespace_nowrap()
                .tooltip(tip(format!("{n}% chance not to be consumed when sacrificed at the Blood Altar"))).child(format!("{n}% keep"))))
            .children(line.marks.iter().take(3).enumerate().map(|(k, (label, r))| rating_box(div().placed(("mark", i * 4 + k)), *r).num(XS).line_height(px(14.)).px(px(4.)).flex_shrink(1.).min_w_0().max_w(look::wide(220.)).truncate()
                .tooltip(tip(format!("{}: {label}", r.word()))).child(label.clone())))
            .when(line.marks.len() > 3, |d| d.child(div().placed(("more-marks", i)).flex_none().text_size(XS).text_color(DIM)
                .tooltip(tip(line.marks[3..].iter().map(|(label, r)| format!("{}: {label}", r.word())).collect::<Vec<_>>().join("\n"))).child(format!("+{}", line.marks.len() - 3))));
        let stats = line.cells.iter().map(|cell| {
            let colour = cell.tone.map_or(FG, |t| mix(if t.higher { HIGHER } else { LOWER }, woke_ui::look::CHECK_FG, 0.3 + 0.7 * t.strength as f32));
            div().w_full().flex().items_center().justify_end().gap(px(2.)).px(px(4.)).num(MD).text_color(colour).whitespace_nowrap()
                .children(cell.tone.map(|t| div().text_size(px(8.)).child(if t.higher { "▲" } else { "▼" }))).child(cell.text.clone()).into_any_element()
        }).collect();
        let right = |s: Option<String>| div().w_full().flex().justify_end().px(px(8.)).num(MD).children(s).into_any_element();
        let age = match line.row.tone { Some(AgeTone::New) => UP, Some(AgeTone::Week) => WARN, Some(AgeTone::Old) => DOWN, _ => DIM };
        // Most are online: only the others have a dot.
        let status = match line.row.status { AccountStatus::Online => None, AccountStatus::Afk => Some(c(0xfb923c)), _ => Some(c(0xf87171)) };
        let lit = l.lit().is_some_and(|s| s == x.account_name);
        // Pointed at, the time makes way for whose it is, on each of their lines. A long name is cut to the
        // cell's room: nothing moves, nothing is covered, and the tooltip has it whole.
        let who = x.account_name.split('#').next().unwrap_or("");
        let said = (lit && self.seller == Seller::No).then(|| div().debug_selector(|| format!("seller-{i}")).min_w_0().truncate().text_color(line.seller.map_or(LOWER, |s| s.0)).child(who.to_string()));
        // Short of room, the name has the cell to itself, and the free space before it.
        let tight = said.is_some() && self.name_room(t) < NAME;
        let time = if line.row.age_text.is_empty() { x.relative_date.clone() } else { line.row.age_text.clone() };
        let last = div().placed(("listed", i)).debug_selector(|| format!("listed-{i}")).h_full().flex().map(|d| if said.is_some() { d.min_w_0() } else { d.flex_none() }).items_center().gap(px(5.)).px(px(8.)).num(SM).text_color(age).whitespace_nowrap()
            .when(tight, |d| d.pl(px(2.)).when(t.columns.len() > t.fit, |d| d.ml(-look::wide(MORE))))
            .when(x.is_mine && self.seller == Seller::No, |d| d.child(div().px(px(4.)).bg(ACCENT_SOFT).text_color(ACCENT).text_size(XS).child("You")))
            .children(status.filter(|_| !tight).map(|s| div().debug_selector(|| format!("away-{i}")).flex_none().size(px(6.)).rounded_full().bg(s)))
            .children(line.seller.filter(|_| !tight).map(|(tone, n)| div().placed(("seller-n", i)).relative().children(woke_ui::places::word(|| format!("×{n}"))).flex_none().flex().items_center().gap(px(3.)).text_color(tone)
                .children(line.fold.map(|open| woke_ui::theme::icon(if open { '\u{f0d7}' } else { '\u{f0da}' }, px(10.)))).when(line.fold.is_some(), |d| d.child(format!("×{n}")))))
            .child(match said { Some(name) => name.into_any_element(), None => time.into_any_element() });
        // Settings: a name on every line. Your own says "You".
        let last = match self.seller {
            Seller::No => last.into_any_element(),
            by => div().w_full().h_full().flex().items_center().child(div().flex_1().min_w_0().pl(px(8.)).num(SM).truncate().map(|d| if x.is_mine {
                d.text_color(ACCENT).child("You")
            } else { d.text_color(DIM).child(if by == Seller::Character { x.ign.clone() } else { x.account_name.clone() }) })).child(last.flex_none()).into_any_element(),
        };
        let fade = if line.row.dropped.is_some() { 0.4 } else { 1. };
        let stale = if fade < 1. || line.row.band != AgeBand::Stale || t.all_stale { 1. } else if l.over == Some(i) { 0.85 } else { 0.5 };
        self.cells(t, stale, price.into_any_element(), second.into_any_element(), |w| match w {
            "stack" => right(x.stack_size.map(woke_net::client::number_text)),
            "level" => right(x.item_level.clone()),
            "gem" => div().px(px(8.)).num(MD).flex().gap(px(3.)).children(x.level.clone()).children(x.corrupt_level.map(|n| div().placed(("corrupt-level", i)).text_color(DOWN).child(format!("+{n}"))
                .tooltip(tip(format!("{} from the gem, +{n} from corruption", x.level.as_deref().and_then(|l| l.split(|c: char| !c.is_ascii_digit()).next()?.parse::<i64>().ok()).unwrap_or(0) - n as i64))))).into_any_element(),
            "quality" => div().w_full().flex().justify_end().px(px(8.)).num(MD).text_color(c(0x60a5fa)).children(x.quality.clone()).into_any_element(),
            "sockets" if !line.dots.is_empty() => div().placed(("sockets", i)).tooltip(tip(socket_summary(&x.listed_item))).child(Self::dots(&line.dots)).into_any_element(),
            "sockets" => {
                let s = socket_summary(&x.listed_item);
                div().px(px(8.)).num(MD).font_weight(FontWeight::BOLD).text_color(match s.as_str() { "6L" => GOLD_HI, "6S" => c(0x7fa8f0), _ => DIM }).placed(("sockets", i)).tooltip(tip(s.clone())).child(s).into_any_element()
            }
            _ => div().flex().items_center().gap(px(2.)).px(px(8.)).children(line.runes.iter().enumerate().map(|(k, r)| div().placed(("rune", i * 8 + k)).tooltip(tip(r.name.clone().unwrap_or("Empty socket".into()))).child(match &r.icon {
                Some(icon) => item_picture(icon, 16.),
                None => div().size(px(9.)).mx(px(3.)).rounded_full().border_1().border_color(DIM).when(r.name.is_some(), |d| d.bg(DIM)).into_any_element(),
            }))).into_any_element(),
        }, stats, last.into_any_element())
            .placed(("listing", i)).debug_selector(|| format!("listing-{i}")).children(woke_ui::places::word(|| x.account_name.clone())).relative().border_b_1().border_color(LINE_SOFT).opacity(fade).hover(|s| s.bg(ACCENT_SOFT).opacity(fade.max(0.85)))
            .when(line.fold.is_some(), |d| d.cursor_pointer().on_click(cx.listener(move |this, _, _, cx| this.toggle_seller(i, cx))))
            // An open seller's rows are one block.
            .when_some(line.seller.filter(|_| line.fold != Some(false)), |d, (tone, _)| d.bg(Rgba { a: 0.06, ..tone }))
            .when(lit && line.seller.is_some(), |d| d.bg(Rgba { a: 0.14, ..line.seller.map_or(LOWER, |s| s.0) }))
            .when(line.in_range, |d| d.child(div().absolute().left_0().top_0().bottom_0().w(px(2.)).bg(ACCENT)))
            .tooltip(super::item_tip::inspect::with_menu(super::listing_tip::listing_tip(self.data.clone(), x.listed_item.clone(), self.sold_by(l, line))))
            .children(line.seller.map(|(tone, _)| div().absolute().right_0().top_0().bottom_0().w(px(3.)).bg(tone)))
            .when(woke_net::table::tip::tip_item(&x.listed_item).is_some(), |d| d.on_mouse_down(gpui::MouseButton::Right, cx.listener(move |this, e: &gpui::MouseDownEvent, _, cx| this.open_item_menu(i, e.position, cx))))
            .on_mouse_down(gpui::MouseButton::Middle, cx.listener(move |this, _, _, cx| { cx.stop_propagation(); this.copy_whisper(i, cx) }))
            .on_hover(cx.listener(move |this, on: &bool, _, cx| if let Some(l) = this.listings.as_mut() {
                if *on { l.over = Some(i) } else if l.over == Some(i) { l.over = None }
                cx.notify();
            }))
            .into_any_element()
    }

    fn notice(&self) -> gpui::Div {
        div().flex().flex_wrap().items_center().gap(px(8.)).px(px(8.)).py(px(6.)).num(SM).bg(Rgba { a: 0.07, ..INFO }).border_t_1().border_dashed().border_color(LINE)
    }
    /// Its words wrap at the window's edge.
    fn notice_of(&self, words: impl Into<SharedString>) -> gpui::Div {
        self.notice().child(div().max_w_full().child(words.into()))
    }
    fn any_rarity(&mut self, cx: &mut Context<Self>) {
        if let Some(r) = &mut self.preset_mut().filters.rarity { (r.value, r.disabled) = ("nonunique".into(), false) }
        self.search(false, false, cx);
    }
    /// Middle-click: the trade site's own whisper, for the seller of this line.
    fn copy_whisper(&mut self, i: usize, cx: &mut Context<Self>) {
        let Some((text, name)) = self.listings.as_ref().and_then(|l| { let x = &l.table.listings[l.table.lines.get(i)?.row.members[0]].listing; Some((x.whisper.clone()?, x.ign.clone())) }) else { return };
        cx.write_to_clipboard(gpui::ClipboardItem::new_string(text));
        self.say(format!("Whisper to {name} copied"), cx);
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
    pub(crate) fn item_menu_layer(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        // Under a row's own menu it stands in that one.
        if self.menu.is_some() { return None }
        Some(item_menu::layer(self.item_menu.as_ref()?, Some(&self.frame), self.kit.unit(), self.data.is_poe2(), cx))
    }
    fn everyone(&mut self, cx: &mut Context<Self>) {
        self.preset_mut().filters.trade.merchant_only = false;
        self.search(false, false, cx);
    }

    /// Why rows are hidden or old.
    fn foot(&self, l: &Listings, cx: &mut Context<Self>) -> Option<gpui::Stateful<gpui::Div>> {
        let (t, wide) = (&l.table, self.matched().is_none());
        let mut out: Vec<(String, Rgba)> = vec![];
        if t.all_stale && wide { out.push((if t.all_shops { "All unsold for over a week" } else { "All over a week old, so they may be gone" }.into(), WARN)) }
        let some = |n: usize, none: &str| if n > 0 { n.to_string() } else { none.into() };
        if l.coins != Coins::All { out.push((format!("{} in {}", some(t.in_coin, "None"), l.coins.what()), DIM)) }
        if l.bulk && wide { out.push((format!("{} {} with {}+", some(t.bulk_sellers, "No"), if t.bulk_sellers == 1 { "seller" } else { "sellers" }, l.least), DIM)) }
        if t.hidden > 0 && wide { out.push((format!("{} hidden by your Valdo Has / Not", t.hidden), DIM)) }
        if l.keep && wide && t.loaded > t.keeps { out.push((format!("{} without the keep mod hidden", t.loaded - t.keeps), DIM)) }
        let fewer = (l.bulk && wide && t.fewer > 0).then(|| div().placed("fewer").debug_selector(|| "fewer".into()).text_color(ACCENT).underline().cursor_pointer().child(words::fewer(t.fewer, l.least)).on_click(cx.listener(|this, _, _, cx| this.show_fewer(cx))));
        (!out.is_empty()).then(|| div().placed("foot").pt(px(5.)).flex().flex_wrap().justify_end().gap_x(px(10.)).num(XS).children(out.into_iter().map(|(words, ink)| div().text_color(ink).child(words))).children(fewer))
    }
    pub(crate) fn results(&self, _: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let l = self.listings.as_ref()?;
        let t = &l.table;
        let v = &t.view;
        let to_site = |d: gpui::Stateful<gpui::Div>, cx: &mut Context<Self>| d.tooltip(tip("Open this search on the trade site")).child("Browser").on_click(cx.listener(|this, _, _, cx| if let Some(url) = this.trade_link() { this.open_link(&url, cx) }));
        let link = |cx: &mut Context<Self>| to_site(self.small("browser", false), cx);
        let why = |limited: bool, cx: &mut Context<Self>| if limited { super::allowance::why(&self.frame.meter, self.frame.client.as_ref(), cx) } else { None };
        if let Some(e) = &v.error {
            return Some(div().mt(px(8.)).p(px(12.)).border_1().border_color(BAD_LINE).bg(WELL).num(SM).flex().flex_col().gap(px(8.))
                .relative().children(woke_ui::places::word(|| format!("failed {}", words::failure(e)))).child(div().label(LG).text_color(BAD_FG).child(words::FAILED)).child(words::failure(e))
                .children(why(wait_named(e).is_some(), cx))
                .child(div().flex().gap(px(6.)).child(woke_ui::widgets::bevel("retry").child("Retry").on_click(cx.listener(|this, _, _, cx| this.search(false, false, cx)))).child(to_site(woke_ui::widgets::bevel("browser"), cx)))
                .into_any_element());
        }
        let loading = v.fetching && t.lines.is_empty();
        let settled = !v.fetching && v.result.is_some();
        let trade = &self.preset().filters.trade;
        let merchant = trade.merchant_only && !trade.offline;
        let old = self.is_old();
        let total = v.result.as_ref().map(|r| r.total);
        let whites = total.filter(|t| settled && !old && *t < FEW_WHITES && self.preset().filters.rarity.as_ref().is_some_and(|r| !r.disabled && r.value == "normal"));
        let short = self.matched().filter(|m| settled && m.0 < SHORT_LIST);
        let no_coin = settled && !old && !l.bulk && l.coins != Coins::All && t.loaded > 0 && t.listings.is_empty();
        let everyone = |cx: &mut Context<Self>| div().placed("everyone").text_color(ACCENT).underline().cursor_pointer().tooltip(tip("Turn Merchant only off and search again: every online seller, in person too.")).child("Search every online seller").on_click(cx.listener(|this, _, _, cx| this.everyone(cx)));
        let wait = l.wait.map(|(from, all)| {
            let left = all.saturating_sub(from.elapsed());
            div().placed("trade-wait").tooltip(tip(words::WAIT)).mb(px(8.)).px(px(8.)).py(px(4.)).flex().flex_col().gap(px(3.)).bg(WELL).border_1().border_color(CHIP_LINE).num(SM)
                .child(div().flex().items_center().gap(px(6.)).child(Self::icon("\u{f252}", 10.).text_color(WARN)).child(div().label(SM).text_color(WARN).relative().children(woke_ui::places::spot(|| "trade-wait")).child("Trade site wait"))
                    .child(div().font_weight(FontWeight::SEMIBOLD).child(wait_clock(left.as_secs_f64())))
                    .when(v.limit_old, |d| d.child(div().placed("wait-old").text_size(XS).text_color(FAINT).child("last search")
                        .tooltip(tip("These listings are from your last search of this item. The new search runs when the wait ends.")))).child(div().flex_1()).child(link(cx)))
                .child(div().h(px(3.)).bg(BEVEL).child(div().h_full().bg(WARN).w(gpui::relative((left.as_secs_f32() / all.as_secs_f32().max(1.)).min(1.)))))
                .children(why(true, cx).map(|w| w.text_size(XS).text_color(DIM)))
        });
        let (failed, held) = (l.more_failed().map(str::to_owned), l.more_wait());
        let more = v.result.is_some() && !old && !loading && (l.loading_more || (!v.fetching && (!t.lines.is_empty() || failed.is_some()) && (v.more_pages || v.source_capped)));
        Some(div().mt(px(8.)).when(matches!(l.now, Results::Stale), |d| d.opacity(0.45))
            .when(self.item.info.exchangeable == Some(true), |d| d.child(div().mb(px(8.)).num(px(12.)).text_color(DIM).child(words::EXCHANGE)))
            .when(!old, |d| d.child(self.bar(l, cx))).children(wait).children(v.no_answer.then(|| silent_strip(v.limit_old, cx.listener(|this, _, _, cx| this.try_again(cx)), link(cx))))
            .children(self.unanswered().then(|| l.slow.strip(l.search.stage(), cx.listener(|this, _, _, cx| this.ask_again(cx)))).flatten())
            .child(self.head(t)).when(t.fit > 0 || (!t.columns.is_empty() && (self.shows_level() || self.six_sockets() || t.runes > 0)), |d| d.child(self.own(t)))
            .map(|d| if loading {
                d.children((0..WAITING_ROWS).map(|i| div().h(px(24.)).px(px(8.)).flex().items_center().border_b_1().border_color(LINE_SOFT)
                    .child(woke_ui::parts::states::waiting_bar(("waiting", i), px(9.), (30. + ((i + 1) * 17 % 45) as f32) / 100.))))
            } else {
                d.children((0..t.lines.len()).map(|i| self.listing_line(l, i, cx)))
            })
            .when(no_coin, |d| d.child(self.notice_of(format!("No listings priced in {} among the {} loaded.", l.coins.what(), t.loaded))))
            .when(settled && !old && total == Some(0.) && whites.is_none(), |d| d.child(self.notice()
                .child(if merchant { "No listings from Merchant sellers." } else { "No listings." })
                .children(self.lower_first().map(|w| div().placed("lower-first").debug_selector(|| "lower-first".into()).max_w_full().text_color(FG).child(w)))
                .when(merchant, |d| d.child(everyone(cx)))))
            .when_some(whites, |d, n| {
                let base = woke_price::filters::waystone::name_at_tier(&self.item.info.name, self.preset().filters.map_tier);
                d.child(self.notice_of(if n == 0. { format!("No white {base} listed{}.", if merchant { " by Merchant sellers" } else { "" }) } else { format!("Only {n} white {base} listed.") })
                    .child(div().placed("any-rarity").text_color(ACCENT).cursor_pointer().tooltip(tip("Set the rarity chip to Any and search again: magic and rare copies of this base too, which may carry mods."))
                        .child("Search any rarity").on_click(cx.listener(|this, _, _, cx| this.any_rarity(cx))))
                    .when(merchant && n == 0., |d| d.child(everyone(cx))))
            })
            .when(settled && t.hidden > 0 && self.matched().is_none() && t.loaded - t.hidden < SHORT_LIST, |d| {
                let fit = t.loaded - t.hidden;
                d.child(self.notice_of(format!("{} of the {} loaded {} no mod you skip{}", if fit > 0 { format!("Only {fit}") } else { "None".into() }, t.loaded,
                    if fit == 1 { "listing has" } else { "listings have" }, if self.floor().is_some() { ". Pricier loads more." } else { "." })))
            })
            .when(l.keep && settled, |d| {
                let all = total.is_some_and(|n| t.loaded as f64 >= n);
                d.child(self.notice_of(format!("Keep only: {} of the {} {} {} it.{}",
                    if t.keeps > 0 { t.keeps.to_string() } else { "none".into() }, t.loaded, if all { "listings the search found" } else { "loaded" }, if t.keeps == 1 { "has" } else { "have" },
                    if self.floor().is_some() { " Pricier loads more." } else { "" })).children(l.said(Spot::Keep).map(|n| n.ml(px(0.)))))
            })
            .when_some(short, |d, (fit, loaded, total)| {
                let all = loaded as f64 >= total;
                d.child(self.notice_of(format!("{} of the {loaded} {} fit{}.", if fit > 0 { format!("Only {fit}") } else { "None".into() },
                    if all { "listings the search found" } else { "loaded" }, if all { ": searching again finds no more" } else { "" }))
                    .when(!all, |d| d.child(div().text_color(ACCENT).child("Search for these filters ↑"))))
            })
            .when(more, |d| d.child(div().flex().justify_center().py(px(6.)).bg(Rgba { a: 0.07, ..INFO }).border_t_1().border_dashed().border_color(LINE).items_center().gap(px(6.)).map(|d| if v.more_pages || l.loading_more {
                let idle = !l.loading_more && held == 0.;
                d.child(self.small("load-more", false).gap(px(4.)).tooltip(tip(words::load_more(held > 0., v.left_to_load))).when(!idle, |d| d.opacity(0.5).cursor_default())
                    .child(if l.loading_more { "Loading" } else if v.page_no_answer { "Try again" } else { "Load more" }).when(held > 0., |d| d.child(wait_clock(held)))
                    .on_click(cx.listener(|this, _, _, cx| this.load_more(cx))))
            } else if let Some(from) = self.floor() {
                d.child(self.small("load-pricier", false).tooltip(tip(words::pricier(&from))).child("Pricier").children(l.said(Spot::Pricier)).on_click(cx.listener(|this, _, _, cx| this.pricier(cx))))
            } else { d.child(link(cx)) }.children(failed.filter(|_| !l.loading_more).map(|f| div().num(SM).text_color(WARN).child(f))))))
            .when(settled && !t.warnings.is_empty(), |d| d.child(div().pt(px(4.)).px(px(8.)).label(SM).line_height(px(17.)).text_color(DIM)
                .children(t.warnings.iter().map(|w| div().flex().gap(px(4.)).child(div().flex_none().text_color(WARN).child("⚑")).child(div().debug_selector(|| "warning".into()).flex_1().min_w_0().child(w.clone()))))))
            .children(self.foot(l, cx).filter(|_| settled))
            .into_any_element())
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
        by_name && (wanted || !self.ninja_holds())
    }
    /// The listings are in, or the search ended another way.
    pub fn settled(&self) -> bool {
        self.listings.as_ref().is_some_and(|l| { let v = l.search.view(); !v.fetching && (v.result.is_some() || v.error.is_some() || v.limit_wait.is_some() || v.no_answer) })
    }
}
