//! The tooltip of an item known only by its name: a rune in a list, a card's
//! reward. A unique's is the item tooltip with its mods; anything else shows
//! its name and what the data says of it. Nothing is read before the mouse asks.
use super::item_tip::inspect::wrap;
use woke_ui::kept::lit;
use super::name_facts;
use super::name_rows::{self, Stands};
use super::ties::Ties;
use super::files::{CARDS, POE2_TEXTS};
use super::item_tip::{Added, bare, finish, words_tip};
use super::item_tip::list::List;
use super::item_tip::stack::{self, Part, Says, Slot, parts1, parts2, read_sides};
use super::item_tip::named::{self, Shop, Version, gem_by_name};
use super::related::{read_tips, tips_ready, foul_json, unique_json};
use gpui::{AnyView, App, Context, Div, SharedString, Window, div, prelude::*, px};
use std::rc::Rc;
use std::sync::Arc;
use woke_core::{BaseType, GameData, Namespace};
use woke_core::ParsedItem;
use woke_core::parser::item::ItemRarity;
use woke_net::related::made::{ModLines, foul_mods, make, shown_mods, unique_mods, virtual_unique};
use woke_ui::parts::item::{Named, OnBase};
use woke_ui::theme::*;
use woke_ui::widgets::tip_frame;

/// What a check of the item reads: a unique with its mods, a base as a white
/// copy. Reads the uniques' file the first time, so off the window's thread.
pub fn made(data: &GameData, info: &Arc<BaseType>) -> Option<ParsedItem> {
    let mods = (info.namespace == Namespace::Unique).then(|| read_tips(data)).flatten().and_then(|t| unique_mods(data, &t, info, None));
    make(data, info, false, mods.as_ref()).map(|i| with_weapon(data, i))
}

/// A weapon base with its own damage, speed and crit.
fn with_weapon(data: &GameData, item: ParsedItem) -> ParsedItem {
    if item.raw_text != woke_price::filters::presets::VIRTUAL || item.rarity == Some(ItemRarity::Unique) || !item.category.as_ref().is_some_and(|c| c.is_weapon()) { return item }
    let Some(w) = super::item_tip::weapon_of(data.is_poe2(), &item.info.ref_name) else { return item };
    let some = |v: f64| Some(v).filter(|v| *v > 0.);
    let hit = |d: usize| w.damage[d].map_or(0., |(lo, hi)| (lo + hi) / 2.);
    ParsedItem { weapon_physical: some(hit(0)), weapon_elemental: some(hit(1) + hit(2) + hit(3)), weapon_as: some(w.aps), weapon_crit: some(w.crit), ..item }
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
    let made = found.and_then(|i| match i.namespace { Namespace::Item => make(data, i, true, None).map(|i| with_weapon(data, i)), Namespace::Unique if unid => Some(rolled(data, i, false)), _ => made(data, i) });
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

/// The same tooltips as the price check has them: never with a unique's flavour text.
pub(crate) mod in_check {
    use super::*;
    thread_local! { static ON: std::cell::Cell<bool> = const { std::cell::Cell::new(false) } }
    pub(super) fn on() -> bool { ON.get() }
    fn with(make: impl FnOnce() -> AnyView) -> AnyView {
        let was = ON.replace(true);
        let made = make();
        ON.set(was);
        made
    }
    pub(crate) fn name_tip(data: &Arc<GameData>, name: impl Into<String>) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
        let tip = super::name_tip(data, name);
        move |w, cx| with(|| tip(w, cx))
    }
    pub(crate) fn unique_tip(data: &Arc<GameData>, unique: &Arc<BaseType>) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
        let tip = super::unique_tip(data, unique);
        move |w, cx| with(|| tip(w, cx))
    }
    pub(crate) fn kind_tip(data: &Arc<GameData>, of: &Named) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
        let tip = super::kind_tip(data, of);
        move |w, cx| with(|| tip(w, cx))
    }
    pub(crate) fn bare_name(data: &Arc<GameData>, name: &str, cx: &mut App) -> AnyView { with(|| super::bare_name(data, name, cx)) }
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
/// A unique on this base of it: Grand Spectrum has other mods on each. One with several has no price, which goes by the name alone.
pub(crate) fn unique_tip(data: &Arc<GameData>, unique: &Arc<BaseType>) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    let (data, unique) = (data.clone(), unique.clone());
    move |_, cx| {
        let (data, unique, poe2) = (data.clone(), unique.clone(), data.is_poe2());
        let view = cx.new(|cx| NameTip::on_its_base(data, unique, cx)).into();
        wrap(view, poe2, cx)
    }
}
/// The same with all that a list says of it: poe.ninja's word for its kind, which version, the row's own lines.
pub(crate) fn kind_tip(data: &Arc<GameData>, of: &Named) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    let (data, of) = (data.clone(), of.clone());
    let is = of.kind.as_deref().map(woke_net::prices::book::namespace_for_type);
    move |_, cx| {
        let (data, of, poe2) = (data.clone(), of.clone(), data.is_poe2());
        let text = |t: &Option<SharedString>| t.as_ref().map(|t| t.to_string());
        let view = cx.new(|cx| {
            let (kind, variant) = (of.kind.as_deref().filter(|_| !poe2).unwrap_or(""), text(&of.variant));
            if !of.on_base.is_empty() { return NameTip::on_base(data, &of, cx) }
            let stands = name_rows::stands(kind, &of.name, variant.as_deref());
            let tip = match &stands {
                // Its text is the item's, its price the row's own.
                Some(s) => {
                    let price = cx.try_global::<Ties>().and_then(|t| named::Priced::of(t, is.unwrap_or("ITEM"), &of.name, variant.as_deref(), of.count, false)).map(|p| p.lined(cx));
                    let tip = NameTip { name: s.name.clone(), price, ..NameTip::of(data, s.item.clone(), is, None, 0., cx) };
                    match s.notable.clone() { Some(n) => tip.after(cx, move |_| name_rows::notable(&n), |t, lines| t.more = vec![lines]), None => tip }
                }
                None => NameTip::of(data, of.name.to_string(), is, variant.clone(), of.count, cx),
            };
            let range = of.prices.and_then(|p| named::Priced::range(cx.try_global::<Ties>()?, p, poe2)).map(Rc::new);
            let note = [name_rows::adds(kind, variant.as_deref()), text(&of.note)].into_iter().flatten().collect::<Vec<_>>().join("\n");
            NameTip { stands, note: Some(note).filter(|n| !n.is_empty()), instead: text(&of.instead), gear: text(&of.gear), price: range.clone().or(tip.price.clone()).filter(|_| !of.unpriced), range, ..tip }
        }).into();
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

struct NameTip {
    data: Arc<GameData>,
    name: String,
    info: Option<Arc<BaseType>>,
    shop: Option<Shop>,
    /// In the price check: no flavour text.
    in_check: bool,
    /// Which copy of a gem.
    version: Option<Version>,
    /// What the files say of it past its own text.
    facts: Vec<Vec<name_facts::Line>>,
    /// Under those: a base's uniques, a Viscera's effects.
    list: Option<List>,
    /// What its row adds to its text.
    more: Vec<name_facts::Group>,
    /// Those are still being read.
    waits: bool,
    /// Its price, as of when it opened.
    price: Option<Rc<named::Priced>>,
    /// The same where its name has several.
    range: Option<Rc<named::Priced>>,
    /// How many of it there are.
    count: f64,
    /// Of the row it's on.
    note: Option<String>,
    /// Its row's lines for a gem with no text to be found.
    instead: Option<String>,
    /// The item its row stands for, where that's named after something else.
    stands: Option<Stands>,
    /// The class of the item it's used on: what it does for that comes first.
    gear: Option<String>,
    /// Which of its bases a unique is on.
    at_base: Option<String>,
    /// What stands under its name.
    under: String,
    /// What a PoE 1 essence forces.
    slots: Vec<Slot>,
    /// The item tooltip, once a unique's mods or a gem's text are read.
    whole: Option<AnyView>,
    /// The tooltip of anything else, and what was known when it was made.
    plain: Option<(Known, AnyView)>,
}
impl NameTip {
    fn new(data: Arc<GameData>, name: String, shop: Option<Shop>, version: Option<Version>, cx: &mut Context<Self>) -> NameTip { NameTip::made(data, name, shop, version, None, None, 0., cx) }
    fn on_its_base(data: Arc<GameData>, unique: Arc<BaseType>, cx: &mut Context<Self>) -> NameTip {
        let several = data.items_by_ref(Namespace::Unique, &unique.ref_name).is_some_and(|l| l.len() > 1);
        let tip = NameTip::of(data, unique.ref_name.clone(), Some("UNIQUE"), None, 0., cx);
        NameTip { info: Some(unique), price: tip.price.clone().filter(|_| !several), ..tip }
    }
    fn of(data: Arc<GameData>, name: String, is: Option<&'static str>, variant: Option<String>, count: f64, cx: &mut Context<Self>) -> NameTip {
        let version = variant.clone().filter(|_| is == Some("GEM")).map(|key| Version { key, note: "" });
        NameTip::made(data, name, None, version, is, variant, count, cx)
    }
    /// With what `read` finds, off the window's thread. A tooltip with its item's mods waits for that.
    fn after<T: Send + 'static>(self, cx: &mut Context<Self>, read: impl FnOnce(&GameData) -> T + Send + 'static, then: impl FnOnce(&mut NameTip, T) + 'static) -> NameTip {
        let data = self.data.clone();
        let read = cx.background_spawn(async move { read(&data) });
        cx.spawn(async move |this, cx| { let read = read.await; let _ = this.update(cx, |this, cx| { then(this, read); (this.waits, this.plain) = (false, None); cx.notify() }); }).detach();
        NameTip { waits: true, ..self }
    }
    /// A unique's base: the dearest one on it, then all of them with their prices. With no prices yet none is the best, so just the list.
    fn on_base(data: Arc<GameData>, of: &Named, cx: &mut Context<Self>) -> NameTip {
        let mut all: Vec<OnBase> = of.on_base.clone();
        all.sort_by(|a, b| b.chaos.unwrap_or(-1.).total_cmp(&a.chaos.unwrap_or(-1.)));
        let asked = cx.try_global::<Ties>().and_then(name_facts::Asked::now);
        let tip = if all[0].chaos.is_none() && all.len() > 1 {
            let under = format!("{} uniques on this base", all.len());
            NameTip { stands: Some(Stands { name: of.name.to_string(), frame: Some("unique"), ..Stands::default() }), name: of.name.to_string(), under, ..NameTip::of(data, String::new(), None, None, 0., cx) }
        } else {
            let tip = NameTip::of(data, all[0].name.to_string(), Some("UNIQUE"), None, 0., cx);
            NameTip { at_base: Some(of.name.to_string()), price: None, ..tip }
        };
        tip.after(cx, move |data| name_facts::list_on(data, &*read_tips(data)?, asked.as_ref(), all), |t, list| t.list = list)
    }
    fn made(data: Arc<GameData>, name: String, shop: Option<Shop>, version: Option<Version>, is: Option<&'static str>, variant: Option<String>, count: f64, cx: &mut Context<Self>) -> NameTip {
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
        let price = if kind == Some(Namespace::Gem) { None } else { cx.try_global::<Ties>().and_then(|t| named::Priced::of(t, kind.unwrap_or_default().as_str(), &name, variant.as_deref(), count, data.is_poe2())).map(|p| p.lined(cx)) };
        if matches!(kind, Some(Namespace::Item | Namespace::DivinationCard | Namespace::CapturedBeast)) || info.is_none() && !data.is_poe2() && name_facts::is_map(&name) {
            let asked = cx.try_global::<Ties>().and_then(name_facts::Asked::now);
            let (data, info, own) = (data.clone(), info.clone(), name.clone());
            let read = cx.background_spawn(async move { {
                let name = info.as_ref().map_or(own.as_str(), |i| i.ref_name.as_str());
                let essence = name.contains("Essence of ");
                if essence && data.is_poe2() { read_sides() }
                let slots = if essence && !data.is_poe2() { name_facts::essence(name) } else { vec![] };
                (name_facts::under(&data, name, info.as_ref(), asked.as_ref()), slots, name_facts::of(&data, name, info.as_ref(), variant.as_deref(), asked.as_ref()))
            } });
            cx.spawn(async move |this, cx| { let read = read.await; let _ = this.update(cx, |this, cx| { (this.under, this.slots, (this.facts, this.list)) = read; this.plain = None; cx.notify() }); }).detach();
        }
        let shop = shop.or_else(|| cx.try_global::<Ties>().and_then(Shop::now));
        NameTip { data, name, info, shop, in_check: in_check::on(), version, facts: vec![], list: None, more: vec![], waits: false, price, range: None, count, at_base: None, note: None, instead: None, stands: None, gear: None, under: String::new(), slots: vec![], whole: None, plain: None }
    }
    fn unique(&self, window: &mut Window, cx: &mut App) -> Option<AnyView> {
        let info = self.info.as_ref().filter(|i| i.namespace == Namespace::Unique)?;
        let tips = tips_ready(&self.data)?;
        let whole = |mut item: serde_json::Value, window: &mut Window, cx: &mut App| { if self.in_check { item["noFlavour"] = true.into() } bare(&self.data, &item, window, cx) };
        // Of a pool of mods, the one its row is about.
        if let Some(own) = self.stands.as_ref().filter(|s| !s.over.is_empty()) {
            let m = ModLines { base: own.under.into(), explicits: own.over.iter().map(|l| l.iter().map(|p| p.0.as_str()).collect()).collect(), ..ModLines::default() };
            return Some(whole(unique_json(&self.name, own.under, &m, None), window, cx));
        }
        // A Foulborn copy's own lines, not the plain unique's.
        // The lines are of the kind the price is for.
        let kind = self.price.as_ref().and_then(|p| p.kind());
        if self.name.starts_with("Foulborn ") && let Some((m, own)) = tips.uniques.get(&self.name).and_then(|t| foul_mods(t, kind)) {
            return Some(whole(foul_json(&self.name, &m, &own, kind), window, cx));
        }
        let m = shown_mods(&self.data, &tips, info).or_else(|| (!name_facts::pool(&tips, &self.name).is_empty()).then(Default::default))?;
        let base = self.at_base.as_deref().unwrap_or(info.unique.as_ref().map_or("", |u| &u.base));
        Some(whole(unique_json(&self.name, base, &m, None), window, cx))
    }
    fn gem(&self, window: &mut Window, cx: &mut App) -> Option<AnyView> {
        if !self.data.is_poe2() { self.info.as_ref().filter(|i| i.namespace == Namespace::Gem)?; }
        gem_by_name(&self.name, self.data.is_poe2(), self.version.as_ref(), self.shop.as_ref(), (self.count, self.range.clone()), window, cx)
    }
    /// What the files say of it, and the frame it has in the game.
    fn parts(&self) -> (Vec<Part>, Option<&'static str>) {
        let name = self.info.as_ref().map_or(self.name.as_str(), |i| i.ref_name.as_str());
        if self.data.is_poe2() {
            let Some(texts) = POE2_TEXTS.get() else { return (vec![], None) };
            if let Some(g) = texts.gems.get(name) {
                let line = |t: &str, ink| Part::Lines(vec![vec![(t.to_string(), ink)]]);
                let tags = (!g.tags.is_empty()).then(|| line(&g.tags.join(", "), DIM));
                return (tags.into_iter().chain(g.text.as_deref().and_then(woke_base::text::finished).map(|t| line(t, NORMAL))).collect(), Some("gem"));
            }
            return texts.stackables.get(name).map_or((vec![], None), |s| (parts2(name, s), Some("currency")));
        }
        CARDS.get().as_deref().and_then(|c| c.get(name)).map_or((vec![], None), |t| (parts1(t), Some("currency")))
    }
    fn plain(&mut self, window: &mut Window, cx: &mut App) -> AnyView {
        let poe2 = self.data.is_poe2();
        // Not while its text is still being read.
        let instead = self.instead.as_deref().filter(|_| named::is_read(poe2));
        let known = Known { text: if poe2 { POE2_TEXTS.get().is_some() } else { CARDS.get().is_some() }, instead: instead.is_some() };
        if let Some((k, view)) = &self.plain && *k == known { return view.clone() }
        let (mut parts, texted) = self.parts();
        let kind = self.info.as_ref().map(|i| i.namespace);
        let frame = match kind {
            Some(Namespace::Unique) => "unique",
            Some(Namespace::Gem) => "gem",
            Some(Namespace::DivinationCard) => "card",
            Some(Namespace::CapturedBeast) => "normal",
            None if self.instead.is_some() => "gem",
            _ if self.info.as_ref().is_some_and(|i| name_facts::is_viscera(i)) => "normal",
            _ if self.info.as_ref().is_some_and(|i| i.trade_tag.is_some()) || self.under == "Raise Spectre corpse" => "currency",
            _ => texted.unwrap_or("normal"),
        };
        let row = self.stands.as_ref();
        let frame = row.and_then(|s| s.frame).unwrap_or(frame);
        if let Some(s) = row && !s.over.is_empty() { parts.insert(0, Part::Lines(s.over.clone())) }
        // Which tier a map's price is of, where its row doesn't say.
        else if !poe2 && name_facts::is_map(&self.name) && let Some(t) = self.price.as_ref().and_then(|p| p.kind()?.strip_prefix("Tier ")) { parts.insert(0, Part::Lines(vec![name_facts::pair("Map Tier", t)])) }
        parts.extend(instead.map(|t| Part::Lines(t.lines().map(gem_line).collect())));
        if !self.slots.is_empty() { parts.extend([Part::Lines(vec![vec![("Forces one of these, by slot:".into(), FAINT)]]), Part::On, Part::Slots(self.slots.clone())]) }
        parts.extend(self.facts.iter().filter(|g| !g.is_empty()).map(|g| Part::Lines(g.clone())));
        if let Some(s) = row && !s.below.is_empty() { parts.push(Part::Lines(s.below.clone())) }
        parts.extend(self.more.iter().filter(|g| !g.is_empty()).map(|g| Part::Lines(g.clone())));
        parts.extend(self.note.as_deref().map(|n| Part::Lines(n.lines().map(|l| vec![(l.to_string(), DIM)]).collect())));
        let base = self.info.as_ref().and_then(|i| i.unique.as_ref()).map(|u| u.base.clone());
        let says = Says { name: &self.name, under: base.as_deref().unwrap_or(row.map(|s| s.under).filter(|u| !u.is_empty()).unwrap_or(&self.under)), frame, parts, gear: self.gear.as_deref(), list: self.list.as_ref(), price: self.price.clone() };
        let view = stack::view(&self.data, says, window, cx);
        self.plain = Some((known, view.clone()));
        view
    }
}
#[derive(PartialEq)]
struct Known { text: bool, instead: bool }
/// An item's tooltip with its row's own lines in a frame under it, where its box can't take them.
fn over_note(view: AnyView, note: Option<&str>) -> Div {
    let note: Vec<Div> = note.into_iter().flat_map(str::lines).map(|l| lit(l.into(), div().max_w_full().text_color(DIM)).child(l.to_string())).collect();
    div().flex().flex_col().items_start().child(view).when(!note.is_empty(), |d| d.child(tip_frame().mt(px(2.)).flex().flex_col().children(note)))
}
/// "Level: 20", the number brighter than what it is of.
fn gem_line(line: &str) -> name_facts::Line {
    match line.split_once(": ") { Some((of, n)) => vec![(format!("{of}: "), DIM), (n.to_string(), FG)], None => vec![(line.to_string(), FG)] }
}
struct Noted { view: AnyView, note: String }
impl Render for Noted { fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement { over_note(self.view.clone(), Some(&self.note)) } }
/// One item with its own mods, and its row's own lines under it.
pub(crate) fn whole_tip(data: &Arc<GameData>, item: &Arc<serde_json::Value>, note: Option<&str>) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    let (data, item, note) = (data.clone(), item.clone(), note.map(String::from));
    move |w, cx| {
        let view = super::item_tip::bare(&data, &item, w, cx);
        let view = match note.as_ref().filter(|n| !finish(&view, Added { note: Some(n), ..Added::default() }, w, cx)) { Some(n) => cx.new(|_| Noted { view, note: n.clone() }).into(), None => view };
        wrap(view, data.is_poe2(), cx)
    }
}
impl Render for NameTip {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.whole.is_none() && !self.waits && let Some(view) = self.unique(window, cx).or_else(|| self.gem(window, cx)) {
            // Both are in its box now.
            let more: Vec<_> = self.more.iter().filter(|g| !g.is_empty()).cloned().collect();
            if finish(&view, Added { more: &more, note: self.note.as_deref(), list: self.list.as_ref(), price: self.price.clone() }, window, cx) { self.note = None }
            self.whole = Some(view);
        }
        let Some(view) = self.whole.clone() else { let view = self.plain(window, cx); return div().child(view) };
        over_note(view, self.note.as_deref())
    }
}
