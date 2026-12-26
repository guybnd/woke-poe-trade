//! What a Nightmare Map is worth in each of the five maps it opens: profit bars,
//! the fragment by map grid, and the Templar Vaults (today's NightmareStrip.vue).
use woke_ui::parts::moves::Folds as _;
use woke_ui::places::Placed as _;
use super::{BOSS_RUNS, Panel, tool_on};
use super::maps::*;
use super::ninja::{price_text, segments};
use gpui::{AnyElement, Context, FontWeight, Render, SharedString, Window, div, prelude::*, px, relative};
use std::sync::Arc;
use woke_core::GameData;
use woke_net::js;
use woke_boss_runs::nightmare::{Column, Facts, RewardRow, VaultBlock};
use woke_net::prices::units::Rates;
use woke_ui::look;
use woke_ui::theme::*;
use woke_ui::widgets::{item_picture, tip};

const TYPICAL: &str = "~ = the estimated typical pick: the best of four offers, no weights are published.";
const TYPICAL_HELP: &str = "~ typical is the best of four offers.\n\u{2022} No reward weights are published\n\u{2022} Unpriced rewards count as nothing\n\u{2022} Gems at level 1";
const VARIES: &str = "Varies: no one price. Unpriced rewards count as nothing in ~ typical.";

fn chaos(rates: &Rates, n: Option<f64>) -> String { n.map_or("\u{2014}".into(), |n| rates.price(n)) }
fn signed(rates: &Rates, n: f64) -> String {
    if n == 0. { return rates.price(0.) }
    format!("{}{}", if n > 0. { '+' } else { '\u{2212}' }, rates.price(n.abs()))
}
fn worth(rates: &Rates, col: &Column) -> gpui::Div {
    let text = col.profit.map_or_else(|| chaos(rates, Some(col.loot)), |p| signed(rates, p));
    price_text(&text, 11., false).semibold().text_color(if col.worth() >= 0. { UP } else { DOWN })
}

/// "~80%", without the mark where it is no estimate.
fn share(pct: &str, estimate: bool) -> String { format!("{}{pct}%", if estimate { "~" } else { "" }) }

/// The picture of an item known only by its name.
fn art(data: &GameData, name: &str, size: f32) -> Option<AnyElement> {
    use woke_core::Namespace::*;
    [Item, Unique, Gem, DivinationCard].into_iter().find_map(|ns| data.items_by_ref(ns, name)?.first().map(|i| i.icon.clone())).map(|i| item_picture(&i, size))
}

fn reward_row(data: &Arc<GameData>, panel: Option<&Panel>, rates: &Rates, i: usize, r: &RewardRow, fit: bool) -> gpui::Stateful<gpui::Div> {
    let unique = r.reward.kind == "unique";
    let named = r.reward.icon.as_deref().or(r.reward.items.first().map(|i| i.name.as_str()));
    let picture = named.and_then(|n| art(data, n, 20.)).unwrap_or_else(|| div().size(px(20.)).flex().items_center().justify_center()
        .child(icon(if unique { '\u{f70b}' } else { '\u{f1b2}' }, px(14.))).when(unique && named.is_none(), |d| d.text_color(UNIQUE)).into_any_element());
    div().placed(("reward", i)).flex().items_center().gap(px(8.)).min_h(px(28.)).whitespace_nowrap().when(i > 0, |d| d.border_t_1().border_color(LINE_SOFT))
        .child(picture)
        .child(div().flex_1().flex().items_center().gap(px(6.)).pr(px(if fit { 8. } else { 16. })).when(fit, |d| d.min_w_0().overflow_hidden())
            .child(div().placed("words").when(fit, |d| d.min_w_0().truncate()).map(|d| match (&r.reward.items[..], panel) {
                // The picture may only stand for it: a tooltip and a menu are for a reward that is that one item.
                ([one], Some(p)) => p.names_item(d, one.name.clone()),
                ([one], None) => d.tooltip(super::by_name::name_tip(data, one.name.clone())),
                _ => d.tooltip(tip(r.reward.text.clone())),
            }).child(r.reward.text.clone()))
            .when(r.reward.rare, |d| d.child(div().flex_none().px(px(3.)).text_size(XS).text_color(UNIQUE).border_1().border_color(UNIQUE).rounded(px(2.)).child("rare"))))
        .child(match r.price {
            Some(p) => price_text(&rates.price(p), if fit { 11. } else { 11.5 }, false).into_any_element(),
            None => div().placed("varies").flex_none().min_w(px(17.)).text_center().bold().text_color(FAINT).tooltip(tip(VARIES)).child("\u{b7}").into_any_element(),
        })
}

/// A vault's rewards, on hovering its name.
struct VaultCard { data: Arc<GameData>, rates: Rates, vault: VaultBlock }
impl Render for VaultCard {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let v = &self.vault;
        woke_ui::widgets::framed(div().max_w(px(520.)).px(px(10.)).pt(px(7.)).pb(px(8.)).body(SM).text_color(FG)
            .child(div().flex().items_baseline().gap(px(8.)).pb(px(4.)).mb(px(2.)).border_b_1().border_color(LINE).whitespace_nowrap()
                .child(div().label(MD).text_color(GOLD).child(v.name.clone())).child(div().text_color(DIM).child(v.quadrant.clone())).child(div().flex_1())
                .child(div().pl(px(16.)).flex().gap(px(3.)).italic().child("~").child(price_text(&chaos(&self.rates, v.typical), 11.5, false)).child("typical")))
            .children(v.rewards.iter().enumerate().map(|(i, r)| reward_row(&self.data, None, &self.rates, i, r, false)))
            .child(div().mt(px(4.)).pt(px(4.)).border_t_1().border_color(LINE).text_size(XS).text_color(DIM).children(TYPICAL_HELP.split('\n').map(|l| div().child(l)))))
    }
}

impl Panel {
    /// Opening the worth folds the map's mods, and the other way round.
    pub(crate) fn open_nightmare(&mut self, open: bool, cx: &mut Context<Self>) {
        self.kit.maps.fold(NIGHTMARE, open);
        self.maps.shut = open;
        cx.notify();
    }

    pub(crate) fn nightmare_strip(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let f = self.maps.nightmare.clone().filter(|_| self.is_nightmare() && tool_on(BOSS_RUNS))?;
        let best = f.columns.first()?;
        let rates = self.parts.as_ref()?.about.rates();
        let (open, grid) = (self.kit.maps.is_open(NIGHTMARE, true), self.kit.maps.is_open(GRID, false));
        let vaults = self.maps.vaults_tab && !f.vaults.is_empty();
        let link = div().placed("nightmare-grid").folds(grid).mt(px(4.)).flex().items_center().gap(px(4.)).text_color(FAINT).cursor_pointer().hover(|s| s.text_color(FG))
            .child(if grid { "Back to the profit bars" } else if f.estimated { "~ estimates \u{b7} Show the fragment \u{d7} map grid" } else { "Show the fragment \u{d7} map grid" }).child(icon(if grid { '\u{f080}' } else { '\u{f0ce}' }, px(11.)))
            .on_click(cx.listener(move |this, _, _, cx| { this.kit.maps.fold(GRID, !grid); cx.notify() }));
        Some(div().flex().flex_col().px(px(8.)).pt(px(4.)).pb(px(6.)).border_1().border_color(LINE_STRONG).rounded(px(4.)).bg(ZONE).text_color(FG).num(XS)
            .child(div().placed("nightmare-fold").folds(open).flex().items_center().gap(px(8.)).text_size(SM).cursor_pointer()
                .child(div().label(SM).text_color(GOLD).child("Worth running")).child(div().flex_1())
                .child(div().relative().children(woke_ui::places::word(|| format!("worth running {} {}", best.name, best.worth().round()))).flex().gap(px(3.)).text_color(DIM).child(format!("as {}", best.name)).child(worth(&rates, best).text_size(SM)))
                .child(icon(if open { '\u{f077}' } else { '\u{f078}' }, px(11.)).text_color(DIM))
                .on_click(cx.listener(move |this, _, _, cx| this.open_nightmare(!open, cx))))
            .when(open && !grid, |d| d.child(self.bars(&f, &rates)))
            .when(open, |d| d.child(div().flex().child(link)))
            .when(open && grid && !f.vaults.is_empty(), |d| {
                let this = cx.weak_entity();
                d.child(div().flex().mt(px(4.)).child(segments("nightmare-tabs", vec![(false, "Fragments"), (true, "Vaults")], vaults, move |v, _, cx| {
                    let _ = this.update(cx, |this, cx| { this.maps.vaults_tab = v; cx.notify() });
                })))
            })
            .when(open && grid, |d| if vaults { d.child(self.vaults(&f, &rates, cx)) } else { d.child(self.grid(&f, &rates)) })
            .into_any_element())
    }

    fn vault_name(&self, id: (&'static str, usize), f: &Facts, col: &Column, rates: &Rates) -> AnyElement {
        let Some(vault) = col.vault.map(|i| f.vaults[i].clone()) else { return div().into_any_element() };
        let (data, rates, name) = (self.data.clone(), *rates, vault.short.clone());
        div().placed(id).max_w_full().truncate().child(name).tooltip(move |_, cx| { gpui::tooltip_is(gpui::TipKind::Help); let (data, vault) = (data.clone(), vault.clone()); cx.new(|_| VaultCard { data, rates, vault }).into() }).into_any_element()
    }

    /// Each map's profit against the largest swing either way.
    fn bars(&self, f: &Facts, rates: &Rates) -> AnyElement {
        let top = f.columns.iter().map(|m| m.worth().abs()).fold(1., f64::max);
        div().mt(px(4.)).flex().flex_col().gap(px(3.)).children(f.columns.iter().enumerate().map(|(i, m)| {
            let share = (m.worth().abs() / top * 100.).round() as f32 / 100.;
            div().flex().items_center().gap(px(8.))
                .child(div().placed(("short", i)).flex_none().w(look::wide(49.5)).tooltip(tip(m.name)).child(m.short))
                .child(div().flex_1().h(px(7.)).rounded(px(2.)).bg(RAISED).overflow_hidden().child(div().h_full().w(relative(share)).bg(if m.worth() >= 0. { UP } else { DOWN })))
                .child(div().flex_none().w(look::wide(58.)).child(worth(rates, m)))
                .child(div().flex_none().w(look::wide(60.)).text_color(FAINT).child(self.vault_name(("bar-vault", i), f, m, rates)))
        })).into_any_element()
    }

    fn grid(&self, f: &Facts, rates: &Rates) -> AnyElement {
        let n = f.columns.len() as f32;
        let row = |first: AnyElement, cells: Vec<AnyElement>, apart: bool| div().flex().items_center().when(apart, |d| d.border_t_1().border_color(LINE).pt(px(2.))).min_h(px(17.))
            .child(div().flex_none().w(relative(0.34)).pr(px(2.)).overflow_hidden().whitespace_nowrap().child(first))
            .children(cells.into_iter().map(|e| div().flex_none().w(relative(0.66 / n)).overflow_hidden().whitespace_nowrap().flex().justify_center().child(e)));
        let words = |s: &'static str| div().text_color(DIM).child(s).into_any_element();
        let price = |p: Option<f64>| price_text(&chaos(rates, p), 11., false);
        let mut out = div().mt(px(3.)).flex().flex_col().num(XS)
            .child(row(div().text_color(FAINT).child("Fragment \u{b7} price").into_any_element(), f.columns.iter().enumerate().map(|(i, m)| div().placed(("map", i)).label(XS).text_color(GOLD).tooltip(tip(m.name)).child(m.short).into_any_element()).collect(), false));
        for x in &f.fragments {
            out = out.child(row(
                div().flex().items_center().gap(px(4.)).child(self.orb(&format!("{} Fragment", x.short), 16.)).child(x.short).child(price(x.price).text_color(DIM)).into_any_element(),
                x.cells.iter().map(|c| div().text_color(match (c.favoured, c.estimate) { (true, true) => WARN, (true, false) => FG, _ => FAINT }).when(c.favoured, |d| d.font_weight(FontWeight::SEMIBOLD)).child(share(&c.share, c.estimate)).into_any_element()).collect(), false));
        }
        out.child(row(div().text_color(UNIQUE).child("Unique").into_any_element(), f.columns.iter().enumerate().map(|(i, m)|
                div().placed(("unique", i)).flex().flex_col().items_center().tooltip(tip(m.unique)).children(unique_picture(&self.data, m.unique, 20.)).child(div().when(m.unique_share.1, |d| d.text_color(WARN)).child(share(&m.unique_share.0, m.unique_share.1))).child(price(m.unique_price)).into_any_element()).collect(), true))
            .when(f.columns.iter().any(|m| m.vault.is_some()), |d| d.child(row(words("Vault"), f.columns.iter().enumerate().map(|(i, m)| self.vault_name(("grid-vault", i), f, m, rates)).collect(), true)))
            .child(row(words("Loot"), f.columns.iter().map(|m| div().flex().when(f.estimated, |d| d.text_color(WARN).child("~")).child(price(Some(m.loot))).into_any_element()).collect(), true))
            .child(row(div().flex().items_center().gap(px(3.)).text_color(DIM).child("Profit").child(div().flex().text_color(FAINT).child("(map\u{a0}").child(price(f.map_price)).child(")")).into_any_element(),
                f.columns.iter().enumerate().map(|(i, m)| match m.profit {
                    Some(_) => worth(rates, m).into_any_element(),
                    None => div().placed(("no-price", i)).text_color(DIM).tooltip(tip("No poe.ninja price yet for the Nightmare Map")).child("\u{2014}").into_any_element(),
                }).collect(), false))
            .child(div().mt(px(4.)).pt(px(4.)).border_t_1().border_color(LINE).text_color(FAINT).num(XS)
                .when(f.estimated, |d| d.child(SharedString::from(format!("~ is an estimate: no drop rates are published. {} fragments a kill, % = copies a kill; the unique's 5% is a 3.29 guide's figure.", js::num(f.per_kill)))))
                .child("Fragments a kill and your kill log live in Boss runs \u{203a} Nightmare."))
            .into_any_element()
    }

    fn vaults(&self, f: &Facts, rates: &Rates, cx: &mut Context<Self>) -> AnyElement {
        let Some(shown) = f.vaults.iter().find(|v| self.maps.vault.as_ref() == Some(&v.id)).or(f.vaults.first()) else { return div().into_any_element() };
        div().mt(px(4.)).flex().flex_col()
            .child(div().flex().gap(px(4.)).mb(px(5.)).children(f.vaults.iter().enumerate().map(|(i, v)| {
                let (on, id) = (v.id == shown.id, v.id.clone());
                div().placed(("vault", i)).flex_1().min_w_0().flex().flex_col().items_center().px(px(4.)).py(px(3.)).line_height(px(14.)).border_1().border_color(if on { GOLD } else { LINE }).rounded(px(2.)).bg(RAISED).text_color(if on { FG } else { DIM }).cursor_pointer()
                    .when(!on, |d| d.hover(|s| s.border_color(LINE_STRONG).text_color(FG)))
                    .child(div().max_w_full().truncate().label(SM).text_color(if on { GOLD } else { FG }).child(v.short.clone()))
                    .child(div().max_w_full().truncate().child(if v.maps.is_empty() { "no map".to_owned() } else { v.maps.join(", ") }))
                    .on_click(cx.listener(move |this, _, _, cx| { this.maps.vault = Some(id.clone()); cx.notify() }))
            })))
            .child(div().flex().items_baseline().gap(px(6.)).pb(px(2.)).border_b_1().border_color(LINE)
                .child(div().label(XS).text_color(GOLD).child(shown.name.clone())).child(div().text_color(DIM).child(shown.quadrant.clone())).child(div().flex_1())
                .child(div().placed("typical").flex().gap(px(3.)).text_color(WARN).tooltip(tip(TYPICAL)).child(div().flex().child("~").child(price_text(&chaos(rates, shown.typical), 11., false))).child("typical")))
            .children(shown.rewards.iter().enumerate().map(|(i, r)| reward_row(&self.data, Some(self), rates, i, r, true)))
            .into_any_element()
    }
}
