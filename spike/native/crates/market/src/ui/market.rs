//! The Market window (WidgetMarketTracker.vue) with Movers, the Watchlist and
//! the search of every price, and its icon over the game. The Prices tab is in
//! shelf.rs, the Map tab in map_view.rs.
use woke_ui::parts::moves::Folds as _;
use super::*;
use crate::alerts::{self, Side};
use crate::feature::{Do, Id as ItemId, KIND, LEAST, Market, Picks, Row, Shown, Tab, Why};
use crate::find::{self, Found};
use crate::moves::{Corrupted, Measure, Period};
use crate::recorder::Recorder;
use gpui::{Context, Entity, EventEmitter, FocusHandle, Focusable, HighlightStyle, KeyDownEvent, Pixels, Render, ScrollHandle, StyledText, Subscription, Window};
use serde_json::{Value, json};
use std::rc::Rc;
use std::sync::Arc;
use woke_dock::play::look::{Choice, Look, Tone as IconTone};
use woke_dock::play::{Id, Ink, Tool, World};
use woke_feature::Handle;
use woke_net::prices::history::ChartRange;
use woke_net::prices::list::{Item, List};
use woke_net::prices::trust::{skip_thin_title, thin_mark};
use woke_net::prices::typed;
use woke_net::prices::units::{PriceUnit, Show};
use woke_net::js;
use woke_panel::chart::{patches, want_patches};
use woke_ui::parts::bits::{info, keys, text_width};
use woke_ui::parts::choose::{choose, segmented};
use woke_ui::parts::item::{self, Named, names};
use woke_ui::parts::popup::{Entry, item as entry};
use woke_ui::parts::price::coin_file;
use woke_ui::parts::reach::{ByKey as _, typing};
use woke_ui::parts::search::search;
use woke_ui::parts::spark::{Level, Moment, Spark, marked};
use woke_ui::parts::states::{Tone, banner, chip_button, delta, empty_with, no_match, sign as big_sign, skeleton};
use woke_ui::parts::table::{Col, Line, Rows, Sort, Table, one_line};
use woke_ui::parts::tabs::{page, pages, tab, tabs};
use woke_ui::parts::{On, on};
use woke_ui::text_input::{Field, FieldEvent, well};
use woke_ui::widgets::{button, item_picture, tip_acts};
use woke_window::{Age, At, Body, Head, Say, Spec, Tall, follow};

/// Stands in for an item with no picture.
pub(super) const THING: char = '\u{f49e}';
/// Corrupted, as its button is lit.
const CORRUPT: Rgba = c(0xc58bd6);
/// The room for the alerts of a watched item.
const ALERTS: f32 = 104.;

/// The last answer, until something else is asked.
pub(super) struct Memo<K, V>(Option<(K, Rc<V>)>);
impl<K, V> Default for Memo<K, V> { fn default() -> Self { Memo(None) } }
impl<K: PartialEq, V> Memo<K, V> {
    pub(super) fn get(&mut self, of: K, make: impl FnOnce(&K) -> V) -> Rc<V> {
        if self.0.as_ref().is_none_or(|m| m.0 != of) { let v = Rc::new(make(&of)); self.0 = Some((of, v)) }
        self.0.as_ref().expect("just made").1.clone()
    }
}
/// Equal when it's the very same one: lists of thousands aren't compared.
pub(super) struct Same<T>(pub Arc<T>);
impl<T> PartialEq for Same<T> { fn eq(&self, o: &Self) -> bool { Arc::ptr_eq(&self.0, &o.0) } }

/// The alerts of one watched item, open under its row.
struct Editor { of: ItemId, sides: [(Side, Entity<Field>); 2], _heard: [Subscription; 2] }

pub struct MarketWindow {
    pub(super) at: At,
    pub(super) feature: Handle<Market>,
    saved: Handle<Recorder>,
    focus: FocusHandle,
    /// Every price, on the Map, Movers and the Watchlist.
    find: Entity<Field>,
    /// The Prices tab's: its category.
    pub(super) filter: Entity<Field>,
    list: Table,
    pub(super) shelf: Table,
    pub(super) side: ScrollHandle,
    editor: Option<Editor>,
    hits: Memo<(Same<List>, String, Corrupted), Vec<Found>>,
    pub(super) rows: Memo<super::shelf::Asked, Vec<usize>>,
    pub(super) also: Memo<super::shelf::Else, Vec<(Arc<str>, usize)>>,
    /// The prices under the map: the view, and where the mouse is.
    pub(super) range: ChartRange,
    pub(super) mouse: Option<f32>,
    _heard: [Subscription; 2],
}
impl EventEmitter<Say> for MarketWindow {}
impl Focusable for MarketWindow { fn focus_handle(&self, _: &App) -> FocusHandle { self.focus.clone() } }

/// One line of Movers, of the search or of the Watchlist.
enum Entry_ { /** An item with several variants. */ Group(Arc<str>, Arc<str>, /** What its variants sell for. */ Vec<f64>), Price { item: Item, then: Option<f64>, change: Option<f64>, /** Under its group's line. */ sub: bool }, Watched(Row, /** As high as it is. */ f32), Editor }
impl Entry_ {
    /// What it is, on whichever line.
    fn key(&self) -> SharedString {
        let of = |mark: &str, kind: &str, name: &str, variant: &str| format!("{mark}|{kind}|{name}|{variant}").into();
        match self { Entry_::Group(k, n, _) => of("group", k, n, ""), Entry_::Price { item: i, .. } => of("", &i.kind, &i.name, &i.variant), Entry_::Watched(r, _) => { let k = r.watched.key(); of("", k.0, k.1, k.2) } Entry_::Editor => "editor".into() }
    }
}

pub(super) fn id_of(i: &Item) -> ItemId { (i.kind.to_string(), i.name.to_string(), i.variant.to_string()) }
pub(super) fn named_of(kind: &str, name: &str, variant: &str) -> Named { Named::new(name.to_string()).kind(Some(kind.to_string())).variant(Some(variant.to_string()).filter(|v| !v.is_empty())) }
pub(super) fn rarity(kind: &str) -> Rgba { if kind.starts_with("Unique") { UNIQUE } else if kind.contains("Gem") { GEM } else if kind == "DivinationCard" { DIVINATION } else { CURRENCY } }
/// Its name, and its variant dimmer after it, in one line.
pub(super) fn full_name(kind: &str, name: &str, variant: &str) -> Div {
    let text = if variant.is_empty() { name.to_string() } else { format!("{name} {variant}") };
    let dim = (name.len()..text.len(), HighlightStyle { color: Some(DIM.into()), ..Default::default() });
    div().min_w_0().truncate().body(MD).text_color(rarity(kind)).children(word(|| text.clone())).child(StyledText::new(text).with_highlights((!variant.is_empty()).then_some(dim)))
}
fn with_art(kind: &str, name: &str, variant: &str) -> Div { div().flex().min_w_0().items_center().gap(px(6.)).child(item::art(&named_of(kind, name, variant), 16., THING)).child(full_name(kind, name, variant)) }
/// Both prices of a row in the unit of what it's worth now: divines from one up. A Divine Orb's stay in the small unit.
fn in_row(rates: &Rates, name: &str, chaos: f64, now: f64) -> String {
    let big = name != "Divine Orb" && rates.divine.is_some_and(|d| d > 0. && now >= d);
    rates.format(chaos, if big { Show::Divine } else { Show::Chaos }, name == "Exalted Orb")
}
/// The Vaal Orb: each click goes on to the next of all, only corrupted and none of them (WCorruptedFilter).
pub(super) fn corrupted_button(id: &'static str, now: Corrupted, poe2: bool, set: On<Corrupted>) -> AnyElement {
    let (next, word, title) = match now {
        Corrupted::Any => (Corrupted::Only, None, "Corrupted gems are shown\n[[Click]] to show only them"),
        Corrupted::Only => (Corrupted::Hide, Some("Only"), "Only corrupted gems\n[[Click]] to hide them"),
        Corrupted::Hide => (Corrupted::Any, Some("Hidden"), "Corrupted gems are hidden\n[[Click]] to show everything"),
    };
    let orb = item::art(&Named::new("Vaal Orb").kind(Some("Currency")), 16., if poe2 { '\u{f3a5}' } else { '\u{f06d}' });
    woke_ui::widgets::chip(id, false).h(woke_ui::look::tall(26.)).px(px(6.)).justify_center().reach().hover(|s| s.border_color(FRAME_HI))
        .when(now == Corrupted::Only, |d| d.border_color(CORRUPT).text_color(CORRUPT).bg(Rgba { a: 0.14, ..CORRUPT }))
        .child(div().when(now == Corrupted::Hide, |d| d.opacity(0.45)).child(orb)).children(word)
        .tooltip(tip(title)).on_click(move |_, w, cx| set(next, w, cx)).into_any_element()
}
/// As high as it needs, and scrolled where there is no room for it.
fn as_high(h: Pixels, d: impl IntoElement) -> AnyElement { div().flex().flex_col().flex_shrink(1.).min_h_0().h(h).child(d).into_any_element() }

impl MarketWindow {
    pub fn new(at: At, feature: Handle<Market>, saved: Handle<Recorder>, w: &mut Window, cx: &mut Context<Self>) -> MarketWindow {
        follow(&feature, cx);
        follow(&saved, cx);
        want_patches(cx);
        let find = cx.new(|cx| Field::new("Search Every Price", w, cx));
        let filter = cx.new(|cx| Field::new("Filter Prices", w, cx));
        let _heard = [cx.subscribe(&find, |this, _, e: &FieldEvent, cx| if matches!(e, FieldEvent::Changed) { this.typed(cx) }), cx.subscribe(&filter, |this, _, e: &FieldEvent, cx| if matches!(e, FieldEvent::Changed) { this.shelf.top(); cx.notify() })];
        MarketWindow {
            at, feature, saved, focus: cx.focus_handle(), find, filter, list: Table::new(), shelf: Table::new(), side: ScrollHandle::new(), editor: None,
            hits: Memo::default(), rows: Memo::default(), also: Memo::default(), range: ChartRange::Week, mouse: None, _heard,
        }
    }
    /// Of the game this window is for: the feature is a moment behind when that changes.
    pub(super) fn state(&self) -> Option<Arc<Shown>> { self.feature.state().filter(|s| s.poe2 == self.at.poe2) }
    fn typed(&mut self, cx: &mut Context<Self>) {
        self.list.top();
        self.feature.act(Do::Search(find::searches(self.find.read(cx).text())));
        cx.notify();
    }
    fn searching(&self, s: &Shown, cx: &App) -> bool { s.picks.tab != Tab::Prices && find::searches(self.find.read(cx).text()) }
    pub(super) fn look_for(&mut self, text: &str, cx: &mut Context<Self>) { self.find.update(cx, |f, cx| f.set(text.to_string(), cx)); self.typed(cx) }
    /// To another tab, from its top.
    fn turn(&mut self, to: Tab, cx: &mut Context<Self>) {
        self.list.top();
        (self.editor, self.mouse) = (None, None);
        // Its words were for that visit.
        self.filter.update(cx, |f, cx| f.set("", cx));
        self.feature.act(Do::Tab(to));
        cx.notify();
    }
    /// Asks for another list, from its top.
    fn ask<T: 'static>(&self, make: impl Fn(T) -> Do + 'static) -> On<T> { let (f, table) = (self.feature.clone(), self.list.clone()); on(move |v, _: &mut Window, _: &mut App| { table.top(); f.act(make(v)) }) }
    fn button(&self, id: &'static str, sign: char, words: impl Into<SharedString>, what: Do) -> gpui::Stateful<Div> { let f = self.feature.clone(); button(id).child(icon(sign, XS)).child(words.into()).on_click(move |_, _, _| f.act(what.clone())) }

    // ---- shared by the tabs ----

    pub(super) fn orb_art(&self) -> AnyElement { item_picture(if self.at.poe2 { "/images/poe2/divine.png" } else { "/images/divine.png" }, 28.) }
    pub(super) fn no_league(&self) -> AnyElement { div().placed("no-league").flex_none().child(empty_with(Some(self.orb_art()), "No league picked", vec![self.button("pick-league", '\u{f013}', "Pick a League", Do::Settings("Game & League", "League")).into_any_element()])).into_any_element() }
    pub(super) fn no_prices(&self, words: &'static str, again: &'static str) -> AnyElement { div().placed("no-prices").flex_none().child(empty_with(Some(self.orb_art()), words, vec![self.button("again", '\u{f01e}', again, Do::Again).into_any_element()])).into_any_element() }
    /// While there are no prices: they're on their way, or they aren't.
    fn waiting(&self, s: &Shown, rows: usize) -> AnyElement { if s.late { self.no_prices("No poe.ninja prices yet", "Try Again") } else { skeleton("load", rows).into_any_element() } }

    // ---- what is watched ----

    fn watch(&mut self, of: ItemId, cx: &mut Context<Self>) {
        let was = self.state().is_some_and(|s| is_watched(&s, &of));
        let name = of.1.clone();
        self.feature.act(Do::Watch(of.clone()));
        if !was { return }
        let f = self.feature.clone();
        let undo = on(move |(), _: &mut Window, _: &mut App| if let Some(n) = f.state().and_then(|s| s.stopped.iter().rev().find(|x| x.of == of).map(|x| x.n)) { f.act(Do::Undo(n)) });
        cx.emit(Say::Note(format!("Stopped watching {name}").into(), Some(undo)));
    }
    /// The alerts of an item, open or shut.
    fn edit(&mut self, of: ItemId, w: &mut Window, cx: &mut Context<Self>) {
        let make = |side: Side, w: &mut Window, cx: &mut Context<Self>| {
            let field = cx.new(|cx| Field::number("off", w, cx).steps(woke_ui::steps::Steps::price()));
            let heard = cx.subscribe(&field, move |this, _, e: &FieldEvent, cx| if matches!(e, FieldEvent::Submit | FieldEvent::Blur | FieldEvent::Rest) { this.keep(side, cx) });
            ((side, field), heard)
        };
        let ((above, a), (below, b)) = (make(Side::Above, w, cx), make(Side::Below, w, cx));
        self.editor = Some(Editor { of, sides: [above, below], _heard: [a, b] });
        self.as_saved(None, cx);
        cx.notify();
    }
    fn alert_of(&self, side: Side) -> Option<Option<f64>> {
        let (s, of) = (self.state()?, &self.editor.as_ref()?.of);
        Some(s.watched.iter().find(|r| same(r, of))?.watched.shown(side, &s.rates))
    }
    /// The boxes read as what is saved, but for the one that is typed in.
    fn as_saved(&self, w: Option<&Window>, cx: &mut Context<Self>) {
        for (side, field) in self.editor.iter().flat_map(|e| &e.sides) {
            let Some(now) = self.alert_of(*side) else { continue };
            if w.is_some_and(|w| field.read(cx).is_focused(w)) || field.read(cx).is_stepping() || field.read(cx).value() == now && (now.is_some() || field.read(cx).text().is_empty()) { continue }
            field.update(cx, |f, cx| f.set_value(now, cx));
        }
    }
    /// What was typed, when it isn't what is there: setting it anew would tell of the alert again.
    fn keep(&mut self, side: Side, cx: &mut Context<Self>) {
        let Some((of, field)) = self.editor.as_ref().and_then(|e| Some((e.of.clone(), e.sides.iter().find(|s| s.0 == side)?.1.clone()))) else { return };
        let typed = field.read(cx).value().filter(|n| *n > 0.);
        if self.alert_of(side).is_some_and(|now| now != typed) { self.feature.act(Do::Alert(of, side, typed)) }
        cx.notify();
    }

    // ---- the lists ----

    fn hits(&mut self, s: &Shown, cx: &App) -> Rc<Vec<Found>> {
        let Some(now) = &s.now else { return Rc::default() };
        self.hits.get((Same(now.list.clone()), self.find.read(cx).text().trim().to_string(), s.picks.corrupted), |k| find::find(&k.0.0, &k.1, k.2))
    }
    fn entries(&mut self, s: &Shown, w: &Window, cx: &App) -> Vec<Entry_> {
        if self.searching(s, cx) {
            let then = s.then.as_deref();
            let measure = then.map(|t| Measure::new(&s.rates, t));
            return self.hits(s, cx).iter().flat_map(|f| {
                let sub = f.variants.len() > 1;
                sub.then(|| Entry_::Group(f.kind.clone(), f.name.clone(), f.variants.iter().map(|i| i.chaos).collect())).into_iter().chain(f.variants.iter().map(|i| {
                    let was = then.and_then(|t| t.price(i.key())).filter(|c| *c > 0.);
                    Entry_::Price { change: was.zip(measure.as_ref()).map(|(was, m)| m.change_of(&i.kind, &i.name, i.chaos, was)), then: was, item: i.clone(), sub }
                })).collect::<Vec<_>>()
            }).collect();
        }
        match s.picks.tab {
            Tab::Movers => s.movers.iter().map(|m| Entry_::Price { item: m.item.clone(), then: Some(m.then), change: Some(m.change), sub: false }).collect(),
            Tab::Watchlist => s.watched.iter().flat_map(|r| {
                let open = self.editor.as_ref().is_some_and(|e| same(r, &e.of));
                std::iter::once(Entry_::Watched(r.clone(), alerts_high(r, &s.rates, w))).chain(open.then_some(Entry_::Editor))
            }).collect(),
            _ => vec![],
        }
    }
    fn picked(&mut self, w: &Window, cx: &App) -> Option<ItemId> {
        let (s, key_) = (self.state()?, self.list.picked_key()?);
        match self.entries(&s, w, cx).into_iter().find(|e| e.key() == key_)? { Entry_::Price { item, .. } => Some(id_of(&item)), Entry_::Watched(r, _) => Some(key(&r)), _ => None }
    }
    /// The lines under an item's own: made when the menu opens.
    fn more(&self, of: ItemId, cx: &mut Context<Self>) -> impl Fn() -> Vec<Entry> + use<> {
        let (f, me) = (self.feature.clone(), cx.weak_entity());
        move || {
            let (alert, only) = ((me.clone(), of.clone()), (me.clone(), of.clone()));
            let alert = entry("Set Price Alert…", on(move |(), w: &mut Window, cx: &mut App| { let _ = alert.0.update(cx, |this, cx| { this.look_for("", cx); this.turn(Tab::Watchlist, cx); this.edit(alert.1.clone(), w, cx) }); })).sign('\u{f0f3}');
            let only = entry("Show Only This Category", on(move |(), _: &mut Window, cx: &mut App| { let _ = only.0.update(cx, |this, cx| { this.look_for("", cx); this.turn(Tab::Movers, cx); this.feature.act(Do::Kind(Some(only.1.0.clone()))) }); })).sign('\u{f0b0}');
            f.state().is_some_and(|s| is_watched(&s, &of)).then(|| alert.into()).into_iter().chain([only.into()]).collect()
        }
    }
    fn table(&mut self, s: &Arc<Shown>, all: Vec<Entry_>, w: &mut Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let watching = s.picks.tab == Tab::Watchlist && !self.searching(s, cx);
        let cols: Vec<Col> = if watching {
            vec![Col::new("star", "").wide(22.).plain(), Col::new("name", "").plain(), Col::new("alerts", "").wide(ALERTS).plain(), Col::new("line", "").wide(64.).plain(), Col::new("now", "").wide(72.).right().plain(), Col::new("change", "").wide(52.).right().plain()]
        } else {
            vec![Col::new("star", "").wide(22.).plain(), Col::new("name", "Item").plain(), Col::new("then", "Then").wide(64.).plain(), Col::new("now", "Now").wide(72.).right().plain(), Col::new("change", "%").wide(52.).right().plain()]
        };
        let highs: Rc<Vec<Pixels>> = Rc::new(all.iter().map(|e| match e { Entry_::Watched(_, high) => one_line().max(woke_ui::look::tall(*high)), Entry_::Editor => woke_ui::look::tall(34.), _ => one_line() }).collect());
        let skip: Vec<bool> = all.iter().map(|e| matches!(e, Entry_::Group(..) | Entry_::Editor)).collect();
        let sum = highs.iter().fold(px(0.), |a, b| a + *b);
        let (count, all) = (all.len(), Rc::new(all));
        let keys = all.clone();
        let more: Vec<_> = all.iter().map(|e| match e { Entry_::Price { item, .. } => Some(id_of(item)), Entry_::Watched(r, _) => Some(key(r)), _ => None }.map(|of| Rc::new(self.more(of, cx)))).collect();
        let editor = self.editor.as_ref().map(|e| e.sides.clone());
        let (s, me, popups) = (s.clone(), cx.weak_entity(), self.at.popups.clone());
        let rows = Rows::new(count, move |l, w, cx| {
            let star = |of: ItemId, lit: bool, words: &'static str, key: &'static str| {
                let me = me.clone();
                div().placed("star").flex_none().size(px(20.)).flex().items_center().justify_center().rounded(px(2.)).cursor_pointer().reach().text_color(if lit { GOLD } else { DIM }).hover(|s| s.text_color(FG).bg(PANEL_2))
                    .child(if lit { icon('\u{f005}', XS) } else { outline_icon('\u{f005}', XS) }).tooltip(tip_acts(words, vec![], Some(key.into())))
                    .on_click(move |_, _, cx| { cx.stop_propagation(); let _ = me.update(cx, |this, cx| this.watch(of.clone(), cx)); }).into_any_element()
            };
            let menu = |i: usize| { let m = more[i].clone(); move || m.as_ref().map_or(vec![], |m| m()) };
            match &all[l.i] {
                Entry_::Group(kind, name, prices) => names(l.cells([div().into_any_element(), with_art(kind, name, "").into_any_element()]), named_of(kind, name, "").prices(prices.iter().copied()), &popups, Vec::new).into_any_element(),
                Entry_::Price { item: i, then, change, sub } => {
                    let of = id_of(i);
                    let lit = is_watched(&s, &of);
                    // A price of then at the exalt of then, so both agree with the change.
                    let old = Rates { exalt: s.then.as_ref().and_then(|t| t.exalt).or(s.rates.exalt), ..s.rates };
                    let name = if *sub { line(i.variant.to_string(), FG).into_any_element() } else { with_art(&i.kind, &i.name, &i.variant).into_any_element() };
                    names(l.cells([
                        star(of, lit, if lit { "Remove from Watchlist" } else { "Add to Watchlist" }, "W"), name,
                        price_as("then", then.map(|t| in_row(&old, &i.name, t, i.chaos)), None, s.poe2).text_color(DIM).into_any_element(),
                        price_as("now", Some(in_row(&s.rates, &i.name, i.chaos, i.chaos)), thin_mark(i.gaps, i.vol, s.poe2).map(|t| t.text()), s.poe2).into_any_element(),
                        delta(*change).into_any_element(),
                    ]), named_of(&i.kind, &i.name, &i.variant), &popups, menu(l.i)).into_any_element()
                }
                Entry_::Watched(r, _) => {
                    let x = &r.watched;
                    let live = s.now.as_ref().and_then(|n| n.list.find(x.key()));
                    let shut = { let (me, of) = (me.clone(), key(r)); move |_: &gpui::ClickEvent, w: &mut Window, cx: &mut App| { cx.stop_propagation(); let _ = me.update(cx, |this, cx| if this.editor.as_ref().is_some_and(|e| e.of == of) { this.editor = None; cx.notify() } else { this.edit(of.clone(), w, cx) }); } };
                    names(l.cells([
                        star(key(r), true, "Remove from Watchlist", "Del"), with_art(&x.kind, &x.name, &x.variant).into_any_element(),
                        alert_chips(r, &s).folds(matches!(all.get(l.i + 1), Some(Entry_::Editor))).on_click(shut).into_any_element(),
                        div().w_full().h(px(20.)).children(spark(r, &s)).into_any_element(),
                        price_as("now", r.now.map(|c| s.rates.format(c, Show::Auto, x.name == "Exalted Orb")), live.and_then(|i| thin_mark(i.gaps, i.vol, s.poe2)).map(|t| t.text()), s.poe2).into_any_element(),
                        div().placed("change").child(delta(r.line.as_ref().and_then(|l| l.change))).tooltip(tip("Change over 24h")).into_any_element(),
                    ]), named_of(&x.kind, &x.name, &x.variant), &popups, menu(l.i)).into_any_element()
                }
                Entry_::Editor => edit_row(l, &s, editor.as_ref(), w, cx),
            }
        }).tall(move |i| highs[i]).skip(move |i| skip[i]).key(move |i| keys[i].key());
        let body = as_high(sum, self.list.rows("list", &cols, rows, w, cx));
        if watching { vec![body] } else { vec![self.list.heads(&cols, Sort { by: "", down: true }, on(|_, _: &mut Window, _: &mut App| ())).into_any_element(), body] }
    }
    fn found(&mut self, s: &Arc<Shown>, w: &mut Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        if s.now.is_none() { return vec![self.waiting(s, 8)] }
        let all = self.entries(s, w, cx);
        if !all.is_empty() { return self.table(s, all, w, cx) }
        let me = cx.weak_entity();
        let clear = on(move |(), _: &mut Window, cx: &mut App| { let _ = me.update(cx, |this, cx| this.look_for("", cx)); });
        let more = format!("{}Rares, bases, flasks and cluster jewels have no saved price.", if s.picks.corrupted == Corrupted::Any { "" } else { "The corrupted filter is on. " });
        vec![div().placed("no-match").flex_none().child(no_match(self.find.read(cx).text(), Some(&more), clear)).into_any_element()]
    }
    fn movers(&mut self, s: &Arc<Shown>, w: &mut Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        if s.now.is_none() { return vec![self.waiting(s, 8)] }
        let period = s.picks.period.id();
        match s.why {
            Some(Why::History) => vec![div().placed("no-history").flex_none().child(empty_with(Some(self.orb_art()), format!("Not enough history for {period}"), (s.picks.period != Period::D7).then(|| self.button("week", '\u{f201}', "Show 7d", Do::Period(Period::D7)).into_any_element()).into_iter().collect()))
                .tooltip(tip(format!("Not enough history yet for {period}. Keep the app running and check back later."))).into_any_element()],
            Some(Why::Filters) => {
                let clear = s.picks.filtered().then(|| self.button("clear-filters", '\u{f00d}', "Clear Filters", Do::ClearFilters).into_any_element());
                let least = (s.picks.least > LEAST).then(|| self.button("least", '\u{f013}', "Min Price", Do::Settings("market", "Lowest price in Movers")).tooltip(tip("The lowest price Movers shows is set in Settings")).into_any_element());
                vec![div().placed("no-movers").flex_none().child(empty_with(Some(big_sign('\u{f0b0}')), "No items match these filters", clear.into_iter().chain(least).collect())).into_any_element()]
            }
            None => { let all = self.entries(s, w, cx); self.table(s, all, w, cx) }
        }
    }
    fn watchlist(&mut self, s: &Arc<Shown>, w: &mut Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        if s.watched.is_empty() {
            let how = div().flex().items_center().justify_center().gap(px(4.)).body(XS).text_color(FAINT).child(outline_icon('\u{f005}', XS)).child("or").child(keys("W")).child("on a row");
            let me = cx.weak_entity();
            let open = button("open-movers").child(icon('\u{f201}', XS)).child("Open Movers").on_click(move |_, _, cx| { let _ = me.update(cx, |this, cx| this.turn(Tab::Movers, cx)); });
            return vec![div().placed("no-watch").flex().flex_none().flex_col().child(empty_with(Some(outline_icon('\u{f005}', px(18.)).text_color(FAINT).into_any_element()), "Nothing watched yet", vec![div().flex().flex_col().items_center().gap(px(8.)).child(how).child(open).into_any_element()]))
                .tooltip(tip("Star items in Movers, press W on a row, or search above to watch them.")).into_any_element()]
        }
        if s.now.is_none() { return vec![self.waiting(s, s.watched.len().min(8))] }
        self.as_saved(Some(w), cx);
        let all = self.entries(s, w, cx);
        self.table(s, all, w, cx)
    }

    // ---- over the lists ----

    fn toolbar(&self, s: &Shown, searching: bool, w: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let p = &s.picks;
        let mut d = div().flex().flex_none().flex_wrap().items_center().gap(px(6.)).p(px(8.)).child(div().placed("find").w_full().flex_none().child(search(&self.find, 0., w, cx)));
        if p.tab == Tab::Movers || searching {
            d = d.child(segmented("period", p.period, &Period::ALL.map(|x| (x, x.id(), None, ACCENT)), self.ask(Do::Period)).min_h(woke_ui::look::row_height()));
            if !searching {
                let mut kinds: Vec<Arc<str>> = s.now.iter().flat_map(|n| n.list.items.iter().map(|i| i.kind.clone())).collect::<std::collections::BTreeSet<_>>().into_iter().collect();
                // One the prices don't have now is still what is picked.
                if let Some(k) = &p.kind && !kinds.iter().any(|x| **x == **k) { kinds.push(k.as_str().into()) }
                let all = std::iter::once((None, "All Categories".into())).chain(kinds.iter().map(|k| (Some(k.to_string()), k.to_string().into()))).collect();
                d = d.child(choose("category", &p.kind, all, &self.at.popups, self.ask(Do::Kind)).max_w(px(176.)));
            }
            d = d.child(corrupted_button("corrupted", p.corrupted, s.poe2, self.ask(Do::Corrupted)));
            if !searching {
                let (set, thin) = (self.ask(Do::Thin), p.thin);
                d = d.child(chip_button("skip-thin", !thin).min_h(woke_ui::look::row_height()).child(icon('\u{f06a}', XS)).child("Skip Low Confidence").tooltip(tip(skip_thin_title(s.poe2))).on_click(move |_, w, cx| set(!thin, w, cx)));
            }
        }
        d.into_any_element()
    }
    fn meta(&mut self, s: &Shown, searching: bool, cx: &mut Context<Self>) -> Option<AnyElement> {
        s.now.as_ref()?;
        let d = || div().flex().flex_none().items_center().gap(px(6.)).px(px(PAD)).pb(px(6.)).num(SM).text_color(DIM);
        if searching {
            let hits = self.hits(s, cx);
            let n: usize = hits.iter().map(|f| f.variants.len()).sum();
            let first = if hits.len() >= find::MOST { format!(", first {} items only", find::MOST) } else { String::new() };
            return Some(d().child(format!("{n} {} for \"{}\"{first}", if n == 1 { "price" } else { "prices" }, self.find.read(cx).text().trim())).child(info("search-how", "Category and the Settings filters don't apply to a search.")).into_any_element());
        }
        let by = s.divine_move.filter(|_| s.picks.tab == Tab::Movers)?;
        let says = if s.rates.pick == PriceUnit::Divine { "Moves below are measured in divines." } else { "Moves below include this divine swing. Show prices in Divines (right-click a price) to remove it." };
        Some(d().child(div().placed("divine-move").child(format!("divine {}{}% over {}", if by >= 0. { "+" } else { "" }, js::to_fixed(by * 100., 1), s.picks.period.id())).tooltip(tip(says))).into_any_element())
    }
}
pub(super) fn key(r: &Row) -> ItemId { let k = r.watched.key(); (k.0.into(), k.1.into(), k.2.into()) }
fn same(r: &Row, of: &ItemId) -> bool { r.watched.key() == (&of.0, &of.1, &of.2) }
fn is_watched(s: &Shown, of: &ItemId) -> bool { s.watched.iter().any(|r| same(r, of)) }

/// Each alert that is set, or a dim bell.
fn sides(r: &Row, rates: &Rates) -> Vec<(Side, String)> { [Side::Above, Side::Below].into_iter().filter_map(|s| Some((s, typed::text(r.watched.shown(s, rates)?)))).collect() }
fn alert_chips(r: &Row, s: &Shown) -> gpui::Stateful<Div> {
    let set = sides(r, &s.rates);
    let coin = coin_file(alerts::unit(&r.watched.name, &s.rates).label, s.poe2);
    let one = |(side, text): (Side, String)| {
        let hit = r.watched.past == Some(side);
        let ink = if !hit { GOLD } else if side == Side::Above { UP } else { DOWN };
        chip(false).gap(px(2.)).px(px(5.)).text_color(ink).border_color(Rgba { a: if hit { 0.55 } else { 0.4 }, ..ink }).children(word(|| format!("{} {text}", side.sign()))).child(side.sign()).child(div().num(MD).child(text)).child(picture(coin, 14.))
    };
    div().placed("alerts").flex().flex_wrap().items_center().gap(px(2.)).w_full().min_h(px(18.)).cursor_pointer().reach()
        .when(set.is_empty(), |d| d.child(icon('\u{f0f3}', XS).px(px(4.)).text_color(FAINT))).children(set.into_iter().map(one)).tooltip(tip(r.watched.title(&s.rates)))
}
/// Two alerts that don't fit beside each other stand one over the other.
fn alerts_high(r: &Row, rates: &Rates, w: &Window) -> f32 {
    let set = sides(r, rates);
    let wide: f32 = set.iter().map(|(_, t)| text_width(t, NUM, f32::from(MD), w) + 40.).sum();
    if set.len() > 1 && wide > ALERTS { 42. } else { 0. }
}
/// Its price over the last days, with the game's patches and its alerts on it.
fn spark(r: &Row, s: &Shown) -> Option<AnyElement> {
    let l = r.line.as_ref()?;
    let moments = match l.times[..] { [from, .., to] => patches(s.poe2, from, to).into_iter().map(|m| Moment { at: m.at, tip: m.title, seen: false }).collect(), _ => vec![] };
    let levels = [Side::Above, Side::Below].into_iter().filter_map(|side| Some(Level { at: r.watched.level(side, &s.rates)?, tip: format!("Alert {}", r.watched.text(side, &s.rates)?).into() })).collect();
    Some(marked("line", Spark { values: l.values.clone(), times: l.times.clone(), moments, levels }))
}
fn edit_row(l: &Line, s: &Shown, sides: Option<&[(Side, Entity<Field>); 2]>, w: &mut Window, cx: &mut App) -> AnyElement {
    // Its item is the line over it.
    let unit = s.watched.iter().scan(0, |n, r| { *n += 1; Some((*n, r)) }).find(|(n, _)| *n == l.i).map_or("", |(_, r)| alerts::unit(&r.watched.name, &s.rates).suffix().trim());
    let one = |(side, field): &(Side, Entity<Field>)| {
        let (id, says) = if *side == Side::Above { ("above", "Alert when the price is at or above") } else { ("below", "Alert when the price is at or below") };
        div().flex().flex_none().items_center().gap(px(8.)).child(div().placed(SharedString::from(format!("{id}-sign"))).text_color(GOLD).child(side.sign()).tooltip(tip(says)))
            .child(well(field.read(cx).is_focused(w)).placed(id).flex().items_center().gap(px(4.)).w(woke_ui::look::wide(112.)).h(woke_ui::look::tall(24.)).px(px(6.)).child(div().flex_1().min_w_0().child(field.clone())).child(div().num(SM).text_color(FAINT).child(unit)))
    };
    div().placed("editor").size_full().flex().items_center().gap(px(8.)).pl(px(PAD + 8.) + woke_ui::look::wide(22.)).pr(px(PAD)).border_b_1().border_color(LINE_SOFT).num(MD).children(sides.into_iter().flatten().map(one)).into_any_element()
}

impl Body for MarketWindow {
    const KIND: &'static str = KIND;
    fn spec(poe2: bool) -> Spec { Spec { title: "Market", picture: Some(if poe2 { "/images/poe2/divine.png" } else { "/images/divine.png" }), width: 736., tall: Tall::Fits(0.8), least: (460., 260.) } }
    fn first(_: bool) -> Value { json!({ "wmTitle": "Market", "anchor": { "pos": "tl", "x": 10, "y": 12 }, "view": "prices", "period": "24h", "minChaos": 5, "typeFilter": "", "watchlist": [] }) }
    fn head(&mut self, _: &mut Window, cx: &mut Context<Self>) -> Head {
        let s = self.state();
        let keys = match s.as_ref().map(|s| (s.picks.tab, self.searching(s, cx))) {
            Some((Tab::Watchlist, false)) => vec![("Delete", "Stops watching the picked item"), ("Ctrl + C", "Copies its name")],
            Some((Tab::Movers, _) | (_, true)) => vec![("W", "Watches the picked item, or no longer"), ("Ctrl + C", "Copies its name")],
            Some((Tab::Prices, _)) => vec![("Shift + Left + Right", "Time window"), ("Enter", "The picked item's menu")],
            _ => vec![],
        };
        Head { updated: s.and_then(|s| Some((s.now.as_ref()?.at as i64, Age { fresh: 40, old: 180 }))), keys, ..Head::default() }
    }
    fn go(&mut self, to: &Value, _: &mut Window, cx: &mut Context<Self>) {
        match to["tab"].as_str() { Some("prices") => { self.look_for("", cx); self.turn(Tab::Prices, cx) } Some("map") => { self.look_for("", cx); self.turn(Tab::Map, cx) } _ => () }
        // From the search over the game: you asked for this item, so an old filter mustn't hide it.
        if let Some(text) = to["search"].as_str().or_else(|| to["tab"].as_str()?.strip_prefix("search:")) {
            if self.state().is_none_or(|s| s.picks.tab == Tab::Prices) { self.turn(Tab::Movers, cx) }
            self.feature.act(Do::Corrupted(Corrupted::Any));
            self.look_for(text, cx);
        }
    }
    fn shown(&mut self, seen: bool, cx: &mut Context<Self>) { self.feature.act(Do::Look(seen)); if seen { self.typed(cx) } }
    fn back_out(&mut self, w: &mut Window, cx: &mut Context<Self>) -> bool {
        if let Some((side, field)) = self.editor.as_ref().and_then(|e| e.sides.iter().find(|s| s.1.read(cx).is_focused(w)).cloned()) {
            // What was there comes back before the box is left: leaving it keeps what is in it.
            let now = self.alert_of(side).flatten();
            field.update(cx, |f, cx| f.set_value(now, cx));
            w.focus(&self.focus, cx);
            return true;
        }
        let Some(s) = self.state() else { return false };
        if self.editor.take().is_some_and(|e| s.picks.tab == Tab::Watchlist && is_watched(&s, &e.of)) { cx.notify(); return true }
        let open = s.picks.tab == Tab::Map && s.map.as_ref().is_some_and(|m| m.picked.is_some());
        if open { self.feature.act(Do::Pick(None)) }
        open
    }
    fn key(&mut self, e: &KeyDownEvent, w: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(s) = self.state() else { return false };
        if s.picks.tab == Tab::Prices { return self.shelf_key(&s, e, w, cx) }
        let (m, k) = (e.keystroke.modifiers, e.keystroke.key.as_str());
        if !typing(w) {
            let watching = s.picks.tab == Tab::Watchlist && !self.searching(&s, cx);
            let does = (!m.modified() && k == if watching { "delete" } else { "w" }, m.control && !m.alt && !m.shift && k == "c");
            if (does.0 || does.1) && let Some(of) = self.picked(w, cx) {
                if does.0 { self.watch(of, cx) } else { let says = if woke_ui::copy(&*of.1, cx) { format!("Copied \"{}\"", of.1) } else { woke_ui::NOT_COPIED.into() }; cx.emit(Say::Note(says.into(), None)) }
                return true;
            }
        }
        self.list.key(e, w, cx)
    }
    fn search_box(&self) -> Option<Entity<Field>> { Some(if self.state().is_some_and(|s| s.picks.tab == Tab::Prices) { self.filter.clone() } else { self.find.clone() }) }
}
impl Render for MarketWindow {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let root = div().flex().flex_col().flex_auto().min_h_0();
        let Some(s) = self.state() else { return root };
        let Picks { tab: now, .. } = s.picks;
        let searching = self.searching(&s, cx);
        let me = cx.weak_entity();
        let pick = on(move |to: Tab, _: &mut Window, cx: &mut App| { let _ = me.update(cx, |this, cx| this.turn(to, cx)); });
        let all = vec![tab(Tab::Prices, "Prices"), tab(Tab::Map, "Map"), tab(Tab::Movers, "Movers"), tab(Tab::Watchlist, "Watchlist").count(s.watched.len())];
        let failed = self.saved.state().and_then(|s| s.error.clone()).map(|e| banner(Tone::Error, format!("Could not save the latest prices ({e}). This shows the last saved prices and tries again at the next refresh."), vec![]));
        let root = root.children(failed).child(div().flex_none().px(px(8.)).pt(px(8.)).child(tabs("market-tabs", &now, all, woke_ui::look::art(s.poe2), pick, w, cx)));
        // These two take all the height there is.
        let filled = |parts: Vec<AnyElement>| div().flex().flex_col().flex_shrink(1.).min_h_0().h(px(4000.)).children(parts);
        if now == Tab::Prices { let parts = self.shelf(&s, w, cx); return root.child(page("market-tabs", filled(parts), w, cx)) }
        let root = root.child(self.toolbar(&s, searching, w, cx)).children(self.meta(&s, searching, cx));
        if now == Tab::Map && !searching { let parts = self.map(&s, w, cx); return root.child(page("market-tabs", filled(parts), w, cx)) }
        let parts = if s.league.is_empty() { vec![self.no_league()] } else if searching { self.found(&s, w, cx) } else if now == Tab::Movers { self.movers(&s, w, cx) } else { self.watchlist(&s, w, cx) };
        root.children(pages("market-tabs", parts, w, cx))
    }
}

// ---- its icon ----

/// In town and in your hideout, while something you watch is past one of your alerts.
pub struct MarketIcon(pub Handle<Market>);
impl MarketIcon { fn state(&self, w: &World) -> Option<Arc<Shown>> { self.0.state().filter(|s| s.poe2 == w.poe2()) } }
impl Tool for MarketIcon {
    fn id(&self) -> Id { "market" }
    fn look(&self, w: &World) -> Look {
        let s = self.state(w);
        let unseen = s.as_ref().map_or(0, |s| s.unseen);
        let menu = vec![Choice { disabled: unseen == 0, ..Choice::new("Mark Alerts as Seen", "fas fa-check-double", "seen") }];
        Look { wm_id: Some(w.window(KIND)), badge: (unseen > 0).then(|| unseen.to_string()), tone: IconTone::Down, wake: unseen as u32, card_width: 320., menu, ..Look::of(w.facts, self.id(), "Market", s.is_some_and(|s| s.home && s.past().next().is_some())) }
    }
    fn card(&self, w: &World, ink: &Ink) -> AnyElement {
        let Some(s) = self.state(w) else { return div().into_any_element() };
        let row = |r: &Row| {
            let x = &r.watched;
            let above = x.past == Some(Side::Above);
            names(div().placed(SharedString::from(format!("past-{}", x.name))), named_of(&x.kind, &x.name, &x.variant), ink.popups(), Vec::new).flex().items_center().justify_between().gap(ink.px(8.)).child(full_name(&x.kind, &x.name, &x.variant).text_color(FG).text_size(ink.px(13.)))
                .child(div().flex().flex_none().items_center().gap(ink.px(4.)).text_color(if above { UP } else { DOWN }).children(r.now.map(|c| window_price(&grouped(&s.rates.format(c, Show::Auto, x.name == "Exalted Orb")), 13. * ink.z, s.poe2))).children(x.past.and_then(|p| x.text(p, &s.rates))))
        };
        let divine = s.rates.divine.filter(|d| *d > 0.).map(|d| match s.rates.exalt.filter(|e| *e > 0.) { Some(e) => format!("Divine {} ex · poe.ninja", js::num(js::round(d / e))), None => format!("Divine {}c · poe.ninja", js::num(js::round(d))) });
        ink.col(2.).px(ink.px(PAD)).pt(ink.px(4.)).pb(ink.px(6.)).num(ink.px(13.)).children(s.past().map(row)).children(divine.map(|d| div().mt(ink.px(4.)).body(ink.px(11.)).text_color(FAINT).child(d))).into_any_element()
    }
    fn act(&mut self, act: &str, _: &str, _: &mut World) { if act == "seen" { self.0.act(Do::Seen) } }
    fn opened(&mut self, on: bool, _: &mut World) { if on { self.0.act(Do::Seen) } }
}
