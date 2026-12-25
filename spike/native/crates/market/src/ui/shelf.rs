//! The Prices tab (MarketPrices.vue): poe.ninja's categories at the side, the
//! open one's rows beside them.
use super::market::{MarketWindow, Same, THING, corrupted_button, named_of, rarity};
use super::*;
use crate::browse::{self, Category, ESTIMATE, Extras, Group, Main, Only, Price, Range, Sort as By};
use crate::feature::{Do, Shelf, Shown};
use crate::moves::Corrupted;
use gpui::{Context, KeyDownEvent, Window, relative};
use std::rc::Rc;
use std::sync::Arc;
use woke_net::js;
use woke_net::prices::list::List;
use woke_net::prices::past::days_text;
use woke_net::prices::trust::{skip_thin_title, thin_mark};
use woke_net::prices::units::{Show, bulk_per_divine};
use woke_panel::chart::patches;
use woke_ui::parts::bits::text_width;
use woke_ui::parts::choose::segmented;
use woke_ui::parts::item::{self, Named, names};
use woke_ui::parts::popup::{Entry, item as entry};
use woke_ui::parts::price::coin_file;
use woke_ui::parts::reach::ByKey as _;
use woke_ui::parts::search::search;
use woke_ui::parts::spark::{Moment, Spark, marked};
use woke_ui::parts::states::{age_light, chip_button, delta, empty_with, no_match, sign as big_sign, skeleton};
use woke_ui::parts::table::{Col, Rows, Sort, key_line, one_line, stepped, time_key, two_lines};
use woke_ui::parts::on;

/// What decides which rows are shown.
#[derive(PartialEq)]
pub(super) struct Asked { rows: Same<Vec<Price>>, kind: Arc<str>, typed: String, sure: bool, gems: Corrupted }
/// And how many the other categories have.
#[derive(PartialEq)]
pub(super) struct Else { list: Same<List>, groups: Same<Vec<Group>>, extras: Same<Extras>, typed: String, kind: Arc<str> }

const NO_LINE: &str = "No saved price from the start of this range: the app wasn't running then, or the item is new.";
const NO_SAVED: &str = "This app has a price of it for today only. It saves one each day you play.";
const NO_DAYS: &str = "poe.ninja has too few prices for this item.";
/// The range's words, as its button and the column's head say them.
/// `poe2`: poe.ninja has no days of prices there that can be used, so the app writes down one a day.
fn range_title(r: Range, poe2: bool) -> String { format!("{}: {}", r.long(), if r.saved() || poe2 { "from the prices this app saved" } else { "from poe.ninja's daily prices" }) }
fn head_title(r: Range, poe2: bool) -> String {
    let long = r.long().to_lowercase();
    if r.saved() { format!("Price line and change over the {long}, from the prices this app saves about every 30 minutes.") } else if poe2 { format!("Price line and change over the {long}, from the prices this app saves each day you play. Days without one are left out.") } else { format!("poe.ninja's price line and change over the {long}.") }
}
/// Its game art, or its first item's that has any.
fn category_art(c: &Category, size: f32) -> AnyElement { item::first_art(c.art.iter().flat_map(|n| [named_of(&c.kind, n, ""), Named::new(n.to_string())]), size, THING) }

/// A price as one of its two lines says it.
fn worth(r: &Price, chaos: f64, by: Main, rates: &Rates) -> String {
    let orb = &*r.name == "Exalted Orb";
    match by {
        Main::Divine => rates.format(chaos, Show::Divine, orb),
        Main::Small => rates.format(chaos, Show::Chaos, orb),
        Main::Bulk => {
            // Of the everyday coin: what costs less than one of them.
            let small = rates.exalt.filter(|e| !orb && *e > 0.).unwrap_or(1.);
            bulk_per_divine(chaos / small, rates.divine.map(|d| d / small)).map_or_else(|| rates.format(chaos, Show::Auto, orb), |n| format!("1 div / {}", js::locale(n)))
        }
    }
}

impl MarketWindow {
    fn found_rows(&mut self, s: &Shown, shelf: &Shelf, typed: &str) -> Rc<Vec<usize>> {
        let poe2 = s.poe2;
        self.rows.get(Asked { rows: Same(shelf.rows.clone()), kind: shelf.kind.clone(), typed: typed.into(), sure: s.picks.sure, gems: s.picks.gems }, |k| browse::filter(&k.rows.0, &k.kind, Only { typed: &k.typed, sure: k.sure, corrupted: k.gems }, poe2))
    }
    /// Another range, category or sort: from the top.
    fn shelf_does(&self, what: Do) { self.shelf.top(); self.feature.act(what) }

    pub(super) fn shelf(&mut self, s: &Arc<Shown>, w: &mut Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let typed = self.filter.read(cx).text().trim().to_string();
        let open = s.shelf.as_ref().and_then(|x| x.groups.iter().flat_map(|g| &g.all).find(|c| c.kind == x.kind));
        let words = open.map_or("Filter prices".into(), |c| format!("Filter {}", c.label));
        self.filter.update(cx, |f, _| f.set_placeholder(words));
        let shown = s.shelf.as_ref().filter(|_| open.is_some()).map(|x| (x, self.found_rows(s, x, &typed)));

        let mut out = vec![self.shelf_tools(s, open, w, cx)];
        out.extend(self.elsewhere(s, &typed));
        let rows = match &shown {
            Some((x, found)) => self.shelf_rows(s, x, open.map_or("", |c| &c.label), found.clone(), &typed, w, cx),
            None if s.league.is_empty() => vec![self.no_league()],
            None if s.late || s.shelf.is_some() => vec![self.no_prices("No poe.ninja prices yet", "Try again")],
            None => vec![skeleton("load", 12).into_any_element()],
        };
        let side = self.categories(s, w, cx);
        out.push(div().flex().flex_1().min_h_0().border_t_1().border_color(LINE).child(side).child(div().flex().flex_col().flex_1().min_w_0().min_h_0().children(rows)).into_any_element());
        let age = age_light(s.now.as_ref().map(|n| n.at as i64), s.now.is_none() && !s.league.is_empty(), (40, 180), "poe.ninja", w, cx);
        out.extend(shown.map(|(x, found)| foot(s, x, found.len(), age)));
        out
    }
    fn shelf_tools(&self, s: &Shown, open: Option<&Category>, w: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let p = &s.picks;
        let does = |make: fn(Range) -> Do| { let (f, t) = (self.feature.clone(), self.shelf.clone()); on(move |v, _: &mut Window, _: &mut App| { t.top(); f.act(make(v)) }) };
        let gems = (open.is_some_and(|c| &*c.kind == "SkillGem")).then(|| { let (f, t) = (self.feature.clone(), self.shelf.clone()); corrupted_button("gems", p.gems, s.poe2, on(move |v, _: &mut Window, _: &mut App| { t.top(); f.act(Do::Gems(v)) })) });
        let (me, sure) = (cx.weak_entity(), p.sure);
        div().flex().flex_none().flex_wrap().items_center().gap(px(6.)).p(px(8.))
            .child(div().placed("filter").flex_1().min_w(px(160.)).child(search(&self.filter, 0., w, cx)))
            .child(div().placed("range-is").flex_none().child(segmented("range", p.range, &Range::ALL.map(|r| (r, r.id(), None, ACCENT)), does(Do::Range)).min_h(woke_ui::look::row_height())).tooltip(tip(range_title(p.range, s.poe2))))
            .children(gems)
            .child(chip_button("skip-thin", sure).min_h(woke_ui::look::row_height()).child("Skip low confidence").tooltip(tip(skip_thin_title(s.poe2))).on_click(move |_, _, cx| { let _ = me.update(cx, |this, _| this.shelf_does(Do::Sure(!sure))); }))
            .into_any_element()
    }
    /// Hits for the typed word in the other categories: a click goes there, the word kept.
    fn elsewhere(&mut self, s: &Shown, typed: &str) -> Option<AnyElement> {
        let (x, now) = (s.shelf.as_ref()?, s.now.as_ref()?);
        let of = Else { list: Same(now.list.clone()), groups: Same(x.groups.clone()), extras: Same(x.extras.clone()), typed: typed.into(), kind: x.kind.clone() };
        let also = self.also.get(of, |k| browse::also_in(&k.groups.0, &k.list.0, &k.extras.0, &k.typed, &k.kind));
        if also.is_empty() { return None }
        let chips = also.iter().filter_map(|(kind, n)| {
            let c = x.groups.iter().flat_map(|g| &g.all).find(|c| c.kind == *kind)?;
            let (f, t, to) = (self.feature.clone(), self.shelf.clone(), kind.to_string());
            Some(chip_button(SharedString::from(format!("also-{kind}")), false).child(category_art(c, 16.)).child(c.label.clone()).child(div().num(SM).bold().child(n.to_string()))
                .tooltip(tip(format!("{n} {} for \"{typed}\" in {}, before filters", if *n == 1 { "hit" } else { "hits" }, c.label)))
                .on_click(move |_, _, _| { t.top(); f.act(Do::Category(to.clone())) }))
        });
        Some(div().placed("also").flex().flex_none().flex_wrap().items_center().gap_x(px(8.)).gap_y(px(4.)).px(px(8.)).pb(px(8.)).body(XS).child(div().text_color(FAINT).child("Also in")).children(chips).into_any_element())
    }
    fn categories(&self, s: &Shown, w: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let groups = s.shelf.as_ref().map(|x| x.groups.clone()).unwrap_or_default();
        let set = woke_ui::look::art(s.poe2);
        // As wide as the longest name, never more than a third of a narrow window.
        let longest = groups.iter().flat_map(|g| &g.all).map(|c| text_width(&c.label, BODY, f32::from(MD), w)).fold(0., f32::max);
        let wide = (longest.ceil() + 20. + 28. + 4. * 8. + 10.).clamp(176., 288.);
        let mut list = div().placed("categories").flex().flex_col().gap(px(1.)).p(px(4.)).size_full().overflow_y_scroll().track_scroll(&self.side);
        for g in groups.iter() {
            list = list.child(woke_ui::parts::group(g.label, set));
            for c in &g.all {
                let lit = s.shelf.as_ref().is_some_and(|x| x.kind == c.kind);
                let (me, to) = (cx.weak_entity(), c.kind.to_string());
                list = list.child(div().placed(SharedString::from(format!("cat-{}", c.kind))).relative().flex().flex_none().items_center().gap(px(8.)).w_full().min_h(one_line()).px(px(8.)).rounded(px(2.)).cursor_pointer().reach()
                    .text_color(if lit { FG } else { DIM }).hover(|s| s.bg(ACCENT_SOFT).text_color(FG)).when(lit, |d| d.bg(ACCENT_SOFT).child(div().absolute().left_0().top_0().bottom_0().w(px(2.)).bg(ACCENT)))
                    .child(category_art(c, 20.)).child(div().flex_1().min_w_0().py(px(2.)).body(MD).line_height(relative(1.15)).child(c.label.clone())).child(div().flex_none().min_w(px(28.)).flex().justify_end().num(XS).text_color(FAINT).child(c.count.to_string()))
                    .on_click(move |_, _, cx| { let _ = me.update(cx, |this, cx| { this.filter.update(cx, |f, cx| f.set("", cx)); this.shelf_does(Do::Category(to.clone())) }); }));
            }
        }
        if s.shelf.is_none() && !s.league.is_empty() && !s.late { list = list.child(skeleton("load-side", 10)) }
        div().relative().flex_none().w(px(wide)).max_w(relative(0.35)).min_h_0().border_r_1().border_color(LINE).child(list).into_any_element()
    }
    fn shelf_rows(&mut self, s: &Arc<Shown>, x: &Shelf, label: &str, found: Rc<Vec<usize>>, typed: &str, w: &mut Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let p = &s.picks;
        let cols = [Col::new("name", "Name").up_first(), Col::new("value", "Value").wide(104.).right(), Col::new("change", p.range.long()).wide(136.).right().title(head_title(p.range, s.poe2))];
        let sort = { let me = cx.weak_entity(); on(move |to: Sort, _: &mut Window, cx: &mut App| { let _ = me.update(cx, |this, _| this.shelf_does(Do::Sort(By::of(to.by)))); }) };
        let head = self.shelf.heads(&cols, Sort { by: p.sort.id(), down: p.desc }, sort).into_any_element();
        if found.is_empty() {
            let empty = if typed.is_empty() { empty_with(Some(big_sign('\u{f002}')), format!("No {} here.", label.to_lowercase()), vec![]) } else {
                let me = cx.weak_entity();
                no_match(typed, None, on(move |(), _: &mut Window, cx: &mut App| { let _ = me.update(cx, |this, cx| { this.filter.update(cx, |f, cx| f.set("", cx)); this.shelf.top(); cx.notify() }); }))
            };
            return vec![head, div().placed("no-rows").flex_none().child(empty).into_any_element()];
        }
        let two = |r: &Price| browse::two_lines(&x.kind, &r.variant, s.poe2) || r.chaos.is_some_and(|c| !r.est && browse::units(&r.name, c, &s.rates).1.is_some());
        let highs: Vec<_> = found.iter().map(|i| if two(&x.rows[*i]) { two_lines() } else { one_line() }).collect();
        let (draw, tall) = (s.clone(), move |i: usize| highs[i]);
        let (popups, all) = (self.at.popups.clone(), found.clone());
        let (keys, x_keys) = (found.clone(), x.clone());
        let rows = Rows::new(found.len(), move |l, _, _| {
            let Some(x) = &draw.shelf else { return div().into_any_element() };
            let Some(r) = x.rows.get(all[l.i]) else { return div().into_any_element() };
            let more = { let (s, at) = (draw.clone(), all[l.i]); move || links(&s, at) };
            names(l.cells([name(&x.kind, r, draw.poe2), value(r, &draw), trend(r, &draw, x.reading)]), about(&x.kind, r), &popups, more).into_any_element()
        }).tall(tall).key(move |i| x_keys.rows.get(keys[i]).map_or_else(Default::default, |r| format!("{}|{}|{}", x_keys.kind, r.name, r.variant).into()));
        vec![head, self.shelf.rows("prices", &cols, rows, w, cx).flex_1().min_h_0().into_any_element()]
    }
    pub(super) fn shelf_key(&mut self, s: &Arc<Shown>, e: &KeyDownEvent, w: &mut Window, cx: &mut Context<Self>) -> bool {
        if let Some(by) = time_key(e, w) {
            if let Some(to) = stepped(s.picks.range, &Range::ALL, by) { self.shelf_does(Do::Range(to)) }
            return true;
        }
        if e.keystroke.key == "enter" && !e.keystroke.modifiers.modified() && let (Some(i), Some(x)) = (self.shelf.picked(), &s.shelf) {
            let typed = self.filter.read(cx).text().trim().to_string();
            let found = self.found_rows(s, x, &typed);
            let (Some(at), Some(place)) = (found.get(i).copied(), self.shelf.place(i)) else { return true };
            let Some(r) = x.rows.get(at) else { return true };
            item::menu(&about(&x.kind, r), links(s, at), gpui::point(place.left() + px(24.), place.bottom()), &self.at.popups, w, cx);
            return true;
        }
        self.shelf.key(e, w, cx)
    }
}

/// The row's own line under its item's menu.
fn links(s: &Shown, at: usize) -> Vec<Entry> {
    let page = s.shelf.as_ref().and_then(|x| x.page(x.rows.get(at)?));
    let off = page.is_none();
    vec![entry("Open on poe.ninja", on(move |(), _: &mut Window, cx: &mut App| if let Some(p) = &page { woke_ui::open_link(p, cx) })).sign('\u{f35d}').off(off).into()]
}
/// Its tooltip says how its price moved; one with no price says that.
fn about(kind: &str, r: &Price) -> Named {
    let of = named_of(kind, &r.name, &r.variant);
    if r.est || r.chaos.is_none() { of.note(browse::NO_PRICE) } else { of }
}
fn name(kind: &str, r: &Price, poe2: bool) -> AnyElement {
    let words = if browse::two_lines(kind, &r.variant, poe2) {
        named(line(r.name.to_string(), rarity(kind)), Some(div().truncate().text_color(DIM).child(r.variant.to_string()).into_any_element()))
    } else { super::market::full_name(kind, &r.name, &r.variant) };
    div().flex().min_w_0().items_center().gap(px(8.)).child(item::art(&named_of(kind, &r.name, &r.variant), 20., THING)).child(words).into_any_element()
}
fn value(r: &Price, s: &Shown) -> AnyElement {
    let Some(chaos) = r.chaos else { return price_as("value", None, None, s.poe2).into_any_element() };
    let (main, sub) = browse::units(&r.name, chaos, &s.rates);
    let text = worth(r, chaos, main, &s.rates);
    if r.est { return price_as("value", Some(text), None, s.poe2).opacity(0.55).italic().tooltip(tip(ESTIMATE)).into_any_element() }
    let under = sub.map(|u| div().text_color(FAINT).child(window_price(&grouped(&worth(r, chaos, u, &s.rates)), f32::from(XS), s.poe2)));
    div().flex().flex_col().items_end().line_height(relative(1.15)).child(price_as("value", Some(text), thin_mark(r.gaps, r.vol, s.poe2).map(|t| t.text()), s.poe2)).children(under).into_any_element()
}
fn trend(r: &Price, s: &Shown, reading: bool) -> AnyElement {
    let small = |text: &'static str| div().placed("trend").body(XS).text_color(FAINT).child(text);
    if r.est { return small("est.").tooltip(tip(ESTIMATE)).into_any_element() }
    if r.chaos.is_none() { return div().into_any_element() }
    let Some(change) = r.change else {
        return if reading { small("…").into_any_element() } else { small("Not enough data").tooltip(tip(if s.picks.range.saved() { NO_LINE } else if s.poe2 { NO_SAVED } else { NO_DAYS })).into_any_element() };
    };
    let moments = match r.times[..] { [from, .., to] => patches(s.poe2, from, to).into_iter().map(|m| Moment { at: m.at, tip: m.title, seen: false }).collect(), _ => vec![] };
    // As wide as the part of the time it covers: what came before isn't known, and stays empty.
    let part = match (r.short, s.picks.range.days()) { (Some(n), Some(of)) => n as f32 / of as f32, _ => 1. };
    let line = (r.line.len() > 1).then(|| div().flex_none().w(woke_ui::look::wide(64.)).h(px(20.)).flex().justify_end().child(div().h_full().w(relative(part)).child(marked("line", Spark { values: r.line.clone(), times: r.times.clone(), moments, levels: vec![] }))));
    let short = r.short.map(|n| div().placed("short").flex_none().num(XS).text_color(FAINT).child(format!("{n}d")).tooltip(tip(format!("Over {}: there is no older price of it for this time", days_text(n)))));
    div().flex().items_center().justify_end().gap(px(8.)).children(line).children(short).child(delta(Some(change / 100.)).min_w(woke_ui::look::wide(51.)).flex().justify_end()).into_any_element()
}
fn foot(s: &Shown, x: &Shelf, shown: usize, age: impl IntoElement) -> AnyElement {
    let (all, est) = (x.rows.len(), x.rows.iter().filter(|r| r.est).count());
    let none = x.rows.iter().filter(|r| r.chaos.is_none()).count();
    let box_ = |id: &'static str, title: String| chip(false).placed(id).num(XS).tooltip(tip(title));
    let coin = |unit: &str| picture(coin_file(unit, s.poe2), 16.);
    let divine = s.rates.divine.filter(|d| *d > 0.).map(|d| {
        let exalt = s.rates.exalt.filter(|e| *e > 0.);
        let n = js::round(d / exalt.unwrap_or(1.));
        box_("divine-rate", format!("A Divine Orb is worth {} {} on poe.ninja", js::num(n), if exalt.is_some() { "Exalted Orbs" } else { "Chaos Orbs" })).child("1").child(coin("div")).child("=").child(js::num(n)).child(coin(if exalt.is_some() { "ex" } else { "c" }))
    });
    div().placed("foot").flex().flex_none().items_center().gap(px(8.)).min_w_0().pr(px(PAD)).py(px(4.)).border_t_1().border_color(LINE_SOFT)
        .children((shown > 0).then(|| key_line(true))).child(div().flex_1())
        .child(box_("shown", format!("{shown} of {all} {} shown", if all == 1 { "item" } else { "items" })).child(format!("{shown}/{all}")))
        .children((est > 0).then(|| box_("estimates", ESTIMATE.into()).child(format!("{est} est."))))
        .children((none > 0).then(|| box_("unpriced", browse::NO_PRICE.into()).child(format!("{none} × —"))))
        .children(divine).child(age).into_any_element()
}
