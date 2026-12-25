//! What the player set, as it's saved in the tool's entry. Changes touch only
//! their own key: today's app reads the same settings.
use serde_json::{Value, json};
use std::collections::HashMap;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Prefs {
    /// The mechanic that is open.
    pub tab: String,
    /// It goes along with the place you're in.
    pub follow: bool,
    /// Left out of the list and of the icon, in this game.
    pub hidden: Vec<String>,
    pub skip_thin: bool,
    /// The list has names beside the pictures.
    pub names: bool,
    /// The rules of thumb are unfolded.
    pub tips: bool,
    /// Betrayal's slots: "Member|division".
    pub stars: Vec<String>,
    pub own: HashMap<String, String>,
    /// Which division each member is in now.
    pub at: HashMap<String, usize>,
}
fn texts(v: &Value) -> Vec<String> { v.as_array().into_iter().flatten().filter_map(|s| Some(s.as_str()?.into())).collect() }
fn hidden(poe2: bool) -> &'static str { if poe2 { "poe2Hidden" } else { "hidden" } }
impl Prefs {
    pub fn read(tool: &Value, poe2: bool) -> Prefs {
        Prefs {
            tab: tool["tab"].as_str().unwrap_or("delve").into(),
            follow: tool["autoSwitch"] != false,
            hidden: texts(&tool[hidden(poe2)]),
            skip_thin: tool["skipThin"] != false,
            names: tool["railNames"] == true,
            tips: tool["tipsOpen"] == true,
            stars: texts(&tool["betrayalStars"]),
            own: tool["betrayalOverrides"].as_object().into_iter().flatten().filter_map(|(k, v)| Some((k.clone(), v.as_str()?.into()))).collect(),
            at: tool["betrayalAt"].as_object().into_iter().flatten().filter_map(|(k, v)| Some((k.clone(), v.as_u64()? as usize))).collect(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub enum Edit {
    /// Opens it; one that was hidden is back in the list.
    Open(String),
    /// The place you're in.
    Tab(String),
    Follow(bool),
    Hide(String),
    Unhide(String),
    SkipThin(bool),
    Names(bool),
    Tips(bool),
    Star(String),
    At { member: String, division: usize },
}
/// Puts it in the list, or takes it out.
fn listed(v: &mut Value, text: &str, there: bool) {
    let mut l = texts(v);
    l.retain(|t| t != text);
    if there { l.push(text.into()) }
    *v = json!(l);
}
pub fn change(tool: &mut Value, poe2: bool, e: Edit) {
    let hidden = hidden(poe2);
    match e {
        Edit::Open(id) => { if texts(&tool[hidden]).contains(&id) { listed(&mut tool[hidden], &id, false) } tool["tab"] = id.into() }
        Edit::Tab(id) => tool["tab"] = id.into(),
        Edit::Follow(on) => tool["autoSwitch"] = on.into(),
        Edit::Hide(id) => listed(&mut tool[hidden], &id, true),
        Edit::Unhide(id) => listed(&mut tool[hidden], &id, false),
        Edit::SkipThin(on) => tool["skipThin"] = on.into(),
        Edit::Names(on) => tool["railNames"] = on.into(),
        Edit::Tips(on) => tool["tipsOpen"] = on.into(),
        Edit::Star(key) => { let on = !texts(&tool["betrayalStars"]).contains(&key); listed(&mut tool["betrayalStars"], &key, on) }
        Edit::At { member, division } => {
            if !tool["betrayalAt"].is_object() { tool["betrayalAt"] = json!({}) }
            tool["betrayalAt"][member] = division.into()
        }
    }
}
