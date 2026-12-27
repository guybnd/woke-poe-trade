//! What today's app knows of areas, its news and each icon's picture,
//! written by today's code (goldens/dock).
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::OnceLock;
use woke_settings::Game;

#[derive(Deserialize)]
pub struct Arenas { /** By area id in lower case. */ pub areas: HashMap<String, Vec<String>>, pub names: HashMap<String, Vec<String>> }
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
    /// Only for one who signed in.
    #[serde(default)]
    pub reader: bool,
    /// Show me is a sample: a price check of this, or this typed in Ctrl + Space.
    pub check: Option<Sample>,
    pub search: Option<String>,
    /// The part of its window it's about.
    pub spot: Option<String>,
    /// "build": it has a Show me once there is a build.
    pub needs: Option<String>,
}
#[derive(Deserialize, Clone, PartialEq, Debug)]
pub struct Sample { pub name: String, /** As the game copies it; without one it's a unique, by its name. */ pub text: Option<String> }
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
    pub news: Vec<News>,
    /// About things that aren't new but easy to miss: one a day.
    pub worth: Vec<News>,
    /// By the kind of window a line of news is about.
    pub tool_icons: HashMap<String, Icon>,
    /// Those a menu can turn off.
    pub modules: Vec<String>,
    pub icons: HashMap<String, Icon>,
}
static RUNS: OnceLock<String> = OnceLock::new();
/// The version of this app, for which of its news is still news: the one in the file is that of the
/// app the file was written by. Called once, before anything asks for the facts.
pub fn runs(version: String) { let _ = RUNS.set(version); }

/// The leagues this version was made for: "PoE 1: 3.30 · PoE 2: 1.0". Not how new the game data is, which the app
/// fetches by itself. The one place that says it is the file; a new league changes it there.
pub fn made_for() -> &'static str {
    static S: OnceLock<String> = OnceLock::new();
    S.get_or_init(|| { let l: HashMap<String, String> = serde_json::from_str(include_str!("../../../../../renderer/src/web/woke/shared/leagues.json")).expect("the leagues"); format!("PoE 1: {} · PoE 2: {}", l["poe1"], l["poe2"]) })
}

impl Facts {
    pub fn of(game: Game) -> &'static Facts {
        static F: [OnceLock<Facts>; 2] = [OnceLock::new(), OnceLock::new()];
        let (i, text) = match game { Game::Poe1 => (0, include_str!("../../dock/data/poe1.json")), Game::Poe2 => (1, include_str!("../../dock/data/poe2.json")) };
        F[i].get_or_init(|| { let mut f: Facts = serde_json::from_str(text).expect("the icon row's data"); f.poe2 = i == 1; if let Some(v) = RUNS.get() { f.version = v.clone() } f })
    }
}
