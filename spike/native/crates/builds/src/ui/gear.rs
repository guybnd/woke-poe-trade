//! The Gear tab: the items with the gems in them, and what each stage costs
//! (GearRowHead.vue, GemChain.vue and BuildCosts.vue).
use woke_ui::parts::moves::Folds as _;
use super::BuildsWindow;
use super::bits::{caps, caps_row, dim, dots};
use super::whole::ink;
use crate::costs::{Cost, Price, Stage};
use crate::feature::{Do, Shown};
use crate::open::Open;
use gpui::{AnyElement, Context, Rgba, SharedString, div, prelude::*, px};
use serde_json::{Value, json};
use std::sync::Arc;
use woke_net::prices::units::Rates;
use woke_pob::gems::main_group;
use woke_pob::in_use::{Loadout, real};
use woke_pob::item::Item;
use woke_pob::model::{Row, layout, slot_label};
use woke_ui::parts::bits::info;
use woke_ui::parts::look::*;
use woke_ui::parts::price::window_price;
use woke_ui::parts::reach::ByKey as _;
use woke_ui::parts::states::{empty_with, sign};
use woke_ui::places::{Placed as _, word};

/// A price in the player's unit, "—" for none.
pub(super) fn price(chaos: Option<f64>, r: &Rates, poe2: bool) -> AnyElement {
    match chaos { Some(c) => window_price(&r.price(c), 13., poe2).flex_none().num(MD).text_color(ACCENT).into_any_element(), None => div().flex_none().text_color(FAINT).child("—").into_any_element() }
}
pub(super) fn price_range(p: Price, r: &Rates, poe2: bool) -> gpui::Div {
    div().flex().flex_none().items_center().gap(px(4.)).whitespace_nowrap().child(price(Some(p.low), r, poe2)).children(p.high.map(|h| div().flex().items_center().gap(px(4.)).child(dim("to")).child(price(Some(h), r, poe2))))
}

impl BuildsWindow {
    pub(super) fn gear(&mut self, s: &Shown, o: &Open, l: &Loadout, cx: &mut Context<Self>) -> AnyElement {
        let none = Arc::new(vec![]);
        let groups = l.skills.as_ref().map_or(&none, |x| &x.item.groups);
        let set = l.gear.as_ref().map(|x| x.item);
        let all = layout(set.map_or(&[], |x| &x.slots), groups);
        let mut out = div().placed("gear").flex().flex_col().flex_none();
        if all.main.is_none() && all.linked.is_empty() && all.plain.is_empty() && all.loose.is_empty() {
            out = out.child(empty_with(Some(sign('\u{f553}')), "No items or gems in this set. Add them in PoB to see what to look for.", vec![]));
        }
        let chains = |this: &Self, r: &Row| (!r.groups.is_empty()).then(|| div().flex().flex_col().gap(px(5.)).min_w_0().pt(px(4.)).pl(px(52.)).children(r.groups.iter().enumerate().map(|(i, g)| this.chain(s, o, ("chain", i), g))));
        if let Some(r) = &all.main {
            let head = self.row_head(r, true, false, cx);
            out = out.child(div().placed("main-item").flex().flex_col().flex_none().min_w_0().mt(px(6.)).p(px(6.)).bg(ACCENT_SOFT).border_1().border_color(LINE_STRONG).rounded(px(2.)).child(head).children(chains(self, r)));
        }
        if !all.loose.is_empty() {
            let main = main_group(groups);
            out = out.child(caps(if s.poe2 { "Skills" } else { "Gems PoB doesn't tie to an item" })).children(all.loose.iter().enumerate().map(|(i, g)| {
                div().id(("loose", i)).flex().flex_col().flex_none().pt(px(4.)).pb(px(5.)).border_b_1().border_color(LINE_SOFT)
                    .children(main.is_some_and(|m| std::ptr::eq(m, *g)).then(|| dim("Main skill").text_color(ACCENT))).child(self.chain(s, o, "chain", g))
            }));
        }
        if !all.linked.is_empty() {
            let title = set.filter(|_| real(&o.d.item_sets).len() > 1).map_or(String::new(), |x| format!(" · {}", x.title));
            out = out.child(caps(format!("{}{title}", if all.main.is_some() || !all.loose.is_empty() { "Other links" } else { "Gear" })));
            for (i, r) in all.linked.iter().enumerate() {
                let head = self.row_head(r, false, false, cx);
                out = out.child(div().id(("item", i)).flex().flex_col().flex_none().min_w_0().pt(px(4.)).pb(px(5.)).border_b_1().border_color(LINE_SOFT).child(head).children(chains(self, r)));
            }
        }
        if !all.plain.is_empty() {
            let rows: Vec<_> = all.plain.iter().enumerate().map(|(i, r)| { let head = self.row_head(r, false, true, cx); div().id(("plain", i)).min_w_0().overflow_hidden().child(head) }).collect();
            out = out.child(caps(if s.poe2 { "Gear" } else { "Other gear" })).child(div().grid().grid_cols(2).gap_x(px(10.)).gap_y(px(2.)).flex_none().children(rows));
        }
        out = out.children(self.costs(s, cx));
        let trees = o.trees();
        if trees.len() > 1 {
            out = out.child(caps("Passive trees")).children(trees.into_iter().enumerate().map(|(i, t)| {
                let now = l.tree.is_some_and(|n| std::ptr::eq(n, t));
                // Its link is out of a build's file, which someone else may have made: only the web's are opened.
                let url = Some(t.url.clone()).filter(|u| { let u = u.to_ascii_lowercase(); u.starts_with("https://") || u.starts_with("http://") });
                div().placed(("tree-link", i)).flex().flex_none().items_center().gap(px(5.)).py(px(2.)).min_w_0().when(!now, |d| d.text_color(DIM)).child(icon('\u{f35d}', XS).text_color(FAINT)).child(div().min_w_0().truncate().child(t.title.clone()))
                    .children(now.then(|| div().flex_none().text_color(ACCENT).child("· now"))).when_some(url, |d, u| d.cursor_pointer().reach().hover(|s| s.underline()).on_click(move |_, _, cx| woke_ui::open_link(&u, cx)))
            }));
        }
        out.into_any_element()
    }
    /// An item's picture, name and sockets. Its tooltip is this line's alone: a gem under it has its own.
    fn row_head(&mut self, r: &Row, main: bool, little: bool, cx: &mut Context<Self>) -> AnyElement {
        let slot = slot_label(r.slot).to_string();
        let name: SharedString = r.item.map_or(slot.clone(), |i| i.name.clone()).into();
        let detail = match r.item {
            None => "No item in this set".into(),
            Some(_) if little => slot.clone(),
            Some(i) => [slot.clone(), i.base.clone()].into_iter().chain(i.mods.iter().take(if i.unique() { 0 } else { 2 }).cloned()).filter(|t| !t.is_empty()).collect::<Vec<_>>().join(" · "),
        };
        let edge = |c: Rgba, ground: f32, line: f32| (Rgba { a: ground, ..c }, Rgba { a: line, ..c });
        let (ground, line) = match r.item.map(|i| i.rarity.as_str()) { Some("UNIQUE" | "RELIC") => edge(UNIQUE, 0.2, 0.6), Some("RARE") => edge(RARE, 0.08, 0.35), Some("MAGIC") => edge(MAGIC, 0.12, 0.45), Some(_) => (gpui::rgba(0x080a1ebf), LINE), None => (gpui::rgba(0), LINE_STRONG) };
        let (cell, art) = if little { (28., 24.) } else { (44., 40.) };
        let picture = r.item.map(|i| self.picture(i, art));
        let look = r.item.map_or(DIM, |i| ink(Some(i), DIM));
        let check = r.item.and_then(|i| self.checks("check", i, cx));
        let sockets = r.item.filter(|_| !little).map_or(vec![], |i| i.socket_groups()).into_iter().map(|g| g.into_iter().filter(|c| matches!(c.as_str(), "r" | "g" | "b" | "w")).collect::<Vec<_>>()).filter(|g| !g.is_empty());
        let d = div().placed("item-row").flex().items_center().min_w_0().gap(px(if little { 6. } else { 8. })).when(little, |d| d.py(px(3.))).hover(|s| s.bg(LINE_SOFT))
            .child(div().flex().flex_none().items_center().justify_center().size(px(cell)).bg(ground).border_1().border_color(line).when(r.item.is_none(), |d| d.border_dashed()).children(picture))
            .child(div().flex().flex_col().flex_1().min_w_0().child(div().truncate().text_color(look).children(word(|| name.clone())).child(name))
                .child(div().flex().min_w_0().body(SM).text_color(DIM).children(main.then(|| div().flex_none().text_color(ACCENT).child("Main skill · "))).child(div().min_w_0().truncate().child(detail))))
            .child(div().flex().flex_none().items_center().gap(px(6.)).children(sockets.enumerate().map(|(i, g)| dots(("sockets", i), &g))).children(check));
        match r.item { Some(i) => self.is_item(d, i).into_any_element(), None => d.into_any_element() }
    }
    /// What each stage of the build costs, one open at a time.
    fn costs(&mut self, s: &Shown, cx: &mut Context<Self>) -> Option<AnyElement> {
        // No prices yet: nothing to say. One set of rares says nothing the rows above don't.
        let all = s.costs.clone().filter(|c| s.rates.divine.is_some() && (c.len() > 1 || c.iter().any(|x| !x.uniques.is_empty())))?;
        let open = s.tool["costsOpen"].as_str().map(str::to_string);
        let mut out = div().placed("costs").flex().flex_col().flex_none()
            .child(caps_row().child("Cost of each stage").child(info("costs-info", "Prices from poe.ninja, for gear and tree jewels.\n- A range means its variants differ.\n- Rares have no price without a search.")));
        for (n, x) in all.iter().enumerate() {
            let is_open = open.as_deref() == Some(&x.title);
            let set: Value = if is_open { Value::Null } else { json!(x.title) };
            out = out.child(div().placed(("stage", n)).folds(is_open).flex().flex_none().items_center().gap(px(8.)).w_full().min_w_0().py(px(3.)).border_b_1().border_color(LINE_SOFT).cursor_pointer().reach_row().hover(|s| s.bg(LINE_SOFT)).when(is_open, |d| d.bg(ACCENT_SOFT))
                .child(div().min_w_0().truncate().child(x.title.clone())).child(sum(x, &s.rates, s.poe2)).on_click(cx.listener(move |this, _, _, _| this.feature.act(Do::Set("costsOpen", set.clone())))));
            if is_open { for (i, (kind, c)) in x.uniques.iter().map(|c| (0, c)).chain(x.unpriced.iter().map(|c| (1, c))).chain(x.rares.iter().map(|c| (2, c))).enumerate() { out = out.child(self.cost(i, kind, c, s, cx)) } }
        }
        Some(out.into_any_element())
    }
    fn cost(&mut self, i: usize, kind: u8, c: &Cost, s: &Shown, cx: &mut Context<Self>) -> AnyElement {
        let end = match kind {
            0 => c.price.map(|p| price_range(p, &s.rates, s.poe2).ml_auto()).unwrap_or_else(div),
            1 => div().ml_auto().child(price(None, &s.rates, s.poe2)),
            _ => dim("").ml_auto().flex().flex_none().items_center().gap(px(4.)).child(icon('\u{f002}', px(9.))).child(c.slot.clone()),
        };
        let name = if kind == 2 && !c.item.base.is_empty() { c.item.base.clone() } else { c.item.name.clone() };
        self.to_check(("cost", i), &c.item, name, cx).child(end).pl(px(14.)).border_b_1().border_color(LINE_SOFT).into_any_element()
    }
    /// A row that opens the price check of its item.
    pub(super) fn to_check(&mut self, id: impl Into<gpui::ElementId>, it: &Arc<Item>, name: String, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        let (go, text) = (self.check(it, cx), SharedString::from(name));
        let d = div().placed(id).flex().flex_none().items_center().gap(px(8.)).w_full().min_w_0().py(px(2.)).cursor_pointer().reach_row().hover(|s| s.bg(LINE_SOFT))
            .child(div().min_w_0().truncate().text_color(ink(Some(it), DIM)).children(word(|| text.clone())).child(text)).on_click(go);
        self.is_item(d, it)
    }
}
fn sum(x: &Stage, r: &Rates, poe2: bool) -> AnyElement {
    let some = !x.uniques.is_empty();
    let plus = |on: bool| if on { "+ " } else { "" };
    div().ml_auto().flex().flex_none().items_center().gap(px(6.)).whitespace_nowrap()
        .children((some && x.at_least).then(|| dim("from"))).children(some.then(|| price(Some(x.chaos), r, poe2)))
        .children((!x.unpriced.is_empty()).then(|| dim(format!("{}{} unpriced", plus(some), x.unpriced.len()))))
        .children((!x.rares.is_empty()).then(|| dim(format!("{}{} {}", plus(some || !x.unpriced.is_empty()), x.rares.len(), if x.rares.len() == 1 { "rare" } else { "rares" }))))
        .into_any_element()
}
