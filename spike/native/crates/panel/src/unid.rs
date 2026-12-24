//! An unidentified unique: the pick between the uniques on its base, and the
//! line that says which one is priced.
use super::item_tip::{has_item_tip, item_tip};
use super::{Kit, Panel};
use gpui::{AnyElement, Context, Div, FontWeight, SharedString, div, prelude::*, px, relative};
use std::sync::{Arc, OnceLock};
use woke_core::{BaseType, make_identified_unique};
use woke_net::prices::units::{Rates, format_amount};
use woke_net::prices::variable::is_variable;
use woke_price::unid::{RuledOut, Unid, resolve};
use woke_price::{Check, create_presets};
use woke_ui::theme::*;
use woke_ui::widgets::{item_picture, tip};

struct Row { base: Arc<BaseType>, price: Option<SharedString>, tip: Option<Arc<serde_json::Value>> }
pub(crate) struct Picker {
    of: Unid,
    /// One was taken: by the player, or as the only one it can be.
    made: Option<bool>,
    open: bool,
    rows: Vec<Row>,
    /// Set once, so no tile moves under the mouse; none while the prices are on their way.
    order: Option<Vec<String>>,
    late: bool,
}
/// How long the tiles wait for the prices.
const HOLD: std::time::Duration = std::time::Duration::from_millis(1500);

/// PoE 2's uniques that can't drop.
static RULES: OnceLock<RuledOut> = OnceLock::new();
impl Kit {
    /// Off the drawing thread, after the first check can open. Without it nothing is ruled out.
    pub fn read_unid_rules(&self) {
        if !self.data.is_poe2() || RULES.get().is_some() { return }
        let read = std::fs::read_to_string(self.files().join("poe2/uniques.json")).ok().and_then(|t| RuledOut::read(&t));
        if let Some(r) = read { let _ = RULES.set(r); }
    }
}

fn price_text(rates: &Rates, chaos: f64) -> String {
    let p = rates.auto_currency(&[chaos]);
    format!("{}{}", format_amount(p.min), match p.currency { "div" => " div", "ex" => " ex", _ => "c" })
}
/// A unique by name, as a listing's item: what its tooltip can say without one.
fn as_listed(b: &BaseType) -> serde_json::Value {
    let base = b.unique.as_ref().map(|u| u.base.as_str()).unwrap_or_default();
    let mods = b.unique.as_ref().and_then(|u| u.fixed_stats.clone()).unwrap_or_default();
    serde_json::json!({ "frameType": 3, "name": b.name, "typeLine": base, "baseType": base, "identified": true, "explicitMods": mods })
}

impl Panel {
    /// Finds what an unidentified unique can be. The only one it can be is taken right away.
    pub fn with_unid(mut self, cx: &mut Context<Self>) -> Panel {
        let Some(of) = resolve(&self.data, &self.item, RULES.get()) else { return self };
        let only = if of.fits.len() == 1 { Some(of.fits[0].clone()) } else { None };
        self.unid = Some(Picker { of, made: None, open: false, rows: vec![], order: None, late: false });
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(HOLD).await;
            let _ = this.update(cx, |this, cx| { this.unid_late(); cx.notify() });
        }).detach();
        if let Some(one) = only { self.take_unique(one, false, cx); }
        self
    }
    /// The prices took too long: the tiles show in the order known now.
    fn unid_late(&mut self) {
        let Some(u) = self.unid.as_mut().filter(|u| u.order.is_none()) else { return };
        u.late = true;
        self.unid_rows();
    }
    /// The check starts over as this unique.
    fn take_unique(&mut self, unique: Arc<BaseType>, by_you: bool, cx: &mut Context<Self>) -> bool {
        let Some(from) = self.unid.as_ref().map(|u| u.of.item.clone()) else { return false };
        let item = make_identified_unique(&self.data, unique, &from);
        let mut presets = match create_presets(&self.data, &self.kit.tables, &item, &self.kit.player().options(&self.title, None)) {
            Ok(p) => p,
            Err(e) => { self.say(e.to_string(), cx); return false }
        };
        for p in presets.presets.iter_mut().filter(|p| p.id != "filters.preset_bulk") { self.kit.choices.apply(&mut p.stats) }
        let mut next = Panel::new(self.kit.clone(), Check { item: Arc::new(item), presets }, self.title.clone(), cx);
        std::mem::swap(&mut next.frame, &mut self.frame);
        std::mem::swap(&mut next.tour, &mut self.tour);
        (next.pinned, next.stays) = (self.pinned, self.stays);
        next.unid = self.unid.take().map(|u| Picker { made: Some(by_you), open: false, ..u });
        if let Some(m) = self.market.clone() { next = next.with_market(m) }
        if let Some(s) = self.sources().cloned() { next = next.with_prices(s, cx) }
        *self = next;
        self.width_changed(cx);
        cx.notify();
        true
    }
    pub(crate) fn pick_unique(&mut self, unique: Arc<BaseType>, cx: &mut Context<Self>) {
        if self.take_unique(unique, true, cx) { self.begin(cx) }
    }

    /// The uniques with what each costs, worked out when the prices or the unit change.
    pub(crate) fn unid_rows(&mut self) {
        let Some(u) = &self.unid else { return };
        let poe2 = self.data.is_poe2();
        let book = self.market.as_ref().map(|m| m.prices.book());
        let rates = book.as_ref().map(|b| b.rates(self.kit.unit()));
        let mut rows: Vec<(Arc<BaseType>, f64)> = vec![];
        let mut words = std::collections::HashMap::new();
        for b in &u.of.on_base {
            let item = make_identified_unique(&self.data, b.clone(), &u.of.item);
            let ninja = book.as_ref().and_then(|k| k.for_exact_item(&item)).map(|f| f.row.chaos).filter(|c| *c > 0.);
            let quote = self.sources().and_then(|s| s.unid.get(&self.title, &b.ref_name)).and_then(|q| q.chaos);
            // One whose hidden roll sets its price: poe.ninja's one price for it misleads.
            let variable = is_variable(&b.ref_name, poe2);
            let (chaos, said) = if variable { (quote.or(ninja), quote) } else { (ninja, ninja) };
            if let (Some(c), Some(r)) = (said, &rates) {
                words.insert(b.ref_name.clone(), SharedString::from(format!("{}{}", price_text(r, c), if variable { " unid" } else { "" })));
            }
            rows.push((b.clone(), chaos.unwrap_or(0.)));
        }
        let order = match &u.order {
            Some(o) => o.clone(),
            None if book.is_some() || u.late => { u.of.sort(&mut rows); rows.iter().map(|r| r.0.ref_name.clone()).collect() }
            None => return,
        };
        rows.sort_by_key(|r| order.iter().position(|n| *n == r.0.ref_name));
        let rows = rows.into_iter().map(|(base, _)| {
            let listed = as_listed(&base);
            Row { price: words.remove(&base.ref_name), tip: has_item_tip(&self.data, &listed).then(|| Arc::new(listed)), base }
        }).collect();
        if let Some(u) = &mut self.unid { (u.rows, u.order) = (rows, Some(order)) }
    }
    pub(crate) fn unid_step(&mut self, step: &str, cx: &mut Context<Self>) {
        self.unid_late();
        match step {
            "list" => if let Some(u) = &mut self.unid { u.open = true },
            _ => if let Some(b) = self.unid.as_ref().and_then(|u| u.rows.first()).map(|r| r.base.clone()) { self.pick_unique(b, cx) },
        }
    }

    fn unique_name(&self, id: (&'static str, usize), r: &Row) -> AnyElement {
        div().id(id).child(r.base.name.clone()).when_some(r.tip.clone(), |d, t| d.tooltip(item_tip(self.data.clone(), t))).into_any_element()
    }
    /// Over the check: the pick, or the one that was taken with a way to change it.
    pub(crate) fn unid_part(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let u = self.unid.as_ref()?;
        match u.made {
            None => (u.of.fits.len() > 1).then(|| self.unid_picker(u, cx).into_any_element()),
            Some(by_you) => (u.of.on_base.len() > 1).then(|| self.unid_strip(u, by_you, cx).into_any_element()),
        }
    }
    fn unid_picker(&self, u: &Picker, cx: &mut Context<Self>) -> Div {
        // Empty tiles while the prices are on their way: nothing to click until the order is final.
        let waiting = if u.order.is_none() { u.of.on_base.len() } else { 0 };
        let tiles: Vec<_> = (0..waiting).map(|_| div().flex_1().min_w_0().p(px(8.)).h(px(66.)).bg(CHIP_ON).border_1().border_color(ca(0, 0.)).rounded(px(4.)).into_any_element()).chain(u.rows.iter().enumerate().map(|(i, r)| {
            let pick = r.base.clone();
            div().id(("unid", i)).flex_1().min_w_0().flex().items_center().gap(px(12.)).p(px(8.)).bg(CHIP_ON).border_1().border_color(ca(0, 0.)).rounded(px(4.)).cursor_pointer().hover(|s| s.border_color(CHIP_LINE))
                .child(item_picture(&r.base.icon, 48.))
                .child(div().flex_1().min_w_0().flex().flex_col().line_height(relative(1.25)).child(self.unique_name(("unid-name", i), r))
                    // Its line is kept, so a late price moves nothing.
                    .child(div().num(SM).text_color(DIM).min_h(px(14.)).flex().justify_end().children(r.price.clone())))
                .on_click(cx.listener(move |this, _, _, cx| this.pick_unique(pick.clone(), cx))).into_any_element()
        })).collect();
        let mut tiles = tiles.into_iter();
        let mut rows = vec![];
        while let Some(a) = tiles.next() {
            let b = tiles.next();
            rows.push(div().flex().gap(px(8.)).child(a).map(|d| match b { Some(b) => d.child(b), None => d.child(div().flex_1().min_w_0().p(px(8.)).border_1().border_color(ca(0, 0.))) }));
        }
        div().flex().flex_col().body(MD)
            .child(div().mx(px(16.)).mt(px(16.)).mb(px(8.)).px(px(8.)).py(px(4.)).bg(WELL).rounded(px(4.)).child(u.of.question()))
            // A line kept for what the art says; nothing reads it here.
            .child(div().h(px(20.)).mb(px(8.)))
            .child(div().px(px(16.)).pb(px(16.)).flex().flex_col().gap(px(8.)).children(rows))
    }
    fn unid_strip(&self, u: &Picker, by_you: bool, cx: &mut Context<Self>) -> Div {
        let now = &self.item.info;
        let row = u.rows.iter().find(|r| r.base.ref_name == now.ref_name);
        let why = u.of.why(by_you, self.data.is_poe2());
        let head = div().flex().items_center().gap(px(8.)).px(px(16.)).py(px(3.)).bg(WELL).border_b_1().border_color(LINE).body(MD)
            .child(item_picture(&now.icon, 22.))
            .child(div().min_w_0().truncate().text_color(UNIQUE).map(|d| match row { Some(r) => d.child(self.unique_name(("unid-now", 0), r)), None => d.child(now.name.clone()) }))
            .child(div().id("unid-why").flex_none().ml(px(-4.)).text_color(DIM).tooltip(tip(why)).child(icon('\u{f00c}', px(10.))))
            .child(div().flex_1())
            .child(div().id("unid-change").flex_none().text_size(SM).text_color(DIM).underline().cursor_pointer().hover(|s| s.text_color(ACCENT)).child(if u.open { "Close" } else { "Change" })
                .on_click(cx.listener(|this, _, _, cx| { if let Some(u) = &mut this.unid { u.open = !u.open } cx.notify() })));
        let list = u.open.then(|| div().id("unid-list").max_h(px(256.)).overflow_y_scroll().border_b_1().border_color(LINE).flex().flex_col().num(MD).font_weight(FontWeight::NORMAL)
            .children(u.rows.iter().enumerate().map(|(i, r)| {
                let (pick, on) = (r.base.clone(), r.base.ref_name == now.ref_name);
                div().id(("unid-row", i)).flex_none().flex().items_center().gap(px(8.)).px(px(16.)).py(px(3.)).border_b_1().border_color(LINE_SOFT).cursor_pointer().hover(|s| s.bg(ACCENT_SOFT))
                    .when(on, |d| d.shadow(vec![shadow(3., 0., 0., 0., ACCENT, true)]))
                    .child(item_picture(&r.base.icon, 24.)).child(div().flex_1().min_w_0().truncate().child(self.unique_name(("unid-row-name", i), r))).children(r.price.clone())
                    .child(div().w(px(48.)).flex_none())
                    .on_click(cx.listener(move |this, _, _, cx| this.pick_unique(pick.clone(), cx)))
            }).collect::<Vec<_>>()));
        div().flex().flex_col().child(head).children(list)
    }
}
