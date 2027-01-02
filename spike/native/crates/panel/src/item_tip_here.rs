//! An item's tooltip by its name: its base's numbers with its own mods worked
//! in, its flavour and where it drops, and the same drawn in place, in a window
//! that is about the item. There the skills its lines grant or trigger have
//! their own tooltip under the pointer.
use super::inspect::Say;
use super::mods::MARGIN;
use super::text::*;
use super::{Block, Head, ItemTip, Look, MAX, MIN, gem, named};
use crate::name_facts;
use crate::related::{foul_json, read_tips, tips_ready, unique_json};
use gpui::{AnyView, App, Hsla, Rgba, Window, prelude::*};
use serde_json::{Value, json};
use std::rc::Rc;
use std::sync::Arc;
use woke_core::GameData;
use woke_net::related::made::ModLines;
use woke_net::related::numbers::{Gives, Numbers, gives, numbers};
use woke_net::related::unique::{MOST_IMPLICITS, plain_line};
use woke_net::related::Tips;
use woke_net::related::tips::GRANTS;
use woke_net::table::tip::{TipItem, mod_text, skill_lines, tip_item};
use woke_ui::theme::*;

/// How a tooltip is laid out, and what of it is marked.
#[derive(Clone)]
pub(crate) struct Place {
    pub max: f32,
    margin: f32,
    /// Drawn in place, where the pointer reaches its words.
    pub here: bool,
    /// Its numbers are what it can roll, not what it did.
    pub ranges: bool,
    /// Its mods have no room under each, as an item known by its name.
    pub tight: bool,
    lit: Option<String>,
    faint: Vec<String>,
}
impl Default for Place { fn default() -> Place { Place { max: MAX, margin: MARGIN, here: false, ranges: false, tight: false, lit: None, faint: vec![] } } }
impl Place {
    pub fn of_ranges(self, ranges: bool) -> Place { Place { ranges, ..self } }
    pub fn margin(&self) -> f32 { self.margin }
    /// What the lines of its mods have.
    pub fn middle(&self) -> f32 { self.max - 2. - 12. - 2. * self.margin }
    pub fn shade(&self, line: &str) -> Option<Rgba> { self.lit.as_ref().filter(|l| *l == line).map(|_| GOLD_HI) }
    pub fn faint(&self, line: &str) -> bool { self.faint.iter().any(|l| l == line) }
}

/// A skill a line of an item grants, triggers or supports with.
#[derive(Clone, Debug, PartialEq)]
pub struct Granted { /** As the line says it. */ pub name: String, /** Its gem or skill in the data. */ pub of: String, /** The least and most level it comes at. */ pub level: Option<(u32, u32)>, /** It isn't cast. */ pub triggered: bool, pub poe2: bool }
impl Granted {
    pub(super) fn span(&self, face: Face, color: Rgba) -> Span { Span { under: Some(Hsla::from(Rgba { a: 0.7, ..color })), say: Some(Arc::new(Say::Skill(self.clone()))), ..span(self.name.as_str(), face, color) } }
}
/// The skill of a line, where there is something to say of it. Nothing until the gems' files are read.
pub fn granted(line: &str, poe2: bool) -> Option<Granted> { granted_on(line, &[], poe2) }
/// The same on an item with these lines: Byrnabas's Storm Caster is a cold or a lightning one, by its other mods. Nothing where they don't tell.
pub(crate) fn granted_on(line: &str, item: &[String], poe2: bool) -> Option<Granted> {
    let Gives { level, rest, supports } = gives(line)?;
    let triggered = line.contains("rigger");
    let words: Vec<&str> = rest.split(' ').collect();
    // The longest that is a name: "Summon Raging Spirit on Kill".
    (1..=words.len()).rev().find_map(|n| {
        let name = words[..n].join(" ").trim_end_matches([',', '.']).to_string();
        let support = format!("{name} Support");
        let of = supports.then_some(support).into_iter().chain([name.clone()]).find(|t| named::knows(t, supports, poe2))?;
        Some(Granted { name, of, level, triggered, poe2 })
    }).and_then(|g| {
        let other = format!("{} (Lightning)", g.of);
        if !poe2 || !named::knows(&other, false, true) { return Some(g) }
        let has = |what: [&str; 2]| item.iter().any(|l| what.iter().any(|w| l.contains(w)));
        match (has(["Cold Resistance", "Cannot be Chilled"]), has(["Lightning Resistance", "Cannot be Shocked"])) {
            (true, false) => Some(g),
            (false, true) => Some(Granted { of: other, ..g }),
            _ => None,
        }
    })
}
/// Its line of an item, whose skills' texts aren't read yet.
pub(super) fn waits(item: &Value, poe2: bool) -> bool {
    let gives_one = || item["grantedSkills"].as_array().is_some_and(|l| !l.is_empty()) || item.as_object().into_iter().flatten().filter(|(k, _)| k.ends_with("Mods")).filter_map(|(_, v)| v.as_array()).flatten().any(|l| gives(&mod_text(l)).is_some());
    !named::is_read(poe2) && gives_one()
}
/// The whole tooltip of a skill an item gives: at the level it gives it, and what quality adds.
pub(crate) fn skill_view(g: &Granted, window: &mut Window, cx: &mut App) -> Option<AnyView> {
    if g.poe2 {
        let level = g.level.map(|l| json!([{ "name": "Level", "values": [[l.1.to_string(), 0]] }]));
        cx.new_opt(gem::GemView::read(&json!({ "frameType": 4, "typeLine": g.of, "shown": g.name, "properties": level, "given": true, "triggered": g.triggered }), window))
    } else { named::skill_by_name(g, window, cx) }
}
trait NewOpt { fn new_opt<V: Render>(&mut self, v: Option<V>) -> Option<AnyView>; }
impl NewOpt for App { fn new_opt<V: Render>(&mut self, v: Option<V>) -> Option<AnyView> { v.map(|v| self.new(|_| v).into()) } }

fn lines_of(item: &Value, key: &str) -> Vec<String> { item[key].as_array().into_iter().flatten().filter_map(|l| l.as_str().or(l["description"].as_str())).map(String::from).collect() }
/// A unique by its name, with what its mods make of its base worked in. Where its
/// lines aren't all known (it has versions, or a pool), only the numbers that are sure.
fn with_numbers(data: &GameData, tips: &Tips, mut item: Value) -> Value {
    let (Some(name), Some(base)) = (item["name"].as_str(), item["baseType"].as_str().filter(|b| !b.is_empty())) else { return item };
    let plain = name.strip_prefix("Foulborn ").unwrap_or(name);
    let own = [skill_lines(&item).into_iter().map(|l| format!("{GRANTS}{l}")).collect(), lines_of(&item, "implicitMods"), lines_of(&item, "explicitMods")].concat();
    let (bases, class) = name_facts::numbers_of(data, base);
    let poe1 = tips.uniques.get(name).or(tips.uniques.get(plain));
    // Each set of mods it may have, and the level it asks for with them.
    let mut sets: Vec<(Vec<String>, Option<f64>)> = if let Some(t) = poe1 {
        let few = |l: &[String]| if l.len() > MOST_IMPLICITS { vec![] } else { l.to_vec() };
        t.v.iter().filter(|r| !r.i.is_empty() || !r.e.is_empty()).map(|r| ([few(&r.i), r.m.clone(), r.e.clone()].concat(), r.l)).collect()
    } else if let Some(u) = tips.poe2.get(plain) {
        // The file has the level of its first base.
        let level = if u.base.as_deref() == Some(base) { u.level } else { u.level.zip(bases.first()).map(|(l, b)| l.max(b.level)) };
        let on: Vec<_> = std::iter::once(u).chain(&u.variants).filter(|v| v.base.as_deref() == Some(base)).collect();
        if on.is_empty() { vec![(own.clone(), level)] } else { on.into_iter().map(|v| ([&v.implicit[..], &v.explicit[..]].concat(), level)).collect() }
    } else { vec![] };
    let same = |a: &[String], b: &[String]| a.len() == b.len() && a.iter().all(|l| b.contains(l));
    if item["exact"] == true || sets.is_empty() {
        let level = item["level"].as_f64().or(sets.iter().find(|s| same(&s.0, &own)).or(sets.first()).and_then(|s| s.1));
        sets = vec![(own, level)];
    } else if let Some(i) = sets.iter().position(|s| same(&s.0, &own)) { sets = vec![sets.swap_remove(i)] }
    let hidden = poe1.map(|t| t.h.clone()).unwrap_or_default();
    let n = Numbers::either(bases.iter().map(|b| Numbers::agreed(sets.iter().map(|(mods, level)| numbers(b, &[&mods[..], &hidden[..]].concat(), *level, data.is_poe2())).collect())).collect());
    let class = class.map(|c| json!({ "name": c, "values": [], "displayMode": 0 }));
    item["properties"] = class.into_iter().chain(n.properties).collect();
    item["requirements"] = n.requirements.into();
    item
}

/// What `bare` shows of a listing's item, or of one by its name.
pub(super) fn read(data: &GameData, item: &Value, tip: TipItem, place: &Place, window: &Window, cx: &App) -> ItemTip {
    let (Some(name), Some(tips)) = (item["name"].as_str().filter(|_| item["byName"] == true), tips_ready(data)) else { return ItemTip::read(data, item, tip, place, window) };
    let tips = &*tips;
    // Nothing stands at the sides of its lines, so it's no wider than any other by name.
    let by_name = Place { max: named::MAX, margin: 10., tight: true, ..place.clone() };
    let place = if place.here { place } else { &by_name };
    let mut view = ItemTip::read(data, &with_numbers(data, tips, item.clone()), tip, place, window);
    {
        if data.is_poe2() || lines_of(item, "explicitMods").is_empty() {
            // One in place can have them among its own.
            let own = lines_of(item, "explicitMods");
            let mut pool = name_facts::pool(tips, name);
            pool.retain(|l| !own.iter().any(|o| o.trim_matches(['<', '>']) == l[0].0.trim_matches(['<', '>'])));
            view.add([pool].into_iter().filter(|g| !g.is_empty()).collect(), window);
        }
        let flavour = name_facts::flavour(data, tips, name);
        if !flavour.is_empty() && item["noFlavour"] != true {
            let face = Face { italic: true, ..LINE_FACE };
            view.push(Block::Lines(flavour.iter().map(|l| Rc::new(lay(&[span(l.as_str(), face, view.look.flavour())], face, view.max - 2. - 28., false, window))).collect()), window);
        }
        let asked = cx.try_global::<crate::ties::Ties>().and_then(name_facts::Asked::now);
        let mut more = vec![name_facts::sockets(tips, name), name_facts::dropped(data, tips, name)];
        // Where it's drawn in place the window says these itself.
        more.extend(name_facts::unique(data, tips, name, item["kind"].as_str(), asked.as_ref()).into_iter().filter(|g| !place.here || !g[0][0].0.starts_with("Vestigial")));
        more.retain(|g| !g.is_empty());
        view.add(more, window);
    }
    view
}

/// A unique to draw in place.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Here { pub name: String, pub mods: ModLines, /** A Foulborn copy's own lines, and poe.ninja's name for its kind. */ pub foul: Vec<String>, pub kind: Option<String>, /** The level it asks for. */ pub level: Option<f64>, /** These are all the lines a copy has, not those its versions share. */ pub exact: bool, /** The line that was searched for. */ pub lit: Option<String>, /** Lines each of its versions has. */ pub faint: Vec<String> }

/// Reads what the ones below need. Off the window's thread; until then they have nothing.
pub fn prepare(data: &GameData) { read_tips(data); name_facts::prepare(data.is_poe2()); named::read(data.is_poe2()) }
pub fn is_prepared(data: &GameData) -> bool { tips_ready(data).is_some() && named::is_read(data.is_poe2()) }

/// A unique's tooltip in its place among other things, at most `wide`.
pub fn in_place(data: &GameData, of: &Here, wide: f32, window: &Window, cx: &mut App) -> Option<AnyView> {
    tips_ready(data)?;
    let kind = of.kind.as_deref();
    let mut item = if of.foul.is_empty() { unique_json(&of.name, &of.mods.base, &of.mods, kind) } else { foul_json(&of.name, &of.mods, &of.foul, kind) };
    item["exact"] = of.exact.into();
    if let Some(l) = of.level { item["level"] = l.into() }
    let tip = tip_item(&item).unwrap_or_else(|| TipItem { rarity: "UNIQUE", name: of.name.clone(), base: of.mods.base.clone(), ..TipItem::default() });
    let place = Place { max: wide, margin: 10., here: true, ranges: true, tight: false, lit: of.lit.as_deref().map(plain_line), faint: of.faint.iter().map(|l| plain_line(l)).collect() };
    let mut view = read(data, &item, tip, &place, window, cx);
    view.w = wide;
    Some(cx.new(|_| view).into())
}
/// The lines a PoE 2 base has by itself.
pub fn implicits_of(name: &str) -> Vec<String> { name_facts::implicits2(name) }
/// Whether a base has numbers and lines of its own to draw.
pub fn is_gear(data: &GameData, name: &str) -> bool { !name_facts::base_of(data, name).is_empty() }
/// The same for a base with nothing on it.
pub fn base_in_place(data: &GameData, name: &str, wide: f32, window: &Window, cx: &mut App) -> Option<AnyView> {
    let look = Look::new(data.is_poe2(), "NORMAL");
    let groups = name_facts::base_of(data, name);
    if groups.is_empty() { return None }
    let head = Head::read(&TipItem { name: name.to_owned(), ..TipItem::default() }, &look, wide, window);
    let mut view = ItemTip { w: wide.max(MIN.min(wide)), look, head, blocks: vec![], foot: None, strip: None, more: Default::default(), max: wide, live: true };
    let ink = |c: Rgba| if c == DIM { look.label } else if c == FG { look.value } else { c };
    for g in groups {
        let lines = g.into_iter().map(|l| {
            let whole: String = l.iter().map(|p| p.0.as_str()).collect();
            let skill = granted(&whole, look.poe2);
            let kw = super::keywords(look.poe2);
            let spans: Vec<Span> = l.into_iter().flat_map(|(t, c)| kw.line(&t, LINE_FACE, ink(c), skill.as_ref())).collect();
            Rc::new(lay(&spans, LINE_FACE, wide - 2. - 28., false, window))
        }).collect();
        view.blocks.push(Block::Lines(lines));
    }
    Some(cx.new(|_| view).into())
}
/// A PoE 1 gem's; PoE 2's is `GemView`, whose level can be changed. `version`: "20/20c".
pub fn gem_in_place(name: &str, version: Option<&str>, wide: f32, window: &mut Window, cx: &mut App) -> Option<AnyView> { named::gem_here(name, version, wide, window, cx) }

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{game_data, public};
    use woke_core::Game;

    fn said(game: Game, name: &str) -> Vec<String> {
        crate::item_tip::set_data_root(public());
        let data = game_data(game);
        let tips = read_tips(&data).unwrap();
        let info = data.items_by_ref(woke_core::Namespace::Unique, name).unwrap()[0].clone();
        let m = woke_net::related::made::shown_mods(&data, &tips, &info).unwrap_or_default();
        let v = with_numbers(&data, &tips, unique_json(name, &info.unique.as_ref().unwrap().base, &m, None));
        ["properties", "requirements"].iter().flat_map(|k| v[k].as_array().unwrap().clone()).map(|p| format!("{} {}", p["name"].as_str().unwrap(), p.pointer("/values/0/0").and_then(Value::as_str).unwrap_or(""))).collect()
    }

    /// Real uniques of each game: the numbers their mods make of their base.
    #[test]
    fn a_unique_by_name_has_its_numbers() {
        assert_eq!(said(Game::Poe2, "Greentusk"), ["One Hand Sword ", "Physical Damage (18-22) to (31-37)", "Critical Hit Chance 5.00%", "Attacks per Second (1.59-1.67)", "Level 10", "Str 11", "Dex 15"]);
        assert_eq!(said(Game::Poe2, "Atziri's Splendour").last().unwrap(), "Level 65");
        let star = said(Game::Poe1, "Starforge");
        assert!(star.iter().any(|l| l.starts_with("Physical Damage (")) && star.contains(&"Level 67".into()), "{star:?}");
        // The game hides that it has no requirements and no energy shield.
        assert!(said(Game::Poe1, "Tabula Rasa").is_empty());
        assert_eq!(said(Game::Poe1, "Headhunter"), ["Level 40"]);
        // A pool counts with its fixed lines; versions that differ leave out what isn't sure.
        let p = said(Game::Poe1, "Paradoxica");
        assert!(p.iter().any(|l| l.starts_with("Physical Damage (")), "{p:?}");
        assert!(!said(Game::Poe1, "Atziri's Splendour").iter().any(|l| l.starts_with("Armour")));
        // Two copies of its base, and its other base asks for a higher level.
        assert!(said(Game::Poe2, "Thunderstep").iter().any(|l| l.contains(" or ")));
        let data = game_data(Game::Poe2);
        let m = ModLines { base: "Runemastered Vampiric Longsword".into(), ..ModLines::default() };
        let v = with_numbers(&data, &read_tips(&data).unwrap(), unique_json("Agnar", &m.base, &m, None));
        assert_eq!(v["requirements"][0]["values"][0][0], "65");
    }

    #[test]
    fn only_skills_with_a_text_are_named() {
        crate::item_tip::set_data_root(public());
        named::read(false);
        named::read(true);
        let g = granted("Grants Level 25 Blight Skill", false).unwrap();
        assert_eq!((g.name.as_str(), g.of.as_str(), g.level), ("Blight", "Blight", Some((25, 25))));
        let g = granted("Socketed Gems are Supported by Level (1-10) Spell Echo", false).unwrap();
        assert_eq!((g.name.as_str(), g.of.as_str(), g.level), ("Spell Echo", "Spell Echo Support", Some((1, 10))));
        assert_eq!(granted("25% chance to Trigger Level 10 Summon Raging Spirit on Kill", false).unwrap().of, "Summon Raging Spirit");
        assert_eq!(granted("Trigger Decompose every 1.2 metres travelled", true).unwrap().of, "Decompose");
        assert_eq!(granted("Skills Socketed in your Boots are Supported by level 20 Trap", false).unwrap().of, "Trap Support");
        // Skills that no gem has.
        assert_eq!(granted("Triggers Level 20 Death Walk when Equipped", false).map(|g| (g.of, g.triggered)), Some(("Death Walk".into(), true)));
        assert_eq!(granted("Grants Summon Harbinger of Time Skill", false).map(|g| (g.of, g.level)), Some(("Summon Harbinger of Time".into(), None)));
        assert_eq!(granted("Trigger Curtain Call when your Marks Activate", true).unwrap().of, "Curtain Call");
        assert!(granted("Grants 44 Life per Enemy Hit", false).is_none());
        // A support has this name too.
        // One name for two skills: the belt's other mods tell which.
        let storm = |other: &str| granted_on("Grants Skill: Level 12 Storm Caster", &[other.into()], true).map(|g| g.of);
        assert_eq!(storm("Cannot be Chilled").as_deref(), Some("Storm Caster"));
        assert_eq!(storm("+34% to Lightning Resistance").as_deref(), Some("Storm Caster (Lightning)"));
        assert_eq!(storm("+50 to maximum Mana"), None);
        assert_eq!(granted("Grants Skill: Level (1-20) Unleash", true).map(|g| g.level), Some(Some((1, 20))));
    }
}
