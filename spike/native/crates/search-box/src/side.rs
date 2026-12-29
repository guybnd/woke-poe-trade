//! The right side: what there is to say of the picked row.
use crate::SearchBox;
use crate::acts::{pin_of, watched};
use crate::detail::{Altar, Conv, Detail, OnBase, Unique, Whose, amount, is_variant};
use crate::draw::*;
use crate::given::{Price, Range, Unid};
use crate::model::Want;
use crate::Event;
use gpui::{AnyElement, ClickEvent, Context, Div, SharedString, Stateful, Window, div, prelude::*, px};
use woke_core::Namespace;
use woke_net::prices::cards::{DropFacts, one_in_text};
use woke_net::related::beasts::{Recipe, short_beast};
use woke_net::related::made::ModLines;
use woke_net::related::unique::plain_line;
use woke_search::found::{Entry, What};
use woke_search::items::kind_label;
use woke_search_rows::Tip;
use woke_ui::look::{tall, wide as wider};
use woke_ui::parts::bits::{icon_button, keys, text_width};
use woke_ui::parts::look::*;
use woke_ui::parts::states::{chip, chip_button, delta};
use woke_ui::places::Placed as _;
use woke_ui::widgets::{button, tip, tip_acts};

/// Under this the past prices make room for the names.
const NARROW: f32 = 560.;
/// The same with Market's range beside them.
const NARROW_RANGE: f32 = 710.;
const CELL: f32 = 88.;
const CHANGE: f32 = 52.;
const BUTTONS: f32 = 50.;

/// As wide as an item's tooltip gets here, with what goes under it.
const OWN: f32 = 460.;
/// And what stands under it, whose lines are long.
const UNDER: f32 = 640.;

/// A tooltip drawn in place, kept while it's of the same thing.
pub(crate) struct InPlace { key: (String, Option<String>, Option<String>, u32), view: gpui::AnyView }

/// The share it moved by since then.
fn since(now: f64, then: Option<f64>) -> Option<f64> { then.filter(|t| *t > 0.).map(|t| now / t - 1.) }
/// The item a recipe makes, when it makes a kind of item: "A stack of 5 Orbs of Regret".
fn made_item(r: &Recipe) -> Option<String> {
    if r.g != "Create Currency Items" || r.r.to_lowercase().contains("random") { return None }
    let s = r.r.strip_prefix("A stack of ").map_or(&*r.r, |s| s.trim_start_matches(|c: char| c.is_ascii_digit()).trim_start());
    let s = s.strip_prefix("Orbs of ").map_or(s.to_string(), |s| format!("Orb of {s}"));
    Some(s.strip_suffix(" Orbs").map(|s| format!("{s} Orb")).unwrap_or(s))
}

/// A sign is no wider than it is; pictures are.
fn title_picture(e: &Entry) -> AnyElement {
    match &e.what { What::Card(c) if c.icon.starts_with("fa") => woke_ui::signs::sign(&c.icon, LG, FG), What::Do(d) => woke_ui::signs::sign(&d.icon, LG, FG), _ => picture_of(e, BIG) }
}

impl SearchBox {
    /// `room`: how wide its words can be.
    pub(crate) fn draw_side(&mut self, room: f32, w: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let e = self.model.entry().cloned();
        let d = self.detail.clone().filter(|d| e.as_ref().is_some_and(|e| e.id == d.id));
        // What there is to do with it stays in sight, whatever the rest is scrolled to.
        let bar = e.as_ref().and_then(|e| self.actions_bar(e, room, w, cx));
        let body: Vec<AnyElement> = match e {
            None => vec![],
            Some(e) => match e.what.clone() {
                What::Price(p) => {
                    let mut out = self.title_or_none(&e, Some(kind_label(&p.kind, &p.name)), d.as_deref());
                    if let Some(d) = &d {
                        out.push(self.price_rows(d, room, w, cx));
                        out.extend(self.own_tip(&e, d, room, w, cx));
                        out.extend(self.parts(&e, d, w, cx));
                        out.extend(d.conv.as_ref().map(|c| self.conv(c, &e)));
                    }
                    out
                }
                What::Item(_) => {
                    let mut out = self.title_or_none(&e, None, d.as_deref());
                    if let Some(d) = &d {
                        let why = self.given.as_ref().map(|g| g.prices_say()).filter(|s| matches!(s.0, Price::Loading | Price::Guesses | Price::None)).map_or("poe.ninja has no saved price for this.".to_string(), |s| format!("{}.", s.1));
                        out.push(div().text_color(DIM).child(format!("{why} {}", if d.checks { "Price check looks up live listings." } else { "Trade site lists it." })).into_any_element());
                        if d.has_table() { out.push(div().mt(px(8.)).child(self.price_rows(d, room, w, cx)).into_any_element()) }
                        out.extend(self.own_tip(&e, d, room, w, cx));
                        out.extend(self.parts(&e, d, w, cx));
                    }
                    out
                }
                What::Card(c) => self.draw_card(&e, &c, d.as_deref(), room, w, cx),
                What::Do(d) => vec![
                    self.title(&e, None), div().text_color(DIM).child(d.about.clone()).into_any_element(),
                    div().flex().mt(px(12.)).child(button("do").child(d.verb).on_click(cx.listener(|b, _, _, cx| b.run(cx)))).into_any_element(),
                ],
            },
        };
        div().relative().flex().flex_col().flex_1().min_h_0()
            .children(bar.map(|b| div().placed("side-actions").flex().flex_none().px(px(16.)).py(px(8.)).border_b_1().border_color(LINE_SOFT).child(b)))
            .child(div().relative().flex().flex_col().flex_1().min_h_0()
                .child(div().id("side").flex().flex_col().flex_1().min_h_0().px(px(16.)).py(px(12.)).body(MD).overflow_y_scroll().track_scroll(&self.side).children(body))).into_any_element()
    }
    /// An item's buttons, or a card's own.
    fn actions_bar(&self, e: &Entry, room: f32, w: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        match &e.what {
            What::Price(_) | What::Item(_) => Some(self.item_actions(e, None, room, w, cx)),
            What::Card(c) => match &c.item { Some(it) => Some(self.item_actions(e, Some(&it.db_name), room, w, cx)), None => self.card_actions(c, cx) },
            What::Do(_) => None,
        }
    }
    /// Its name, unless its own tooltip in the side says it. While that is read there is neither, so nothing jumps.
    pub(crate) fn title_or_none(&self, e: &Entry, kind: Option<String>, d: Option<&Detail>) -> Vec<AnyElement> {
        let says = match d { Some(d) => matches!(d.whose, Some(Whose::Unique | Whose::Base(_))), None => matches!(e.item(), Some(("UNIQUE", _))) };
        if says { vec![] } else { vec![self.title(e, kind)] }
    }

    // ---- the game's own tooltip ----

    /// The version of a gem the side is about: the one picked in the table, else the usual one to buy.
    fn gem_version(&self, d: &Detail, picked: Option<&str>) -> Option<String> {
        let has = |n: &str| d.lines.iter().find(|l| *l.item.variant == *n);
        picked.and_then(has).or_else(|| has("20/20")).or(d.lines.first()).map(|l| l.item.variant.to_string()).filter(|v| !v.is_empty())
    }
    /// The picked item's tooltip in its place, in the middle.
    pub(crate) fn own_tip(&mut self, e: &Entry, d: &Detail, room: f32, w: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        use woke_panel::item_tip::{Here, base_in_place, gem_in_place, in_place};
        let data = self.given.as_ref()?.data().clone();
        let whose = d.whose.as_ref()?;
        let wide = if matches!(whose, Whose::Gem(_)) { room } else { room.min(OWN) };
        let lit = e.mark.as_ref().map(|m| m.line.clone());
        let version = match whose {
            Whose::Unique => d.unique.as_ref().and_then(|u| self.drawn(u)).and_then(|v| v.name.clone()),
            Whose::Gem(_) => self.gem_version(d, self.over.as_deref().or(self.variant.as_deref())),
            Whose::Base(_) => None,
        };
        let key = (e.id.clone(), version.clone(), lit.clone(), wide as u32);
        if self.placed.as_ref().is_none_or(|p| p.key != key) {
            let view = match whose {
                Whose::Unique => {
                    let (u, v) = d.unique.as_ref().and_then(|u| Some((u, self.drawn(u)?)))?;
                    // PoE 2's versions are its bases, whose own line alone differs: nothing to make stand out.
                    let faint = if !self.model.poe2 && u.variants.iter().any(|v| !v.own.is_empty()) { v.implicits.iter().chain(&v.explicits).filter(|l| !v.own.contains(l)).cloned().collect() } else { vec![] };
                    let mods = ModLines { base: v.base.clone(), implicits: v.implicits.clone(), explicits: v.explicits.clone() };
                    in_place(&data, &Here { name: u.name.clone(), mods, foul: v.foul.clone(), kind: v.name.clone().filter(|_| !v.foul.is_empty()), level: v.level, exact: !v.shared, lit, faint }, wide, w, cx)
                }
                Whose::Base(name) => base_in_place(&data, name, wide, w, cx),
                Whose::Gem(name) => gem_in_place(name, version.as_deref(), wide, w, cx),
            }?;
            self.placed = Some(InPlace { key, view });
        }
        let view = self.placed.as_ref()?.view.clone();
        Some(div().placed("own-tip").flex().flex_none().justify_center().mt(px(12.)).child(view).into_any_element())
    }

    pub(crate) fn title(&self, e: &Entry, kind: Option<String>) -> AnyElement {
        let name = match &e.what { What::Card(c) => c.title.clone().unwrap_or_else(|| c.name.clone()), _ => e.name.clone() };
        let ink = match &e.what { What::Price(p) => ink(&p.kind), _ => FG };
        let d = div().placed("title").flex().flex_none().items_center().gap(px(8.)).mb(px(8.)).body(LG);
        maybe_about(d, named_of(e).as_ref(), &self.popups).child(title_picture(e)).child(div().min_w_0().text_color(ink).child(name))
            .children(kind.map(|k| note(k).flex_none())).into_any_element()
    }
    /// What isn't its prices, in the order each kind of row has it.
    fn parts(&self, e: &Entry, d: &Detail, w: &Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let mut out: Vec<AnyElement> = vec![];
        let base = (!d.on_base.is_empty()).then(|| self.on_base(&d.on_base, w, cx));
        let unique = d.unique.as_ref().and_then(|u| self.unique(u, d, e, cx));
        if matches!(e.what, What::Item(_)) { out.extend(base); out.extend(unique) } else { out.extend(unique); out.extend(base) }
        out.extend(d.altar.as_ref().map(|a| self.altar(a, cx)));
        out.extend(d.drops.as_ref().map(|f| self.drops(f, d, e, cx)));
        out
    }

    // ---- prices ----

    /// Market's range, and whether there's room for what things cost before.
    fn columns(&self, room: f32) -> (Option<Range>, bool) {
        let range = self.given.as_ref().and_then(|g| g.range());
        (range, room > if range.is_some() { NARROW_RANGE } else { NARROW } * woke_ui::look::widened())
    }
    /// As wide as its longest name and its numbers need: they stand beside each other.
    fn table_width(&self, d: &Detail, room: f32, trade: &[(String, AnyElement)], w: &Window) -> f32 {
        let (range, past) = self.columns(room);
        let size = f32::from(MD) * gpui::text_scale();
        let names = d.lines.iter().map(|l| text_width(&l.label, BODY, size, w) + if l.doubt.is_some() { 20. } else { 0. }).chain(trade.iter().map(|t| text_width(&t.0, BODY, size, w))).fold(110., f32::max);
        let (cells, changes) = (1 + if past { 2 + usize::from(range.is_some()) } else { 0 }, 2 + usize::from(range.is_some()));
        let numbers = wider(cells as f32 * CELL + changes as f32 * CHANGE + BUTTONS).as_f32() + 6. * (cells + changes + 2) as f32;
        (names + 24. + numbers).min(room)
    }
    pub(crate) fn price_rows(&mut self, d: &Detail, room: f32, w: &Window, cx: &mut Context<Self>) -> AnyElement {
        let trade = self.trade_rows(d, room, cx);
        let width = self.table_width(d, room, &trade, w);
        let (money, (range, past)) = (self.money(), self.columns(room));
        let word = |t: &'static str, n: f32| cell(n).child(caps(t));
        let says = |id: &'static str, n: f32, text: String, r: Range| cell(n).id(id).tooltip(tip(format!("{}, from the prices this app saves about every 30 minutes (the Market window's range)", r.long))).child(caps(text));
        let head = head("Variant").justify_between().gap(px(6.)).child(div().flex().flex_none().gap(px(6.)).child(word("Now", CELL))
            .when(past, |d| d.children(range.map(|r| says("range-ago", CELL, format!("{} ago", r.label), r))).child(word("24h ago", CELL)).child(word("7d ago", CELL)))
            .children(range.map(|r| says("range", CHANGE, r.label.into(), r))).child(word("24h", CHANGE)).child(word("7d", CHANGE)).child(cell(BUTTONS)));
        let lines = self.lines();
        let versions = d.unique.as_ref().filter(|u| u.variants.len() > 1);
        let shown = versions.and_then(|u| self.shown(u)).and_then(|v| v.name.clone()).or_else(|| self.gem_version(d, self.variant.as_deref()).filter(|_| matches!(d.whose, Some(Whose::Gem(_))) && d.lines.len() > 1));
        // The row under the pointer shows that version's tooltip, and a click keeps it.
        let shows = |sold: &str| match &d.whose {
            Some(Whose::Gem(_)) if d.lines.len() > 1 => Some(sold.to_string()),
            _ => versions?.variants.iter().filter_map(|v| v.name.clone()).find(|n| is_variant(sold, n)),
        };
        let rows = d.lines.iter().enumerate().map(|(i, l)| {
            let it = &l.item;
            let of = Tip { name: it.name.to_string(), kind: Some(it.kind.to_string()), variant: (!it.variant.is_empty()).then(|| it.variant.to_string()), ..Tip::default() };
            let then = self.then.get(&format!("{}\0{}", it.name, it.variant)).copied();
            let pinned = lines.pins.contains(&pin_of(it));
            let (pin, watch) = (it.clone(), it.clone());
            let star = watched(it, cx).map(|on| {
                let sign = if on { icon('\u{f005}', XS) } else { woke_ui::theme::outline_icon('\u{f005}', XS) };
                div().placed(("watch", i)).flex().flex_none().items_center().justify_center().size(px(20.)).rounded(px(2.)).cursor_pointer().text_color(if on { ACCENT } else { DIM }).hover(|s| s.bg(PANEL_2).text_color(FG)).child(sign)
                    .tooltip(tip(if on { "Stop watching" } else { "Watch price" })).on_click(cx.listener(move |b, _, _, cx| { cx.stop_propagation(); b.watch(&watch, !on, cx) }))
            });
            let line = row().placed(("price", i));
            // Its tooltip is under the table already.
            let line = if d.whose.is_some() { woke_ui::parts::item::with_menu(line, item_of(&of), &self.popups, Vec::new) } else { about(line, &of, &self.popups) };
            line.when(shown.as_ref().is_some_and(|n| is_variant(&it.variant, n)), |d| d.bg(PANEL_2))
                .when_some(shows(&it.variant), |d, v| d.cursor_pointer().hover(|s| s.bg(PANEL_2)).on_hover(self.points_at(v.clone(), cx)).on_click(cx.listener(move |b, _, _, cx| { b.variant = Some(v.clone()); cx.notify() })))
                .child(wide().flex().items_center().gap(px(5.)).child(div().min_w_0().truncate().child(l.label.clone()))
                    .children(l.doubt.clone().map(|t| div().placed(("doubt", i)).flex_none().text_color(WARN).child(icon('\u{f071}', XS)).tooltip(tip(t)))))
                .child(cell(CELL).child(money.price(Some(it.chaos), true)).children(l.thin.as_ref().map(|t| thin(format!("thin {i}"), t))))
                .when(past, |d| d.when(range.is_some(), |d| d.child(cell(CELL).opacity(0.75).child(money.price(then, true)))).child(cell(CELL).opacity(0.75).child(money.price(it.d1, true))).child(cell(CELL).opacity(0.75).child(money.price(it.d7, true))))
                .when(range.is_some(), |d| d.child(cell(CHANGE).child(delta(since(it.chaos, then)))))
                .child(cell(CHANGE).child(delta(since(it.chaos, it.d1)))).child(cell(CHANGE).child(delta(since(it.chaos, it.d7))))
                .child(cell(BUTTONS).gap(px(2.)).child(icon_button(("pin", i), '\u{f08d}', "Pin to compare").when(pinned, |d| d.text_color(ACCENT)).on_click(cx.listener(move |b, _, _, cx| { cx.stop_propagation(); b.pin(&pin, cx) }))).children(star))
        });
        div().flex().flex_col().flex_none().w(px(width)).child(head).children(rows).children(trade.into_iter().map(|t| t.1)).into_any_element()
    }
    /// What only trade prices: its versions, then unidentified copies. Its words too, for how wide the table is.
    fn trade_rows(&self, d: &Detail, room: f32, cx: &mut Context<Self>) -> Vec<(String, AnyElement)> {
        let all: Vec<String> = d.versions.iter().map(|v| v.1.clone()).collect();
        // One click asks for every version: they are there to be compared.
        let look = format!("Look up each on trade: {} searches, about {} seconds", all.len(), all.len() * 10);
        let mut rows: Vec<_> = d.versions.iter().enumerate().filter_map(|(i, (label, key))| self.trade_row(("version", i), label, key, "", &all, &look, room, cx)).collect();
        rows.extend(d.unid.as_ref().and_then(|n| self.trade_row(("unidentified", 0), "Unidentified on trade", n, "unidentified ", std::slice::from_ref(n), "Search trade for unidentified copies", room, cx)));
        rows
    }
    /// `asks`: what a click on its magnifier looks up.
    #[allow(clippy::too_many_arguments)]
    fn trade_row(&self, id: (&'static str, usize), label: &str, key: &str, kind: &str, asks: &[String], look: &str, room: f32, cx: &mut Context<Self>) -> Option<(String, AnyElement)> {
        let (g, (range, past)) = (self.given.as_ref()?, self.columns(room));
        let got = (g.unid)(key);
        let (at, says) = match got {
            Unid::Sells { listings, at, .. } if listings > 1 => (Some(at), format!("Middle of the cheapest {} of {listings} {kind}instant buyouts on trade.", listings.min(10))),
            Unid::Sells { at, .. } => (Some(at), format!("The only {kind}instant buyout on trade.")),
            Unid::TooFew => (None, format!("Too few {kind}instant buyouts on trade for a price.")),
            _ => (None, format!("{look}.")),
        };
        let price = match got {
            Unid::Sells { chaos, .. } => self.money().price(Some(chaos), true).into_any_element(),
            Unid::Asked => div().text_color(FAINT).child("…").into_any_element(),
            Unid::TooFew => div().text_color(DIM).child("Too few").into_any_element(),
            Unid::Unknown => {
                // The last asked for is looked up first.
                let asks: Vec<String> = asks.iter().rev().filter(|n| (g.unid)(n) == Unid::Unknown).cloned().collect();
                icon_button(id, '\u{f002}', look.to_string()).on_click(cx.listener(move |_, _, _, cx| for n in &asks { cx.emit(Event::Unid(n.clone())) })).into_any_element()
            }
        };
        let ago = at.filter(|t| *t > 0.).map(|t| woke_net::prices::units::ago_phrase(Some(t), woke_base::time::now_ms() as f64));
        let words = format!("{label} {}", ago.as_ref().map(|a| format!("· {a}")).unwrap_or_default());
        Some((words, row().placed((if id.0 == "version" { "version-row" } else { "unidentified-row" }, id.1)).tooltip(tip(says)).child(wide().flex().gap(px(4.)).child(label.to_string()).children(ago.map(|a| div().text_color(DIM).child(format!("· {a}")))))
            .child(cell(CELL).child(price)).when(past, |d| d.children(range.map(|_| cell(CELL))).child(cell(CELL)).child(cell(CELL))).children(range.map(|_| cell(CHANGE))).child(cell(CHANGE)).child(cell(CHANGE)).child(cell(BUTTONS)).into_any_element()))
    }
    pub(crate) fn conv(&self, c: &Conv, e: &Entry) -> AnyElement {
        const N: f32 = 90.;
        let poe2 = self.model.poe2;
        let text = |t: String| cell(N).num(MD).child(woke_ui::parts::price::price_text(&t, f32::from(MD), poe2));
        let (small, div_) = (c.rows.iter().any(|r| r.1.is_some()), c.rows.iter().any(|r| r.2.is_some()));
        let name = maybe_about(div().placed("conv").flex_none(), named_of(e).as_ref(), &self.popups).child(caps(c.name.clone()));
        div().flex().flex_col().flex_none().mt(px(12.)).max_w(wider(320.))
            .child(div().flex().items_center().gap(px(6.)).min_h(tall(24.)).border_b_1().border_color(LINE).child(wide().flex().child(name))
                .when(small, |d| d.child(cell(N).child(caps(if c.exalts { "Exalts" } else { "Chaos" })))).when(div_, |d| d.child(cell(N).child(caps("Divines")))))
            .children(c.rows.iter().map(|(n, small, div_)| row().child(wide().num(MD).child(amount(*n)))
                .children(small.map(|v| text(format!("{}{}", amount(v), if c.exalts { " ex" } else { "c" })))).children(div_.map(|v| text(format!("{} div", amount(v)))))))
            .children(c.per_divine.map(|n| note(format!("1 Divine Orb buys {}", amount(n))).mt(px(2.)))).into_any_element()
    }

    // ---- a unique ----

    /// The version picked, or the first the data has lines for.
    fn shown<'a>(&self, u: &'a Unique) -> Option<&'a crate::detail::Variant> { u.variants.iter().find(|v| self.variant.is_some() && v.name == self.variant).or_else(|| u.variants.iter().find(|v| !v.shared)).or(u.variants.first()) }
    /// The one its tooltip is of: the row under the pointer's, else the picked one.
    fn drawn<'a>(&self, u: &'a Unique) -> Option<&'a crate::detail::Variant> { u.variants.iter().find(|v| self.over.is_some() && v.name == self.over).or_else(|| self.shown(u)) }
    fn points_at(&self, name: String, cx: &Context<Self>) -> impl Fn(&bool, &mut Window, &mut gpui::App) + 'static + use<> {
        let this = cx.weak_entity();
        move |on, _, cx| {
            let _ = this.update(cx, |b, cx| {
                // The next row can say it's under the pointer before this one says it left.
                if *on { b.over = Some(name.clone()) } else if b.over.as_ref() == Some(&name) { b.over = None } else { return }
                cx.notify();
            });
        }
    }
    /// What its tooltip doesn't say, under it and as wide.
    pub(crate) fn unique(&self, u: &Unique, d: &Detail, e: &Entry, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (money, poe2) = (self.money(), self.model.poe2);
        let found = e.mark.as_ref().map(|m| m.line.as_str());
        let is_lit = |l: &str| found.is_some_and(|f| plain_line(l) == f);
        let part = || div().flex().flex_col().flex_none().gap(px(3.));
        // The table's rows show the priced versions; these are the rest.
        let rest: Vec<_> = u.variants.iter().enumerate().filter(|(_, v)| u.variants.len() > 1 && !v.name.as_ref().is_some_and(|n| d.lines.iter().any(|l| is_variant(&l.item.variant, n)))).collect();
        let now = self.shown(u);
        let mods = (!rest.is_empty()).then(|| part().child(head(format!("{}{}", if self.model.poe2 { "Bases" } else { "Versions" }, if rest.len() == u.variants.len() { "" } else { " with no poe.ninja price" }))).child(div().flex().flex_wrap().gap(px(4.)).my(px(2.)).children(rest.into_iter().map(|(i, x)| {
            let name = x.name.clone();
            chip_button(("variant", i), now.is_some_and(|v| std::ptr::eq(x, v))).when_some(name.clone(), |d, n| d.on_hover(self.points_at(n, cx))).child(x.name.clone().unwrap_or_default()).on_click(cx.listener(move |b, _, _, cx| { b.variant = name.clone(); cx.notify() }))
        }))));
        let foul = (!u.foulborn.is_empty()).then(|| {
            // The names stand in one column, as wide as the longest.
            let price = match u.foul_range { Some((low, high)) => money.range(low, high, true).ml_auto().into_any_element(), None => note("No poe.ninja price").into_any_element() };
            part().child(head("Foulborn").child(price)).children(u.foulborn.iter().enumerate().map(|(i, f)| {
                let on = self.foul.as_ref() == Some(&f.name);
                let pick = f.name.clone();
                div().placed(("foul", i)).flex().items_start().gap(px(12.)).px(px(4.)).py(px(3.)).rounded(px(2.)).border_1().cursor_pointer()
                    .map(|d| if on { d.border_color(MOD_FOULBORN).bg(PANEL_2) } else { d.border_color(gpui::transparent_black()).hover(|s| s.bg(PANEL_2)) })
                    .tooltip(tip(if on { "Trade site searches this Foulborn kind. Click to search the plain unique again" } else { "Pick to make Trade site search Foulborn copies" }))
                    .child(note(f.name.clone().unwrap_or_else(|| "Foulborn".into())).flex_none().w(wider(150.)).pt(px(1.)))
                    .child(wide().flex().flex_col().children(f.adds.iter().enumerate().map(|(n, l)| mod_line(("adds", n), l, MOD_FOULBORN, is_lit(l), poe2))).children(f.replaces.iter().enumerate().map(|(n, l)| mod_line(("replaces", n), l, DIM, false, poe2).line_through())))
                    .children(f.chaos.map(|c| money.price(Some(c), true)))
                    .on_click(cx.listener(move |b, _, _, cx| { b.foul = if on { None } else { Some(pick.clone()) }; cx.notify() }))
            }))
        });
        let vestigial = (!u.vestigial.is_empty()).then(|| part().child(head("Vestigial").child(note("Enshrouded and charged in Timeless Conflict, it drops another unique of its slot with this").min_w_0()))
            .children(u.vestigial.iter().enumerate().map(|(i, m)| div().flex().items_start().gap(px(8.)).when(u.vestigial.len() > 1, |d| d.child(note(if i == 0 { "One of" } else { "or" }).flex_none().w(wider(46.)).pt(px(1.))))
                .child(wide().flex().flex_col().children(m.iter().enumerate().map(|(n, l)| mod_line(("vestigial", i * 1000 + n), l, MOD_VESTIGIAL, is_lit(l), poe2)))))));
        let dust = u.dust.as_ref().map(|t| note(format!("Disenchants for {t} at item level 84")));
        if mods.is_none() && foul.is_none() && vestigial.is_none() && dust.is_none() { return None }
        Some(div().flex().flex_none().justify_center().mt(px(12.)).child(div().flex().flex_col().w_full().max_w(px(UNDER)).gap(px(12.)).children(mods).children(foul).children(vestigial).children(dust)).into_any_element())
    }

    // ---- what goes with it ----

    fn on_base(&self, all: &[OnBase], w: &Window, cx: &mut Context<Self>) -> AnyElement {
        let money = self.money();
        let names = all.iter().map(|u| text_width(&u.name, BODY, f32::from(MD) * gpui::text_scale(), w)).fold(140., f32::max);
        div().max_w(px(names + SMALL + 160.)).flex().flex_col().flex_none().mt(px(12.)).child(head("Uniques on this base").justify_between().child(caps("Price"))).children(all.iter().enumerate().map(|(i, u)| {
            let of = u.row.as_ref().and_then(named_of).unwrap_or_else(|| Tip::of(&u.name));
            let named = item_of(&of);
            let price = match u.row.as_ref().map(|r| &r.what) { Some(What::Price(p)) => money.range(p.low(), p.high(), true), _ => money.price(None, false) };
            let pick = u.row.clone();
            about(row().placed(SharedString::from(format!("on-base {i}"))), &of, &self.popups).child(woke_ui::parts::item::art(&named, SMALL, '\u{f128}')).child(wide().truncate().text_color(UNIQUE).child(u.name.clone())).child(price)
                .when_some(pick, |d, row| d.cursor_pointer().hover(|s| s.bg(PANEL_2)).on_click(cx.listener(move |b, _, _, cx| { b.model.pick_entry(&row); (b.moved, b.refocus) = (true, true); b.picked(cx) })))
        })).into_any_element()
    }
    fn altar(&self, a: &Altar, cx: &mut Context<Self>) -> AnyElement {
        const COST: f32 = 76.;
        let money = self.money();
        let price = |b: &str| self.given.as_ref()?.shelf.prices().of_ns("CAPTURED_BEAST", b);
        let me = a.me.as_deref().unwrap_or("");
        // 1 to 1.3, as wide as each other's words need.
        let first = || div().flex_grow(1.).flex_shrink(1.).flex_basis(px(0.)).min_w_0();
        let second = || div().flex_grow(1.3).flex_shrink(1.).flex_basis(px(0.)).min_w_0();
        let plus = || div().text_color(FAINT).child("+");
        let rows = a.recipes.iter().map(|(i, r)| {
            let (at, title) = (*i, r.title());
            let to = title.clone();
            let make = div().placed(SharedString::from(format!("recipe {at}"))).py(px(2.)).cursor_pointer().hover(|s| s.text_color(ACCENT)).child(title)
                .on_click(cx.listener(move |b, _, _, cx| b.type_in(&to, Some(Want::Id(format!("l:beast:{at}"))), cx)));
            let make = match made_item(r).filter(|n| is_item(n)) { Some(n) => about(make, &Tip::of(n), &self.popups), None => make.tooltip(tip(format!("{}: {}", r.g, r.r))) };
            let mut needs: Vec<AnyElement> = vec![];
            for b in r.others(me) {
                if !needs.is_empty() { needs.push(plus().into_any_element()) }
                let (chaos, go, buy) = (price(b), b.to_string(), b.to_string());
                let name = div().placed(SharedString::from(format!("beast {at} {b}"))).child(short_beast(b).to_string());
                let name = if chaos.is_some() { name.text_color(ACCENT).cursor_pointer().hover(|s| s.underline()).on_click(cx.listener(move |x, _, _, cx| x.type_in(&go.clone(), Some(Want::Beast(go.clone())), cx))) } else { name };
                needs.push(about(div().placed(SharedString::from(format!("needs {at} {b}"))), &Tip::of(b).kind("Beast"), &self.popups).flex().flex_none().items_center().gap(px(4.)).child(name).child(money.price(chaos, true).opacity(0.75))
                    .child(icon_button(SharedString::from(format!("buy {at} {b}")), '\u{f002}', format!("Search trade for {b}")).on_click(cx.listener(move |x, _, _, cx| x.trade_beast(&buy, cx)))).into_any_element());
            }
            match r.red.filter(|n| *n > 0) {
                Some(n) => { if !needs.is_empty() { needs.push(plus().into_any_element()) } needs.push(div().text_color(DIM).child(format!("{n} red beast")).into_any_element()) }
                None if needs.is_empty() => needs.push(div().text_color(DIM).child("This beast alone").into_any_element()),
                None => {}
            }
            row().gap(px(8.)).child(first().child(make)).child(second().flex().flex_wrap().items_center().gap_x(px(6.)).gap_y(px(2.)).body(SM).children(needs)).child(cell(COST).child(money.price(r.cost(price), false)))
        });
        div().flex().flex_col().flex_none().mt(px(12.))
            .child(div().flex().items_center().gap(px(8.)).min_h(tall(24.)).border_b_1().border_color(LINE).child(first().child(caps(a.heading.clone()))).child(second().child(caps(if a.me.is_some() { "Also needs" } else { "Needs" }))).child(cell(COST).child(caps("Beasts"))))
            .children(rows).when(!a.note.is_empty(), |d| d.child(note(a.note.clone()).mt(px(4.)))).into_any_element()
    }
    fn drops(&self, f: &DropFacts, d: &Detail, e: &Entry, cx: &mut Context<Self>) -> AnyElement {
        const SOURCES: [(&str, &str); 2] = [("Divcord", "Divcord: the community sheet of where each card drops, verified by players"), ("Prohibited Library", "Prohibited Library: each card's drop weight, behind every 1 in N here")];
        let line = if f.disabled { "No longer drops".into() } else { [f.level.map(|l| format!("Area level {l}+")), f.one_in.map(|n| format!("{} stacked decks", one_in_text(n)))].into_iter().flatten().collect::<Vec<_>>().join(" · ") };
        let maps = f.maps.iter().enumerate().map(|(i, m)| {
            let label = m.label().to_string();
            let chance = m.one_in.map(|n| { let says = format!("{}: how many of {label}'s own cards it takes, on average, to get this one (by drop weight)", one_in_text(n));
                div().placed(("chance", i)).ml(px(4.)).body(SM).underline().text_decoration_1().child(one_in_text(n)).tooltip(tip(says)) });
            about(chip(false).placed(("map", i)), &Tip::of(&m.name), &self.popups).child(label).children(m.tier.map(|t| div().ml(px(4.)).body(SM).child(format!("T{t}")))).children(chance)
        });
        let none = (f.maps.is_empty() && f.other.is_empty()).then(|| note(if f.disabled { "Not in the game right now." } else { "Divcord has no verified source for this card yet." }));
        let name = d.info.as_ref().map_or(e.name.clone(), |i| i.ref_name.clone());
        div().flex().flex_col().flex_none().gap(px(3.)).mt(px(12.)).child(head("Drops in").when(!line.is_empty(), |d| d.child(note(line))))
            .child(div().flex().flex_wrap().items_center().gap(px(4.)).my(px(2.)).children(maps)).children(f.other.iter().map(|o| div().child(o.clone()))).children(none)
            .child(div().flex().items_center().justify_between().gap(px(8.)).mt(px(2.))
                .child(div().flex().flex_wrap().gap(px(4.)).children(SOURCES.iter().map(|(name, says)| chip(false).placed(*name).child(*name).tooltip(tip(*says)))))
                .child(button("divcord").child(icon('\u{f35d}', XS)).child("Divcord").tooltip(tip("Open this card on Divcord")).on_click(cx.listener(move |b, _, _, cx| { b.refocus = true; woke_ui::open_link(&woke_search::answers::card_page(&name), cx) })))).into_any_element()
    }

    // ---- an item's buttons ----

    /// `db`: what the database site's button says, a PoE 2 card's.
    /// On one row: where they don't fit they go without their keys, which the foot says too, then without their signs, then only the first has words.
    fn item_actions(&self, e: &Entry, db: Option<&str>, room: f32, w: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let mut less = 0;
        while less < 3 && natural(self.item_buttons(e, db, less, cx), w, cx) > room { less += 1 }
        self.item_buttons(e, db, less, cx).into_any_element()
    }
    fn item_buttons(&self, e: &Entry, db: Option<&str>, less: u8, cx: &mut Context<Self>) -> Div {
        let Some(it) = self.picked_item() else { return div() };
        // A button's sign, words and keys, as much of them as there is room for.
        let inside = |d: Stateful<Div>, sign: char, words: &'static str, key: Option<&str>, first: bool| {
            let bare = less > 2 && !first;
            d.when(bare, |d| d.px(px(8.))).when(less < 2 || bare, |d| d.child(icon(sign, XS))).when(!bare, |d| d.child(words)).children(key.filter(|_| less < 1).map(keys))
        };
        let sep = || div().flex_none().w(px(1.)).h(tall(20.)).mx(px(4.)).bg(LINE_STRONG);
        let act = |d: Stateful<Div>, says: String, key: Option<&str>| d.tooltip(tip_acts(says, vec![], key.map(|k| SharedString::from(k.to_string()))));
        let name = &it.name;
        let trade = if it.checks { button("trade") } else { primary("trade") };
        let trade_key = if it.checks { "Alt + Enter" } else { "Enter" };
        let craft = self.craft_key().map(|key| {
            let base = it.info.as_ref().is_some_and(|i| i.namespace != Namespace::Unique);
            let says = format!("Try currency on {name} in Craft{}.", if base { ": a Normal one at item level 82" } else { "" });
            inside(act(button("craft"), says, Some(&key).filter(|k| !k.is_empty()).map(|k| &**k)), '\u{f6e3}', "Craft", None, false).on_click(cx.listener(|b, e: &ClickEvent, w, cx| b.craft(Some(clicked(e, w)), cx)))
        });
        let db = db.unwrap_or("poedb").to_string();
        let market = matches!(&e.what, What::Price(_)) && self.given.as_ref().is_some_and(|g| g.market);
        let shown = match &e.what { What::Price(p) => p.name.to_string(), _ => name.clone() };
        let small = |id: &'static str, sign: char| button(id).px(px(8.)).child(icon(sign, XS));
        div().flex().flex_1().min_w_0().flex_wrap().items_center().gap(px(4.))
            .when(it.checks, |d| d.child(inside(act(primary("check"), "Price it from live listings, here in the overlay.".into(), Some("Enter")), '\u{f51e}', "Price check", Some("Enter"), true).on_click(cx.listener(|b, e: &ClickEvent, w, cx| b.check(Some(clicked(e, w)), cx)))))
            .child(inside(act(trade, format!("Search the trade site for {name}."), Some(trade_key)), '\u{f362}', "Trade site", Some(trade_key), !it.checks).on_click(cx.listener(|b, _, _, cx| b.trade(cx))))
            .children(craft)
            .child(sep())
            .child(act(small("stash", '\u{f49e}'), "Find it in your stash.".into(), Some("Ctrl + F")).on_click(cx.listener(|b, _, _, cx| b.stash(cx))))
            // The wiki and the database go by the game's own record of it.
            .when(it.info.is_some() || self.card_item().is_some(), |d| d
                .child(small("wiki", '\u{f02d}').tooltip(tip("Open the PoE wiki page.")).on_click(cx.listener(|b, _, _, cx| b.wiki(cx))))
                .child(small("database", '\u{f1c0}').tooltip(tip(format!("Open the {db} page."))).on_click(cx.listener(|b, _, _, cx| b.database(cx)))))
            .child(act(button("copy"), "Copy the name.".into(), Some("Ctrl + Shift + C")).px(px(8.)).child(woke_ui::theme::outline_icon('\u{f0c5}', XS)).on_click(cx.listener(|b, _, _, cx| b.copy_name(cx))))
            .when(market, |d| d.child(small("market", '\u{f201}').tooltip(tip("Show it in the Market window.")).on_click(cx.listener(move |_, _, _, cx| cx.emit(Event::Market(shown.clone()))))))
    }
}
