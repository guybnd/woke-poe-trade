//! Your sales: the line one stands on wherever it's listed, and the Sales view.
use super::NetWorthWindow;
use super::bits::*;
use super::parts::{cue, foot, progress, read_age};
use crate::away::Away;
use crate::feature::Do;
use crate::item::is_unique;
use crate::kinds;
use crate::line_marks;
use crate::listed::LineOut;
use crate::sale::{self, Column, Kind, Range, Sale};
use gpui::{AnyElement, App, Context, Entity, KeyDownEvent, MouseButton, MouseDownEvent, Rgba, SharedString, Stateful, Window, div, prelude::*, px, relative};
use std::rc::Rc;
use woke_net::prices::units::format_amount;
use woke_net::table::pob::pob_text;
use woke_net::table::tip::tip_item;
use woke_ui::parts::choose::segmented;
use woke_ui::parts::item::{self, Named, Whole};
use woke_ui::parts::look::*;
use woke_ui::parts::popup::{Entry, item as line};
use woke_ui::parts::profit::{Ask, Profit};
use woke_ui::parts::reach::{ByKey as _, hold};
use woke_ui::parts::search::search;
use woke_ui::parts::states::{chip_button, empty_with, no_match, sign};
use woke_ui::parts::table::{Col, Line, Rows, Sort, Table, key_line, stepped, time_key};
use woke_ui::parts::{On, on};
use woke_ui::places::{Placed as _, word};
use woke_ui::text_input::{Field, FieldEvent};
use woke_ui::widgets::{button, tip};

/// What a sale's tooltip and menu go by. Gear came with its own mods; the rest is known by its name.
#[derive(Clone)]
pub enum Known { Name(Named), /** With what its menu goes by. */ Own(Whole, Named) }
impl Known {
    pub fn of(s: &Sale, poe2: bool) -> Known {
        let line = if s.name.is_empty() { &s.type_line } else { &s.name };
        let level = kinds::gift_level(&s.item(), poe2).map(|l| format!("Level {l}+"));
        let by_name = match s.frame {
            f if is_unique(f) => named(line, f, level.as_ref()),
            // The own name of a rare or a magic one finds nothing: its base, whose price isn't its own.
            1 | 2 => named(if s.base_type.is_empty() { &s.type_line } else { &s.base_type }, 0, None).unpriced(),
            0 if !s.name.is_empty() => named(&s.type_line, 0, None),
            // A gem's price hangs on its level and quality. They are all there is to say of one that no data knows.
            4 => {
                let some = |n: Option<f64>| n.filter(|n| *n != 0.).map(format_amount);
                let says: Vec<String> = [some(s.gem_level).map(|l| format!("Level: {l}")), some(s.quality).map(|q| format!("Quality: +{q}%"))].into_iter().flatten().collect();
                let gem = named(&s.type_line, 4, None).unpriced();
                if says.is_empty() { gem } else { gem.instead(says.join("\n")) }
            }
            f => named(&s.type_line, f, level.as_ref()),
        };
        let by_name = by_name.count(s.stack);
        match &s.tip {
            Some(t) => Known::Own(Whole { named: named(line, s.frame, level.as_ref()), text: text_of(s).into(), item: t.clone() }, by_name),
            None => Known::Name(by_name),
        }
    }
    pub fn tipped(&self, d: Stateful<gpui::Div>) -> Stateful<gpui::Div> { match self { Known::Name(n) => item::tipped(d, n.clone()), Known::Own(o, _) => item::whole_tip(d, o.clone()) } }
    /// So many of it.
    pub fn count(self, n: f64) -> Known { match self { Known::Name(of) => Known::Name(of.count(n)), own => own } }
    /// What its menu goes by.
    pub fn named(&self) -> &Named { match self { Known::Name(n) | Known::Own(_, n) => n } }
}
/// The item as the game copies it, as far as the trade site says: a price check reads it.
pub fn text_of(s: &Sale) -> String {
    if let Some(t) = s.tip.as_ref().and_then(|t| tip_item(t)) { return pob_text(&t) }
    let some = |n: Option<f64>| n.filter(|n| *n != 0.).map(format_amount);
    let unid = |w: &str| if s.corrupted { format!("{w}\n--------\nCorrupted") } else { w.to_string() };
    match s.frame {
        4 => format!("Item Class: Skill Gems\nRarity: Gem\n{}\n--------\nLevel: {}{}", s.type_line, some(s.gem_level).unwrap_or_else(|| "1".into()), unid(&some(s.quality).map_or(String::new(), |q| format!("\nQuality: +{q}% (augmented)")))),
        5 => format!("Item Class: Stackable Currency\nRarity: Currency\n{}", s.type_line),
        6 => format!("Item Class: Divination Cards\nRarity: Divination Card\n{}", s.type_line),
        f if is_unique(f) => format!("Item Class: Unknown\nRarity: Unique\n{}\n{}", s.name, unid(&s.base_type)),
        _ => format!("Item Class: Unknown\nRarity: Normal\n{}{}", unid(&s.type_line), some(s.map_tier).map_or(String::new(), |t| format!("\n--------\nMap Tier: {t}"))),
    }
}
/// What it sold for: in the unit shown, or as it was sold where poe.ninja has no price for that.
pub fn price_text(ui: &Ui, s: &Sale) -> (String, Option<f64>) {
    match ui.s.rates.chaos(&s.price) { Some(c) => (ui.money.text(c), Some(c)), None => (format!("{} {}", format_amount(s.price.amount), sale::unit(&s.price.currency, ui.poe2)), None) }
}
pub fn price(ui: &Ui, s: &Sale, size: f32) -> gpui::Div {
    let (text, chaos) = price_text(ui, s);
    if chaos.is_some() { ui.with_coin(text, size) } else { div().flex_none().whitespace_nowrap().child(text) }
}
/// Against poe.ninja's price now. `i`: its place in the sales.
pub fn versus(ui: &Ui, i: usize, s: &Sale) -> Option<f64> { sale::versus(ui.s.rates.chaos(&s.price), ui.s.asks.get(i).copied().flatten(), s.stack) }
pub fn versus_ink(v: Option<f64>) -> Rgba { match v { Some(v) if v.abs() >= 0.03 => if v < 0. { DOWN } else { UP }, _ => DIM } }
pub fn title(ui: &Ui, i: usize, s: &Sale) -> String {
    let v = sale::versus_words(versus(ui, i, s));
    format!("{} sold for {} {} · {}{}", s.label(), format_amount(s.price.amount), sale::unit(&s.price.currency, ui.poe2), line_marks::when(s.at, ui.now), if v.is_empty() { v } else { format!(" · {v} against poe.ninja now") })
}
pub fn profit(out: bool) -> Profit { Profit { edits: false, ..Profit::priced(out, false) } }
pub fn is_out(ui: &Ui, s: &Sale) -> bool { ui.s.out.sale.contains(&s.id) }
pub fn act(ui: &Ui, s: &Sale) -> On<Ask> {
    let (f, id, name) = (ui.feature.clone(), s.id.clone(), s.label());
    on(move |a: Ask, _: &mut Window, _: &mut App| if let Ask::Out(out) = a { if out { woke_ui::tips::retire("line-item-clicks") } f.act(Do::LeaveOut { listed: false, id: id.clone(), name: name.clone(), out }) })
}
/// Opens an item's menu with a sale's own lines under it.
pub fn menu_at(known: &Known, more: Vec<Entry>, at: gpui::Point<gpui::Pixels>, ui: &Ui, w: &mut Window, cx: &mut App) { item::menu(known.named(), more, at, &ui.popups, w, cx) }

/// One sale, as wide as its parent. `lead`: before its name. `beside`: after it. `end`: at the right.
pub struct SaleLine<'a> { pub id: SharedString, pub at: usize, pub sale: &'a Sale, pub lead: &'static str, pub beside: Option<AnyElement>, pub end: Option<String> }
pub fn sale_line(ui: &Ui, l: SaleLine, w: &mut Window, cx: &mut App) -> AnyElement {
    let (s, out, known) = (l.sale, is_out(ui, l.sale), Known::of(l.sale, ui.poe2));
    let (p, act) = (profit(out), act(ui, s));
    let held = hold(SharedString::from(format!("{}-keys", l.id)), w, cx);
    let text = SharedString::from(format!("{}{}", l.lead, s.label()));
    let more = { let (act, f) = (act.clone(), ui.feature.clone()); move || { let (mut all, f) = (p.menu(&act), f.clone()); all.push(line("Open in Sales", on(move |(), _: &mut Window, _: &mut App| f.act(super::View::Sales.save(false)))).sign('\u{f543}').into()); all } };
    let (right, u, keys, k) = (more, ui.clone(), act.clone(), known.clone());
    let name = known.tipped(div().placed("name").min_w_0().truncate().when(out, |d| d.line_through().text_color(DIM))).children(word(|| text.clone())).child(text);
    div().placed(l.id.clone()).group(l.id.clone()).relative().flex().flex_none().items_center().gap(px(6.)).min_h(px(20.)).num(SM).hover(|s| s.bg(ACCENT_SOFT)).reach().track_focus(&held)
        .on_key_down(move |e: &KeyDownEvent, w, cx| if held.is_focused(w) && !e.keystroke.modifiers.modified() && let Some(a) = p.key(&e.keystroke.key) { cx.stop_propagation(); keys(a, w, cx) })
        .on_mouse_down(MouseButton::Right, move |e: &MouseDownEvent, w, cx| { cx.stop_propagation(); menu_at(&k, right(), e.position, &u, w, cx) })
        .child(div().when(out, |d| d.opacity(0.5)).child(art(&s.icon, 16.)))
        .child(div().relative().flex().flex_1().min_w_0().items_center().gap(px(6.)).child(name).children(p.tag()).children(l.beside.filter(|_| !out)).child(p.acts(l.id, known.named().clone(), &ui.popups, &act)))
        .child(div().id("price").flex().flex_none().items_center().gap(px(4.)).text_color(GOLD).child(price(ui, s, 13.).when(out, |d| d.line_through().text_color(DIM))).children(l.end.map(|e| format!("· {e}"))).tooltip(tip(title(ui, l.at, s))))
        .into_any_element()
}

// ---- the Sales view ----

/// What the list is made from; the minute, so that Today turns over at midnight.
type SoldKey = (Same<Away<Sale>>, Same<sale::Rates>, Same<Vec<Option<f64>>>, Same<LineOut>, Range, (Option<Kind>, String, bool), sale::Sort, i64);
/// The sales of a range. Rows are places in `sales.list`.
pub struct Cut { pub sum: sale::Totals, pub out: usize, pub kinds: Vec<(sale::KindRow, String, String)>, pub rows: Vec<usize> }
pub struct SoldList { pub table: Table, pub find: Entity<Field>, kind: Option<Kind>, changed: bool, cut: Memo<SoldKey, Cut> }
impl SoldList {
    pub fn new(w: &mut Window, cx: &mut Context<NetWorthWindow>) -> SoldList {
        let find = cx.new(|cx| Field::new("Filter sales", w, cx));
        cx.subscribe(&find, |v, _, e: &FieldEvent, cx| { if matches!(e, FieldEvent::Changed) { v.sold.table.top() } cx.notify() }).detach();
        SoldList { table: Table::new(), find, kind: None, changed: false, cut: Memo::default() }
    }
    fn cut(&self, ui: &Ui, query: &str) -> Rc<Cut> {
        let (s, range, sort) = (&ui.s, range(ui), sale::Sort::read(&ui.s.set["salesSort"]));
        let list = s.sales.list.clone();
        self.cut.get((Same(list.clone()), Same(s.rates.clone()), Same(s.asks.clone()), Same(s.out.clone()), range, (self.kind, query.into(), self.changed), sort, ui.now / 60_000), || {
            let all: Vec<usize> = (0..list.len()).filter(|i| range.keeps(list[*i].at, ui.now)).collect();
            let counted: Vec<usize> = all.iter().copied().filter(|i| !is_out(ui, &list[*i])).collect();
            let of: Vec<&Sale> = counted.iter().map(|i| &list[*i]).collect();
            let kinds = sale::by_kind(&of, &s.rates).into_iter().map(|k| {
                let (label, unit) = (k.kind.label(), ui.money.unit());
                let mut says = vec![format!("{label}: {} {unit} from {}", ui.money.text(k.sum.chaos), crate::words::many(k.sum.count, "sale", "sales"))];
                let priced = k.sum.count - k.sum.unpriced;
                if priced > 0 { says.push(format!("Average {} {unit}", ui.money.text(k.sum.chaos / priced as f64))) }
                if let Some(b) = k.best { says.push(format!("Best: {} {} {unit}", of[b].label(), ui.money.text(k.best_chaos))) }
                let vs: Vec<f64> = counted.iter().filter(|i| list[**i].kind() == k.kind).filter_map(|i| versus(ui, *i, &list[*i])).collect();
                if !vs.is_empty() { says.push(format!("Against poe.ninja: {} on average", sale::versus_words(Some(vs.iter().sum::<f64>() / vs.len() as f64)))) }
                let icon = k.best.map_or(String::new(), |b| of[b].icon.clone());
                (k, icon, says.join("\n"))
            }).collect();
            let words: Vec<String> = query.to_lowercase().split_whitespace().map(String::from).collect();
            let mut rows: Vec<&Sale> = all.iter().map(|i| &list[*i]).filter(|x| self.kind.is_none_or(|k| x.kind() == k) && (!self.changed || is_out(ui, x)) && { let n = format!("{} {}", x.name, x.type_line).to_lowercase(); words.iter().all(|w| n.contains(w)) }).collect();
            let place = |x: &Sale| (std::ptr::from_ref(x) as usize - list.as_ptr() as usize) / size_of::<Sale>();
            sort.order(&mut rows, &s.rates, |x| versus(ui, place(x), x));
            Cut { sum: sale::Totals::of(of.iter().copied(), &s.rates), out: all.len() - counted.len(), kinds, rows: rows.into_iter().map(place).collect() }
        })
    }
}
fn range(ui: &Ui) -> Range { ui.s.set["salesRange"].as_str().and_then(Range::read).unwrap_or_default() }
/// Shift with an arrow: the time window beside it. Enter and Delete work on the picked sale.
pub fn key(v: &mut NetWorthWindow, e: &KeyDownEvent, w: &mut Window, cx: &mut Context<NetWorthWindow>) -> bool {
    let Some(ui) = v.ui(cx) else { return false };
    if let Some(by) = time_key(e, w) { if let Some(r) = stepped(range(&ui), &Range::ALL, by) { v.sold.table.top(); ui.set("salesRange", r.id()) } return true }
    if v.sold.table.key(e, w, cx) { return true }
    let cut = v.sold.cut(&ui, v.sold.find.read(cx).text());
    let Some(s) = v.sold.table.picked().and_then(|i| ui.s.sales.list.get(*cut.rows.get(i)?)) else { return false };
    let Some(a) = profit(is_out(&ui, s)).key(&e.keystroke.key) else { return false };
    act(&ui, s)(a, w, cx);
    true
}
/// PoE 2's switch between divines and exalts: chaos until poe.ninja's rate for those is in.
pub fn unit_switch(ui: &Ui, says: &'static str) -> Option<AnyElement> {
    if !ui.poe2 { return None }
    let (f, small) = (ui.clone(), if ui.s.unit.exalt.is_some() { "ex" } else { "chaos" });
    Some(div().id("unit").tooltip(tip(says)).child(segmented("sales-unit", ui.s.set["salesUnit"] != "c", &[(true, "div", None, GOLD_HI), (false, small, None, GOLD_HI)], on(move |d: bool, _: &mut Window, _: &mut App| f.set("salesUnit", if d { "d" } else { "c" })))).into_any_element())
}
pub fn draw(v: &mut NetWorthWindow, ui: &Ui, w: &mut Window, cx: &mut Context<NetWorthWindow>) -> Vec<AnyElement> {
    let s = ui.s.clone();
    let cue = cue("cue-sales", '\u{f543}', "Last 100 sales", "pathofexile.com sends your last 100 sales; older ones stay here once read", None);
    let foot = foot(vec![cue.into_any_element()], read_age(ui, "Sales", s.sales.read_at, s.sales.reading)).into_any_element();
    if s.sales.list.is_empty() {
        return vec![if s.sales.reading { progress("Reading your sales", None, None, false) } else {
            empty_with(Some(sign('\u{f51e}')), "No sales read yet", vec![button("read-now").gap(px(5.)).child(icon('\u{f2f1}', XS)).child("Read now").on_click(ui.tells(|| Do::ReadSales)).into_any_element()])
        }.into_any_element(), div().flex_1().into_any_element(), foot]
    }
    let query = v.sold.find.read(cx).text().to_string();
    let mut cut = v.sold.cut(ui, &query);
    // A chip with nothing left in it is off.
    let (gone, none) = (v.sold.kind.is_some_and(|k| !cut.kinds.iter().any(|x| x.0.kind == k)), v.sold.changed && cut.out == 0);
    if gone { v.sold.kind = None }
    if none { v.sold.changed = false }
    if gone || none { cut = v.sold.cut(ui, &query) }
    let (range, sort, f) = (range(ui), sale::Sort::read(&s.set["salesSort"]), ui.clone());
    let top = v.sold.table.clone();
    let names = [(Range::Today, "Today", None, GOLD_HI), (Range::Week, "7d", None, GOLD_HI), (Range::Month, "30d", None, GOLD_HI), (Range::League, "League", None, GOLD_HI)];
    let mut said = crate::words::many(cut.sum.count, "sale", "sales");
    if cut.sum.unpriced > 0 { said += &format!(" · {} in a currency without a price", cut.sum.unpriced) }
    if cut.out > 0 { said += &format!(" · {} left out", cut.out) }
    let mut all = vec![div().flex().flex_none().flex_wrap().items_center().gap_x(px(12.)).gap_y(px(4.)).px(px(PAD)).py(px(6.)).border_b_1().border_color(LINE)
        .child(div().placed("sales-total").num(px(20.)).text_color(GOLD).child(ui.sum(cut.sum.chaos, 18.)).tooltip(tip(ui.money.raw(cut.sum.chaos)))).child(div().num(XS).text_color(DIM).child(said)).child(div().flex_1())
        .child(div().id("range").tooltip(tip("Which sales to count")).child(segmented("sales-range", range, &names, on(move |r: Range, _: &mut Window, _: &mut App| { top.top(); f.set("salesRange", r.id()) }))))
        .children(unit_switch(ui, "Show sales in divines or exalts")).into_any_element()];

    let pick = |k: Option<Kind>| ui.click(move |v, _, _| { v.sold.kind = k; v.sold.table.top() });
    all.push(if cut.kinds.is_empty() { div().flex_none().px(px(PAD)).py(px(8.)).border_b_1().border_color(LINE).num(XS).text_color(DIM).child("No sales in this range.").into_any_element() } else {
        div().flex().flex_none().flex_col().px(px(PAD)).py(px(4.)).border_b_1().border_color(LINE).children(cut.kinds.iter().map(|(k, icon, says)| {
            let lit = v.sold.kind == Some(k.kind);
            div().placed(SharedString::from(format!("kind {}", k.kind.id()))).relative().flex().items_center().gap(px(8.)).px(px(4.)).py(px(2.)).num(SM).text_color(FG).rounded(px(2.)).cursor_pointer().reach().hover(|s| s.bg(PANEL_2))
                .when(lit, |d| d.bg(PANEL_3).child(div().absolute().left_0().top_0().bottom_0().w(px(2.)).bg(GOLD)))
                .child(div().flex().flex_none().items_center().gap(px(4.)).w(px(136.)).min_w_0().child(art(icon, 16.)).child(div().min_w_0().truncate().child(k.kind.label())))
                .child(div().flex_1().min_w_0().child(div().h(px(8.)).min_w(px(2.)).w(relative((k.share as f32).max(0.02))).bg(gpui::linear_gradient(90., gpui::linear_color_stop(Rgba { a: 0.5, ..GOLD }, 0.), gpui::linear_color_stop(GOLD, 1.)))))
                .child(div().flex().flex_none().justify_end().w(px(74.)).text_color(GOLD).child(ui.sum(k.sum.chaos, 13.)))
                .child(div().flex().flex_none().justify_end().w(px(30.)).text_color(DIM).child(k.sum.count.to_string()))
                .tooltip(tip(says.clone())).on_click(pick(if lit { None } else { Some(k.kind) }))
        })).into_any_element()
    });

    let changed = v.sold.changed;
    all.push(div().flex().flex_none().flex_wrap().items_center().gap(px(4.)).px(px(PAD)).py(px(6.)).border_b_1().border_color(LINE).child(search(&v.sold.find, 200., w, cx))
        .children(v.sold.kind.map(|k| chip_button("sales-kind", true).child(format!("{} ×", k.label())).tooltip(tip(format!("Only {}. Click to show every type", k.label()))).on_click(pick(None))))
        .children((cut.out > 0 || changed).then(|| chip_button("sales-changed", changed).child(format!("Changed {}", cut.out)).tooltip(tip("Only the sales you left out of the totals")).on_click(ui.click(|v, _, _| { v.sold.changed = !v.sold.changed; v.sold.table.top() })))).into_any_element());

    let coin = { let ui = ui.clone(); move || div().flex_none().child(ui.coin(13.)).into_any_element() };
    let cols = [Col::new("item", "Item").up_first().part(2.1).title("Sort by item name"), Col::new("price", "Price").right().title("Sort by price, compared by chaos value"), Col::new("value", "Sold for").wide(86.).right().title("Sort by what it sold for").beside(coin),
        Col::new("market", "vs ninja").wide(74.).right().title("Sort by price against poe.ninja's price for it now"), Col::new("when", "When").wide(92.).right().title("Sort by when it sold")];
    let f = ui.clone();
    let top = v.sold.table.clone();
    let now = Sort { by: sort.by.id(), down: !sort.up };
    all.push(v.sold.table.heads(&cols, now, on(move |to: Sort, _: &mut Window, _: &mut App| if let Some(by) = Column::ALL.into_iter().find(|c| c.id() == to.by) { top.top(); f.set("salesSort", sale::Sort { by, up: !to.down }.saved()) })).into_any_element());
    if cut.rows.is_empty() {
        let find = v.sold.find.clone();
        all.push(if query.trim().is_empty() { div().px(px(PAD)).py(px(8.)).num(SM).text_color(DIM).child("No sales of this type here.") } else { no_match(&query, None, on(move |(), _: &mut Window, cx: &mut App| find.update(cx, |f, cx| f.set("", cx)))) }.into_any_element());
    } else {
        let (ui, c) = (ui.clone(), cut.clone());
        let make = move |line: &Line, _: &mut Window, _: &mut App| { let i = c.rows[line.i]; row(&ui, line, i, &ui.s.sales.list[i]) };
        all.push(div().flex().flex_col().flex_auto().flex_shrink(1000.).min_h(px(170.)).child(v.sold.table.rows("sales", &cols, Rows::new(cut.rows.len(), make), w, cx)).into_any_element());
        all.push(div().flex_none().child(key_line(true)).into_any_element());
    }
    all.push(foot);
    all
}
fn row(ui: &Ui, line: &Line, i: usize, s: &Sale) -> AnyElement {
    let (out, known, id) = (is_out(ui, s), Known::of(s, ui.poe2), SharedString::from(format!("sale {}", s.id)));
    let (p, act, v) = (profit(out), act(ui, s), versus(ui, i, s));
    let text = SharedString::from(s.label());
    let name = known.tipped(div().id("name").flex().flex_1().min_w_0().h_full().items_center().gap(px(6.)).child(div().when(out, |d| d.opacity(0.5)).child(art(&s.icon, 18.))).child(div().min_w_0().truncate().text_color(if out { DIM } else { ink_of(s.frame) }).when(out, |d| d.line_through()).children(word(|| text.clone())).child(text)));
    let worth = ui.s.rates.chaos(&s.price).map_or("—".into(), |c| ui.money.text(c));
    let against = sale::versus_words(v);
    let (u, k) = (ui.clone(), known.clone());
    let menu = { let act = act.clone(); move || p.menu(&act) };
    line.cells([
        div().flex().items_center().gap(px(6.)).size_full().min_w_0().child(name).children(p.tag()).into_any_element(),
        div().truncate().text_color(DIM).child(format!("{} {}", format_amount(s.price.amount), sale::unit(&s.price.currency, ui.poe2))).into_any_element(),
        div().text_color(if out { DIM } else { GOLD }).when(out, |d| d.line_through()).child(worth).into_any_element(),
        div().text_color(versus_ink(v)).whitespace_nowrap().child(if against.is_empty() { "—".into() } else { against }).into_any_element(),
        div().id("when").relative().flex().items_center().justify_end().size_full().text_color(DIM).whitespace_nowrap().child(line_marks::day_or_time(s.at, ui.now)).tooltip(tip(full_time(s.at))).child(p.acts(id.clone(), known.named().clone(), &ui.popups, &act)).into_any_element(),
    ]).num(SM).group(id).on_mouse_down(MouseButton::Right, move |e: &MouseDownEvent, w, cx| { cx.stop_propagation(); menu_at(&k, menu(), e.position, &u, w, cx) }).into_any_element()
}
/// "25 Dec 2026 19:04": the moment in full, for a hover.
pub fn full_time(at: i64) -> String { let (y, m, d) = woke_clock::local_date(at); format!("{d} {} {y} {}", crate::ledger::MONTHS[m as usize - 1], crate::ledger::clock(at)) }

#[cfg(test)]
mod tests {
    use super::*;
    use std::prelude::v1::test;
    fn sold(name: &str, of: &str, frame: i64) -> Sale { Sale { name: name.into(), type_line: of.into(), base_type: of.into(), frame, stack: 1., ..Sale::default() } }
    /// What it goes by, and whether its menu says a price.
    fn menu(s: &Sale, poe2: bool) -> (String, bool) { let k = Known::of(s, poe2); (k.named().name.to_string(), !k.named().unpriced) }
    #[test]
    fn what_a_sale_goes_by() {
        for (poe2, ring) in [(false, "Breach Ring"), (true, "Sapphire Ring")] {
            assert_eq!(menu(&sold("Grim Loop", ring, 2), poe2), (ring.into(), false), "a rare isn't worth what its base is");
            assert_eq!(menu(&Sale { type_line: format!("Shining {ring} of Ease"), ..sold("", ring, 1) }, poe2), (ring.into(), false));
            let own = Sale { tip: Some(serde_json::json!({ "name": "Grim Loop", "baseType": ring }).into()), ..sold("Grim Loop", ring, 2) };
            assert_eq!(menu(&own, poe2), (ring.into(), false));
            assert!(matches!(Known::of(&own, poe2), Known::Own(o, _) if o.named.name == "Grim Loop"), "its tooltip is its own");
            assert_eq!(menu(&sold("", "Divine Orb", 5), poe2), ("Divine Orb".into(), true));
            assert_eq!(menu(&sold("Headhunter", "Belt", 3), poe2), ("Headhunter".into(), true));
        }
    }
    #[test]
    fn a_gem_says_its_level_and_quality() {
        let says = |level, quality, poe2| { let k = Known::of(&Sale { gem_level: level, quality, ..sold("", "Fireball", 4) }, poe2); assert!(k.named().unpriced); k.named().instead.clone().map(|t| t.to_string()) };
        for poe2 in [false, true] {
            assert_eq!(says(Some(20.), Some(23.), poe2).as_deref(), Some("Level: 20\nQuality: +23%"));
            assert_eq!(says(Some(3.), Some(0.), poe2).as_deref(), Some("Level: 3"));
            assert_eq!(says(None, None, poe2), None);
        }
    }
    #[test]
    fn a_wombgift_goes_by_its_level() {
        let of = |tip: Option<serde_json::Value>, poe2| Known::of(&Sale { ilvl: Some(83.), tip: tip.map(Into::into), ..sold("", "Provisioning Wombgift", 0) }, poe2);
        let read = kinds::gift_level(&Sale { ilvl: Some(83.), ..sold("", "Provisioning Wombgift", 0) }.item(), false).map(|l| format!("Level {l}+"));
        assert!(read.is_some());
        assert_eq!(of(None, false).named().variant.as_deref(), read.as_deref());
        assert!(matches!(of(Some(serde_json::json!({})), false), Known::Own(o, _) if o.named.variant.as_deref() == read.as_deref()), "one with its own item data too");
        assert_eq!(of(None, true).named().variant, None);
    }
    #[test]
    fn a_moment_in_full() {
        let at = woke_clock::local_ms(2026, 12, 25, 19, 4, 0);
        assert_eq!(full_time(at), "25 Dec 2026 19:04");
    }
}
