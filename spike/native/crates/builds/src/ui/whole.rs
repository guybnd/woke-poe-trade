//! A build's item as every window shows one item: its picture, the game's
//! tooltip with its own mods, its menu and its price check.
use super::BuildsWindow;
use crate::feature::Do;
use gpui::{AnyElement, ClickEvent, Context, Div, Rgba, SharedString, Stateful, div, prelude::*, px};
use serde_json::{Map, Value, json};
use std::sync::Arc;
use woke_core::GameData;
use woke_core::weapon::{Damage, WeaponStats, Weapons};
use woke_pob::item::Item;
use woke_ui::parts::bits::ghost;
use woke_ui::parts::item::{self, Named, Whole};
use woke_ui::parts::look::*;
use woke_ui::places::{Placed as _, word};
use woke_ui::widgets::tip;

/// Its damage, crit and speed, as the trade site words them: 1 is blue, 4 to 7 the colours of fire, cold, lightning and chaos.
fn damage(w: &WeaponStats, poe2: bool) -> Vec<Value> {
    let hit = |d: Damage, ink: u8| w.damage[d as usize].map(|(a, b)| json!([format!("{a}-{b}"), ink]));
    let line = |name: &str, values: Vec<Value>| (!values.is_empty()).then(|| json!({ "name": name, "values": values }));
    let [phys, crit, speed] = w.changed.map(u8::from);
    [
        line("Physical Damage", hit(Damage::Physical, phys).into_iter().collect()),
        line("Elemental Damage", [(Damage::Fire, 4), (Damage::Cold, 5), (Damage::Lightning, 6)].into_iter().filter_map(|(d, ink)| hit(d, ink)).collect()),
        line("Chaos Damage", hit(Damage::Chaos, 7).into_iter().collect()),
        line(if poe2 { "Critical Hit Chance" } else { "Critical Strike Chance" }, vec![json!([format!("{:.2}%", w.crit), crit])]),
        line("Attacks per Second", vec![json!([format!("{:.2}", w.aps), speed])]),
    ].into_iter().flatten().collect()
}
/// As the trade site sends a listing's item, which the item tooltip reads.
fn listed(i: &Item, poe2: bool, weapons: Option<&Weapons>) -> Value {
    let mut out = Map::new();
    let mut put = |k: &str, v: Value| { out.insert(k.into(), v); };
    let named = !i.base.is_empty();
    put("frameType", match i.rarity.as_str() { "MAGIC" => 1, "RARE" => 2, "UNIQUE" => 3, "RELIC" => 9, _ => 0 }.into());
    put("name", if named { i.name.clone() } else { String::new() }.into());
    put("typeLine", if named { i.base.clone() } else { i.name.clone() }.into());
    put("baseType", i.plain_base().into());
    let [quality, _, armour, evasion, shield, ward, spirit, level, needs] = i.numbers.0;
    let weapon = weapons.and_then(|w| w.stats(&i.name, &if named { i.plain_base() } else { String::new() }, i.implicits.iter().chain(&i.mods).map(String::as_str), quality.unwrap_or(0.) as i32));
    if let Some(n) = needs.filter(|n| *n > 0.) { put("requirements", json!([{ "name": "Level", "values": [[n.to_string(), 0]] }])) }
    if let Some(l) = level { put("ilvl", l.into()) }
    let quality = quality.map(|q| json!({ "name": "Quality", "type": 6, "values": [[format!("+{q}%"), 1]] }));
    let rest = [("Armour", armour), ("Evasion Rating", evasion), ("Energy Shield", shield), ("Ward", ward), ("Spirit", spirit)];
    let block = weapon.iter().flat_map(|w| damage(w, poe2));
    put("properties", quality.into_iter().chain(block).chain(rest.into_iter().filter_map(|(k, n)| Some(json!({ "name": k, "values": [[n?.to_string(), 0]] })))).collect());
    if let Some(w) = &weapon { put("ownDps", json!([w.dps, w.pdps, w.edps, w.cdps])) }
    let sockets = i.sockets.split_whitespace().enumerate().flat_map(|(g, all)| all.split('-').filter(|c| !c.is_empty()).map(move |c| if poe2 { json!({ "group": g, "type": "rune" }) } else { json!({ "group": g, "sColour": c }) }));
    put("sockets", sockets.collect());
    let mut lists: [(&str, Vec<Value>); 6] = ["runeMods", "enchantMods", "implicitMods", "fracturedMods", "explicitMods", "craftedMods"].map(|k| (k, vec![]));
    let mut skills = vec![];
    for (n, line) in i.implicits.iter().enumerate() {
        match i.implicit_kinds.as_ref().and_then(|k| k.get(n)).copied() {
            Some("rune") => lists[0].1.push(json!(line)),
            Some("crafted" | "enchant") => lists[1].1.push(json!(line)),
            _ if line.starts_with("Allocates ") => lists[1].1.push(json!(line)),
            _ => match line.strip_prefix("Grants Skill: ") { Some(s) => skills.push(json!({ "name": "Grants Skill", "values": [[s, 0]] })), None => lists[2].1.push(json!(line)) },
        }
    }
    for (n, line) in i.mods.iter().enumerate() {
        let kind = i.mod_kinds.as_ref().and_then(|k| k.get(n)).copied();
        let line = match kind { Some("cultivated") => json!({ "description": line, "flags": { "mutated": true } }), Some("desecrated") => json!({ "description": line, "flags": { "desecrated": true } }), _ => json!(line) };
        lists[match kind { Some("fractured") => 3, Some("crafted") => 5, _ => 4 }].1.push(line)
    }
    for (k, lines) in lists { if !lines.is_empty() { put(k, json!(lines)) } }
    if !skills.is_empty() { put("grantedSkills", skills.into()) }
    for (k, on) in [("corrupted", i.corrupted), ("doubleCorrupted", i.twice_corrupted), ("mirrored", i.mirrored), ("sanctified", i.sanctified)] { if on { put(k, true.into()) } }
    if !i.influences.is_empty() { put("influences", i.influences.iter().map(|n| (n.to_lowercase(), Value::Bool(true))).collect::<Map<_, _>>().into()) }
    out.into()
}
/// A magic item's name has its base between the affixes: the longest run of words that is one.
fn base_in(name: &str, data: &GameData) -> Option<String> {
    let words: Vec<&str> = name.strip_prefix("Superior ").unwrap_or(name).split(' ').collect();
    (1..=words.len()).rev().flat_map(|n| words.windows(n)).map(|w| w.join(" ")).find(|run| data.items_by_ref(woke_core::data::Namespace::Item, run).is_some_and(|i| !i.is_empty()))
}

/// For its tooltip and its menu.
pub(super) fn whole_of(i: &Item, poe2: bool, weapons: Option<&Weapons>) -> Whole { Whole { named: Named::new(i.name.clone()), text: i.game_text().into(), item: Arc::new(listed(i, poe2, weapons)) } }
/// What is worked out once for each item that's drawn.
pub struct Known { pub whole: Whole, art: Named, /** The price check can read it: PoB has old uniques the game's data doesn't. */ pub readable: bool }

pub(super) fn ink(i: Option<&Item>, none: Rgba) -> Rgba {
    match i { None => none, Some(i) if i.unique() => UNIQUE, Some(i) => match i.rarity.as_str() { "RARE" => RARE, "MAGIC" => MAGIC, _ => NORMAL } }
}
impl BuildsWindow {
    pub(super) fn known(&mut self, i: &Arc<Item>) -> Arc<Known> {
        let data = self.at.data.now();
        let weapons = self.state().and_then(|s| s.weapons.clone());
        // Not kept until the game's data is there.
        let key = Arc::as_ptr(i) as usize;
        if let Some((_, k)) = self.known.get(&key) { return k.clone() }
        let text = i.game_text();
        let base = || if i.base.is_empty() { data.as_ref().and_then(|d| base_in(&i.name, d)).unwrap_or_else(|| i.name.clone()) } else { i.plain_base() };
        let k = Arc::new(Known {
            readable: data.as_ref().is_some_and(|d| woke_core::parse(d, &text).is_ok()),
            art: Named::new(if i.unique() { i.name.clone() } else { base() }),
            whole: whole_of(i, self.at.poe2, weapons.as_deref()),
        });
        if data.is_some() && weapons.is_some() {
            if self.known.len() > 600 { self.known.clear() }
            self.known.insert(key, (i.clone(), k.clone()));
        }
        k
    }
    /// Its tooltip and its menu, on what stands for it.
    pub(super) fn is_item(&mut self, d: Stateful<Div>, i: &Arc<Item>) -> Stateful<Div> {
        let k = self.known(i);
        item::whole(d, k.whole.clone(), &self.at.popups, Vec::new)
    }
    pub(super) fn picture(&mut self, i: &Arc<Item>, size: f32) -> AnyElement { let k = self.known(i); item::art(&k.art, size, '\u{3f}') }
    /// Its name in its rarity's colour.
    pub(super) fn item_name(&mut self, id: impl Into<gpui::ElementId>, i: &Arc<Item>, text: impl Into<SharedString>) -> Stateful<Div> {
        let text: SharedString = text.into();
        self.is_item(div().placed(id).min_w_0().truncate().text_color(ink(Some(i), DIM)).children(word(|| text.clone())).child(text), i)
    }
    /// Its price check, or for a unique nothing here can read a search on the trade site.
    pub(super) fn checks(&mut self, id: impl Into<gpui::ElementId>, i: &Arc<Item>, cx: &mut Context<Self>) -> Option<AnyElement> {
        let k = self.known(i);
        let words = if k.readable { format!("Price check {} with its stats", i.name) } else if i.unique() { format!("Search the trade site for {}", i.name) } else { return None };
        Some(ghost(id).px(px(5.)).child(icon('\u{f002}', XS)).tooltip(tip(words)).on_click(self.check(i, cx)).into_any_element())
    }
    pub(super) fn check(&mut self, i: &Arc<Item>, cx: &mut Context<Self>) -> impl Fn(&ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static {
        let (k, i) = (self.known(i), i.clone());
        cx.listener(move |this, e: &ClickEvent, w, cx| if !item::check(&k.whole.text, None, e.position(), w, cx) && i.unique() { this.feature.act(Do::TradeSite(i.name.clone(), i.base.clone())) })
    }
}
