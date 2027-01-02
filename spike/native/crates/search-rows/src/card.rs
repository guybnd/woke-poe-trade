//! A card: one row of the results, and what the side shows while it's picked.
use serde::Serialize;
use woke_core::js::{ser_num, ser_opt};

fn no(b: &bool) -> bool { !*b }

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Card {
    /// Unique among all results: "boss:The Shaper".
    pub id: String,
    /// The heading it goes under: "Answer", "Bosses". Cards of one group stand together.
    pub group: String,
    pub name: String,
    /// The line under the name.
    pub sub: String,
    /// A Font Awesome class ("fas fa-store"), or a picture's address.
    pub icon: String,
    /// The side's title, when it isn't the name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    pub sections: Vec<Section>,
    /// Buttons; Enter presses the first.
    pub actions: Vec<Action>,
    /// The item whose tooltip the row shows. A row named exactly like an item needs none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tip: Option<Tip>,
    /// Named like an item but none, and why: no tooltip.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub not_item: Option<String>,
    /// It is an item: the side has an item's buttons, and their keys work on it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub item: Option<CardItem>,
}

impl Card {
    pub fn new(id: impl Into<String>, group: impl Into<String>, name: impl Into<String>, sub: impl Into<String>, icon: impl Into<String>) -> Card {
        Card { id: id.into(), group: group.into(), name: name.into(), sub: sub.into(), icon: icon.into(), ..Card::default() }
    }
    pub fn title(self, title: impl Into<String>) -> Card { Card { title: Some(title.into()), ..self } }
    pub fn tip(self, tip: Tip) -> Card { Card { tip: Some(tip), ..self } }
    pub fn section(mut self, s: Section) -> Card { self.sections.push(s); self }
    pub fn sections(mut self, s: impl IntoIterator<Item = Section>) -> Card { self.sections.extend(s); self }
    pub fn action(mut self, a: Action) -> Card { self.actions.push(a); self }
    pub fn actions(mut self, a: impl IntoIterator<Item = Action>) -> Card { self.actions.extend(a); self }
}

/// An item by name, for its tooltip and picture.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Tip {
    pub name: String,
    /// poe.ninja's word for what it is, for a name that is two things: "UniqueArmour", "SkillGem".
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// Which version, as poe.ninja has it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variant: Option<String>,
    /// Every price it sells for, where that isn't one.
    #[serde(skip)]
    pub prices: Vec<f64>,
    /// A tooltip of the card's own, for what the game's data has none for (a map's cards).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub own: Option<OwnTip>,
    /// One item with mods of its own, such as a sold rare: its tooltip shows them.
    #[serde(skip)]
    pub whole: Option<Whole>,
}
/// `item`: as the trade site sends a listing's `item`. `text`: as the game copies it, for its menu; empty: it has none.
#[derive(Clone, Debug, PartialEq)]
pub struct Whole { pub item: std::sync::Arc<serde_json::Value>, pub text: String }
impl Tip {
    pub fn whole(self, item: std::sync::Arc<serde_json::Value>, text: impl Into<String>) -> Tip { Tip { whole: Some(Whole { item, text: text.into() }), ..self } }
    pub fn of(name: impl Into<String>) -> Tip { Tip { name: name.into(), ..Tip::default() } }
    pub fn kind(self, kind: impl Into<String>) -> Tip { Tip { kind: Some(kind.into()), ..self } }
}
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct OwnTip {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base: Option<String>,
    /// A quest item, in the game's frame for them: its flavour text, and its picture.
    #[serde(skip_serializing_if = "no")]
    pub quest: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub art: Option<String>,
    pub sections: Vec<Vec<String>>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CardItem {
    pub name: String,
    /// "ITEM", "UNIQUE", "GEM", "DIVINATION_CARD".
    pub namespace: String,
    /// A search on the trade site; none without a league.
    pub trade: Option<String>,
    pub wiki: String,
    pub db: String,
    /// What the database site's button says: "poe2db".
    pub db_name: String,
}

/// A part of the side. Its fields are drawn in this order.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Section {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// Number boxes that write the search again.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub fields: Vec<Field>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub rows: Vec<Row>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub text: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub table: Option<Table>,
    /// An item's own tooltip, in place.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tip: Option<Tip>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<Sort>,
}
impl SortBy { pub fn new(label: impl Into<String>, search: impl Into<String>, active: bool) -> SortBy { SortBy { label: label.into(), search: search.into(), active } } }
impl Section {
    pub fn sort(self, options: Vec<SortBy>) -> Section { Section { sort: Some(Sort { options }), ..self } }
    pub fn rows(rows: Vec<Row>) -> Section { Section { rows, ..Section::default() } }
    pub fn text(text: Vec<String>) -> Section { Section { text, ..Section::default() } }
    pub fn tip(tip: Tip) -> Section { Section { tip: Some(tip), ..Section::default() } }
    pub fn field(field: Field) -> Section { Section { fields: vec![field], ..Section::default() } }
    pub fn line(text: impl Into<String>) -> Section { Section::text(vec![text.into()]) }
    pub fn table(table: Table) -> Section { Section { table: Some(table), ..Section::default() } }
    pub fn label(self, label: impl Into<String>) -> Section { Section { label: Some(label.into()), ..self } }
}

/// A line of the side. One about an item shows its picture, tooltip and menu.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Row {
    pub label: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    /// A price in chaos, shown in the player's unit.
    #[serde(skip_serializing_if = "Option::is_none", serialize_with = "ser_opt")]
    pub chaos: Option<f64>,
    /// The dearest of its versions, when `chaos` is the cheapest: "50 to 2,247".
    #[serde(skip_serializing_if = "Option::is_none", serialize_with = "ser_opt")]
    pub high: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub item: Option<Tip>,
    #[serde(skip_serializing_if = "no")]
    pub dim: bool,
    /// `chaos` is one item's price: under 1c it reads "1 div / 12,000". Not for totals.
    #[serde(skip_serializing_if = "no")]
    pub bulk: bool,
    /// A small button at its end.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<Action>,
    /// A dim word before the price: "1 in 22".
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// Named like an item but none, and why.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub not_item: Option<String>,
}
impl Row {
    pub fn new(label: impl Into<String>) -> Row { Row { label: label.into(), ..Row::default() } }
    pub fn value(self, v: impl Into<String>) -> Row { Row { value: Some(v.into()), ..self } }
    pub fn chaos(self, chaos: impl Into<Option<f64>>) -> Row { Row { chaos: chaos.into(), ..self } }
    pub fn item(self, name: impl Into<String>) -> Row { Row { item: Some(Tip::of(name)), ..self } }
    pub fn tip(self, tip: Tip) -> Row { Row { item: Some(tip), ..self } }
    pub fn note(self, note: impl Into<String>) -> Row { Row { note: Some(note.into()), ..self } }
    pub fn action(self, a: Action) -> Row { Row { action: Some(a), ..self } }
    pub fn dim(self) -> Row { Row { dim: true, ..self } }
    pub fn bulk(self) -> Row { Row { bulk: true, ..self } }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Table {
    pub head: Vec<Head>,
    /// The column a row's price goes in.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price_at: Option<usize>,
    pub rows: Vec<TableRow>,
    /// Every column after the first is numbers, set right, on one line.
    #[serde(skip_serializing_if = "no")]
    pub numeric: bool,
    /// Rows from here on wait behind a button with this name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fold: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fold_label: Option<String>,
}
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum Head {
    Text(String),
    /// `title`: the whole wording on hover; `sub`: a small line under it.
    Full { #[serde(skip_serializing_if = "Option::is_none")] pre: Option<String>, text: String, #[serde(skip_serializing_if = "Option::is_none")] title: Option<String>, #[serde(skip_serializing_if = "Option::is_none")] sub: Option<String> },
}
impl From<&str> for Head { fn from(s: &str) -> Head { Head::Text(s.into()) } }
impl From<String> for Head { fn from(s: String) -> Head { Head::Text(s) } }

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct TableRow {
    /// The gem level it's about.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub level: Option<u32>,
    pub cells: Vec<Cell>,
    #[serde(skip_serializing_if = "Option::is_none", serialize_with = "ser_opt")]
    pub chaos: Option<f64>,
    /// Every tier of the row's mod, best first: a click opens them under it.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub ladder: Vec<Rung>,
}
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum Cell {
    Text(String),
    /// `hi`: it steps up from the row above.
    Full { text: String, #[serde(skip_serializing_if = "Option::is_none")] sub: Option<String>, #[serde(skip_serializing_if = "Vec::is_empty")] items: Vec<CellItem>, #[serde(skip_serializing_if = "no")] hi: bool },
}
impl From<&str> for Cell { fn from(s: &str) -> Cell { Cell::Text(s.into()) } }
impl From<String> for Cell { fn from(s: String) -> Cell { Cell::Text(s) } }
impl Cell {
    pub fn items(items: Vec<CellItem>) -> Cell { Cell::Full { text: String::new(), sub: None, items, hi: false } }
    pub fn item(name: &str) -> Cell { Cell::items(vec![CellItem { name: name.into(), label: name.into() }]) }
    pub fn sub(text: impl Into<String>, sub: Option<String>) -> Cell { Cell::Full { text: text.into(), sub, items: vec![], hi: false } }
}
impl TableRow { pub fn new(cells: Vec<Cell>) -> TableRow { TableRow { cells, ..TableRow::default() } } }
impl Table { pub fn new(head: &[&str], rows: Vec<TableRow>) -> Table { Table { head: head.iter().map(|h| (*h).into()).collect(), rows, ..Table::default() } } }
/// An item named short in a cell: "Clear" for Clear Oil.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CellItem { pub name: String, pub label: String }
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Rung {
    pub tier: u32,
    #[serde(serialize_with = "ser_num")] pub min: f64,
    #[serde(serialize_with = "ser_num")] pub max: f64,
    #[serde(skip_serializing_if = "Option::is_none")] pub level: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")] pub label: Option<String>,
    /// A line of two numbers ("1–4 to 40–43"); min and max are then averages.
    #[serde(skip_serializing_if = "Option::is_none")] pub text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", serialize_with = "ser_opt")] pub weight: Option<f64>,
}

/// A switch under a list: each choice searches for what sorts it so.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Sort { pub options: Vec<SortBy> }
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SortBy { pub label: String, pub search: String, #[serde(skip_serializing_if = "no")] pub active: bool }

/// A number box ("Max level"). Its search is written again with the number in the place of `{n}`; emptied, `without` is searched.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Field { pub label: String, #[serde(serialize_with = "ser_opt")] pub value: Option<f64>, pub max: u32, pub with: String, pub without: String }

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Action { pub label: String, #[serde(flatten)] pub does: Does }
/// What a button does.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Does {
    /// Opens a page in the player's own browser.
    Url(String),
    Copy(String),
    /// Puts this in the box.
    Search(String),
    /// Searches the trade site for a captured beast.
    Trade(String),
    /// Opens a tool's window, by its kind.
    Tool(String),
    /// Opens something saved in its tool.
    Open { tool: String, id: String },
    /// A price check of this item text, as if copied in the game.
    PriceCheck(String),
    /// A price check of an item by name.
    CheckItem { name: String, namespace: String },
    /// Looks up what a unique sells for unidentified.
    CheckUnid(String),
    /// Searches the stash in the game.
    Stash(String),
}
impl Action {
    pub fn new(label: impl Into<String>, does: Does) -> Action { Action { label: label.into(), does } }
    pub fn url(label: impl Into<String>, url: impl Into<String>) -> Action { Action::new(label, Does::Url(url.into())) }
    pub fn copy(label: impl Into<String>, text: impl Into<String>) -> Action { Action::new(label, Does::Copy(text.into())) }
    pub fn search(label: impl Into<String>, text: impl Into<String>) -> Action { Action::new(label, Does::Search(text.into())) }
    pub fn tool(label: impl Into<String>, kind: impl Into<String>) -> Action { Action::new(label, Does::Tool(kind.into())) }
    pub fn open(label: impl Into<String>, tool: impl Into<String>, id: impl Into<String>) -> Action { Action::new(label, Does::Open { tool: tool.into(), id: id.into() }) }
    pub fn stash(label: impl Into<String>, text: impl Into<String>) -> Action { Action::new(label, Does::Stash(text.into())) }
}
