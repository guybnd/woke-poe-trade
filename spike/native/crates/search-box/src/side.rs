//! The right side: what there is to say of the picked row.
use crate::SearchBox;
use crate::acts::{pin_of, watched};
use crate::detail::{Altar, Conv, Detail, OnBase, Unique, amount, is_variant};
use crate::draw::*;
use crate::given::{Price, Range, Unid};
use crate::model::Want;
use crate::Event;
use gpui::{AnyElement, ClickEvent, Context, Div, SharedString, Stateful, Window, div, prelude::*, px};
use woke_core::Namespace;
use woke_net::prices::cards::{DropFacts, one_in_text};
use woke_net::related::beasts::{Recipe, short_beast};
use woke_net::related::unique::plain_line;
use woke_search::found::{Entry, What};
use woke_search::items::kind_label;
use woke_search_rows::Tip;
use woke_ui::look::{tall, wide as wider};
use woke_ui::parts::bits::{ghost, icon_button, keys};
use woke_ui::parts::item::Named;
use woke_ui::parts::look::*;
use woke_ui::parts::scrollbar::scrollbar;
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
        let body: Vec<AnyElement> = match e {
            None => vec![],
            Some(e) => match e.what.clone() {
                What::Price(p) => {
                    let mut out = vec![self.title(&e, Some(kind_label(&p.kind, &p.name)))];
                    if let Some(d) = &d {
                        out.push(self.price_rows(d, room, cx));
                        out.extend(self.unid_row(d, room, cx));
                        out.extend(self.parts(&e, d, cx));
                        out.extend(d.conv.as_ref().map(|c| self.conv(c, &e)));
                    }
                    out.push(self.item_actions(&e, None, cx));
                    out
                }
                What::Item(_) => {
                    let mut out = vec![self.title(&e, None)];
                    if let Some(d) = &d {
                        let why = self.given.as_ref().map(|g| g.prices_say()).filter(|s| matches!(s.0, Price::Loading | Price::Guesses | Price::None)).map_or("poe.ninja has no saved price for this.".to_string(), |s| format!("{}.", s.1));
                        out.push(div().text_color(DIM).child(format!("{why} {}", if d.checks { "Price check looks up live listings." } else { "Trade site lists it." })).into_any_element());
                        out.extend(self.parts(&e, d, cx));
                    }
                    out.push(self.item_actions(&e, None, cx));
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
            .child(div().id("side").flex().flex_col().flex_1().min_h_0().px(px(16.)).py(px(12.)).body(MD).overflow_y_scroll().track_scroll(&self.side).children(body))
            .child(scrollbar("side-bar", &self.side, w, cx)).into_any_element()
    }

    pub(crate) fn title(&self, e: &Entry, kind: Option<String>) -> AnyElement {
        let name = match &e.what { What::Card(c) => c.title.clone().unwrap_or_else(|| c.name.clone()), _ => e.name.clone() };
        let ink = match &e.what { What::Price(p) => ink(&p.kind), _ => FG };
        let d = div().placed("title").flex().flex_none().items_center().gap(px(8.)).mb(px(8.)).body(LG);
        maybe_about(d, named_of(e).as_ref(), &self.popups).child(title_picture(e)).child(div().min_w_0().text_color(ink).child(name))
            .children(kind.map(|k| note(k).flex_none())).into_any_element()
    }
    /// What isn't its prices, in the order each kind of row has it.
    fn parts(&self, e: &Entry, d: &Detail, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let mut out: Vec<AnyElement> = vec![];
        let base = (!d.on_base.is_empty()).then(|| self.on_base(&d.on_base, cx));
        let unique = d.unique.as_ref().map(|u| self.unique(u, e, cx));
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
    pub(crate) fn price_rows(&self, d: &Detail, room: f32, cx: &mut Context<Self>) -> AnyElement {
        let (money, (range, past)) = (self.money(), self.columns(room));
        let word = |t: &'static str, n: f32| cell(n).child(caps(t));
        let says = |id: &'static str, n: f32, text: String, r: Range| cell(n).id(id).tooltip(tip(format!("{}, from the prices this app saves about every 30 minutes (the Market window's range)", r.long))).child(caps(text));
        let head = head("Variant").justify_between().gap(px(6.)).child(div().flex().flex_none().gap(px(6.)).child(word("Now", CELL))
            .when(past, |d| d.children(range.map(|r| says("range-ago", CELL, format!("{} ago", r.label), r))).child(word("24h ago", CELL)).child(word("7d ago", CELL)))
            .children(range.map(|r| says("range", CHANGE, r.label.into(), r))).child(word("24h", CHANGE)).child(word("7d", CHANGE)).child(cell(BUTTONS)));
        let lines = self.lines();
        let shown = d.unique.as_ref().filter(|u| u.variants.len() > 1).and_then(|u| self.shown(u)).and_then(|v| v.name.clone());
        let rows = d.lines.iter().enumerate().map(|(i, l)| {
            let it = &l.item;
            let of = Tip { name: it.name.to_string(), kind: Some(it.kind.to_string()), variant: (!it.variant.is_empty()).then(|| it.variant.to_string()), ..Tip::default() };
            let then = self.then.get(&format!("{}\0{}", it.name, it.variant)).copied();
            let pinned = lines.pins.contains(&pin_of(it));
            let (pin, watch) = (it.clone(), it.clone());
            let star = watched(it, cx).map(|on| {
                let sign = if on { icon('\u{f005}', XS) } else { woke_ui::theme::outline_icon('\u{f005}', XS) };
                div().placed(("watch", i)).flex().flex_none().items_center().justify_center().size(px(20.)).rounded(px(2.)).cursor_pointer().text_color(if on { ACCENT } else { DIM }).hover(|s| s.bg(PANEL_2).text_color(FG)).child(sign)
                    .tooltip(tip(if on { "Stop watching" } else { "Watch price" })).on_click(cx.listener(move |b, _, _, cx| b.watch(&watch, !on, cx)))
            });
            about(row().placed(("price", i)), &of, &self.popups).when(shown.as_ref().is_some_and(|n| is_variant(&it.variant, n)), |d| d.bg(PANEL_2))
                .child(wide().flex().items_center().gap(px(5.)).child(div().min_w_0().truncate().child(l.label.clone()))
                    .children(l.doubt.clone().map(|t| div().placed(("doubt", i)).flex_none().text_color(WARN).child(icon('\u{f071}', XS)).tooltip(tip(t)))))
                .child(cell(CELL).child(money.price(Some(it.chaos), true)).children(l.thin.as_ref().map(|t| thin(format!("thin {i}"), t))))
                .when(past, |d| d.when(range.is_some(), |d| d.child(cell(CELL).opacity(0.75).child(money.price(then, true)))).child(cell(CELL).opacity(0.75).child(money.price(it.d1, true))).child(cell(CELL).opacity(0.75).child(money.price(it.d7, true))))
                .when(range.is_some(), |d| d.child(cell(CHANGE).child(delta(since(it.chaos, then)))))
                .child(cell(CHANGE).child(delta(since(it.chaos, it.d1)))).child(cell(CHANGE).child(delta(since(it.chaos, it.d7))))
                .child(cell(BUTTONS).gap(px(2.)).child(icon_button(("pin", i), '\u{f08d}', "Pin to compare").when(pinned, |d| d.text_color(ACCENT)).on_click(cx.listener(move |b, _, _, cx| b.pin(&pin, cx)))).children(star))
        });
        div().flex().flex_col().flex_none().child(head).children(rows).into_any_element()
    }
    pub(crate) fn unid_row(&self, d: &Detail, room: f32, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (name, g, (range, past)) = (d.unid.clone()?, self.given.as_ref()?, self.columns(room));
        let (had, says) = match (g.unid)(&name) {
            Unid::Sells { chaos, listings, at } => (Some((chaos, at)), format!("Middle of the cheapest 10 of {listings} unidentified instant buyouts on trade.")),
            _ => (None, "One trade search for unidentified copies.".to_string()),
        };
        let price = match (g.unid)(&name) {
            Unid::Sells { chaos, .. } => self.money().price(Some(chaos), true).into_any_element(),
            Unid::Asked => div().text_color(FAINT).child("…").into_any_element(),
            Unid::Unknown => icon_button("unid", '\u{f002}', "Search trade for unidentified copies").on_click(cx.listener(move |_, _, _, cx| cx.emit(Event::Unid(name.clone())))).into_any_element(),
        };
        let ago = had.filter(|h| h.1 > 0.).map(|h| woke_net::prices::units::ago_phrase(Some(h.1), woke_base::time::now_ms() as f64));
        Some(row().placed("unidentified").tooltip(tip(says)).child(wide().flex().gap(px(4.)).child("Unidentified on trade").children(ago.map(|a| div().text_color(DIM).child(format!("· {a}")))))
            .child(cell(CELL).child(price)).when(past, |d| d.children(range.map(|_| cell(CELL))).child(cell(CELL)).child(cell(CELL))).children(range.map(|_| cell(CHANGE))).child(cell(CHANGE)).child(cell(CHANGE)).child(cell(BUTTONS)).into_any_element())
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

    /// The variant whose mods show: the picked one, or the first.
    fn shown<'a>(&self, u: &'a Unique) -> Option<&'a crate::detail::Variant> { u.variants.iter().find(|v| self.variant.is_some() && v.name == self.variant).or(u.variants.first()) }
    fn unique(&self, u: &Unique, e: &Entry, cx: &mut Context<Self>) -> AnyElement {
        let money = self.money();
        let found = e.mark.as_ref().map(|m| m.line.as_str());
        let is_lit = |l: &str| found.is_some_and(|f| plain_line(l) == f);
        let part = || div().flex().flex_col().flex_none().gap(px(3.));
        let many = u.variants.len() > 1;
        let mods = self.shown(u).map(|v| {
            let chips = many.then(|| div().flex().flex_wrap().gap(px(4.)).my(px(2.)).children(u.variants.iter().enumerate().map(|(i, x)| {
                let name = x.name.clone();
                chip_button(("variant", i), std::ptr::eq(x, v)).child(x.name.clone().unwrap_or_default()).on_click(cx.listener(move |b, _, _, cx| { b.variant = name.clone(); cx.notify() }))
            })));
            part().child(head("Mods").when(many, |d| d.child(note(format!("{} variants", u.variants.len()))))).children(chips)
                .when(!v.priced, |d| d.child(note("poe.ninja has no price for this variant.")))
                .children(v.implicits.iter().map(|l| mod_line(l, MAGIC, is_lit(l))))
                .when(!v.implicits.is_empty() && !v.explicits.is_empty(), |d| d.child(div().h(px(1.)).my(px(2.)).bg(LINE_SOFT)))
                // Lines every variant has are dimmed, so this one's own stand out.
                .children(v.explicits.iter().map(|l| mod_line(l, MAGIC, is_lit(l)).when(many && !v.own.contains(l) && !is_lit(l), |d| d.opacity(0.6))))
        });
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
                    .child(wide().flex().flex_col().children(f.adds.iter().map(|l| mod_line(l, MOD_FOULBORN, is_lit(l)))).children(f.replaces.iter().map(|l| mod_line(l, DIM, false).line_through())))
                    .children(f.chaos.map(|c| money.price(Some(c), true)))
                    .on_click(cx.listener(move |b, _, _, cx| { b.foul = if on { None } else { Some(pick.clone()) }; cx.notify() }))
            }))
        });
        let vestigial = (!u.vestigial.is_empty()).then(|| part().child(head("Vestigial").child(note("Enshrouded and charged in Timeless Conflict, it drops another unique of its slot with this").min_w_0().truncate()))
            .children(u.vestigial.iter().enumerate().map(|(i, m)| div().flex().items_start().gap(px(8.)).when(u.vestigial.len() > 1, |d| d.child(note(if i == 0 { "One of" } else { "or" }).flex_none().w(wider(36.)).pt(px(1.))))
                .child(wide().flex().flex_col().children(m.iter().map(|l| mod_line(l, MOD_VESTIGIAL, is_lit(l))))))));
        let facts = self.shown(u).map(|v| v.facts.join(" · ")).filter(|f| !f.is_empty()).map(note);
        let drop = u.restricted.as_ref().map(|t| {
            let text = format!("Restricted drop. {t}");
            let red = gpui::HighlightStyle { color: Some(MOD_CORRUPTED.into()), ..Default::default() };
            div().body(SM).text_color(DIM).child(gpui::StyledText::new(text).with_highlights([(0.."Restricted drop.".len(), red)]))
        });
        div().flex().flex_col().flex_none().gap(px(12.)).mt(px(12.)).children(mods).children(foul).children(vestigial).children(facts).children(drop).into_any_element()
    }

    // ---- what goes with it ----

    fn on_base(&self, all: &[OnBase], cx: &mut Context<Self>) -> AnyElement {
        let money = self.money();
        div().flex().flex_col().flex_none().mt(px(12.)).child(head("Uniques on this base").justify_between().child(caps("Price"))).children(all.iter().enumerate().map(|(i, u)| {
            let of = u.row.as_ref().and_then(named_of).unwrap_or_else(|| Tip::of(&u.name));
            let named = Named::new(of.name.clone()).kind(of.kind.clone()).variant(of.variant.clone());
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
            .children(rows).child(note(a.note.clone()).mt(px(4.))).into_any_element()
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
    pub(crate) fn item_actions(&self, e: &Entry, db: Option<&str>, cx: &mut Context<Self>) -> AnyElement {
        let Some(it) = self.picked_item() else { return div().into_any_element() };
        let sign = |c: char| icon(c, XS);
        let sep = || div().flex_none().w(px(1.)).h(tall(20.)).mx(px(4.)).bg(LINE_STRONG);
        let act = |d: Stateful<Div>, says: String, key: Option<&str>| d.tooltip(tip_acts(says, vec![], key.map(|k| SharedString::from(k.to_string()))));
        let name = &it.name;
        let trade = if it.checks { button("trade") } else { primary("trade") };
        let trade_key = if it.checks { "Alt + Enter" } else { "Enter" };
        let craft = self.craft_key().map(|key| {
            let base = it.info.as_ref().is_some_and(|i| i.namespace != Namespace::Unique);
            let says = format!("Try currency on {name} in Craft{}.", if base { ": a Normal one at item level 82" } else { "" });
            act(button("craft"), says, Some(&key).filter(|k| !k.is_empty()).map(|k| &**k)).child(sign('\u{f6e3}')).child("Craft").when(!key.is_empty(), |d| d.child(keys(&key))).on_click(cx.listener(|b, e: &ClickEvent, w, cx| b.craft(Some(clicked(e, w)), cx)))
        });
        let db = db.unwrap_or("poedb").to_string();
        let market = matches!(&e.what, What::Price(_)) && self.given.as_ref().is_some_and(|g| g.market);
        let shown = match &e.what { What::Price(p) => p.name.to_string(), _ => name.clone() };
        div().flex().flex_none().flex_wrap().items_center().gap(px(4.)).mt(px(12.))
            .when(it.checks, |d| d.child(act(primary("check"), "Price it from live listings, here in the overlay.".into(), Some("Enter")).child(sign('\u{f51e}')).child("Price check").child(keys("Enter")).on_click(cx.listener(|b, e: &ClickEvent, w, cx| b.check(Some(clicked(e, w)), cx)))))
            .child(act(trade, format!("Search the trade site for {name}."), Some(trade_key)).child(sign('\u{f362}')).child("Trade site").child(keys(trade_key)).on_click(cx.listener(|b, _, _, cx| b.trade(cx))))
            .children(craft)
            // The wiki and the database go by the game's own record of it.
            .when(it.info.is_some() || self.card_item().is_some(), |d| d.child(sep())
                .child(button("wiki").child(sign('\u{f02d}')).child("Wiki").tooltip(tip("Open the PoE wiki page.")).on_click(cx.listener(|b, _, _, cx| b.wiki(cx))))
                .child(button("database").child(sign('\u{f1c0}')).child(db.clone()).tooltip(tip(format!("Open the {db} page."))).on_click(cx.listener(|b, _, _, cx| b.database(cx)))))
            .child(sep())
            .child(act(button("stash"), "Search your stash for it.".into(), Some("Ctrl + F")).child(sign('\u{f49e}')).child("Find in stash").on_click(cx.listener(|b, _, _, cx| b.stash(cx))))
            .child(act(button("copy"), "Copy the name.".into(), Some("Ctrl + Shift + C")).px(px(6.)).child(woke_ui::theme::outline_icon('\u{f0c5}', XS)).on_click(cx.listener(|b, _, _, cx| b.copy_name(cx))))
            .when(market, |d| d.child(div().flex_1()).child(ghost("market").child(sign('\u{f201}')).child("Market").tooltip(tip("Show it in the Market window.")).on_click(cx.listener(move |_, _, _, cx| cx.emit(Event::Market(shown.clone()))))))
            .into_any_element()
    }
}
