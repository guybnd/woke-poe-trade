//! What a currency with results of its own does: a corruption's outcomes, or what a Divine Orb makes
//! of the numbers. In the two boxes, or on a unique under each other.
use super::U;
use super::bits::*;
use super::lists::pair;
use super::scrolls;
use crate::corrupting::{Tone, word};
use crate::divine::RollRow;
use crate::feature::{Do, Fold};
use crate::pool::Gen;
use crate::sim::{CorruptOutcome, chance_of};
use crate::text::{pct, template};
use gpui::{AnyElement, App, Div, Rgba, ScrollHandle, SharedString, Window, div, prelude::*, px, relative};
use woke_net::js::{num, to_fixed};
use woke_ui::look::wide;
use woke_ui::parts::look::*;
use woke_ui::parts::reach::ByKey as _;
use woke_ui::places::Placed as _;

fn outcome_ink(id: &str) -> Rgba { match word(id).map(|w| w.1) { Some(Tone::Same) => c(0x8a8070), Some(Tone::Enchant) => c(0xb88ad8), Some(Tone::Values) => c(0xd0a050), Some(Tone::Socket) => c(0x7ab0d8), Some(Tone::Quality) => c(0x8888ff), Some(Tone::Rare) => c(0xe8e070), Some(Tone::Unique) => c(0xd98a4e), Some(Tone::Destroyed) => c(0xc0503a), None => MOD_CORRUPTED } }
fn title(text: impl Into<SharedString>) -> gpui::Stateful<Div> { head_bar(div().id("head"), LG).bg(HEAD_GROUND).child(text.into()).child(grow()) }
fn each(o: &CorruptOutcome) -> String { let n = o.list.len(); if o.chances.is_empty() && n > 1 { format!("{n} · each {}", pct(1. / n as f64)) } else { n.to_string() } }

/// One row for each outcome. `of`: a unique's currency, whose lists unfold in place.
fn outcomes(u: &U, all: &[CorruptOutcome], badge: &'static str, of: Option<&'static str>) -> Vec<AnyElement> {
    all.iter().enumerate().map(|(n, o)| {
        let (id, ink, lists) = (o.id, outcome_ink(o.id), of.filter(|_| !o.list.is_empty()));
        // In hand, its lists are open.
        let first = of.is_some_and(|c| u.b.action().is_some_and(|a| *a.name == *c));
        let open = lists.is_some_and(|c| u.own.outcomes.get(&(c, id)).copied().unwrap_or(first));
        let row = div().placed(SharedString::from(format!("outcome-{}{id}", of.unwrap_or_default()))).flex().items_center().gap(px(8.)).px(px(4.)).py(px(3.)).body(MD).line_height(relative(1.3)).when(u.own.outcome == Some(id), |d| d.bg(ca(0xffffff, 0.06))).hover(|s| s.bg(ROW_LIT))
            .on_hover(u.over(|o| &mut o.outcome, id)).when_some(lists, |d, c| d.cursor(woke_ui::cursors::ROW).on_click(u.own_click(move |o| { o.outcomes.insert((c, id), !open); })))
            .when(of.is_some(), |d| d.child(if lists.is_some() { caret(open) } else { div().flex_none().w(px(13.)) }))
            .child(div().flex().flex_none().w(wide(80.)).child(tag(ink).child(word(id).map_or(badge, |w| w.0))))
            .child(div().flex().flex_wrap().flex_1().min_w_0().items_center().gap(px(8.)).child(o.label.clone()).when(lists.is_some(), |d| d.child(small(each(o)))))
            .when(all.len() > 1 && all.iter().any(|o| o.chance.is_some()), |d| d.child(div().flex_none().num(SM).text_color(DIM).child(pct(chance_of(all, o)))));
        div().flex().flex_col().when(n > 0, |d| d.border_t_1().border_color(ROW_LINE)).child(row)
            .when(open, |d| d.child(div().flex().flex_col().ml(px(26.)).mr(px(8.)).mb(px(8.)).px(px(8.)).py(px(4.)).bg(ca(0, 0.35)).border_1().border_color(LINE).rounded(px(2.)).children(o.list.iter().enumerate().map(|(k, e)| div().flex().items_center().gap(px(8.)).py(px(2.)).body(SM).when(k > 0, |d| d.border_t_1().border_color(ROW_LIT)).child(div().flex_1().min_w_0().map(|d| if id == "unique" { d.child(name_of(("turns", k), e)) } else { d.child(line(&one_line(e))) })).children(o.chances.get(k).map(|p| div().flex_none().num(SM).text_color(DIM).child(pct(*p))))))))
            .into_any_element()
    }).collect()
}

/// The totals now, and after a Divine Orb.
fn totals(u: &U) -> Option<AnyElement> {
    let all = u.s.divine.as_ref()?;
    if all.is_empty() { return None }
    let cell = |text: SharedString, ink: Rgba| div().flex_1().min_w_0().flex().justify_end().px(px(4.)).num(MD).text_color(ink).child(text);
    let head = |t: &'static str| div().flex_1().min_w_0().flex().justify_end().items_center().gap(px(3.)).px(px(4.)).body(SM).text_color(DIM).child(t);
    let name = || div().flex_none().w(relative(0.3)).px(px(4.)).truncate();
    Some(div().flex().flex_none().flex_col().max_w(px(736.)).w_full().child(div().flex().child(name()).children(["Now", "Worst", "Typical", "Best"].map(head)).child(head("Upgrade").child(help("upgrade-help", "Chance one Divine raises this above what it is now. Worst and best: every number at its low or high end; typical: the middle of 600 Divines."))))
        .children(all.iter().map(|s| {
            let f = |v: f64| -> SharedString { if s.key.ends_with("dps") { to_fixed(v, 1) } else { num(v.round()) }.into() };
            div().flex().py(px(1.)).border_t_1().border_color(LINE).child(name().body(MD).child(s.label)).child(cell(f(s.now), FG).semibold()).child(cell(f(s.worst), DOWN)).child(cell(f(s.typical), FG)).child(cell(f(s.best), UP)).child(cell(pct(s.beat).into(), if s.beat >= 0.5 { UP } else if s.beat < 0.2 { DOWN } else { FG }))
        })).into_any_element())
}
/// Each number's place in its range.
fn roll_rows(all: &[RollRow]) -> Vec<AnyElement> {
    if all.is_empty() { return vec![small("No numbers a Divine Orb can change.").into_any_element()] }
    all.iter().enumerate().map(|(n, r)| {
        let ink = if r.side == Gen::Prefix { PREFIX } else { SUFFIX };
        let side = if r.side == Gen::Prefix { "P" } else { "S" };
        div().flex().flex_none().items_center().gap(px(8.)).px(px(4.)).py(px(4.)).body(MD).when(n > 0, |d| d.border_t_1().border_color(ROW_LINE))
            .when(!r.unique, |d| d.child(div().flex().flex_none().w(wide(54.)).child(tag(ink).child(match r.tier { Some(t) => format!("{side} T{t}"), None => side.into() }))))
            .child(lines(&r.text).flex_1())
            .child(div().flex().flex_none().flex_col().gap(px(2.)).children(r.values.iter().map(|v| {
                let p = v.place() as f32;
                div().flex().items_center().gap(px(4.)).child(div().relative().w(px(96.)).h(px(6.)).rounded(px(3.)).bg(WELL).child(div().absolute().left(relative(p.clamp(0., 1.))).ml(px(-2.)).top(px(-2.)).w(px(4.)).h(px(10.)).rounded(px(2.)).bg(if p >= 0.8 { UP } else if p <= 0.25 { DOWN } else { ACCENT })))
                    .child(div().flex().justify_end().w(wide(42.)).num(SM).child(num(v.now)))
            }))).into_any_element()
    }).collect()
}

/// The two boxes while they show those, in the same places as Prefixes and Suffixes.
pub fn boxes(u: &U, scroll: &[ScrollHandle; 2], w: &mut Window, cx: &mut App) -> AnyElement {
    let b = &u.b;
    if b.view != crate::bench::View::Corrupting {
        let left = totals(u).unwrap_or_else(|| small(if u.s.divine.is_none() { "Working it out…" } else { "No totals a Divine Orb can change." }).into_any_element());
        return pair("craft-sides", w, cx, [
            scrolls("totals", title("Totals after a Divine").into_any_element(), &scroll[0], [left]).into_any_element(),
            scrolls("rolls", title("Each number in its range").child(head_note(b.rolls.len().to_string(), SM)).into_any_element(), &scroll[1], [div().flex().flex_col().children(roll_rows(&b.rolls)).into_any_element()]).into_any_element(),
        ]);
    }
    if !b.blocks.is_empty() { return corrupted(u, scroll, w, cx) }
    let h = &b.corrupting;
    let (what, count, shown) = results(u, &h.outcomes, h.badge);
    pair("craft-sides", w, cx, [
        scrolls("outcomes", title(format!("What {} can do", h.what)).child(head_note(if h.outcomes.len() == 1 { "always".into() } else if h.outcomes.iter().any(|o| o.chance.is_some()) { "estimated".into() } else { format!("each {}", pct(h.each)) }, SM)).child(help("each-why", h.why)).into_any_element(), &scroll[0], [group(false).children(outcomes(u, &h.outcomes, h.badge, None)).into_any_element()]).into_any_element(),
        scrolls("vaal-list", title(what).children(count).into_any_element(), &scroll[1], shown).into_any_element(),
    ])
}
/// An item corrupted already: what each currency can still do to it and what its Vaal Orb could have done, and the lists of one of them.
fn corrupted(u: &U, scroll: &[ScrollHandle; 2], w: &mut Window, cx: &mut App) -> AnyElement {
    let b = &u.b;
    let of = |name: &str| b.blocks.iter().find(|x| x.currency == name);
    let now = u.own.block.and_then(of).or_else(|| of(&b.action()?.name)).unwrap_or(&b.blocks[0]);
    let all = in_hand_first(u).into_iter().map(|x| {
        let (name, on) = (x.currency, x.currency == now.currency);
        let head = named(div().placed(SharedString::from(format!("block-{name}"))), name).flex().flex_none().items_center().gap(px(8.)).px(px(8.)).py(px(3.)).body(MD).bg(dim(MOD_CORRUPTED, if on { 0.2 } else { 0.1 })).border_b_1().border_color(dim(MOD_CORRUPTED, 0.35)).cursor(woke_ui::cursors::ROW).hover(|s| s.bg(dim(MOD_CORRUPTED, 0.28))).reach()
            .on_click(u.own_click(move |o| o.block = Some(name)))
            .child(pic(name, 20., '\u{f111}')).child(div().semibold().text_color(MOD_CORRUPTED).child(name)).child(grow()).child(small(x.note.clone()).truncate());
        group(on).child(head).children(outcomes(u, &x.outcomes, x.badge, None)).into_any_element()
    }).collect::<Vec<_>>();
    let (what, count, shown) = results(u, &now.outcomes, now.badge);
    pair("craft-sides", w, cx, [
        scrolls("outcomes", title("What corrupting does").child(help("each-why", "GGG publishes none of these odds. A Vaal Orb's results count as equally likely; the Architect's Orb goes half and half, by guides.")).into_any_element(), &scroll[0], all).into_any_element(),
        scrolls("vaal-list", title(what).children(count).into_any_element(), &scroll[1], shown).into_any_element(),
    ])
}
/// What the results of one currency are lists of: its heading, how many, and the rows. What the item has of them says so.
fn results(u: &U, all: &[CorruptOutcome], badge: &str) -> (&'static str, Option<Div>, Vec<AnyElement>) {
    let has = |id: &str| all.iter().any(|o| o.id == id);
    let i = &u.b.item;
    let own: Vec<String> = i.enchant.iter().chain(&i.enchant2).chain(i.implicits.iter().flatten()).filter(|_| i.corrupted).map(|l| template(l)).collect();
    let lists: Vec<&CorruptOutcome> = all.iter().filter(|o| !o.list.is_empty()).collect();
    let what = if badge == "Chance" { "Uniques" } else if has("sac") { "Its enchantment, upgraded" } else if has("cult") { "Its own pool" } else if has("implicit") { "Corrupted implicits" } else { "Corrupted enchantments" };
    let mut shown: Vec<AnyElement> = lists.iter().filter_map(|o| {
        // The search hides rows, not their chances.
        let rows: Vec<_> = o.list.iter().enumerate().filter(|e| u.matches(e.1)).map(|(k, e)| { let on = own.contains(&template(e)); div().flex().items_center().gap(px(8.)).px(px(4.)).py(px(3.)).body(MD).line_height(relative(1.3)).border_t_1().border_color(ROW_LINE).child(if o.id == "unique" { div().flex_1().min_w_0().child(name_of(("turns", k), e)) } else { lines(e).flex_1() }).children(o.chances.get(k).map(|p| div().flex_none().num(SM).text_color(DIM).child(pct(*p)))).when(on, |d| d.bg(dim(UP, 0.12)).child(tag(UP).child("on item"))) }).collect();
        (!rows.is_empty()).then(|| group(false).when(o.id == "unique", |d| d.child(div().px(px(4.)).py(px(3.)).child(small("Uniques it can become")))).children(rows).into_any_element())
    }).collect();
    if shown.is_empty() { shown.push(small(if !lists.is_empty() { "Nothing here with this search." } else if has("implicit") { "No known list of the implicits it can give this item." } else if has("sac") { "It has no corruption enchantment to upgrade." } else if badge == "Chance" { "No unique it can become has this base." } else { "None known for this item." }).into_any_element()) }
    let count = if let [one] = lists[..] { Some(head_note(each(one), SM)) } else { None };
    (what, count, shown)
}

/// What each corrupting currency does, the one in hand before the others.
fn in_hand_first(u: &U) -> Vec<&crate::corrupting::CorruptBlock> {
    let mut all: Vec<_> = u.b.blocks.iter().collect();
    all.sort_by_key(|x| u.b.action().is_none_or(|a| *a.name != *x.currency));
    all
}
/// A unique's numbers: the totals, then each in its range.
pub fn unique_rolls(u: &U) -> Vec<AnyElement> {
    let mut out: Vec<AnyElement> = totals(u).into_iter().collect();
    out.push(group(false).child(group_head(u, Fold::Rolls, "rolls-head", ACCENT, "Each number in its range", u.b.rolls.len())).when(u.s.folds.open(&Fold::Rolls), |d| d.children(roll_rows(&u.b.rolls))).into_any_element());
    out
}
/// What each corrupting currency does to a unique. The one in hand lights its own.
pub fn corruption(u: &U) -> Option<AnyElement> {
    let b = &u.b;
    let first = b.blocks.first()?;
    let open = u.s.folds.open(&Fold::Corruption);
    let some = b.blocks.iter().any(|x| !x.outcomes.is_empty());
    Some(boxed().flex_none().child(head_bar(div().placed("corruption"), LG).cursor_pointer().reach().hover(|s| s.text_color(GOLD_HI)).on_click(u.click(|| Do::Fold(Fold::Corruption))).child(caret(open)).child("Corruption").child(grow()).when(b.item.corrupted, |d| d.child(tag(MOD_CORRUPTED).child("Corrupted"))))
        .when(open, |d| d.child(div().flex().flex_col().gap(px(8.)).p(px(8.)).when(!some, |d| d.child(small(first.note.clone()))).children(in_hand_first(u).into_iter().filter(|x| !x.outcomes.is_empty()).map(|x| {
            let (name, fold) = (x.currency, Fold::Block(x.currency));
            let title = named(div().placed("name"), name).flex().items_center().gap(px(4.)).child(pic(name, 18., '\u{f111}')).child(name);
            group(b.action().is_some_and(|a| *a.name == *name)).child(group_head(u, fold.clone(), SharedString::from(format!("block-{name}")), MOD_CORRUPTED, title, x.outcomes.len()).child(grow()).child(small(x.note.clone()).truncate()))
                .when(u.s.folds.open(&fold), |d| d.children(outcomes(u, &x.outcomes, x.badge, Some(name))))
        })))).into_any_element())
}
