//! A game copy (or a base from the list) as the item Craft works on, with what its
//! base brings.
use crate::Str;
use crate::anoint::{anoint_lines, takes_anoint};
use crate::defence::defence_base;
use crate::item::{CraftItem, Rarity, enchant_lines, read_item};
use crate::numbers::{BaseNumbers, stat_lines};
use crate::pool::{ModFile, ModPool, Of};
use crate::sim::made_by_aldur;
use crate::weapon::{implicit_lines, weapon_base};
use std::sync::Arc;
use woke_core::Game;
use woke_core::parser::item::ParsedItem;

/// A base's mod list, its copy (implicits) and its weapon or defence numbers.
#[derive(Clone)]
pub struct Base { pub pool: Arc<ModPool>, pub copy: Str, pub numbers: BaseNumbers, pub class: Str }

impl Base {
    /// Which defences it has; none for what isn't armour.
    pub fn defences(&self) -> Option<[bool; 3]> { self.numbers.defence.as_ref().map(|d| std::array::from_fn(|k| d.has[k] && d.base[k] > 0.)) }
}

/// The item in a copy; its class where there is no mod list for it.
pub fn read_copy(text: &str, parsed: &ParsedItem, file: &ModFile) -> Result<(CraftItem, Base), Str> {
    let text = &text.replace("\r\n", "\n");
    let item = read_item(file.game, text, parsed, file);
    // A unique has no mod list (its mods are its own): Divine, Vaal and the like still work.
    if item.kind.is_none() && item.rarity != Rarity::Unique { return Err(item.class) }
    let rings = implicit_lines(text, false).iter().any(|l| l == "Can roll Ring Modifiers");
    let pool = ModPool::of_base(item.kind.as_deref().unwrap_or(""), file, Of { name: &parsed.info.ref_name, tags: parsed.info.tags.as_deref().unwrap_or(&[]), rings, influences: &parsed.influences });
    let mut item = item.matched(&pool);
    // One its base can't roll came by another way (a recombinator): still the mod it is.
    if let Some(kind) = item.kind.clone().filter(|_| file.game == Game::Poe1 && item.mods.iter().any(|m| m.data.is_none())) { item = item.matched(&ModPool::wide(&kind, file)) }
    for at in 0..item.mods.len() { if item.mods[at].data.is_none() && let Some(d) = made_by_aldur(&item, &pool, &item.mods[at]) { item.mods[at].data = Some(d) } }
    if takes_anoint(&item.class) { item.anoints = anoint_lines(text) }
    // A corrupted copy's enchantments: two make it twice corrupted.
    if item.game == Game::Poe2 && item.corrupted { let mut e = enchant_lines(text).into_iter(); item.enchant = e.next(); item.enchant2 = e.next() }
    // PoE 1: a Vaal Orb's implicits show and count like its own.
    let own = implicit_lines(text, false);
    let vaaled = implicit_lines(text, true);
    if !vaaled.is_empty() { item.vaal_implicits = vaaled.len(); item.implicits = Some([own.clone(), vaaled].concat()) }
    let item = item.told();
    let lines = stat_lines(&item, &[]);
    let weapon = weapon_base(text, &lines);
    let defence = if weapon.is_some() { None } else { defence_base(text, &lines, item.implicits.clone().unwrap_or(own)) };
    let base = Base { pool: Arc::new(pool), copy: text.as_str().into(), numbers: BaseNumbers { weapon, defence }, class: item.class.clone() };
    Ok((item, base))
}
