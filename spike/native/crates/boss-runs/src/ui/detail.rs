//! The boss picked: its numbers on top, its tabs, and beside them how much
//! luck it takes and what it costs to get in.
use super::bits::{PAD, boxed, caps, chip, sign_of, strong};
use super::{BossRunsWindow, Tab, What, words};
use crate::calc::Weighed;
use crate::luck::{Bar, Luck, SWINGY};
use crate::table::Tier;
use crate::times::clock;
use gpui::{AnyElement, Context, IntoElement, Rgba, ScrollEvent, SharedString, Window, div, prelude::*, px, relative};
use woke_net::js;
use woke_ui::look::{art, tall, wide};
use woke_ui::parts::item;
use woke_ui::parts::look::*;
use woke_ui::parts::{bars, on};
use woke_ui::parts::scrollbar::scrollbar;
use woke_ui::parts::reach::ByKey as _;
use woke_ui::parts::tabs::{tab, tabs};
use woke_ui::places::Placed as _;
use woke_ui::text_input::{well, wheel};
use woke_ui::widgets::{Act, tip, tip_acts};

impl BossRunsWindow {
    pub(super) fn detail(&self, w: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let now = self.now.clone();
        let Some(it) = now.bosses.get(now.open) else { return div().into_any_element() };
        let (worth, b) = (&it.worth, &it.worth.boss);
        let me = cx.entity().downgrade();
        let pick = on(move |t: Tab, _: &mut Window, cx: &mut gpui::App| { let _ = me.update(cx, |this, cx| { this.keep(cx); this.tab = t; cx.notify() }); });
        let counted = b.source.as_ref().and_then(|s| s.kills);
        let kills = tab(Tab::Kills, "My kills");
        let all = vec![tab(Tab::Drops, "Drops"), if worth.kills > 0 { kills.count(worth.kills) } else { kills }, tab(Tab::Rates, "Rates & sources")];
        let page = match self.tab { Tab::Drops => self.drops(it, w, cx), Tab::Kills => self.kills(it, w, cx), Tab::Rates => self.rates(it, w, cx) };
        div().flex().flex_col().flex_1().min_w_0().min_h_0()
            .child(div().flex().flex_none().items_center().gap(px(8.)).px(PAD).pt(px(10.)).pb(px(6.))
                .child(div().flex_1().min_w_0().truncate().label(XL).child(b.name.clone()))
                .children(counted.map(|n| chip("counted", false, false).when(n >= 1000., |d| d.text_color(UP)).child(format!("{} community kills", js::locale(n)))))
                .when(worth.kills > 0, |d| d.child(chip("mine", false, false).child(format!("{} of my kills", worth.kills)))))
            .child(self.hero(it, cx))
            .child(div().flex_none().px(PAD).child(tabs("boss-tabs", &self.tab, all, art(now.poe2), pick, w, cx)))
            .child(div().flex().flex_1().min_h_0()
                .child(div().relative().flex().flex_1().min_w_0()
                    .child(div().placed(SharedString::from(format!("page-{}-{:?}", b.id, self.tab))).flex().flex_col().flex_1().min_w_0().overflow_y_scroll().track_scroll(&self.scroll[1]).child(page))
                    .child(scrollbar("page-bar", &self.scroll[1], w, cx)))
                .child(self.side(it, cx)))
            .into_any_element()
    }
    fn hero(&self, it: &Weighed, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let (w, money) = (&it.worth, self.money());
        // A boss whose drops nobody has counted has no loot to show.
        let rated = w.drops.iter().any(|d| d.chance.is_some_and(|c| c > 0.));
        let cell = |name: &'static str, ink: Rgba, value: AnyElement| div().flex().flex_col().flex_1().min_w_0().child(caps(name)).child(div().flex().num(XL).text_color(ink).child(value));
        let price = |id: &'static str, v: Option<f64>| money.show(id, v, XL).into_any_element();
        let mine = |what: What, name: &'static str, this: &Self, cx: &mut Context<Self>| div().flex().flex_col().flex_1().min_w_0()
            .child(div().flex().items_center().gap(px(4.)).child(caps(name)).child(icon('\u{f304}', px(9.)).text_color(FAINT).opacity(0.7)))
            .child(div().flex().num(XL).child(this.set_cell(what, cx)));
        div().flex().flex_none().gap(px(10.)).px(PAD).pb(px(8.))
            .child(cell("Entry", FG, price("entry", w.entry_missing.is_empty().then_some(w.entry))))
            .child(cell("Loot / run", FG, price("loot", rated.then_some(w.loot))))
            .when(w.boss.tier == Tier::Nightmare, |d| d.child(mine(What::Frags, "Frags / kill", self, cx)))
            .child(cell("Profit / run", sign_of(w.profit), price("profit", w.ready.then_some(w.profit))))
            .child(mine(What::RunTime, "Run time", self, cx))
            .child(cell("Per hour", sign_of(w.per_hour), price("per-hour", w.ready.then_some(w.per_hour))))
    }
    /// A number you set: a click to type, the wheel to step. The box takes its place, so nothing around it moves.
    fn set_cell(&self, what: What, cx: &mut Context<Self>) -> AnyElement {
        let time = what == What::RunTime;
        let id = if time { "run-time" } else { "frags" };
        if let Some(t) = self.typing.as_ref().filter(|_| self.is_typing(&what)) { return well(true).placed(id).w(wide(90.)).h(tall(25.)).px(px(4.)).num(XL).child(t.field.clone()).into_any_element() }
        let v = self.turned(&what);
        let text = if time { clock(v) } else { js::num(v) };
        let says = if time { "Run time, as m:ss or minutes" } else { "Uber fragments the boss drops a kill. More with higher Atlas Drops on the map." };
        let (typed, turned, was) = (what.clone(), what, text.clone());
        div().placed(id).flex_none().h(tall(25.)).border_b_1().border_dashed().border_color(LINE_STRONG).cursor_text().reach().hover(|s| s.border_color(GOLD).text_color(GOLD)).child(text)
            .tooltip(tip_acts(says, vec![(Act::Click, "Type".into()), (Act::Wheel, if time { "±10 s" } else { "±0.5" }.into())], None))
            .on_click(cx.listener(move |this, _, w, cx| this.type_in(typed.clone(), was.clone(), 1., w, cx)))
            .on_scroll(cx.listener(move |this, e: &ScrollEvent, _, cx| if let Some(up) = wheel::notch(id, e, cx) { this.turn(turned.clone(), up, cx) }))
            .into_any_element()
    }
    fn side(&self, it: &Weighed, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let (b, money) = (&it.worth.boss, self.money());
        let entry = b.entry.iter().zip(&it.worth.entry_prices).enumerate().map(|(i, (e, p))| {
            let named = self.named(&e.name, None);
            let row = div().placed(("entry", i)).flex().items_center().gap(px(10.)).body(MD)
                .child(div().flex().flex_1().min_w_0().items_center().gap(px(4.)).child(item::art(&named, 16., '\u{f12e}')).child(div().min_w_0().truncate().child(if e.qty > 1. { format!("{}× {}", js::num(e.qty), e.name) } else { e.name.clone() })))
                .child(money.show("price", *p, MD));
            item::names(row, named, &self.at.popups, Vec::new)
        });
        let note = if self.now.prefs.own_entry { Some("Counted as free (you own them).") } else if b.entry_unknown { Some("Not known yet.") } else { None };
        let id = b.id.clone();
        div().placed("side").flex().flex_col().flex_none().w(wide(240.)).gap(px(10.)).px(PAD).py(px(10.)).overflow_y_scroll()
            .children(it.luck.as_ref().map(|l| self.luck(l)))
            .child(boxed().child(caps("Entry")).children(entry).children(note.map(|n| div().num(XS).text_color(FAINT).child(n))))
            .child(strong("log-kill").child(icon('\u{2b}', XS)).child("Log a kill").on_click(cx.listener(move |this, _, _, cx| this.start_log(id.clone(), cx))))
    }
    fn luck(&self, l: &Luck) -> impl IntoElement + use<> {
        let money = self.money();
        let line = |name: SharedString, value: AnyElement| div().flex().items_center().justify_between().gap(px(10.)).body(MD).child(div().min_w_0().text_color(DIM).child(name)).child(div().flex_none().num(MD).child(value));
        let price = |id: &'static str, v: f64| div().text_color(sign_of(v)).child(money.show(id, Some(v), MD)).into_any_element();
        let bar = Bar::new(l.top_share);
        let top = l.runs_for_top.filter(|_| l.top_share >= 0.25);
        let name = l.top_name.as_deref().unwrap_or("");
        boxed().child(caps("Luck check"))
            .child(line("Runs that beat entry".into(), format!("~{}%", words::whole_percent(l.beat_entry)).into_any_element()))
            .child(line("Typical run".into(), price("typical", l.median_profit)))
            .children(top.map(|runs| line(format!("Runs for one {}", name.strip_suffix(" Support").unwrap_or(name)).into(), format!("~{}", js::num(js::round(runs))).into_any_element())))
            .children(top.map(|_| line("Profit without it".into(), price("without", l.profit_without_top))))
            .child(div().placed("luck-bar").flex().items_center().gap(px(8.)).tooltip(tip(bar.tip.clone()))
                .child(div().flex_none().num(XS).text_color(DIM).child("Top drop"))
                .child(div().flex_1().min_w_0().child(bars::share(bar.share, if bar.swingy { WARN } else { UP }, Some(SWINGY))))
                .child(chip("luck-word", false, false).text_color(if bar.swingy { WARN } else { UP }).line_height(relative(1.2)).child(bar.word())))
    }
}
