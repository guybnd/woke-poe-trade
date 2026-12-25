//! An item's tooltip by its name: its base's numbers with its own mods worked
//! in, its flavour and where it drops, and the same drawn in place, in a window
//! that is about the item. There the skills its lines grant or trigger have
//! their own tooltip under the pointer.
use super::inspect::wrap;
use super::mods::MARGIN;
use super::text::*;
use super::{Block, Head, ItemTip, Look, MAX, MIN, gem, named};
use crate::name_facts;
use crate::related::{read_tips, tips_ready, unique_json};
use gpui::{AnyView, App, Hsla, Rgba, Window, prelude::*};
use serde_json::{Value, json};
use std::rc::Rc;
use woke_core::GameData;
use woke_net::related::made::ModLines;
use woke_net::related::numbers::{Gives, gives, numbers};
use woke_net::related::unique::plain_line;
use woke_net::related::Tips;
use woke_net::table::tip::{TipItem, tip_item};
use woke_ui::theme::*;

/// How a tooltip is laid out, and what of it is marked.
pub(crate) struct Place {
    pub max: f32,
    margin: f32,
    /// Drawn in place, where the pointer reaches its words.
    here: bool,
    poe2: bool,
    lit: Option<String>,
    faint: Vec<String>,
}
impl Default for Place { fn default() -> Place { Place { max: MAX, margin: MARGIN, here: false, poe2: false, lit: None, faint: vec![] } } }
impl Place {
    pub fn margin(&self) -> f32 { self.margin }
    /// What the lines of its mods have.
    pub fn middle(&self) -> f32 { self.max - 2. - 12. - 2. * self.margin }
    pub fn shade(&self, line: &str) -> Option<Rgba> { self.lit.as_ref().filter(|l| *l == line).map(|_| GOLD_HI) }
    pub fn faint(&self, line: &str) -> bool { self.faint.iter().any(|l| l == line) }
    pub fn skill(&self, line: &str) -> Option<Granted> { if self.here { granted(line, self.poe2) } else { None } }
}

/// A skill a line of an item grants, triggers or supports with.
#[derive(Clone, Debug, PartialEq)]
pub struct Granted { /** As the line says it. */ pub name: String, /** Its gem or skill in the data. */ pub of: String, /** The least and most level it comes at. */ pub level: Option<(u32, u32)>, pub poe2: bool }
impl Granted {
    pub(crate) fn span(&self, color: Rgba) -> Span { Span { under: Some(Hsla::from(Rgba { a: 0.7, ..color })), skill: Some(Rc::new(self.clone())), ..span(self.name.as_str(), LINE_FACE, color) } }
}
/// The skill of a line, where there is something to say of it. Nothing until the gems' files are read.
pub fn granted(line: &str, poe2: bool) -> Option<Granted> {
    let Gives { level, rest, supports } = gives(line)?;
    let words: Vec<&str> = rest.split(' ').collect();
    // The longest that is a name: "Summon Raging Spirit on Kill".
    (1..=words.len()).rev().find_map(|n| {
        let name = words[..n].join(" ").trim_end_matches([',', '.']).to_string();
        let support = format!("{name} Support");
        let of = supports.then_some(support).into_iter().chain([name.clone()]).find(|t| named::knows(t, poe2))?;
        Some(Granted { name, of, level, poe2 })
    })
}
/// The whole tooltip of a skill an item gives: at the level it gives it, and what quality adds.
pub fn skill_card(g: &Granted, window: &mut Window, cx: &mut App) -> Option<AnyView> {
    let view = if g.poe2 {
        let level = g.level.map(|l| json!([{ "name": "Level", "values": [[l.1.to_string(), 0]] }]));
        cx.new_opt(gem::GemView::read(&json!({ "frameType": 4, "typeLine": g.of, "properties": level }), window))?
    } else { named::skill_by_name(g, window, cx)? };
    Some(wrap(view, g.poe2, cx))
}
trait NewOpt { fn new_opt<V: Render>(&mut self, v: Option<V>) -> Option<AnyView>; }
impl NewOpt for App { fn new_opt<V: Render>(&mut self, v: Option<V>) -> Option<AnyView> { v.map(|v| self.new(|_| v).into()) } }

/// A unique by its name, with what its mods make of its base worked in.
fn with_numbers(data: &GameData, tips: &Tips, mut item: Value) -> Value {
    let (Some(name), Some(base)) = (item["name"].as_str(), item["baseType"].as_str().filter(|b| !b.is_empty())) else { return item };
    let lines = |key: &str| item[key].as_array().into_iter().flatten().filter_map(|l| l.as_str().or(l["description"].as_str())).map(String::from).collect::<Vec<_>>();
    let explicits = lines("explicitMods");
    let mut mods = [lines("implicitMods"), explicits.clone()].concat();
    let plain = name.strip_prefix("Foulborn ").unwrap_or(name);
    mods.extend(tips.uniques.get(name).or(tips.uniques.get(plain)).into_iter().flat_map(|t| t.h.clone()));
    let level = item["level"].as_f64().or_else(|| level_of(tips, name, plain, &explicits));
    let (own, class) = name_facts::numbers_of(data, base);
    let n = numbers(&own, &mods, level, data.is_poe2());
    let class = class.map(|c| json!({ "name": c, "values": [], "displayMode": 0 }));
    item["properties"] = class.into_iter().chain(n.properties).collect();
    item["requirements"] = n.requirements.into();
    item
}
/// The level its version asks for: the one with these lines, else what they all ask.
fn level_of(tips: &Tips, name: &str, plain: &str, explicits: &[String]) -> Option<f64> {
    if let Some(u) = tips.poe2.get(plain) { return u.level }
    let rows = &tips.uniques.get(name).or(tips.uniques.get(plain))?.v;
    let first = rows.iter().find(|r| r.e == explicits).or(rows.first())?.l;
    first.filter(|_| rows.iter().any(|r| r.e == explicits) || rows.iter().all(|r| r.l == first))
}

/// What `bare` shows of a listing's item, or of one by its name.
pub(super) fn read(data: &GameData, item: &Value, tip: TipItem, place: &Place, window: &Window, cx: &App) -> ItemTip {
    let (Some(name), Some(tips)) = (item["name"].as_str().filter(|_| item["byName"] == true), tips_ready(data)) else { return ItemTip::read(data, item, tip, place, window) };
    let mut view = ItemTip::read(data, &with_numbers(data, tips, item.clone()), tip, place, window);
    {
        let flavour = name_facts::flavour(data, tips, name);
        if !flavour.is_empty() {
            let face = Face { size: 14., ..DESC_FACE };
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
pub struct Here { pub name: String, pub mods: ModLines, /** The level it asks for. */ pub level: Option<f64>, /** The line that was searched for. */ pub lit: Option<String>, /** Lines each of its versions has. */ pub faint: Vec<String> }

/// Reads what the ones below need. Off the window's thread; until then they have nothing.
pub fn prepare(data: &GameData) { read_tips(data); named::read(data.is_poe2()) }
pub fn is_prepared(data: &GameData) -> bool { tips_ready(data).is_some() && named::is_read(data.is_poe2()) }

/// A unique's tooltip in its place among other things, at most `wide`.
pub fn in_place(data: &GameData, of: &Here, wide: f32, window: &Window, cx: &mut App) -> Option<AnyView> {
    tips_ready(data)?;
    let mut item = unique_json(&of.name, &of.mods.base, &of.mods, None);
    if let Some(l) = of.level { item["level"] = l.into() }
    let tip = tip_item(&item).unwrap_or_else(|| TipItem { rarity: "UNIQUE", name: of.name.clone(), base: of.mods.base.clone(), ..TipItem::default() });
    let place = Place { max: wide, margin: 10., here: true, poe2: data.is_poe2(), lit: of.lit.as_deref().map(plain_line), faint: of.faint.iter().map(|l| plain_line(l)).collect() };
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
    let mut view = ItemTip { w: wide.max(MIN.min(wide)), look, head, blocks: vec![], foot: None, strip: None, max: wide };
    let ink = |c: Rgba| if c == DIM { look.label } else if c == FG { look.value } else { c };
    for g in groups {
        let lines = g.into_iter().map(|l| {
            let whole: String = l.iter().map(|p| p.0.as_str()).collect();
            let skill = granted(&whole, look.poe2);
            let kw = super::keywords(look.poe2);
            let spans: Vec<Span> = l.into_iter().flat_map(|(t, c)| match skill.as_ref().and_then(|s| Some((s, t.split_once(&s.name)?))) {
                Some((s, (a, b))) => [kw.spans(a, LINE_FACE, ink(c)), vec![s.span(ink(c))], kw.spans(b, LINE_FACE, ink(c))].concat(),
                None => kw.spans(&t, LINE_FACE, ink(c)),
            }).collect();
            Rc::new(lay(&spans, LINE_FACE, wide - 2. - 28., false, window))
        }).collect();
        view.blocks.push(Block::Lines(lines));
    }
    Some(cx.new(|_| view).into())
}
/// A PoE 1 gem's; PoE 2's is `GemView`, whose level can be changed. `version`: "20/20c".
pub fn gem_in_place(name: &str, version: &str, wide: f32, window: &mut Window, cx: &mut App) -> Option<AnyView> { named::gem_here(name, version, wide, window, cx) }

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::public;
    use woke_core::Game;

    fn said(game: Game, name: &str) -> Vec<String> {
        crate::item_tip::set_data_root(public());
        let data = GameData::load(&public(), game).unwrap();
        let tips = read_tips(&data).unwrap();
        let info = data.items_by_ref(woke_core::Namespace::Unique, name).unwrap()[0].clone();
        let m = woke_net::related::made::shown_mods(&data, tips, &info).unwrap();
        let v = with_numbers(&data, tips, unique_json(name, &m.base, &m, None));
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
        assert!(granted("Grants 44 Life per Enemy Hit", false).is_none() && granted("Trigger Curtain Call when your Marks Activate", true).is_none());
    }
}
