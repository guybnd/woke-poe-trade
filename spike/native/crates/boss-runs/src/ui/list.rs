//! The bosses, best first.
use super::bits::{PAD, sign_of};
use super::{BossRunsWindow, Tab, words};
use crate::calc::{Weighed, by_place, dearest, rank};
use crate::feature::Do;
use crate::prefs::{Edit, Sort};
use gpui::{Context, Div, IntoElement, MouseButton, MouseDownEvent, SharedString, Stateful, div, prelude::*, px};
use std::collections::HashSet;
use woke_ui::look::{art, wide};
use woke_ui::parts::bits::ask;
use woke_ui::parts::group;
use woke_ui::parts::item::{self, Named};
use woke_ui::parts::look::*;
use woke_ui::parts::popup::{Entry, item as line};
use woke_ui::parts::on;
use woke_ui::parts::states::skeleton;
use woke_ui::parts::reach::ByKey as _;
use woke_ui::places::Placed as _;
use woke_ui::widgets::tip;

impl BossRunsWindow {
    pub(super) fn list(&self, waits: bool, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let s = self.now.clone();
        let around = |list: Stateful<Div>| div().relative().flex().flex_col().flex_none().w(wide(256.)).border_r_1().border_color(LINE).child(list);
        let list = div().placed("bosses").flex().flex_col().flex_1().min_h_0().pb(px(8.)).overflow_y_scroll().track_scroll(&self.scroll[0]);
        if waits { return around(list.child(skeleton("waits", 9))) }
        let r = rank(&s.bosses, s.sort);
        let set = art(s.poe2);
        let mut had = HashSet::new();
        let varies: Vec<&String> = s.bosses.iter().flat_map(|w| &w.worth.varies).filter(|n| had.insert(*n)).collect();
        // Those count as nothing until one click checks them all.
        let foot = (!varies.is_empty()).then(|| {
            let busy = varies.iter().any(|n| s.asked.contains(*n));
            div().flex().flex_none().flex_wrap().gap_x(px(4.)).px(PAD).py(px(6.)).body(XS).text_color(DIM)
                .child(div().max_w_full().child(format!("* Leaves out {} unidentified {} with no price yet.", varies.len(), if varies.len() == 1 { "unique" } else { "uniques" })))
                .child(div().placed("check-varies").text_color(ACCENT).when(!busy, |d| d.cursor_pointer().reach().hover(|s| s.underline()).on_click(cx.listener(|this, _, _, cx| if this.can_look_up(cx) { this.of.act(Do::LookUp { all: true }) }))).child(if busy { "Checking…" } else { "Check Them" }))
                .child(div().text_color(FAINT).child("· 1 trade search each"))
        });
        if s.poe2 {
            return around(list.children(by_place(&s.bosses, s.sort).into_iter().flat_map(|(place, l)| {
                let head = group(place, set).child(div().relative().num(SM).text_color(DIM).child(l.len().to_string())).into_any_element();
                std::iter::once(head).chain(l.into_iter().map(|i| self.boss(i, s.bosses[i].worth.ready, cx).into_any_element()).collect::<Vec<_>>())
            }).collect::<Vec<_>>()).children(foot))
        }
        around(list.child(group("Profitable Now", set))
            .children(r.good.iter().map(|i| self.boss(*i, true, cx)))
            .when(r.good.is_empty(), |d| d.child(div().px(PAD).py(px(4.)).body(XS).text_color(FAINT).child("Nothing in profit at these prices.")))
            .when(!r.losing.is_empty(), |d| d.child(group("Likely Unprofitable", set).child(ask("why-unlikely", words::UNLIKELY))).children(r.losing.iter().map(|i| self.boss(*i, true, cx))))
            .when(!r.no_data.is_empty(), |d| d.child(group("Needs Data", set)).children(r.no_data.iter().map(|i| self.boss(*i, false, cx)))).children(foot))
    }
    /// `known`: its profit means something.
    fn boss(&self, i: usize, known: bool, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let w: &Weighed = &self.now.bosses[i];
        let (b, lit, money) = (&w.worth.boss, i == self.now.open, self.money());
        let (id, picked) = (b.id.clone(), b.id.clone());
        // One you find on the Atlas goes by its dearest drop.
        let entry = b.entry.first().map(|e| &e.name).or(dearest(&w.worth.drops, 1).first().map(|d| &d.name)).map_or(Named::default(), |n| self.named(n, None));
        let per_run = self.now.sort == Sort::Run;
        let v = if per_run { w.worth.profit } else { w.worth.per_hour };
        let left_out = (!w.worth.varies.is_empty()).then(|| div().placed("varies").text_color(FAINT).child("*").tooltip(tip(format!("Leaves out {}: unidentified, no price until checked on trade.", w.worth.varies.join(", ")))));
        let end = if known {
            div().flex().flex_none().items_center().num(MD).text_color(sign_of(v)).child(money.show("value", Some(v), MD)).when(!per_run, |d| d.child("/h"))
                .children(left_out)
                .when(w.worth.estimated > 0, |d| d.child(div().placed("estimate").ml(px(3.)).text_color(WARN).child("~").tooltip(tip("Uses estimated drop chances, not measured kills")))).into_any_element()
        } else if self.now.poe2 {
            let faint = div().placed("no-profit").flex().flex_none().items_center().gap(px(4.)).body(XS).text_color(FAINT);
            if w.worth.loot > 0. { faint.child("loot").child(money.show("value", Some(w.worth.loot), XS)).children(left_out).tooltip(tip("What a kill gives. Its entry has no price, so the profit isn't known.")).into_any_element() }
            else { faint.child(if b.drops.is_empty() { "no drop list" } else if b.fight.is_some_and(|f| f.is_counted()) { "no prices" } else { "no rates yet" }).into_any_element() }
        } else {
            div().flex().flex_none().items_center().gap(px(4.)).body(XS).text_color(FAINT).child("entry").child(money.show("value", w.worth.entry_missing.is_empty().then_some(w.worth.entry), XS)).into_any_element()
        };
        div().placed(SharedString::from(format!("boss-{id}"))).relative().flex().flex_none().flex_col().gap(px(1.)).pl(PAD).pr(px(6.)).py(px(6.)).border_b_1().border_color(LINE_SOFT).cursor_pointer().reach_row()
            .hover(|s| s.bg(ACCENT_SOFT)).when(lit, |d| d.bg(ACCENT_SOFT).child(div().absolute().left_0().top_0().bottom_0().w(px(2.)).bg(ACCENT)))
            .child(div().flex().items_center().gap(px(8.)).body(MD)
                .child(item::art(&entry, 16., '\u{f54c}')).child(div().flex_1().min_w_0().truncate().when(!known, |d| d.text_color(DIM)).child(b.name.clone())).child(end))
            .when(known || self.now.poe2, |d| d.child(div().body(SM).text_color(DIM).truncate().child(words::subline(w))))
            .on_click(cx.listener(move |this, _, _, cx| { this.keep(cx); this.edit(Edit::Select(picked.clone())) }))
            .on_mouse_down(MouseButton::Right, cx.listener(move |this, e: &MouseDownEvent, _, cx| { let m = this.boss_menu(&id, cx); this.menu(e, m, cx) }))
    }
    fn boss_menu(&self, id: &str, cx: &mut Context<Self>) -> Vec<Entry> {
        let me = cx.entity().downgrade();
        let go = |words: &'static str, sign: char, tab: Option<Tab>| {
            let (me, id) = (me.clone(), id.to_string());
            line(words, on(move |(), _, cx| { let _ = me.update(cx, |this, cx| {
                this.edit(Edit::Select(id.clone()));
                match tab { Some(t) => { this.tab = t; cx.notify() } None => this.start_log(id.clone(), cx) }
            }); })).sign(sign).into()
        };
        let mut all: Vec<Entry> = vec![go("Log a Kill", '\u{2b}', None), go("Drops", '\u{f3a5}', Some(Tab::Drops)), go("My Kills", '\u{f54c}', Some(Tab::Kills)), go("Rates & Sources", '\u{25}', Some(Tab::Rates))];
        if let Some(src) = self.now.bosses.iter().find(|w| w.worth.boss.id == id).and_then(|w| w.worth.boss.source.as_ref()) {
            let url = src.url.clone();
            all.push(line("Open Drop-rate Source", on(move |(), _, cx: &mut gpui::App| woke_ui::open_link(&url, cx))).sign('\u{f35d}').into());
        }
        all
    }
}
