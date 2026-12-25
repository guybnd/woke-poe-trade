//! What a boss can drop: each with its chance, its price and what it adds to a
//! run. A click on the price types your own, on the chip says how to price it.
use super::bits::{PAD, chip, col, head};
use super::{BossRunsWindow, Tab, What, words};
use crate::calc::{PriceFrom, RateFrom, Row, Weighed};
use crate::feature::Do;
use crate::notes;
use crate::prefs::{Edit, Mode};
use gpui::{AnyElement, ClickEvent, Context, IntoElement, KeyDownEvent, MouseButton, MouseDownEvent, SharedString, Window, div, prelude::*, px};
use woke_net::js;
use woke_ui::look::{tall, wide};
use woke_ui::parts::bits::{empty, ghost};
use woke_ui::parts::choose::segmented;
use woke_ui::parts::item::{self, tipped};
use woke_ui::parts::look::*;
use woke_ui::parts::popup::{Entry, item as line};
use woke_ui::parts::{bars, on};
use woke_ui::parts::reach::{ByKey as _, hold};
use woke_ui::places::Placed as _;
use woke_ui::text_input::well;
use woke_ui::widgets::{Act, tip, tip_acts};
use woke_window::Say;

const COLS: [f32; 4] = [62., 104., 72., 48.];

impl BossRunsWindow {
    pub(super) fn drops(&self, it: &Weighed, w: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let all = &it.worth.drops;
        if all.is_empty() { return empty("No drop list for this boss yet. Log a kill or add drops under Rates & sources.").into_any_element() }
        let title = |i: usize, words: &'static str| col(COLS[i]).child(words);
        let mut rows = vec![];
        for (i, d) in all.iter().enumerate() {
            rows.push(self.drop_row(i, d, it.worth.loot, w, cx));
            if d.price.mode.is_some() && self.pricing.as_ref() == Some(&d.name) { rows.push(self.pricing_row(d, cx)) }
        }
        div().flex().flex_col().flex_none()
            .child(head().child(div().flex_1().child("Drop")).child(title(0, "Chance")).child(title(1, "Price")).child(title(2, "Per run")).child(title(3, "Share").justify_start()))
            .children(rows)
            .child(self.notes(it, cx))
            .into_any_element()
    }
    /// Left out it stays in its place, struck.
    fn drop_row(&self, i: usize, d: &Row, loot: f64, w: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let (s, money) = (&self.now, self.money());
        let id = SharedString::from(format!("drop-{}", d.name));
        let named = self.named(&d.name, d.variant.as_deref());
        let out = !d.included;
        let tag = if d.too_rare { Some(chip("rare", false, false).child("rare").tooltip(tip(format!("Rarer than 1 in {} runs", js::num(s.prefs.planned_runs)))).into_any_element()) }
            else if out { Some(div().flex_none().num(XS).text_color(DIM).px(px(4.)).border_1().border_dashed().border_color(LINE_STRONG).rounded(px(2.)).child("left out").into_any_element()) } else { None };
        let acts = {
            let (leave, more, of) = (d.clone(), d.clone(), named.clone());
            let act = |id: &'static str, sign: char, says: &'static str| div().placed(id).px(px(1.)).text_color(DIM).cursor_pointer().hover(|s| s.text_color(GOLD)).child(icon(sign, XS)).tooltip(tip(says));
            div().absolute().right_0().top_0().bottom_0().flex().items_center().invisible().group_hover(id.clone(), |s| s.visible())
                .child(div().flex().items_center().gap(px(6.)).pl(px(6.)).pr(px(4.)).py(px(3.)).rounded(px(2.)).bg(PANEL_SOLID).shadow(vec![shadow(-10., 0., 8., 2., PANEL_SOLID, false), shadow(0., 0., 0., 1., LINE, false)])
                    .child(if out { act("back", '\u{f0e2}', "Count it again") } else { act("leave", '\u{f05e}', "Leave out: it stops counting") }.on_click(cx.listener(move |this, _, _, cx| this.leave_out(&leave, !out, cx))))
                    .child(act("more", '\u{f141}', "More").on_click(cx.listener(move |this, e: &ClickEvent, w, cx| { let m = this.drop_menu(&more, cx); item::menu(&of, m, e.position(), &this.at.popups, w, cx) }))))
        };
        let name = tipped(div().id("name"), named.clone()).relative().flex().flex_1().min_w_0().h_full().items_center().gap(px(4.))
            .child(div().when(out, |d| d.opacity(0.5)).child(item::art(&named, 16., '\u{f3a5}')))
            .child(div().min_w_0().truncate().when(out, |d| d.opacity(0.5)).child(d.name.clone()))
            .when(d.qty > 1., |x| x.child(div().flex_none().num(MD).text_color(DIM).child(format!("×{}", js::num(js::fixed(d.qty, 2))))))
            .children(tag).child(acts);
        let ink = match d.rate_from { RateFrom::Typed | RateFrom::Mine => GOLD, RateFrom::Counted => DIM, RateFrom::Estimate => WARN, RateFrom::Nowhere => FAINT };
        let mark = match words::sign(d.rate_from.sign()) { Ok(s) => Some(icon(s, px(9.))), Err(l) => d.chance.is_some().then(|| div().child(l)) };
        let chance = col(COLS[0]).placed("chance").gap(px(3.)).num(MD).text_color(ink).cursor_pointer().children(mark).child(d.chance.map_or("?".into(), words::percent))
            .tooltip(tip_acts(d.rate_from.words(), vec![(Act::Click, "Change it in Rates & sources".into())], None))
            .on_click(cx.listener(|this, _, _, cx| { this.tab = Tab::Rates; cx.notify() }));
        let share = if loot > 0. { d.value / loot } else { 0. };
        let known = d.chance.is_some() && d.price.chaos.is_some();
        // A click on the row must not take the keyboard from what is typed in it.
        let held = hold(SharedString::from(format!("{id}-keys")), w, cx);
        let (keys, right, at_right) = (d.clone(), d.clone(), named);
        div().placed(id.clone()).group(id).flex().flex_none().items_center().gap(px(8.)).min_h(woke_ui::look::row_height()).px(PAD).border_b_1().border_color(ROW_FADE).body(MD)
            .hover(|s| s.bg(ACCENT_SOFT)).reach().track_focus(&held)
            .child(name).child(chance).child(self.drop_price(i, d, cx))
            .child(col(COLS[2]).when(out, |d| d.line_through().text_color(DIM)).child(money.show("per-run", known.then_some(d.value), MD)))
            .child(div().flex_none().w(wide(COLS[3])).child(bars::share(share, ACCENT, None)))
            .on_key_down(cx.listener(move |this, e: &KeyDownEvent, w, cx| {
                if !held.is_focused(w) { return }
                match e.keystroke.key.as_str() { "enter" if keys.included => this.type_price(&keys, w, cx), "delete" => this.leave_out(&keys, keys.included, cx), _ => return }
                cx.stop_propagation();
            }))
            .on_mouse_down(MouseButton::Right, cx.listener(move |this, e: &MouseDownEvent, w, cx| { cx.stop_propagation(); let m = this.drop_menu(&right, cx); item::menu(&at_right, m, e.position, &this.at.popups, w, cx) }))
            .into_any_element()
    }
    fn drop_price(&self, i: usize, d: &Row, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let s = &self.now;
        let cell = col(COLS[1]).gap(px(4.));
        if let Some(t) = self.typing.as_ref().filter(|t| self.is_typing(&t.what) && matches!(&t.what, What::Price { drop, .. } if *drop == d.name)) {
            let word = words::typed_unit(&s.rates, &d.name).word;
            return cell.child(well(true).placed("price-box").w(wide(74.)).h(tall(22.)).px(px(4.)).child(t.field.clone()).tooltip(tip(format!("Your price for one, in {word}. Enter keeps it, Esc cancels"))))
        }
        let (mine, out) = (d.price.from == Some(PriceFrom::Typed), !d.included);
        let asked = s.asked.contains(&d.name);
        let tag = if d.price.mode.is_some() {
            let name = d.name.clone();
            Some(chip(("mode", i), d.price.mode == Some(Mode::Custom), true).child(words::mode(d, asked)).tooltip(tip(words::mode_tip(d, &s.rates, asked)))
                .on_click(cx.listener(move |this, _, _, cx| { this.keep(cx); this.pricing = if this.pricing.as_ref() == Some(&name) { None } else { Some(name.clone()) }; cx.notify() })))
        } else if d.price.from == Some(PriceFrom::Trade) {
            Some(chip(("trade", i), false, false).child("trade").tooltip(tip(format!("poe.ninja doesn't list this. Price from {} instant buyouts on trade.", js::num(d.price.listings.unwrap_or(0.))))))
        } else { None };
        let typed = d.clone();
        let price = div().placed(("price", i)).flex().flex_none().items_center().text_color(if out { DIM } else if mine { GOLD } else { FG })
            .when(mine && !out, |x| x.child(icon('\u{f08d}', px(9.)).mr(px(3.)).opacity(0.85)))
            .child(self.money().show("cost", d.price.chaos, MD).when(out, |d| d.line_through()))
            .when(!out, |x| x.border_b_1().border_dashed().border_color(LINE_STRONG).cursor_text().hover(|s| s.border_color(GOLD).text_color(GOLD)).on_click(cx.listener(move |this, _, w, cx| { cx.stop_propagation(); this.type_price(&typed, w, cx) })));
        cell.children(tag).child(price).children(words::thin(d).filter(|_| d.price.chaos.is_some()).map(|says| div().placed(("thin", i)).flex_none().num(MD).bold().text_color(WARN).child("!").tooltip(tip(says))))
    }
    /// How a drop with a hidden roll is priced.
    fn pricing_row(&self, d: &Row, cx: &mut Context<Self>) -> AnyElement {
        let (s, money) = (&self.now, self.money());
        let named = self.named(&d.name, d.variant.as_deref());
        let unit = words::typed_unit(&s.rates, &d.name);
        let me = cx.entity().downgrade();
        let mode = match d.price.mode { Some(Mode::Min) | None => Mode::Median, Some(m) => m };
        let (name, page) = (d.name.clone(), d.name.clone());
        let set = on(move |mode, _: &mut Window, cx: &mut gpui::App| { let _ = me.update(cx, |this, cx| { this.keep(cx); this.edit(Edit::Mode { drop: name.clone(), mode }) }); });
        let own = (mode == Mode::Custom).then(|| {
            let what = What::Custom(d.name.clone());
            let was = unit.text(s.prefs.custom.get(&d.name).copied());
            let typing = self.typing.as_ref().filter(|_| self.is_typing(&what));
            let (shown, ink) = if was.is_empty() { (unit.word.to_string(), FAINT) } else { (was.clone(), FG) };
            div().flex().items_center().gap(px(4.)).text_color(DIM).child("Price")
                .child(well(typing.is_some()).placed("custom-price").w(wide(80.)).h(tall(24.)).px(px(6.)).flex().items_center().map(|b| match typing {
                    Some(t) => b.child(t.field.clone()),
                    None => b.cursor_text().reach().text_color(ink).child(shown).on_click(cx.listener(move |this, _, w, cx| this.type_in(what.clone(), was.clone(), unit.chaos, w, cx))),
                })).child(unit.sign)
        });
        div().placed("pricing").flex().flex_none().flex_wrap().items_center().gap(px(8.)).px(PAD).py(px(8.)).bg(PANEL_2).border_b_1().border_color(LINE).body(MD)
            .child(item::names(div().id("which"), named, &self.at.popups, Vec::new).text_color(ACCENT).child(d.name.clone()))
            .children(d.price.listings.map(|n| div().text_color(DIM).child(format!("{} unidentified instant buyouts.", js::locale(n)))))
            .child(div().flex().items_center().gap(px(4.)).text_color(DIM).child("poe.ninja").child(money.show("ninja", d.price.spread.map(|s| s.median), MD)))
            .child(segmented("mode", mode, &[(Mode::Unid, "Unidentified", None, GOLD_HI), (Mode::Median, "poe.ninja", None, GOLD_HI), (Mode::Custom, "My price", None, GOLD_HI)], set))
            .children(own)
            .child(ghost("unid-page").child(icon('\u{f35d}', XS)).child("Unidentified on trade").on_click(cx.listener(move |this, _, _, _| this.of.act(Do::UnidPage(page.clone())))))
            .into_any_element()
    }
    fn notes(&self, it: &Weighed, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        div().flex().flex_none().flex_wrap().gap(px(4.)).px(PAD).py(px(6.)).children(notes::notes(&it.worth, self.now.poe2, self.now.prefs.planned_runs).into_iter().map(|n| {
            let mark = match words::sign(n.sign) { Ok(s) => icon(s, XS), Err(l) => div().semibold().child(l) };
            let acts = n.act.map(|(_, says)| (Act::Click, SharedString::from(says))).into_iter().collect();
            chip(SharedString::from(format!("note-{}", n.key)), false, n.act.is_some()).when(n.warn, |d| d.text_color(WARN)).child(mark).child(n.text)
                .children(n.act.map(|(_, says)| div().flex().gap(px(4.)).child("·").child(div().text_color(ACCENT).child(says))))
                .tooltip(tip_acts(n.tip, acts, None))
                .when_some(n.act, |d, (act, _)| d.on_click(cx.listener(move |this, _, _, cx| match act { notes::Act::CheckTrade => this.look_up(cx), notes::Act::FreeEntry => this.edit(Edit::OwnEntry(true)) })))
        }))
    }

    fn type_price(&mut self, d: &Row, w: &mut Window, cx: &mut Context<Self>) {
        let unit = words::typed_unit(&self.now.rates, &d.name);
        self.type_in(What::Price { drop: d.name.clone(), rolled: d.price.mode.is_some() }, unit.text(d.price.chaos.filter(|c| *c > 0.)), unit.chaos, w, cx)
    }
    /// Kept only where it differs from what the planned runs say.
    fn leave_out(&mut self, d: &Row, out: bool, cx: &mut Context<Self>) {
        let (boss, drop, rare) = (self.boss.clone(), d.name.clone(), d.too_rare);
        let set = move |out: bool| Do::Edit(Edit::Counts { boss: boss.clone(), drop: drop.clone(), on: Some(!out).filter(|on| *on == rare) });
        self.of.act(set(out));
        let of = self.of.clone();
        cx.emit(Say::Note(if out { format!("Left out {}", d.name) } else { format!("{} counts again", d.name) }.into(), Some(on(move |(), _, _| of.act(set(!out))))));
    }
    /// The lines every row that adds up to a sum has, in the same words and order.
    fn drop_menu(&self, d: &Row, cx: &mut Context<Self>) -> Vec<Entry> {
        let me = cx.entity().downgrade();
        let go = |words: &'static str, sign: char, act: fn(&mut Self, &Row, &mut Window, &mut Context<Self>)| {
            let (me, d) = (me.clone(), d.clone());
            line(words, on(move |(), w: &mut Window, cx: &mut gpui::App| { let _ = me.update(cx, |this, cx| act(this, &d, w, cx)); })).sign(sign).into()
        };
        if !d.included { return vec![go("Count it again", '\u{f0e2}', |this, d, _, cx| this.leave_out(d, false, cx))] }
        let mine = d.price.from == Some(PriceFrom::Typed);
        let mut all: Vec<Entry> = vec![go(if mine { "Change my price…" } else { "Set my price…" }, '\u{f304}', |this, d, w, cx| this.type_price(d, w, cx))];
        if mine { all.push(go("Back to poe.ninja's price", '\u{f0e2}', |this, d, _, _| this.edit(Edit::Price { drop: d.name.clone(), chaos: None, rolled: d.price.mode.is_some() }))) }
        all.push(go("Leave out", '\u{f05e}', |this, d, _, cx| this.leave_out(d, true, cx)));
        all
    }
}
