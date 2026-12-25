//! A gem's other versions with their poe.ninja prices, and "Vaal it?".
use woke_ui::parts::moves::Folds as _;
use woke_ui::places::Placed as _;
use super::by_name::version_tip;
use super::item_menu::Named;
use super::item_tip::inspect::with_menu;
use super::Panel;
use super::chips::{alpha, card, coined, coined_or_none, pill, signed, tone};
use gpui::{AnyElement, Context, Div, SharedString, div, linear_color_stop, linear_gradient, prelude::*, px, relative};
use woke_core::parser::meta::ItemCategory;
use woke_net::prices::gems::{self, GemForms, GemVersion, VaalEv, VersionRange, VersionRow, chance, percent};
use woke_price::gem::{Version, VersionFields};
use woke_ui::theme::*;
use woke_ui::widgets::tip;

pub(crate) struct Gem {
    forms: GemForms,
    count: usize,
    rows: Vec<VersionRow>,
    range: Option<VersionRange>,
    vaal: Option<VaalEv>,
    /// The filters the gem was copied with, which its own row puts back.
    copied: VersionFields,
    /// The version last clicked and what it set: "searched" while the filters stay so.
    clicked: Option<(String, VersionFields)>,
}

/// Named by its form too: both have a "20/20".
fn key_of(v: &GemVersion) -> String {
    format!("{}{}", if v.is.vaal { "V" } else { "" }, v.key)
}

impl Panel {
    pub(crate) fn price_gem(&mut self) {
        if self.item.category != Some(ItemCategory::Gem) { return }
        let Some(market) = &self.market else { return };
        let book = market.prices.book();
        let filters = &self.preset().filters;
        let before = self.extras.gem.as_ref();
        let Some(forms) = before.map(|g| g.forms.clone()).or_else(|| GemForms::of(&self.data, &self.item)) else { return };
        // poe.ninja's rows are of the league picked for prices only.
        let list = if book.league == filters.trade.league { gems::versions_of(&book, &forms, &self.item) } else { vec![] };
        self.extras.gem = Some(Gem {
            count: list.len(), rows: gems::table(&list), range: gems::range(&list), vaal: gems::vaal_ev(&list, gems::vaal_orb(&book), forms.vaal.is_some()), forms,
            copied: before.map_or_else(|| VersionFields::of(filters), |g| g.copied.clone()), clicked: before.and_then(|g| g.clicked.clone()),
        });
    }
    fn searched(&self, g: &Gem) -> Option<String> {
        g.clicked.as_ref().filter(|(_, set)| *set == VersionFields::of(&self.preset().filters)).map(|c| c.0.clone())
    }

    /// Sets level, quality, corrupted and form to the version, and searches once.
    pub(crate) fn search_gem(&mut self, key: &str, cx: &mut Context<Self>) {
        let Some(g) = &self.extras.gem else { return };
        if self.searched(g).as_deref() == Some(key) { return }
        let Some(v) = g.rows.iter().flat_map(|r| r.cells.iter().flatten()).find(|v| key_of(v) == key) else { return };
        let f = &self.preset().filters;
        let set = if v.own { g.copied.clone() } else {
            VersionFields::searching(f, &Version {
                level: f64::from(v.is.level), quality: f64::from(v.is.quality), corrupted: v.is.corrupted, is_vaal: v.is.vaal, base: &g.forms.base, vaal: g.forms.vaal.as_deref(),
            })
        };
        let key = key_of(v);
        set.clone().put(&mut self.preset_mut().filters);
        if let Some(g) = &mut self.extras.gem { g.clicked = Some((key, set)) }
        self.changed(cx);
        self.search(false, false, cx);
    }

    pub(crate) fn gem_strip(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let g = self.extras.gem.as_ref().filter(|g| g.count > 1 && !self.by_exchange())?;
        let (rates, poe2, open) = (self.rates(), self.data.is_poe2(), self.kit.folds.is_open("gem-versions"));
        let price = |c: f64| coined(&rates, c, 11.5, 16., poe2);
        let head = div().placed("gem-fold").folds(open).flex().items_center().gap(px(5.)).py(px(1.)).text_color(DIM).cursor_pointer().hover(|s| s.text_color(FG))
            .child(div().w(px(8.)).flex().justify_center().child(icon(if open { '\u{f078}' } else { '\u{f054}' }, px(8.))))
            .child(div().text_color(FG).child(format!("{} versions", g.count)))
            .on_click(cx.listener(|this, _, _, cx| { this.kit.folds.toggle("gem-versions"); cx.notify() }))
            .when_some(g.range.filter(|_| !open), |d, r| {
                let span = format!("{} to {}", rates.price(r.low), rates.price(r.high));
                let title = r.own.map_or(span.clone(), |own| format!("{span}, yours {}", rates.price(own)));
                d.child(div().flex().items_center().gap(px(6.)).child(price(r.low))
                    .child(div().placed("gem-range").relative().w(px(72.)).h(px(4.)).rounded(px(2.)).bg(linear_gradient(90., linear_color_stop(c(0x3d3220), 0.), linear_color_stop(c(0x8a6d36), 1.)))
                        .children(r.at.map(|at| div().absolute().left(relative(at as f32)).top(px(-3.)).bottom(px(-3.)).ml(px(-1.)).w(px(2.)).rounded(px(1.)).bg(GOLD_HI)
                            .shadow(vec![shadow(0., 0., 4., 0., ACCENT, false)])))
                        .tooltip(tip(title)))
                    .child(price(r.high))
                    .children(r.own.map(|own| div().flex().items_center().gap(px(3.)).text_size(XS).text_color(FAINT).child("yours").child(coined(&rates, own, 11., 16., poe2)))))
            });
        Some(div().flex().flex_col().items_start().gap(px(2.)).mb(px(8.)).label(SM).child(head).when(open, |d| d.child(self.gem_table(g, cx))).into_any_element())
    }

    fn gem_table(&self, g: &Gem, cx: &mut Context<Self>) -> Div {
        let (rates, poe2) = (self.rates(), self.data.is_poe2());
        let cols = if g.rows.iter().any(|r| r.cells[2].is_some()) { 3 } else { 2 };
        let has_own = g.rows.iter().any(|r| r.own);
        let searched = self.searched(g);
        let cell = || div().px(px(6.)).py(px(2.)).flex().items_center();
        let lead = || cell().w(px(76.)).flex_none();
        let last = || cell().w(px(76.)).flex_none().justify_end();
        let head = div().flex().w_full().label(MD).text_color(FAINT).border_b_1().border_color(LINE)
            .child(lead().py(px(1.)).child("Lv / Q"))
            .children(["Clean", "Corrupted", "Vaal"][..cols].iter().map(|t| cell().py(px(1.)).flex_1().justify_end().child(*t)))
            .child(last().placed("gem-vs").h_full().when(has_own, |d| d.tooltip(tip("vs yours: the row's best price minus your gem's"))));
        let rows = g.rows.iter().map(|r| {
            let is = |v: &GemVersion| searched.as_deref() == Some(key_of(v).as_str());
            let words: Vec<&str> = [(r.own, "yours"), (r.cells.iter().flatten().any(is), "searched")].into_iter().filter(|w| w.0).map(|w| w.1).collect();
            let name: SharedString = format!("{}/{}", r.level, r.quality).into();
            let cells: Vec<AnyElement> = r.cells[..cols].iter().enumerate().map(|(i, v)| {
                let Some(v) = v else { return cell().flex_1().into_any_element() };
                let (key, on) = (key_of(v), is(v));
                let gem = if v.is.vaal { g.forms.vaal.as_ref().unwrap_or(&g.forms.base) } else { &g.forms.base };
                let note = if on { "The search below" } else if v.own { "Click to search your gem again (1 trade search)" } else { "Click to search this version (1 trade search)" };
                let ink = if on || v.own { GOLD_HI } else if i > 0 { MOD_CORRUPTED } else { FG };
                cell().placed(SharedString::from(key.clone())).flex_1().justify_end().rounded(px(2.)).cursor_pointer().text_color(ink)
                    .hover(|s| s.bg(CHIP_GROUND).shadow(vec![shadow(0., 0., 0., 1., LINE_STRONG, true)]))
                    .child(div().when(on, |d| d.px(px(4.)).rounded(px(2.)).bg(ACCENT_SOFT).shadow(vec![shadow(0., 0., 0., 1., FRAME_HI, true)])).child(coined(&rates, v.chaos, 11.5, 16., poe2)))
                    .tooltip(with_menu(version_tip(&self.data, gem.ref_name.clone(), &v.key, note)))
                    .map(|d| self.with_name_menu(d, Named::Item(gem.ref_name.clone())))
                    .on_click(cx.listener(move |this, _, _, cx| this.search_gem(&key, cx))).into_any_element()
            }).collect();
            div().flex().w_full().items_center().border_b_1().border_color(LINE_SOFT).when(r.first_of_level, |d| d.border_t_1().border_color(LINE))
                .child(lead().placed(name.clone()).text_color(if r.own { GOLD_HI } else { FG }).when(r.own, |d| d.shadow(vec![shadow(2., 0., 0., 0., ACCENT, true)]))
                    .child(name).when(!words.is_empty(), |d| d.tooltip(tip(words.join(", ")))))
                .children(cells)
                .child(last().text_size(XS).children(r.delta.filter(|_| !r.own).map(|d| div().text_color(tone(d)).child(signed(&rates, d)))))
        }).collect::<Vec<_>>();
        div().w_full().flex().flex_col().child(head).children(rows)
    }

    fn vaal(&self) -> Option<&VaalEv> {
        self.extras.gem.as_ref().filter(|_| !self.by_exchange())?.vaal.as_ref()
    }
    pub(crate) fn vaal_chip(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let r = self.vaal()?;
        let unsure = r.unpriced > 0.;
        let good = !unsure && r.profit >= 0.;
        let price = format!("{}{}", signed(&self.rates(), r.profit), if unsure { "?" } else { "" });
        Some(pill("vaal").relative().when(good, |d| d.bg(alpha(0.12, UP)).border_color(alpha(0.55, UP)))
            .child(self.spot("vaal")).child(format!("Vaal {}/{}", r.start.0, r.start.1))
            .child(div().num(SM).bold().text_color(if unsure { DIM } else if good { UP } else { DOWN }).child(price))
            .on_hover(cx.listener(|this, on: &bool, _, cx| this.hover_on("vaal", *on, cx))).into_any_element())
    }
    pub(crate) fn vaal_card(&self) -> Option<AnyElement> {
        let r = self.vaal()?;
        let (rates, poe2) = (self.rates(), self.data.is_poe2());
        let start = format!("{}/{}", r.start.0, r.start.1);
        let price = |c: Option<f64>| coined_or_none(&rates, c, 11.5, 16., poe2);
        let small = |t: String| div().text_size(XS).text_color(FAINT).child(t);
        let line = |a: AnyElement, b: String, p: AnyElement, d: AnyElement| div().flex().items_center()
            .child(div().flex_1().min_w_0().px(px(4.)).py(px(2.)).child(a)).child(div().w(px(50.)).flex_none().whitespace_nowrap().text_right().px(px(4.)).num(SM).child(b))
            .child(div().w(px(52.)).flex_none().flex().justify_end().px(px(4.)).child(p)).child(div().w(px(60.)).flex_none().whitespace_nowrap().text_right().px(px(4.)).num(SM).child(d));
        let delta = |d: f64| div().text_color(tone(d)).child(signed(&rates, d)).into_any_element();
        let word = |t: &'static str| div().child(t).into_any_element();
        let part = |w: f64, colour| div().h_full().w(relative(w as f32)).bg(colour);
        Some(card(368.)
            .child(div().flex().flex_wrap().items_baseline().gap(px(6.)).child(div().label(MD).child("Vaal it?"))
                .child(div().num(SM).bold().text_color(if r.profit >= 0. { UP } else { DOWN }).child(signed(&rates, r.profit)))
                .child(div().flex().items_center().gap(px(3.)).text_color(DIM).child("avg").child(price(Some(r.ev))).child("vs").child(price(Some(r.now))).child(format!("for a clean {start}"))))
            .child(div().flex().gap(px(1.)).h(px(8.)).rounded(px(1.)).overflow_hidden().child(part(r.gain, UP)).child(part(r.same, LINE_STRONG)).child(part(r.lose, DOWN)))
            .child(div().flex().justify_between().text_size(XS).text_color(FAINT).child(div().text_color(UP).child(format!("{} gain", percent(r.gain))))
                .child(format!("{} about the same", percent(r.same))).child(div().text_color(DOWN).child(format!("{} lose", percent(r.lose)))))
            .child(div().flex().flex_col()
                .child(line(word("Outcome"), "Chance".into(), word("Price"), div().child(format!("vs {start}")).into_any_element()).text_size(XS).text_color(FAINT).border_b_1().border_color(LINE))
                .children(r.outcomes.iter().map(|o| {
                    let name = div().flex().flex_wrap().text_color(FG).child(o.label.clone())
                        .children(o.est.as_ref().map(|e| div().text_size(XS).text_color(FAINT).child(format!("\u{a0}· {e}"))));
                    line(name.into_any_element(), chance(o.chance), price(o.chaos).into_any_element(), o.delta.map_or_else(|| div().into_any_element(), delta)).text_color(DIM).border_b_1().border_color(LINE_SOFT)
                }))
                .child(line(word("Average, minus 1 Vaal Orb"), String::new(), price(Some(r.ev)).into_any_element(), delta(r.profit)).border_t_1().border_color(LINE)))
            .when(r.unpriced > 0., |d| d.child(div().text_size(XS).text_color(WARN).child(format!("{} of outcomes have no poe.ninja price and count as 0.", percent(r.unpriced)))))
            .child(small(format!("Always assumes a clean {start} gem, whatever yours is. A lost level counts as a corrupted level 1.")))
            .child(small("Community odds, 25% each: no change, Vaal form, level ±1, quality ±1 to 10 (max 23). poe.ninja prices.".into()))
            .into_any_element())
    }
}
