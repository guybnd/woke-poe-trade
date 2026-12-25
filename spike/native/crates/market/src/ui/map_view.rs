//! The Map tab (MarketMap.vue): the market as tiles, and the prices of the one
//! that is picked under it.
use super::market::{MarketWindow, THING, full_name, named_of};
use super::*;
use crate::feature::{Do, Gaps, Map, Picked, Shown, Tab};
use crate::map::{self, FULL_COLOUR, Rect, Tile, View, What};
use gpui::{Context, Window, linear_color_stop, linear_gradient, relative};
use std::sync::Arc;
use woke_net::prices::history::{ChartRange, Point, point_prices};
use woke_net::prices::units::Show;
use woke_panel::chart::{clock, day, patches};
use woke_ui::parts::bits::{icon_button, measured, text_width};
use woke_ui::parts::chart::{Chart, Hover, Line, Side, chart};
use woke_ui::parts::choose::segmented;
use woke_ui::parts::fit::fit;
use woke_ui::parts::reach::ByKey as _;
use woke_ui::parts::item::{self, Named, names};
use woke_ui::parts::states::{delta, empty_with, skeleton};
use woke_ui::parts::{On, on};
use woke_ui::widgets::{Act, tip_acts};

const DAY: f64 = 24. * 3_600_000.;
/// The chart's width at its own size; it's made bigger to fill the window.
const WIDE: f32 = 400.;

fn ground(change: Option<f64>) -> Rgba { let (up, part) = map::colour(change); woke_ui::look::mix(if up { UP } else { DOWN }, part * 100., PANEL_3) }

impl MarketWindow {
    pub(super) fn map(&mut self, s: &Arc<Shown>, w: &mut Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let view = s.picks.map;
        let uniques = view == View::Uniques;
        let f = self.feature.clone();
        let views = segmented("map-view", view, &[(View::Traded, "Traded", None, ACCENT), (View::Uniques, "Uniques", None, ACCENT)], on(move |v, _: &mut Window, _: &mut App| f.act(Do::Map(v))));
        let says = if uniques { "Uniques, sized by what is listed of them (listings × price): poe.ninja has no trade count for uniques" } else { "Everything that trades on the exchange, sized by what changes hands a day" };
        let tiles = self.tiles(s, uniques, cx);
        let gaps = s.map.as_ref().and_then(|m| m.gaps.as_ref()).filter(|g| !g.all).map(|g| div().placed("gaps").flex_none().w_full().body(XS).text_color(FAINT).child(g.text(&g.wait.map(clock).unwrap_or_default())));
        let picked = s.map.as_ref().and_then(|m| m.picked.as_ref()).map(|p| self.history(s, p, uniques, w, cx));
        vec![div().flex().flex_col().flex_1().min_h_0().gap(px(4.)).px(px(PAD)).py(px(8.))
            .child(div().flex().flex_none().child(div().placed("map-view-is").flex_none().child(views).tooltip(tip(says))))
            .child(div().placed("map").relative().flex_1().min_h(px(256.)).overflow_hidden().child(tiles))
            .child(legend(uniques)).children(gaps).children(picked).into_any_element()]
    }
    fn tiles(&self, s: &Arc<Shown>, uniques: bool, cx: &mut Context<Self>) -> AnyElement {
        if s.league.is_empty() { return self.no_league() }
        let Some(m) = &s.map else { return if s.late { self.no_prices("poe.ninja's prices haven't loaded", "Retry") } else { skeleton("load", 8).into_any_element() } };
        if m.reading { return skeleton("load", 8).into_any_element() }
        let of = if uniques { "unique listings" } else { "trade volumes" };
        if let Some(Gaps { all: true, wait, .. }) = &m.gaps {
            let (words, retry) = match wait {
                Some(at) => (format!("poe.ninja asked to slow down. Trying again at {}.", clock(*at)), vec![]),
                None => { let f = self.feature.clone(); (format!("Couldn't read poe.ninja's {of}"), vec![woke_ui::widgets::button("retry").child(icon('\u{f01e}', XS)).child("Retry").on_click(move |_, _, _| f.act(Do::Retry)).into_any_element()]) }
            };
            return div().placed("read-failed").child(empty_with(Some(self.orb_art()), words, retry)).into_any_element();
        }
        if m.tiles.is_empty() { return div().placed("no-tiles").child(empty_with(Some(self.orb_art()), format!("poe.ninja has no {of} for this league yet."), vec![])).into_any_element() }
        let (f, me, popups, s) = (self.feature.clone(), cx.weak_entity(), self.at.popups.clone(), s.clone());
        let go: On<String> = on(move |kind: String, _: &mut Window, cx: &mut App| { let _ = me.update(cx, |this, cx| { this.filter.update(cx, |f, cx| f.set("", cx)); this.shelf.top(); this.feature.act(Do::Category(kind)); this.feature.act(Do::Tab(Tab::Prices)) }); });
        fit(move |wide, tall, w, _| {
            let Some(Map { tiles, picked, .. }) = &s.map else { return div().into_any_element() };
            let places = map::squares(&tiles.iter().map(|t| t.worth).collect::<Vec<_>>(), Rect { x: 0., y: 0., w: f64::from(wide), h: f64::from(tall) });
            let all = tiles.iter().zip(places).enumerate().map(|(i, (t, r))| {
                let lit = matches!((&t.what, picked), (What::Item(a), Some(p)) if (&a.kind, &a.name, &a.variant) == (&p.item.kind, &p.item.name, &p.item.variant));
                let d = tile(i, t, r, lit, w);
                match &t.what {
                    What::Item(it) => {
                        let (f, id) = (f.clone(), (it.kind.to_string(), it.name.to_string(), it.variant.to_string()));
                        names(d, named_of(&it.kind, &it.name, &it.variant), &popups, Vec::new).cursor_pointer().reach().on_click(move |_, _, _| f.act(Do::Pick(Some(id.clone())))).into_any_element()
                    }
                    What::Rest(kind, ..) => {
                        let (go, kind) = (go.clone(), kind.to_string());
                        d.tooltip(tip_acts(t.hint().unwrap_or_default(), vec![(Act::Click, "Open in Prices".into())], None)).cursor_pointer().reach().on_click(move |_, w, cx| go(kind.clone(), w, cx)).into_any_element()
                    }
                    What::Other(_) => d.tooltip(tip(t.hint().unwrap_or_default())).into_any_element(),
                }
            }).collect::<Vec<_>>();
            div().relative().size_full().children(all).into_any_element()
        }).into_any_element()
    }

    fn history(&mut self, s: &Arc<Shown>, p: &Picked, uniques: bool, w: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let i = &p.item;
        let divine = &*i.name == "Divine Orb";
        let rates = s.rates;
        let text = rates.format(i.chaos, if divine { Show::Chaos } else { Show::Auto }, &*i.name == "Exalted Orb");
        let f = self.feature.clone();
        let can = if p.week.len() > 1 { vec![ChartRange::Week, ChartRange::League] } else { vec![ChartRange::League] };
        let range = if can.contains(&self.range) { self.range } else { ChartRange::League };
        let me = cx.weak_entity();
        let head = div().flex().items_center().gap(px(8.)).pt(px(4.))
            .child(names(div().placed("picked").min_w_0(), named_of(&i.kind, &i.name, &i.variant), &self.at.popups, Vec::new).child(full_name(&i.kind, &i.name, &i.variant)))
            .child(price_as("picked-price", Some(text), None, s.poe2))
            .child(div().placed("picked-change").child(delta(i.change.map(|c| c / 100.))).tooltip(tip("Change over the last 24 hours")))
            .child(div().flex_1())
            .child(div().placed("picked-worth").flex().flex_none().items_center().gap(px(4.)).body(XS).text_color(FAINT).child(if uniques { "Listed" } else { "Traded a day" }).child(window_price(&grouped(&rates.price(i.worth)), f32::from(XS), s.poe2)))
            .child(icon_button("close-history", '\u{f00d}', "Close price history").on_click(move |_, _, _| f.act(Do::Pick(None))));
        let ranges = if can.len() > 1 {
            segmented("history-range", range, &can.iter().map(|r| (*r, r.label(), None, ACCENT)).collect::<Vec<_>>(), on(move |r, _: &mut Window, cx: &mut App| { let _ = me.update(cx, |this, cx| { (this.range, this.mouse) = (r, None); cx.notify() }); })).into_any_element()
        } else { div().body(SM).text_color(DIM).child(range.label()).into_any_element() };
        let none = Arc::default();
        let points = if range == ChartRange::Week { &p.week } else { &**p.league.as_ref().unwrap_or(&none) };
        // A Divine Orb's own line is in chaos.
        let rates = Rates { divine: rates.divine.filter(|_| !divine), ..rates };
        let line = self.line(s, points, rates, w, cx).unwrap_or_else(|| {
            let words = match range { ChartRange::League if p.league.is_none() => "Reading saved prices…", ChartRange::League => "No league history on this PC yet. Turn on the Market module to save poe.ninja prices daily.", _ => "Not enough points to draw." };
            div().placed("no-line").py(px(6.)).body(SM).text_color(FAINT).child(words).into_any_element()
        });
        div().placed("history").flex().flex_none().flex_col().gap(px(4.)).border_t_1().border_color(LINE_SOFT).child(head).child(div().flex().child(ranges)).child(line).into_any_element()
    }
    fn line(&self, s: &Shown, points: &[Point], rates: Rates, w: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let [first, .., last] = points else { return None };
        let (from, to) = (first.ts, last.ts);
        let long = to - from > 2. * DAY;
        let when = move |ts: f64| SharedString::from(if long { day(ts) } else { clock(ts) });
        let divines = rates.divine.is_some_and(|d| d > 0. && points.iter().any(|p| p.chaos >= d));
        let at: Vec<(f64, f64)> = points.iter().map(|p| (p.ts, p.chaos)).collect();
        let (wide, probe) = measured("history-wide", 712., w, cx);
        let me = cx.weak_entity();
        let c = Chart {
            lines: vec![Line::price(at.clone())], left: 34., zoom: wide / WIDE, under: vec![(from, Side::Right, when(from)), (to, Side::Left, when(to))],
            number: std::rc::Rc::new(move |v| rates.format(v, if divines { Show::Divine } else { Show::Chaos }, false).into()),
            marks: patches(s.poe2, from, to), ..Chart::default()
        };
        let hover = Hover::points(self.mouse, on(move |part, _: &mut Window, cx: &mut App| { let _ = me.update(cx, |this, cx| { this.mouse = part; cx.notify() }); }), at, move |(ts, chaos)| {
            let prices = point_prices(chaos, &rates);
            let rest: String = prices[1..].iter().map(|t| format!(" · {t}")).collect();
            vec![vec![(day(ts).into(), false)], vec![(prices[0].clone().into(), true), (rest.into(), false)]]
        });
        Some(div().placed("price-line").relative().w_full().flex_none().child(probe).child(chart("price-chart", c, Some(hover))).into_any_element())
    }
}

/// Its name, its move under it and its picture over it, as far as they fit.
fn tile(i: usize, t: &Tile, r: Rect, lit: bool, w: &Window) -> Stateful<Div> {
    let (fits, name, small) = (map::fits(r), t.name(), !matches!(t.what, What::Item(_)));
    let (x, y, wide, tall) = (r.x as f32, r.y as f32, r.w as f32, r.h as f32);
    let d = div().placed(("tile", i)).absolute().left(px(x)).top(px(y)).w(px(wide)).h(px(tall)).overflow_hidden().flex().flex_col().items_center().justify_center().gap(px(1.)).px(px(4.)).py(px(2.))
        .border_1().border_color(if lit { ACCENT } else { PANEL_SOLID }).when(lit, |d| d.border_2()).bg(ground(t.change)).text_color(if small { DIM } else { FG }).line_height(relative(1.15)).hover(move |s| if lit { s } else { s.border_color(LINE_STRONG) });
    if !fits.text { return d }
    let words = div().w_full().min_w_0().body(SM).flex().flex_col().items_center().whitespace_nowrap().children(name_lines(&name, wide - 10., if fits.two { 2 } else { 1 }, |t| text_width(t, BODY, f32::from(SM), w)));
    let art = match &t.what { What::Item(it) if fits.art > 0 => Some(item::art(&Named::new(it.name.to_string()).kind(Some(it.kind.to_string())), fits.art as f32, THING)), _ => None };
    d.children(art).child(words).when(fits.change && t.change.is_some(), |d| d.child(div().flex_none().num(XS).opacity(0.85).whitespace_nowrap().child(map::change_text(t.change))))
}
/// A name in at most `most` lines, broken only between words and cut with "…".
/// One with a word wider than the tile is one cut line.
fn name_lines(name: &str, room: f32, most: usize, width: impl Fn(&str) -> f32) -> Vec<String> {
    let whole = name.split_whitespace().all(|word| width(word) <= room);
    let mut lines = vec![String::new()];
    for word in name.split_whitespace() {
        let last = lines.len() - 1;
        let longer = if lines[last].is_empty() { word.to_string() } else { format!("{} {word}", lines[last]) };
        if whole && lines.len() < most && width(&longer) > room { lines.push(word.into()) } else { lines[last] = longer }
    }
    if let Some(last) = lines.last_mut() && width(last) > room {
        while !last.is_empty() && width(&format!("{}…", last.trim_end())) > room { last.pop(); }
        *last = format!("{}…", last.trim_end());
    }
    lines
}
/// What a tile's size and its colour mean.
fn legend(uniques: bool) -> AnyElement {
    let full = FULL_COLOUR;
    let (low, none, high) = (ground(Some(-full)), ground(Some(0.)), ground(Some(full)));
    let half = |a, b| div().flex_1().h_full().bg(linear_gradient(90., linear_color_stop(a, 0.), linear_color_stop(b, 1.)));
    let what = if uniques { "listed value (listings × price)" } else { "traded value" };
    div().placed("legend").flex().flex_none().items_center().gap(px(12.)).body(XS).text_color(FAINT)
        .child(div().flex().items_center().gap(px(4.)).child(outline_icon('\u{f0c8}', XS)).child(if uniques { "listed value" } else { "traded a day" }))
        .child(div().flex().flex_col().gap(px(1.)).w(px(144.)).child(div().flex().h(px(6.)).rounded(px(2.)).border_1().border_color(LINE).child(half(low, none)).child(half(none, high)))
            .child(div().flex().justify_between().digits().line_height(relative(1.)).child(format!("−{full}%")).child("0").child(format!("+{full}%"))))
        .child("24h").tooltip(tip(format!("Size: {what} · colour: 24h change, −{full}% to +{full}%"))).into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_tiles_name_breaks_between_words_and_is_cut_to_fit() {
        let lines = |name, room, most| name_lines(name, room, most, |t| t.chars().count() as f32);
        assert_eq!(lines("Orb of Annulment", 9., 2), ["Orb of", "Annulment"]);
        assert_eq!(lines("Shrieking Essence of Suffering", 12., 2), ["Shrieking", "Essence of…"]);
        assert_eq!(lines("Screaming Essence", 6., 2), ["Screa…"]);
        assert_eq!(lines("Divine Orb", 20., 1), ["Divine Orb"]);
    }
}
