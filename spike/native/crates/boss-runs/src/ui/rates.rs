//! Where the chances are from, with your own beside them.
use super::bits::{PAD, col, head, link, row};
use super::{BossRunsWindow, What, words};
use crate::calc::{RateFrom, Row, Weighed};
use crate::feature::Do;
use crate::nightmare::{FAVOURED_SHARE, per_kill};
use crate::prefs::{Edit, Got};
use crate::table::Tier;
use gpui::{AnyElement, Context, IntoElement, SharedString, Window, div, prelude::*, px};
use woke_net::js;
use woke_ui::look::{tall, wide};
use woke_ui::parts::bits::{icon_button, info};
use woke_ui::parts::item;
use woke_ui::parts::look::*;
use woke_ui::parts::on;
use woke_ui::parts::reach::ByKey as _;
use woke_ui::places::Placed as _;
use woke_ui::text_input::well;
use woke_window::Say;

const ORDER: &str = "Which drop rate counts, first to last:\n- Your typed rates\n- Your kill log, from 20 kills\n- Community rates\n- Your kill log, from 5 kills\n- Estimates\n\nPrices are from poe.ninja. **Search trade** prices jewels from unidentified trade listings.";

impl BossRunsWindow {
    pub(super) fn rates(&self, it: &Weighed, win: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let (w, b) = (&it.worth, &it.worth.boss);
        let line = || div().flex().flex_wrap().items_center().gap_x(px(5.));
        let from = match &b.source {
            Some(s) => {
                let kills = s.kills.map_or(String::new(), |n| format!(", {} kills", js::locale(n)));
                div().flex().flex_col().child(line().child(div().text_color(DIM).child("Built-in rates:")).child(format!("{}{kills}.", s.label)).child(link("source", &s.url)))
                    .children(s.note.clone().map(|n| div().text_color(WARN).child(n)))
            }
            None => div().text_color(DIM).child("No public drop data for this boss. Add its drops below and type rates you trust, or log kills."),
        };
        let guessed = (w.estimated > 0).then(|| {
            let e = b.estimate_source.as_ref();
            div().flex().flex_col().text_color(WARN)
                .child(format!("{} {} estimated chances, not measured kills: {}.", w.estimated, if w.estimated == 1 { "drop uses" } else { "drops use" }, e.map_or("", |e| &e.label))).children(e.and_then(|e| e.url.as_ref()).map(|u| line().child(link("estimates", u))))
                .when(b.tier == Tier::Nightmare, |d| d.child(format!("{} fragments a kill, {}% of them from the ones this boss favours, the rest spread over the other uber fragments.", js::num(per_kill(&self.now.prefs)), words::whole_percent(FAVOURED_SHARE))))
        });
        div().flex().flex_col().flex_none()
            .child(div().flex().flex_col().flex_none().gap(px(4.)).px(PAD).py(px(8.)).body(MD).child(from).children(guessed).child(info("order", ORDER)))
            .child(head().child(div().flex_1().child("Drop")).child(col(80.).justify_start().child("Source")).child(col(80.).child("Chance %")).child(col(44.)))
            .children(w.drops.iter().map(|d| self.rate(d, cx)).collect::<Vec<_>>())
            .when(!self.now.poe2, |d| {
                let add = self.more.show("more-drops", |this| &mut this.more, |this, name, variant, _| this.edit(Edit::AddDrop { boss: this.boss.clone(), drop: Got { name, variant, qty: 1. }, at: None }), &self.at.popups, win, cx);
                d.child(div().px(PAD).py(px(8.)).child(add))
            })
            .into_any_element()
    }
    fn rate(&self, d: &Row, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let named = self.named(&d.name, d.variant.as_deref());
        let what = What::Rate(d.name.clone());
        let was = words::typed_percent(d.chance);
        let typing = self.typing.as_ref().filter(|_| self.is_typing(&what));
        let chance = well(typing.is_some()).placed("rate").flex().items_center().w(wide(80.)).h(tall(22.)).px(px(6.)).map(|b| match typing {
            Some(t) => b.child(t.field.clone()),
            None => b.justify_end().cursor_text().reach().text_color(if was.is_empty() { FAINT } else { FG }).child(if was.is_empty() { "?".into() } else { was.clone() })
                .on_click(cx.listener(move |this, _, w, cx| this.type_in(what.clone(), was.clone(), 1., w, cx))),
        });
        let (back, gone) = (d.name.clone(), d.name.clone());
        let added = self.now.prefs.extra.get(&self.boss).is_some_and(|l| l.iter().any(|x| x.name == d.name));
        row().placed(SharedString::from(format!("rate-{}", d.name))).hover(|s| s.bg(ACCENT_SOFT))
            .child(item::names(div().id("name"), named, &self.at.popups, Vec::new).flex_1().min_w_0().truncate().child(d.name.clone()))
            .child(div().flex_none().w(wide(80.)).body(XS).text_color(DIM).child(words::rate_from(d.rate_from)))
            .child(chance)
            .child(div().flex().flex_none().w(wide(44.))
                .when(d.rate_from == RateFrom::Typed, |x| x.child(icon_button("own-rate", '\u{f0e2}', "Remove my rate").on_click(cx.listener(move |this, _, _, _| this.edit(Edit::Rate { boss: this.boss.clone(), drop: back.clone(), chance: None })))))
                .when(added, |x| x.child(icon_button("remove", '\u{f1f8}', "Remove this drop. You can undo.").on_click(cx.listener(move |this, _, _, cx| this.remove_drop(&gone, cx))))))
    }
    fn remove_drop(&mut self, name: &str, cx: &mut Context<Self>) {
        let boss = self.boss.clone();
        let Some((at, drop)) = self.now.prefs.extra.get(&boss).and_then(|l| l.iter().enumerate().find(|d| d.1.name == name)).map(|(i, d)| (i, d.clone())) else { return };
        self.edit(Edit::RemoveDrop { boss: boss.clone(), drop: name.into() });
        let of = self.of.clone();
        cx.emit(Say::Note(format!("Removed {name}").into(), Some(on(move |(), _, _| of.act(Do::Edit(Edit::AddDrop { boss: boss.clone(), drop: drop.clone(), at: Some(at) }))))));
    }
}
