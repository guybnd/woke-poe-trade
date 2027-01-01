//! Past searches: every price check's finished search is kept with its filters and the first
//! listings it found, to look at again without asking the trade site anything.
mod list;
#[cfg(any(test, feature = "sample"))]
pub mod sample;
pub use list::{PastEvent, PastList};

use super::Panel;
use super::check_log::log_key;
use super::docs::{self, Shelf};
use super::edits::Kit;
use super::frame::bar_button;
use super::listings::{Listings, now_ms};
use gpui::{AnyElement, Context, div, prelude::*, px};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;
use woke_core::parser::item::{ItemRarity, ParsedItem};
use woke_core::{GameData, Namespace, make_identified_unique};
use woke_net::table::insight::Insight;
use woke_net::table::local::Results;
use woke_net::trade::listing::{Listing, SearchResult};
use woke_price::actions::runes_in::Filled;
use woke_price::filters::kept::Kept;
use woke_price::saved_search::{propose_name, short_label};
use woke_price::{Check, FilterPreset, create_presets};
use woke_ui::look;
use woke_ui::theme::*;
use woke_ui::widgets::tip;

const COLLECTION: &str = "price-past";
/// How many are kept of each game.
const MOST: usize = 200;
/// Of each, its first ones.
const LISTINGS: usize = 30;
/// The same search again this soon is the same one still.
const SAME_MS: f64 = 600_000.;
/// Listings keep coming for a moment after a search.
const SETTLE: Duration = Duration::from_millis(2500);
const VIRTUAL: &str = "VIRTUAL_ITEM";
/// Mods named under an item.
const MODS: usize = 4;

/// A line of the list.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    /// Which of the game's files has the rest. One that made room for a newer search gave it its file.
    pub slot: usize,
    /// The league and what was asked.
    pub key: String,
    pub ts: f64,
    pub league: String,
    pub name: String,
    pub ref_name: String,
    /// "Magic", "Rare", "Unique"; empty for the rest.
    #[serde(default)]
    pub rarity: String,
    #[serde(default)]
    pub mods: String,
    /// The price then, as the player had it shown.
    #[serde(default)]
    pub price: Option<String>,
}
/// The rest of one.
#[derive(Clone, Serialize, Deserialize)]
struct Whole { key: String, ts: f64, item: Value, filters: Kept, found: SearchResult, listings: Vec<Listing>, /** Runes it was searched as if it had. */ #[serde(default)] runes: u32, #[serde(default)] picked: Vec<woke_price::actions::runes_in::Pick> }

/// One read back, ready for a window.
pub struct Past { pub entry: Entry, pub check: Check, whole: Whole }

fn index_key(poe2: bool) -> &'static str { if poe2 { "poe2" } else { "poe1" } }
fn slot_key(poe2: bool, slot: usize) -> String { format!("{}-{slot}", index_key(poe2)) }
/// Oldest first.
fn read_index(file: Value) -> Vec<Entry> {
    match file { Value::Array(a) => a.into_iter().filter_map(|e| serde_json::from_value(e).ok()).collect(), _ => vec![] }
}
/// Puts it in the list, and says which file is its own.
fn add(all: &mut Vec<Entry>, mut new: Entry) -> usize {
    let same = all.iter().rposition(|e| e.key == new.key && (new.ts - e.ts).abs() < SAME_MS);
    let over = all.len() >= MOST;
    new.slot = match same {
        Some(i) => all.remove(i).slot,
        None if over => { let old = all.remove(0).slot; all.drain(..(all.len() + 1).saturating_sub(MOST)); old }
        None => (0..).find(|s| all.iter().all(|e| e.slot != *s)).unwrap_or(0),
    };
    let slot = new.slot;
    let at = all.partition_point(|e| e.ts <= new.ts);
    all.insert(at, new);
    slot
}

/// What makes the item again: its copied text, or what `by_name::asked` goes by.
pub(crate) fn item_words(item: &ParsedItem) -> Value {
    let info = json!({ "refName": item.info.ref_name, "namespace": item.info.namespace.as_str(), "unique": item.info.unique.as_ref().map(|u| json!({ "base": u.base })) });
    let mut w = json!({ "text": item.raw_text, "info": info });
    if item.rolls_from_data || item.raw_text == VIRTUAL {
        let made = json!({
            "info": info, "rollsFromData": item.rolls_from_data, "itemLevel": item.item_level, "areaLevel": item.area_level, "gemLevel": item.gem_level, "isUnidentified": item.is_unidentified,
            "isCorrupted": item.is_corrupted, "unidUnticked": item.unid_unticked, "rarity": rarity(item), "logbookAreaMods": item.logbook_area_mods.as_ref().map(|_| json!([])),
        });
        w["made"] = made;
    }
    w
}
fn rarity(item: &ParsedItem) -> &'static str {
    match item.rarity { Some(ItemRarity::Normal) => "Normal", Some(ItemRarity::Magic) => "Magic", Some(ItemRarity::Rare) => "Rare", Some(ItemRarity::Unique) => "Unique", _ => "" }
}
pub(crate) fn item_again(data: &GameData, words: &Value) -> Option<ParsedItem> {
    let item = super::by_name::asked(data, words["text"].as_str()?, &words["made"]).ok()?;
    let (name, base) = (words["info"]["refName"].as_str()?, words["info"]["unique"]["base"].as_str());
    let is_it = |i: &woke_core::BaseType| i.ref_name == name && i.unique.as_ref().map(|u| u.base.as_str()) == base;
    if is_it(&item.info) { return Some(item) }
    // An unidentified unique, of which the player had picked one.
    if words["info"]["namespace"] != Namespace::Unique.as_str() { return None }
    let picked = data.items_by_ref(Namespace::Unique, name)?.iter().find(|i| is_it(i))?.clone();
    // Or the player's own, searched on another base.
    if item.info.namespace == Namespace::Unique {
        let base = data.items_by_ref(Namespace::Item, base?)?.first().cloned();
        return Some(ParsedItem { info: picked, unique_base: base, ..item });
    }
    Some(make_identified_unique(data, picked, &item))
}

/// The mods it was searched by, in short.
fn mods_line(p: &FilterPreset) -> String {
    let mut out: Vec<String> = vec![];
    for r in p.stats.iter().map(|s| s.head()).filter(|r| !r.disabled && !r.not && r.hidden.is_none() && r.map_kind.is_none()) {
        let label = short_label(&r.text);
        if !label.is_empty() && !out.contains(&label) { out.push(label) }
    }
    let more = out.len().saturating_sub(MODS);
    out.truncate(MODS);
    if more > 0 { out.push(format!("+{more}")) }
    out.join(", ")
}

fn write(shelf: &Shelf, poe2: bool, entry: Entry, whole: Whole) -> Option<()> {
    let Ok(whole) = serde_json::to_value(whole) else { return None };
    let mut kept = false;
    docs::edit(shelf, COLLECTION, index_key(poe2), |file| {
        let mut all = read_index(file);
        let slot = add(&mut all, entry);
        // Its own file first: a line without one couldn't be opened.
        kept = shelf("doc-put", json!({ "collection": COLLECTION, "key": slot_key(poe2, slot), "value": whole })).is_some();
        if !kept { all.retain(|e| e.slot != slot) }
        serde_json::to_value(all).unwrap_or_default()
    })?;
    kept.then_some(())
}
pub fn read_all(shelf: &Shelf, poe2: bool) -> Vec<Entry> { read_index(docs::read(shelf, COLLECTION, index_key(poe2))) }
/// Off the drawing thread. None: its file is gone, or the item isn't in the game's data any more.
pub fn read_one(kit: &Kit, shelf: &Shelf, entry: Entry) -> Option<Past> {
    let whole: Whole = serde_json::from_value(docs::read(shelf, COLLECTION, &slot_key(kit.data.is_poe2(), entry.slot))).ok()?;
    if whole.key != entry.key || (whole.ts - entry.ts).abs() > 1. { return None }
    let item = Arc::new(item_again(&kit.data, &whole.item)?);
    let mut presets = create_presets(&kit.data, &kit.tables, &item, &kit.choices.count_in(kit.player().options(&entry.league, None))).ok()?;
    for p in presets.presets.iter_mut().filter(|p| p.id != "filters.preset_bulk") { kit.choices.apply(&mut p.stats) }
    presets.presets.iter().any(|p| p.id == whole.filters.id()).then_some(Past { entry, check: Check { item, presets }, whole })
}

#[derive(Default)]
pub(crate) struct Keeping {
    /// Counts what each search is found to be: only the newest of each is written.
    turns: Rc<RefCell<HashMap<String, u32>>>,
    /// The search that was put back in this window, until the next one is made.
    pub(crate) shown: Option<Shown>,
    /// The list is open beside the window.
    pub open: bool,
}
pub(crate) struct Shown { price: Option<String>, preview: bool }

/// "20:16 today", "20:16 yesterday", "20:16, Dec 24".
fn when(ts: f64) -> String {
    match day_of(ts) { d if d == "Today" || d == "Yesterday" => format!("{} {}", super::chart::clock(ts), d.to_lowercase()), d => format!("{}, {d}", super::chart::clock(ts)) }
}
/// "Today", "Yesterday", "Dec 24": on this PC's clock.
fn day_of(ts: f64) -> String {
    let day = |t: f64| (super::chart::local(t) / 86_400_000.).floor() as i64;
    match day(now_ms()) - day(ts) { ..=0 => "Today".into(), 1 => "Yesterday".into(), _ => super::chart::day(ts) }
}

impl Panel {
    /// After each change of the listings: once a search has settled it is kept.
    pub(crate) fn keep_past(&mut self, found: Option<&Insight>, cx: &mut Context<Self>) {
        let (Some(shelf), Some(l), Some(found)) = (self.shelf.clone(), self.listings.as_ref(), found) else { return };
        if !matches!(l.now, Results::Current) || l.is_put_back() || l.then().is_some() { return }
        let Some(result) = l.found().cloned() else { return };
        let (p, item, runes) = (self.preset().clone(), self.item.clone(), self.filled().clone());
        let entry = Entry {
            slot: 0, key: log_key(l.league(), &l.asked), ts: l.made_at, league: l.league().into(), name: propose_name(&item, &[], p.filters.map_tier), ref_name: item.info.ref_name.clone(),
            rarity: rarity(&item).into(), mods: String::new(), price: found.range.map(|r| self.rates().price(r.fair)),
        };
        let listings: Vec<Listing> = l.loaded().iter().take(LISTINGS).map(|x| Listing { hideout_token: None, ..x.clone() }).collect();
        let turns = self.past.turns.clone();
        let mine = { let mut t = turns.borrow_mut(); let n = t.entry(entry.key.clone()).or_default(); *n += 1; *n };
        let (timer, background, data) = (cx.background_executor().timer(SETTLE), cx.background_executor().clone(), self.data.clone());
        // Kept also when the window shut meanwhile.
        cx.spawn(async move |this, cx| {
            timer.await;
            if turns.borrow().get(&entry.key) != Some(&mine) { return }
            let kept = background.spawn(async move {
                let words = item_words(&item);
                // One that couldn't be opened again is no use in the list.
                item_again(&data, &words)?;
                let whole = Whole { key: entry.key.clone(), ts: entry.ts, item: words, filters: Kept::of(&p), found: SearchResult { result: vec![], ..result }, listings, runes: runes.n, picked: runes.picks };
                write(&shelf, data.is_poe2(), Entry { mods: mods_line(&p), ..entry }, whole)
            }).await;
            if kept.is_some() { let _ = this.update(cx, |_, cx| cx.emit(super::PanelEvent::PastKept)); }
        }).detach();
    }

    /// Fills a new check of that item as it was searched, with what was found then. Nothing is searched.
    /// `preview`: the mouse is only passing over it.
    pub fn put_past(&mut self, past: &Past, preview: bool, cx: &mut Context<Self>) {
        self.presets.active = self.presets.presets.iter().find(|p| p.id == past.whole.filters.id()).map_or(self.presets.active, |p| p.id);
        // The map boxes tick what you farm the first time they see a search: before it is as it was, not after.
        self.lay_out();
        let item = self.item.clone();
        // How many runes fit goes by the sockets it asked for. Its numbers have them in already, so those go last.
        past.whole.filters.put(&item, &mut self.presets);
        self.put_runes(&Filled { n: past.whole.runes, picks: past.whole.picked.clone() });
        past.whole.filters.put(&item, &mut self.presets);
        // The other look has no button for them.
        if !self.as_tooltip() { self.put_runes(&Filled::default()) }
        self.ceilings = self.start_ceilings();
        self.lay_out();
        self.reroll();
        self.league_follows(cx);
        self.past.shown = Some(Shown { price: past.entry.price.clone(), preview });
        self.show_past(&past.whole.found, past.whole.listings.clone(), past.whole.ts, cx);
        cx.notify();
    }

    /// Opens the list of past searches, or shuts it.
    pub(crate) fn past_button(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        self.shelf.as_ref()?;
        let on = self.past.open;
        Some(bar_button("past", '\u{f1da}', on).tooltip(tip(if on { "Shut past searches" } else { "Past searches: what you searched before, and what it found then" })).on_click(cx.listener(|_, _, _, cx| cx.emit(super::PanelEvent::Past))).into_any_element())
    }
    pub fn past_open(&mut self, on: bool, cx: &mut Context<Self>) { if std::mem::replace(&mut self.past.open, on) != on { cx.notify() } }

    /// Over the listings of a past search, in place of the bar.
    pub(crate) fn past_strip(&self, l: &Listings, then: f64, cx: &mut Context<Self>) -> AnyElement {
        let shown = self.past.shown.as_ref();
        let preview = shown.is_some_and(|s| s.preview);
        let price = shown.and_then(|s| s.price.clone());
        let words = format!("{} {}{}", if preview { "Preview," } else { "From" }, when(then), price.map(|p| format!(", {p} then")).unwrap_or_default());
        let count = l.found().map(|r| format!("{} found", r.total));
        div().placed("past-strip").relative().children(woke_ui::places::word(|| words.clone())).mb(px(8.)).px(px(8.)).min_h(look::tall(32.)).flex().items_center().gap(px(8.)).bg(WELL).border_1().border_color(CHIP_LINE).num(SM)
            .child(Self::icon("\u{f1da}", 11.).text_color(ACCENT))
            .child(div().min_w_0().truncate().child(words)).children(count.map(|c| div().flex_none().text_color(DIM).child(c))).child(div().flex_1())
            // As high as with its button, so nothing moves when a preview is settled.
            .when(!preview, |d| d.child(super::header::glowing(true, woke_ui::widgets::bevel("past-again").h(look::tall(24.)).label(MD).bg(BEVEL_PRIMARY).border_color(FRAME_LIT).text_color(GOLD_HI).child("Search Again")
                .on_click(cx.listener(|this, _, _, cx| this.search(false, false, cx))))))
            .into_any_element()
    }
}

use woke_ui::places::Placed as _;

#[cfg(test)]
mod tests {
    use super::*;
    fn entry(key: &str, ts: f64) -> Entry { Entry { slot: 0, key: key.into(), ts, league: "Standard".into(), name: key.into(), ref_name: key.into(), rarity: String::new(), mods: String::new(), price: None } }

    #[test]
    fn two_hundred_are_kept_and_a_repeat_is_one() {
        let mut all = vec![];
        for i in 0..MOST { assert_eq!(add(&mut all, entry(&format!("k{i}"), i as f64 * SAME_MS)), i) }
        // The oldest makes room, file and all.
        assert_eq!(add(&mut all, entry("new", 1e9)), 0);
        assert_eq!((all.len(), all[0].key.as_str(), all.last().unwrap().key.as_str()), (MOST, "k1", "new"));
        // Soon after it is the same search, in the same file.
        assert_eq!(add(&mut all, entry("new", 1e9 + SAME_MS - 1.)), 0);
        assert_eq!((all.len(), all.last().unwrap().ts), (MOST, 1e9 + SAME_MS - 1.));
        // Later it is another.
        assert_eq!(add(&mut all, entry("new", 1e9 + 3. * SAME_MS)), 1);
        assert_eq!(all.iter().filter(|e| e.key == "new").count(), 2);
        let mut slots: Vec<usize> = all.iter().map(|e| e.slot).collect();
        slots.sort();
        slots.dedup();
        assert_eq!(slots.len(), MOST);
    }
}
