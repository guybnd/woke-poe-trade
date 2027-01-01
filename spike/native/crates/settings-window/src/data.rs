//! What the pages say that isn't a setting: their names, the tools' modules, the lists to
//! pick from. Written by goldens/options from today's app, one file per game.
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Deserialize)]
pub struct Art { pub art: Option<String>, pub fa: Option<String> }
#[derive(Deserialize)]
pub struct PageInfo {
    pub id: String,
    pub name: String,
    pub about: String,
    pub group: String,
    /// The small heading over it in the list of pages.
    pub sub: Option<String>,
    pub icon: Art,
    pub modules: Vec<String>,
    /// The tools with a part on it, by `wmType`.
    pub kinds: Vec<String>,
    /// What else the search finds it by.
    pub find: Vec<String>,
    /// Names it had.
    pub aliases: Vec<String>,
    /// It's only there with the stash reader on.
    pub opt: bool,
}
#[derive(Deserialize)]
pub struct Module { pub id: String, pub name: String, pub about: String, pub group: String, pub opt: bool, pub needs: Vec<String>, pub kinds: Vec<String>, pub bare: bool, pub icon: Art }
#[derive(Deserialize)]
pub struct Group { pub id: String, pub label: String }
#[derive(Deserialize)]
pub struct Preset { pub id: String, pub name: String, pub all: bool, pub on: Vec<String> }
#[derive(Deserialize)]
pub struct SearchGroup { pub name: String, pub note: String }
#[derive(Deserialize)]
pub struct DockIcon { pub id: String, pub name: String, pub peeks: bool }
#[derive(Deserialize)]
pub struct Named { pub id: String, pub name: String }
#[derive(Deserialize)]
pub struct LookOf { pub id: String, pub label: String, pub hint: String }
#[derive(Deserialize)]
pub struct Colours { pub name: String, pub accent: String, pub panel: String, pub fg: String }
#[derive(Deserialize)]
pub struct Rune { pub id: String, pub name: String, pub effect: String, pub weight: f64, /** /images/runeshape has a picture of it. */ #[serde(default)] pub icon: bool, #[serde(default)] pub tier: String }
#[derive(Deserialize)]
pub struct FlipItem { pub name: String, pub short: String, /** Shares are taken within it. */ pub group: String, pub weight: Option<f64>, pub estimate: bool }
#[derive(Deserialize)]
pub struct Flip { pub id: String, pub name: String, pub noun: String, pub source: String, pub items: Vec<FlipItem> }
#[derive(Deserialize)]
pub struct Essences { pub types: Vec<String>, pub meds: Vec<String> }

#[derive(Deserialize)]
pub struct Data {
    pub pages: Vec<PageInfo>,
    pub modules: Vec<Module>,
    pub module_groups: Vec<Group>,
    pub presets: Vec<Preset>,
    pub credits: serde_json::Value,
    pub search_groups: Vec<SearchGroup>,
    pub dock: Vec<DockIcon>,
    pub icons: Vec<Named>,
    pub looks: Vec<LookOf>,
    pub colours: Vec<Colours>,
    pub runes: Vec<Rune>,
    pub flips: Vec<Flip>,
    pub steps: std::collections::HashMap<String, i64>,
    pub essences: Essences,
    /// What a hotkey does, by "<wmType>.<setting>" or its own name.
    pub help: std::collections::HashMap<String, String>,
}
impl Data {
    pub fn of(poe2: bool) -> &'static Data {
        static BOTH: [OnceLock<Data>; 2] = [OnceLock::new(), OnceLock::new()];
        let text = if poe2 { include_str!("../data/poe2.json") } else { include_str!("../data/poe1.json") };
        BOTH[usize::from(poe2)].get_or_init(|| serde_json::from_str(text).expect("the pages of Settings"))
    }
    /// By its id, its name, or one it had.
    pub fn page(&self, id: &str) -> Option<&PageInfo> { self.pages.iter().find(|p| p.id == id || p.name.eq_ignore_ascii_case(id) || p.aliases.iter().any(|a| a.eq_ignore_ascii_case(id))) }
}
