//! What an item is made from, or makes: vendor recipes whose every part is a
//! named item, upgrades and combines from the data's drop groups, splinters
//! that make a whole, and Precursor's Emblem. Also the cards that give it.

use super::{locale_cmp, re, tips::CardTip};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;
use woke_core::GameData;
use woke_core::data::{BaseType, DropEntry, Namespace};

#[derive(Clone, Debug)]
pub struct Part {
    pub info: Arc<BaseType>,
    pub qty: f64,
    /// Any one of these does (Precursor's Emblem's rings).
    pub options: Vec<Arc<BaseType>>,
    /// Said above its row: "Any Mountain ring".
    pub label: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Vendor,
    Upgrade,
    Combine,
}

#[derive(Clone, Debug)]
pub struct Recipe {
    pub kind: Kind,
    /// The drop group it was read from: one group is one use of a shared part.
    group: Option<usize>,
    pub makes: Arc<BaseType>,
    pub parts: Vec<Part>,
    pub note: Option<&'static str>,
}

impl Recipe {
    pub fn title(&self) -> String {
        let name = &self.makes.name;
        match self.kind {
            Kind::Vendor => format!("{name} recipe"),
            Kind::Upgrade => format!("Upgrade to {name}"),
            Kind::Combine => format!("Combine into {name}"),
        }
    }
    fn uses(&self, name: &str) -> bool {
        self.parts.iter().any(|p| if p.options.is_empty() { p.info.ref_name == name } else { p.options.iter().any(|o| o.ref_name == name) })
    }
    /// A part with options is the checked item if it is one, else the cheapest
    /// priced option, else the first.
    pub fn resolved(&self, own: &str, price_of: impl Fn(&BaseType) -> Option<f64>) -> Vec<Part> {
        let pick = |p: &Part| {
            let mine = p.options.iter().find(|o| o.ref_name == own).cloned();
            let cheapest = || p.options.iter().filter_map(|o| Some((o, price_of(o)?))).min_by(|a, b| a.1.total_cmp(&b.1)).map(|(o, _)| o.clone());
            Part { info: mine.or_else(cheapest).unwrap_or_else(|| p.info.clone()), ..p.clone() }
        };
        self.parts.iter().map(pick).collect()
    }
}

/// The vendor recipes of search/lookups/recipe-list.ts that name every part.
const UNIQUES: [(&str, &[&str]); 10] = [
    ("Kingmaker", &["Soul Taker", "Heartbreaker", "Orb of Fusing"]),
    ("Arborix", &["Grelwood Shank", "Beltimber Blade", "Orb of Fusing"]),
    ("Duskdawn", &["Shade of Solaris", "Light of Lunaris", "Orb of Fusing"]),
    ("Magna Eclipsis", &["Invictus Solaris", "Vix Lunaris", "Orb of Fusing"]),
    ("The Retch", &["Faminebind", "Feastbind", "Orb of Fusing"]),
    ("The Taming", &["Berek's Respite", "Berek's Pass", "Berek's Grip"]),
    ("The Vinktar Square", &["Agnerod East", "Agnerod West", "Agnerod South", "Agnerod North"]),
    ("Lost Unity", &["The Will of Xoph", "The Will of Tul", "The Will of Esh", "The Will of Uul-Netol", "The Sundered Will"]),
    ("The Anima Stone", &["Primordial Eminence", "Primordial Harmony", "Primordial Might"]),
    ("Reclaimed Malevolence", &["Festering Vengeance", "Extinguishing Grasp", "Baleful Dominion", "Destructive Aspiration"]),
];
const OILS: [&str; 13] =
    ["Clear", "Sepia", "Amber", "Verdant", "Teal", "Azure", "Indigo", "Violet", "Crimson", "Black", "Opalescent", "Silver", "Golden"];
/// The Eternal Empire's splinter makes the "Timeless Eternal Emblem".
const SPLINTERS: [(&str, f64, &str); 8] = [
    ("Simulacrum Splinter", 300.0, "Simulacrum"),
    ("Crescent Splinter", 10.0, "The Maven's Writ"),
    ("Ritual Splinter", 100.0, "Ritual Vessel"),
    ("Timeless Karui Splinter", 100.0, "Timeless Karui Emblem"),
    ("Timeless Maraketh Splinter", 100.0, "Timeless Maraketh Emblem"),
    ("Timeless Eternal Empire Splinter", 100.0, "Timeless Eternal Emblem"),
    ("Timeless Templar Splinter", 100.0, "Timeless Templar Emblem"),
    ("Timeless Vaal Splinter", 100.0, "Timeless Vaal Emblem"),
];

/// "UNIQUE::Uul-Netol's Kiss // Mesh Ring": namespace, name, variant.
pub fn split_id(id: &str) -> (&str, &str, Option<&str>) {
    let (ns, rest) = id.split_once("::").unwrap_or(("", id));
    match rest.split_once(" // ") {
        Some((name, variant)) => (ns, name, Some(variant)),
        None => (ns, rest, None),
    }
}
fn first_name(g: &DropEntry) -> &str {
    g.query.first().map_or("", |id| split_id(id).1)
}

/// A name as a unique first, then as an item.
fn find(data: &GameData, name: &str) -> Option<Arc<BaseType>> {
    let first = |ns| data.items_by_ref(ns, name).and_then(|l| l.into_iter().next());
    first(Namespace::Unique).or_else(|| first(Namespace::Item))
}
fn part(info: Arc<BaseType>, qty: f64) -> Part {
    Part { info, qty, options: vec![], label: None }
}

fn vendor(data: &GameData) -> Vec<Recipe> {
    let whole = |name: &str, qty: f64, parts: &[&str], note| {
        let makes = find(data, name)?;
        let parts = parts.iter().map(|p| Some(part(find(data, p)?, qty))).collect::<Option<Vec<_>>>()?;
        Some(Recipe { kind: Kind::Vendor, group: None, makes, parts, note })
    };
    let uniques = UNIQUES.iter().filter_map(|(name, parts)| whole(name, 1.0, parts, None).filter(|r| r.makes.namespace == Namespace::Unique));
    let oils = OILS.windows(2).filter_map(|w| whole(&format!("{} Oil", w[1]), 3.0, &[&*format!("{} Oil", w[0])], Some("Any vendor.")));
    uniques.chain(oils).collect()
}

fn precursor(data: &GameData) -> Option<Recipe> {
    let makes = find(data, "Precursor's Emblem")?;
    let any = |kind: &str| {
        let options: Vec<_> = ["Ahkeli's", "Putembo's", "Uzaza's"].iter().filter_map(|who| find(data, &format!("{who} {kind}"))).collect();
        Some(Part { info: options.first()?.clone(), qty: 1.0, options, label: Some(format!("Any {kind} ring")) })
    };
    let parts = ["Mountain", "Valley", "Meadow"].into_iter().map(any).collect::<Option<Vec<_>>>()?;
    Some(Recipe { kind: Kind::Vendor, group: None, makes, parts, note: Some("The three picked decide its mods.") })
}

/// Turns each unique of its group into the item at the same place.
fn is_helper(ns: &str, name: &str) -> bool {
    ns == "ITEM"
        && (matches!(name, "Flesh of Xesht" | "Coin of Restoration" | "Coin of Desecration") || name.starts_with("Vial of ") || name.ends_with(" Scroll"))
}

fn from_drops(data: &GameData, used: &mut HashSet<usize>) -> Vec<Recipe> {
    let mut out = vec![];
    let look = |id: &String| find(data, split_id(id).1);
    for (at, g) in data.item_drops().iter().enumerate() {
        let names: Vec<_> = g.query.iter().map(|id| split_id(id)).collect();
        if let Some(helper_at) = names.iter().position(|(ns, name, _)| is_helper(ns, name)) {
            let from: Vec<&String> = g.query.iter().enumerate().filter(|(i, _)| *i != helper_at).map(|(_, id)| id).collect();
            let Some(helper) = look(&g.query[helper_at]) else { continue };
            if from.len() != g.items.len() || names.iter().filter(|(ns, ..)| *ns == "ITEM").count() != 1 { continue }
            let made: Option<Vec<Recipe>> = from.iter().zip(&g.items).map(|(from, to)| {
                Some(Recipe { kind: Kind::Upgrade, group: Some(at), makes: look(to)?, parts: vec![part(look(from)?, 1.0), part(helper.clone(), 1.0)], note: None })
            }).collect();
            if let Some(made) = made {
                out.extend(made);
                used.insert(at);
            }
            continue;
        }
        // Pieces or curios that combine into one unique.
        let piece = |(ns, name, _): &(&str, &str, Option<&str>)| *ns == "UNIQUE" && (name.contains(" Piece of ") || name.starts_with("Curio of "));
        if g.items.len() == 1 && names.len() > 1 && names.iter().all(piece)
            && let (Some(makes), Some(parts)) = (look(&g.items[0]), g.query.iter().map(|id| Some(part(look(id)?, 1.0))).collect::<Option<Vec<_>>>())
        {
            out.push(Recipe { kind: Kind::Combine, group: None, makes, parts, note: None });
            used.insert(at);
        }
    }
    out
}

fn splinters(data: &GameData) -> impl Iterator<Item = Recipe> + '_ {
    SPLINTERS.iter().filter_map(|(from, qty, to)| {
        let info = find(data, from)?;
        Some(Recipe { kind: Kind::Combine, group: None, makes: find(data, to)?, parts: vec![part(info, *qty)], note: None })
    })
}

/// Every recipe of a game, read once.
#[derive(Default)]
pub struct RecipeBook {
    pub list: Vec<Recipe>,
    /// Drop groups (their places) that are recipes, not drops.
    pub used: HashSet<usize>,
    /// Parts that aren't uniques, in 3 or more recipes (Orb of Fusing):
    /// checking one lists none of them.
    pub common: HashSet<String>,
}

impl RecipeBook {
    pub fn of(data: &GameData) -> RecipeBook {
        let mut used = HashSet::new();
        let mut list = vendor(data);
        list.extend(precursor(data));
        list.extend(from_drops(data, &mut used));
        list.extend(splinters(data));
        let mut uses: HashMap<&str, HashSet<(bool, usize)>> = HashMap::new();
        for (i, r) in list.iter().enumerate() {
            for p in r.parts.iter().filter(|p| p.info.namespace != Namespace::Unique) {
                uses.entry(&p.info.ref_name).or_default().insert(r.group.map_or((false, i), |g| (true, g)));
            }
        }
        let common = uses.into_iter().filter(|(_, from)| from.len() >= 3).map(|(n, _)| n.to_string()).collect();
        RecipeBook { list, used, common }
    }

    /// The recipes an item makes or is a part of.
    pub fn with<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a Recipe> {
        let common = self.common.contains(name);
        self.list.iter().filter(move |r| r.makes.ref_name == name || (!common && r.uses(name)))
    }
}

// ---- cards ----

/// A card's reward when it is one named unique or currency, plainly or corrupted.
#[derive(Clone, Debug, PartialEq)]
pub struct Reward {
    pub ns: Namespace,
    pub name: String,
    pub gives: f64,
    pub corrupted: bool,
}

/// Reads "<currencyitem>{2x Exalted Orb}", "<size:30>{<currencyitem>{Mirror of
/// Kalandra}}". A reward with a level or links isn't the plain item.
pub fn reward_of(text: &str) -> Option<Reward> {
    let mut lines = text.split('\n').map(|l| l.strip_suffix('\r').unwrap_or(l));
    let first = lines.next()?;
    let inner = re!(r"^<size:\d+>\{(.*)\}$").captures(first).map(|m| m.get(1).map_or("", |g| g.as_str())).unwrap_or(first);
    let m = re!(r"^<(uniqueitem|currencyitem)>\{(?:(\d+)x )?(.+)\}$").captures(inner)?;
    let rest: Vec<&str> = lines.collect();
    if rest.iter().any(|l| *l != "<corrupted>{Corrupted}") {
        return None;
    }
    Some(Reward {
        ns: if &m[1] == "uniqueitem" { Namespace::Unique } else { Namespace::Item },
        name: m[3].into(),
        gives: m.get(2).and_then(|n| n.as_str().parse().ok()).unwrap_or(1.0),
        corrupted: !rest.is_empty(),
    })
}

pub struct CardReward<'a> {
    pub card: &'a str,
    pub stack: f64,
    pub gives: f64,
    pub corrupted: bool,
}

/// The cards for this exact item, the cheapest stack for one of it first.
pub fn cards_for<'a>(info: &BaseType, items: &'a BTreeMap<String, CardTip>) -> Vec<CardReward<'a>> {
    if !matches!(info.namespace, Namespace::Unique | Namespace::Item) {
        return vec![];
    }
    let mut out: Vec<CardReward> = items.iter().filter_map(|(card, tip)| {
        let (stack, text) = (tip.n.filter(|n| *n > 0.0)?, tip.d.as_ref()?);
        // Most aren't: skip the reading.
        if !text.contains(&info.ref_name) { return None }
        let r = reward_of(text).filter(|r| r.ns == info.namespace && r.name == info.ref_name)?;
        Some(CardReward { card, stack, gives: r.gives, corrupted: r.corrupted })
    }).collect();
    out.sort_by(|a, b| (a.stack / a.gives).total_cmp(&(b.stack / b.gives)).then_with(|| locale_cmp(a.card, b.card)));
    out
}

// ---- what a drop group is ----

/// Fragment sets that open something together: one of each.
const SET_FIRSTS: [&str; 6] =
    ["Sacrifice at Dawn", "Mortal Ignorance", "Fragment of the Minotaur", "Fragment of Eradication", "Fragment of Knowledge", "Al-Hezmin's Crest"];
/// Groups whose items only go with the query's: Harvest's crafts, Blight's oils,
/// the Eldritch currencies; Timeless splinters have their recipe.
const NOT_DROPS: [&str; 7] = [
    "Ancient Orb", "Essence of Insanity", "Primal Crystallised Lifeforce", "Golden Oil", "Lesser Eldritch Ember", "Lesser Eldritch Ichor",
    "Timeless Eternal Empire Splinter",
];
/// An Azmeri corpse, not a drop of the King in the Mists.
const NOT_DROP_ITEMS: [&str; 1] = ["ITEM::Perfect Forest Tiger"];
/// Things used together or a theme, not a family.
const NOT_RELATED: [&str; 6] = ["Eldritch Orb of Annulment", "Orb of Fusing", "Watcher's Eye", "Ventor's Gamble", "Cast on Death Support", "Ancient Orb"];

pub fn is_fragment_set(g: &DropEntry) -> bool {
    g.query.len() == 4 && SET_FIRSTS.contains(&first_name(g))
}
pub fn is_related_group(g: &DropEntry) -> bool {
    !NOT_RELATED.contains(&first_name(g))
}
/// What a group really drops.
pub fn real_drops(g: &DropEntry) -> impl Iterator<Item = &String> {
    let real = !NOT_DROPS.contains(&first_name(g));
    g.items.iter().filter(move |id| real && !NOT_DROP_ITEMS.contains(&id.as_str()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reward_is_one_named_item() {
        let r = |ns, name: &str, gives, corrupted| Some(Reward { ns, name: name.into(), gives, corrupted });
        assert_eq!(reward_of("<uniqueitem>{Headhunter}"), r(Namespace::Unique, "Headhunter", 1.0, false));
        assert_eq!(reward_of("<currencyitem>{2x Exalted Orb}"), r(Namespace::Item, "Exalted Orb", 2.0, false));
        assert_eq!(reward_of("<size:30>{<currencyitem>{Mirror of Kalandra}}"), r(Namespace::Item, "Mirror of Kalandra", 1.0, false));
        assert_eq!(reward_of("<uniqueitem>{Mageblood}\r\n<corrupted>{Corrupted}"), r(Namespace::Unique, "Mageblood", 1.0, true));
        assert_eq!(reward_of("<gemitem>{Level 21 Vaal Cold Snap}\n<corrupted>{Corrupted}"), None);
        assert_eq!(reward_of("<uniqueitem>{Tabula Rasa}\n<default>{Six-Link}"), None);
    }

    #[test]
    fn ids_split() {
        assert_eq!(split_id("UNIQUE::Uul-Netol's Kiss // Labrys"), ("UNIQUE", "Uul-Netol's Kiss", Some("Labrys")));
        assert_eq!(split_id("ITEM::Simulacrum"), ("ITEM", "Simulacrum", None));
    }
}
