//! The bar under the listings when the checked item is one you have for sale:
//! a new price for it from what the check found, or your own. It is a note to
//! yourself on Net worth's Listed page; you reprice in game.
//! (net-worth/ListedPriceBar.vue)
use woke_ui::beside::Beside as _;
use woke_ui::places::Placed as _;
use super::Panel;
use super::docs::{self, Shelf};
use super::listed_rules::{self as rules, Checked, Copy, Price, Rates};
use gpui::{AnyElement, Context, Div, Entity, MouseButton, Stateful, Subscription, Window, deferred, div, prelude::*, px};
use serde_json::{Value, json};
use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::rc::Rc;
use std::time::Duration;
use woke_core::parser::item::ItemRarity;
use woke_net::table::asks::{Asks, asks};
use woke_net::prices::worth::Worth;
use woke_net::table::insight::DropReason;
use woke_net::table::local::{self, Results};
use woke_net::table::columns::ListedStats;
use woke_net::table::rows::cheapest_of_each;
use woke_net::trade::listing::{Grouped, Listing};
use woke_net::trade::search::View;
use woke_price::actions::number;
use woke_ui::text_input::{Field, FieldEvent, well, wheel};
use woke_ui::look;
use woke_ui::theme::*;
use woke_ui::widgets::{bevel, item_picture, tip};

const VIRTUAL: &str = "VIRTUAL_ITEM";
/// Copies the check can't tell apart: a few chips, the rest behind "+N more".
const CHIPS: usize = 4;

pub(crate) fn now_ms() -> f64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0., |d| d.as_secs_f64() * 1000.)
}

/// What the search found, for suggesting a price.
pub(crate) struct Found { asks: Asks, total: Option<f64>, all: bool }

#[derive(Clone)]
enum Edit { Price(String, Option<Price>), Rank(String, Value) }

/// Changes on their way to the files, oldest first, each with its file. They get
/// there also when the item changes or the window shuts.
/// The number is the `turn` it was made in.
#[derive(Default)]
struct Writes { waiting: VecDeque<(&'static str, String, Edit, u32)>, busy: bool }
/// A file that couldn't be written is tried again after this, and at the next change.
const AGAIN: Duration = Duration::from_secs(60);

#[derive(Default)]
pub(crate) struct Listed {
    asked: bool,
    copies: Vec<Copy>,
    /// The file with the prices you set.
    prices: Value,
    rates: Rates,
    found: Option<Found>,
    /// The search that found it, without its currency.
    search: String,
    /// The copy picked on a chip.
    picked: Option<String>,
    all_chips: bool,
    pub(crate) typed: Option<(Entity<Field>, Subscription)>,
    /// Which listing the typed price's coin was set for, and the coin.
    coin: Option<(String, &'static str)>,
    pub(crate) coin_open: bool,
    ranked: String,
    /// Changes on their way to the file, oldest first.
    writes: Rc<RefCell<Writes>>,
    failed: bool,
    /// The listing Net worth's Reprice opened this check for: the bar is of that one alone.
    pub(crate) reprice: Option<String>,
    /// Bumped by a new item, so an older one's answer is dropped.
    turn: u32,
}
impl Listed {
    pub fn is_shown(&self) -> bool { !self.copies.is_empty() }
    /// The listings are of this search. In one currency alone they rank nothing, and what another search found goes.
    pub fn found_by(&mut self, search: String, ranks: bool, one_coin: bool) {
        if ranks { self.search = search } else if one_coin && self.search != search { self.found = None }
    }
    fn copy(&self) -> Option<&Copy> {
        self.picked.as_ref().and_then(|id| self.copies.iter().find(|c| c.id == *id)).or(self.copies.first())
    }
    /// The coin of the box: the listing's own when it is the small one.
    fn coin(&self) -> &'static str {
        let Some(l) = self.copy() else { return "divine" };
        match &self.coin { Some((id, coin)) if *id == l.id => coin, _ => if l.price.currency == self.small() { self.small() } else { "divine" } }
    }
    fn small(&self) -> &'static str { self.rates.small_unit() }
}

fn collection(poe2: bool) -> &'static str { if poe2 { "net-worth-poe2" } else { "net-worth" } }

/// Your listings of the item and the prices set on them. Reads files: off the drawing thread.
fn look_up(shelf: &Shelf, checked: &Checked, reprice: Option<&str>, league: &str, poe2: bool) -> Option<(Vec<Copy>, Value)> {
    // One checked by name has no text to match, only Reprice's own listing.
    if reprice.is_none() { rules::names(&checked.text)?; }
    let mut read = rules::saved_read(&docs::read(shelf, collection(poe2), &format!("{league}-pending")), league);
    if poe2 { read = rules::with_stash(read, &shelf("poe2-stash", json!({ "league": league })).unwrap_or_default()) }
    let mut read = read?;
    let own = reprice.and_then(|id| read.listings.iter().find(|l| l.id == id).cloned());
    read.listings = match own { Some(own) => vec![own], None => { rules::names(&checked.text)?; rules::copies(checked, read.listings) } };
    if read.listings.is_empty() { return None }
    // Without "read", only the saved sales: the trade site isn't asked.
    let sales = shelf("trade-history", json!({ "league": league })).unwrap_or_default();
    let copies = rules::unsold(read, &sales["sales"]);
    let prices = docs::read(shelf, collection(poe2), &format!("{league}-cheapest"));
    (!copies.is_empty()).then_some((copies, prices))
}

impl Panel {
    /// The files today's tools share. `listed`: Net worth is on, so an item you
    /// have for sale gets its price bar.
    pub fn with_docs(mut self, shelf: Shelf, listed: bool) -> Panel {
        self.shelf = Some(shelf);
        self.lists = listed;
        self
    }
    /// This check is Reprice's, of the listing with this id.
    pub fn set_reprice(&mut self, id: Option<String>) { self.listed.reprice = id }
    /// Another league: what you have for sale is read anew. The copy picked and a price typed stay, for when its league is back.
    pub(crate) fn listed_elsewhere(&mut self) {
        let l = &mut self.listed;
        l.turn += 1;
        (l.asked, l.failed, l.coin_open) = (false, false, false);
        (l.copies, l.prices, l.found) = (vec![], Value::Null, None);
    }
    /// Another item is in this window.
    pub(crate) fn forget_listed(&mut self) { self.listed = Listed { turn: self.listed.turn + 1, writes: self.listed.writes.clone(), ..Listed::default() } }
    /// Once an item, asked while the window is drawn the first time: it starts when that is done.
    fn read_listed(&mut self, cx: &mut Context<Self>) {
        self.listed.asked = true;
        let turn = self.listed.turn;
        let Some(shelf) = self.shelf.clone() else { return };
        let (item, league, poe2, reprice) = (self.item.clone(), self.title.clone(), self.data.is_poe2(), self.listed.reprice.clone());
        let read = async move {
            let checked = Checked { text: item.raw_text.clone(), named: matches!(item.rarity, Some(ItemRarity::Unique | ItemRarity::Rare)), map_tier: item.map_tier, gem_level: item.gem_level };
            look_up(&shelf, &checked, reprice.as_deref(), &league, poe2)
        };
        cx.spawn(async move |this, cx| {
            let Some((copies, prices)) = cx.background_spawn(read).await else { return };
            let _ = this.update(cx, |this, cx| {
                if this.listed.turn != turn { return }
                if let Some(id) = this.listed.reprice.as_ref().filter(|id| copies.iter().any(|c| c.id == **id)) { this.listed.picked = Some(id.clone()) }
                (this.listed.copies, this.listed.prices) = (copies, prices);
                this.listed.rates = this.listed_rates();
                // What the search found before this was read.
                if this.listings.is_some() { this.recount(cx) }
                cx.notify();
            });
        }).detach();
    }
    fn listed_rates(&self) -> Rates {
        let Some(market) = &self.market else { return Rates::default() };
        Rates(Worth::of_sales(&market.prices.book(), self.kit.unit(), &self.title))
    }

    /// The loaded listings as asks; only those that fit what was tightened here.
    pub(crate) fn read_asks(&self, view: &View, grouped: &[Grouped], dropped: &HashMap<String, DropReason>, now: &Results, worth: &Worth, once: bool) -> Found {
        let each: HashMap<String, DropReason> = grouped.iter().filter_map(|g| Some((g, *dropped.get(&g.listing.id)?))).flat_map(|(g, why)| g.member_ids.iter().map(move |id| (id.clone(), why))).collect();
        // Your place among the sellers, each by their cheapest, where prices go by those.
        let count = |all: &[Listing]| -> Vec<Listing> { if once { cheapest_of_each(all, |x| worth.listing(x)).into_iter().map(|i| all[i].clone()).collect() } else { all.to_vec() } };
        let narrowed = matches!(now, Results::Narrowed(_));
        let total = view.result.as_ref().map(|r| r.total);
        let mut found = match now {
            Results::Narrowed(checks) => {
                let fit: Vec<_> = view.listings.iter().filter(|x| local::fits(checks, &x.listed_item, &ListedStats::read(&self.data, &x.listed_item, self.item.category.as_ref()), self.data.is_poe2())).cloned().collect();
                asks(&count(&fit), &each, worth)
            }
            _ => asks(&count(&view.listings), &each, worth),
        };
        found.loaded = view.listings.len();
        let all = total.is_some_and(|t| narrowed || found.loaded as f64 >= t);
        Found { asks: found, total: total.filter(|_| !narrowed), all }
    }
    pub(crate) fn tell_asks(&mut self, found: Found, cx: &mut Context<Self>) {
        self.listed.rates = self.listed_rates();
        self.listed.found = Some(found);
        self.rank_listed(cx);
    }
    /// Net worth's Listed shows where your price ranks. Only for a copy you picked, or Reprice's own:
    /// a match by name alone may be another copy.
    fn rank_listed(&mut self, cx: &mut Context<Self>) {
        let b = &self.listed;
        // Without its league's prices, not here yet or not to be had, asks in divines would be left out of the rank.
        if self.market.as_ref().is_some_and(|m| { let b = m.prices.book(); !b.league.is_empty() && b.updated_at.is_none() }) { return }
        let (Some(l), Some(found)) = (b.picked.as_ref().and_then(|id| b.copies.iter().find(|c| c.id == *id)), &b.found) else { return };
        let Some(mut check) = rules::rank(l, &b.rates, &found.asks, found.total, found.all, self.data.is_poe2(), now_ms().round()) else { return };
        let key = format!("{}|{:?}|{:?}|{}|{:?}", l.id, l.price, found.total, found.all, found.asks);
        if key == b.ranked { return }
        if self.item.raw_text == VIRTUAL && l.is_rough() { check["rough"] = true.into() }
        let id = l.id.clone();
        self.listed.ranked = key;
        self.edit_listed(Edit::Rank(id, check), cx);
    }

    /// Saves in the order made.
    fn edit_listed(&mut self, edit: Edit, cx: &mut Context<Self>) {
        let Some(shelf) = self.shelf.clone() else { return };
        let (writes, league, turn) = (self.listed.writes.clone(), self.title.clone(), self.listed.turn);
        writes.borrow_mut().waiting.push_back((collection(self.data.is_poe2()), league, edit, turn));
        if std::mem::replace(&mut writes.borrow_mut().busy, true) { return }
        let background = cx.background_executor().clone();
        cx.spawn(async move |this, cx| loop {
            let Some((file, league, edit, turn)) = writes.borrow_mut().waiting.pop_front() else { writes.borrow_mut().busy = false; return };
            let (shelf, of, change) = (shelf.clone(), league.clone(), edit.clone());
            let saved = background.spawn(async move {
                docs::edit(&shelf, file, &format!("{of}-cheapest"), |doc| match change {
                    Edit::Price(id, to) => rules::with_target(&doc, &of, &id, to.as_ref().map(|p| (p, now_ms().round()))),
                    Edit::Rank(id, check) => rules::with_check(&doc, &of, &id, check),
                })
            }).await;
            let failed = saved.is_none();
            let _ = this.update(cx, |this, cx| {
                if this.listed.turn != turn { return }
                this.listed.failed = failed;
                if let Some(doc) = saved { this.listed.prices = doc }
                cx.notify();
            });
            if !failed { continue }
            { let mut w = writes.borrow_mut(); w.waiting.push_front((file, league, edit, turn)); w.busy = false; }
            background.timer(AGAIN).await;
            let mut w = writes.borrow_mut();
            // The next change took them along.
            if w.busy || w.waiting.is_empty() { return }
            w.busy = true;
        }).detach();
    }
    fn set_listed(&mut self, to: Option<Price>, cx: &mut Context<Self>) {
        if to.as_ref().is_some_and(|p| !(p.amount > 0.)) { return }
        let Some(id) = self.listed.copy().map(|l| l.id.clone()) else { return };
        self.edit_listed(Edit::Price(id, to), cx);
    }
    fn step_typed(&mut self, up: bool, cx: &mut Context<Self>) {
        let Some((field, _)) = &self.listed.typed else { return };
        field.update(cx, |f, cx| {
            let next = number::wheel(&number::WheelBox { value: f.value(), min: Some(0.), ..Default::default() }, up);
            if next.is_some() { f.set_value(next, cx) }
        });
        cx.notify();
    }
    fn save_typed(&mut self, cx: &mut Context<Self>) {
        let n = self.listed.typed.as_ref().and_then(|(f, _)| f.read(cx).value()).unwrap_or(0.);
        self.set_listed(Some(Price::new(n, self.listed.coin())), cx);
    }
    fn pick_listed(&mut self, id: String, cx: &mut Context<Self>) {
        self.listed.picked = Some(id);
        self.listed.coin_open = false;
        self.rank_listed(cx);
        cx.notify();
    }
    /// The two suggestions still worth a button: one under the cheapest, and the
    /// same as it. None before a search found any.
    fn listed_offers(&self) -> Option<[Option<Price>; 2]> {
        let (l, found) = (self.listed.copy()?, self.listed.found.as_ref()?);
        let rates = &self.listed.rates;
        Some(rates.suggest(&found.asks, l.stack)?.map(|p| Some(p).filter(|p| !rates.asks_at_most(&l.price, p))))
    }

    pub(crate) fn listed_bar(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        // Searched on another base than yours, its prices say nothing of your copy.
        if self.lists && !self.listed.asked && self.swapped.is_none() { self.read_listed(cx) }
        self.listed.copy()?;
        if self.listed.typed.is_none() {
            let field = cx.new(|cx| Field::number("Your Price", window, cx).stepped());
            let events = cx.subscribe(&field, |this: &mut Panel, _, e: &FieldEvent, cx| match e { FieldEvent::Submit => this.save_typed(cx), FieldEvent::Changed => cx.notify(), FieldEvent::Step(up) => this.step_typed(*up, cx), _ => {} });
            self.listed.typed = Some((field, events));
        }
        let b = &self.listed;
        let l = b.copy()?;
        let poe2 = self.data.is_poe2();
        let words = |p: &Price| rules::price_words(p, poe2);
        let dim = || div().label(XS).text_color(DIM);
        let place = |t: &rules::Tab, col: &str, row: &str| t.x.zip(t.y).map(|(x, y)| format!("{col}{}{row}{}", x + 1., y + 1.));

        let name = div().placed("listed-name").min_w_0().truncate().child(l.label()).map(|d| match l.tip.clone().filter(|t| super::item_tip::has_item_tip(&self.data, t)) {
            Some(t) => self.with_name_menu(d, super::item_menu::Named::Item(l.title().into())).tooltip(super::item_tip::inspect::with_menu(super::item_tip::item_tip(self.data.clone(), t))),
            None => self.names_item(d, l.title()),
        });
        let mut first: Vec<AnyElement> = vec![
            dim().child(if poe2 { "Listed in your public tab" } else { "Listed at Faustus" }).into_any_element(),
            div().flex().items_center().gap(px(4.)).min_w_0().max_w(px(182.)).when(!l.icon.is_empty(), |d| d.child(item_picture(&l.icon, 18.))).child(name).into_any_element(),
        ];
        if let Some(t) = &l.tab {
            let at = place(t, ", column ", " and row ").map(|at| at + " from the top left").unwrap_or_default();
            let help = if poe2 { format!("Your public stash tab \"{}\"{at}. Stash sync reads it at most every hour", t.name) } else { format!("Your merchant tab \"{}\"{at}, at Faustus", t.name) };
            first.push(dim().placed("listed-tab").tooltip(tip(help)).child(format!("in {}{}", t.name, place(t, " \u{b7} col ", ", row ").unwrap_or_default())).into_any_element());
        }
        if b.copies.len() > 1 {
            let few = !b.all_chips && b.copies.len() > CHIPS + 1;
            let mut shown: Vec<&Copy> = b.copies.iter().take(if few { CHIPS } else { usize::MAX }).collect();
            if !shown.iter().any(|c| c.id == l.id) { shown.push(l) }
            let more = b.copies.len() - shown.len();
            for (i, c) in shown.into_iter().enumerate() {
                let id = c.id.clone();
                first.push(chip(("listed-copy", i), c.id == l.id).child(format!("{}{}", words(&c.price), c.tab.as_ref().map(|t| format!(" \u{b7} {}", t.name)).unwrap_or_default()))
                    .when_some(c.tab.as_ref(), |d, t| d.tooltip(tip(format!("In tab {}{}", t.name, place(t, ", col ", ", row ").unwrap_or_default()))))
                    .on_click(cx.listener(move |this, _, _, cx| this.pick_listed(id.clone(), cx))).into_any_element());
            }
            if more > 0 {
                first.push(chip("listed-more", false).child(format!("+{more} more")).tooltip(tip(format!("{more} more of your listings with this name. The price check can't tell which copy this is")))
                    .on_click(cx.listener(|this, _, _, cx| { this.listed.all_chips = true; cx.notify() })).into_any_element());
            }
        } else {
            first.push(div().num(MD).text_color(GOLD).child(words(&l.price)).into_any_element());
        }
        let set = rules::target(&b.prices, &self.title, l);
        if let Some(t) = &set { first.push(div().label(XS).text_color(WARN).child(format!("set {}", words(t))).into_any_element()) }
        if b.failed { first.push(div().label(XS).text_color(DOWN).child("Couldn't save the price").into_any_element()) }

        let change = if poe2 { "Change its note in your public tab in game" } else { "Change it at Faustus in game" };
        let mut second: Vec<AnyElement> = vec![];
        match self.listed_offers() {
            None => second.push(dim().child("Search to get suggestions").into_any_element()),
            Some([None, None]) => second.push(dim().child("Already the cheapest").into_any_element()),
            Some([under, same]) => {
                let mut offer = |id: &'static str, p: Option<Price>, word: &str, what: &str| if let Some(p) = p {
                    let help = format!("Saves {}, {what}, as this listing's new price on Net Worth \u{203a} Listed. {change}", words(&p));
                    second.push(small(id).child(format!("Set {} ({word})", words(&p))).tooltip(tip(help)).on_click(cx.listener(move |this, _, _, cx| this.set_listed(Some(p.clone()), cx))).into_any_element());
                };
                offer("listed-under", under, if poe2 { "under" } else { "under cheapest" }, "one step under the cheapest other listing");
                offer("listed-match", same, if poe2 { "match" } else { "match cheapest" }, "the cheapest other listing here");
            }
        }

        let field = b.typed.as_ref()?.0.clone();
        let ready = field.read(cx).value().is_some_and(|n| n > 0.);
        let coin = b.coin();
        let word = |coin: &str| match coin { "exalted" => "ex", "divine" => "div", _ => "chaos" };
        let list = b.coin_open.then(|| deferred(div().placed("listed-coins").absolute().left_0().bottom(px(24.)).occlude().flex().flex_col().bg(woke_ui::theme::POPUP).border_1().border_color(LINE_STRONG).rounded(px(2.))
            .shuts_beside(cx, |this, _| std::mem::take(&mut this.listed.coin_open))
            .child(super::frame::felt(&self.frame.reach()))
            .children([b.small(), "divine"].map(|c| div().placed(c).px(px(8.)).h(look::tall(22.)).flex().items_center().num(SM).cursor_pointer().text_color(if c == coin { GOLD } else { FG }).hover(|s| s.bg(ACCENT_SOFT)).child(word(c))
                .on_click(cx.listener(move |this, _, _, cx| { if let Some(id) = this.listed.copy().map(|l| l.id.clone()) { this.listed.coin = Some((id, c)) } this.listed.coin_open = false; cx.notify() }))))).with_priority(5));
        let mut third: Vec<AnyElement> = vec![
            well(field.read(cx).is_focused(window)).w(look::tall(78.)).h(look::tall(22.)).px(px(4.)).flex().items_center().label(SM).child(field)
                .on_scroll(cx.listener(|this, e, _, cx| if let Some(up) = wheel::notch("listed-price", e, cx) { this.step_typed(up, cx) })).into_any_element(),
            div().relative().child(div().placed("listed-coin").flex().items_center().gap(px(5.)).h(look::tall(22.)).px(px(6.)).bg(WELL).border_1().border_color(WELL_LINE).label(SM).cursor_pointer().child(word(coin)).child(icon('\u{f078}', px(8.)).text_color(FAINT))
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .shuts_again(cx, |this| this.listed.coin_open)
                .on_click(cx.listener(|this, _, _, cx| { this.listed.coin_open = !woke_ui::beside::was_open() && !this.listed.coin_open; cx.notify() }))).children(list).into_any_element(),
            small("listed-save").child("Save").tooltip(tip("Saves the price you typed as this listing's new price on Net Worth \u{203a} Listed"))
                .map(|d| if ready { d.on_click(cx.listener(|this, _, _, cx| this.save_typed(cx))) } else { d.opacity(0.5) }).into_any_element(),
        ];
        if set.is_some() {
            third.push(div().placed("listed-clear").flex().items_center().px(px(7.)).h(look::tall(22.)).label(MD).text_color(DIM).cursor_pointer().hover(|s| s.text_color(FG)).child("Clear").tooltip(tip("Clear the price you set"))
                .on_click(cx.listener(|this, _, _, cx| this.set_listed(None, cx))).into_any_element());
        }

        let line = || div().flex().flex_wrap().items_center().gap(px(8.)).min_w_0();
        let bar = div().placed("listed-bar").mx(px(16.)).mb(px(8.)).px(px(12.)).py(px(6.)).border_t_1().border_color(LINE).bg(PANEL_SOLID).label(MD).text_color(FG);
        Some(if poe2 { bar.flex().flex_col().gap(px(8.)).child(line().children(first)).child(line().children(second)).child(line().children(third)) }
            else { bar.flex().flex_wrap().items_center().gap(px(8.)).children(first).child(div().flex_1()).children(second).children(third) }.into_any_element())
    }

    /// For off-screen drawing and tests: `listed-pick=1`, `listed-type=35`, `listed-save`,
    /// `listed-under`, `listed-match`, `listed-clear`, `listed-more`.
    pub(crate) fn listed_step(&mut self, step: &str, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        match step {
            "listed-pick" => if let Some(id) = text.parse::<usize>().ok().and_then(|i| self.listed.copies.get(i)).map(|c| c.id.clone()) { self.pick_listed(id, cx) },
            "listed-type" => { self.listed_bar(window, cx); if let Some((f, _)) = &self.listed.typed { f.update(cx, |f, cx| f.set(text.to_owned(), cx)) } }
            "listed-save" => self.save_typed(cx),
            "listed-clear" => self.set_listed(None, cx),
            "listed-more" => self.listed.all_chips = true,
            _ => if let Some([under, same]) = self.listed_offers() { let p = if step == "listed-under" { under } else { same }; if p.is_some() { self.set_listed(p, cx) } },
        }
        cx.notify();
    }
}

#[cfg(test)]
impl Panel {
    pub(crate) fn listed_copies(&self) -> usize { self.listed.copies.len() }
    /// The copy picked, and the price typed.
    pub(crate) fn listed_picked(&self, cx: &gpui::App) -> (Option<String>, Option<f64>) { (self.listed.picked.clone(), self.listed.typed.as_ref().and_then(|(f, _)| f.read(cx).value())) }
    pub(crate) fn listed_words(&self) -> [Option<String>; 3] {
        let poe2 = self.data.is_poe2();
        let [under, same] = self.listed_offers().unwrap_or_default().map(|p| p.map(|p| rules::price_words(&p, poe2)));
        [under, same, self.listed.copy().and_then(|l| rules::target(&self.listed.prices, &self.title, l)).map(|p| rules::price_words(&p, poe2))]
    }
    pub(crate) fn listed_saving(&self) -> bool { self.listed.writes.borrow().busy }
    pub(crate) fn listed_failed(&self) -> bool { self.listed.failed }
}

fn small(id: &'static str) -> Stateful<Div> { bevel(id).h(look::tall(22.)).px(px(7.)) }
fn chip(id: impl Into<gpui::ElementId>, on: bool) -> Stateful<Div> {
    div().placed(id).flex().flex_none().items_center().h(look::tall(20.)).px(px(7.)).label(MD).border_1().rounded(px(2.)).cursor_pointer()
        .map(|d| if on { d.border_color(FRAME_HI).text_color(GOLD_HI).bg(CHIP_ON) } else { d.border_color(CHIP_LINE).text_color(DIM).bg(CHIP_GROUND) })
        .hover(|s| s.text_color(GOLD_HI).border_color(FRAME_HI))
}
