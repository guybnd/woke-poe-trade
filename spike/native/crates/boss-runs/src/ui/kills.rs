//! The kills you logged, and the form of a new one.
use super::bits::{PAD, chip, row, strong};
use super::{BossRunsWindow, words};
use crate::calc::Weighed;
use crate::feature::Do;
use crate::notes::of_kill;
use crate::prefs::Edit;
use crate::table::Tier;
use gpui::{AnyElement, ClickEvent, Context, IntoElement, MouseButton, MouseDownEvent, SharedString, Window, div, prelude::*, px};
use woke_net::js;
use woke_ui::look::wide;
use woke_ui::parts::bits::{empty, ghost, icon_button, info};
use woke_ui::parts::item;
use woke_ui::parts::look::*;
use woke_ui::parts::on;
use woke_ui::parts::popup::{Entry, item as line, open_menu};
use woke_ui::places::Placed as _;
use woke_ui::widgets::tip;
use woke_window::Say;

impl BossRunsWindow {
    pub(super) fn kills(&self, it: &Weighed, w: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let (win, w, money) = (w, &it.worth, self.money());
        if self.log.as_ref().is_some_and(|l| l.boss == w.boss.id) { return self.form(it, win, cx) }
        if w.kills == 0 {
            return div().flex().flex_1().items_center().justify_center().gap(px(6.)).p(px(24.)).body(MD).text_color(DIM).child("Log each kill's drops.").child(info("why-log", "Your own drop rates count from 20 logged kills, or from 5 if there are no public rates.")).into_any_element()
        }
        let now = woke_base::time::now_ms();
        let kills = self.now.prefs.kills_of(&w.boss.id);
        let rows = kills.iter().enumerate().rev().map(|(i, kill)| {
            let ts = kill.ts as i64;
            let got = of_kill(kill).into_iter().enumerate().map(|(n, d)| {
                let named = self.named(&d.name, d.variant.as_deref());
                let lines = { let me = cx.entity().downgrade(); move || remove_line(me.clone(), i) };
                item::names(div().placed(("got", n)), named.clone(), &self.at.popups, lines).flex().flex_none().items_center().gap(px(1.)).child(item::art(&named, 16., '\u{f3a5}'))
                    .when(d.qty > 1., |x| x.child(div().num(XS).text_color(DIM).child(format!("×{}", js::num(d.qty)))))
            }).collect::<Vec<_>>();
            row().placed(("kill", i)).hover(|s| s.bg(ACCENT_SOFT))
                .child(div().placed("when").flex_none().w(wide(74.)).num(XS).text_color(DIM).child(words::day(ts, now)).tooltip(tip(words::moment(ts))))
                .child(if got.is_empty() { div().flex_1().body(XS).text_color(FAINT).child("nothing of note") } else { div().flex().flex_1().min_w_0().flex_wrap().items_center().gap(px(6.)).children(got) })
                .child(div().flex().flex_none().justify_end().w(wide(70.)).child(money.show("value", self.now.kill_values.get(i).copied(), MD)))
                .child(icon_button("more", '\u{f141}', "More").on_click(cx.listener(move |this, e: &ClickEvent, _, cx| { let m = remove_line(cx.entity().downgrade(), i); open_menu("kill-menu", m, e.position(), &this.at.popups, cx) })))
                .on_mouse_down(MouseButton::Right, cx.listener(move |this, e: &MouseDownEvent, _, cx| { let m = remove_line(cx.entity().downgrade(), i); this.menu(e, m, cx) }))
        }).collect::<Vec<_>>();
        let sum = |name: &'static str| div().flex().items_center().gap(px(4.)).body(MD).text_color(DIM).child(name);
        div().flex().flex_col().flex_none()
            .child(div().flex().flex_none().gap(px(16.)).px(PAD).py(px(8.))
                .child(sum("My average loot").child(div().text_color(ACCENT).child(money.show("average", w.my_loot, MD))))
                .when(w.drops.iter().any(|d| d.chance.is_some_and(|c| c > 0.)), |d| d.child(sum("Expected").child(money.show("expected", Some(w.loot), MD)))))
            .children(rows).into_any_element()
    }
    fn form(&self, it: &Weighed, w: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let Some(log) = &self.log else { return empty("").into_any_element() };
        let several = it.worth.boss.tier == Tier::Nightmare;
        let had = |name: &str| log.drops.iter().find(|d| d.name == name).map_or(0., |d| d.qty);
        // Its own drops, then what was found by name.
        let known = it.worth.drops.iter().map(|d| (d.name.clone(), d.variant.clone()));
        let others = log.drops.iter().filter(|g| it.worth.drops.iter().all(|d| d.name != g.name)).map(|d| (d.name.clone(), d.variant.clone()));
        let chips = known.chain(others).map(|(name, variant)| {
            let (n, named) = (had(&name), self.named(&name, variant.as_deref()));
            item::names(chip(SharedString::from(format!("got-{name}")), n > 0., true), named.clone(), &self.at.popups, Vec::new).child(item::art(&named, 16., '\u{f3a5}')).child(name.clone())
                .when(n > 1., |d| d.child(format!("×{}", js::num(n)))).on_click(cx.listener(move |this, _, _, cx| this.dropped(&name, variant.as_deref(), cx)))
        }).collect::<Vec<_>>();
        div().flex().flex_col().flex_none().gap(px(8.)).px(PAD).py(px(8.)).body(MD)
            .child(div().text_color(DIM).child(if several { "Tick what this kill dropped. Click again for 2 or 3 of one." } else { "Tick what this kill dropped." }))
            .child(div().flex().flex_wrap().gap(px(4.)).children(chips))
            .when(!self.now.poe2, |d| d.child(self.other.show("other", |this| &mut this.other, |this, name, variant, cx| this.dropped(&name, variant.as_deref(), cx), &self.at.popups, w, cx)))
            .child(div().flex().gap(px(8.))
                .child(strong("save-kill").child(icon('\u{f00c}', XS)).child("Save kill").on_click(cx.listener(|this, _, _, cx| {
                    if let Some(l) = this.log.take() { this.of.act(Do::LogKill { boss: l.boss, drops: l.drops }) }
                    cx.notify();
                })))
                .child(ghost("cancel-kill").h(woke_ui::look::tall(24.)).child("Cancel").on_click(cx.listener(|this, _, _, cx| { this.log = None; cx.notify() }))))
            .into_any_element()
    }
    /// No question first: it's gone, with Undo.
    fn remove_kill(&mut self, at: usize, cx: &mut Context<Self>) {
        let Some(kill) = self.now.prefs.kills_of(&self.boss).get(at).cloned() else { return };
        let boss = self.boss.clone();
        self.edit(Edit::Unkill { boss: boss.clone(), at, ts: kill.ts });
        let of = self.of.clone();
        cx.emit(Say::Note("Kill deleted".into(), Some(on(move |(), _, _| of.act(Do::Edit(Edit::Kill { boss: boss.clone(), kill: kill.clone(), at: Some(at) }))))));
    }
}
fn remove_line(me: gpui::WeakEntity<BossRunsWindow>, at: usize) -> Vec<Entry> {
    vec![line("Remove kill", on(move |(), _: &mut Window, cx: &mut gpui::App| { let _ = me.update(cx, |this, cx| this.remove_kill(at, cx)); })).sign('\u{f1f8}').ink(DOWN).into()]
}
