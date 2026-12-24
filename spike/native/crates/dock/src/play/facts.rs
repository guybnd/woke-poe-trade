//! What today's app knows of areas, bosses, its news and each icon's picture,
//! written by today's code (goldens/dock).
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::OnceLock;
use woke_settings::Game;

#[derive(Deserialize)]
pub struct Arenas { /** By area id in lower case. */ pub areas: HashMap<String, Vec<String>>, pub names: HashMap<String, Vec<String>> }
#[derive(Deserialize)]
pub struct Entry { pub name: String, pub qty: f64 }
#[derive(Deserialize, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct Drop {
    pub name: String,
    pub chance: Option<f64>,
    pub variant: Option<String>,
    pub qty: Option<f64>,
    /// Its `qty` belongs to the estimated chance only.
    #[serde(default)]
    pub estimate_qty: bool,
    /// Its worth depends on a roll nobody has seen.
    #[serde(default)]
    pub variable: bool,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Boss {
    pub id: String,
    pub name: String,
    pub tier: String,
    pub drops: Vec<Drop>,
    pub entry: Vec<Entry>,
    #[serde(default)]
    pub entry_unknown: bool,
    #[serde(default)]
    pub estimates: HashMap<String, f64>,
    /// PoE 2 only.
    #[serde(default)]
    pub areas: Vec<String>,
    pub min_level: Option<u32>,
}
#[derive(Deserialize, Clone, PartialEq, Debug)]
#[serde(rename_all = "camelCase")]
pub struct News {
    pub id: String,
    pub wm_type: String,
    pub name: String,
    pub note: String,
    pub goto: Option<String>,
    pub settings_page: Option<String>,
    pub topic: Option<String>,
    pub since: String,
    /// It has a Show me.
    pub show: bool,
    /// Worth knowing: gone once this tip is, while this line of news is listed, or in PoE 2.
    pub retired_by: Option<String>,
    pub same_as: Option<String>,
    #[serde(default)]
    pub by_name: bool,
}
#[derive(Deserialize)]
pub struct Icon { pub name: String, pub art: Option<String>, pub fa: String }

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Facts {
    #[serde(default)]
    pub poe2: bool,
    pub version: String,
    pub arenas: Arenas,
    pub kinds: HashMap<String, String>,
    pub bosses: Vec<Boss>,
    pub news: Vec<News>,
    /// About things that aren't new but easy to miss: one a day, picked by the page.
    pub worth: Vec<News>,
    /// By the kind of window a line of news is about.
    pub tool_icons: HashMap<String, Icon>,
    /// Those a menu can turn off.
    pub modules: Vec<String>,
    /// Uniques whose worth hangs on a roll nobody has seen.
    pub variable: Vec<String>,
    pub icons: HashMap<String, Icon>,
}
impl Facts {
    pub fn of(game: Game) -> &'static Facts {
        static F: [OnceLock<Facts>; 2] = [OnceLock::new(), OnceLock::new()];
        let (i, text) = match game { Game::Poe1 => (0, include_str!("../../data/poe1.json")), Game::Poe2 => (1, include_str!("../../data/poe2.json")) };
        F[i].get_or_init(|| { let mut f: Facts = serde_json::from_str(text).expect("the icon row's data"); f.poe2 = i == 1; f })
    }
}
