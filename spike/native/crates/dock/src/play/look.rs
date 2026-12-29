//! What a tool says about its icon: the words of DockItem.vue. A tool drawn by
//! today's page says the same in JSON (`page`).
use super::Id;
use super::facts::Facts;
use super::row::ORDER;
use serde::Deserialize;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Tone { #[default] Accent, Up, Down, Warn, Dim }
#[derive(Clone, Copy, PartialEq, Eq, Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Led { On, Warn, Error }

/// A value kept beside the icon.
#[derive(Clone, PartialEq, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Readout { pub text: String, pub tone: Option<Tone>, /** Room for this many digits, so a time that ticks doesn't move the icons after it. */ pub min_ch: f32 }

/// A row of the icon's menu, or a button in the card's head. `act` and `arg` go back to the tool.
#[derive(Clone, PartialEq, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Choice { pub label: String, pub icon: String, pub act: String, pub arg: String, pub checked: bool, pub disabled: bool }
impl Choice {
    pub fn new(label: impl Into<String>, icon: &str, act: &str) -> Choice { Choice { label: label.into(), icon: icon.into(), act: act.into(), ..Default::default() } }
    pub fn arg(self, arg: impl Into<String>) -> Choice { Choice { arg: arg.into(), ..self } }
    pub fn checked(self, checked: bool) -> Choice { Choice { checked, ..self } }
}

/// A line kept in the shelf while the icon shows.
#[derive(Clone, PartialEq, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Steady { pub text: String, pub sub: Option<String>, pub menu: Vec<Choice> }

/// The window of a tool. One that was never opened has no entry in the settings yet, and so no number: opening it makes the entry.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Window { Own(i64), New(&'static str) }
/// The page gives a number.
fn own<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<Window>, D::Error> { Ok(Option::<i64>::deserialize(d)?.map(Window::Own)) }

#[derive(Clone, PartialEq, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Look {
    pub title: String,
    pub show: bool,
    /// Its picture, and the sign that stands in for it.
    pub art: Option<String>,
    pub icon: String,
    pub badge: Option<String>,
    /// A price in the badge's place, with its coin: "4 div".
    pub price: Option<String>,
    pub tone: Tone,
    pub led: Option<Led>,
    /// Its card goes inside this one's while that's in the row.
    pub into: Option<String>,
    /// The window a click opens.
    #[serde(deserialize_with = "own")]
    pub wm_id: Option<Window>,
    /// A click while you play is the tool's own.
    pub game_click: bool,
    /// The page leaves the usual one out.
    #[serde(default = "usual_width")]
    pub card_width: f32,
    pub progress: Option<f32>,
    pub glow: bool,
    pub pinnable: bool,
    pub readouts: Vec<Readout>,
    pub stack: Option<Readout>,
    pub steady: Option<Steady>,
    pub menu: Vec<Choice>,
    pub head: Option<Choice>,
    pub wheel: bool,
    /// Its card, as the page laid it out while it's open.
    pub card: Option<super::picture::Picture>,
    /// The page holds its card open: "click" or "key".
    pub held: Option<String>,
    /// Its window is open: its card and that are never both there.
    pub up: bool,
    /// A count of new things: going up brings a dismissed icon back.
    pub wake: u32,
}
fn usual_width() -> f32 { 320. }
impl Look {
    pub fn of(f: &Facts, id: Id, title: &str, show: bool) -> Look {
        let icon = f.icons.get(id);
        Look { title: title.into(), show, art: icon.and_then(|i| i.art.clone()), icon: icon.map_or("fas fa-circle", |i| &i.fa).into(), card_width: usual_width(), ..Default::default() }
    }
}

pub struct Shown { pub id: Id, pub look: Look }
/// An icon, and those whose cards are inside its own.
pub struct Group<'a> { pub host: &'a Shown, pub extras: Vec<&'a Shown> }

/// Icons in their order, `into` ones folded into their host when it's there.
pub fn groups<'a>(shown: &'a [Shown], pinned: impl Fn(Id) -> bool) -> Vec<Group<'a>> {
    let folded = |s: &Shown| s.look.into.as_deref().is_some_and(|h| shown.iter().any(|o| o.id == h && o.look.into.is_none()));
    let mut hosts: Vec<&Shown> = shown.iter().filter(|s| !folded(s)).collect();
    hosts.sort_by_key(|s| super::row::order(s.id));
    hosts.into_iter().map(|host| Group { host, extras: shown.iter().filter(|s| folded(s) && s.look.into.as_deref() == Some(host.id) && !pinned(s.id)).collect() }).collect()
}

/// The icons the page keeps, with their lines.
#[derive(Deserialize)]
pub struct FromPage { pub id: String, #[serde(flatten)] pub look: Look, #[serde(default)] pub lines: Vec<PageLine> }
#[derive(Deserialize)]
pub struct PageLine { pub key: String, pub text: String, pub at: f64, /** None: until its tool takes it down. */ pub until: Option<f64>, pub ms: Option<f64> }
pub fn known(id: &str) -> Option<Id> { ORDER.iter().copied().find(|o| *o == id) }
