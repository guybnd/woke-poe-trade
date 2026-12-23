//! Harvest swap: the marker and element pick on a mod's row, and the Flip tab.
//! Nothing here searches by itself: every search starts from a click.
use super::Panel;
use super::chips::{alpha, coined_or_none, signed, tone};
use gpui::{AnyElement, Bounds, Context, Div, PathBuilder, Pixels, Stateful, anchored, canvas, deferred, div, linear_color_stop, linear_gradient, point, prelude::*, px, relative};
use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::{Arc, Mutex, MutexGuard};
use woke_core::GameData;
use woke_core::parser::meta::ItemCategory;
use woke_net::client::Search;
use woke_net::prices::book::Query;
use woke_net::table::columns::ListedStats;
use woke_net::table::insight::{self, Worth};
use woke_net::trade::listing::Listing;
use woke_price::RowId;
use woke_price::StatFilter;
use woke_price::actions::menu::{Entry, MenuItem};
use woke_price::actions::Action;
use woke_price::swap::{self, Candidate, FamilyId, Mode};
use woke_ui::theme::*;
use woke_ui::widgets::{button, tip};

/// Two pages of ten: enough to see a few listings of each key.
const FETCH_IDS: usize = 20;
/// Fewer listings than this for a key say too little.
const MIN_LISTINGS: usize = 3;
const FRESH_MS: f64 = 15. * 60_000.;
const MAX_ANSWERS: usize = 200;

#[derive(Clone, Debug, PartialEq)]
struct KeyPrice { key: usize, listings: usize, chaos: Option<f64> }

enum State { Loading, Done, Failed }
struct Run {
    /// Tells a run's answer from a newer one's for the same mod.
    id: u64,
    mode: Mode,
    state: State,
    prices: Vec<KeyPrice>,
    /// The search as sent; none when priced from the check's own listings.
    asked: Option<String>,
    error: Option<String>,
    /// A key searched on its own, to fill in one with too few listings.
    refining: Option<usize>,
    /// The filters changed since.
    stale: bool,
}

struct Swappable { mod_: Candidate, /** For each target: what one swap takes, and its price. */ costs: Vec<(usize, String, Option<f64>)>, cheap: bool }
impl Swappable {
    fn cost(&self, key: usize) -> Option<f64> { self.costs.iter().find(|c| c.0 == key)?.2 }
}

#[derive(Clone, Copy, PartialEq)]
enum Pop { Marker, Element }

#[derive(Default)]
pub(crate) struct Swaps {
    preset: &'static str,
    list: Vec<Swappable>,
    runs: HashMap<RowId, Run>,
    flip: bool,
    last: u64,
    open: Option<(RowId, Pop)>,
    spots: HashMap<(RowId, bool), Rc<Cell<Bounds<Pixels>>>>,
    /// What each picked row was searched as, with its min.
    searched: HashMap<RowId, (Mode, Option<f64>)>,
}
impl Swaps {
    fn of(&self, row: RowId) -> Option<&Swappable> { self.list.iter().find(|s| s.mod_.row == row) }
}

// ---- searching ----

fn lock<T>(m: &'static Mutex<T>) -> MutexGuard<'static, T> { m.lock().unwrap_or_else(|e| e.into_inner()) }
/// Answers by request, so the same item again costs no search.
static ANSWERS: Mutex<Vec<(String, f64, Vec<KeyPrice>)>> = Mutex::new(vec![]);
/// One search at a time.
static LANE: Mutex<()> = Mutex::new(());

fn kept(key: &str, now: f64) -> Option<Vec<KeyPrice>> {
    let mut all = lock(&ANSWERS);
    all.retain(|a| now - a.1 <= FRESH_MS);
    all.iter().find(|a| a.0 == key).map(|a| a.2.clone())
}
fn keep(key: String, now: f64, prices: Vec<KeyPrice>) {
    let mut all = lock(&ANSWERS);
    all.retain(|a| a.0 != key);
    all.push((key, now, prices));
    let over = all.len().saturating_sub(MAX_ANSWERS);
    all.drain(..over);
}

/// What tells a listing's key.
struct Reader { data: Arc<GameData>, category: Option<ItemCategory>, worth: Worth, now: f64 }
impl Reader {
    /// Groups listings by the key their mod has and prices each group as the check does.
    fn prices(&self, listings: &[Listing], plain: &[(usize, String)], min: Option<f64>) -> Vec<KeyPrice> {
        let mut groups: Vec<Vec<Listing>> = plain.iter().map(|_| vec![]).collect();
        for l in listings {
            let stats = ListedStats::read(&self.data, &l.listed_item, self.category.as_ref());
            // The plain mod at the searched roll or better. Fits several: no telling which was paid for.
            let fits: Vec<usize> = (0..plain.len()).filter(|i| stats.explicits().any(|(r, v)| r == plain[*i].1 && min.is_none_or(|m| v >= m))).collect();
            if let [one] = fits[..] { groups[one].push(l.clone()) }
        }
        plain.iter().zip(groups).map(|((key, _), g)| KeyPrice {
            key: *key, listings: g.len(),
            chaos: if g.len() < MIN_LISTINGS { None } else { insight::build(&g, |_| 1, &self.worth, self.now).range.map(|r| r.fair) },
        }).collect()
    }
}

impl Panel {
    /// The rows or the filters changed: which mods a swap can change, and which answers are old.
    pub(crate) fn find_swaps(&mut self) {
        if self.presets.active != self.swaps.preset {
            // Old swap prices don't belong to another preset.
            self.swaps = Swaps { preset: self.presets.active, ..Swaps::default() };
        }
        let found = if self.by_exchange() { vec![] } else { swap::detect(&self.item, self.stats(), &self.kit.swap) };
        let book = self.market.as_ref().map(|m| m.prices.book());
        let price = |name: &str| book.as_ref()?.find(&Query::item(name)).map(|f| f.row.chaos);
        self.swaps.list = found.into_iter().map(|mod_| {
            let costs: Vec<_> = mod_.targets.iter().map(|to| { let c = mod_.family.cost(mod_.from, *to); (*to, swap::cost_text(&c), swap::chaos(&c, price)) }).collect();
            // An unknown cost counts as cheap.
            let least = costs.iter().map(|c| c.2).collect::<Option<Vec<f64>>>().map(|c| c.into_iter().fold(f64::INFINITY, f64::min));
            Swappable { cheap: least.is_none_or(|c| c <= self.kit.swap.limit()), mod_, costs }
        }).collect();
        for s in &self.swaps.list { for marker in [true, false] { self.swaps.spots.entry((s.mod_.row, marker)).or_default(); } }
        let old: Vec<RowId> = self.swaps.runs.iter().filter(|(row, r)| r.asked.is_some() && self.swap_key(**row, r.mode) != r.asked).map(|(row, _)| *row).collect();
        for (row, r) in &mut self.swaps.runs { r.stale = old.contains(row) }
    }
    fn swap_key(&self, row: RowId, mode: Mode) -> Option<String> { Some(self.swap_body(row, mode)?.to_string()) }
    fn swap_body(&self, row: RowId, mode: Mode) -> Option<serde_json::Value> {
        let p = self.preset();
        self.swaps.of(row)?.mod_.body(&self.data, &p.filters, &p.stats, mode)
    }
    fn reader(&self) -> Option<Reader> {
        let market = self.market.as_ref()?;
        let worth = Worth::from_book(&market.prices.book(), self.kit.unit(), &self.preset().filters.trade.league);
        Some(Reader { data: self.data.clone(), category: self.item.category.clone(), worth, now: market.client.now() })
    }

    /// One search for a mod as `mode`, answered from the last 15 minutes when it can be.
    fn ask_swap(&self, row: RowId, mode: Mode, cx: &mut Context<Self>, then: impl FnOnce(&mut Panel, Result<Vec<KeyPrice>, String>, &mut Context<Self>) + 'static) -> Option<String> {
        let (body, reader, market) = (self.swap_body(row, mode)?, self.reader()?, self.market.clone()?);
        let cand = &self.swaps.of(row)?.mod_;
        let plain: Vec<(usize, String)> = cand.keys(mode).into_iter().map(|k| (k, cand.plain_stat(k))).collect();
        let (min, league, asked) = (cand.lowest(self.row(row)?), self.preset().filters.trade.league.clone(), body.to_string());
        // Without a divine's price its listings don't count: not the same answer.
        let key = format!("{league}|{}|{asked}", if reader.worth.rates.divine.is_some() { "d" } else { "" });
        market.prices.want();
        let done = cx.background_spawn(async move {
            if let Some(p) = kept(&key, reader.now) { return Ok(p) }
            let _turn = lock(&LANE);
            if let Some(p) = kept(&key, market.client.now()) { return Ok(p) }
            let found = market.client.search(Search { body, league, fresh: false, as_is: true }).wait()?;
            let mut listings = vec![];
            for ids in found.result[..found.result.len().min(FETCH_IDS)].chunks(10) { listings.extend(market.client.fetch(found.id.clone(), ids.to_vec(), false).wait()?) }
            let prices = reader.prices(&listings, &plain, min);
            keep(key, market.client.now(), prices.clone());
            Ok(prices)
        });
        cx.spawn(async move |this, cx| { let answer = done.await; let _ = this.update(cx, |this, cx| { then(this, answer, cx); cx.notify() }); }).detach();
        Some(asked)
    }

    /// Prices a mod's swaps and shows the Flip tab. `rest`: the mods to check after it.
    pub(crate) fn run_swap(&mut self, row: RowId, mode: Mode, rest: Vec<RowId>, cx: &mut Context<Self>) {
        self.swaps.flip = true;
        self.swaps.open = None;
        cx.notify();
        if self.swaps.runs.get(&row).is_some_and(|r| r.mode == mode && match r.state { State::Loading => true, State::Done => !r.stale, State::Failed => false }) {
            return self.run_rest(rest, cx);
        }
        self.swaps.last += 1;
        let id = self.swaps.last;
        let asked = self.ask_swap(row, mode, cx, move |this, answer, cx| {
            let Some(r) = this.swaps.runs.get_mut(&row).filter(|r| r.id == id) else { return };
            match answer {
                Ok(prices) => { (r.state, r.prices) = (State::Done, prices); this.find_swaps(); this.run_rest(rest, cx) }
                // A lockout stops the rest.
                Err(e) => (r.state, r.error) = (State::Failed, Some(e)),
            }
        });
        if asked.is_none() { return }
        self.swaps.runs.insert(row, Run { id, mode, state: State::Loading, prices: vec![], asked, error: None, refining: None, stale: false });
    }
    fn run_rest(&mut self, mut rest: Vec<RowId>, cx: &mut Context<Self>) {
        if rest.is_empty() { return }
        let next = rest.remove(0);
        self.run_swap(next, Mode::Any, rest, cx);
    }
    fn run_all_swaps(&mut self, cx: &mut Context<Self>) {
        let rows = self.swaps.list.iter().map(|s| s.mod_.row).collect();
        self.run_rest(rows, cx);
    }
    /// Searches one key alone and puts its price into the mod's result.
    fn refine_swap(&mut self, row: RowId, key: usize, cx: &mut Context<Self>) {
        let Some(id) = self.swaps.runs.get(&row).filter(|r| matches!(r.state, State::Done) && r.refining.is_none()).map(|r| r.id) else { return };
        let asked = self.ask_swap(row, Mode::Key(key), cx, move |this, answer, _| {
            let Some(r) = this.swaps.runs.get_mut(&row).filter(|r| r.id == id) else { return };
            r.refining = None;
            match answer {
                Ok(one) => for p in &mut r.prices { if let Some(n) = one.iter().find(|n| n.key == p.key) { *p = n.clone() } },
                Err(e) => r.error = Some(e),
            }
        });
        if asked.is_some() && let Some(r) = self.swaps.runs.get_mut(&row) { r.refining = Some(key) }
        cx.notify();
    }

    /// Makes the row search as `mode`; none puts the item's own back. Doesn't search.
    pub(crate) fn pick_element(&mut self, row: RowId, mode: Option<Mode>, cx: &mut Context<Self>) {
        self.swaps.open = None;
        let (data, Some(cand)) = (self.data.clone(), self.swaps.of(row).map(|s| s.mod_.clone())) else { return };
        if self.row_mut(row).is_some_and(|f| cand.pick(&data, f, mode)) { self.swaps.runs.remove(&row); }
        self.changed(cx);
    }
    /// A search goes out: remembers which picks it searches.
    pub(crate) fn note_picks(&mut self) {
        self.swaps.searched = self.swaps.list.iter().filter_map(|s| { let f = self.row(s.mod_.row)?; Some((s.mod_.row, (s.mod_.picked(f)?, f.roll.as_ref().and_then(|r| r.min)))) }).collect();
    }
    /// The check's own listings price the rows they were searched with a pick for.
    pub(crate) fn price_picks(&mut self, listings: &[Listing]) {
        if self.swaps.searched.is_empty() || listings.is_empty() { return }
        let Some(reader) = self.reader() else { return };
        for s in &self.swaps.list {
            let row = s.mod_.row;
            let Some((mode, min)) = self.swaps.searched.get(&row).copied() else { continue };
            if self.row(row).and_then(|f| s.mod_.picked(f)) != Some(mode) { continue }
            let was = self.swaps.runs.get(&row);
            // Its own search is on its way: leave it be.
            if was.is_some_and(|r| r.asked.is_some() && (matches!(r.state, State::Loading) || r.refining.is_some())) { continue }
            let plain: Vec<_> = s.mod_.keys(mode).into_iter().map(|k| (k, s.mod_.plain_stat(k))).collect();
            let prices = reader.prices(listings, &plain, min);
            self.swaps.last += 1;
            let id = was.filter(|r| r.asked.is_none()).map_or(self.swaps.last, |r| r.id);
            self.swaps.runs.insert(row, Run { id, mode, state: State::Done, prices, asked: None, error: None, refining: None, stale: false });
        }
    }

    // ---- the row's controls ----

    /// The element pick and the swap icon at a ticked row's right.
    pub(crate) fn swap_controls(&self, f: &StatFilter, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Some(s) = self.swaps.of(f.id) else { return vec![] };
        let (id, cand) = (f.id, &s.mod_);
        let spot = |marker: bool| { let at = self.swaps.spots.get(&(id, marker)).cloned().unwrap_or_default(); canvas(move |b, _, _| at.set(b), |_, _, _, _| ()).absolute().size_full() };
        let toggle = |pop: Pop| cx.listener(move |this: &mut Panel, _: &gpui::ClickEvent, _, cx| {
            cx.stop_propagation();
            this.swaps.open = if this.swaps.open == Some((id, pop)) { None } else { Some((id, pop)) };
            cx.notify();
        });
        let mut out = vec![];
        if !f.is_kind(woke_core::parser::modifiers::ModifierType::Pseudo) {
            let mode = cand.picked(f);
            let word = match mode { None => cand.word(cand.from), Some(Mode::Any) => "Any", Some(Mode::Key(k)) => cand.word(k) };
            out.push(div().id(("element", id.0 as usize)).relative().flex_none().h(px(18.)).px(px(5.)).flex().items_center().label(SM).line_height(px(16.)).border_1().rounded(px(2.)).whitespace_nowrap().cursor_pointer()
                .bg(CHIP_ON).map(|d| if mode.is_some() { d.border_color(ACCENT).text_color(ACCENT) } else { d.border_color(LINE).text_color(DIM).hover(|s| s.text_color(FG)) })
                .child(spot(false)).child(format!("{word} ▾")).tooltip(tip("Which element this row searches for")).on_click(toggle(Pop::Element)).into_any_element());
        }
        let running = self.swaps.flip && self.swaps.runs.contains_key(&id);
        let ink = if s.cheap { ACCENT } else { FAINT };
        out.push(div().id(("swap", id.0 as usize)).relative().flex_none().h(px(16.)).px(px(4.)).flex().items_center().border_1().border_color(if running { ACCENT } else { FRAME }).rounded(px(2.)).cursor_pointer()
            .bg(if s.cheap { ACCENT_SOFT } else { c(0x29241d) }).hover(|s| s.border_color(FRAME_HI)).child(spot(true))
            .child(canvas(|_, _, _| (), move |b, _, w, _| {
                let k = f32::from(b.size.width) / 12.;
                const LINES: [&[(f32, f32)]; 4] = [&[(1., 4.), (10., 4.)], &[(7.5, 1.5), (10., 4.), (7.5, 6.5)], &[(11., 8.), (2., 8.)], &[(4.5, 5.5), (2., 8.), (4.5, 10.5)]];
                for part in LINES {
                    let at: Vec<gpui::Point<Pixels>> = part.iter().map(|(x, y)| b.origin + point(px(x * k), px(y * k))).collect();
                    let mut line = PathBuilder::stroke(px(1.3 * k));
                    line.move_to(at[0]);
                    for p in &at[1..] { line.line_to(*p) }
                    if let Ok(p) = line.build() { w.paint_path(p, ink) }
                }
            }).size(px(11.)))
            .tooltip(tip(format!("{}: {}", cand.family.craft(), cand.family.what()))).on_click(toggle(Pop::Marker)).into_any_element());
        out
    }

    pub(crate) fn shut_swap(&mut self, cx: &mut Context<Self>) -> bool {
        let open = self.swaps.open.take().is_some();
        if open { cx.notify() }
        open
    }
    /// The open swap card or element list.
    pub(crate) fn swap_popover(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (row, pop) = self.swaps.open?;
        let (s, f) = (self.swaps.of(row)?, self.row(row)?);
        let b = self.swaps.spots.get(&(row, pop == Pop::Marker))?.get();
        let cand = &s.mod_;
        let frame = div().id("swap-pop").occlude().p(px(4.)).bg(c(0x0d0a07)).text_color(c(0xc8c0b0)).rounded(px(4.)).label(SM)
            .shadow(vec![shadow(0., 0., 0., 1., c(0x4a381c), false), shadow(0., 6., 18., 0., ca(0, 0.6), false)])
            // A click on its own button shuts it there.
            .on_mouse_down_out(cx.listener(move |this, e: &gpui::MouseDownEvent, _, cx| if !b.contains(&e.position) { this.shut_swap(cx); }));
        let body = if pop == Pop::Element {
            let now = cand.picked(f);
            let any = if cand.family.id == FamilyId::Attribute { "Any attribute" } else { "Any element" };
            let options = std::iter::once((Some(Mode::Any), any.to_string())).chain(cand.targets.iter().map(|k| (Some(Mode::Key(*k)), cand.word(*k).to_string())))
                .chain([(None, format!("{} (this item)", cand.word(cand.from)))]);
            frame.child(div().min_w(px(140.)).py(px(4.)).flex().flex_col().children(options.enumerate().map(|(i, (mode, label))| div().id(("option", i)).px(px(12.)).py(px(2.)).cursor_pointer()
                .map(|d| if mode == now { d.text_color(ACCENT).bg(ACCENT_SOFT) } else { d.hover(|s| s.bg(CHIP_ON)) }).child(label)
                .on_click(cx.listener(move |this, _, _, cx| this.pick_element(row, mode, cx))))))
        } else {
            let rates = self.rates();
            let on = self.swaps.runs.get(&row).filter(|_| self.swaps.flip).map(|r| r.mode);
            let small = |t: &'static str| div().text_size(XS).text_color(FAINT).child(t);
            let warn = |t: &'static str| div().text_size(XS).text_color(WARN).child(t);
            let chip = |id: &'static str, k: usize, word: &'static str, lit: bool| div().id((id, k)).px(px(7.)).py(px(1.)).label(MD).border_1().rounded(px(2.)).cursor_pointer()
                .map(|d| if lit { d.border_color(GOLD).bg(CHIP_ON).text_color(GOLD_HI) } else { d.border_color(CHIP_LINE).bg(CHIP_GROUND).text_color(DIM).hover(|s| s.border_color(FRAME_HI).text_color(GOLD_HI)) }).child(word);
            let mut chips = vec![
                chip("this", 0, "This only", on.is_none()).on_click(cx.listener(|this, _, _, cx| { this.swaps.flip = false; this.swaps.open = None; cx.notify() })),
                chip("any", 0, if cand.family.random { "Any (random)" } else { "Any" }, on == Some(Mode::Any)).on_click(cx.listener(move |this, _, _, cx| this.run_swap(row, Mode::Any, vec![], cx))),
            ];
            if !cand.family.random {
                chips.extend(cand.targets.iter().map(|k| { let mode = Mode::Key(*k); chip("key", *k, cand.word(*k), on == Some(mode)).on_click(cx.listener(move |this, _, _, cx| this.run_swap(row, mode, vec![], cx))) }));
            }
            frame.child(div().max_w(px(300.)).p(px(8.)).flex().flex_col().gap(px(8.))
                .child(div().semibold().child(format!("{} · {}", cand.family.craft(), cand.family.what())))
                .child(div().flex().flex_col().gap(px(2.)).children(s.costs.iter().map(|(to, what, chaos)| div().flex().justify_between().gap(px(12.))
                    .child(div().flex_none().child(format!("{} → {}", cand.word(cand.from), cand.word(*to))))
                    .child(div().min_w_0().text_color(DIM).child(match chaos { Some(c) => format!("{what} ≈ {}", rates.price(*c)), None => format!("{what} · no price yet") })))))
                .when(cand.family.random, |d| d.child(small("You don't pick: it lands on one of these at random.")))
                .when(cand.random_target, |d| d.child(warn("Another mod on this item is hit by the same craft. The game picks one of the two at random.")))
                .when(cand.family.any_roll, |d| d.child(small("Tiers differ between elements, so swaps are searched at any roll.")))
                .child(div().flex().flex_wrap().gap(px(4.)).children(chips))
                .child(small("Each button is one trade search.")))
        };
        Some(deferred(anchored().anchor(gpui::Anchor::TopRight).position(point(b.origin.x + b.size.width, b.origin.y + b.size.height + px(6.))).snap_to_window_with_margin(px(4.)).child(body)).with_priority(6).into_any_element())
    }

    /// "Price as" in a row's menu.
    pub(crate) fn price_as(&self, row: RowId, items: &mut Vec<MenuItem>) {
        let Some(s) = self.swaps.of(row) else { return };
        // A fractured-only row's swap would mix fractured and any-copy ids.
        if self.row(row).is_some_and(|f| woke_price::actions::is_fractured_only(f, &self.item)) { return }
        let line = |label: &str, mode| MenuItem::Entry(Entry { keys: "1 search", ..Entry::new(label, Action::PriceAs(mode)) });
        let mut add = vec![MenuItem::Heading("Price as")];
        if s.mod_.family.random { add.push(line("The ducat swap", Mode::Any)) } else {
            add.push(line("Any element", Mode::Any));
            add.extend(s.mod_.targets.iter().map(|k| line(s.mod_.word(*k), Mode::Key(*k))));
        }
        let at = items.iter().position(|i| matches!(i, MenuItem::Heading(h) if h.starts_with("Next price checks") || *h == "Copy")).unwrap_or(items.len());
        items.splice(at..at, add);
    }

    // ---- the tabs ----

    pub(crate) fn has_swaps(&self) -> bool { !self.swaps.list.is_empty() }
    pub(crate) fn on_flip(&self) -> bool { self.swaps.flip && self.has_swaps() }

    /// Results and Flip, and the Flip tab's own body while it's picked.
    pub(crate) fn swap_tabs(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.has_swaps() { return None }
        let poe2 = self.data.is_poe2();
        let (rule, ink, lit, edge, hi) = if poe2 { (c(0x2a3536), c(0x8fa3a4), c(0xd8f0ef), c(0x7fa3a4), c(0xd8f0ef)) } else { (c(0x4a3a22), c(0xa38d6d), c(0xffe2a0), c(0xb08a4e), c(0xffe2a0)) };
        let half = |a, b| div().flex_1().h_full().bg(linear_gradient(90., linear_color_stop(a, 0.), linear_color_stop(b, 1.)));
        let tab = |id: &'static str, flip: bool, n: Option<usize>| {
            let on = self.on_flip() == flip;
            div().id(id).relative().flex().items_center().label(MD).px(px(2.)).pt(px(4.)).pb(px(7.)).text_color(if on { lit } else { ink }).cursor_pointer().hover(move |s| s.text_color(lit)).child(id)
                .children(n.map(|n| div().ml(px(5.)).num(XS).opacity(0.75).child(n.to_string())))
                .when(on, |d| d.child(div().absolute().left(px(-6.)).right(px(-6.)).bottom(px(-1.)).h(px(2.)).flex().child(half(alpha(0., edge), edge)).child(half(edge, hi)).child(half(hi, edge)).child(half(edge, alpha(0., edge)))))
                .on_click(cx.listener(move |this, _, _, cx| { this.swaps.flip = flip; cx.notify() }))
        };
        Some(div().mt(px(8.)).flex().flex_col().child(div().flex().gap(px(22.)).px(px(8.)).border_b_1().border_color(rule).child(tab("Results", false, None)).child(tab("Flip", true, Some(self.swaps.list.len()))))
            .when(self.on_flip(), |d| d.child(self.flip_body(cx))).into_any_element())
    }

    fn flip_body(&self, cx: &mut Context<Self>) -> Div {
        let all: Vec<Candidate> = self.swaps.list.iter().map(|s| s.mod_.clone()).collect();
        let loading = self.swaps.runs.values().any(|r| matches!(r.state, State::Loading));
        let n = all.len();
        div().flex().flex_col().gap(px(12.)).pt(px(8.)).label(SM)
            .child(div().flex().flex_wrap().justify_between().items_center().gap(px(8.)).child(div().label(px(12.)).text_color(DIM).child(swap::panel_name(&all)))
                .child(button("check-all").h(px(20.)).px(px(8.)).label(SM).child(format!("Check all ({n} {})", if n == 1 { "search" } else { "searches" })).when(loading, |d| d.opacity(0.45))
                    .when(!loading, |d| d.on_click(cx.listener(|this, _, _, cx| this.run_all_swaps(cx))))))
            .children(self.swaps.list.iter().map(|s| self.flip_mod(s, cx)).collect::<Vec<_>>())
    }
    fn flip_mod(&self, s: &Swappable, cx: &mut Context<Self>) -> Div {
        let (cand, row) = (&s.mod_, s.mod_.row);
        let line = self.row(row).map(|f| f.roll.as_ref().map_or(f.text.clone(), |r| f.text.replacen('#', &woke_net::client::number_text(r.value), 1))).unwrap_or_default();
        let key = row.0 as usize;
        let small = || div().text_size(XS);
        let warn = |t: String| small().text_color(WARN).child(t);
        let block = div().flex().flex_col().gap(px(4.)).child(div().flex().justify_between().gap(px(8.)).semibold()
            .child(div().id(("flip-mod", key)).min_w_0().child(line.clone()).tooltip(tip(format!("{line}\n{}: {}", cand.family.craft(), cand.family.what()))))
            .child(div().flex_none().text_color(FAINT).child(cand.family.what())));
        let Some(r) = self.swaps.runs.get(&row) else {
            return block.child(div().flex().child(button(("flip-check", key)).h(px(20.)).px(px(8.)).label(SM).child("Check (1 search)").on_click(cx.listener(move |this, _, _, cx| this.run_swap(row, Mode::Any, vec![], cx)))));
        };
        match r.state {
            State::Loading => return block.child(small().text_color(DIM).child("Searching…")),
            State::Failed => return block.child(warn(r.error.clone().unwrap_or_default())),
            State::Done => {}
        }
        let link = |id: &'static str, k: usize, t: String| -> Stateful<Div> { div().id((id, key * 4 + k)).text_color(ACCENT).underline().cursor_pointer().child(t) };
        let again = r.mode;
        block.child(self.flip_table(s, r, cx))
            .when(r.stale, |d| d.child(div().flex().gap(px(4.)).child(warn("Your filters changed since this search.".into())).child(link("flip-again", 0, "Check again (1 search)".into()).text_size(XS)
                .on_click(cx.listener(move |this, _, _, cx| this.run_swap(row, again, vec![], cx))))))
            .children(r.error.clone().map(warn))
            .when_some(match r.mode { Mode::Key(k) => Some(k), Mode::Any => None }, |d, k| d.child(small().text_color(FAINT)
                .child(format!("Only {} was searched. Press Any on the mod's swap icon to compare with your item.", cand.word(k)))))
            .when(cand.random_target, |d| d.child(warn("Another mod is hit by the same craft, so the swap may land on that one instead.".into())))
    }
    fn flip_table(&self, s: &Swappable, r: &Run, cx: &mut Context<Self>) -> Div {
        const PARTS: [f32; 5] = [1.4, 1., 0.8, 0.9, 0.9];
        let (cand, row, rates, poe2) = (&s.mod_, s.mod_.row, self.rates(), self.data.is_poe2());
        let line = |cells: [AnyElement; 5]| div().flex().items_center().gap(px(8.)).py(px(2.)).border_b_1().border_color(LINE)
            .children(cells.into_iter().enumerate().map(|(i, e)| div().flex().min_w_0().flex_basis(px(0.)).flex_grow(PARTS[i]).when(i > 0, |d| d.justify_end()).child(e)));
        let text = |t: &str| div().whitespace_nowrap().child(t.to_string()).into_any_element();
        let price_of = |k: usize| r.prices.iter().find(|p| p.key == k)?.chaos;
        // The swapped item's price, less the item's own and the swap's cost.
        let profit = |k: usize| if k == cand.from { None } else { Some(price_of(k)? - price_of(cand.from)? - s.cost(k)?) };
        let earns = |v: Option<f64>| div().num(SM).text_color(v.map_or(FAINT, |v| if v == 0. { FG } else { tone(v) }))
            .child(v.map_or("—".into(), |v| signed(&rates, v))).into_any_element();
        let rows: Vec<Div> = r.prices.iter().map(|p| {
            let (k, word) = (p.key, cand.word(p.key));
            let cost = if k == cand.from { text("—") } else { s.cost(k).map_or_else(|| text("no price"), |c| text(&rates.price(c))) };
            let listed = match () {
                _ if p.listings >= MIN_LISTINGS => text(&p.listings.to_string()),
                _ if r.refining == Some(k) => text("searching…"),
                _ if r.mode == Mode::Any => div().id(("refine", row.0 as usize * 4 + k)).text_color(ACCENT).underline().cursor_pointer().whitespace_nowrap().child(format!("{}, search alone", p.listings))
                    .tooltip(tip(format!("Only {} among the cheapest listings. Search {word} on its own (1 search).", p.listings)))
                    .on_click(cx.listener(move |this, _, _, cx| this.refine_swap(row, k, cx))).into_any_element(),
                _ => text(&format!("{}, too few", p.listings)),
            };
            line([
                text(&if k == cand.from { format!("Keep {word}") } else { word.to_string() }), coined_or_none(&rates, p.chaos, 11.5, 16., poe2).into_any_element(),
                div().num(SM).text_color(DIM).child(cost).into_any_element(), earns(profit(k)),
                div().num(SM).when(p.listings < MIN_LISTINGS, |d| d.text_color(FAINT)).child(listed).into_any_element(),
            ])
        }).collect();
        let both = cand.targets.iter().map(|k| profit(*k)).collect::<Option<Vec<f64>>>().filter(|_| cand.family.random).map(|v| v.iter().sum::<f64>() / v.len() as f64);
        div().flex().flex_col().w(relative(1.))
            .child(line([text(if cand.family.random { "Lands on" } else { "Swap to" }), text("Sells for"), text("Cost"), text("Profit"), text("Listings")]).label(px(12.)).text_color(FAINT))
            .children(rows)
            .children(both.map(|v| line([div().text_color(DIM).child("Average of both").into_any_element(), text(""), text(""), earns(Some(v)), text("")])))
    }

    /// For drawing off screen: `swap=Fire` opens the card, `element=Fire` the pick's list,
    /// `as=Fire>Cold` picks, `flip` shows the tab, `flip-all` runs it.
    pub(crate) fn swap_step(&mut self, what: &str, text: &str, cx: &mut Context<Self>) -> bool {
        let row = |this: &Self, word: &str| this.swaps.list.iter().find(|s| s.mod_.word(s.mod_.from) == word).map(|s| s.mod_.row);
        match what {
            "swap" => self.swaps.open = row(self, text).map(|r| (r, Pop::Marker)),
            "element" => self.swaps.open = row(self, text).map(|r| (r, Pop::Element)),
            "as" => if let Some((from, to)) = text.split_once('>') && let Some(r) = row(self, from) {
                let mode = self.swaps.of(r).and_then(|s| s.mod_.keys(Mode::Any).into_iter().find(|k| s.mod_.word(*k) == to)).map_or(Mode::Any, Mode::Key);
                self.pick_element(r, Some(mode), cx);
            },
            "flip" => self.swaps.flip = true,
            "flip-all" => self.run_all_swaps(cx),
            _ => return false,
        }
        cx.notify();
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn answers_are_kept_a_quarter_hour() {
        let p = vec![KeyPrice { key: 0, listings: 3, chaos: Some(5.) }];
        keep("L|d|x".into(), 0., p.clone());
        assert_eq!(kept("L|d|x", FRESH_MS), Some(p));
        assert_eq!(kept("L|d|x", FRESH_MS + 1.), None);
    }
}
