//! PoE 2's lineage gems: where each one drops, how often, and what that is worth a kill.
use super::bits::{PAD, col, head, row};
use super::{BossRunsWindow, Tab};
use crate::feature::Shop;
use crate::prefs::Edit;
use crate::prices::Prices;
use gpui::{Context, IntoElement, SharedString, div, prelude::*, px};
use woke_net::boss2::{self, Kind, Origin, RAISES};
use woke_ui::look::{BAR, wide};
use woke_ui::parts::bits::{ask, parted_tip};
use woke_ui::parts::item;
use woke_ui::parts::look::*;
use woke_ui::parts::reach::ByKey as _;
use woke_ui::places::Placed as _;
use woke_ui::widgets::tip;

const COLS: [f32; 4] = [330., 90., 110., 110.];
const WHY: &str = "An estimate: the gem's chance times its price.\n\n- Chances are what players counted, from poe2wiki. ~ is rounded, ? isn't known.\n- A chance in amber was counted before patch 0.5 and may have changed.\n- Prices are poe.ninja's.";

impl BossRunsWindow {
    pub(super) fn lineage(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let price = |n: &str| match &self.now.shop { Some(Shop::Two(p)) => p.price(n, None), _ => None };
        let mut all: Vec<_> = boss2::gems().iter().filter(|g| self.kind == Kind::All || g.from.iter().any(|o| o.kind() == self.kind)).map(|g| (g, price(g.name))).collect();
        all.sort_by(|a, b| b.1.unwrap_or(-1.).total_cmp(&a.1.unwrap_or(-1.)));
        let rows = all.into_iter().map(|(g, p)| self.lineage_row(g, p, cx).into_any_element()).collect::<Vec<_>>();
        div().flex().flex_col().flex_1().min_h_0().border_t_1().border_color(LINE)
            // As far from the edge as the rows, which have the bar beside them.
            .child(head().pr(PAD + BAR).child(div().flex_1().min_w_0().child("Gem")).child(col(COLS[0]).justify_start().child("Drops from")).child(col(COLS[1]).child("Chance")).child(col(COLS[2]).child("Price")).child(col(COLS[3]).gap(px(5.)).child("Per kill").child(ask("why-gems", WHY))))
            .child(div().placed("gems").flex().flex_col().flex_1().min_h_0().pb(px(8.)).overflow_y_scroll().children(rows))
    }
    fn lineage_row(&self, g: &'static boss2::Gem, price: Option<f64>, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let (o, money, named) = (g.from[0], self.money(), self.named(g.name, None));
        let more = g.from.len() - 1;
        let from = match o { Origin::AnyMap => "Any map".to_string(), o => { let t = o.full(); let mut c = t.chars(); c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str()) } };
        let (title, basis, lines) = o.hover(g.name);
        let boss = if let Origin::Boss(f, _) = o { Some(f.id.clone()) } else { None };
        let name = item::names(div().id("name"), named.clone(), &self.at.popups, Vec::new).flex().flex_1().min_w_0().items_center().gap(px(6.)).child(item::art(&named, 18., '\u{f3a5}')).child(div().min_w_0().truncate().child(g.name));
        let share = o.chance().share();
        row().placed(SharedString::from(format!("gem-{}", g.name))).hover(|s| s.bg(ACCENT_SOFT)).child(name)
            .child(div().placed("from").flex().flex_none().w(wide(COLS[0])).gap(px(5.)).text_color(DIM)
                .child(div().min_w_0().truncate().child(from)).when(more > 0, |d| d.child(div().flex_none().text_color(FAINT).child(format!("+{more}"))).tooltip(tip(g.lines().join("\n"))))
                .when_some(boss, |d, id| d.cursor_pointer().reach().hover(|s| s.underline().text_color(FG)).on_click(cx.listener(move |this, _, _, cx| { this.edit(Edit::Select(id.clone())); (this.gems, this.tab) = (false, Tab::Drops); cx.notify() }))))
            .child(col(COLS[1]).placed("chance").num(MD).text_color(if share.is_none() { FAINT } else if o.is_old() { WARN } else { FG }).cursor(woke_ui::cursors::HELP).child(o.text()).tooltip(parted_tip(title, basis, RAISES, lines)))
            .child(col(COLS[2]).child(money.show("price", price, MD)))
            .child(col(COLS[3]).child(match share.zip(price) { Some((s, p)) => money.show("per-kill", Some(s * p), MD), None => div().placed("per-kill").text_color(FAINT).child("?") }))
    }
}
