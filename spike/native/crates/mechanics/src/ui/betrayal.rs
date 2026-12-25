//! The Immortal Syndicate in the window: a division's slots by worth, what to
//! do about the ones you starred, and the whole board beside it.
use super::MechanicsWindow;
use super::bits::{PAD, group, row};
use crate::betrayal::{Advice, Slot, advice, divisions, goals, members, of_division, reward_first};
use crate::feature::Do;
use crate::prefs::Edit;
use gpui::{AnyElement, Context, Div, IntoElement, SharedString, Window, div, prelude::*, px};
use woke_ui::look::{art, wide};
use woke_ui::parts::bits::{icon_button, info};
use woke_ui::parts::choose::choose;
use woke_ui::parts::look::*;
use woke_ui::parts::on;
use woke_ui::parts::reach::ByKey as _;
use woke_ui::parts::search::search;
use woke_ui::parts::tabs::{tab, tabs};
use woke_ui::places::Placed as _;
use woke_ui::widgets::tip;

/// A slot's reward in full, with what its value is made of.
fn told(s: &Slot, money: super::bits::Money) -> String {
    match &s.worth {
        None => s.reward.clone(),
        Some(w) if w.count <= 1 => if w.best == s.reward { s.reward.clone() } else { format!("{}\n{}", s.reward, w.best) },
        Some(w) => format!("{}\nTypical value (median of {} possible items). Up to {}: {}", s.reward, w.count, money.rates.price(w.most), w.best),
    }
}
impl MechanicsWindow {
    pub(super) fn divisions(&self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let me = cx.entity().downgrade();
        let pick = on(move |d: usize, _, cx| { let _ = me.update(cx, |this, cx| { this.division = d; cx.notify() }); });
        let all = divisions().iter().enumerate().map(|(i, d)| tab(i, d.0.clone())).collect();
        div().flex_none().px(px(6.)).pt(px(6.)).child(tabs("divisions", &self.division, all, art(self.now.poe2), pick, w, cx))
    }
    pub(super) fn slots(&self) -> Vec<AnyElement> {
        of_division(&self.now.slots, self.division).into_iter().map(|s| {
            let key = s.key();
            row().placed(SharedString::from(format!("slot-{key}")))
                .child(div().placed("star").flex().flex_none().items_center().justify_center().size(px(20.)).cursor_pointer().reach().text_color(if s.starred { GOLD_HI } else { DIM }).hover(|s| s.text_color(FG))
                    .child(if s.starred { icon('\u{f005}', SM) } else { outline_icon('\u{f005}', SM) }).tooltip(tip(if s.starred { "Unstar" } else { "Star this slot" })).on_click(self.stars(key)))
                .child(div().flex_none().w(wide(76.)).truncate().child(s.member))
                .child(div().id("reward").flex_1().min_w_0().truncate().text_color(DIM).child(reward_first(&s.reward)).tooltip(tip(told(s, self.money()))))
                .children(s.chaos().map(|c| self.money().show("price", c).when(s.hot, |d| d.text_color(UP))))
                .into_any_element()
        }).collect()
    }
    fn stars(&self, key: String) -> impl Fn(&gpui::ClickEvent, &mut Window, &mut gpui::App) + 'static {
        let of = self.of.clone();
        move |_, _, _| of.act(Do::Edit(Edit::Star(key.clone())))
    }
    /// One button a division: where that member is now.
    fn whereabouts(&self, member: &str, cx: &mut Context<Self>) -> Div {
        let now = self.now.prefs.at.get(member).copied();
        div().flex().flex_none().gap(px(2.)).children(divisions().iter().enumerate().map(|(i, (name, short))| {
            let (lit, member) = (now == Some(i), member.to_string());
            div().placed(SharedString::from(format!("at-{member}-{i}"))).flex().flex_none().items_center().justify_center().min_w(px(20.)).h(woke_ui::look::tall(20.)).px(px(4.)).num(XS).rounded(px(2.)).border_1().cursor_pointer().reach()
                .map(|d| if lit { d.bg(ACCENT).border_color(ACCENT).text_color(c(0x14100a)) } else { d.bg(PANEL_2).border_color(LINE).text_color(DIM).hover(|s| s.border_color(FRAME_HI).text_color(FG)) })
                .child(short.clone()).tooltip(tip(name.clone())).on_click(cx.listener(move |this, _, _, _| this.of.act(Do::Edit(Edit::At { member: member.clone(), division: i }))))
        }))
    }
    pub(super) fn plan(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let (p, set) = (self.now.prefs.clone(), art(self.now.poe2));
        let at = |m: &str| p.at.get(m).copied();
        let goals = goals(&p.stars);
        let board = woke_ui::widgets::button("board").reach().child(icon('\u{f00a}', XS)).child(if self.board { "Hide board" } else { "Full board" }).on_click(cx.listener(|this, _, _, cx| { this.board = !this.board; cx.notify() }));
        let mut out: Vec<AnyElement> = vec![
            div().flex().flex_none().px(PAD).pt(px(8.)).pb(px(4.)).child(board).into_any_element(),
            group(div().flex().gap(px(5.)).child("Goals").child(div().text_color(FAINT).child("(starred slots)")), set).into_any_element(),
        ];
        if goals.is_empty() {
            out.push(div().flex_none().px(PAD).pt(px(4.)).pb(px(8.)).body(XS).text_color(DIM).child("Star the slots you want (left) and this turns into a to-do list.").into_any_element());
            return out;
        }
        out.extend(goals.iter().map(|g| {
            let done = at(&g.member) == Some(g.division);
            div().placed(SharedString::from(format!("goal-{}", g.member))).flex().flex_none().items_center().gap(px(6.)).px(PAD).py(px(3.)).body(MD)
                .child(if done { icon('\u{f058}', SM).text_color(UP) } else { outline_icon('\u{f111}', SM).text_color(ACCENT) }.flex_none())
                .child(div().flex_1().min_w_0().truncate().child(format!("{} → {}", g.member, divisions()[g.division].0)))
                .child(self.whereabouts(&g.member, cx)).into_any_element()
        }));
        let (what, says) = advice(&self.met, &goals, at);
        let me = cx.entity().downgrade();
        let pick = on(move |m: SharedString, _, cx| { let _ = me.update(cx, |this, cx| { this.met = m; cx.notify() }); });
        let ink = match what { Advice::Move => ACCENT, Advice::Keep => UP, Advice::Execute => DOWN, Advice::Any => DIM };
        out.push(group("When you meet", set).into_any_element());
        out.push(div().flex().flex_none().flex_col().items_start().gap(px(5.)).px(PAD).pt(px(4.)).pb(px(8.)).body(XS)
            .child(choose("met", &self.met, members().map(|m| (m.into(), m.into())).collect(), &self.at.popups, pick).w(wide(130.)))
            .child(div().placed("advice").text_color(ink).child(says))
            .child(div().flex().flex_wrap().items_center().gap(px(4.)).text_color(DIM).child(format!("{} is now in", self.met)).child(self.whereabouts(&self.met, cx)))
            .into_any_element());
        out
    }
    /// All of them at once: a member a column, a division a row.
    pub(super) fn board(&mut self, w: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let typed = self.query.read(cx).text().trim().to_lowercase();
        let fits = |s: &Slot| typed.is_empty() || [s.member, &*divisions()[s.division].0, &*s.reward].iter().any(|t| t.to_lowercase().contains(&typed));
        let (first, cell, top) = (wide(104.), wide(92.), woke_ui::look::tall(28.));
        // The names stay at the top and the divisions at the left, over the slots that scroll.
        let (scroll, by) = (self.across.clone(), self.across.offset());
        let label = || div().absolute().left(-by.x).w(first).bg(PANEL_2).label(SM);
        let head = div().absolute().top(-by.y).left_0().h(top).flex().pl(first).bg(PANEL_2).border_b_1().border_color(LINE)
            .children(members().map(|m| div().flex_none().w(cell).py(px(6.)).text_center().label(SM).text_color(GOLD).child(m))).child(label().top_0().bottom_0());
        let rows = divisions().iter().enumerate().map(|(i, d)| {
            let cells = self.now.slots.iter().filter(|s| s.division == i).map(|s| {
                div().placed(SharedString::from(format!("cell-{}", s.key()))).relative().flex().flex_none().flex_col().gap(px(2.)).w(cell).min_h(px(56.)).p(px(5.)).border_r_1().border_b_1().border_color(LINE_SOFT).body(SM).cursor_pointer().reach().hover(|s| s.bg(ACCENT_SOFT))
                    .when(s.starred, |d| d.bg(ACCENT_SOFT).child(div().absolute().inset_0().border_1().border_color(LINE_STRONG))).when(!fits(s), |d| d.opacity(0.28))
                    .child(div().child(s.reward.clone())).children(s.chaos().map(|c| div().flex().child(self.money().show("price", c).text_color(if s.hot { UP } else { FAINT }))))
                    .on_click(self.stars(s.key()))
            }).collect::<Vec<_>>();
            div().relative().flex().flex_none().pl(first).children(cells).child(label().top_0().bottom_0().px(px(8.)).py(px(6.)).text_color(ACCENT).border_r_1().border_color(LINE).child(d.0.clone()))
        }).collect::<Vec<_>>();
        // How far along you are: a plain wheel goes along too while all rows are in sight.
        let (most, wide_now) = (scroll.max_offset(), scroll.bounds().size.width);
        let part = |v: gpui::Pixels| gpui::relative((v / (wide_now + most.x).max(px(1.))).clamp(0., 1.));
        let along = (most.x >= px(1.)).then(|| div().absolute().bottom_0().h(px(6.)).left(part(-by.x)).w(part(wide_now)).rounded(px(2.)).bg(PANEL_3));
        div().flex().flex_col().size_full().min_h_0()
            .child(div().flex().flex_none().items_center().gap(px(8.)).px(PAD).py(px(6.)).border_b_1().border_color(LINE)
                .child(div().flex_1().min_w_0().truncate().label(MD).text_color(GOLD_HI).child("Syndicate board"))
                .child(info("board-help", "Click a slot to star it. Green = top 10% by value now.")).child(search(&self.query, 180., w, cx))
                .child(icon_button("board-shut", '\u{f00d}', "Close").on_click(cx.listener(|this, _, _, cx| { this.board = false; cx.notify() }))))
            .child(div().relative().flex().flex_1().min_h_0()
                .child(div().placed("board-cells").flex_1().min_w_0().overflow_scroll().track_scroll(&scroll).child(div().relative().flex().flex_col().w(first + cell * members().count() as f32).pt(top).pb(px(8.)).children(rows).child(head))
                    .on_scroll(cx.listener(|this, e: &gpui::ScrollEvent, w, cx| {
                        let (h, by) = (&this.across, e.delta.pixel_delta(w.line_height()));
                        if h.max_offset().y >= px(1.) || by.x != px(0.) || e.modifiers.shift { return }
                        h.set_offset(gpui::point((h.offset().x + by.y).clamp(-h.max_offset().x, px(0.)), h.offset().y));
                        cx.notify();
                    })))
                .children(along))
            .into_any_element()
    }
}
