//! The mechanics of each game: what they drop, by which items' prices, the
//! places and voices they're known by, and the words about them. The tables are
//! today's app's (goldens/mechanics writes them).
use regex::Regex;
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::LazyLock;

/// A table's own search in names, ready at its first use.
#[derive(Debug, Deserialize)]
#[serde(try_from = "String")]
pub struct Names(Regex);
impl TryFrom<String> for Names {
    type Error = regex::Error;
    fn try_from(s: String) -> Result<Names, regex::Error> { Regex::new(&s).map(Names) }
}
impl Names { pub fn regex(&self) -> &Regex { &self.0 } pub fn has(&self, name: &str) -> bool { self.0.is_match(name) } }

/// What the kinds of a group go by.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Of { /** A beast's family. Its group stands beside its name. */ Beast, /** The tribe in a Tattoo's name. */ Tribe }
/// A beast's family, a Tattoo's tribe.
#[derive(Debug, Deserialize)]
pub struct Kind { pub id: String, pub label: String, /** A picture of the app's own, or an item whose picture it has. */ #[serde(default)] pub icon: Option<String>, #[serde(default)] pub item: Option<String> }
/// Items priced under one heading.
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct Group {
    pub label: String,
    /// poe.ninja's words for what they are. None: whatever it files them under.
    pub types: Option<Vec<String>>,
    #[serde(rename = "match")]
    pub names: Option<Names>,
    /// The price is of so many: lifeforce trades by the hundred.
    pub unit: Option<f64>,
    pub limit: Option<usize>,
    /// These prices can't be held against each other, so none is best.
    pub unranked: bool,
    /// Of a name with several prices the cheapest shows.
    pub cheapest: bool,
    /// A word beside some names: the vendor, the colour.
    pub tags: HashMap<String, String>,
    /// Left out of a long name in its row.
    pub cut: Option<String>,
    pub kinds: Vec<Kind>,
    pub of: Option<Of>,
}
/// When it comes up by itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Seen { Zone, Boss, Npc, None }
/// Where else to go for it, by its page in Settings.
#[derive(Debug, Deserialize)]
pub struct Also { pub text: String, pub go: String, pub page: String }
/// What the settings page says of it.
#[derive(Debug, Deserialize)]
pub struct Guide { pub kind: Seen, pub gets: String, pub when: Vec<String>, #[serde(default)] pub gap: Option<String>, #[serde(default)] pub tool: Option<Also> }
#[derive(Debug, Deserialize)]
pub struct Mechanic {
    pub id: String,
    pub label: String,
    /// Font Awesome's, when none of its pictures is there.
    pub sign: String,
    /// Items whose picture stands for it, the first the game has; else a picture of the app's own.
    pub items: Vec<String>,
    #[serde(default)]
    pub icon: Option<String>,
    pub groups: Vec<Group>,
    /// Its scarabs and its Thread.
    #[serde(default)]
    pub scarabs: Option<Names>,
    pub tips: Vec<String>,
    #[serde(default)]
    pub zone: Option<Names>,
    /// The league's own: never what a new window opens on.
    #[serde(default)]
    pub league: bool,
    /// The icon's card has the top of every group.
    #[serde(default)]
    pub all: bool,
    pub guide: Guide,
}
/// The settings page's list, in its order.
#[derive(Debug, Deserialize)]
pub struct Heading { pub label: String, pub kinds: Vec<Seen> }
#[derive(Debug, Deserialize)]
pub struct Page { pub kinds: HashMap<Seen, String>, pub groups: Vec<Heading> }
#[derive(Debug, Deserialize)]
struct Beasts { group: String, family: String, names: Vec<String> }
#[derive(Debug, Deserialize)]
pub struct Table {
    pub mechanics: Vec<Mechanic>,
    /// Who speaks when it's near, as the log writes the name.
    pub speakers: HashMap<String, String>,
    /// Expedition's vendors among them.
    pub vendors: HashMap<String, String>,
    pub page: Page,
    #[serde(default)]
    beasts: Vec<Beasts>,
    /// Betrayal's, with their short words.
    #[serde(default)]
    pub divisions: Vec<(String, String)>,
    /// Who there is, and what each gives in each division.
    #[serde(default)]
    pub members: Vec<(String, [String; 4])>,
}

static ONE: LazyLock<Table> = LazyLock::new(|| serde_json::from_str(include_str!("../data/poe1.json")).expect("PoE 1's mechanics"));
static TWO: LazyLock<Table> = LazyLock::new(|| serde_json::from_str(include_str!("../data/poe2.json")).expect("PoE 2's mechanics"));
pub fn table(poe2: bool) -> &'static Table { if poe2 { &TWO } else { &ONE } }

impl Table {
    pub fn find(&self, id: &str) -> Option<&Mechanic> { self.mechanics.iter().find(|m| m.id == id) }
    /// The mechanic of an area's id or a zone's name. Never a hideout's: PoE 2 names some after mechanics.
    pub fn at(&self, place: &str) -> Option<&Mechanic> {
        if place.is_empty() || place.to_ascii_lowercase().contains("hideout") { return None }
        self.mechanics.iter().find(|m| m.zone.as_ref().is_some_and(|z| z.has(place)))
    }
}
/// A beast's name, however it's written: Black Mórrigan has an accent.
fn plain(name: &str) -> String { name.to_lowercase().replace('ó', "o") }
/// A beast's group and family: "Amphibian", "The Deep".
pub fn beast(name: &str) -> Option<(&'static str, &'static str)> {
    static ALL: LazyLock<HashMap<String, (&str, &str)>> = LazyLock::new(|| ONE.beasts.iter().flat_map(|b| b.names.iter().map(|n| (plain(n), (&*b.group, &*b.family)))).collect());
    ALL.get(&plain(name)).copied()
}
