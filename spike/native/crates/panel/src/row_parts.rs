//! What some rows and lists have beside the plain mod: the quality tag, roll
//! signs, a support gem's choice, an anointment's oils, the lines with no
//! filter, and the tip at the list's foot.
use super::Panel;
use super::files;
use super::ninja::key_cap;
use gpui::{AnyElement, Context, Div, PathBuilder, SharedString, Stateful, canvas, div, point, prelude::*, px, relative};
use std::collections::HashMap;
use woke_core::Namespace;
use woke_core::parser::q20::trade_max_quality;
use woke_core::parser::stats::RollGeneration;
use woke_net::prices::book::Query;
use woke_net::prices::units::{CurrencyValue, display_rounding};
use woke_price::actions::can_exclude;
use woke_price::hints::{Hints, MOD_KEYS};
use woke_price::look::order::Line;
use woke_price::look::unknown;
use woke_price::*;
use woke_ui::text_input::show_number;
use woke_ui::theme::*;
use woke_ui::widgets::{chip, item_picture, picture, tip};

/// The anointments' oils: their pictures, and what they cost together.
pub(crate) type Oils = HashMap<Vec<String>, (Vec<String>, Option<CurrencyValue>)>;

/// The tip at the list's foot, in this window.
#[derive(Default, Clone, Copy, PartialEq)]
pub(crate) enum TipLine { #[default] Unasked, On, Off }

const ORANGE: gpui::Rgba = c(0xf6ad55);

/// What a mercenary's skill row says about its links. As FilterModifierLinks.vue.
#[derive(Debug, PartialEq)]
pub(crate) struct Links { pub six: bool, pub skill_on: bool, pub supports: Vec<(Option<i64>, bool)> }
impl Links {
    pub fn of(g: &FilterGroup) -> Option<Links> {
        if g.kind != GroupKind::Mercenary { return None }
        let on = !g.meta.disabled;
        let gems: Vec<_> = g.stats.iter().filter_map(|s| Some((s.mercenary.as_ref()?.tier.map(|t| t as i64), on && !s.disabled))).collect();
        let six = gems.len() == 5;
        // A ruled-out support asks for the full link too.
        let asked = g.stats.iter().any(|s| !s.disabled && ((s.not && six) || s.trade_id.first().is_some_and(|t| t == "item.mercenary_6link")));
        Some(Links { six, skill_on: on && asked, supports: gems })
    }
}

impl Panel {
    fn hints(&self) -> Hints {
        // Beside the games' folders: both share the tips.
        let kept = self.kit.kept();
        Hints::at(kept.parent().unwrap_or(kept).join("hints.json"))
    }
    /// The player did what the tip says, or closed it.
    pub(crate) fn retire_tip(&mut self) {
        // A window with no market is only there to warm up.
        if self.tip_line == TipLine::Off || self.market.is_none() { return }
        self.tip_line = TipLine::Off;
        self.hints().retire(MOD_KEYS);
    }
    /// Ctrl + click a mod, Alt + click, right-click. Counted once for each window opened.
    pub(crate) fn tip_line(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let rows: Vec<&FilterOrGroup> = self.layout.lines.iter().filter_map(|l| match l { Line::Row { at, .. } => self.stats().get(*at), _ => None }).collect();
        if rows.len() < 2 || self.tour.is_up() || self.market.is_none() { return None }
        let excludable = rows.iter().any(|r| matches!(r, FilterOrGroup::Row(f) if can_exclude(f)));
        if self.tip_line == TipLine::Unasked { self.tip_line = if self.hints().take(MOD_KEYS) { TipLine::On } else { TipLine::Off } }
        if self.tip_line == TipLine::Off { return None }
        let keys = |keys: &[&'static str]| div().flex().gap(px(3.)).mx(px(1.)).children(keys.iter().map(|k| key_cap(*k)).collect::<Vec<_>>()).into_any_element();
        let mut line = vec![keys(&["Ctrl", "Click"])];
        // A word each, so it wraps as text does.
        let say = |line: &mut Vec<AnyElement>, words: &'static str| line.extend(words.split(' ').map(|w| div().child(w).into_any_element()));
        say(&mut line, "a mod: search only it \u{b7}");
        if excludable { line.push(keys(&["Alt", "Click"])); say(&mut line, "leave it out \u{b7}") }
        line.push(keys(&["Right-click"]));
        say(&mut line, "always tick it");
        Some(div().flex().items_center().gap(px(8.)).px(px(12.)).py(px(5.)).border_t_1().border_color(LINE_STRONG).bg(c(0x1d1a16)).num(XS).line_height(relative(1.5)).text_color(FG)
            .child(div().flex_none().size(px(15.)).flex().items_center().justify_center().rounded_full().border_1().border_color(ACCENT).text_color(ACCENT).label(XS).bold().line_height(px(13.)).child("i"))
            .child(div().flex_1().min_w_0().flex().flex_wrap().items_center().gap_x(px(3.)).children(line))
            .child(div().id("tip-gone").flex_none().px(px(2.)).text_size(MD).line_height(relative(1.)).text_color(DIM).cursor_pointer().hover(|s| s.text_color(FG)).child("\u{d7}")
                .tooltip(tip("Don't show this tip again")).on_click(cx.listener(|this, _, _, cx| { this.retire_tip(); cx.notify() })))
            .into_any_element())
    }

    /// "Q20" on defences and DPS, whose numbers the trade site compares at that quality.
    pub(crate) fn compared_at(&self, f: &StatFilter) -> Option<AnyElement> {
        const COMPARED: [&str; 6] = ["item.armour", "item.evasion_rating", "item.energy_shield", "item.ward", "item.total_dps", "item.physical_dps"];
        if !f.trade_id.first().is_some_and(|t| COMPARED.contains(&t.as_str())) { return None }
        let q = show_number(trade_max_quality(&self.item));
        Some(div().id(("compared", f.id.0 as usize)).flex_none().ml(px(8.)).mr(px(4.)).px(px(4.)).border_1().border_color(LINE).rounded(px(2.)).body(XS).line_height(relative(1.3)).text_color(DIM).whitespace_nowrap()
            .tooltip(tip(format!("Compared at {q}% quality, as the trade site does."))).child(format!("Q{q}")).into_any_element())
    }

    /// How the mod's roll was changed: a Volatile Vaal Orb, a Reflecting Mist, or an increase.
    pub(crate) fn roll_signs(f: &StatFilter, catalysed: bool) -> Vec<AnyElement> {
        let sign = f.sources.iter().find_map(|s| match s.stat.roll.as_ref()?.generation? {
            RollGeneration::Volatile => Some("VolatileVaalOrb.png"),
            RollGeneration::Reflecting => Some("ReflectingMist.png"),
            RollGeneration::Legacy => None,
        });
        let more = !catalysed && f.sources.iter().any(|s| s.modifier.info.roll_incr.is_some_and(|n| n != 0.) && s.stat.roll.as_ref().is_some_and(|r| !r.unscalable));
        sign.into_iter().chain(more.then_some("increased.png")).map(|file| picture(file, 20.)).collect()
    }

    /// Whether a mercenary's support gem has to be there, or can be the one missing.
    pub(crate) fn support_choice(&self, f: &StatFilter, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (id, now) = (f.id, f.option.filter(|_| f.tag == FilterTag::MercenarySupport)?);
        Some(div().flex().flex_none().items_center().gap(px(4.)).children([("Req", 1.), ("N-1", 0.)].into_iter().map(|(word, value)| {
            chip((word, id.0 as usize), now == value).h(px(20.)).px(px(7.)).line_height(px(18.)).child(word).on_click(cx.listener(move |this, _, _, cx| {
                cx.stop_propagation();
                if let Some(r) = this.row_mut(id) { (r.disabled, r.option) = (now == value && !r.disabled, Some(value)) }
                this.changed(cx);
            }))
        })).into_any_element())
    }

    fn group_of(&self, id: RowId) -> Option<&FilterGroup> {
        self.stats().iter().find_map(|s| match s { FilterOrGroup::Group(g) if g.meta.id == id => Some(g), _ => None })
    }
    /// The arrow that opens a group without ticking it.
    pub(crate) fn fold_arrow(&self, id: RowId, cx: &mut Context<Self>) -> Option<AnyElement> {
        let open = self.group_of(id)?.expanded;
        Some(div().id(("fold", id.0 as usize)).flex_none().px(px(4.)).cursor_pointer().text_color(DIM).hover(|s| s.text_color(FG))
            .child(icon(if open { '\u{f078}' } else { '\u{f054}' }, px(10.)))
            .on_click(cx.listener(move |this, _, _, cx| { cx.stop_propagation(); this.edit(cx, |p| p.fold_group(id)) }))
            .into_any_element())
    }
    /// A mercenary's skill and the supports linked to it: gold for a top one, ringed when searched.
    pub(crate) fn gem_links(&self, id: RowId) -> Option<AnyElement> {
        let links = Links::of(self.group_of(id)?)?;
        let ring = |on: bool, d: Div| div().size(px(14.)).flex_none().flex().items_center().justify_center().when(on, |r| r.border_1().border_color(FG)).child(d);
        let (six, gold) = (links.six, c(0xecc94b));
        let skill = div().relative().size(px(12.)).flex().items_center().justify_center()
            .child(canvas(|_, _, _| (), move |b, _, w, _| {
                let mid = b.center();
                let mut p = PathBuilder::fill();
                p.move_to(point(mid.x, b.top()));
                p.line_to(point(b.right(), mid.y));
                p.line_to(point(mid.x, b.bottom()));
                p.line_to(point(b.left(), mid.y));
                p.close();
                if let Ok(p) = p.build() { w.paint_path(p, gpui::Hsla::from(if six { gold } else { c(0x718096) })) }
            }).absolute().size_full())
            .when(six, |d| d.child(div().relative().num(px(9.)).line_height(px(12.)).text_color(c(0)).child("6")));
        Some(div().relative().flex().flex_none().items_center().gap(px(5.))
            .child(div().absolute().left(px(4.)).right(px(4.)).top(px(6.)).h(px(2.)).bg(c(0x4a5568)))
            .child(ring(links.skill_on, skill))
            .children(links.supports.iter().map(|(tier, on)| ring(*on, div().size(px(10.)).rounded_full()
                .bg(match tier { Some(3) => gold, Some(4) => c(0xb7791f), _ => c(0x4a5568) })).rounded_full()))
            .into_any_element())
    }

    /// The boxes' words, and × to empty both.
    pub(crate) fn box_help(f: &StatFilter, min: bool) -> String {
        let Some(r) = &f.roll else { return String::new() };
        match (min, if min { r.min } else { r.max }) {
            (true, None) => "Search minimum: empty, so any value matches.".into(),
            (true, Some(v)) => {
                let under = if v < r.value { format!(" It starts a little under this item's {} so close rolls show too.", show_number(r.value)) } else { String::new() };
                format!("Search minimum: listings need at least {}.{under}", show_number(v))
            }
            (false, None) => "Search maximum: empty, so no upper limit.".into(),
            (false, Some(v)) => format!("Search maximum: listings need at most {}.", show_number(v)),
        }
    }
    pub(crate) fn empty_boxes(&self, f: &StatFilter, cx: &mut Context<Self>) -> Option<Stateful<Div>> {
        let id = f.id;
        f.roll.as_ref().filter(|r| r.min.is_some() || r.max.is_some())?;
        Some(div().id(("any-value", id.0 as usize)).absolute().top_0().bottom_0().right(relative(1.)).w(px(19.)).flex().items_center().justify_center()
            .bg(ca(0x0a0806, 0.9)).border_1().border_color(LINE).rounded_l(px(4.)).text_color(ACCENT).num(MD).line_height(relative(1.)).cursor_pointer().hover(|s| s.text_color(c(0xffffff)))
            .invisible().group_hover("boxes", |s| s.visible())
            .tooltip(tip("Any value: empty both boxes")).child("\u{d7}")
            .on_click(cx.listener(move |this, _, _, cx| {
                cx.stop_propagation();
                if let Some(r) = this.row_mut(id) {
                    r.disabled = false;
                    if let Some(roll) = &mut r.roll { (roll.min, roll.max) = (None, None) }
                }
                this.changed(cx);
            })))
    }

    /// Prices the oils of every anointment the item has.
    pub(crate) fn price_oils(&mut self) {
        let named: Vec<Vec<String>> = self.presets.presets.iter().flat_map(|p| &p.stats).map(|s| &s.head().oils).filter(|o| !o.is_empty()).cloned().collect();
        if named.is_empty() { return self.oils.clear() }
        let (book, rates) = (self.market.as_ref().map(|m| m.prices.book()), self.rates());
        self.oils = named.into_iter().filter_map(|oils| {
            let icons = oils.iter().map(|o| Some(self.data.items_by_ref(Namespace::Item, o)?.first()?.icon.to_string())).collect::<Option<Vec<_>>>()?;
            let cost: Option<f64> = oils.iter().map(|o| Some(book.as_ref()?.find(&Query::item(o))?.row.chaos)).sum();
            Some((oils, (icons, cost.map(|c| rates.auto_currency(&[c])))))
        }).collect();
    }
    /// An anointment's oils and their price.
    pub(crate) fn oil_price(&self, f: &StatFilter) -> Option<AnyElement> {
        let (icons, cost) = self.oils.get(&f.oils)?;
        let text = cost.as_ref().map_or("?".into(), |v| format!("{} {}", display_rounding(v.min, false), v.currency));
        Some(div().flex().flex_none().items_center().gap(px(4.)).children(icons.iter().map(|i| item_picture(i, 32.)))
            .child(icon('\u{f061}', px(14.)).px(px(4.)).text_color(c(0x718096)))
            .child(div().body(px(14.)).whitespace_nowrap().text_color(if cost.as_ref().is_some_and(|v| v.currency == "div") { c(0xe4c29a) } else { FG }).child(text)).into_any_element())
    }

    pub(crate) fn has_unknown(&self) -> bool { !unknown::listed(&self.item).is_empty() }
    /// Which lines the trade site just has no filter for; the rest look like a warning.
    pub(crate) fn load_unknown(&mut self, cx: &mut Context<Self>) {
        if !self.has_unknown() || self.item.rarity != Some(woke_core::parser::item::ItemRarity::Unique) { return }
        let file = if self.data.is_poe2() { &files::NO_TRADE2 } else { &files::NO_TRADE };
        file.want(cx, move |this: &mut Panel, _| if let Some(known) = file.get() {
            this.no_trade = unknown::listed(&this.item).iter().map(|l| unknown::is_no_trade(&this.item, l, &known.lines)).collect();
        });
    }
    pub(crate) fn unknown_lines(&self) -> Vec<AnyElement> {
        unknown::listed(&self.item).iter().enumerate().map(|(i, line)| {
            let plain = self.no_trade.get(i) == Some(&true);
            let grey = c(0x718096);
            div().flex().flex_col().px(px(6.)).py(px(8.)).border_b_1().border_color(c(0x4a5568))
                .child(div().flex().items_center().pb(px(4.)).child(div().flex_none().w(px(20.)).when(!plain, |d| d.child(icon('\u{f071}', px(13.)).text_color(ORANGE))))
                    .child(div().id(("unknown", i)).min_w_0().truncate().label(px(14.)).line_height(px(16.)).tooltip(tip(line.text.clone())).child(SharedString::from(line.text.clone()))))
                .child(div().ml(px(20.)).flex().label(px(12.)).line_height(px(12.)).text_color(grey).child(format!("{} \u{2014}\u{a0}", line.kind.as_str())).child(if plain {
                    div().id(("no-filter", i)).tooltip(tip("The trade site has no filter for this line. It comes with the unique, so searching by its name already covers it.")).child("no trade filter").into_any_element()
                } else { div().text_color(ORANGE).child("Not recognized modifier").into_any_element() }))
                .into_any_element()
        }).collect()
    }
}
