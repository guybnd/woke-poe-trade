//! What a boss can drop: each with its chance, its price and what it adds to a
//! run. A click on the price types your own, on the chip says how to price it.
use super::bits::{PAD, chip, col, head};
use super::{BossRunsWindow, Tab, What, words};
use crate::calc::{PriceFrom, RateFrom, Row, Weighed};
use crate::feature::Do;
use crate::notes;
use crate::prefs::{Edit, Mode};
use gpui::{AnyElement, Context, IntoElement, SharedString, Window, div, prelude::*, px};
use woke_base::time::now_ms;
use woke_net::js;
use woke_net::prices::unid::{FRESH_MS, is_old};
use woke_ui::look::{tall, wide};
use woke_ui::parts::bits::{empty, ghost, parted_tip};
use woke_ui::parts::choose::segmented;
use woke_ui::parts::item::{self, tipped};
use woke_ui::parts::look::*;
use woke_ui::parts::profit::{self, Ask, Profit};
use woke_ui::parts::reach::ByKey as _;
use woke_ui::parts::{On, bars, on};
use woke_ui::places::Placed as _;
use woke_ui::text_input::well;
use woke_ui::widgets::{Act, tip, tip_acts};
use woke_window::Say;

const COLS: [f32; 4] = [62., 112., 72., 48.];

/// PoE 2: what players counted, as they wrote it.
fn counted(b: &crate::table::Boss, d: &Row) -> Option<String> { b.fight.filter(|_| matches!(d.rate_from, RateFrom::Counted | RateFrom::Nowhere))?.said(&d.name) }
/// A lineage gem's hover, where its chance is the one players counted or nobody has.
fn gem_here(b: &crate::table::Boss, d: &Row) -> Option<(String, String, Vec<(String, String)>)> {
    let f = b.fight.filter(|_| matches!(d.rate_from, RateFrom::Counted | RateFrom::Nowhere))?;
    Some(woke_net::boss2::Origin::Boss(f, *f.gems.get(&d.name)?).hover(&d.name))
}

impl BossRunsWindow {
    pub(super) fn drops(&self, it: &Weighed, w: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let all = &it.worth.drops;
        if all.is_empty() { return empty("No drops for this boss yet").into_any_element() }
        let title = |i: usize, words: &'static str| col(COLS[i]).child(words);
        let mut rows = vec![];
        for (i, d) in all.iter().enumerate() {
            rows.push(self.drop_row(i, d, it.worth.loot, w, cx));
            if d.price.mode.is_some() && self.pricing.as_ref() == Some(&d.name) { rows.push(self.pricing_row(d, cx)) }
        }
        div().flex().flex_col().flex_none()
            .child(head().child(div().flex_1().child("Drop")).child(title(0, "Chance")).child(title(1, "Price")).child(title(2, "Per Run")).child(title(3, "Share").justify_start()))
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
        let line = Profit::priced(out, d.price.from == Some(PriceFrom::Typed));
        let act = self.acts(d, cx);
        let tag = if d.too_rare { Some(chip("rare", false, false).child("rare").tooltip(tip(format!("Rarer than 1 in {} runs", js::num(s.prefs.planned_runs)))).into_any_element()) }
            else { line.tag().map(IntoElement::into_any_element) };
        // How a drop with a hidden roll is priced: under its name, as the game says it.
        let mode = d.price.mode.map(|m| {
            let name = d.name.clone();
            div().placed(("mode", i)).text_size(XS).line_height(gpui::relative(1.2)).cursor_pointer().text_color(if m == Mode::Unid { MOD_CORRUPTED } else { DIM }).hover(|s| s.text_color(FG)).child(words::mode(d))
                // At once: the name's own tooltip, an item's, goes before one that waits.
                .tooltip_show_delay(std::time::Duration::ZERO).tooltip(tip(words::mode_tip(d, &s.rates)))
                .on_click(cx.listener(move |this, _, _, cx| { this.keep(cx); this.pricing = if this.pricing.as_ref() == Some(&name) { None } else { Some(name.clone()) }; cx.notify() }))
        });
        let name = tipped(div().id("name"), named.clone()).relative().flex().flex_1().min_w_0().h_full().items_center().gap(px(4.))
            .child(div().when(out, |d| d.opacity(0.5)).child(item::art(&named, 16., '\u{f3a5}')))
            .child(div().flex().flex_col().items_start().min_w_0().child(div().max_w_full().truncate().when(out, |d| d.opacity(0.5)).child(d.name.clone())).children(mode))
            .when(d.qty > 1., |x| x.child(div().flex_none().num(MD).text_color(DIM).child(format!("×{}", js::num(js::fixed(d.qty, 2))))))
            .children(tag).child(line.acts(id.clone(), named.clone(), &self.at.popups, &act));
        let ink = match d.rate_from { RateFrom::Typed | RateFrom::Mine => GOLD, RateFrom::Counted => DIM, RateFrom::Estimate => WARN, RateFrom::Nowhere => FAINT };
        let mark = match words::sign(d.rate_from.sign()) { Ok(s) => Some(icon(s, px(9.))), Err(l) => d.chance.is_some().then(|| div().child(l)) };
        let chance = col(COLS[0]).placed("chance").gap(px(3.)).num(MD).text_color(ink).cursor(woke_ui::cursors::ROW).children(mark).child(counted(&s.bosses[s.open].worth.boss, d).unwrap_or_else(|| d.chance.map_or("?".into(), words::percent)))
            .map(|c| match gem_here(&s.bosses[s.open].worth.boss, d) {
                Some((title, basis, lines)) => c.tooltip(parted_tip(title, basis, woke_net::boss2::RAISES, lines)),
                None => c.tooltip(tip_acts(d.rate_from.words(), vec![(Act::Click, "Change it in Rates & sources".into())], None)),
            })
            .on_click(cx.listener(|this, _, _, cx| { this.tab = Tab::Rates; cx.notify() }));
        let share = if loot > 0. { d.value / loot } else { 0. };
        let known = d.chance.is_some() && d.price.chaos.is_some();
        line.row(id, named, &self.at.popups, &act, w, cx).arrow_row().gap(px(8.)).min_h(woke_ui::look::row_height()).px(PAD).border_b_1().border_color(ROW_FADE).body(MD)
            .child(name).child(chance).child(self.drop_price(i, d, line, &act, cx))
            .child(col(COLS[2]).when(out, |d| d.line_through().text_color(DIM)).child(money.show("per-run", known.then_some(d.value), MD)))
            .child(div().flex_none().w(wide(COLS[3])).child(bars::share(share, ACCENT, None)))
            .into_any_element()
    }
    fn drop_price(&self, i: usize, d: &Row, line: Profit, act: &On<Ask>, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let s = &self.now;
        let cell = col(COLS[1]).gap(px(4.));
        if let Some(t) = self.typing.as_ref().filter(|t| self.is_typing(&t.what) && matches!(&t.what, What::Price { drop, .. } if *drop == d.name)) {
            let word = words::typed_unit(&s.rates, &d.name).word;
            return cell.child(well(true).placed("price-box").w(wide(74.)).h(tall(22.)).px(px(4.)).child(t.field.clone())
                // The box's own, not the row's menu.
                .on_mouse_down(gpui::MouseButton::Right, |_, _, cx| cx.stop_propagation()).tooltip(tip(format!("Your price for one, in {word}. Enter keeps it, Esc cancels"))))
        }
        let now = now_ms() as f64;
        let (asked, can) = (s.asked.contains(&d.name), s.can_check());
        let again = |at: f64| can && now - at >= FRESH_MS;
        let check = |id: &'static str, clicks: bool, cx: &mut Context<Self>| {
            let name = d.name.clone();
            chip((id, i), false, clicks).when(clicks, |c| c.on_click(cx.listener(move |this, _, _, _| this.of.act(Do::Check(name.clone())))))
        };
        // The trade site's alone: looked up here in the row.
        if d.price.chaos.is_none() && (d.price.mode == Some(Mode::Unid) || d.price.mode.is_none() && s.to_look_up.contains(&d.name)) {
            return cell.child(if asked { check("checking", false, cx).child(icon('\u{f110}', XS)).child("Checking") }
                else if let Some(at) = s.too_few.get(&d.name) { check("too-few", again(*at), cx).child("Too Few").tooltip(tip(words::checked(*at, now, again(*at)))) }
                else if can { check("check", true, cx).text_color(ACCENT).child(icon('\u{f002}', XS)).child("Check").tooltip(tip("One search on the trade site")) }
                else { check("no-rates", false, cx).child("No Price") })
                .child(line.number(("price", i), self.money().show("cost", None, MD), act))
        }
        let old = d.price.at.filter(|at| is_old(*at, now)).map(|at| if asked { check("checking", false, cx).child(icon('\u{f110}', XS)) }
            else { check("old", can, cx).text_color(WARN).child(icon('\u{f2f1}', XS)).child("Old").tooltip(tip(words::checked(at, now, can))) });
        let tag = if old.is_none() && d.price.mode.is_none() && d.price.from == Some(PriceFrom::Trade) {
            Some(chip(("trade", i), false, false).child("trade").tooltip(tip(format!("poe.ninja doesn't list this. Price from {} instant buyouts on trade.", js::num(d.price.listings.unwrap_or(0.))))))
        } else { None };
        let price = line.number(("price", i), self.money().show("cost", d.price.chaos, MD), act);
        cell.children(old).children(tag).child(price.when(d.price.at.is_some_and(|at| is_old(at, now)), |p| p.opacity(0.6))).children(words::thin(d).filter(|_| d.price.chaos.is_some()).map(|says| div().placed(("thin", i)).flex_none().num(MD).bold().text_color(WARN).child("!").tooltip(tip(says))))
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
            .child(segmented("mode", mode, &[(Mode::Unid, "Unidentified", None, GOLD_HI), (Mode::Median, "poe.ninja", None, GOLD_HI), (Mode::Custom, "My Price", None, GOLD_HI)], set))
            .children(own)
            .child(ghost("unid-page").child(icon('\u{f35d}', XS)).child("Unidentified on Trade").on_click(cx.listener(move |this, _, _, _| this.of.act(Do::UnidPage(page.clone())))))
            .into_any_element()
    }
    /// Unidentified ones have their check in their row.
    fn notes(&self, it: &Weighed, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        div().flex().flex_none().flex_wrap().gap(px(4.)).px(PAD).py(px(6.)).children(notes::notes(&it.worth, self.now.prefs.planned_runs).into_iter().filter(|n| n.key != "varies").map(|n| {
            let mark = match words::sign(n.sign) { Ok(s) => icon(s, XS), Err(l) => div().semibold().child(l) };
            let acts = n.act.map(|(_, says)| (Act::Click, SharedString::from(says))).into_iter().collect();
            chip(SharedString::from(format!("note-{}", n.key)), false, n.act.is_some()).child(mark).child(n.text)
                .children(n.act.map(|(_, says)| div().flex().gap(px(4.)).child("·").child(div().text_color(ACCENT).child(says))))
                .tooltip(tip_acts(n.tip, acts, None))
                .when_some(n.act, |d, (act, _)| d.on_click(cx.listener(move |this, _, _, cx| if act == notes::Act::FreeEntry { this.edit(Edit::OwnEntry(true)) })))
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
        cx.emit(Say::Note(profit::said(Ask::Out(out), &d.name).unwrap_or_default(), Some(on(move |(), _, _| of.act(set(!out))))));
    }
    fn acts(&self, d: &Row, cx: &mut Context<Self>) -> On<Ask> {
        let (me, d) = (cx.entity().downgrade(), d.clone());
        on(move |ask, w: &mut Window, cx: &mut gpui::App| { let _ = me.update(cx, |this, cx| match ask {
            Ask::Edit => this.type_price(&d, w, cx),
            Ask::Reset => this.edit(Edit::Price { drop: d.name.clone(), chaos: None, rolled: d.price.mode.is_some() }),
            Ask::Out(out) => this.leave_out(&d, out, cx),
            Ask::Remove => {}
        }); })
    }
}
