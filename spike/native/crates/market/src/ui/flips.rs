//! The Flips window and its icon over the game (WidgetScarabFlip.vue). PoE 1 only.
use woke_ui::parts::moves::Folds as _;
use super::*;
use crate::flip_tool::{Do, Flips, KIND, Note, Shown, Table as Numbers, View, capital, percent};
use crate::flips::{Bucket, By, Flip, How, Range, Row, Source, Supply, short, tribe_icon};
use gpui::{Context, EventEmitter, FocusHandle, Focusable, KeyDownEvent, Render, Window};
use serde_json::{Value, json};
use std::sync::Arc;
use woke_dock::play::look::{Choice, Look};
use woke_dock::play::{Id, Ink, PlayEvent, Tool, World};
use woke_feature::Handle;
use woke_net::js;
use woke_ui::parts::bits::info;
use woke_ui::parts::choose::segmented;
use woke_ui::parts::item::{self, Named, names};
use woke_ui::parts::on;
use woke_ui::parts::states::{age_light, empty_with, skeleton};
use woke_ui::parts::table::{Col, Rows, Sort, Table, one_line};
use woke_ui::parts::tabs::{pages, tab, tabs};
use woke_ui::parts::tiles::{Tile, cells};
use woke_ui::widgets::button;
use woke_window::{Age, At, Body, Head, Spec, Tall, follow};

const ART: &str = "https://web.poecdn.com/gen/image/WzI1LDE0LHsiZiI6IjJESXRlbXMvQ3VycmVuY3kvU2NhcmFicy9MZXNzZXJTY2FyYWJIYXJ2ZXN0Iiwic2NhbGUiOjF9XQ/976dcf6526/LesserScarabHarvest.png";
/// The sign of something flipped.
const FLIP: char = '\u{f1b8}';

pub struct FlipsWindow { at: At, feature: Handle<Flips>, focus: FocusHandle, table: Table, /** The tribe whose Tattoos are listed. */ tribe: Option<&'static str> }
impl EventEmitter<woke_window::Say> for FlipsWindow {}
impl Focusable for FlipsWindow { fn focus_handle(&self, _: &App) -> FocusHandle { self.focus.clone() } }

/// One line of the list, whichever it is.
enum Line { Buy(Row), Rare(Row), Range(Range), Tribe(crate::flips::Tribe, bool), /** Its tribe, and which of it. */ Tattoo(crate::flips::Tribe, usize) }
impl Line {
    /// The item its tooltip and menu are about.
    fn item(&self) -> Option<&Arc<str>> { match self { Line::Buy(r) | Line::Rare(r) => Some(&r.item), Line::Range(r) => Some(&r.name), Line::Tribe(..) => None, Line::Tattoo(t, i) => Some(&t.tattoos[*i].name) } }
}

/// Its picture, its short name, and what to know of it.
fn flip_name(kind: &'static str, name: &str, item: &str, star: bool, source: Option<Source>, inset: f32) -> AnyElement {
    let mark = |id: &'static str, text: &'static str, ink: Rgba, title: &'static str| div().placed(id).flex_none().px(px(3.)).border_1().border_color(ink).rounded(px(2.)).num(XS).semibold().text_color(ink).line_height(gpui::relative(1.3)).child(text).tooltip(tip(title));
    div().flex().min_w_0().items_center().gap(px(6.)).pl(px(inset)).child(item::art(&Named::new(item.to_string()).kind(Some(kind)), 20., FLIP)).child(line(short(name), FG))
        .when(star, |d| d.child(div().placed("star").flex_none().child(icon('\u{f005}', XS)).text_color(WARN).tooltip(tip("Exceptionally rare and cheap: it may rise later, so think before flipping it"))))
        .children(match source { Some(Source::Guess) => Some(mark("guess", "EST", WARN, "No measured weight, so this is an estimate. Change it in Settings.")), Some(Source::Yours) => Some(mark("yours", "YOURS", INFO, "Your own weight, from Settings.")), _ => None }).into_any_element()
}
/// Supply as three bars; the word and the count are its hover (SupplyBars.vue).
fn supply(a_day: Option<f64>) -> AnyElement {
    let Some(level) = Supply::of(a_day) else { return div().into_any_element() };
    let lit = match level { Supply::None => 0, Supply::Low => 1, Supply::Medium => 2, Supply::High => 3 };
    let words = match a_day { Some(n) if n > 0. => format!("Supply: {}, about {} a day on the exchange", level.name(), if n >= 10. { js::locale(woke_base::num::round(n)) } else { js::num(js::fixed(n, 1)) }), _ => format!("Supply: {}. No trades seen on the exchange.", level.name()) };
    div().placed("supply").flex().flex_none().items_end().gap(px(2.)).h(px(12.)).children((1..=3).map(|i| div().w(px(4.)).h(px(2. + i as f32 * 3.)).rounded(px(1.)).bg(if i <= lit { UP } else { LINE }))).tooltip(tip(words)).into_any_element()
}
impl FlipsWindow {
    pub fn new(at: At, feature: Handle<Flips>, _: &mut Window, cx: &mut Context<Self>) -> FlipsWindow {
        follow(&feature, cx);
        FlipsWindow { at, feature, focus: cx.focus_handle(), table: Table::new(), tribe: None }
    }
    fn state(&self) -> Option<Arc<Shown>> { self.feature.state().filter(|s| !s.poe2 && !self.at.poe2) }
    /// Asks for another list, from its top.
    fn turn<T: 'static>(&self, make: impl Fn(T) -> Do + 'static) -> woke_ui::parts::On<T> { let (f, table) = (self.feature.clone(), self.table.clone()); on(move |v, _: &mut Window, _: &mut App| { table.top(); f.act(make(v)) }) }
    fn settings(&self, id: &'static str, sign: char, words: &'static str, at: (&'static str, &'static str)) -> AnyElement { let f = self.feature.clone(); button(id).child(icon(sign, XS)).child(words).on_click(move |_, _, _| f.act(Do::Settings(at.0, at.1))).into_any_element() }
    fn note(&self, i: usize, n: &Note, kind: &'static str) -> AnyElement {
        let art = n.item.map(|name| names(div().placed("opener").flex_none(), Named::new(name).kind(Some(kind)), &self.at.popups, Vec::new).child(item::art(&Named::new(name).kind(Some(kind)), 16., '\u{f49e}')));
        chip(false).placed(("note", i)).when(n.warn, |d| d.text_color(WARN).border_color(Rgba { a: 0.45, ..WARN }).child(icon('\u{f071}', XS))).children(art).child(window_price(&n.label, f32::from(SM), false)).tooltip(tip(n.title.clone())).into_any_element()
    }
    /// What goes in, what comes out, and how many are worth it: the sentences are on hover.
    fn verdict(&self, s: &Shown) -> Option<AnyElement> {
        let kind = s.family.kind;
        let notes = || div().flex().flex_wrap().items_center().gap(px(4.)).children(s.notes().iter().enumerate().map(|(i, n)| self.note(i, n, kind)));
        let band = || div().placed("verdict").flex().flex_none().px(px(PAD)).py(px(6.)).bg(ACCENT_SOFT).border_b_1().border_color(LINE).num(MD);
        let art = |name: &str, kind: &'static str| { let of = Named::new(name.to_string()).kind(Some(kind)); names(div().placed(SharedString::from(format!("art-{name}"))).flex_none(), of.clone(), &self.at.popups, Vec::new).child(item::art(&of, 22., FLIP)) };
        let flip = &s.table.as_ref()?.flip;
        if let Some(strip) = s.strip() {
            let many = strip.count as usize;
            let mut left = div().flex().flex_none().items_center().gap(px(4.)).child(div().flex().items_center().child(art(&strip.item, kind)).children((1..many.min(3)).map(|_| div().flex_none().ml(px(-12.)).child(item::art(&Named::new(strip.item.to_string()).kind(Some(kind)), 22., FLIP))))).child(div().text_color(FAINT).child(format!("×{many}")));
            if let (Some(force), Flip::Pool(m)) = (s.method.lifeforce(), flip) { left = left.child(div().text_color(FAINT).child("+")).child(art(&force, "Currency")).child(window_price(&s.rates.price(m.cost), f32::from(MD), false)) }
            let right = div().flex().flex_none().items_center().gap(px(4.)).map(|d| match (&strip.into, strip.average) {
                (Some(into), _) => d.child(art(into, kind)).child(div().text_color(FAINT).child("×1")),
                (_, Some(avg)) => d.child(div().placed("die").child(icon('\u{f522}', LG)).text_color(GOLD).tooltip(tip("A random item from the pool"))).child(div().text_color(DIM).child("avg")).child(window_price(&s.rates.price(avg), f32::from(MD), false).semibold()),
                _ => d,
            });
            let n = s.table.as_ref().map_or(0, |t| t.buy.len());
            return Some(band().flex_wrap().items_center().gap(px(6.)).child(left).child(icon('\u{f30b}', MD).text_color(GOLD)).child(right).child(div().flex_1()).child(notes())
                .child(chip(n > 0).placed("worth").child(div().semibold().text_color(if n > 0 { UP } else { FAINT }).child(n.to_string())).child("worth it").tooltip(tip(s.verdict()))).tooltip(tip(s.verdict_line())).into_any_element());
        }
        let named = |name: &str| { let of = Named::new(name.to_string()).kind(Some(kind)); names(div().placed(SharedString::from(format!("name-{name}"))).flex_none(), of, &self.at.popups, Vec::new).child(short(name)) };
        let words = || div().flex().flex_wrap().items_center().gap_x(px(4.)).text_color(DIM);
        let over = |title: String, under: Div| band().flex_col().gap(px(3.)).child(div().label(LG).spaced(0.03).text_color(GOLD).child(title)).child(under).child(notes()).into_any_element();
        if let Some((low, high)) = s.range() {
            let of = |x: &(Arc<str>, f64)| div().flex().items_center().gap(px(4.)).child(named(&x.0)).child("at").child(window_price(&s.rates.price(x.1), f32::from(MD), false));
            return Some(over("No odds measured".into(), words().child(format!("{} {}s give back 1 other: from", js::num(s.method.inputs), s.family.noun)).child(of(&low)).child("to").child(of(&high))));
        }
        if let Flip::Tribes(l) = flip && !l.is_empty() {
            return Some(match s.best_tribe().and_then(|t| Some((t, t.each?, t.cheapest.as_ref()?))) {
                Some((t, each, cheap)) => over(format!("Best 3 for 1: {}", t.tribe), words().child(window_price(&format!("+{}", s.rates.price(each)), f32::from(MD), false)).child("each, putting in").child(named(&cheap.name)).child("at").child(window_price(&s.rates.price(cheap.chaos), f32::from(MD), false))),
                None => over("No tribe is worth 3 for 1 right now".into(), words().child("3 Tattoos of one tribe give 1 random Tattoo of that tribe")),
            });
        }
        (!s.notes().is_empty()).then(|| div().flex().flex_none().px(px(PAD)).py(px(6.)).border_b_1().border_color(LINE).child(notes()).into_any_element())
    }
    /// The list that is open: its heads and its lines.
    fn list(&self, s: &Shown, t: &Numbers) -> (Vec<Col>, Vec<Line>) {
        let noun = capital(s.family.noun);
        let right = |id, label: &str, wide| Col::new(id, label.to_string()).wide(wide).right().plain();
        match &t.flip {
            Flip::Range(l) => (vec![Col::new("name", noun).plain(), right("price", "Price", 66.), right("cost", &format!("Cost of {}", js::num(s.method.inputs)), 76.).title(format!("What {} of this cost", js::num(s.method.inputs))), right("back", "Gives back", 104.).title("The cheapest and priciest result one recipe can give, after your sell discount")], l.iter().cloned().map(Line::Range).collect()),
            Flip::Tribes(l) => (vec![Col::new("name", "Tribe").plain(), right("average", "Average", 66.).title("What one Tattoo from the recipe sells for on average, after your sell discount"), right("cheapest", "Cheapest", 120.).title("The cheapest Tattoo of the tribe to put in"), right("each", "3 for 1", 70.).title("Average result minus 3 of the cheapest, per Tattoo put in")],
                l.iter().flat_map(|t| { let open = self.tribe == Some(t.tribe); std::iter::once(Line::Tribe(t.clone(), open)).chain((0..if open { t.tattoos.len() } else { 0 }).map(|i| Line::Tattoo(t.clone(), i))) }).collect()),
            f => {
                let volume = f.has_volume();
                if s.view == View::Rare {
                    let mut cols = vec![Col::new("name", noun).plain(), right("price", "Price", 66.), right("drops", "Drops", 80.).title("Chance per flip or drop, from the weights")];
                    if volume { cols.push(right("supply", "Supply", 64.).title(s.supply_title())) }
                    return (cols, t.rare.iter().cloned().map(Line::Rare).collect());
                }
                let cols = s.columns().into_iter().map(|(by, label, title)| {
                    let c = Col::new(by.id(), label);
                    let c = match by { By::Item => c.up_first(), By::Price => c.wide(66.).right(), By::Profit => c.wide(96.).right(), By::Supply => c.wide(64.).right() };
                    if title.is_empty() { c } else { c.title(title) }
                }).collect();
                (cols, t.buy.iter().cloned().map(Line::Buy).collect())
            }
        }
    }
    fn table(&self, s: &Arc<Shown>, t: &Numbers, w: &mut Window, cx: &mut Context<Self>) -> [AnyElement; 2] {
        let (cols, lines) = self.list(s, t);
        let best = s.best_tribe().map(|t| t.tribe);
        let count = lines.len();
        let (kind, s, popups, me, lines) = (s.family.kind, s.clone(), self.at.popups.clone(), cx.weak_entity(), Arc::new(lines));
        let sorted = Sort { by: s.sort.by.id(), down: s.sort.desc };
        let volume = t.flip.has_volume();
        let sort = self.turn(|to: Sort| Do::Sort(By::ALL.into_iter().find(|b| b.id() == to.by).unwrap_or_default()));
        let all = lines.clone();
        let rows = Rows::new(lines.len(), move |l, _, _| {
            let p = |id: &'static str, c: f64| price(id, Some(c), false, &s.rates, false).into_any_element();
            let text = |t: String, ink: Rgba| window_price(&t, f32::from(MD), false).text_color(ink).into_any_element();
            let name = |r: &Row| flip_name(kind, &r.name, &r.item, r.rare_cheap, Some(r.source).filter(|_| r.into.is_none()), 0.);
            let row = &all[l.i];
            let cells = match row {
                Line::Buy(r) => { let mut c = vec![name(r), p("price", r.chaos), text(format!("+{}", s.rates.price(r.each)), UP)]; if volume { c.push(supply(r.supply)) } c }
                Line::Rare(r) => { let mut c = vec![name(r), p("price", r.chaos), div().text_color(DIM).whitespace_nowrap().child(format!("1 in {}", js::locale(woke_base::num::round(1. / r.share)))).into_any_element()]; if volume { c.push(supply(r.supply)) } c }
                Line::Range(r) => {
                    let (ink, says) = if r.low.1 > r.cost { (UP, "Even the worst result pays") } else if r.high.1 < r.cost { (DOWN, "Even the best result loses") } else { (FG, "Could go either way") };
                    vec![flip_name(kind, &r.name, &r.name, false, None, 0.), p("price", r.chaos), p("cost", r.cost), div().placed("back").child(text(s.span(r.low.1, r.high.1), ink)).tooltip(tip(says)).into_any_element()]
                }
                Line::Tribe(t, open) => {
                    let mark = if best == Some(t.tribe) { Some(div().placed("best").label(SM).text_color(UP).child("best")) } else if t.unpriced > 0 { Some(div().placed("unpriced").label(SM).text_color(WARN).whitespace_nowrap().child(format!("{} unpriced", t.unpriced)).tooltip(tip(format!("{} of its Tattoos have no price and count at its cheapest, so the average is a guess", t.unpriced)))) } else { None };
                    let role = |n: &str| { let n = short(n); n.split_once(' ').map_or(n.clone(), |x| x.1.into()) };
                    vec![
                        div().flex().min_w_0().items_center().gap(px(6.)).child(icon(if *open { '\u{f0d7}' } else { '\u{f0da}' }, XS).w(px(8.)).text_color(FAINT)).child(item::art(&Named::new(tribe_icon(t.tribe)).kind(Some(kind)), 20., FLIP)).child(line(t.tribe, FG)).children(mark).into_any_element(),
                        p("average", t.average),
                        div().flex().items_center().gap(px(4.)).min_w_0().children(t.cheapest.as_ref().map(|c| names(div().placed("cheapest").min_w_0().truncate().child(role(&c.name)), Named::new(c.name.to_string()).kind(Some(kind)), &popups, Vec::new))).children(t.cheapest.as_ref().map(|c| window_price(&s.rates.price(c.chaos), f32::from(MD), false))).into_any_element(),
                        t.each.map_or_else(|| price("each", None, false, &s.rates, false).into_any_element(), |e| text(s.signed(e), gain(e))),
                    ]
                }
                Line::Tattoo(t, i) => {
                    let x = &t.tattoos[*i];
                    vec![
                        flip_name(kind, &x.name, &x.name, false, None, 20.),
                        if x.unpriced { div().placed("price").text_color(FAINT).child("—").tooltip(tip("No poe.ninja price yet: counted at the tribe's cheapest")).into_any_element() } else { p("price", x.chaos) },
                        div().placed("share").text_color(DIM).child(percent(x.share)).tooltip(tip("Chance of this result")).into_any_element(),
                        if x.unpriced { div().into_any_element() } else { let e = t.each_of(x.chaos); div().placed("each").child(text(s.signed(e), gain(e))).tooltip(tip("Put in with 2 more like it, per Tattoo")).into_any_element() },
                    ]
                }
            };
            let d = l.cells(cells);
            let d = if let Line::Tribe(_, open) = row { d.folds(*open) } else { d };
            match row.item() {
                Some(n) => names(d, Named::new(n.to_string()).kind(Some(kind)), &popups, Vec::new).into_any_element(),
                None => d.tooltip(tip(if matches!(row, Line::Tribe(_, true)) { "Hides its Tattoos" } else { "Shows its Tattoos" })).into_any_element(),
            }
        }).tall(|_| one_line());
        let rows = if matches!(t.flip, Flip::Tribes(_)) { rows.open(on(move |i, _: &mut Window, cx: &mut App| if let Line::Tribe(t, open) = &lines[i] { let _ = me.update(cx, |this, cx| { this.tribe = (!open).then_some(t.tribe); cx.notify() }); })) } else { rows };
        // The window is as high as its rows, and they scroll where there is no room for them.
        let body = div().flex().flex_col().flex_auto().min_h_0().h(one_line() * count as f32).child(self.table.rows("flips", &cols, rows, w, cx));
        [self.table.heads(&cols, sorted, sort).into_any_element(), body.into_any_element()]
    }
    /// The chances and what they are worth.
    fn odds(&self, s: &Shown, t: &Numbers) -> AnyElement {
        let Some(o) = &t.odds else { return div().into_any_element() };
        let kind = s.family.kind;
        let top = o.buckets.iter().flat_map(|b| [b.chance, b.value]).fold(0.0001, f64::max);
        let tiles = s.cells().into_iter().enumerate().map(|(i, c)| { let t = Tile::new(c.label, window_price(&c.value, f32::from(if i == 0 { LG } else { MD }), false)).tip(c.title).ink(if c.gold { GOLD } else { FG }); if i == 0 { t.big() } else { t } }).collect();
        let key = |ink: Rgba, words: &'static str| div().flex().items_center().gap(px(4.)).child(div().w(px(10.)).h(px(7.)).rounded(px(2.)).bg(ink)).child(words);
        let bar = |part: f64, ink: Rgba| div().h(px(7.)).min_w(px(1.)).w(gpui::relative((part / top) as f32)).rounded(px(2.)).bg(ink);
        let cell = |wide: f32| div().flex_none().w(woke_ui::look::wide(wide)).text_right();
        let bucket = |b: &Bucket| div().flex().items_center().gap(px(8.)).px(px(PAD)).py(px(3.)).num(MD).child(cell(62.).text_left().child(b.label)).child(div().flex().flex_col().flex_1().gap(px(2.)).child(bar(b.chance, DIM)).child(bar(b.value, ACCENT))).child(cell(42.).digits().text_color(DIM).child(percent(b.chance))).child(cell(42.).digits().text_color(ACCENT).child(percent(b.value)));
        let source = |(i, (n, chaos, part)): (usize, &(Arc<str>, f64, f64))| names(div().placed(("source", i)).flex().items_center().gap(px(8.)).px(px(PAD)).h(one_line()).border_b_1().border_color(LINE_SOFT).body(MD).hover(|d| d.bg(ACCENT_SOFT))
            .child(line(short(n), FG).flex_1().min_w_0()).child(cell(80.).flex().justify_end().child(price("price", Some(*chaos), false, &s.rates, false))).child(cell(48.).digits().text_color(DIM).child(percent(*part))), Named::new(n.to_string()).kind(Some(kind)), &self.at.popups, Vec::new);
        div().placed("odds").flex().flex_col().flex_auto().min_h_0().overflow_y_scroll()
            .child(div().flex_none().px(px(PAD)).pt(px(8.)).pb(px(6.)).child(cells("odds-cells", tiles)))
            .child(div().flex().flex_none().flex_wrap().gap(px(16.)).px(px(PAD)).pb(px(6.)).body(SM).text_color(DIM).child(key(DIM, "Chance of this result")).child(key(ACCENT, "Share of the value")))
            .children(o.buckets.iter().map(bucket))
            .child(div().flex_none().px(px(PAD)).pt(px(10.)).pb(px(4.)).label(SM).text_color(GOLD).child("Biggest sources of value")).children(o.sources.iter().enumerate().map(source)).into_any_element()
    }
    fn rare_words(&self, s: &Shown, t: &Numbers) -> Option<AnyElement> {
        let Flip::Pool(m) = &t.flip else { return None };
        let more = m.typical_rare.map_or(String::new(), |r| format!(" ({})", s.rates.price(r)));
        Some(div().flex().flex_none().items_center().gap(px(6.)).px(px(PAD)).py(px(8.)).num(SM).text_color(DIM).child("Rare but cheap, so they may rise later. Hold them rather than flipping them.")
            .child(info("rare-why", &format!("These drop under {} of the time but cost less than a third of a typical rare {}{more}.", percent(s.family.rare.unwrap_or(0.)), s.family.noun))).into_any_element())
    }
    /// Nothing to list: why, and what helps.
    fn nothing(&self, s: &Shown, id: &'static str, words: String, title: String, button: Option<AnyElement>) -> AnyElement {
        let name = if id == "no-cost" { s.method.lifeforce() } else { s.any.as_ref().map(|a| a.to_string()) };
        let art = name.map(|n| item::art(&Named::new(n), 28., FLIP));
        let d = div().placed(id).flex().flex_col().flex_1().min_h(px(120.)).child(empty_with(art, words, button.into_iter().collect()));
        if title.is_empty() { d } else { d.tooltip(tip(title)) }.into_any_element()
    }
    fn page(&self, s: &Arc<Shown>, w: &mut Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let noun = s.family.noun;
        if s.league.is_empty() { return vec![self.nothing(s, "no-league", "No league picked".into(), String::new(), Some(self.settings("pick-league", '\u{f013}', "Pick a league", ("Game & league", "League"))))] }
        if s.at.is_none() { return vec![skeleton("load", 8).into_any_element()] }
        let Some(t) = &s.table else { return vec![self.nothing(s, "no-prices", format!("No {noun} prices yet"), format!("poe.ninja has no {noun} prices yet."), None)] };
        match &t.flip {
            Flip::NoPool => vec![self.nothing(s, "no-pool", format!("No usable {noun} prices yet"), format!("poe.ninja has {noun} prices, but none this method can use yet."), None)],
            Flip::NoCost => { let colour = if let How::Harvest(c) = s.method.how { c } else { "" }; vec![self.nothing(s, "no-cost", format!("No {colour} lifeforce price yet"), format!("No {colour} Crystallised Lifeforce price yet, so the cost of a reroll is unknown."), Some(self.settings("lifeforce", '\u{f013}', "Lifeforce per item", ("market", "Lifeforce per item for Harvest rerolls"))))] }
            Flip::Range(l) if l.is_empty() => vec![self.nothing(s, "no-range", "Too few prices for a range".into(), format!("Too few priced {noun}s to show a range."), None)],
            Flip::Tribes(l) if l.is_empty() => vec![self.nothing(s, "no-tribes", "No Tattoo prices yet".into(), "poe.ninja has no tribe Tattoo prices yet.".into(), None)],
            Flip::Range(_) | Flip::Tribes(_) => self.table(s, t, w, cx).into(),
            _ if s.view == View::Odds => vec![self.odds(s, t)],
            _ if s.view == View::Rare => {
                let mut l: Vec<AnyElement> = self.rare_words(s, t).into_iter().collect();
                if t.rare.is_empty() { l.push(self.nothing(s, "none-rare", "None rare and cheap now".into(), format!("No exceptionally rare {noun} is cheap right now."), None)) } else { l.extend(self.table(s, t, w, cx)) }
                l
            }
            _ if t.buy.is_empty() => vec![self.nothing(s, "none-worth", "Nothing worth flipping".into(), format!("No {noun} is worth flipping this way right now."), None)],
            _ => self.table(s, t, w, cx).into(),
        }
    }
}
impl Body for FlipsWindow {
    const KIND: &'static str = KIND;
    fn spec(_: bool) -> Spec { Spec { title: "Flips", picture: Some(ART), width: 544., tall: Tall::Fits(0.75), least: (400., 260.) } }
    fn first(_: bool) -> Value { json!({ "wmTitle": "Flips", "anchor": { "pos": "tl", "x": 10, "y": 12 }, "tab": "buy", "sellDiscount": 0, "reroll": false, "hideUntraded": true }) }
    fn head(&mut self, _: &mut Window, _: &mut Context<Self>) -> Head { Head { updated: self.state().and_then(|s| s.at).map(|t| (t as i64, Age { fresh: 40, old: 180 })), ..Head::default() } }
    fn go(&mut self, to: &Value, _: &mut Window, _: &mut Context<Self>) { if to["tab"] == "tattoos" { self.table.top(); self.feature.act(Do::Show("tattoos")) } }
    fn shown(&mut self, seen: bool, _: &mut Context<Self>) { self.feature.act(Do::Look(seen)) }
    fn key(&mut self, e: &KeyDownEvent, w: &mut Window, cx: &mut Context<Self>) -> bool { self.table.key(e, w, cx) }
}
impl Render for FlipsWindow {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let root = div().flex().flex_col().flex_auto().min_h_0();
        let Some(s) = self.state() else { return root };
        let families = s.families.iter().map(|f| tab(f.id, f.label)).collect();
        let pick = self.turn(Do::Family);
        let methods: Vec<_> = s.family.methods.iter().map(|m| (m.how, m.label, None, ACCENT)).collect();
        let views = s.views();
        let (method, view) = (self.turn(Do::Method), self.turn(Do::View));
        let named: Vec<_> = views.iter().map(|v| (*v, s.view_name(*v), None, ACCENT)).collect();
        let views = (views.len() > 1).then(|| segmented("view", s.view, &named, view).min_h(woke_ui::look::row_height()));
        let tools = div().flex().flex_none().flex_wrap().items_center().gap(px(8.)).px(px(PAD)).py(px(8.)).border_b_1().border_color(LINE_SOFT).when(methods.len() > 1, |d| d.child(segmented("method", s.method.how, &methods, method).min_h(woke_ui::look::row_height()))).children(views);
        let to_weights = self.feature.clone();
        let weights = matches!(s.table.as_deref().map(|t| &t.flip), Some(Flip::Pool(_) | Flip::Range(_) | Flip::Tribes(_)));
        root.child(div().flex_none().px(px(8.)).pt(px(8.)).child(tabs("families", &s.family.id, families, woke_ui::look::art(false), pick, w, cx)))
            .when(methods.len() > 1 || s.views().len() > 1, |d| d.child(tools)).children(pages("families", self.verdict(&s).into_iter().map(IntoElement::into_any_element).chain(self.page(&s, w, cx)).collect(), w, cx))
            .child(div().flex().flex_none().items_center().gap(px(8.)).min_h(woke_ui::look::tall(30.)).border_t_1().border_color(LINE_SOFT).px(px(PAD)).py(px(4.))
                .child(chip(false).placed("source").flex_shrink(1.).min_w_0().child(icon('\u{f24e}', XS)).child(div().min_w_0().truncate().child(s.source())).tooltip(tip(s.source_title())))
                .when(weights, |d| d.child(button("weights").child(icon('\u{f1de}', XS)).child("Weights").on_click(move |_, _, _| to_weights.act(Do::Weights))))
                .child(div().flex_1()).child(age_light(s.at.map(|t| t as i64), s.at.is_none() && !s.league.is_empty(), (40, 180), "poe.ninja", w, cx)))
    }
}

/// Its icon in town: the best flip on hover, so a quick check opens no window.
pub struct FlipsIcon(pub Handle<Flips>);
impl FlipsIcon { fn state(&self, w: &World) -> Option<Arc<Shown>> { self.0.state().filter(|s| !s.poe2 && !w.poe2()) } }
impl Tool for FlipsIcon {
    fn id(&self) -> Id { "scarab-flip" }
    fn look(&self, w: &World) -> Look {
        let s = self.state(w);
        let best = s.as_ref().and_then(|s| s.best.as_ref());
        let copy = Choice { disabled: best.is_none(), ..Choice::new(best.map_or("Copy best supply".into(), |b| format!("Copy best supply: {}", short(&b.row.name))), "far fa-copy", "copy") };
        Look { wm_id: Some(w.window(KIND)), menu: vec![copy], ..Look::of(w.facts, self.id(), "Flips", s.as_ref().is_some_and(|s| s.at.is_some() && s.home)) }
    }
    fn card(&self, w: &World, ink: &Ink) -> AnyElement {
        let Some(s) = self.state(w) else { return div().into_any_element() };
        let d = ink.col(2.).px(ink.px(PAD)).pt(ink.px(2.)).pb(ink.px(6.)).num(ink.px(13.));
        let (Some(b), Some(says)) = (&s.best, s.best_line()) else { return d.text_color(DIM).child("Nothing worth flipping right now").into_any_element() };
        d.child(names(div().placed("best"), Named::new(b.row.item.to_string()).kind(Some(b.family.kind)), ink.popups(), Vec::new).child(format!("Best supply: {}", short(&b.row.name)))).child(woke_ui::parts::price::price_lines(&says, 13. * ink.z, false).text_color(DIM)).into_any_element()
    }
    fn act(&mut self, act: &str, _: &str, w: &mut World) {
        if act == "copy" && let Some(b) = self.state(w).and_then(|s| s.best.clone()) { w.note("scarab-flip", &format!("Copied {}", b.row.item), None); w.say(PlayEvent::Copy(b.row.item.to_string())) }
    }
    fn opened(&mut self, on: bool, _: &mut World) { self.0.act(Do::Card(on)) }
}
