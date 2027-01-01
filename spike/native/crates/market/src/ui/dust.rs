//! The Disenchant window (DisenchantPanel.vue). PoE 1 only.
use super::*;
use crate::dust::{CATALYSTS, Data, Disenchant, Do, FEW, KIND, Limit, Rank, Row, Shown};
use gpui::{Context, Entity, EventEmitter, FocusHandle, Focusable, KeyDownEvent, Render, Subscription, Window};
use serde_json::{Value, json};
use std::sync::Arc;
use woke_base::num::half_up;
use woke_feature::Handle;
use woke_net::js;
use woke_net::prices::units::ago_phrase;
use woke_ui::parts::bits::{ghost, icon_button, info};
use woke_ui::parts::choose::segmented;
use woke_ui::parts::item::{Named, names};
use woke_ui::parts::popup::item;
use woke_ui::parts::reach::ByKey as _;
use woke_ui::parts::search::search;
use woke_ui::parts::states::{Tone, banner, chip_button, empty_with, skeleton};
use woke_ui::parts::table::{Col, Rows, Sort, Table, key_line, two_lines};
use woke_ui::parts::on;
use woke_ui::text_input::{Field, FieldEvent};
use woke_ui::widgets::button;
use woke_window::{Age, At, Body, Head, Say, Spec, Tall, follow};

const INFO: &str = "Uniques ranked by Thaumaturgic Dust for what they cost, to buy and disenchant at Kingsmarch.\n- Dust is at item level 84.\n- Weapons and armour at 20% quality; jewellery with catalysts when that gives more dust per chaos.\n- Prices are poe.ninja's, for the cheapest plain version.\n\nLogic from poe-disenchant-tool by deronek.";

pub struct DustWindow {
    at: At,
    feature: Handle<Disenchant>,
    focus: FocusHandle,
    find: Entity<Field>,
    table: Table,
    /// The limit being typed.
    typing: Option<(Limit, Entity<Field>, Subscription)>,
}
impl EventEmitter<Say> for DustWindow {}
impl Focusable for DustWindow { fn focus_handle(&self, _: &App) -> FocusHandle { self.focus.clone() } }
impl DustWindow {
    pub fn new(at: At, feature: Handle<Disenchant>, w: &mut Window, cx: &mut Context<Self>) -> DustWindow {
        follow(&feature, cx);
        let find = cx.new(|cx| Field::new("Unique or base", w, cx));
        cx.subscribe(&find, |this, f, e: &FieldEvent, cx| if matches!(e, FieldEvent::Changed) { this.table.top(); this.feature.act(Do::Find(f.read(cx).text().into())) }).detach();
        DustWindow { at, feature, focus: cx.focus_handle(), find, table: Table::new(), typing: None }
    }
    fn state(&self) -> Option<Arc<Shown>> { self.feature.state().filter(|s| !s.poe2 && !self.at.poe2) }
    fn act(&self, what: Do) -> impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static { let f = self.feature.clone(); move |_, _, _| f.act(what.clone()) }
    fn type_limit(&mut self, l: Limit, now: Option<f64>, w: &mut Window, cx: &mut Context<Self>) {
        let field = cx.new(|cx| { let mut f = Field::new("any", w, cx); f.set(now.map(js::num).unwrap_or_default(), cx); f.select_all_text(cx); f });
        w.focus(&field.read(cx).focus_handle(cx), cx);
        let heard = cx.subscribe_in(&field, w, |this, _, e: &FieldEvent, w, cx| if matches!(e, FieldEvent::Submit | FieldEvent::Blur) { this.typed(true, w, cx); });
        self.typing = Some((l, field, heard));
        cx.notify();
    }
    /// The box goes, and what is in it counts if `keep`.
    fn typed(&mut self, keep: bool, w: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some((l, field, _)) = self.typing.take() else { return false };
        if keep { self.table.top(); self.feature.act(Do::Limit(l, l.read(field.read(cx).text()))) }
        if field.read(cx).is_focused(w) { w.focus(&self.focus, cx) }
        cx.notify();
        true
    }
    /// A filter with its picture: click to type in place (DustFilterChip.vue).
    fn limit(&self, l: Limit, s: &Shown, cx: &mut Context<Self>) -> AnyElement {
        let (id, file, big) = match l { Limit::Dust => ("least-dust", "dust.png", 16.), Limit::Chaos => ("most-chaos", "chaos.png", 16.), Limit::Gold => ("most-gold", "gold.png", 22.), Limit::Worth => ("gold-worth", "gold.png", 22.) };
        let after = || (l == Limit::Worth).then(|| picture("chaos.png", 16.));
        // The coins sit small in their picture.
        let art = || div().flex_none().size(px(16.)).flex().items_center().justify_center().child(picture(file, big));
        if let Some((_, field, _)) = self.typing.as_ref().filter(|t| t.0 == l) {
            return chip(true).placed(id).child(art()).child(div().num(MD).child(l.sign())).child(div().w(woke_ui::look::wide(60.)).num(MD).child(field.clone())).children(after()).into_any_element();
        }
        let now = s.filters.of(l);
        let any = l != Limit::Worth && now.is_none_or(|v| v <= 0.);
        chip_button(id, false).when(any, |d| d.border_dashed()).child(art()).child(div().num(MD).child(l.sign())).child(div().num(MD).child(l.text(now))).children(after()).tooltip(tip(l.title()))
            .on_click(cx.listener(move |this, _, w, cx| this.type_limit(l, now.filter(|_| !any), w, cx))).into_any_element()
    }
    fn tools(&self, s: &Shown, w: &mut Window, cx: &mut Context<Self>) -> Div {
        let ranks: Vec<_> = Rank::ALL.iter().map(|r| (*r, r.label(), None, ACCENT)).collect();
        let pick = { let (f, table) = (self.feature.clone(), self.table.clone()); on(move |r, _: &mut Window, _: &mut App| { table.top(); f.act(Do::Rank(r)) }) };
        let words = if s.counting { "Counting…".into() } else { s.counts.as_ref().map_or("Count listings".into(), |c| format!("Counted {}", ago_phrase(Some(c.at as f64), woke_base::time::now_ms() as f64))) };
        let rest = s.league.is_empty() || s.counting || s.too_soon;
        let thin = s.filters.skip_thin;
        let first = div().flex().flex_wrap().items_center().gap(px(8.))
            .child(segmented("rank", s.filters.rank, &ranks, pick).min_h(woke_ui::look::row_height())).child(search(&self.find, 160., w, cx))
            .child(chip_button("skip-thin", thin).min_h(woke_ui::look::row_height()).child(icon('\u{f06a}', XS)).child("Skip low confidence").tooltip(tip("Leave out uniques poe.ninja had no price for on 3 or more of the last 7 days")).on_click({ let (f, table) = (self.feature.clone(), self.table.clone()); move |_, _, _| { table.top(); f.act(Do::SkipThin(!thin)) } }))
            .child(ghost("count-listings").child(icon('\u{f5fd}', XS)).child(words).tooltip(tip(s.recount_title())).map(|d| if rest { d.opacity(0.5).cursor_default() } else { d.on_click(self.act(Do::Count)) }))
            .child(div().ml_auto().child(info("about", INFO)));
        let limits = [Limit::Dust, Limit::Chaos, Limit::Gold, Limit::Worth].into_iter().filter(|l| *l != Limit::Worth || s.filters.rank == Rank::Gold);
        let second = div().flex().flex_wrap().items_center().gap(px(8.)).children(limits.map(|l| self.limit(l, s, cx)));
        div().flex().flex_none().flex_col().gap(px(8.)).px(px(PAD)).py(px(8.)).border_b_1().border_color(LINE_SOFT).child(first).child(second)
    }
    fn table(&self, s: &Arc<Shown>, w: &mut Window, cx: &mut Context<Self>) -> [AnyElement; 2] {
        let rank = s.filters.rank;
        let mut cols = vec![
            Col::new("name", "Unique").plain(), Col::new("price", "Price").wide(66.).right().plain(),
            Col::new("dust", "").wide(64.).right().plain().beside(|| sign("dust-head", "dust.png", 16., "Dust at item level 84, at the quality shown").into_any_element()),
            Col::new("rank", rank.label()).wide(72.).right().plain().title(rank.title()),
            Col::new("gold", "").wide(56.).right().plain().beside(|| sign("gold-head", "gold.png", 22., "Gold the trade site charges to buy it").into_any_element()),
        ];
        if s.counts.is_some() { cols.push(Col::new("listed", "Listed").wide(46.).right().plain().title("Listings on poe.ninja when you counted")) }
        cols.push(Col::new("acts", "").wide(48.).plain());
        let (keyed, list, f, popups) = (s.clone(), s.clone(), self.feature.clone(), self.at.popups.clone());
        let trade = |f: &Handle<Disenchant>, r: &Row| { let (f, name) = (f.clone(), r.name.clone()); move || f.act(Do::Trade(name.clone())) };
        let rows = Rows::new(s.rows.len(), move |l, _, _| {
            let r = &list.rows[l.i];
            let whole = |n: f64| js::locale(half_up(n) as f64);
            let ticked = list.bought.contains(&r.name);
            let base = names(div().placed("base").child(r.base.to_string()), Named::new(r.base.to_string()), &popups, Vec::new);
            let under = div().flex().min_w_0().child(base).map(|d| match Shown::note(r) {
                "" => d,
                n if r.catalyse => d.child(div().placed("catalyse").text_color(ACCENT).whitespace_nowrap().child(n).tooltip(tip(format!("Buy {CATALYSTS} catalysts for 20% quality first; the cost includes them")))),
                n => d.child(div().whitespace_nowrap().child(n)),
            });
            let mut cells = vec![
                named(line(r.name.to_string(), UNIQUE), Some(under.into_any_element())).into_any_element(),
                price("price", Some(r.chaos), r.thin(), &list.rates, false).into_any_element(),
                whole(r.dust).into_any_element(), div().text_color(ACCENT).child(whole(r.value)).into_any_element(), div().text_color(DIM).child(whole(r.gold)).into_any_element(),
            ];
            if let Some(c) = &list.counts {
                let n = c.of.get(&r.name).copied();
                cells.push(div().text_color(if n.is_some_and(|n| n < FEW) { DOWN } else { DIM }).child(n.map_or("–".into(), js::locale)).into_any_element());
            }
            let open = trade(&f, r);
            let tick = { let (f, name) = (f.clone(), r.name.clone()); move || f.act(Do::Tick(name.clone())) };
            cells.push(div().flex().items_center().gap(px(4.))
                .child(icon_button("trade", '\u{f002}', format!("Open {} on the trade site, cheapest first", r.name)).text_color(COPPER).on_click(move |_, _, cx| { cx.stop_propagation(); open() }))
                .child(tick_button("bought", ticked, if ticked { "Bought\n[[Click]] to untick" } else { "Tick when bought" }).on_click(move |_, _, cx| { cx.stop_propagation(); tick() })).into_any_element());
            let open = trade(&f, r);
            let more = move || { let open = open.clone(); vec![item("Open on the trade site", on(move |(), _: &mut Window, _: &mut App| open())).sign('\u{f002}').into()] };
            names(l.cells(cells).when(ticked, |d| d.opacity(0.45)), Named::new(r.name.to_string()), &popups, more).into_any_element()
        }).tall(|_| two_lines()).key(move |i| keyed.rows[i].name.to_string().into());
        // Nothing sorts here: the ranking does.
        [self.table.heads(&cols, Sort { by: "", down: true }, on(|_, _: &mut Window, _: &mut App| ())).into_any_element(), self.table.rows("uniques", &cols, rows, w, cx).into_any_element()]
    }
    fn clear(&self, n: usize) -> impl Fn(&mut Context<Self>) + 'static {
        let f = self.feature.clone();
        move |cx| { let back = f.clone(); f.act(Do::Clear); cx.emit(Say::Note(format!("Cleared {n} ticked").into(), Some(on(move |(), _: &mut Window, _: &mut App| back.act(Do::Back))))) }
    }
}
/// What small flat buttons are drawn in.
const COPPER: Rgba = c(0xab774c);
/// As `icon_button`, with an outline while it isn't ticked.
fn tick_button(id: &'static str, on: bool, title: &'static str) -> Stateful<Div> {
    div().placed(id).flex_none().size(px(20.)).flex().items_center().justify_center().rounded(px(2.)).text_color(COPPER).cursor_pointer().reach().hover(|s| s.text_color(FG).bg(PANEL_2)).tooltip(tip(title))
        .child(if on { icon('\u{f00c}', XS) } else { outline_icon('\u{f0c8}', XS) })
}
impl Body for DustWindow {
    const KIND: &'static str = KIND;
    fn spec(_: bool) -> Spec { Spec { title: "Disenchant", picture: Some("/images/dust.png"), width: 640., tall: Tall::Share(0.75), least: (420., 260.) } }
    fn first(_: bool) -> Value { json!({ "wmTitle": "Disenchant", "anchor": { "pos": "tl", "x": 10, "y": 12 }, "mode": "per-chaos", "goldChaosPer10k": 5, "minDust": 0, "maxGold": null, "maxChaos": null, "hideThin": false, "tradeIlvl": 84, "bought": {} }) }
    fn head(&mut self, _: &mut Window, _: &mut Context<Self>) -> Head {
        let Some(s) = self.state() else { return Head::default() };
        Head { updated: s.at.map(|t| (t as i64, Age { fresh: 40, old: 180 })), busy: s.counting, buttons: s.at.map(|_| count(s.rows.len(), s.count_title())).into_iter().collect(), ..Head::default() }
    }
    fn shown(&mut self, seen: bool, _: &mut Context<Self>) { self.feature.act(Do::Look(seen)) }
    fn back_out(&mut self, w: &mut Window, cx: &mut Context<Self>) -> bool { self.typed(false, w, cx) }
    fn key(&mut self, e: &KeyDownEvent, w: &mut Window, cx: &mut Context<Self>) -> bool { self.table.key(e, w, cx) }
    fn search_box(&self) -> Option<Entity<Field>> { Some(self.find.clone()) }
}
impl Render for DustWindow {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let root = div().flex().flex_col().flex_1().min_h_0();
        let Some(s) = self.state() else { return root };
        let nothing = |words: String| div().flex().flex_col().flex_1().child(empty_with(Some(picture("dust.png", 28.)), words, vec![]));
        let root = root.child(self.tools(&s, w, cx)).children(s.failed.as_ref().map(|e| banner(Tone::Error, format!("Listing count failed: {e}"), vec![button("count-again").child(icon('\u{f01e}', XS)).child("Try again").on_click(self.act(Do::Count)).into_any_element()])));
        let root = if s.at.is_none() || s.data == Data::Reading { root.child(skeleton("load", 8)).child(div().flex_1()) }
            else if s.data == Data::NoDust { root.child(nothing("The item data has no dust values, so there's nothing to rank.".into())) }
            else if s.all == 0 { root.child(nothing(format!("poe.ninja has no unique prices for {} yet.", s.league))) }
            else if s.rows.is_empty() { root.child(nothing("No unique matches these filters.".into())) }
            else { root.children(self.table(&s, w, cx)) };
        let ticked = s.bought.len();
        root.child(div().flex().flex_none().items_center().justify_between().min_h(woke_ui::look::tall(28.)).border_t_1().border_color(LINE_SOFT).pr(px(PAD)).py(px(3.)).child(key_line(false))
            .when(ticked > 0, |d| { let clear = self.clear(ticked); d.child(ghost("clear-ticked").child(format!("Clear {ticked} ticked")).on_click(cx.listener(move |_, _, _, cx| clear(cx)))) }))
    }
}
