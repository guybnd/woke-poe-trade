//! The tooltip of an item known only by its name: a rune in a list, a card's
//! reward. A unique's is the item tooltip with its mods; anything else shows
//! its name and what the data says of it. Nothing is read before the mouse asks.
use super::cards::markup;
use super::item_tip::inspect::wrap;
use woke_ui::kept::lit;
use super::name_facts;
use super::ties::Ties;
use super::files::{CARDS, POE2_TEXTS};
use super::item_tip::{bare, words_tip};
use super::item_tip::named::{self, Shop, Version, gem_by_name};
use super::related::{read_tips, tips_ready, foul_json, unique_json};
use gpui::{AnyView, App, Context, Div, Rgba, Window, div, prelude::*, px};
use std::sync::Arc;
use woke_core::{BaseType, GameData, Namespace};
use woke_core::ParsedItem;
use woke_core::parser::item::ItemRarity;
use woke_net::related::made::{foul_mods, make, shown_mods, unique_mods, virtual_unique};
use woke_ui::theme::*;
use woke_ui::widgets::tip_frame;

/// What a check of the item reads: a unique with its mods, a base as a white
/// copy. Reads the uniques' file the first time, so off the window's thread.
pub fn made(data: &GameData, info: &Arc<BaseType>) -> Option<ParsedItem> {
    let mods = (info.namespace == Namespace::Unique).then(|| read_tips(data)).flatten().and_then(|t| unique_mods(data, &t, info, None));
    make(data, info, false, mods.as_ref())
}

/// What a tool asked to be checked: `item`, as today's page makes it from a name, or none and
/// `text`, a copy or what stands for one. Off the window's thread, as `made`.
pub fn asked(data: &GameData, text: &str, item: &serde_json::Value) -> Result<ParsedItem, String> {
    let read = || woke_core::parse(data, text).map_err(|e| e.as_str().to_string());
    let info = &item["info"];
    let Some(name) = info["refName"].as_str() else { return read() };
    if item["rollsFromData"] == true {
        // Its text has each roll at the bottom of its range, of the version that was asked for.
        let made = read()?;
        return Ok(ParsedItem { rolls_from_data: true, unknown_modifiers: vec![], is_corrupted: item["isCorrupted"] == true, unid_unticked: item["unidUnticked"] == true, ..made });
    }
    let kind = info["namespace"].as_str().unwrap_or("");
    let kind = [Namespace::Item, Namespace::Unique, Namespace::DivinationCard, Namespace::Gem, Namespace::CapturedBeast].into_iter().find(|n| n.as_str() == kind);
    let all = kind.and_then(|n| data.items_by_ref(n, name)).unwrap_or_default();
    // A unique on several bases has a record for each.
    let base = info["unique"]["base"].as_str();
    let found = all.iter().find(|i| base.is_some() && i.unique.as_ref().map(|u| u.base.as_str()) == base).or(all.first());
    // The page found the record, so a base stays one whatever else has its name.
    let unid = item["isUnidentified"] == true;
    let made = found.and_then(|i| match i.namespace { Namespace::Item => make(data, i, true, None), Namespace::Unique if unid => Some(rolled(data, i, false)), _ => made(data, i) });
    let mut made = made.ok_or_else(|| format!("{name} can't be checked by its name."))?;
    // What the page says of this copy wins: a temple's level, a logbook's areas, a gem's level.
    for (at, field) in [("itemLevel", &mut made.item_level), ("areaLevel", &mut made.area_level), ("gemLevel", &mut made.gem_level)] { if let Some(n) = item[at].as_f64() { *field = Some(n) } }
    if item["logbookAreaMods"].is_array() { made.logbook_area_mods = Some(vec![vec![]]) }
    if let Some(r) = [("Normal", ItemRarity::Normal), ("Magic", ItemRarity::Magic), ("Rare", ItemRarity::Rare)].into_iter().find(|r| item["rarity"] == r.0) { made.rarity = Some(r.1) }
    if unid { made.is_unidentified = true }
    if item["isCorrupted"] == true { made.is_corrupted = true }
    if item["unidUnticked"] == true { made.unid_unticked = true }
    Ok(made)
}

/// The other copy of a rolled unique checked by name: with its mods, or as it drops.
pub(crate) fn rolled(data: &GameData, info: &Arc<BaseType>, identified: bool) -> ParsedItem {
    let mods = identified.then(|| read_tips(data)).flatten().and_then(|t| unique_mods(data, &t, info, None));
    virtual_unique(data, info, mods.as_ref(), identified)
}

/// For `.tooltip(name_tip(data, "Iron Rune"))`.
pub fn name_tip(data: &Arc<GameData>, name: impl Into<String>) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    priced_tip(data, name, None)
}
/// Without what stands around every tooltip.
pub(crate) fn bare_name(data: &Arc<GameData>, name: &str, cx: &mut App) -> AnyView { cx.new(|cx| NameTip::new(data.clone(), name.to_owned(), None, None, cx)).into() }
/// The same with a gem's prices.
pub(crate) fn priced_tip(data: &Arc<GameData>, name: impl Into<String>, shop: Option<Shop>) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    let (data, name) = (data.clone(), name.into());
    move |_, cx| {
        let (data, name, shop) = (data.clone(), name.clone(), shop.clone());
        let poe2 = data.is_poe2();
        let view = cx.new(|cx| NameTip::new(data, name, shop, None, cx)).into();
        wrap(view, poe2, cx)
    }
}
/// The same where a list says what it is, in poe.ninja's word ("UniqueArmour"), and which version. `note`: its own lines under the rest.
/// `instead`: what is said of a gem that nothing is known of.
pub(crate) fn kind_tip(data: &Arc<GameData>, name: &str, kind: Option<&str>, variant: Option<&str>, note: Option<&str>, instead: Option<&str>) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    let (data, name, variant, note, instead) = (data.clone(), name.to_owned(), variant.map(String::from), note.map(String::from), instead.map(String::from));
    let is = kind.map(woke_net::prices::book::namespace_for_type);
    move |_, cx| {
        let (data, name, variant, note, instead, poe2) = (data.clone(), name.clone(), variant.clone(), note.clone(), instead.clone(), data.is_poe2());
        let view = cx.new(|cx| NameTip { note, instead, ..NameTip::of(data, name, is, variant, cx) }).into();
        wrap(view, poe2, cx)
    }
}
/// A gem at one of the versions poe.ninja lists, with what a click on it does.
pub fn version_tip(data: &Arc<GameData>, name: String, key: &str, note: &'static str) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    let (data, version) = (data.clone(), Version { key: key.into(), note });
    move |_, cx| {
        let (data, name, version, poe2) = (data.clone(), name.clone(), version.clone(), data.is_poe2());
        let view = cx.new(|cx| NameTip::new(data, name, None, Some(version), cx)).into();
        wrap(view, poe2, cx)
    }
}
/// An Incursion temple's room: a Chronicle of Atzoatl with it.
pub fn room_tip(room: &str) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    words_tip(false, "normal", super::strips::CHRONICLE.into(), vec![vec![(format!("Room: {room}"), NORMAL)]])
}

/// Spaces at a piece's ends hold its place beside the next one; a long piece still breaks.
fn whole(t: &str) -> String {
    if t.chars().count() < 40 { return t.replace(' ', "\u{a0}") }
    let (start, end) = (t.len() - t.trim_start().len(), t.len() - t.trim_end().len());
    format!("{}{}{}", "\u{a0}".repeat(start), t.trim(), "\u{a0}".repeat(end))
}

struct NameTip {
    data: Arc<GameData>,
    name: String,
    info: Option<Arc<BaseType>>,
    shop: Option<Shop>,
    /// Which copy of a gem.
    version: Option<Version>,
    /// What the files say of it past its own text.
    facts: Vec<Vec<name_facts::Line>>,
    /// Its price, as of when it opened.
    price: Option<named::Priced>,
    /// Of the row it's on.
    note: Option<String>,
    /// Its row's lines for a gem with no text to be found.
    instead: Option<String>,
    /// The item tooltip, once a unique's mods or a gem's text are read.
    whole: Option<AnyView>,
}
impl NameTip {
    fn new(data: Arc<GameData>, name: String, shop: Option<Shop>, version: Option<Version>, cx: &mut Context<Self>) -> NameTip { NameTip::made(data, name, shop, version, None, None, cx) }
    fn of(data: Arc<GameData>, name: String, is: Option<&'static str>, variant: Option<String>, cx: &mut Context<Self>) -> NameTip {
        let version = variant.clone().filter(|_| is == Some("GEM")).map(|key| Version { key, note: "" });
        NameTip::made(data, name, None, version, is, variant, cx)
    }
    fn made(data: Arc<GameData>, name: String, shop: Option<Shop>, version: Option<Version>, is: Option<&'static str>, variant: Option<String>, cx: &mut Context<Self>) -> NameTip {
        // poe.ninja's Foulborn uniques share their unique's data.
        let plain = name.strip_prefix("Foulborn ").unwrap_or(&name);
        let mut all = [Namespace::Unique, Namespace::Gem, Namespace::DivinationCard, Namespace::CapturedBeast, Namespace::Item];
        all.sort_by_key(|ns| is != Some(ns.as_str()));
        let info = all.into_iter()
            .find_map(|ns| data.items_by_ref(ns, plain).and_then(|l| l.first().cloned()));
        match info.as_ref().map(|i| i.namespace) {
            Some(Namespace::Unique) => {
                let (data, read) = (data.clone(), tips_ready(&data).is_some());
                if !read {
                    let done = cx.background_spawn(async move { read_tips(&data) });
                    cx.spawn(async move |this, cx| { done.await; let _ = this.update(cx, |_, cx| cx.notify()); }).detach();
                }
            }
            // PoE 2's records leave out some gems an item grants.
            kind if kind == Some(Namespace::Gem) || data.is_poe2() => {
                let poe2 = data.is_poe2();
                if poe2 { POE2_TEXTS.want(cx, |_: &mut NameTip, _| {}) }
                if !named::is_read(poe2) {
                    let done = cx.background_spawn(async move { named::read(poe2) });
                    cx.spawn(async move |this, cx| { done.await; let _ = this.update(cx, |_, cx| cx.notify()); }).detach();
                }
            }
            _ => CARDS.want(cx, |_: &mut NameTip, _| {}),
        }
        let kind = info.as_ref().map(|i| i.namespace);
        let price = if kind == Some(Namespace::Gem) { None } else { cx.try_global::<Ties>().and_then(|t| named::Priced::of(t, kind.unwrap_or_default().as_str(), &name, variant.as_deref(), data.is_poe2())) };
        if matches!(kind, Some(Namespace::Item | Namespace::DivinationCard | Namespace::CapturedBeast)) {
            let asked = cx.try_global::<Ties>().and_then(name_facts::Asked::now);
            let (data, info) = (data.clone(), info.clone());
            let read = cx.background_spawn(async move { name_facts::of(&data, info.as_ref().map_or("", |i| &i.ref_name), info.as_ref(), asked.as_ref()) });
            cx.spawn(async move |this, cx| { let facts = read.await; let _ = this.update(cx, |this, cx| { this.facts = facts; cx.notify() }); }).detach();
        }
        let shop = shop.or_else(|| cx.try_global::<Ties>().and_then(Shop::now));
        NameTip { data, name, info, shop, version, facts: vec![], price, note: None, instead: None, whole: None }
    }
    fn unique(&self, window: &mut Window, cx: &mut App) -> Option<AnyView> {
        let info = self.info.as_ref().filter(|i| i.namespace == Namespace::Unique)?;
        let tips = tips_ready(&self.data)?;
        // A Foulborn copy's own lines, not the plain unique's.
        // The lines are of the kind the price is for.
        let kind = self.price.as_ref().and_then(|p| p.kind());
        if self.name.starts_with("Foulborn ") && let Some((m, own)) = tips.uniques.get(&self.name).and_then(|t| foul_mods(t, kind)) {
            return Some(bare(&self.data, &foul_json(&self.name, &m, &own, kind), window, cx));
        }
        let m = shown_mods(&self.data, &tips, info).or_else(|| (!name_facts::pool(&tips, &self.name).is_empty()).then(Default::default))?;
        let base = info.unique.as_ref().map_or("", |u| &u.base);
        Some(bare(&self.data, &unique_json(&self.name, base, &m, None), window, cx))
    }
    fn gem(&self, window: &mut Window, cx: &mut App) -> Option<AnyView> {
        if !self.data.is_poe2() { self.info.as_ref().filter(|i| i.namespace == Namespace::Gem)?; }
        gem_by_name(&self.name, self.data.is_poe2(), self.version.as_ref(), self.shop.as_ref(), window, cx)
    }
    /// Its lines, group by group.
    fn words(&self) -> Vec<Vec<Div>> {
        let plain = |t: &str, ink: Rgba| markup(t).into_iter().map(|l| { let t: String = l.into_iter().map(|p| p.0).collect(); lit(t.clone(), div().max_w_full().text_color(ink)).child(t) }).collect::<Vec<_>>();
        let name = self.info.as_ref().map_or(self.name.as_str(), |i| i.ref_name.as_str());
        let mut out = vec![];
        if self.data.is_poe2() {
            let Some(texts) = POE2_TEXTS.get() else { return out };
            if let Some(g) = texts.gems.get(name) {
                if !g.tags.is_empty() { out.push(plain(&g.tags.join(", "), DIM)) }
                out.extend(g.text.as_deref().and_then(woke_base::text::finished).map(|t| plain(t, NORMAL)));
            } else if let Some(s) = texts.stackables.get(name) {
                out.extend(s.text.as_ref().map(|t| plain(t, NORMAL)));
                out.push(s.stats.iter().flat_map(|l| plain(l, MAGIC)).collect());
                if let Some(a) = &s.augment { out.push(a.stats.iter().chain(&a.bonded).flat_map(|l| plain(l, MAGIC)).collect()) }
                out.extend(s.help.as_ref().map(|t| plain(t, DIM)));
            }
        } else if let Some(t) = CARDS.get().as_deref().and_then(|c| c.get(name)) {
            if let Some(n) = t.n.filter(|n| *n > 0.) { out.push(vec![lit(format!("Stack Size {n}"), div().flex()).child(div().text_color(DIM).child("Stack Size:\u{a0}")).child(n.to_string())]) }
            out.extend(t.d.as_ref().map(|d| markup(d).into_iter().map(|l| lit(l.iter().map(|p| p.0.as_str()).collect(), div().w_full().flex().flex_wrap().justify_center()).children(l.into_iter().map(|(t, ink)| div().max_w_full().text_color(ink).child(t)))).collect()));
            out.extend(t.u.as_ref().map(|t| plain(t, DIM)));
        }
        out.retain(|g| !g.is_empty());
        out
    }
    fn noted(&self) -> Vec<Div> { self.note.as_deref().map(note_lines).unwrap_or_default() }
}
fn note_lines(note: &str) -> Vec<Div> { note.lines().map(|l| lit(l.into(), div().max_w_full().text_color(DIM)).child(l.to_string())).collect() }
/// An item's tooltip with its row's own lines in a frame under it.
fn over_note(view: AnyView, note: Vec<Div>) -> Div {
    div().flex().flex_col().items_start().child(view).when(!note.is_empty(), |d| d.child(tip_frame().mt(px(2.)).flex().flex_col().children(note)))
}
/// "Level: 20", the number brighter than what it is of.
fn gem_lines(text: &str) -> Vec<Div> {
    text.lines().map(|l| match l.split_once(": ") {
        Some((of, n)) => lit(l.into(), div().flex()).child(div().text_color(DIM).child(format!("{of}:\u{a0}"))).child(n.to_string()),
        None => lit(l.into(), div()).child(l.to_string()),
    }).collect()
}
struct Noted { view: AnyView, note: String }
impl Render for Noted { fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement { over_note(self.view.clone(), note_lines(&self.note)) } }
/// One item with its own mods, and its row's own lines under it.
pub(crate) fn whole_tip(data: &Arc<GameData>, item: &Arc<serde_json::Value>, note: Option<&str>) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    let (data, item, note) = (data.clone(), item.clone(), note.map(String::from));
    move |w, cx| {
        let view = super::item_tip::bare(&data, &item, w, cx);
        let view = match &note { Some(n) => cx.new(|_| Noted { view, note: n.clone() }).into(), None => view };
        wrap(view, data.is_poe2(), cx)
    }
}
impl Render for NameTip {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.whole.is_none() { self.whole = self.unique(window, cx).or_else(|| self.gem(window, cx)) }
        let note = self.noted();
        // Not while its text is still being read.
        let instead = self.instead.as_deref().filter(|_| self.whole.is_none() && named::is_read(self.data.is_poe2())).map(gem_lines);
        if let Some(view) = &self.whole { return over_note(view.clone(), note).children(self.price.as_ref().map(|p| tip_frame().p(px(6.)).mt(px(2.)).child(p.draw()))) }
        let ink = match self.info.as_ref().map(|i| (i.namespace, i.trade_tag.is_some())) {
            Some((Namespace::Unique, _)) => UNIQUE,
            Some((Namespace::Gem, _)) => GEM,
            Some((Namespace::DivinationCard, _)) => DIVINATION,
            Some((_, true)) => CURRENCY,
            None if self.instead.is_some() => GEM,
            _ => NORMAL,
        };
        let base = self.info.as_ref().and_then(|i| if i.namespace == Namespace::CapturedBeast { Some("Captured beast".into()) } else { Some(i.unique.as_ref()?.base.clone()) }).map(|b| div().text_color(DIM).child(b));
        tip_frame().max_w(px(360.)).when(self.price.is_some(), |d| d.min_w(px(270.))).flex().flex_col().items_center().text_center()
            .child(div().relative().label(LG).text_color(ink).child(self.name.clone()).children(woke_ui::places::word(|| self.name.clone()))).children(base)
            .children(self.words().into_iter().chain(instead).map(|g| div().w_full().mt(px(5.)).pt(px(5.)).border_t_1().border_color(LINE).flex().flex_col().items_center().children(g)))
            .children(self.facts.iter().map(|g| div().w_full().mt(px(5.)).pt(px(5.)).border_t_1().border_color(LINE).flex().flex_col().items_center()
                .children(g.iter().map(|l| if let Some(l) = super::item_tip::skill_line(l, self.data.is_poe2(), window) { div().child(l) } else { lit(l.iter().map(|p| p.0.as_str()).collect(), div().w_full().flex().flex_wrap().justify_center()).children(l.iter().map(|(t, ink)| div().max_w_full().text_color(*ink).child(whole(t)))) }))))
            .when(!note.is_empty(), |d| d.child(div().w_full().mt(px(5.)).pt(px(5.)).border_t_1().border_color(LINE).flex().flex_col().items_center().children(note)))
            .children(self.price.as_ref().map(|p| div().w_full().mt(px(6.)).child(p.draw())))
    }
}
