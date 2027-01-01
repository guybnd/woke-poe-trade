//! Which of your stash's tabs are read: a template, a set you saved, or your
//! own ticks. The background says what each template picks. From tab-picker.ts.
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

/// By the ids they're saved under, their names and what they do.
pub const TEMPLATES: [(&str, &str, &str); 3] = [
    ("reasonable", "Reasonable", "Special tabs, and tabs named $ or ~price / ~b/o. New tabs that fit join by themselves."),
    ("currency", "Currency only", "The currency tab only."),
    ("league", "This league, all", "Every tab. New tabs join by themselves."),
];
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Tab { pub id: String, pub index: i64, pub name: String, #[serde(rename = "type")] pub kind: String, pub colour: Option<String> }
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Choice { pub template: String, #[serde(default)] pub ids: Vec<String>, #[serde(default, skip_serializing_if = "Option::is_none")] pub set: Option<String> }
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Set { pub name: String, #[serde(default)] pub ids: Vec<String> }
/// What "stash-tab-list" answers.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Tabs { pub league: String, pub tabs: Vec<Tab>, pub fits: std::collections::HashMap<String, Vec<String>>, pub choice: Option<Choice>, pub sets: Vec<Set> }
#[derive(Clone, Debug, PartialEq)]
pub enum Pick { Template(String), Set(String), Mine }

/// The site sends nothing of what is in these.
pub fn unreadable(kind: &str) -> bool { kind == "UniqueStash" }
pub fn is_maps(kind: &str) -> bool { kind == "MapStash" }
fn plain(kind: &str) -> bool { matches!(kind, "NormalStash" | "PremiumStash" | "QuadStash") }

impl Tabs {
    fn known(&self, ids: &[String]) -> HashSet<String> { ids.iter().filter(|i| self.tabs.iter().any(|t| t.id == **i)).cloned().collect() }
    fn fit(&self, template: &str) -> HashSet<String> { self.fits.get(template).into_iter().flatten().cloned().collect() }
    /// What is picked as it opens, and the ticks that go with it.
    pub fn start(&self) -> (Pick, HashSet<String>) {
        match &self.choice {
            None => (Pick::Template("reasonable".into()), self.fit("reasonable")),
            Some(c) if c.template != "custom" => (Pick::Template(c.template.clone()), self.fit(&c.template)),
            Some(c) => (c.set.clone().filter(|s| !s.is_empty() && self.sets.iter().any(|x| x.name == *s)).map_or(Pick::Mine, Pick::Set), self.known(&c.ids)),
        }
    }
    pub fn ticks(&self, p: &Pick, now: &HashSet<String>) -> HashSet<String> {
        match p {
            Pick::Template(t) => self.fit(t),
            Pick::Set(name) => self.sets.iter().find(|s| s.name == *name).map_or_else(HashSet::new, |s| self.known(&s.ids)),
            Pick::Mine => now.clone(),
        }
    }
    /// To save: a template goes with the tabs there are; ticks stay just those.
    pub fn choice_of(&self, p: &Pick, ticked: &HashSet<String>) -> Choice {
        if let Pick::Template(t) = p { return Choice { template: t.clone(), ..Choice::default() } }
        let ids = self.tabs.iter().filter(|t| ticked.contains(&t.id) && !unreadable(&t.kind)).map(|t| t.id.clone()).collect();
        Choice { template: "custom".into(), ids, set: if let Pick::Set(s) = p { Some(s.clone()) } else { None } }
    }
    pub fn shown(&self, typed: &str, of: Kind, ticked: &HashSet<String>) -> Vec<&Tab> {
        let q = typed.trim().to_lowercase();
        self.tabs.iter().filter(|t| (q.is_empty() || t.name.to_lowercase().contains(&q)) && match of { Kind::All => true, Kind::Special => !plain(&t.kind), Kind::Plain => plain(&t.kind), Kind::Ticked => ticked.contains(&t.id) }).collect()
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind { All, Special, Plain, Ticked }
impl Kind { pub const ALL: [(Kind, &str); 4] = [(Kind::All, "All tabs"), (Kind::Special, "Special tabs"), (Kind::Plain, "Normal & quad"), (Kind::Ticked, "Selected")]; }
/// "QuadStash" as "Quad", "DivinationCardStash" as "Divination Card".
pub fn kind_label(kind: &str) -> String {
    let (short, mut out, mut low) = (kind.strip_suffix("Stash").unwrap_or(kind), String::new(), false);
    for c in short.chars() { if low && c.is_ascii_uppercase() { out.push(' ') } low = c.is_ascii_lowercase(); out.push(c) }
    if out.is_empty() { kind.into() } else { out }
}
