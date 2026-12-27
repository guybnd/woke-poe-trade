//! What a priced page has beside its rows: the words after a row's name, a
//! unique base's tooltip, PoE 2's exceptional uniques and the unique jewels
//! under the Jewels page (CurrencyTab, base-tip.ts, ExceptionalUniques, JewelsTab).
use woke_ui::places::Placed as _;
use super::PageCx;
use crate::edit;
use crate::facts::RowFacts;
use crate::look::*;
use crate::model::Filter;
use crate::names;
use crate::parts::bits::{STEP_CSS, icon_button, info};
use crate::parts::item::{frame_of, name_tip, picture, price_note};
use crate::parts::number::lined;
use crate::parts::on;
use crate::parts::section::{card, header};
use crate::price::Rates;
use gpui::{AnyElement, AnyView, App, Entity, SharedString, Window, div, prelude::*, px};
use woke_loot::cats::Kind;
use woke_loot::currency::{Currency, EXCEPTIONAL, Eff, ItemEdit, STEP_NAMES};
use woke_loot::rows::{Row, UNIQUE_CLS};
use woke_loot::{Str, js};
use woke_panel::item_tip::words_tip;
use woke_ui::parts::item::{self, Named, OnBase};
use woke_ui::widgets::tip;

// ---- the words after a row's name ----

#[derive(Debug, Clone, PartialEq)]
pub struct Note { pub text: String, pub tip: String, pub ink: Ink }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ink { Unique, Corrupted, Edited }

pub fn notes(it: &Row, r: &RowFacts, eff: &Eff, rates: &Rates) -> Vec<Note> {
    let mut out = vec![];
    let mut say = |ink, text: String, tip: String| out.push(Note { text, tip, ink });
    if names::gem_corrupted(&it.name, it.cat) { say(Ink::Corrupted, "Corrupted".into(), "Corrupted: this price is for a corrupted gem of this level and quality".into()) }
    let of = it.of.unwrap_or(0);
    if let Some(top) = &it.top {
        let (more, tip) = if of > 1 { (format!(" +{}", of - 1), format!("The most valuable of {of} uniques that drop on it")) } else { (String::new(), "The unique that drops on it".into()) };
        say(Ink::Unique, format!(" · {top}{more}"), tip);
    }
    if let Some(p) = &it.pool {
        if of > 1 { say(Ink::Unique, format!(" · average of {of}"), format!("Priced by an average drop: each of the {of} uniques that drop on it, counted by how often it turns up")) }
        let out: Vec<&str> = p.uniques.iter().filter(|u| u.out).map(|u| &*u.name).collect();
        if !out.is_empty() { say(Ink::Unique, format!(" · left out: {}", out.join(", ")), "You left these out of the average".into()) }
        if !p.chase.is_empty() {
            let all: Vec<String> = p.chase.iter().map(|(n, v)| if *v > 0. { format!("{n} {}", rates.text(*v, Some(n))) } else { n.to_string() }).collect();
            say(Ink::Unique, format!(" · chase: {}", all.join(", ")), "The rarest kind of unique (T0): it doesn't count in the average; the base shows in Chase uniques with its own look".into());
        }
    }
    if let Some((w, h)) = it.size.filter(|_| it.slots() > 1.) {
        let from = if rates.poe2 { it.slots().sqrt() } else { it.slots() };
        let from = if from.fract() == 0. { js::num(from).to_string() } else { format!("{from:.1}") };
        say(Ink::Unique, format!(" · {w}x{h}"), format!("Takes {} slots: it shows from {from} times Small's price", js::num(it.slots())));
    }
    if r.pinned { say(Ink::Edited, " · always".into(), String::new()) }
    let only_pin = eff.c.items.get(&it.name) == Some(&ItemEdit { supply: Some(1.), ..ItemEdit::default() });
    if let Some(b) = &r.bias { say(Ink::Edited, format!(" · bias {b}"), String::new()) } else if r.edited && !only_pin { say(Ink::Edited, " edited".into(), String::new()) }
    out
}
pub fn note_view(i: usize, n: &Note, f: &Filter) -> AnyElement {
    let ink = match n.ink { Ink::Unique => UNIQUE, Ink::Corrupted => c(0xd26b6b), Ink::Edited => ACCENT };
    let words = SharedString::from(n.tip.clone());
    div().placed(("note", i)).flex().flex_none().max_w_full().items_center().gap(px(3.)).body(XS).text_color(ink).whitespace_nowrap()
        .when(n.ink == Ink::Corrupted, |d| d.ml(px(6.)).child(picture(f, "Vaal Orb", 14.))).when(n.text.starts_with(' '), |d| d.pl(px(3.)))
        .child(div().min_w_0().truncate().child(SharedString::from(n.text.trim_start().to_string()))).when(!words.is_empty(), |d| d.tooltip(tip(words))).into_any_element()
}

// ---- a base's tooltip ----

/// Under this many chaos a unique isn't worth picking up, whatever the safety net's line is.
const TRASH_BELOW: f64 = 5.;
/// What a unique's price says next to the safety net's line.
fn grade(chaos: Option<f64>, line: f64) -> (&'static str, gpui::Rgba) {
    match chaos { None => ("", DIM), Some(v) if v >= line => ("worth it", ACCENT), Some(v) if v < TRASH_BELOW => ("trash", DOWN), _ => ("some value", DIM) }
}
/// The uniques a base's row stands for.
fn on_base(it: &Row, line: f64) -> Vec<OnBase> {
    let mut all: Vec<(Str, f64)> = it.pool.iter().flat_map(|p| p.uniques.iter().map(|u| (u.name.clone(), u.chaos)).chain(p.chase.iter().cloned())).collect();
    if all.is_empty() { all.extend(it.top.clone().map(|t| (t, it.chaos))) }
    all.sort_by(|a, b| b.1.total_cmp(&a.1));
    let mut seen = std::collections::HashSet::new();
    all.retain(|u| seen.insert(u.0.clone()));
    all.into_iter().map(|(name, v)| { let chaos = Some(v).filter(|v| *v > 0.); let (word, ink) = grade(chaos, line); OnBase { name: name.to_string().into(), chaos, word, ink } }).collect()
}
/// Its item. In PoE 1 a unique's base is the best unique on it, and all of them with their prices; in PoE 2 the base's
/// own tooltip lists them.
pub fn row_tip(filter: &Entity<Filter>, it: &Row) -> Box<dyn Fn(&mut Window, &mut App) -> AnyView> {
    if it.cls != UNIQUE_CLS { return Box::new(name_tip(filter, it.bt.as_ref().unwrap_or(&it.name).to_string(), frame_of(it), None)) }
    let base: Str = it.bt.clone().unwrap_or_else(|| it.name.strip_prefix("Foulborn ").unwrap_or(&it.name).into());
    let (filter, it) = (filter.clone(), it.clone());
    Box::new(move |w, cx| {
        let f = filter.read(cx);
        let all = if f.poe2() { vec![] } else { on_base(&it, f.cfg.safety_net.min_chaos) };
        if all.is_empty() { return name_tip(&filter, base.to_string(), "normal", None)(w, cx) }
        let of = Named { on_base: all, ..Named::new(base.to_string()) };
        item::tooltip(&of, w, cx).unwrap_or_else(|| words_tip(false, "unique", of.name.to_string(), vec![of.on_base.iter().map(|u| (u.name.to_string(), UNIQUE)).collect()])(w, cx))
    })
}

// ---- PoE 2's exceptional uniques ----

const HELP: &str = "An exceptional unique counts as the priciest unique on its base times its multiplier.\n- Exceptional: twice corrupted, a socket more than its class rolls (less when corrupted), or over 20% quality.\n- Shows at least Small up to Uber strict; at Uber plus the multiplied price decides.\n- Off sections and steps on this page don't hide it.\n- An item of two kinds gets the bigger multiplier.";
/// A kind's name and its built-in multiplier.
fn kind(id: &str) -> (&'static str, f64) {
    match id {
        "twice" => ("Twice corrupted", 50.),
        "socket" => ("Extra socket", 25.),
        "socketc" => ("Extra socket, corrupted", 12.),
        "q28" => ("Quality 28%+", 20.),
        "q25" => ("Quality 25%+", 12.),
        "q23" => ("Quality 23%+", 8.),
        _ => ("Quality 21%+", 5.),
    }
}
fn set_mult(c: &mut Currency, id: &str, to: Option<f64>) {
    c.exceptional.shift_remove(id);
    let to = to.map(|n| js::fixed(n, 2).clamp(1., 500.));
    if let Some(n) = to.filter(|n| *n != kind(id).1) { c.exceptional.insert(id.into(), n); }
}
pub fn exceptional(p: &PageCx, window: &mut Window, cx: &mut App) -> AnyElement {
    let now = p.filter.read(cx).currency().exceptional.clone();
    let cells: Vec<AnyElement> = EXCEPTIONAL.into_iter().map(|id| {
        let (name, built_in) = kind(id);
        let own = now.get(id).copied();
        let set = move |to: Option<f64>, f: Entity<Filter>, cx: &mut App| f.update(cx, |f, cx| f.edit_currency(cx, |c| set_mult(c, id, to)));
        let (a, b) = (p.filter.clone(), p.filter.clone());
        let v = own.unwrap_or(built_in);
        let box_ = lined(format!("mult-{id}"), js::num(v).to_string(), v, on(move |n, _: &mut Window, cx: &mut App| set(Some(n), a.clone(), cx)), window, cx);
        div().placed(id).flex().items_center().gap(px(3.)).whitespace_nowrap().w(px(178.)).child(div().text_color(DIM).child(name)).child(div().text_color(FAINT).child("×"))
            .child(div().placed("n").text_color(GOLD_HI).child(box_).tooltip(tip(format!("{name}: times its base's price (built-in ×{})", js::num(built_in)))))
            .when(own.is_some(), |d| d.child(icon_button("undo", '\u{f0e2}', format!("Back to ×{}", js::num(built_in))).on_click(move |_, _, cx| set(None, b.clone(), cx)))).into_any_element()
    }).collect();
    let mut cells = cells.into_iter();
    let mut rows = vec![];
    loop {
        let line: Vec<AnyElement> = cells.by_ref().take(3).collect();
        if line.is_empty() { break }
        rows.push(div().flex().gap(px(18.)).children(line));
    }
    div().flex().flex_col().flex_none().gap(px(4.)).px(px(8.)).py(px(4.)).border_1().border_color(LINE).rounded(px(2.)).bg(PANEL_2).body(SM)
        .child(div().flex().items_center().gap(px(6.)).child(div().placed("exceptional").bold().text_color(UNIQUE).child("Exceptional uniques").tooltip(tip("Exceptional uniques: price multipliers"))).child(info("exceptional-info", HELP)))
        .child(div().flex().flex_col().gap(px(4.)).children(rows)).into_any_element()
}

// ---- unique jewels, read only: the Uniques page owns them ----

/// Its place in the built rows and the step one gets.
pub fn jewels(rows: &[Row], eff: &Eff) -> Vec<(Row, u8)> {
    let mut out: Vec<(Row, u8)> = rows.iter().filter(|r| r.cls == UNIQUE_CLS && r.cat.kind() == Kind::Uniques && r.bt.as_ref().unwrap_or(&r.name).ends_with("Jewel")).map(|r| (r.clone(), if eff.c.on { eff.step_of(r, 1.) } else { 0 })).collect();
    out.sort_by(|a, b| b.0.chaos.total_cmp(&a.0.chaos).then_with(|| js::locale_cmp(&a.0.name, &b.0.name)));
    out
}
pub fn jewel_card(p: &PageCx, list: &[(Row, u8)], cx: &App) -> AnyElement {
    let f = p.filter.read(cx);
    let (rates, open) = (f.rates(), f.is_open("unique-jewels"));
    let fold = { let f = p.filter.clone(); on(move |(), _: &mut Window, cx: &mut App| f.update(cx, |f, cx| f.fold("unique-jewels", cx))) };
    let head = header("unique-jewels", open, fold).child(picture(f, "Prismatic Jewel", 18.)).child(div().body(SM).text_color(crate::parts::bits::NAME).child("Unique jewels"))
        .child(div().body(XS).text_color(DIM).child(format!("{} of {} show · set in Uniques", list.iter().filter(|x| x.1 > 0).count(), list.len())));
    let rows = list.iter().enumerate().filter(|_| open).map(|(i, (r, step))| {
        let (nav, name) = (p.nav.clone(), r.name.clone());
        let top = r.top.clone();
        div().placed(("jewel", i)).flex().items_center().gap(px(8.)).px(px(4.)).py(px(1.)).body(SM).cursor(woke_ui::cursors::ROW).rounded(px(2.)).hover(|s| s.bg(PANEL_2))
            .child(picture(f, top.as_deref().unwrap_or(&r.name), 18.))
            .child(div().placed("name").flex().flex_1().min_w_0().truncate().text_color(c(0xc9b98c)).child(top.as_ref().unwrap_or(&r.name).to_string()).children(top.as_ref().map(|_| div().text_color(FAINT).child(format!(" · {}", r.name)))).tooltip(row_tip(&p.filter, r)))
            .child(div().placed("price").flex().flex_none().justify_end().w(px(88.)).child(rates.text(r.chaos, None)).when(r.est, |d| d.child(div().text_color(FAINT).child(" est."))).tooltip(tip(price_note(f, r).unwrap_or_default())))
            .child(div().flex_none().px(px(5.)).rounded(px(2.)).body(XS).bg(STEP_CSS[*step as usize]).text_color(if *step >= 3 { c(0x140f08) } else { c(0xefe4cc) }).child(STEP_NAMES[*step as usize]))
            .child(div().placed("go").flex_none().text_color(FAINT).child(icon('\u{f061}', XS)).tooltip(tip("Open in Uniques")))
            .on_click(move |_, _, cx| nav.update(cx, |n, cx| n.open_item(Kind::Uniques, name.clone(), cx)))
    }).collect::<Vec<_>>();
    card().child(head).when(open, |d| d.child(div().flex().flex_col().px(px(8.)).pt(px(4.)).pb(px(6.)).border_t_1().border_color(LINE).children(rows))).into_any_element()
}

// ---- cards you collect ----

/// Every stack shows as at least Normal; a second click ends it.
pub fn collect(c: &mut Currency, name: &str) {
    let mut e = c.items.get(name).cloned().unwrap_or_default();
    e.min = if e.min.is_some() { None } else { Some(2) };
    edit::set_item(&mut c.items, name, Some(e));
}

#[cfg(test)]
mod tests {
    use super::*;
    use woke_loot::tuning::Game;
    #[test]
    fn a_unique_says_how_it_stands_to_the_nets_line() {
        assert_eq!([None, Some(20.), Some(19.), Some(5.), Some(4.9)].map(|v| grade(v, 20.).0), ["", "worth it", "some value", "some value", "trash"]);
        // Your line can be under what is trash.
        assert_eq!(grade(Some(3.), 2.).0, "worth it");
    }
    #[test]
    fn multipliers_leave_no_default_behind() {
        let mut c = Currency::defaults(Game::Poe2);
        set_mult(&mut c, "twice", Some(900.));
        assert_eq!(c.exceptional.get("twice"), Some(&500.));
        set_mult(&mut c, "twice", Some(50.));
        assert!(c.exceptional.is_empty());
        set_mult(&mut c, "q21", Some(5.557));
        assert_eq!(c.exceptional.get("q21"), Some(&5.56));
    }
    #[test]
    fn a_star_on_and_off() {
        let mut c = Currency::defaults(Game::Poe1);
        collect(&mut c, "The Doctor");
        assert_eq!(c.items["The Doctor"].min, Some(2));
        collect(&mut c, "The Doctor");
        assert!(c.items.is_empty());
    }
}
