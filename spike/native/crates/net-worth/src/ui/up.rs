//! What is listed and hasn't sold: what each asks against poe.ninja, where
//! that ranks among other sellers', and how long it has been up.
use super::NetWorthWindow;
use super::bits::*;
use super::parts::{cue, foot, progress, read_age, whole};
use super::tabs_two::leave_out;
use super::sold::{Known, menu_at, profit, text_of};
use crate::feature::Do;
use crate::listed::{self, Check, Row, STALE_DAYS, Totals, Trust, Version, age, can_check};
use crate::sale::{self, Kind, Price, Sale};
use crate::poe2::tab_price;
use crate::words::{ago_phrase, many};
use gpui::{AnyElement, App, Context, Entity, Focusable as _, KeyDownEvent, MouseButton, MouseDownEvent, Rgba, SharedString, Stateful, Window, div, prelude::*, px};
use woke_net::prices::units::format_amount;
use woke_net::related::locale_cmp;
use woke_ui::parts::bits::{ghost, toggle};
use woke_ui::parts::choose::choose;
use woke_ui::parts::item;
use woke_ui::parts::look::*;
use woke_ui::parts::number;
use woke_ui::parts::popup::item as entry;
use woke_ui::parts::price::window_price;
use woke_ui::parts::profit::Ask;
use woke_ui::parts::search::search;
use woke_ui::parts::states::{chip_button, empty_with, no_match, sign};
use woke_ui::parts::table::{Col, Line, Rows, Sort, Table, key_line};
use woke_ui::parts::{On, on};
use woke_ui::places::{Placed as _, word};
use woke_ui::text_input::{Field, FieldEvent};
use woke_ui::widgets::{button, tip};
use woke_window::Say;

/// Asking this much over poe.ninja's price is too much; closer than the other is the market's.
const OVER: f64 = 0.1;
const NEAR: f64 = 0.03;

const THIN: &str = "Thin market: few poe.ninja days this week";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pick { Stale, Reprice, Undercut, Over, Kind(Kind), Changed }
impl Pick {
    fn label(self) -> String { match self { Pick::Stale => "stale".into(), Pick::Reprice => "to reprice".into(), Pick::Undercut => "undercut".into(), Pick::Over => "overpriced".into(), Pick::Changed => "left out".into(), Pick::Kind(k) => k.label().to_lowercase() } }
}
pub struct Up { pub table: Table, pub find: Entity<Field>, pick: Option<Pick>, /** Only what is in it. */ tab: Option<String> }
impl Up {
    pub fn new(w: &mut Window, cx: &mut Context<NetWorthWindow>) -> Up {
        let find = cx.new(|cx| Field::new("Filter listings", w, cx));
        cx.subscribe(&find, |v, _, e: &FieldEvent, cx| { if matches!(e, FieldEvent::Changed) { v.up.table.top() } cx.notify() }).detach();
        Up { table: Table::new(), find, pick: None, tab: None }
    }
    /// Those unsold for too long, from the dock or "Show me".
    pub fn stale(&mut self) { self.pick = Some(Pick::Stale); self.table.top() }
}
fn sale<'a>(ui: &'a Ui, r: &Row) -> &'a Sale { &ui.s.listed.listings[r.at] }
/// Which of your tabs it's in; none said: "".
fn tab_of(l: &Sale) -> &str { l.tab.as_ref().map_or("", |t| &t.name) }
/// The tab's name asks this for all in it.
fn by_tab(l: &Sale) -> bool { tab_price(tab_of(l)).is_some_and(|p| (p.amount - l.price.amount).abs() < 1e-6 && p.currency == l.price.currency) }
fn is_out(ui: &Ui, l: &Sale) -> bool { ui.s.out.listed.contains(&l.id) }
fn fits(ui: &Ui, r: &Row, p: Pick) -> bool {
    let l = sale(ui, r);
    match p {
        Pick::Stale => r.stale && !is_out(ui, l), Pick::Changed => is_out(ui, l), Pick::Over => r.versus.is_some_and(|v| v >= OVER),
        Pick::Undercut => ui.s.cheapest.check(l).is_some_and(|c| c.cheaper > 0), Pick::Reprice => ui.s.cheapest.target(l).is_some(), Pick::Kind(k) => l.kind() == k,
    }
}
const COLS: [&str; 7] = ["item", "tab", "asking", "suggest", "versus", "cheapest", "listed"];
/// The head you clicked last. None: what is stale first.
fn sort_of(ui: &Ui) -> Sort {
    let v = &ui.s.set["listedSort"];
    Sort { by: COLS.into_iter().find(|c| v["key"] == *c).unwrap_or(""), down: v["dir"] != "asc" }
}
/// The rows in order; a chip narrows them for the head too, what you type only the table.
fn rows(ui: &Ui, pick: Option<Pick>, tab: Option<&str>) -> Vec<Row> {
    let mut all: Vec<Row> = ui.s.rows.iter().filter(|r| r.at < ui.s.listed.listings.len() && pick.is_none_or(|p| fits(ui, r, p)) && tab.is_none_or(|t| tab_of(sale(ui, r)) == t)).cloned().collect();
    listed::sort(&mut all);
    let sort = sort_of(ui);
    let by = |f: fn(&Ui, &Row) -> Option<f64>| move |a: &Row, b: &Row| sort.order(f(ui, a), f(ui, b));
    match sort.by {
        "item" => all.sort_by(|a, b| { let name = |r| Some(sale(ui, r).label().to_lowercase()); sort.order(name(a), name(b)) }),
        "tab" => all.sort_by(|a, b| { let name = |r| Some(tab_of(sale(ui, r)).to_lowercase()).filter(|n| !n.is_empty()); sort.order(name(a), name(b)) }),
        "asking" => all.sort_by(by(|_, r| r.chaos)),
        "suggest" => all.sort_by(by(|_, r| r.ninja)),
        "versus" => all.sort_by(by(|_, r| r.versus)),
        "cheapest" => all.sort_by(by(|ui, r| ui.s.cheapest.check(sale(ui, r)).map(|c| c.cheaper as f64))),
        "listed" => all.sort_by(by(|_, r| Some(r.age as f64))),
        _ => {}
    }
    all
}
fn typed(ui: &Ui, rows: Vec<Row>, query: &str) -> Vec<Row> {
    let words: Vec<String> = query.to_lowercase().split_whitespace().map(String::from).collect();
    rows.into_iter().filter(|r| { let n = sale(ui, r).label().to_lowercase(); words.iter().all(|w| n.contains(w)) }).collect()
}
fn act(ui: &Ui, l: &Sale) -> On<Ask> {
    let (f, id, name) = (ui.feature.clone(), l.id.clone(), l.label());
    on(move |a: Ask, _: &mut Window, _: &mut App| if let Ask::Out(out) = a { if out { woke_ui::tips::retire("line-item-clicks") } f.act(Do::LeaveOut { listed: true, id: id.clone(), name: name.clone(), out }) })
}
/// Delete on the row the arrows are on: left out, or back in.
pub fn key(v: &mut NetWorthWindow, e: &KeyDownEvent, w: &mut Window, cx: &mut Context<NetWorthWindow>) -> bool {
    if v.up.table.key(e, w, cx) { return true }
    let Some(ui) = v.ui(cx) else { return false };
    let Some(i) = v.up.table.picked() else { return false };
    let all = typed(&ui, rows(&ui, v.up.pick, v.up.tab.as_deref()), v.up.find.read(cx).text());
    let Some(l) = all.get(i).map(|r| sale(&ui, r)) else { return false };
    let Some(a) = profit(is_out(&ui, l)).key(&e.keystroke.key) else { return false };
    act(&ui, l)(a, w, cx);
    true
}

// ---- words ----

/// A price as you'd set it: divines from one up, else the small unit.
pub fn asks_text(chaos: f64, divine: Option<f64>, exalt: Option<f64>) -> String {
    match divine.filter(|d| *d > 0. && chaos >= *d) {
        Some(d) => format!("{:.*} div", if chaos >= d * 10. { 0 } else { 1 }, chaos / d),
        // Less than one is said as it is: rounded up, all that is worth nothing would look worth one.
        None => { let e = exalt.filter(|e| *e > 0.); format!("{}{}", format_amount(chaos / e.unwrap_or(1.)), if e.is_some() { " ex" } else { "c" }) }
    }
}
fn asks(ui: &Ui, chaos: f64) -> String { asks_text(chaos, ui.s.divine, ui.s.unit.exalt.filter(|_| ui.poe2)) }
/// What was asked, as it was asked. `window_price` draws its coin.
pub fn set_text(p: &Price, poe2: bool) -> String { match p.currency.as_str() { "divine" => format!("{} div", format_amount(p.amount)), "chaos" => format!("{}c", format_amount(p.amount)), c => format!("{} {}", format_amount(p.amount), sale::unit(c, poe2)) } }
/// "4th · 8.0 div each", or "1st ✓".
pub fn check_text(c: &Check, stack: f64, price: impl Fn(f64) -> String) -> String {
    match c.asks.first().filter(|_| c.cheaper > 0 || c.more) { Some(a) => format!("{} · {}{}", c.words(), price(*a), if stack > 1. { " each" } else { "" }), None => format!("{} ✓", c.words()) }
}
pub fn check_title(c: &Check, l: &Sale, poe2: bool, now: i64, price: impl Fn(f64) -> String) -> String {
    let n = format_amount(c.total);
    let word = if c.total == 1. { "listing" } else { "listings" };
    let mut all = vec![
        if c.total == 0. { if c.price_check { "Nobody else in your price check" } else { "Nobody else lists it for instant buyout" }.into() }
        else if c.cheaper > 0 { format!("{}{} cheaper than your {} {}", c.cheaper, if c.more { "+" } else { "" }, format_amount(l.price.amount), sale::unit(&l.price.currency, poe2)) } else { "Nobody asks less than you".to_string() }];
    if !c.asks.is_empty() { all.push(format!("Cheapest{}: {}", if l.stack > 1. { ", each" } else { "" }, c.asks.iter().map(|a| price(*a)).collect::<Vec<_>>().join(" · "))) }
    all.push(if c.price_check { format!("{n} other {word} in your price check {}", ago_phrase(c.at, now)) } else { format!("{n} other instant buyout {word} · checked {}", ago_phrase(c.at, now)) });
    if c.rough { all.push("Rough: its rolls, corruption or mods change the price".into()) }
    if !can_reprice(l) { all.push("Click to check again (one trade search)".into()) }
    all.join("\n")
}
/// A magic or rare one only with its mods.
pub fn can_reprice(l: &Sale) -> bool { !matches!(l.frame, 1 | 2) || l.tip.is_some() }
pub fn versus_text(v: Option<f64>) -> String {
    match v { None => "—".into(), Some(v) if v >= 9.5 => format!("{}×", woke_net::js::round(v + 1.)), Some(v) if v.abs() < NEAR => "at market".into(), Some(v) => format!("{}{}%", if v > 0. { "+" } else { "−" }, woke_net::js::round(v.abs() * 100.)) }
}

// ---- the view ----

pub fn draw(v: &mut NetWorthWindow, ui: &Ui, w: &mut Window, cx: &mut Context<NetWorthWindow>) -> Vec<AnyElement> {
    let (s, poe2) = (ui.s.clone(), ui.poe2);
    let running = poe2 && s.sync.as_ref().is_some_and(|x| x.status.running);
    let line = |d: gpui::Div| d.flex().flex_none().flex_wrap().items_center().px(px(PAD)).py(px(6.)).border_b_1().border_color(LINE);
    let known = s.listed.known() && s.listed.league == *s.league;
    let read = known.then_some(s.listed.read_at);
    let since = |yes: &str, no: &'static str| div().body(SM).text_color(DIM).child(read.map_or(no.to_string(), |a| format!("{yes} {}", ago_phrase(a, ui.now))));
    let mut all = vec![if poe2 {
        line(div()).justify_between().gap(px(12.)).child(div().id("source").body(SM).text_color(DIM).child("From your public tabs' price notes · synced hourly, so listed days are rough")
            .tooltip(tip("Each hourly sync reads priced items again: a reprice shows on the next. A new note on an item already read shows within a day. Listed days are rough"))).child(since("Synced", "Not synced yet"))
    } else {
        let f = ui.clone();
        line(div()).justify_between().gap(px(12.)).child(toggle("listed-auto", s.set["listedAuto"] != false, "Auto-refresh in hideout · every 30 min", on(move |on: bool, _: &mut Window, _: &mut App| f.set("listedAuto", on)))
            .tooltip(tip("One trade search on your account when you enter your hideout, at most every 30 min, after your first Refresh. Never while AFK."))).child(since("Read", "Not read yet"))
    }.into_any_element()];
    // In PoE 2 they come with the sync of your public tabs.
    let (cue, what) = if poe2 { (cue("cue-listed", '\u{f0ac}', "Public tabs", "Read from the trade site: only public tabs, synced hourly", None), "Public tabs") }
        else { (cue("cue-listed", '\u{f05a}', "As of your last read", "Listings show as of your last read; sold items drop off by themselves", None), "Listings") };
    let foot = foot(vec![cue.into_any_element()], read_age(ui, what, read, s.reading_listed || running)).into_any_element();
    if !known {
        all.push(if s.reading_listed || running { progress(if poe2 { "Reading your public tabs" } else { "Reading your Faustus listings" }, None, None, false) } else {
            let cools = poe2 && s.sync.as_ref().and_then(|x| x.status.next_sync_at).is_some_and(|n| n > ui.now);
            let (id, label, says) = if poe2 { ("sync-tabs", "Sync tabs", "Items with a price note in your public tabs show here") } else { ("read-now", "Read now", "One trade search on your account") };
            let b = button(id).gap(px(5.)).child(icon('\u{f2f1}', XS)).child(label).tooltip(tip(says)).when(cools, |d| d.opacity(0.5).cursor_default()).when(!cools, |d| d.on_click(ui.tells(move || if poe2 { Do::ReadStash } else { Do::ReadListed })));
            empty_with(Some(sign('\u{f54e}')), if poe2 { "Your priced items show here after a sync" } else { "Your Faustus listings show here after a read" }, vec![b.into_any_element()])
        }.into_any_element());
        all.extend([div().flex_1().into_any_element(), foot]);
        return all;
    }

    // One that is gone, or left out, is no pick any more.
    let mut tabs: Vec<(&str, usize)> = vec![];
    for t in s.rows.iter().filter(|r| r.at < s.listed.listings.len()).map(|r| tab_of(sale(ui, r))).filter(|t| !t.is_empty()) { match tabs.iter_mut().find(|x| x.0 == t) { Some(x) => x.1 += 1, None => tabs.push((t, 1)) } }
    tabs.sort_by(|a, b| locale_cmp(a.0, b.0));
    if v.up.tab.as_ref().is_some_and(|t| !tabs.iter().any(|x| x.0 == t)) { v.up.tab = None }
    let tab = v.up.tab.clone();
    let every = rows(ui, None, tab.as_deref());
    // A chip with nothing left in it is off.
    if v.up.pick.is_some_and(|p| !every.iter().any(|r| fits(ui, r, p))) { v.up.pick = None }
    let pick = v.up.pick;
    let list = rows(ui, pick, tab.as_deref());
    let counted = |l: &[Row]| Totals::of(l.iter().filter(|r| !is_out(ui, sale(ui, r))));
    let sum = counted(&every);
    let head = match pick { Some(Pick::Changed) => Totals::of(&list), Some(_) => counted(&list), None => sum };
    let out = every.iter().filter(|r| is_out(ui, sale(ui, r))).count();
    let days = s.set["staleDays"].as_f64().unwrap_or(STALE_DAYS);
    let d = format_amount(days);

    let raw = |c: f64| ui.money.raw(c);
    let title = if pick.is_some() { format!("Asking {} for the picked chip (all {}: {}). Click the chip again for all", raw(head.asks), sum.count, raw(sum.asks)) } else { format!("Asking {}", raw(head.asks)) };
    let said = format!("asking{} · {}", pick.map_or(String::new(), |p| format!(" for {}", p.label())), many(head.count, "listing", "listings"));
    let worth = (head.worth != head.asks).then(|| div().placed("listed-worth").flex().items_center().child("\u{a0}· worth about\u{a0}").child(ui.sum(head.worth, 13.)));
    let mut after = String::new();
    if head.unpriced > 0 { after += &format!(" · {} in a currency without a price", head.unpriced) }
    if out > 0 { after += &format!(" · {out} left out") }
    let late = (head.stale > 0 && pick != Some(Pick::Stale)).then(|| div().text_color(WARN).child(format!("\u{a0}· {} unsold {d}d+", head.stale)));
    let set = { let f = ui.clone(); on(move |n: f64, _: &mut Window, _: &mut App| if (1. ..=30.).contains(&n) { f.set("staleDays", whole(woke_net::js::round(n))) }) };
    all.push(line(div()).items_baseline().gap(px(12.)).child(div().placed("listed-total").num(px(20.)).text_color(GOLD).child(ui.sum(head.asks, 18.)).tooltip(tip(title)))
        .child(div().flex().flex_wrap().body(SM).text_color(DIM).child(said).children(worth).children(late).children((!after.is_empty()).then(|| div().child(format!("\u{a0}{}", after.trim_start())))))
        .child(div().flex_1()).child(div().id("stale-days").flex().flex_none().items_center().gap(px(4.)).body(SM).text_color(DIM).child("Stale after").child(div().px(px(3.)).border_1().border_color(LINE).bg(PANEL_2).child(number::number("stale-after", days, set, w, cx))).child("d")
            .tooltip(tip("A listing unsold this many days counts as stale: the dock icon counts them"))).into_any_element());

    if every.is_empty() { all.push(empty_with(Some(sign('\u{f00c}')), if poe2 { "No item in your public tabs has a price note." } else { "Nothing listed that hasn't sold." }, vec![]).into_any_element()) } else {
        let whose = if poe2 { "in your public tab" } else { "at Faustus" };
        let count = |p: Pick| every.iter().filter(|r| fits(ui, r, p)).count();
        let chip = |id: SharedString, p: Pick, ink: Option<Rgba>, art_of: Option<&str>, text: String, says: String| chip_button(id, pick == Some(p)).when_some(ink, |d, c| d.text_color(c)).children(art_of.filter(|a| !a.is_empty()).map(|a| art(a, 16.))).child(text)
            .when(!says.is_empty(), |d| d.tooltip(tip(says))).on_click(ui.click(move |v, _, _| { v.up.pick = if v.up.pick == Some(p) { None } else { Some(p) }; v.up.table.top() })).into_any_element();
        let mut chips = vec![];
        for (p, id, ink, name, says) in [
            (Pick::Stale, "stale", Some(WARN), "Stale", format!("Unsold {d} days or more")), (Pick::Reprice, "reprice", Some(WARN), "To reprice", format!("Listings you set a new price on from the price check: reprice them {whose}")),
            (Pick::Undercut, "undercut", Some(DOWN), "Undercut", "Your last Check found someone cheaper".into()), (Pick::Over, "over", None, "Overpriced", "Asking 10% or more over poe.ninja's price".into()),
        ] { let n = count(p); if n > 0 { chips.push(chip(id.into(), p, ink, None, format!("{name} {n}"), says)) } }
        for k in Kind::ALL {
            let of: Vec<&Row> = every.iter().filter(|r| sale(ui, r).kind() == k).collect();
            let top = of.iter().filter(|r| !sale(ui, r).icon.is_empty()).fold(None::<&Row>, |t, r| if t.is_none_or(|t| r.chaos.unwrap_or(0.) > t.chaos.unwrap_or(0.)) { Some(r) } else { t });
            if !of.is_empty() { chips.push(chip(format!("listed {}", k.id()).into(), Pick::Kind(k), None, Some(top.map_or("", |r| &sale(ui, r).icon)), format!("{} {}", k.label(), of.len()), String::new())) }
        }
        if out > 0 { chips.push(chip("listed-changed".into(), Pick::Changed, None, None, format!("Changed {out}"), "Only the listings you left out of the total".into())) }
        if tabs.len() > 1 {
            let of = std::iter::once((None, "All tabs".into())).chain(tabs.iter().map(|t| (Some(t.0.to_string()), format!("{} ({})", t.0, t.1).into()))).collect();
            chips.push(choose("listed-tab", &tab, of, &ui.popups, ui.does(|v, t, _, _| { v.up.tab = t; v.up.table.top() })).w(px(150.)).into_any_element());
        }
        if poe2 { chips.extend(tab.as_deref().and_then(|t| leave_out(ui, t))) }
        all.push(line(div()).gap(px(4.)).children(chips).into_any_element());

        // No box of its own: "/" brings it.
        let query = v.up.find.read(cx).text().to_string();
        if !query.is_empty() || v.up.find.focus_handle(cx).is_focused(w) { all.push(line(div()).child(search(&v.up.find, 200., w, cx)).into_any_element()) }
        let shown = typed(ui, list, &query);
        let cols = [
            Col::new("item", "Item").up_first().part(2.5), Col::new("tab", "Tab").up_first().part(1.5).title("Which of your tabs it's in. The sign says the price is the tab's own, from its name"), Col::new("asking", "Asking").part(1.6).right().title("What you ask for the whole stack"),
            Col::new("suggest", "Suggest").part(1.2).right().title("poe.ninja's price now, for the whole stack. Dim is rough: its rolls, corruption or a thin market (!) move the price"),
            Col::new("versus", "vs ninja").part(1.2).right().title("Your asking price against poe.ninja's"),
            Col::new("cheapest", "Cheapest?").part(2.).right().title("Still cheapest? Price check a listing with its own mods to rank your price, then set a new one at the foot. The bolt searches by name only"),
            Col::new("listed", "Listed").part(0.9).right().title(if poe2 { format!("Since a sync first saw it listed, or the trade site's time if older. A reprice doesn't reset it. Rough (hourly sync). Orange: {d}+ days") } else { format!("Since you first listed it (a reprice doesn't reset it). Orange: {d} days or more") }),
        ];
        all.push(v.up.table.heads(&cols, sort_of(ui), { let (f, top) = (ui.clone(), v.up.table.clone()); on(move |to: Sort, _: &mut Window, _: &mut App| { top.top(); f.set("listedSort", serde_json::json!({ "key": to.by, "dir": if to.down { "desc" } else { "asc" } })) }) }).into_any_element());
        if shown.is_empty() {
            let find = v.up.find.clone();
            all.push(no_match(&query, None, on(move |(), _: &mut Window, cx: &mut App| find.update(cx, |f, cx| f.set("", cx)))).into_any_element());
        } else {
            let ui = ui.clone();
            let n = shown.len();
            let make = move |line: &Line, _: &mut Window, _: &mut App| row(&ui, line, &shown[line.i]);
            all.push(div().flex().flex_col().flex_auto().flex_shrink(1000.).min_h(px(120.)).child(v.up.table.rows("listed", &cols, Rows::new(n, make), w, cx)).into_any_element());
        }
        all.push(div().flex_none().child(key_line(false)).into_any_element());
        if s.listed.more { all.push(div().flex_none().px(px(PAD)).py(px(4.)).body(SM).text_color(DIM).child("Shows your newest 100 listings.").into_any_element()) }
    }
    all.push(foot);
    all
}

fn row(ui: &Ui, line: &Line, r: &Row) -> AnyElement {
    let l = sale(ui, r);
    let (out, known, id) = (is_out(ui, l), Known::of(l, ui.poe2), SharedString::from(format!("listing {}", l.id)));
    let (p, act) = (profit(out), act(ui, l));
    let text = SharedString::from(l.label());
    let name = known.tipped(div().id("name").flex().flex_1().min_w_0().body(SM).h_full().items_center().gap(px(6.)).child(div().when(out, |d| d.opacity(0.5)).child(art(&l.icon, 18.))).child(div().min_w_0().truncate().text_color(if out { DIM } else { ink_of(l.frame) }).when(out, |d| d.line_through()).children(word(|| text.clone())).child(text)));
    let target = ui.s.cheapest.target(l).map(|t| {
        let (label, place) = (set_text(&t.price, ui.poe2), if ui.poe2 { "in your public tab" } else { "at Faustus" });
        div().id("target").flex_none().text_color(WARN).flex().items_center().child("\u{a0}→\u{a0}").child(window_price(&label, 12., ui.poe2)).tooltip(tip(format!("You set {label} from the price check: reprice it {}. It clears once {} sees that price", place, if ui.poe2 { "a sync" } else { "a Refresh" })))
    });
    let suggest = div().id("suggest").flex().items_center().justify_end().size_full();
    let suggest = match r.ninja {
        None => suggest.text_color(DIM).child("—").tooltip(tip("No poe.ninja price yet: price check it in game")),
        Some(n) => {
            let rough = r.trust == Some(Trust::Rough);
            let mut says = if r.version == Version::Plain { format!("poe.ninja has a price for the plain one only: {}. Yours is on a {}, which can be worth a lot more: price check it", ui.money.raw(n), l.base_type) } else if r.version == Version::Sockets { format!("poe.ninja: {} for one without extra sockets. Yours has some, which can be worth a lot more: price check it", ui.money.raw(n)) } else if rough { "Rough: poe.ninja prices the name, and this one's rolls, corruption or a thin market change it".to_string() } else { format!("poe.ninja: {}{}", ui.money.raw(n), if l.stack > 1. { format!(" for {}", format_amount(l.stack)) } else { String::new() }) };
            if r.thin { says += &format!("\n{THIN}") }
            suggest.when(rough, |d| d.text_color(DIM)).children(matches!(r.version, Version::Plain | Version::Sockets).then(|| div().pr(px(4.)).num(XS).text_color(FAINT).child("plain"))).child(window_price(&asks(ui, n), 12., ui.poe2)).children(r.thin.then(|| div().pl(px(2.)).text_color(WARN).child("!"))).tooltip(tip(says))
        }
    };
    let against = match r.versus { Some(v) if v.abs() >= NEAR => if v > 0. { DOWN } else { UP }, _ => DIM };
    let menu = { let (act, f, tab) = (act.clone(), ui.feature.clone(), Some(tab_of(l).to_string()).filter(|t| !t.is_empty() && ui.poe2 && ui.s.sync.as_ref().is_some_and(|x| x.can_pick()))); move || {
        let mut all = p.menu(&act);
        if let Some(name) = tab.clone() { let f = f.clone(); all.push(entry("Leave out its whole tab", on(move |(), _: &mut Window, _: &mut App| f.act(Do::CountTab { name: name.clone(), on: false }))).sign('\u{f05e}').into()) }
        all
    } };
    let (u, k) = (ui.clone(), known.clone());
    line.cells([
        div().flex().items_center().gap(px(6.)).size_full().min_w_0().child(name).children(p.tag()).into_any_element(),
        in_tab(ui, l),
        div().flex().items_center().justify_end().size_full().min_w_0().overflow_hidden().text_color(if out { DIM } else { GOLD }).child(div().min_w_0().truncate().when(out, |d| d.line_through()).child(window_price(&set_text(&l.price, ui.poe2), 12., ui.poe2))).children(target).into_any_element(),
        suggest.into_any_element(),
        div().id("versus").text_color(against).whitespace_nowrap().child(versus_text(r.versus)).when(r.versus.is_none() && r.ninja.is_some() && r.chaos.is_some(), |d| d.tooltip(tip(match r.version { Version::Plain => "poe.ninja has no price for this one's base", Version::Sockets => "poe.ninja has no price for one with extra sockets", _ =>  "Too far from poe.ninja's price to compare: most likely another version of it. Price check it" }))).into_any_element(),
        cheapest(ui, l, &id),
        div().id("age").relative().flex().items_center().justify_end().size_full().text_color(if r.stale && !out { WARN } else { DIM }).whitespace_nowrap().child(age(r.age)).tooltip(tip(super::sold::full_time(r.first))).child(p.acts(id.clone(), known.named().clone(), &ui.popups, &act)).into_any_element(),
    ]).num(SM).group(id).on_mouse_down(MouseButton::Right, move |e: &MouseDownEvent, w, cx| { cx.stop_propagation(); menu_at(&k, menu(), e.position, &u, w, cx) }).into_any_element()
}
/// Its tab: a click shows only that one's.
fn in_tab(ui: &Ui, l: &Sale) -> AnyElement {
    let (name, by) = (SharedString::from(tab_of(l).to_string()), by_tab(l));
    if name.is_empty() { return div().text_color(DIM).child("—").into_any_element() }
    let says = format!("{name}{}\nClick to show only this tab", if by { "\nThe price comes from the tab's name, not from the item" } else { "" });
    let to = name.to_string();
    div().id("tab").flex().items_center().gap(px(4.)).size_full().min_w_0().body(SM).text_color(DIM).cursor_pointer().hover(|s| s.text_color(GOLD_HI)).children(by.then(|| icon('\u{f02b}', px(9.)).flex_none().text_color(WARN)))
        .child(div().min_w_0().truncate().child(name)).tooltip(tip(says)).on_click(ui.click(move |v, _, _| { v.up.tab = if v.up.tab.as_ref() == Some(&to) { None } else { Some(to.clone()) }; v.up.table.top() })).into_any_element()
}
/// Where your price ranks, and what finds out: a price check by its mods, or a search by its name.
fn cheapest(ui: &Ui, l: &Sale, group: &SharedString) -> AnyElement {
    let cell = || div().relative().flex().items_center().justify_end().size_full().min_w_0();
    if ui.s.checking.contains(&l.id) { return cell().text_color(DIM).child("Checking…").into_any_element() }
    let (check, failed, by_name) = (ui.s.cheapest.check(l), ui.s.check_errors.get(&l.id), can_check(l));
    let price = |c: f64| asks(ui, c);
    let title = check.map(|c| check_title(c, l, ui.poe2, ui.now, price));
    let ink = check.map(|c| if c.cheaper > 0 { DOWN } else { UP });
    let look = |b: Stateful<gpui::Div>| b.h(px(18.)).px(px(6.)).when_some(ink, |d, c| d.text_color(c)).map(|d| match check { Some(c) => d.child(window_price(&check_text(c, l.stack, price), 12., ui.poe2)), None => d });
    let ask = { let id = l.id.clone(); move || ui.tells({ let id = id.clone(); move || Do::Check(id.clone()) }) };
    if can_reprice(l) {
        let (text, id) = (text_of(l), l.id.clone());
        let opens = ui.does(move |v, at: gpui::Point<gpui::Pixels>, w, cx| if !item::check(&text, Some(&id), at, w, cx) {
            cx.emit(Say::Note(if v.at.poe2 { "Can't price check this one by name: price check it from your stash in game" } else { "Can't price check this one by name: Ctrl+D it at Faustus in game" }.into(), None))
        });
        let says = title.map_or("Price check this listing with its own mods: tune the filters, then set a new price at the foot".into(), |t| format!("{t}\nClick to price check it again"));
        let bolt = by_name.then(|| {
            let says = failed.map_or("Quick rank: one trade search by name, instant buyout only. It ignores the rolls".into(), |e| format!("Quick rank failed: {e}. Click to try again"));
            div().placed("quick-rank").flex_none().px(px(6.)).py(px(2.)).text_color(if failed.is_some() { DOWN } else { DIM }).cursor_pointer().hover(|s| s.text_color(GOLD)).when(failed.is_none(), |d| d.invisible().group_hover(group.clone(), |s| s.visible()))
                .child(icon('\u{f0e7}', XS)).tooltip(tip(says)).on_click(ask())
        });
        return cell().children(bolt).child(look(ghost("price-check")).flex_none().when(check.is_none(), |d| d.child("Price check")).tooltip(tip(says)).on_click(move |e, w, cx| { cx.stop_propagation(); opens(e.position(), w, cx) })).into_any_element();
    }
    if !by_name { return cell().id("no-check").text_color(DIM).child("—").tooltip(tip(if ui.poe2 { "No mods to price check it by: price check it in game" } else { "Rare gear read before its mods were kept: Refresh, or price check it in game" })).into_any_element() }
    let says = title.or_else(|| failed.map(|e| format!("Check failed: {e}. Click to try again"))).unwrap_or_else(|| "One trade search: where your price ranks among other instant buyout listings of it".into());
    cell().child(look(ghost("check")).flex_none().when(check.is_none(), |d| if failed.is_some() { d.text_color(DOWN).child("Retry") } else { d.child("Check") }).tooltip(tip(says)).on_click(ask())).into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::prelude::v1::test;
    #[test]
    fn a_price_under_one_is_not_rounded_up_to_one() {
        let ex = |c: f64| asks_text(c, Some(60.), Some(0.2));
        assert_eq!([ex(0.182), ex(0.08), ex(0.01), ex(2.6), ex(60.), ex(700.)], ["0.9 ex", "0.4 ex", "0.05 ex", "13 ex", "1.0 div", "12 div"]);
        assert_eq!([asks_text(0.3, Some(200.), None), asks_text(14.4, Some(200.), None)], ["0.3c", "14c"]);
        assert_eq!([versus_text(Some(0.4)), versus_text(Some(14.4)), versus_text(Some(0.01)), versus_text(None)], ["+40%", "15×", "at market", "—"]);
    }
}
