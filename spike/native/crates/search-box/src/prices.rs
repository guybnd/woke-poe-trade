//! What stands under an item's own tooltip: its price, its versions as plates,
//! and what only the trade site has a price for, fetched on a click.
use crate::acts::{pin_of, watched};
use crate::detail::{Detail, Line, Whose, is_variant};
use crate::draw::*;
use crate::given::Unid;
use crate::side::{OWN, since};
use crate::{Event, SearchBox};
use gpui::{AnyElement, Context, Div, Pixels, SharedString, Window, div, prelude::*, px};
use woke_base::time::now_ms;
use woke_net::prices::list::Item;
use woke_net::prices::unid::{FRESH_MS, is_old};
use woke_net::prices::units::ago_phrase;
use woke_search_rows::Tip;
use woke_ui::look::{tall, wide as wider};
use woke_ui::parts::bits::icon_button;
use woke_ui::parts::look::*;
use woke_ui::parts::price::price_text;
use woke_ui::parts::spark::{spark, trend};
use woke_ui::parts::states::delta;
use woke_ui::places::Placed as _;
use woke_ui::widgets::{button, tip};

/// More versions than this read better as a table.
const PLATES: usize = 6;
/// What a plate's words and price need.
const PLATE: f32 = 106.;
const PRICE: Pixels = px(26.);
/// A price of over an hour ago.
const OLD: f32 = 0.55;

/// A heading in a line of its own, and what stands at its end.
fn title(text: impl Into<SharedString>, end: impl Into<SharedString>) -> Div {
    div().flex().items_center().gap(px(10.)).mb(px(6.)).child(caps(text).flex_none().text_color(GOLD)).child(div().flex_1().h(px(1.)).bg(LINE)).child(note(end).flex_none())
}
/// Side by side, as many as there is room for, with a thin line between them.
fn grid(plates: Vec<AnyElement>, wide: f32) -> Div {
    let mut across = if plates.len() == 4 { 4 } else { plates.len().clamp(1, 3) };
    while across > 1 && wide / (across as f32) < wider(PLATE).as_f32() { across -= 1 }
    let mut rows: Vec<Vec<AnyElement>> = vec![];
    for p in plates { match rows.last_mut().filter(|r| r.len() < across) { Some(r) => r.push(p), None => rows.push(vec![p]) } }
    div().flex().flex_col().gap(px(1.)).p(px(1.)).bg(WELL_LINE).children(rows.into_iter().map(|mut r| {
        while r.len() < across { r.push(ground().into_any_element()) }
        div().flex().gap(px(1.)).children(r)
    }))
}
fn ground() -> Div { div().flex_1().min_w_0().bg(WELL) }
fn plate() -> Div { ground().flex().flex_col().gap(px(5.)).px(px(12.)).py(px(9.)) }
/// A line under the plates, as wide as all of them.
fn strip() -> Div { div().flex().items_center().justify_between().gap(px(12.)).min_h(tall(36.)).px(px(12.)).py(px(4.)).border_1().border_color(WELL_LINE).bg(WELL) }

impl SearchBox {
    /// All there is of its prices, under its tooltip or in its place.
    pub(crate) fn prices(&mut self, d: &Detail, room: f32, w: &Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let own = matches!(d.whose, Some(Whose::Unique | Whose::Base(_)));
        let wide = room.min(OWN);
        let placed = |x: AnyElement, wide: Option<f32>| div().flex().flex_none().mt(px(14.)).when(own, |d| d.justify_center()).child(div().flex().flex_col().when_some(wide, |d, n| d.w(px(n))).child(x)).into_any_element();
        let mut out = vec![];
        match d.lines.len() {
            0 => {}
            1 if own => out.push(placed(self.lead(d, &d.lines[0]), Some(wide))),
            2..=PLATES if own => out.push(placed(self.versions(d, wide, cx), Some(wide))),
            _ if d.priced.is_some() => { let t = self.price_rows(d, room, w, cx); out.push(if d.whose.is_some() { placed(t, None) } else { t }) }
            _ => {}
        }
        out.extend(self.from_trade(d, wide, cx).map(|t| placed(t, Some(wide))));
        out
    }

    /// One price: as big as it matters, with its week beside it.
    fn lead(&self, d: &Detail, l: &Line) -> AnyElement {
        let it = &l.item;
        let many = d.unique.as_ref().is_some_and(|u| u.variants.len() > 1) && !it.variant.is_empty();
        let whose = if many { format!("poe.ninja, {}", it.variant) } else if d.unid.is_some() { "poe.ninja, any roll".into() } else { "poe.ninja".into() };
        let moved = |label: &'static str, then: Option<f64>| div().flex().items_center().justify_end().gap(px(5.)).child(delta(since(it.chaos, then))).child(note(label).min_w(wider(22.)));
        let flat = l.week.iter().all(|v| *v == l.week[0]);
        let week = (l.week.len() > 1).then(|| div().flex().flex_none().items_center().w(px(130.)).h(px(36.)).child(if flat { div().w_full().h(px(1.5)).bg(DIM).into_any_element() } else { spark(&l.week, trend(&l.week)) }));
        div().flex().items_center().justify_between().gap(px(16.))
            .child(div().flex().flex_col().gap(px(2.)).child(note(whose)).child(self.priced(l, "lead", PRICE)))
            .child(div().placed("week").flex().items_center().gap(px(14.)).children(week).child(div().flex().flex_col().gap(px(3.)).children(self.given.as_ref().and_then(|g| g.range()).map(|r| moved(r.label, self.then_of(it)))).child(moved("24h", it.d1)).child(moved("7d", it.d7)))
                .tooltip(tip(self.before(it)))).into_any_element()
    }
    /// A price and what there is to doubt of it.
    fn priced(&self, l: &Line, id: &str, size: Pixels) -> Div {
        let money = self.money();
        div().flex().items_center().gap(px(6.)).child(div().num(size).child(price_text(&money.text(l.item.chaos, true), f32::from(size), money.poe2)))
            .children(l.thin.as_ref().map(|t| thin(format!("thin {id}"), t)))
            .children(l.doubt.clone().map(|t| div().placed(SharedString::from(format!("doubt {id}"))).flex_none().text_color(WARN).child(icon('\u{f071}', XS)).tooltip(tip(t))))
    }
    fn then_of(&self, it: &Item) -> Option<f64> { self.then.get(&format!("{}\0{}", it.name, it.variant)).copied() }
    /// What it cost: "24h ago 826 div, 7d ago 660 div".
    fn before(&self, it: &Item) -> String {
        let range = self.given.as_ref().and_then(|g| g.range());
        let all: Vec<String> = range.map(|r| (r.label, self.then_of(it))).into_iter().chain([("24h", it.d1), ("7d", it.d7)]).filter_map(|(l, v)| Some(format!("{l} ago {}", self.money().text(v?, true)))).collect();
        if all.is_empty() { "poe.ninja has no earlier price".into() } else { all.join(", ") }
    }

    /// Its versions poe.ninja prices. A click shows that one's tooltip.
    fn versions(&self, d: &Detail, wide: f32, cx: &mut Context<Self>) -> AnyElement {
        let u = d.unique.as_ref().filter(|u| u.variants.len() > 1);
        let shown = u.and_then(|u| self.shown(u)).and_then(|v| v.name.clone());
        let plates = d.lines.iter().enumerate().map(|(i, l)| {
            let it = &l.item;
            let on = shown.as_ref().is_some_and(|n| is_variant(&it.variant, n));
            let picks = u.and_then(|u| u.variants.iter().filter_map(|v| v.name.clone()).find(|n| is_variant(&it.variant, n)));
            let of = Tip { name: it.name.to_string(), kind: Some(it.kind.to_string()), variant: (!it.variant.is_empty()).then(|| it.variant.to_string()), ..Tip::default() };
            let group = SharedString::from(format!("version of {i}"));
            let p = plate().placed(("price", i)).group(group.clone()).when(on, |d| d.bg(PANEL_2));
            // Its tooltip is over the plates already.
            let p = if on { woke_ui::parts::item::with_menu(p, item_of(&of), &self.popups, Vec::new) } else { about(p, &of, &self.popups) };
            p.when_some(picks, |d, v| d.cursor_pointer().hover(|s| s.bg(PANEL_2)).on_click(cx.listener(move |b, _, _, cx| { b.variant = Some(v.clone()); cx.notify() })))
                .child(div().flex().items_center().h(tall(20.)).child(caps(l.label.clone()).flex_1().min_w_0().truncate()).children(self.keeps(i, it, Some(group), cx)))
                .child(self.priced(l, &i.to_string(), LG))
                .child(div().flex().child(div().placed(("moved", i)).child(delta(since(it.chaos, it.d7))).tooltip(tip(self.before(it))))).into_any_element()
        }).collect();
        let word = if u.is_none() { "Variants" } else if self.model.poe2 { "Bases" } else { "Versions" };
        div().child(title(word, "poe.ninja, 7 days")).child(grid(plates, wide)).into_any_element()
    }
    /// Pin to compare and Watch price. `group`: they show with the pointer on that, or once they're on.
    fn keeps(&self, i: usize, it: &Item, group: Option<SharedString>, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let pinned = self.lines().pins.contains(&pin_of(it));
        let (pin, watch) = (it.clone(), it.clone());
        let hides = |d: gpui::Stateful<Div>, on: bool| d.when(on, |d| d.text_color(ACCENT)).when_some(group.clone().filter(|_| !on), |d, g| d.invisible().group_hover(g, |s| s.visible()));
        let mut out = vec![hides(icon_button(("pin", i), '\u{f08d}', "Pin to compare"), pinned).on_click(cx.listener(move |b, _, _, cx| { cx.stop_propagation(); b.pin(&pin, cx) })).into_any_element()];
        out.extend(watched(it, cx).map(|on| hides(icon_button(("watch", i), '\u{f005}', if on { "Stop watching" } else { "Watch price" }), on).on_click(cx.listener(move |b, _, _, cx| { cx.stop_propagation(); b.watch(&watch, !on, cx) })).into_any_element()));
        out
    }
    /// The one price of the picked item: its pin and its star are up with its buttons.
    pub(crate) fn lone_price(&self, id: &str) -> Option<Item> {
        let d = self.detail.as_ref().filter(|d| d.id == id && matches!(d.whose, Some(Whose::Unique | Whose::Base(_))))?;
        match &d.lines[..] { [l] => Some(l.item.clone()), _ => None }
    }

    /// What only trade prices: its versions, then unidentified copies. Nothing is asked without a click.
    fn from_trade(&self, d: &Detail, wide: f32, cx: &mut Context<Self>) -> Option<AnyElement> {
        let g = self.given.as_ref()?;
        let now = now_ms() as f64;
        let at = |u: &Unid| match u { Unid::Sells { at, .. } | Unid::TooFew { at } => Some(*at), _ => None };
        let old = |u: &Unid| at(u).is_some_and(|t| now - t >= FRESH_MS);
        let versions: Vec<_> = d.versions.iter().map(|(label, key)| (label.clone(), key.clone(), (g.unid)(key))).collect();
        let unid = d.unid.as_ref().map(|n| ("Unidentified copy".to_string(), n.clone(), (g.unid)(n)));
        let all: Vec<_> = versions.iter().chain(&unid).collect();
        if all.is_empty() { return None }
        let due: Vec<String> = all.iter().filter(|v| v.2 == Unid::Unknown || old(&v.2)).map(|v| v.1.clone()).collect();
        let waiting = all.iter().filter(|v| matches!(v.2, Unid::Asked { .. })).count();
        let ago = |t: f64| ago_phrase(Some(t), now);

        let price = |u: &Unid| {
            let money = self.money();
            let text = |ink, t: &'static str| div().text_color(ink).child(t);
            div().flex().items_center().min_h(tall(20.)).when(old(u), |d| d.opacity(OLD)).child(match u {
                Unid::Sells { chaos, .. } => div().num(LG).child(price_text(&money.text(*chaos, true), f32::from(LG), money.poe2)),
                Unid::Asked { .. } => text(FAINT, "…"),
                Unid::TooFew { .. } => text(DIM, "Too few"),
                Unid::Unknown => text(FAINT, "—"),
            })
        };
        let kind = |key: &str| if d.unid.as_deref() == Some(key) { "unidentified " } else { "" };
        let says = |key: &str, u: &Unid| {
            let kind = kind(key);
            let found = match u {
                Unid::Sells { listings, .. } if *listings > 1 => format!("Middle of the cheapest {kind}instant buyouts on trade, {listings} listed"),
                Unid::Sells { .. } => format!("The only {kind}instant buyout on trade"),
                Unid::TooFew { .. } => format!("Too few {kind}instant buyouts on trade for a price"),
                _ => return None,
            };
            Some(format!("{found}, {}\n[[Click]] to open them on the trade site", ago(at(u)?)))
        };
        // Its price, and a click opens the very search it's from.
        let opens = |p: gpui::Stateful<Div>, key: &str, u: &Unid, cx: &mut Context<Self>| {
            let to = key.to_string();
            p.when_some(says(key, u), |d, t| d.cursor_pointer().hover(|s| s.bg(PANEL_2)).tooltip(tip(t)).on_click(cx.listener(move |b, _, _, cx| b.trade_found(&to, cx))))
        };
        let sign = |u: &Unid| at(u).map(|_| div().flex_none().text_color(FAINT).child(icon('\u{f35d}', XS)));

        let known = versions.iter().any(|v| v.2 != Unid::Unknown);
        let plates = known.then(|| {
            let oldest = versions.iter().filter_map(|v| at(&v.2)).reduce(f64::min).filter(|t| now - t < FRESH_MS);
            let plates = versions.iter().enumerate().map(|(i, (label, key, u))| opens(plate().placed(("version", i)), key, u, cx).child(caps(label.clone()).truncate()).child(div().flex().items_center().justify_between().gap(px(6.)).child(price(u)).children(sign(u))).into_any_element()).collect();
            div().child(title(d.by, oldest.map_or("trade site".to_string(), |t| format!("trade site, {}", ago(t))))).child(grid(plates, wide))
        });
        let unid_row = unid.as_ref().filter(|v| v.2 != Unid::Unknown).map(|(label, key, u)| opens(strip().placed("unidentified"), key, u, cx).when(known, |d| d.border_t_0()).child(label.clone()).child(div().flex().items_center().gap(px(8.)).child(price(u)).children(sign(u))));

        let n = due.len();
        let stale = all.iter().filter(|v| old(&v.2)).filter_map(|v| at(&v.2)).reduce(f64::min);
        let words = match stale {
            _ if waiting > 0 => format!("Fetching {}, about {} seconds", if waiting == 1 { "1 price".into() } else { format!("{waiting} prices") }, waiting * 10),
            Some(t) => format!("Fetched {}", ago(t)),
            None if n < all.len() && n > 0 => "Not fetched yet".into(),
            None if versions.is_empty() => "Unidentified copy".into(),
            None => format!("{} and unidentified", d.by),
        };
        // Without what a divine sells for, asks in it couldn't be counted.
        let rates = g.rates();
        let ready = rates.divine.is_some() && (!self.money().poe2 || rates.exalt.is_some());
        let fetch = (waiting == 0 && n > 0 && ready).then(|| {
            let what = if stale.is_some() { "Refresh" } else { "Fetch" };
            button("fetch").child(if n == 1 { format!("{what} Price") } else { format!("{what} {n} Prices") })
                .tooltip(tip(if n == 1 { "One search on the trade site".into() } else { format!("{n} searches on the trade site, about {} seconds", n * 10) }))
                // The last asked for is looked up first.
                .on_click(cx.listener(move |_, _, _, cx| for k in due.iter().rev() { cx.emit(Event::Unid(k.clone())) }))
        });
        let ask = (waiting > 0 || n > 0).then(|| strip().placed("ask").min_h(tall(44.)).when(known || unid_row.is_some(), |d| d.border_t_0()).child(div().when(stale.is_some() || waiting > 0, |d| d.text_color(DIM)).when(waiting == 0 && stale.is_some_and(|t| is_old(t, now)), |d| d.text_color(WARN)).child(words)).children(fetch));
        Some(div().placed("from-trade").flex().flex_col().children(plates).children(unid_row).children(ask).into_any_element())
    }
}
