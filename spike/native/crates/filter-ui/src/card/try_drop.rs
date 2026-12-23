//! An identified rare's base as an unidentified drop you set up: its score,
//! its rank, and every part that scores (RareTryCard.vue). Only the rank is saved.
use super::ItemCard;
use super::rule::lane;
use super::score::pill;
use crate::look::*;
use crate::parts::label::label;
use crate::parts::needle_ruler::{NeedleRuler, needle_at, needle_ruler};
use crate::parts::points_ruler::GEAR_CSS;
use crate::parts::slider::{Range, slider};
use crate::parts::{On, on};
use crate::score_card::{self, GROUPS, Mark, SHORT, nearest};
use gpui::{AnyElement, App, Context, Window, div, prelude::*, px};
use woke_loot::style::Patch;
use woke_loot::weight_settings::{Wk, pts};
use woke_loot::weights::score::{Item, label as weight_label, points_text};
use woke_ui::widgets::tip;

const LINKS: [(&str, usize); 4] = [("0–3", 0), ("4L", 4), ("5L", 5), ("6L", 6)];
pub(super) fn step_ink(step: u8) -> gpui::Rgba { if step > 0 { GEAR_CSS[step as usize] } else { DOWN } }

impl ItemCard {
    /// The drop tried: the copied one until you change it.
    fn tried(&self) -> Option<Item> { let (row, it) = self.row.as_ref()?; Some(Item { rank: row.rank, ..self.drop.as_ref().unwrap_or(it).clone() }) }
    fn change(&mut self, f: impl FnOnce(&mut Item), cx: &mut Context<Self>) { if let Some(mut it) = self.tried() { f(&mut it); self.drop = Some(it); cx.notify() } }

    pub(super) fn try_body(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let (Some(it), Some((row, _))) = (self.tried(), self.row.clone()) else { return div().into_any_element() };
        let f = self.p.filter.read(cx);
        let Some(ctx) = f.ctx() else { return div().into_any_element() };
        let poe2 = f.poe2();
        let got = score_card::try_drop(&ctx, &f.cfg.presets.weights, f.level(), &it);
        let (low, high) = score_card::levels(&ctx);
        let marks: Vec<(Mark, Wk, &'static str)> = Mark::in_game(&ctx).map(|(m, k)| (m, k, if m == Mark::Corrupted { "Corrupted" } else { weight_label(&ctx, k) })).collect();

        let held = needle_at("try", window, cx).and_then(|p| nearest(&got.lanes, p)).cloned();
        let (rank, score, step) = held.as_ref().map_or((row.rank, got.pts, got.step), |l| (l.rank, l.pts, l.step));
        let me = cx.entity().downgrade();
        let drop_at: On<f64> = { let (me, lanes) = (me.clone(), got.lanes.clone()); on(move |p: f64, _, cx: &mut App| if let Some(l) = nearest(&lanes, p) { let k = l.rank; let _ = me.update(cx, |this, cx| if this.row.as_ref().is_some_and(|r| r.0.rank != k) { this.set_rank(k, cx) }); }) };
        let ruler = needle_ruler(NeedleRuler { id: "try", pts: score, line: got.line, loud: got.loud, step }, Some(drop_at), window, cx);
        let lanes = got.lanes.iter().map(|l| { let k = l.rank; lane(format!("try-{}", k.as_str()), l.label, Some(GEAR_CSS[l.step as usize]), k == rank).tooltip(tip(format!("{}: {} ({})", l.label, SHORT[l.step as usize], points_text(l.pts)))).on_click(cx.listener(move |this, _, _, cx| this.set_rank(k, cx))) }).collect::<Vec<_>>();
        let back = row.was.map(|k| div().id("try-back").num(XS).text_color(GOLD).cursor_pointer().child("↺").tooltip(tip(format!("Back to the filter's {}", k.label()))).on_click(cx.listener(move |this, _, _, cx| this.set_rank(k, cx))));

        let set = |f: fn(&mut Item, f64)| -> On<f64> { let me = me.clone(); on(move |v: f64, _, cx: &mut App| { let _ = me.update(cx, |this, cx| this.change(|it| f(it, v), cx)); }) };
        let part = |name: &'static str, inside: AnyElement, p: f64| div().flex().items_center().gap(px(8.)).num(XS).child(div().flex_none().w(px(62.)).text_color(DIM).child(name)).child(div().flex_1().min_w_0().flex().items_center().gap(px(8.)).child(inside)).child(pill(p, false));
        let seg = |id: String, words: String, lit: bool| div().id(gpui::SharedString::from(id)).px(px(6.)).py(px(1.)).border_1().border_color(if lit { ACCENT } else { LINE }).text_color(if lit { GOLD_HI } else { DIM }).cursor_pointer().hover(|s| s.text_color(FG)).child(words);
        let tiers = div().flex().children((0..=5i64).map(|t| seg(format!("tier-{t}"), if t == 0 { "None".into() } else { format!("T{t}") }, it.tier == t).on_click(cx.listener(move |this, _, _, cx| this.change(|it| it.tier = t, cx)))));
        let (il, track) = slider("try-ilvl", (it.ilvl as f64).clamp(low, high), Range { min: low, max: high, step: 1. }, false, set(|it, v| it.ilvl = v as i64), window, cx);
        let ilvl = div().flex().flex_1().items_center().gap(px(8.)).child(track).child(div().w(px(24.)).child(il.to_string()));
        let mut grid = div().flex().flex_col().gap(px(5.)).child(part("Drop tier", tiers.into_any_element(), got.of(GROUPS[2].rows))).child(part("Item level", ilvl.into_any_element(), got.of(GROUPS[4].rows)));
        if !poe2 {
            let (q, track) = slider("try-quality", it.quality as f64, Range { min: 0., max: 30., step: 1. }, false, set(|it, v| it.quality = v as i64), window, cx);
            let band = LINKS.iter().rposition(|l| it.links >= l.1).unwrap_or(0);
            let links = div().flex().children(LINKS.iter().enumerate().map(|(i, (name, n))| seg(format!("links-{i}"), name.to_string(), band == i).on_click(cx.listener(move |this, _, _, cx| this.change(|it| it.links = *n, cx)))));
            grid = grid.child(part("Quality", div().flex().flex_1().items_center().gap(px(8.)).child(track).child(div().w(px(28.)).child(format!("{q}%"))).into_any_element(), got.of(GROUPS[6].rows)))
                .child(part("Links", links.into_any_element(), got.of(&[Wk::L4, Wk::L5, Wk::L6])));
        }
        let chips = marks.into_iter().map(|(m, k, name)| {
            let lit = m.on(&it);
            let dead = lit && !got.counted.contains(&k);
            lane(format!("mark-{}", k.as_str()), name, None, lit).when(dead, |d| d.opacity(0.5)).child(pill(pts(got.mult[k]), false))
                .tooltip(tip(if dead { format!("{name}: doesn't count here (only the biggest mark counts)") } else { name.to_string() })).on_click(cx.listener(move |this, _, _, cx| this.change(|it| m.flip(it), cx)))
        }).collect::<Vec<_>>();
        let look = Patch::default();
        div().flex().flex_none().flex_col().gap(px(8.))
            .child(div().flex().items_center().gap(px(8.)).num(SM).child(label(row.name.to_string(), &look, 1.05, got.step == 0)).child(div().semibold().text_color(step_ink(step)).child(SHORT[step as usize])).child(div().flex_1())
                .child("Score ").child(div().semibold().child(points_text(score))).child(div().text_color(DIM).child(format!("· line {}", points_text(got.line)))))
            .child(ruler)
            .child(div().flex().flex_wrap().items_center().gap(px(4.)).child(div().num(XS).text_color(DIM).child("Base rank")).children(lanes).children(back))
            .child(div().flex().flex_col().gap(px(7.)).px(px(8.)).py(px(6.)).border_1().border_color(LINE).rounded(px(2.)).bg(ca(0, 0.18))
                .child(div().flex().items_center().num(XS).child(div().flex_1().text_color(FAINT).child("TRY A DROP")).child(div().id("reset").text_color(GOLD).cursor_pointer().child("↺ From this item").tooltip(tip("Every part from the copied item")).on_click(cx.listener(|this, _, _, cx| { this.drop = None; cx.notify() }))))
                .child(grid).child(div().flex().flex_wrap().gap(px(4.)).children(chips))
                .child(div().flex().items_center().gap(px(5.)).pt(px(4.)).border_t_1().border_color(LINE).num(SM).child(div().flex_1().text_color(FAINT).child(format!("Rank {}", points_text(pts(got.mult[row.rank]))))).child("Total").child(div().semibold().child(points_text(got.pts))).child("→").child(div().semibold().text_color(step_ink(got.step)).child(SHORT[got.step as usize]))))
            .into_any_element()
    }
}
