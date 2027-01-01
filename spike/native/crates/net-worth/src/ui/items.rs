//! The list of what you hold, one for both games: sorted by its heads, each
//! line's price yours to change, and each left out or back in.
use super::NetWorthWindow;
use super::bits::*;
use super::sold::Known;
use crate::away::Away;
use crate::feature::Do;
use crate::ledger::{change_1d, change_7d};
use crate::poe2::Held;
use crate::prefs::Prefs;
use crate::value::{Line, Off};
use crate::words;
use gpui::{AnyElement, App, Context, Entity, Rgba, SharedString, Window, div, prelude::*, px, relative};
use std::rc::Rc;
use std::sync::Arc;
use woke_net::prices::units::format_amount;
use woke_ui::parts::item::{self, Whole};
use woke_ui::parts::look::*;
use woke_ui::parts::profit::{Ask, Profit};
use woke_ui::parts::table::{Col, Rows, Sort, Table};
use woke_ui::parts::{On, on};
use woke_ui::places::Placed as _;
use woke_ui::text_input::Field;
use woke_ui::widgets::{button, tip};

/// Smaller moves stay dim.
const MOVED: f64 = 0.02;

/// What a line is: a held item, its changes, and PoE 2's own item where it is one.
pub struct Row { pub l: Line, pub day: Option<f64>, pub week: Option<f64>, pub own: Option<(Arc<Away<Held>>, usize)> }
impl crate::away::Weigh for Row {}
impl Row {
    /// Made as the row is drawn: there can be thousands.
    fn whole(&self) -> Option<Whole> { let (all, at) = self.own.as_ref()?; match Known::of(&all.get(*at)?.sale, true) { Known::Own(o, _) => Some(o), Known::Name(_) => None } }
    pub fn of(l: &Line) -> Row {
        // Your own price doesn't move with poe.ninja's, and one that is held doesn't either.
        let g = l.graph.as_deref().filter(|_| !l.mine && l.held.is_none()).unwrap_or(&[]);
        Row { day: change_1d(g), week: change_7d(g), own: None, l: l.clone() }
    }
}

/// How a list of items stands: kept by the window for each game's view.
pub struct List { pub table: Table, pub sort: Sort }
impl Default for List { fn default() -> List { List { table: Table::new(), sort: Sort { by: "chaos", down: true } } } }

/// What an item's price box is opened with, in chaos or in the column's unit.
pub fn priced(id: impl Into<SharedString>, l: &Line, in_div: bool, keeps: bool) -> Priced {
    Priced { id: id.into(), key: l.key.to_string(), chaos: Some(l.unit).filter(|u| *u > 0. && l.off != Some(Off::Unpriced)), mine: l.mine || l.off.is_some(), div: in_div, keeps }
}
/// What the player asked of an item, wherever it stands.
pub fn acts(ui: &Ui, at: Priced, name: &str) -> On<Ask> {
    let (key, name) = (at.key.clone(), name.to_string());
    let edit = ui.does(move |v, (), w, cx| v.edit(at.clone(), w, cx));
    let (f, keep) = (ui.feature.clone(), ui.does({ let key = key.clone(); move |v: &mut NetWorthWindow, (), _, _| { v.hold.just_out.insert(key.clone()); } }));
    on(move |a: Ask, w: &mut Window, cx: &mut App| match a {
        Ask::Edit => edit((), w, cx),
        Ask::Reset => f.act(Do::Price { key: key.clone(), chaos: None }),
        // It stays where it was, dimmed.
        Ask::Out(out) => { if out { woke_ui::tips::retire("line-item-clicks"); keep((), w, cx) } f.act(Do::Ignore { key: key.clone(), name: name.clone(), on: out }) }
        Ask::Remove => {}
    })
}
pub fn profit_of(l: &Line) -> Profit { Profit::priced(l.off == Some(Off::Ignored), l.mine) }

/// Which of Each and Total are in the small unit.
pub fn units(ui: &Ui) -> [bool; 2] { let u = &ui.s.set["tableUnits"]; [&u["each"], &u["total"]].map(|v| ui.money.divine.is_none() || v == "c") }
fn shown(ui: &Ui, small: bool, chaos: f64) -> String {
    if small { words::chaos_text(ui.money.exalt.filter(|e| *e != 0.).map_or(chaos, |e| chaos / e)) } else { ui.money.text(chaos) }
}
fn with_unit(ui: &Ui, small: bool, chaos: f64) -> String { format!("{} {}", shown(ui, small, chaos), if small { ui.money.small_unit() } else { "d" }) }
/// The other unit, for a hover.
fn other(ui: &Ui, small: bool, chaos: f64) -> Option<String> { ui.money.divine.map(|_| if small { format!("{} div", ui.money.text(chaos)) } else { format!("{} {}", shown(ui, true, chaos), if ui.poe2 { "exalted" } else { "chaos" }) }) }
fn percent(c: Option<f64>) -> AnyElement {
    let ink = match c { None => DIM, Some(c) if c.abs() < MOVED => DIM, Some(c) => tone(Some(c)) };
    div().text_color(ink).child(words::percent(c)).into_any_element()
}

/// The rows in order: those with no price last, one without the value last too.
pub fn sorted(mut rows: Vec<Row>, sort: Sort, tab: impl Fn(&Line) -> String) -> Vec<Row> {
    let none = |r: &Row| r.l.off == Some(Off::Unpriced);
    match sort.by {
        "name" => rows.sort_by_cached_key(|r| r.l.name.to_lowercase()),
        "tab" => rows.sort_by_cached_key(|r| tab(&r.l).to_lowercase()),
        by => rows.sort_by(|a, b| {
            let v = |r: &Row| match by { "count" => Some(r.l.count), "unit" => Some(r.l.unit), "change" => r.day, "week" => r.week, _ => Some(r.l.chaos) };
            sort.order(v(a), v(b))
        }),
    }
    if sort.down && matches!(sort.by, "name" | "tab") { rows.reverse() }
    rows.sort_by_key(none);
    rows
}

pub struct Show<'a> {
    pub list: &'a List,
    pub rows: Rc<Away<Row>>,
    pub tabs: Rc<Vec<SharedString>>,
    /// All you own: a line's share is of it.
    pub whole: f64,
    pub week: bool,
    pub edit: Option<(SharedString, Entity<Field>, bool)>,
    /// A filter is on: with nothing left it offers to clear them.
    pub filtered: bool,
}
pub fn tab_word(l: &Line, tabs: &[SharedString]) -> String {
    let name = |t: Option<&u32>| t.and_then(|t| tabs.get(*t as usize)).map_or("?", |t| t.as_ref());
    if l.tabs.len() > 1 { format!("{} +{}", name(l.tabs.first()), l.tabs.len() - 1) } else { name(l.tabs.first()).to_string() }
}
/// The heads and the rows, filling what is left of the window.
pub fn table(ui: &Ui, s: Show, w: &mut Window, cx: &mut App) -> Vec<AnyElement> {
    let [each, total] = units(ui);
    let swap = |id: &'static str, at: usize| {
        let ui = ui.clone();
        move || {
            let now = units(&ui);
            let (this, set, small) = (now[at], ui.clone(), if ui.poe2 { "exalted" } else { "chaos" });
            let coin = div().placed(id).flex_none().child(ui.coin_of(if this { ui.money.small_unit() } else { "div" }, 13.));
            if ui.money.divine.is_none() { return coin.into_any_element() }
            coin.cursor_pointer().rounded(px(2.)).hover(|s| s.bg(ACCENT_SOFT)).tooltip(tip(if this { format!("In {small}\n[[Click]] for divines") } else { format!("In divines\n[[Click]] for {small}") })).on_click(move |_, _, cx| {
                cx.stop_propagation();
                let mut to = now;
                to[at] = !to[at];
                set.set("tableUnits", serde_json::json!({ "each": if to[0] { "c" } else { "d" }, "total": if to[1] { "c" } else { "d" } }));
            }).into_any_element()
        }
    };
    let mut cols = vec![
        Col::new("name", "Item").up_first().part(2.1), Col::new("count", "Qty").wide(50.).right(), Col::new("unit", "Each").wide(86.).right().beside(swap("unit-each", 0)),
        Col::new("chaos", "Total").wide(78.).right().beside(swap("unit-total", 1)), Col::new("change", "24h").wide(56.).right(),
    ];
    if s.week { cols.push(Col::new("week", "7d").wide(56.).right()) }
    cols.push(Col::new("tab", "Tab").up_first().right());
    let head = s.list.table.heads(&cols, s.list.sort, ui.does(|v, to: Sort, _, _| { v.items_mut().sort = to; v.items_mut().table.top() }));
    if s.rows.is_empty() {
        let all = s.filtered.then(|| button("show-all").child("Show all").on_click(ui.click(|v, _, cx| v.clear_filters(cx))));
        return vec![head.into_any_element(), div().flex().flex_1().gap(px(8.)).px(px(PAD)).py(px(8.)).body(SM).text_color(DIM).child(div().pt(px(4.)).child("Nothing matches.")).children(all).into_any_element()];
    }
    let (count, rows, week) = (s.rows.len(), s.rows, s.week);
    let make = {
        let (ui, tabs, edit, whole) = (ui.clone(), s.tabs, s.edit, s.whole);
        move |line: &woke_ui::parts::table::Line, w: &mut Window, _: &mut App| row(&ui, line, &rows[line.i], &tabs, edit.as_ref(), (each, total, week, whole), w)
    };
    vec![head.into_any_element(), s.list.table.rows("items", &cols, Rows::new(count, make), w, cx).into_any_element()]
}

fn row(ui: &Ui, line: &woke_ui::parts::table::Line, r: &Row, tabs: &Rc<Vec<SharedString>>, edit: Option<&(SharedString, Entity<Field>, bool)>, (each, total, week, whole): (bool, bool, bool, f64), _: &mut Window) -> AnyElement {
    let l = &r.l;
    let (unpriced, out) = (l.off == Some(Off::Unpriced), l.off == Some(Off::Ignored));
    let id = SharedString::from(format!("item {}", l.key));
    let p = profit_of(l);
    let act = acts(ui, priced(id.clone(), l, !each, false), &l.name);
    let price = |c: f64| with_unit(ui, each, c);
    // Its tooltip says where it is, and why its price is held.
    let place: Vec<&str> = l.tabs.iter().filter_map(|t| tabs.get(*t as usize)).map(|t| t.as_ref()).collect();
    let note = [(!place.is_empty()).then(|| format!("In {}", place.join(", "))), words::held_short(l, price)].into_iter().flatten().collect::<Vec<_>>().join(". ");
    let of = named(&l.tip, l.frame, l.variant.as_ref()).count(l.count).note(note.clone());
    let name = div().id("name").flex().flex_1().min_w_0().body(SM).items_center().gap(px(6.)).h_full().child(art(&l.icon, 20.))
        .child(div().min_w_0().truncate().text_color(if out { DIM } else { ink_of(l.frame) }).when(out, |d| d.line_through()).children(woke_ui::places::word(|| l.name.to_string())).child(SharedString::from(l.name.clone())));
    let own = r.whole();
    let name = match &own { Some(o) => item::whole_tip(name, Whole { named: o.named.clone().note(note), ..o.clone() }), None => item::tipped(name, of.clone()) };
    let worth = if unpriced { "—".to_string() } else { shown(ui, each, l.unit) };
    let says = if l.mine { Some(format!("Your price (poe.ninja: {})", l.ninja.map_or("none".into(), price))) } else if unpriced { Some("No poe.ninja price\n[[Right-click]] to set yours".into()) } else { words::held_note(l, price).or_else(|| other(ui, each, l.unit)) };
    let one = edit_box(ui, edit, &id).unwrap_or_else(|| div().flex().items_center().gap(px(4.)).when(!l.mine, |d| d.text_color(DIM))
        .children((!l.mine && l.held.is_some()).then(|| icon('\u{f28b}', px(9.)).text_color(WARN)))
        .child(p.number("price", worth, &act).when(!l.mine && !out, |d| d.text_color(DIM)).when_some(says, |d, t| d.tooltip(tip(t)))).into_any_element());
    let part = if whole > 0. { l.chaos / whole } else { 0. };
    let all: Vec<String> = [other(ui, total, l.chaos), l.off.is_none().then(|| format!("{} of your net worth", words::share_text(part)))].into_iter().flatten().collect();
    let sum = div().id("total").relative().flex().items_center().justify_end().size_full().when(out, |d| d.text_color(DIM).line_through()).child(if unpriced { "—".to_string() } else { shown(ui, total, l.chaos) })
        .when(l.off.is_none(), |d| d.child(div().absolute().right_0().bottom(px(1.)).h(px(2.)).rounded(px(1.)).w(relative((part as f32).clamp(0.02, 1.))).bg(Rgba { a: 0.7, ..GOLD })))
        .when(!unpriced && !all.is_empty(), |d| d.tooltip(tip(all.join("\n"))));
    let many = place.len() > 1;
    let tab = div().id("tab").body(SM).relative().flex().items_center().justify_end().size_full().min_w_0().child(div().truncate().text_color(DIM).child(tab_word(l, tabs)))
        .when(many, |d| d.tooltip(tip(place.join(", ")))).child(p.acts(id.clone(), of.clone(), &ui.popups, &act));
    let mut cells: Vec<AnyElement> = vec![
        div().flex().items_center().gap(px(6.)).size_full().min_w_0().child(name).children(p.tag()).into_any_element(),
        div().child(format_amount(l.count)).into_any_element(), one, sum.into_any_element(), percent(r.day),
    ];
    if week { cells.push(percent(r.week)) }
    cells.push(tab.into_any_element());
    let popups = ui.popups.clone();
    let whole = line.cells(cells).num(SM).group(id).when(unpriced, |d| d.opacity(0.55));
    match own {
        Some(o) => { let a = act.clone(); item::whole(whole, o, &popups, move || p.menu(&a)) }
        None => whole.on_mouse_down(gpui::MouseButton::Right, move |e, w, cx| { cx.stop_propagation(); item::menu(&of, p.menu(&act), e.position, &popups, w, cx) }),
    }.into_any_element()
}

/// Enter: your price for the row the arrows are on. Delete: left out, or back in.
pub fn key(v: &mut NetWorthWindow, k: &str, rows: &[Row], w: &mut Window, cx: &mut Context<NetWorthWindow>) -> bool {
    let Some(r) = v.items().table.picked().and_then(|i| rows.get(i)) else { return false };
    let Some(a) = profit_of(&r.l).key(k) else { return false };
    let ui = v.ui(cx);
    let act = ui.map(|ui| { let [each, _] = units(&ui); acts(&ui, priced(format!("item {}", r.l.key), &r.l, !each, false), &r.l.name) });
    // This window is hearing the key: it can't be changed until it has.
    if let Some(act) = act { w.defer(cx, move |w, cx| act(a, w, cx)) }
    true
}

/// One held item outside the list: what came or went, what moved in price.
pub struct Hold<'a> { pub id: SharedString, pub key: &'a str, pub icon: &'a str, pub name: &'a str, /** How many, 0 where the row isn't about that. */ pub count: f64, pub text: String, /** Its line, while it's held. */ pub held: Option<&'a Line>, /** Else one you hold under the same name. */ pub like: Option<&'a Line>, pub prefs: &'a Arc<Prefs>, pub title: String }
pub fn hold_line(ui: &Ui, h: Hold, value: impl IntoElement, edit: Option<&(SharedString, Entity<Field>, bool)>, w: &mut Window, cx: &mut App) -> AnyElement {
    let out = h.prefs.ignored.contains(h.key);
    let p = Profit::priced(out, h.held.is_some_and(|l| l.mine));
    let of = match h.held.or(h.like) { Some(l) => named(&l.tip, l.frame, l.variant.as_ref()), None => named(words::plain_name(h.name), -1, None) }.count(h.count);
    let at = match h.held { Some(l) => priced(h.id.clone(), l, false, true), None => Priced { id: h.id.clone(), key: h.key.into(), chaos: None, mine: false, div: false, keeps: true } };
    let act = acts(ui, at, h.name);
    let end = edit_box(ui, edit, &h.id).unwrap_or_else(|| p.number("price", value, &act).when(!h.title.is_empty(), |d| d.tooltip(tip(h.title.clone()))).into_any_element());
    p.row(h.id.clone(), of.clone(), &ui.popups, &act, w, cx).min_h(px(20.)).gap(px(6.)).body(SM)
        .child(div().when(out, |d| d.opacity(0.5)).child(art(h.icon, 16.)))
        .child(div().relative().flex().flex_1().min_w_0().items_center().gap(px(6.)).child(item::tipped(div().placed("name").min_w_0().truncate().when(out, |d| d.line_through().text_color(DIM)).children(woke_ui::places::word(|| h.text.clone())).child(h.text.clone()), of.clone())).children(p.tag()).child(p.acts(h.id, of, &ui.popups, &act)))
        .child(end).into_any_element()
}
