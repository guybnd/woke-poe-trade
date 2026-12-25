//! White bases whose Chance Orb unique is worth the line (ChancingTab.vue).
use woke_ui::parts::moves::Folds as _;
use woke_ui::places::Placed as _;
use super::PageCx;
use crate::look::*;
use crate::parts::bits::{info, toggle};
use crate::parts::item::name_tip;
use crate::parts::number::number;
use crate::parts::on;
use crate::parts::reach::ByKey;
use crate::parts::tick::tick;
use gpui::{AnyElement, AnyView, App, Context, SharedString, Window, div, prelude::*, px};
use std::sync::Arc;
use woke_loot::chancing::ChanceBase;
use woke_loot::compose::Built;
use woke_loot::js;
use woke_loot::presets::Chancing;
use woke_ui::widgets::tip;

const INFO: &str = "White bases where a Chance Orb's unique is worth the line or more on average, each unique counted by how often it drops.\n- Chase uniques count: they're why you chance.\n- Boss, league and recipe uniques are left out: a Chance Orb can't make them.\n- Runemastered and Runeforged bases are left out: they only come as uniques.\n- Untick a base to leave it out; tick one under the line to add it.\n- Without prices, no chancing rules are written.";

struct Page { p: PageCx, below: bool, built: Option<Arc<Built>>, line: f64 }

pub fn view(p: &PageCx, _: &mut Window, cx: &mut App) -> AnyView {
    let p = p.clone();
    cx.new(|cx| {
        cx.observe(&p.filter, |_, _, cx| cx.notify()).detach();
        Page { p, below: false, built: None, line: 0. }
    }).into()
}

pub fn shown(b: &ChanceBase, line: f64, c: &Chancing) -> bool { if b.avg >= line { !c.off.contains(&b.base) } else { c.extra.contains(&b.base) } }
/// A base's tick: at the line it goes in `off`, under it in `extra`.
fn flip(c: &mut Chancing, b: &ChanceBase, line: f64) {
    let list = if b.avg >= line { &mut c.off } else { &mut c.extra };
    match list.iter().position(|x| *x == b.base) { Some(i) => { list.remove(i); } None => list.push(b.base.clone()) }
}
pub fn pct(share: f64) -> String {
    let v = share * 100.;
    format!("{}%", js::num(if v >= 10. { js::round(v) } else { js::precision(v, 1) }))
}
pub fn note(all: &[ChanceBase], line: f64, c: &Chancing) -> String {
    let at = all.iter().filter(|b| b.avg >= line);
    let (n, off) = (at.clone().count(), at.filter(|b| !shown(b, line, c)).count());
    let more = all.iter().filter(|b| b.avg < line && shown(b, line, c)).count();
    let head = if n > 0 { format!("{n} base{} at the line today", if n == 1 { "" } else { "s" }) } else { "No base reaches the line today".into() };
    let parts: Vec<String> = [(off, "switched off"), (more, "added from under the line")].into_iter().filter(|p| p.0 > 0).map(|p| format!("{} {}", p.0, p.1)).collect();
    if parts.is_empty() { format!("{head}.") } else { format!("{head}: {}.", parts.join(", ")) }
}

impl Page {
    fn row(&self, i: usize, b: &ChanceBase, cx: &mut Context<Self>) -> AnyElement {
        let f = self.p.filter.read(cx);
        let (rates, on_) = (f.rates(), shown(b, self.line, &f.cfg.presets.chancing));
        let (built, line, filter) = (self.built.clone(), self.line, self.p.filter.clone());
        let set = on(move |_, _: &mut Window, cx: &mut App| {
            let Some(b) = built.as_ref().and_then(|x| x.chances.get(i)) else { return };
            filter.update(cx, |f, cx| f.edit(cx, |c| flip(&mut c.presets.chancing, b, line)));
        });
        let dim = |d: gpui::Div| d.when(!on_, |d| d.opacity(0.45));
        div().flex().flex_none().items_start().gap(px(8.)).body(SM)
            .child(div().pt(px(3.)).child(tick(("tick", i), on_, Some(set))))
            .child(dim(div()).flex_none().w(px(208.)).child(div().placed(("base", i)).text_color(FG).when(!on_, |d| d.line_through()).child(b.base.to_string()).tooltip(name_tip(&self.p.filter, b.base.to_string(), "normal", None))))
            .child(dim(div()).flex_none().w(px(72.)).flex().justify_end().child(div().placed(("avg", i)).child(rates.divs(b.avg)).tooltip(tip(format!("Average unique from a Chance Orb on {}", b.base)))))
            .child(dim(div()).flex_1().min_w_0().flex().flex_wrap().gap_x(px(10.)).gap_y(px(2.)).children(b.uniques.iter().enumerate().map(|(k, u)| {
                div().placed(k).flex().gap(px(4.)).text_color(UNIQUE).child(u.name.to_string()).child(div().text_color(FAINT).child(format!("{} · {}", rates.divs(u.chaos), pct(u.share))))
                    .tooltip(name_tip(&self.p.filter, u.name.to_string(), "unique", Some(format!("{} of chanced {}s", pct(u.share), b.base))))
            }))).into_any_element()
    }
}
impl Render for Page {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let f = self.p.filter.read(cx);
        let c = f.cfg.presets.chancing.clone();
        self.built = f.built.clone();
        let (divine, building) = (f.rates().divine.unwrap_or(0.), f.building);
        self.line = c.div * divine;
        let (line, built) = (self.line, self.built.clone());
        let all: &[ChanceBase] = built.as_ref().filter(|_| c.on && divine > 0.).map_or(&[], |b| &b.chances);
        let words = if !all.is_empty() { note(all, line, &c) } else if building && divine > 0. { String::new() } else { "Waiting for poe.ninja prices.".into() };
        let at = all.partition_point(|b| b.avg >= line);
        let (filter, typed) = (self.p.filter.clone(), self.p.filter.clone());
        let set_on = on(move |v, _: &mut Window, cx: &mut App| filter.update(cx, |f, cx| f.edit(cx, |c| c.presets.chancing.on = v)));
        let set_line = on(move |v: f64, _: &mut Window, cx: &mut App| if (0.1..=1000.).contains(&v) { typed.update(cx, |f, cx| f.edit(cx, |c| c.presets.chancing.div = v)) });
        let field = number("chancing-line", c.div, set_line, window, cx);
        let above: Vec<_> = (0..at).map(|i| self.row(i, &all[i], cx)).collect();
        let more = all[at..].iter().filter(|b| shown(b, line, &c)).count();
        let under = all.len() - at;
        let open = self.below;
        let below: Vec<_> = if open { (at..all.len()).map(|i| self.row(i, &all[i], cx)).collect() } else { vec![] };
        div().placed("chancing").flex().flex_col().size_full().overflow_y_scroll().gap(px(6.)).px(px(12.)).py(px(10.))
            .child(div().flex().flex_none().flex_wrap().items_center().gap(px(8.)).mb(px(4.))
                .child(toggle("on", c.on, "Show bases worth chancing: uniques on them average", set_on))
                .child(div().flex().items_center().gap(px(5.)).w(px(88.)).h(woke_ui::look::tall(24.)).px(px(7.)).border_1().border_color(LINE).rounded(px(2.)).bg(PANEL_2).body(SM).child(div().flex_1().child(field)).child(div().text_color(FAINT).child("div")))
                .child(info("info", INFO)))
            .when(c.on, |d| d.child(div().body(XS).text_color(FAINT).child(words)).child(div().flex().flex_col().flex_none().gap(px(2.)).children(above)))
            .when(under > 0, |d| d
                .child(div().placed("below").folds(open).reach().flex().flex_none().items_center().gap(px(6.)).mt(px(6.)).body(SM).text_color(DIM).cursor_pointer().hover(|s| s.text_color(FG))
                    .child(icon(if open { '\u{f078}' } else { '\u{f054}' }, px(9.)))
                    .child(SharedString::from(format!("Under the line: {under} base{}{}", if under == 1 { "" } else { "s" }, if more > 0 { format!(", {more} ticked") } else { String::new() })))
                    .on_click(cx.listener(|this, _, _, cx| { this.below = !this.below; cx.notify() })))
                .child(div().flex().flex_col().flex_none().gap(px(2.)).children(below)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn base(name: &str, avg: f64) -> ChanceBase { ChanceBase { base: name.into(), avg, uniques: vec![] } }
    #[test]
    fn what_the_note_counts() {
        let all = [base("Leather Belt", 90.), base("Prophecy Wand", 60.), base("Rusted Sword", 2.)];
        let mut c = Chancing { on: true, div: 1., off: vec![], extra: vec![] };
        assert_eq!(note(&all, 50., &c), "2 bases at the line today.");
        flip(&mut c, &all[0], 50.);
        flip(&mut c, &all[2], 50.);
        assert_eq!(note(&all, 50., &c), "2 bases at the line today: 1 switched off, 1 added from under the line.");
        flip(&mut c, &all[0], 50.);
        assert!(c.off.is_empty() && shown(&all[2], 50., &c));
        assert_eq!(note(&[], 50., &Chancing { on: true, div: 1., off: vec![], extra: vec![] }), "No base reaches the line today.");
        assert_eq!((pct(0.123), pct(0.0234), pct(1.)), ("12%".into(), "2%".into(), "100%".into()));
    }
}
