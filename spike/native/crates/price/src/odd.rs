//! Checks that aren't a price: a quest item, and an item the data doesn't know
//! yet, searched by its name alone. English item text only.
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use std::collections::HashMap;

// ---- quest items ----

#[derive(Debug, Clone, Default, Deserialize)]
pub struct Way { pub act: Option<String>, pub quest: Option<String>, pub from: Option<String>, pub log: Option<Vec<String>> }
#[derive(Debug, Clone, Default, Deserialize)]
pub struct QuestItem {
    pub name: String,
    pub flavour: Option<String>,
    /// What it gives.
    pub does: Option<String>,
    pub r#use: Option<String>,
    pub art: Option<String>,
    #[serde(default)]
    pub ways: Vec<Way>,
}
#[derive(Debug)]
pub struct QuestTable(HashMap<String, QuestItem>);
impl QuestTable {
    pub fn read(json: &str) -> Result<QuestTable, String> {
        Ok(QuestTable(quest_items(json)?.into_iter().map(|i| (i.name.to_lowercase(), i)).collect()))
    }
    pub fn find(&self, name: &str) -> Option<&QuestItem> { self.0.get(&name.trim().to_lowercase()) }
}

/// Every quest item of a game's file.
pub fn quest_items(json: &str) -> Result<Vec<QuestItem>, String> {
    #[derive(Deserialize)]
    struct File { items: Vec<QuestItem> }
    serde_json::from_str::<File>(json).map(|f| f.items).map_err(|e| e.to_string())
}

/// The name of a copied quest item.
pub fn quest_name(text: &str) -> Option<String> {
    let mut lines = text.lines().skip_while(|l| l.strip_prefix("Rarity: Quest").is_none_or(|rest| !rest.trim().is_empty()));
    lines.next()?;
    let name = lines.next()?.trim();
    (!name.is_empty() && !name.starts_with("--")).then(|| name.to_string())
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Section {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<&'static str>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub rows: Vec<(String, String)>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub text: Vec<String>,
}
/// The card's parts under the item's own tooltip.
pub fn quest_sections(q: &QuestItem) -> Vec<Section> {
    let head = |w: &Way| [&w.act, &w.quest].into_iter().flatten().filter(|s| !s.is_empty()).cloned().collect::<Vec<_>>().join(" \u{b7} ");
    let mut out = vec![];
    let mut add = |label, rows: Vec<(String, String)>, text: Vec<String>| if !rows.is_empty() || !text.is_empty() { out.push(Section { label, rows, text }) };
    let row = |l: &str, v: &Option<String>| v.as_ref().map(|v| (l.to_string(), v.clone()));
    add(None, [row("Does", &q.does), row("Use", &q.r#use)].into_iter().flatten().collect(), vec![]);
    match &q.ways[..] {
        [] => {}
        [w] => {
            let place = (w.act.is_some() || w.quest.is_some()).then(|| (if w.quest.is_some() { "Quest" } else { "Act" }.to_string(), head(w)));
            add(None, row("Where from", &w.from).into_iter().chain(place).collect(), vec![]);
            add(Some("Quest log"), vec![], w.log.clone().unwrap_or_default());
        }
        ways if ways.iter().all(|w| w.quest.is_none() && w.from.is_none() && w.log.is_none()) => {
            let acts: Vec<&str> = ways.iter().map(|w| w.act.as_deref().map_or("?", |a| a.strip_prefix("Act ").unwrap_or(a))).collect();
            add(None, vec![("Acts".into(), acts.join(", "))], vec![]);
        }
        ways => add(Some("Where from"), ways.iter().map(|w| {
            let label = head(w);
            let value = w.from.clone().or_else(|| w.log.as_ref()?.first().cloned()).unwrap_or_default();
            (if label.is_empty() { "Elsewhere".into() } else { label }, value)
        }).collect(), vec![]),
    }
    if q.ways.iter().any(|w| w.from.is_some()) { add(None, vec![], vec!["Where from: the PoE wiki. The rest: the game files.".into()]) }
    out
}

// ---- new items ----

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind { Stack, Gem }
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct NewItem {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub r#type: String,
    /// "unique", or "nonunique" for a rare's base.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rarity: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<Kind>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub foulborn: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub vestigial: bool,
    /// "<Known Gem> of <Something>": nothing the trade site could find.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub transfigured: bool,
}

fn looks_transfigured(name: &str, known: impl Fn(&str) -> bool) -> bool {
    !known(name) && name.rfind(" of ").is_some_and(|at| at > 0 && known(&name[..at]))
}

impl NewItem {
    pub fn read(text: &str, known_gem: impl Fn(&str) -> bool) -> Option<NewItem> {
        const CANNOT_USE: &str = "You cannot use this item. Its stats will be ignored";
        let text = text.replace("\r\n", "\n");
        let mut sections = text.split("--------").map(|s| s.split('\n').map(str::trim).filter(|l| !l.is_empty()).collect::<Vec<_>>());
        let mut head = sections.next()?;
        // An item the character can't use names itself in the next block.
        if head.contains(&CANNOT_USE) {
            head.retain(|l| *l != CANNOT_USE);
            head.extend(sections.next().unwrap_or_default());
        }
        let at = head.iter().position(|l| l.starts_with("Rarity: "))?;
        let plain = |s: &str| s.strip_prefix("Superior ").unwrap_or(s).to_string();
        let item = match (&head[at]["Rarity: ".len()..], &head[at + 1..]) {
            ("Unique", [name, base]) => NewItem { name: Some(name.to_string()), r#type: base.to_string(), rarity: Some("unique"), ..Default::default() },
            ("Unique", [base]) => NewItem { r#type: base.to_string(), rarity: Some("unique"), ..Default::default() },
            ("Rare", [_, base]) => NewItem { r#type: base.to_string(), rarity: Some("nonunique"), ..Default::default() },
            ("Currency" | "Divination Card", [name]) => return Some(NewItem { r#type: name.to_string(), kind: Some(Kind::Stack), ..Default::default() }),
            ("Gem", [name]) => {
                let name = plain(name);
                let transfigured = looks_transfigured(&name, known_gem);
                return Some(NewItem { r#type: name, kind: Some(Kind::Gem), transfigured, ..Default::default() });
            }
            // A magic item's name carries its affixes, so it can't be searched by name.
            ("Normal", [name]) => return Some(NewItem { r#type: plain(name), ..Default::default() }),
            _ => return None,
        };
        Some(item.unmark())
    }
    /// The trade site names these without the word, and finds them by a filter.
    fn unmark(mut self) -> NewItem {
        if let Some(n) = self.name.as_ref().and_then(|n| n.strip_prefix("Foulborn ")) { (self.name, self.foulborn) = (Some(n.to_string()), true) }
        if let Some(t) = self.r#type.strip_prefix("Vestigial ") { (self.r#type, self.vestigial) = (t.to_string(), true) }
        self
    }
    /// What the search leaves out, and what the next data update brings.
    pub fn note(&self) -> &'static str {
        match self.kind {
            _ if self.transfigured => "New gem: no price until the next data update.",
            Some(Kind::Stack) => "New item. Searched single listings by name. Bulk exchange and poe.ninja prices come with the next item data update.",
            Some(Kind::Gem) => "New gem. Searched by name only. Level and quality filters come with the next item data update.",
            None => "New item. Searched by name only. Mod filters come with the next item data update.",
        }
    }
    pub fn note_short(&self) -> &'static str { if self.transfigured { "No price yet" } else { "Searched by name" } }

    fn fields(&self) -> Map<String, Value> {
        let (mut filters, mut misc, mut out) = (Map::new(), Map::new(), Map::new());
        if let Some(r) = self.rarity { filters.insert("type_filters".into(), json!({ "filters": { "rarity": { "option": r } } })); }
        for (on, key) in [(self.foulborn, "foulborn_item"), (self.vestigial, "vestigial")] { if on { misc.insert(key.into(), json!({ "option": "true" })); } }
        if !misc.is_empty() { filters.insert("misc_filters".into(), json!({ "filters": misc })); }
        if let Some(n) = &self.name { out.insert("name".into(), n.as_str().into()); }
        out.insert("type".into(), self.r#type.as_str().into());
        out.insert("filters".into(), filters.into());
        out
    }
    fn request(&self, stats: bool) -> Value {
        let mut query = Map::from_iter([("status".to_string(), json!({ "option": "online" }))]);
        query.extend(self.fields());
        if stats { query.insert("stats".into(), json!([{ "type": "and", "filters": [] }])); }
        json!({ "query": query, "sort": { "price": "asc" } })
    }
    /// The search, laid out for PoE 1.
    pub fn body(&self) -> Value { self.request(true) }
    /// What the trade site's own page is opened with.
    pub fn link_body(&self) -> Value { self.request(false) }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn read(text: &str) -> Option<NewItem> { NewItem::read(text, |n| n == "Ice Nova") }

    #[test]
    fn quest_names() {
        assert_eq!(quest_name("Item Class: Quest Items\r\nRarity: Quest\r\nBaleful Gem\r\n--------\r\n").as_deref(), Some("Baleful Gem"));
        assert_eq!(quest_name("Rarity: Quest\n--------\n"), None);
        assert_eq!(quest_name("Rarity: Rare\nX\n"), None);
    }
    #[test]
    fn quest_cards() {
        let t = QuestTable::read(include_str!("../../../../../renderer/public/data/quest-items.json")).unwrap();
        let s = quest_sections(t.find("baleful gem ").unwrap());
        assert_eq!(s[0].rows, [("Quest".to_string(), "Act 2 \u{b7} The Root of the Problem".to_string())]);
        assert_eq!((s[1].label, s[1].text.len()), (Some("Quest log"), 4));
        assert!(quest_sections(t.find("Book of Skill").unwrap()).iter().flat_map(|s| &s.rows).any(|(l, v)| l == "Acts" && v.contains(", ")));
        let t = QuestTable::read(include_str!("../../../../../renderer/public/data/poe2/quest-items.json")).unwrap();
        let s = quest_sections(t.find("Book of Specialisation").unwrap());
        assert!(s.iter().any(|s| s.label == Some("Where from") && s.rows.contains(&("Act 1".into(), "Drops from The Crowbell.".into()))));
        assert_eq!(s.last().unwrap().text, ["Where from: the PoE wiki. The rest: the game files."]);
    }
    #[test]
    fn new_uniques_and_gems() {
        let q = read("Item Class: Gloves\nRarity: Unique\nFoulborn Veilwoven Grasp\nVestigial Vaal Gauntlets\n--------\nArmour: 120").unwrap();
        assert_eq!((q.name.as_deref(), q.r#type.as_str(), q.foulborn, q.vestigial), (Some("Veilwoven Grasp"), "Vaal Gauntlets", true, true));
        assert_eq!(q.body(), json!({ "query": { "status": { "option": "online" }, "name": "Veilwoven Grasp", "type": "Vaal Gauntlets",
            "filters": { "type_filters": { "filters": { "rarity": { "option": "unique" } } }, "misc_filters": { "filters": { "foulborn_item": { "option": "true" }, "vestigial": { "option": "true" } } } },
            "stats": [{ "type": "and", "filters": [] }] }, "sort": { "price": "asc" } }));
        assert!(read("Rarity: Gem\nSuperior Ice Nova of Snowfall").unwrap().transfigured);
        assert!(!read("Rarity: Gem\nSpark of Life").unwrap().transfigured);
        assert_eq!(read("Rarity: Magic\nBig Thing of Stuff"), None);
        assert_eq!(read("Rarity: Rare\nOnly Name"), None);
    }
    #[test]
    fn an_item_you_cannot_use_names_itself_later() {
        let q = read("Item Class: X\nRarity: Rare\nYou cannot use this item. Its stats will be ignored\n--------\nDoom Grip\nNew Gloves\n--------\n").unwrap();
        assert_eq!((q.r#type.as_str(), q.rarity), ("New Gloves", Some("nonunique")));
    }
}
