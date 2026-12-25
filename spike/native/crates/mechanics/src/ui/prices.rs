//! What a mechanic drops, by price: the window's middle column, and the first
//! few of it on the icon's card.
use super::bits::{Money, faint, kind_picture, named, picture, price, row};
use crate::rows::{Rank, Shown};
use gpui::{AnyElement, App, Entity, SharedString, div, linear_color_stop, linear_gradient, prelude::*, px, relative};
use woke_ui::art::Set;
use woke_ui::parts::{On, group};
use woke_ui::parts::item::names;
use woke_ui::parts::look::*;
use woke_ui::parts::popup::Popups;
use woke_ui::parts::states::{chip_button, skeleton};
use woke_ui::places::Placed as _;
use woke_ui::widgets::tip;

const ESTIMATE: &str = "Estimate: poe.ninja has no price yet, so this is the last league's first-days price (or a guess from its filter tier).";

pub struct Prices<'a> {
    pub groups: Vec<&'a Shown>,
    /// There are prices.
    pub loaded: bool,
    pub money: Money,
    pub set: Set,
    pub popups: &'a Entity<Popups>,
    /// Only so many of each.
    pub top: Option<usize>,
    /// Shows one kind of them, or all again.
    pub pick: Option<On<Option<String>>>,
}
impl Prices<'_> {
    pub fn show(&self) -> Vec<AnyElement> { self.groups.iter().enumerate().map(|(i, g)| self.group(i, g)).collect() }
    fn group(&self, at: usize, g: &Shown) -> AnyElement {
        let of = g.group;
        let title = of.unit.map_or_else(|| of.label.clone(), |n| format!("{} (per {})", of.label, woke_net::js::num(n)));
        let none = || match g.picked { Some(k) => format!("Nothing priced from {}.", k.label), None => "poe.ninja has no prices for these.".into() };
        let most = self.top.unwrap_or(usize::MAX);
        div().placed(SharedString::from(format!("group-{at}"))).flex().flex_none().flex_col().child(group(title, self.set))
            .when_some(self.pick.as_ref().filter(|_| !of.kinds.is_empty() && self.loaded), |d, pick| d.child(div().flex().flex_wrap().gap(px(4.)).px(super::bits::PAD).pt(px(4.)).pb(px(6.)).children(of.kinds.iter().map(|k| {
                let (lit, pick, id) = (g.picked == Some(k), pick.clone(), k.id.clone());
                chip_button(SharedString::from(format!("kind-{id}")), lit).children(kind_picture(k, 14.)).child(k.label.clone()).tooltip(tip(if lit { "Show all".into() } else { format!("Show only {}", k.label) }))
                    .on_click(move |_, w, cx: &mut App| pick((!lit).then(|| id.clone()), w, cx))
            }))))
            .map(|d| if !self.loaded { d.child(skeleton(SharedString::from(format!("waits-{at}")), most.min(4))) }
                else if g.only_thin { d.child(faint("Only thin-market prices here, and Skip low confidence hides them.")) }
                else if g.rows.is_empty() { d.child(faint(none())) }
                else { d.children((0..g.rows.len().min(most)).map(|i| self.row(at, g, i))) })
            .into_any_element()
    }
    fn row(&self, at: usize, g: &Shown, i: usize) -> AnyElement {
        let r = &g.rows[i];
        let full = &r.of.name;
        let bar = linear_gradient(90., linear_color_stop(ACCENT.alpha(0.16), 0.), linear_color_stop(ACCENT.alpha(0.07), 1.));
        let small = || div().flex_none().whitespace_nowrap().body(XS).text_color(FAINT);
        let name = div().placed(SharedString::from(format!("{full}-{}", r.of.variant))).flex().items_center().gap(px(5.)).min_w_0()
            .children(r.kind.is_none().then(|| picture(&r.of, 18.))).child(div().min_w_0().line_height(relative(1.2)).line_clamp(2).child(r.short.clone().unwrap_or_else(|| full.to_string())));
        row().id((SharedString::from(format!("row-{at}")), i)).gap(px(5.))
            // Its share of the group's best is the row's ground.
            .child(div().absolute().left_0().top(px(1.)).bottom(px(1.)).w(relative(g.bar(i))).bg(bar).border_r_1().border_color(ACCENT.alpha(0.3)))
            .children(r.kind.and_then(|k| Some(div().placed("kind").relative().flex_none().child(kind_picture(k, 18.)?).tooltip(tip(format!("The {}", k.label))))))
            .child(names(name, named(&r.of), self.popups, Vec::new))
            .children(r.tag.clone().map(|t| small().child(t)))
            .children(r.of.guess.then(|| small().id("estimate").child("est.").tooltip(tip(ESTIMATE))))
            .children(g.rank(i).map(|k| { let best = k == Rank::Best; div().flex_none().label(XS).text_color(if best { UP } else { FAINT }).child(if best { "best" } else { "next" }) }))
            .child(div().flex_1()).child(price(r, g.group.unit.is_none(), self.money))
            .into_any_element()
    }
}
