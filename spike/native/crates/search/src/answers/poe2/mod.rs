//! PoE 2's own answers.
use super::*;
use crate::world::Ordered;
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::Arc;
use woke_core::data::Namespace;
use woke_net::related::locale_cmp;
use woke_net::related::tips::{GrantedSkills, Poe2Unique};
use woke_search_rows::Row;

pub mod charms;
pub mod corruption;
pub mod essences;
pub mod exchange;
pub mod gem_levels;
pub mod items;
pub mod maps;
pub mod mod_tiers;
pub mod omens;
pub mod socketables;
pub mod trials;
pub mod unid;
pub mod waystones;
pub mod uncut;

/// What the game and its wiki say of an item.
#[derive(Default, Deserialize)]
#[serde(default)]
pub struct Texts { pub gems: HashMap<String, Gem>, pub stackables: Ordered<Stack>, pub flasks: Ordered<Flask> }
#[derive(Default, Deserialize)]
#[serde(default)]
pub struct Gem { pub class: String, pub tier: Option<u32> }
#[derive(Default, Deserialize)]
#[serde(default)]
pub struct Stack { class: String, text: String, /** The whole of it, since the wiki's. */ now: String, stats: Vec<String>, augment: Augment, help: String }
#[derive(Default, Deserialize)]
#[serde(default)]
pub struct Augment { stats: Vec<String>, bonded: Vec<String>, limit: String }
#[derive(Default, Deserialize)]
#[serde(default)]
pub struct Flask { pub kind: String, pub level: Option<f64>, pub recovers: Option<f64>, pub seconds: Option<f64>, pub lines: Vec<String>, pub buff: Vec<String> }
impl Texts {
    pub fn of(w: &World) -> Arc<Texts> { w.kept(|w| w.json("poe2/item-text.json")) }
    pub fn stack(&self, name: &str) -> Option<&Stack> { self.stackables.get(name) }
}
impl Stack { pub fn text(&self) -> &str { if self.now.is_empty() { &self.text } else { &self.now } } }

/// Every unique's lines, by name.
#[derive(Default, Deserialize)]
pub struct Wiki { uniques: HashMap<String, Poe2Unique> }
impl Wiki {
    pub fn of(w: &World) -> Arc<Wiki> {
        w.kept(|w| {
            let mut all: Wiki = w.json("poe2/uniques.json");
            let skills = skills(w);
            all.uniques.iter_mut().for_each(|(n, u)| skills.give(n, u));
            all
        })
    }
}
/// The skills its items grant, which the wiki's lists leave out.
pub fn skills(w: &World) -> Arc<GrantedSkills> { w.kept(|w| w.json(GrantedSkills::FILE)) }

/// An item that trades in bulk.
pub fn bulk(name: impl Into<String>, cx: &Cx) -> Row { let name = name.into(); Row::new(&name).chaos(cx.price(&name)).item(name).bulk() }
/// Dearest first, then by name; what has no price last.
pub fn dearest(cx: &Cx, a: &str, b: &str) -> std::cmp::Ordering { cx.price(b).unwrap_or(-1.).total_cmp(&cx.price(a).unwrap_or(-1.)).then_with(|| locale_cmp(a, b)) }
