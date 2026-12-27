//! Map history: the totals of the range, then day by day the maps, what came
//! in between them and the deaths outside of them.
use woke_ui::parts::moves::Folds as _;
use super::words::{self, DASH};
use super::{Listed, PAD, SessionsWindow, Unfolded};
use crate::deaths::Death;
use crate::feature::Do;
use crate::history::{Day, Income, Pace, Tone};
use crate::listing::{Away, Filter, Kept, Listing, PAGE, Row, list, reveal};
use crate::maps::{self, MapRun};
use gpui::{AnyElement, App, ClickEvent, Context, Div, IntoElement, Pixels, Rgba, SharedString, Stateful, Window, div, prelude::*, px};
use std::sync::Arc;
use woke_base::time::now_ms;
use woke_core::Namespace;
use woke_ui::look::{row_height, tall, wide};
use woke_ui::parts::item::{self, Named, art, tipped};
use woke_ui::parts::look::*;
use woke_ui::parts::popup::{Entry, item as choice, open_menu};
use woke_ui::parts::price::window_price;
use woke_ui::parts::reach::ByKey as _;
use woke_ui::parts::states::{empty_with, skeleton};
use woke_ui::parts::tiles::{Tile, cells};
use woke_ui::parts::{bars, bits, in_sight::in_sight, on};
use woke_ui::places::{Placed as _, word};
use woke_ui::widgets::{item_picture, tip};

/// The column of the times.
const TIME: f32 = 40.;
fn high(r: &Row) -> Pixels { match r { Row::Day { .. } => tall(32.), Row::Char { .. } | Row::Read(_) => tall(21.), Row::Death(_) | Row::Map { .. } => row_height() } }
fn sign_of(v: f64) -> Rgba { if v >= 0. { UP } else { DOWN } }
fn bold(t: String) -> Div { div().semibold().child(t) }
fn caret(open: bool) -> Div { div().flex().flex_none().justify_center().w(px(10.)).text_color(DIM).child(icon(if open { '\u{f078}' } else { '\u{f054}' }, px(9.))) }

/// The picture of a mechanic met: the app's own, or of an item everyone knows it by.
pub(super) fn mechanic(name: &str) -> Option<AnyElement> {
    let of = |item: &'static str, sign| Some(art(&Named::new(item), 14., sign));
    match name {
        "Einhar" => of("Bestiary Scarab", '\u{f1b0}'),
        "Alva" => Some(item_picture("/images/incursion.png", 14.)),
        "Niko" => Some(item_picture("/images/delve.png", 14.)),
        "Jun" => Some(item_picture("/images/veiled.png", 14.)),
        "Envoy" => Some(item_picture("/images/maven-witness.png", 14.)),
        "Zana" => Some(item_picture(MAP, 14.)),
        "Delirium" => of("Simulacrum Splinter", '\u{f0c2}'),
        "Blight" => of("Clear Oil", '\u{f043}'),
        "Harvest" => of("Wild Crystallised Lifeforce", '\u{f4d8}'),
        "Expedition" => of("Exotic Coinage", '\u{f14e}'),
        maps::MIRAGE => of("Coin of Restoration", '\u{f185}'),
        maps::STARFALL => of("Kalguuran Scarab", '\u{f005}'),
        _ => None,
    }
}
pub(super) const MAP: &str = "/images/maps/normal.png";

impl SessionsWindow {
    /// The list as it is now, worked out again when something it is made of changed.
    fn listing(&mut self) -> Option<Arc<Listing>> {
        let (s, now) = (self.now.clone(), now_ms());
        let all = s.all.as_ref()?;
        (self.pick.range, self.pick.vaults) = (s.desk.range, s.desk.vaults);
        let k = Kept { rules: &s.desk.rules, league: &s.desk.league, maps: all, deaths: &s.deaths, gains: &s.desk.gains, sold: s.desk.sold.as_ref().map(|v| &v[..]) };
        if let Some(at) = self.bring.take() {
            match reveal(k, &mut self.pick, at, now) {
                Ok(key) => { self.unfold(Some(Unfolded { run: Some(key.clone()), row: key })); self.away = None; self.to_picked = true }
                Err(why) => self.away = Some(why),
            }
        }
        let minute = now / 60_000;
        if let Some(l) = self.listed.as_ref().filter(|l| Arc::ptr_eq(&l.of, &s) && l.pick == self.pick && l.minute == minute) { return Some(l.is.clone()) }
        let is = Arc::new(list(k, &self.pick, now));
        // A filter that nothing is left of lets go.
        self.pick.filter = is.filter.clone();
        self.listed = Some(Listed { of: s.clone(), pick: self.pick.clone(), minute, is: is.clone() });
        Some(is)
    }
    fn unfold(&mut self, what: Option<Unfolded>) {
        if self.unfolded == what { return }
        self.of.act(Do::Unfold(what.as_ref().and_then(|u| u.run.clone())));
        self.unfolded = what;
    }
    fn turn(&mut self, row: String, run: Option<String>, cx: &mut Context<Self>) {
        let shut = self.unfolded.as_ref().is_some_and(|u| u.row == row);
        self.unfold((!shut).then_some(Unfolded { row, run }));
        cx.notify();
    }

    pub(super) fn history(&mut self, _: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let Some(l) = self.listing() else { return if self.now.maps_error.is_empty() { skeleton("history-waits", 6).into_any_element() } else { div().into_any_element() } };
        if l.empty {
            return empty_with(Some(item_picture(MAP, 24.)), "Run a map. Maps show here as you run them. They're read from the game's log.", vec![]).into_any_element()
        }
        let (away, to) = (self.away, std::mem::take(&mut self.to_picked));
        let mut rows: Vec<AnyElement> = vec![self.totals(&l, cx).into_any_element()];
        rows.extend(away.map(|a| div().flex_none().px(PAD).pb(px(6.)).body(XS).text_color(DIM).child(match a { Away::Range => "That map is outside this range. Pick League or All above to see it.", Away::Later => "That map shows here once you start the next one." }).into_any_element()));
        for (i, r) in l.rows.iter().enumerate() {
            if to && matches!(r, Row::Map { map, .. } if Some(map.entered_at) == self.map) { self.scroll[0].scroll_to_item(rows.len()) }
            let (me, l) = (cx.entity(), l.clone());
            let line = in_sight(high(r).into(), move |w, cx| me.update(cx, |this, cx| this.line(&l.rows[i], w, cx))).into_any_element();
            let open = r.key().is_some_and(|k| self.unfolded.as_ref().is_some_and(|u| u.row == k));
            let fate = match r {
                Row::Map { map, deaths, .. } if open && !deaths.is_empty() => Some(self.fate(deaths, Some(&map.key), map.char.as_deref(), cx)),
                Row::Death(d) if open => Some(self.fate(std::slice::from_ref(d), d.run_key.as_deref(), None, cx)),
                _ => None,
            };
            // One child with what is unfolded from it, so going to it brings both into sight.
            rows.push(match fate { Some(f) => div().flex().flex_none().flex_col().child(line).child(f).into_any_element(), None => line });
        }
        if l.more > 0 {
            rows.push(div().flex().flex_none().px(PAD).py(px(6.)).child(bits::ghost("show-more").child(format!("Show more ({} older)", l.more)).on_click(cx.listener(|this, _, _, cx| { this.pick.rows += PAGE; cx.notify() }))).into_any_element());
        }
        // The list has an `id` alone: a place would be a child before the first row, which it counts from.
        div().placed("history").relative().flex().flex_col().flex_1().min_h_0()
            .child(div().id("history-rows").flex().flex_col().flex_1().min_h_0().pb(px(8.)).overflow_y_scroll().track_scroll(&self.scroll[0]).children(rows)).into_any_element()
    }

    fn totals(&self, l: &Listing, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let s = &self.now;
        let died = if l.died_in > 0 { format!("{} in {}", words::deaths(l.deaths), words::maps(l.died_in)) } else { "No deaths in these maps".into() };
        let n = div().flex().items_baseline().gap(px(4.)).child(div().when(l.deaths > 0, |d| d.text_color(DOWN)).child(bold(l.deaths.to_string()))).when(l.died_in > 0, |d| d.child(div().text_size(XS).text_color(DIM).child(format!("in {}", l.died_in))));
        let on_now = l.filter != Filter::All || s.desk.vaults;
        let words = match &l.filter { Filter::All => "Filter".to_string(), Filter::Met(n) => format!("Only {n}"), Filter::Death => "Only a death".into() };
        div().flex().flex_none().items_center().gap(px(8.)).px(PAD).py(px(8.))
            .child(div().flex_1().min_w_0().child(cells("history-totals", vec![
                Tile::new("Maps", bold(l.maps.to_string())).tip(format!("Maps {}", words::range(s.desk.range, s.desk.sold.is_some()))),
                Tile::new("Avg map", bold(l.avg_ms.map_or(DASH.into(), words::clock))).tip("Average map time; quick looks under 30 s left out"),
                Tile::new("Deaths", n).tip(died),
                Tile::new("Vaults", bold(if l.vaults > 0 { format!("{} out", l.vaults) } else { DASH.into() })).ink(DIM).tip("Vaults and other side areas are never counted. Filter › Also list vaults shows them."),
            ])))
            .child(bits::ghost("history-filter").when(on_now, |d| d.text_color(ACCENT)).children(word(|| words.clone())).child(words).child(icon('\u{f0d7}', XS)).on_click(cx.listener(|this, e: &ClickEvent, _, cx| this.filters(e, cx))))
    }
    fn filters(&self, e: &ClickEvent, cx: &mut Context<Self>) {
        let Some(l) = self.listed.as_ref().map(|l| l.is.clone()) else { return };
        let line = |label: String, f: Filter| -> Entry {
            let (me, lit) = (cx.entity().downgrade(), l.filter == f);
            choice(label, on(move |(), _: &mut Window, cx: &mut App| { let _ = me.update(cx, |this, cx| { this.pick.filter = if lit { Filter::All } else { f.clone() }; cx.notify() }); })).checked(lit).into()
        };
        let mut all = vec![line("All maps".into(), Filter::All)];
        if !l.met.is_empty() || l.died_in > 0 { all.extend([Entry::Line, Entry::Head("Only maps with".into())]) }
        all.extend(l.met.iter().map(|(n, k)| line(format!("{n} ({k})"), Filter::Met(n.clone()))));
        if l.died_in > 0 { all.push(line(format!("a death ({})", l.died_in), Filter::Death)) }
        let (of, vaults) = (self.of.clone(), self.now.desk.vaults);
        all.extend([Entry::Line, choice("Also list vaults", on(move |(), _: &mut Window, _: &mut App| of.act(Do::ListVaults(!vaults)))).checked(vaults).into()]);
        open_menu("history-filters", all, e.position(), &self.at.popups, cx);
    }

    fn line(&self, r: &Row, _: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        match r {
            Row::Day { day, open } => self.day(day, *open, cx).into_any_element(),
            Row::Char { name, class, level } => {
                let says = format!("{name}{}\nRead from the last level-up the log saw, so a switch shows from its first level-up.", class.as_ref().map_or(String::new(), |c| format!(", {c}")));
                div().placed("character").flex().items_end().size_full().px(PAD).pb(px(1.)).num(XS).text_color(Rgba { a: 0.8, ..ACCENT }).tooltip(tip(says)).child(format!("{name}{}", level.map_or(String::new(), |l| format!(" · Level {l}")))).into_any_element()
            }
            Row::Read(r) => self.read(r).into_any_element(),
            Row::Death(d) => self.death(d, cx).into_any_element(),
            Row::Map { map, vault, pace, deaths } => self.map_row(map, *vault, pace.as_ref(), deaths, cx).into_any_element(),
        }
    }
    fn day(&self, d: &Day, open: bool, cx: &mut Context<Self>) -> Stateful<Div> {
        let (title, date) = words::day(d.at, now_ms());
        let at = d.at;
        let avg = d.avg_ms.map_or(String::new(), |ms| format!(" · avg {}", words::clock(ms)));
        let money = (d.reads > 0).then(|| div().flex().child("\u{a0}· ").child(div().text_color(sign_of(d.chaos)).child(window_price(&self.money().day(d.chaos, d.rate, d.div), XS.into(), self.now.poe2))));
        div().placed(("day", at as usize)).folds(open).flex().items_center().size_full().gap(px(8.)).px(PAD).pt(px(6.)).border_b_1().border_color(LINE_STRONG).cursor(woke_ui::cursors::ROW).reach()
            .child(caret(open)).child(div().label(px(13.5)).text_color(ACCENT).child(title)).when(!date.is_empty(), |x| x.child(div().body(XS).text_color(DIM).child(date)))
            .children(word(|| words::maps(d.maps))).child(div().ml_auto().flex().num(XS).text_color(DIM).child(format!("{}{avg}", words::maps(d.maps))).children(money))
            .on_click(cx.listener(move |this, _, _, cx| { if !this.pick.flipped.remove(&at) { this.pick.flipped.insert(at); } cx.notify() }))
    }
    /// A stash read, or in PoE 2 what sold: a thin line between maps, not a row of its own weight.
    fn read(&self, r: &Income) -> Stateful<Div> {
        let money = self.money();
        div().placed(("read", r.at as usize)).flex().items_center().size_full().gap(px(8.)).px(PAD).num(XS)
            .child(div().flex_none().w(wide(TIME)).border_t_1().border_dashed().border_color(LINE_STRONG))
            .child(div().flex_1().min_w_0().truncate().text_color(DIM).children(word(|| words::read_line(r, money))).child(words::read_line(r, money)))
            .child(div().text_color(sign_of(r.chaos)).child(window_price(&words::signed(r.chaos, |c| money.row(c, r.rate)), XS.into(), self.now.poe2)))
            .tooltip_show_delay(std::time::Duration::ZERO).tooltip(woke_ui::widgets::help_tip(words::read(r, money)))
    }
    fn row(&self, id: SharedString, at: i64) -> Stateful<Div> {
        div().placed(id).relative().flex().items_center().size_full().gap(px(8.)).px(PAD).border_b_1().border_color(LINE_SOFT).body(MD).cursor(woke_ui::cursors::ROW).reach().hover(|s| s.bg(ACCENT_SOFT))
            .child(div().flex_none().w(wide(TIME)).num(MD).text_color(DIM).child(words::time(at)))
    }
    fn death(&self, d: &Death, cx: &mut Context<Self>) -> Stateful<Div> {
        let (row, run) = (d.id.clone(), d.run_key.clone());
        let open = self.unfolded.as_ref().is_some_and(|u| u.row == row);
        let level = if run.is_some() { self.now.desk.rules.tier_text(d.level.max(0) as u32, &d.name) } else { format!("Level {}", d.level) };
        let line = self.row(format!("death-{}", d.id).into(), d.at)
            .child(div().flex().flex_1().min_w_0().items_center().gap(px(6.)).child(div().min_w_0().truncate().child(d.name.clone())).child(div().flex_none().text_color(DIM).child(level)).child(caret(open)))
            .child(skulls(None, true)).child(div().flex_none().w(wide(52.)))
            .on_click(cx.listener(move |this, _, _, cx| this.turn(row.clone(), run.clone(), cx)));
        tipped(line, Named::new(SharedString::from(d.name.clone())).unpriced().note(format!("Died at {}\n{}", words::time(d.at), d.character)))
    }
    fn map_row(&self, m: &MapRun, vault: bool, pace: Option<&Pace>, deaths: &[Death], cx: &mut Context<Self>) -> Stateful<Div> {
        let s = &self.now;
        let lit = self.map == Some(m.entered_at);
        let open = self.unfolded.as_ref().is_some_and(|u| u.row == m.key);
        let (at, key) = (m.entered_at, m.key.clone());
        let chip = |ink: Rgba| div().flex().flex_none().items_center().gap(px(3.)).px(px(5.)).border_1().border_color(LINE).rounded(px(2.)).num(XS).text_color(ink);
        let met = m.npcs.iter().map(|n| chip(DIM).children(mechanic(n)).child(n.clone()));
        let levels = (m.levels_gained > 0).then(|| chip(ACCENT).child(format!("+{} {}", m.levels_gained, if m.levels_gained == 1 { "level" } else { "levels" })));
        let ink = match pace.map(|p| p.tone) { Some(Tone::Fast) => UP, Some(Tone::Slow) => WARN, _ => FG };
        let bar = pace.map(|p| div().w(px(40.)).child(bars::pace(p.diff_ms / p.usual_ms * 2., if p.tone == Tone::Even { DIM } else { ink })));
        let line = self.row(format!("map-{at}").into(), at).children(word(|| format!("{} {}", m.name, words::clock(m.map_ms as f64))))
            .when(lit, |d| d.bg(ACCENT_SOFT).child(div().absolute().left_0().top_0().bottom_0().w(px(2.)).bg(ACCENT)))
            .child(div().flex().flex_1().min_w_0().overflow_hidden().items_center().gap(px(6.))
                .child(div().flex_none().when(vault, |d| d.text_color(DIM)).child(m.name.clone()))
                .child(div().flex_none().text_color(DIM).child(if vault { "not counted".into() } else { s.desk.rules.tier_text(m.area_level.max(0) as u32, &m.name) }))
                .children(met).children(levels).when(!deaths.is_empty(), |d| d.child(caret(open))))
            // Dimmed: only a party member died there.
            .child(if m.deaths > 0 { skulls(Some(m.deaths), true) } else if deaths.is_empty() { no_skull() } else { skulls(Some(deaths.len() as i64), false) })
            .child(div().flex().flex_col().flex_none().items_end().w(wide(52.)).gap(px(2.)).num(MD).line_height(px(14.)).child(div().text_color(ink).child(words::clock(m.map_ms as f64))).children(bar))
            // Another one is picked and opens; the picked one opens and shuts.
            .on_click(cx.listener(move |this, _, _, cx| if this.map == Some(at) { this.turn(key.clone(), Some(key.clone()), cx) } else { this.pick_map(at, cx) }));
        // What is no item has its name and the run, and no price.
        let of = match self.item_of(m) { Some(n) if !vault => Named::new(n), _ => Named::new(m.name.clone()).unpriced() };
        tipped(line, of.note(words::run(m, vault, pace)))
    }
    /// The item it was, for its picture and price.
    fn item_of(&self, m: &MapRun) -> Option<String> {
        let data = self.at.data.now();
        let area = |n: &str| data.as_ref().and_then(|d| d.items_by_ref(Namespace::Area, n)).is_some_and(|a| !a.is_empty());
        match maps::item_of(&self.now.desk.rules, m, area, |n| item::is(item::Is::Unique, n)) { maps::Item::Named(n) => Some(n), maps::Item::None => None }
    }
}
/// Deaths keep a column of their own, so that the times stay in line.
fn skulls(n: Option<i64>, mine: bool) -> Div {
    div().flex().flex_none().items_center().justify_end().gap(px(3.)).w(wide(28.)).num(MD).text_color(if mine { DOWN } else { DIM }).child(icon('\u{f54c}', px(10.))).children(n.map(|n| n.to_string()))
}
fn no_skull() -> Div { div().flex_none().w(wide(28.)) }
