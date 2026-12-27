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
use woke_loot::chancing::{ChanceBase, Lines};
use woke_loot::compose::Built;
use woke_loot::js;
use woke_loot::presets::Chancing;
use woke_ui::widgets::tip;

const INFO: &str = "White bases worth a Chance Orb: uniques on them average the line, counted by how often each drops.\n- Or one unique is worth the second number: crown here, gold border on the ground.\n- Chase uniques count: they're why you chance.\n- Boss, league and recipe uniques are left out: a Chance Orb can't make them.\n- Runemastered and Runeforged bases only come as uniques, so they're left out.\n- Untick a base to leave it out; tick one under both lines to add it.\n- Without prices, no chancing rules are written.";

/// A chase unique's gold, as its base's border on the ground.
const CROWN: gpui::Rgba = c(0xffc828);

struct Page { p: PageCx, below: bool, built: Option<Arc<Built>>, lines: Lines }

pub fn view(p: &PageCx, _: &mut Window, cx: &mut App) -> AnyView {
    let p = p.clone();
    cx.new(|cx| {
        cx.observe(&p.filter, |_, _, cx| cx.notify()).detach();
        Page { p, below: false, built: None, lines: Lines { avg: 0., one: 0. } }
    }).into()
}

/// A base's tick: one the lines pick goes in `off`, any other in `extra`.
fn flip(c: &mut Chancing, b: &ChanceBase, lines: Lines) {
    let list = if lines.picks(b) { &mut c.off } else { &mut c.extra };
    match list.iter().position(|x| *x == b.base) { Some(i) => { list.remove(i); } None => list.push(b.base.clone()) }
}
pub fn pct(share: f64) -> String {
    let v = share * 100.;
    format!("{}%", js::num(if v >= 10. { js::round(v) } else { js::precision(v, 1) }))
}
pub fn note(all: &[ChanceBase], lines: Lines, c: &Chancing) -> String {
    let at = all.iter().filter(|b| lines.picks(b));
    let (n, off) = (at.clone().count(), at.filter(|b| !lines.shows(b, c)).count());
    let more = all.iter().filter(|b| !lines.picks(b) && lines.shows(b, c)).count();
    let head = if n > 0 { format!("{n} base{} at the line today", if n == 1 { "" } else { "s" }) } else { "No base reaches the line today".into() };
    let parts: Vec<String> = [(off, "switched off"), (more, "added from under the line")].into_iter().filter(|p| p.0 > 0).map(|p| format!("{} {}", p.0, p.1)).collect();
    if parts.is_empty() { format!("{head}.") } else { format!("{head}: {}.", parts.join(", ")) }
}

impl Page {
    fn row(&self, i: usize, b: &ChanceBase, cx: &mut Context<Self>) -> AnyElement {
        let f = self.p.filter.read(cx);
        let (rates, on_, chase) = (f.rates(), self.lines.shows(b, &f.cfg.presets.chancing), js::num(f.cfg.presets.chancing.chase));
        let (built, lines, filter) = (self.built.clone(), self.lines, self.p.filter.clone());
        let set = on(move |_, _: &mut Window, cx: &mut App| {
            let Some(b) = built.as_ref().and_then(|x| x.chances.get(i)) else { return };
            filter.update(cx, |f, cx| f.edit(cx, |c| flip(&mut c.presets.chancing, b, lines)));
        });
        let dim = |d: gpui::Div| d.when(!on_, |d| d.opacity(0.45));
        div().flex().flex_none().items_start().gap(px(8.)).body(SM)
            .child(div().pt(px(3.)).child(tick(("tick", i), on_, Some(set))))
            .child(dim(div()).flex_none().w(px(208.)).flex().flex_wrap().items_center().gap_x(px(6.)).child(div().placed(("base", i)).text_color(FG).when(!on_, |d| d.line_through()).child(b.base.to_string()).tooltip(name_tip(&self.p.filter, b.base.to_string(), "normal", None)))
                .when(self.lines.dear(b), |d| d.child(div().placed(("crown", i)).flex().flex_none().items_center().gap(px(4.)).px(px(5.)).border_1().border_color(CROWN).rounded(px(3.)).body(XS).line_height(px(14.)).text_color(CROWN).whitespace_nowrap()
                    .child(icon('\u{f521}', px(9.))).child(format!("{chase} div+")).tooltip(tip(format!("One unique on {} is worth {chase} div or more", b.base))))))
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
        self.lines = Lines::of(&c, divine);
        let (lines, built) = (self.lines, self.built.clone());
        let all: &[ChanceBase] = built.as_ref().filter(|_| c.on && divine > 0.).map_or(&[], |b| &b.chances);
        let words = if !all.is_empty() { note(all, lines, &c) } else if building && divine > 0. { String::new() } else { "Waiting for poe.ninja prices.".into() };
        let (at, under): (Vec<usize>, Vec<usize>) = (0..all.len()).partition(|&i| lines.picks(&all[i]));
        let (filter, typed, typed_one) = (self.p.filter.clone(), self.p.filter.clone(), self.p.filter.clone());
        let set_on = on(move |v, _: &mut Window, cx: &mut App| filter.update(cx, |f, cx| f.edit(cx, |c| c.presets.chancing.on = v)));
        let set_line = on(move |v: f64, _: &mut Window, cx: &mut App| if (0.1..=1000.).contains(&v) { typed.update(cx, |f, cx| f.edit(cx, |c| c.presets.chancing.div = v)) });
        let set_one = on(move |v: f64, _: &mut Window, cx: &mut App| if (1. ..=10000.).contains(&v) { typed_one.update(cx, |f, cx| f.edit(cx, |c| c.presets.chancing.chase = v)) });
        let field = number("chancing-line", c.div, set_line, window, cx);
        let one = number("chancing-one", c.chase, set_one, window, cx);
        let boxed = |w: f32, field: AnyElement| div().flex().flex_none().items_center().gap(px(5.)).w(px(w)).h(woke_ui::look::tall(24.)).px(px(7.)).border_1().border_color(LINE).rounded(px(2.)).bg(PANEL_2).body(SM).child(div().flex_1().child(field)).child(div().text_color(FAINT).child("div"));
        let above: Vec<_> = at.iter().map(|&i| self.row(i, &all[i], cx)).collect();
        let more = under.iter().filter(|&&i| lines.shows(&all[i], &c)).count();
        let open = self.below;
        let below: Vec<_> = if open { under.iter().map(|&i| self.row(i, &all[i], cx)).collect() } else { vec![] };
        let under = under.len();
        div().placed("chancing").flex().flex_col().size_full().overflow_y_scroll().gap(px(6.)).px(px(12.)).py(px(10.))
            .child(div().flex().flex_none().flex_wrap().items_center().gap(px(8.)).mb(px(4.))
                .child(toggle("on", c.on, "Show bases worth chancing: uniques on them average", set_on))
                .child(boxed(88., field)).child(div().body(SM).child("or one is worth")).child(boxed(96., one))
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
        let mut c = Chancing { on: true, div: 1., chase: 50., off: vec![], extra: vec![] };
        let lines = Lines { avg: 50., one: 1000. };
        assert_eq!(note(&all, lines, &c), "2 bases at the line today.");
        flip(&mut c, &all[0], lines);
        flip(&mut c, &all[2], lines);
        assert_eq!(note(&all, lines, &c), "2 bases at the line today: 1 switched off, 1 added from under the line.");
        flip(&mut c, &all[0], lines);
        assert!(c.off.is_empty() && lines.shows(&all[2], &c));
        // One dear unique picks a base far under the average, and its tick then switches it off.
        let belt = ChanceBase { base: "Heavy Belt".into(), avg: 3., uniques: vec![woke_loot::chancing::ChanceUnique { name: "Mageblood".into(), chaos: 9000., share: 0.001 }] };
        assert!(lines.dear(&belt) && lines.shows(&belt, &c) && !Lines { one: 9001., ..lines }.shows(&belt, &c));
        flip(&mut c, &belt, lines);
        assert!(c.off == ["Heavy Belt"] && !lines.shows(&belt, &c));
        assert_eq!(note(&[belt], lines, &c), "1 base at the line today: 1 switched off.");
        assert_eq!(note(&[], lines, &Chancing { on: true, div: 1., chase: 50., off: vec![], extra: vec![] }), "No base reaches the line today.");
        assert_eq!((pct(0.123), pct(0.0234), pct(1.)), ("12%".into(), "2%".into(), "100%".into()));
    }
}
