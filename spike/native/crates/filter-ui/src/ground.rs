//! Sample piles of what no price alone tells: maps, jewels and league items as
//! they drop, each run through the filter as it is now (map-pile.ts,
//! jewel-pile.ts, league-pile.ts). The same seed drops the same items.
use woke_loot::matcher::Facts;
use woke_loot::{Str, js};

pub struct Fall {
    /// The ground label, and a short tag above it when the label can't tell its kind.
    pub label: String,
    pub kind: Option<String>,
    /// The tooltip's item.
    pub tip: String,
    pub facts: Facts,
    /// The page's row it belongs to.
    pub row: Option<String>,
}
struct Rng { x: u64, by: u64 }
impl Rng {
    fn new(seed: u32, by: u64, add: u64) -> Rng { Rng { x: (seed as u64 * by + add) % 2147483647, by } }
    fn next(&mut self) -> f64 { self.x = self.x * self.by % 2147483647; (self.x as f64 - 1.) / 2147483646. }
    fn one<T: Copy>(&mut self, list: &[T]) -> T { list[(self.next() * list.len() as f64) as usize] }
}
fn pick<T: Copy>(list: &[(T, f64)], r: &mut Rng) -> T {
    let mut x = r.next() * list.iter().map(|k| k.1).sum::<f64>();
    list.iter().find(|k| { x -= k.1; x <= 0. }).unwrap_or(&list[list.len() - 1]).0
}
/// The kinds that always fall, more by weight, then shuffled.
fn kinds(list: &[(&'static str, f64)], always: &[&'static str], count: usize, r: &mut Rng) -> Vec<&'static str> {
    let mut out = always.to_vec();
    while out.len() < count { out.push(pick(list, r)) }
    for i in (1..out.len()).rev() { out.swap(i, (r.next() * (i + 1) as f64) as usize) }
    out
}
fn facts(base: &str, class: &str, rarity: &str, item_level: u32) -> Facts {
    Facts {
        name: base.into(), item_class: Some(class.into()), base_type: Some(base.into()), rarity: Some(rarity.into()), item_level: Some(item_level as f64),
        identified: Some(false), corrupted: Some(false), area_level: Some(83.), ..Facts::default()
    }
}
fn fall(label: impl Into<String>, kind: Option<String>, facts: Facts, row: Option<String>) -> Fall { let label = label.into(); Fall { tip: label.clone(), label, kind, facts, row } }

const TIERS: [(u32, f64); 16] = [(16, 9.), (15, 4.), (14, 4.), (13, 2.), (12, 1.5), (11, 1.2), (10, 1.), (9, 0.8), (8, 0.7), (7, 0.6), (6, 0.5), (5, 0.4), (4, 0.35), (3, 0.3), (2, 0.25), (1, 0.25)];
const MAPS: [(&str, f64); 13] = [
    ("normal", 40.), ("originator", 12.), ("blighted", 6.), ("ravaged", 2.), ("content", 5.), ("eight", 2.), ("corrimpl", 3.), ("elder", 2.), ("citadel", 2.),
    ("nightmare", 1.5), ("temple", 1.2), ("guardian", 1.), ("valdo", 1.),
];
const CONTENT: [(&str, &str, &str); 7] = [
    ("of Zarokh", "Mirage", "Mirage (of Zarokh)"), ("of the Woods", "Wildwood", "Wildwood (of the Woods)"), ("of Unearthed Technology", "Sentinel", "Sentinel (of Unearthed Technology)"),
    ("of Insanity", "Delirium mirror", "Delirium mirror (of Insanity)"), ("of Beidat", "Beidat", "Beidat, Ghorr or K'Tash"), ("of K'Tash", "K'Tash", "Beidat, Ghorr or K'Tash"), ("of Ghorr", "Ghorr", "Beidat, Ghorr or K'Tash"),
];
const EIGHT: [&str; 8] = ["Magnifying", "Fecund", "Chaining", "Savage", "of Balance", "of Exposure", "of Stasis", "of Toughness"];

pub fn maps(seed: u32) -> Vec<Fall> {
    let mut r = Rng::new(seed, 16807, 12345);
    let all = kinds(&MAPS, &["originator", "blighted", "content", "nightmare", "temple", "corrimpl"], 26, &mut r);
    all.into_iter().map(|k| { let t = pick(&TIERS, &mut r); map(k, t, &mut r) }).collect()
}
fn map(kind: &str, t: u32, r: &mut Rng) -> Fall {
    let of = |base: &str, t: u32, rarity: &str| Facts { map_tier: Some(t as f64), ..facts(base, "Maps", rarity, (67 + t).min(86)) };
    let plain = |t: u32| format!("Map (Tier {t})");
    let any = |r: &mut Rng| r.one(&["Normal", "Magic", "Magic", "Rare", "Rare", "Rare"]);
    let top = plain(16);
    let mods = |list: &[&str]| list.iter().map(|m| Str::from(*m)).collect::<Vec<_>>();
    match kind {
        "originator" => { let t = t.max(14); let f = Facts { zana_memory: Some(true), has_implicit_mod: Some(true), ..of(&plain(t), t, any(r)) }; fall(plain(t), Some("Originator".into()), f, Some(format!("Originator Map (Tier {t})"))) }
        "blighted" => { let n = format!("Blighted Map (Tier {t})"); fall(n.clone(), None, Facts { blighted_map: Some(true), ..of(&plain(t), t, "Normal") }, Some(n)) }
        "ravaged" => { let t = t.max(14); let n = format!("Blight-ravaged Map (Tier {t})"); fall(n.clone(), None, Facts { uber_blighted_map: Some(true), ..of(&plain(t), t, "Rare") }, Some(n)) }
        "content" => { let (m, tag, row) = r.one(&CONTENT); fall(top.clone(), Some(tag.into()), Facts { identified: Some(true), explicit_mod_names: mods(&["Fecund", "Chaining", m]), ..of(&top, 16, "Rare") }, Some(row.into())) }
        "eight" => fall(top.clone(), Some("8 mods".into()), Facts { identified: Some(true), corrupted: Some(true), explicit_mod_names: mods(&EIGHT), ..of(&top, 16, "Rare") }, Some("8 mods".into())),
        "corrimpl" => { let f = Facts { corrupted: Some(true), corrupted_mods: Some(1.), has_implicit_mod: Some(true), ..of(&plain(t), t, any(r)) }; fall(plain(t), Some("Corrupted implicit".into()), f, Some("Corrupted implicit".into())) }
        "elder" => fall(top.clone(), Some("Elder guardian".into()), Facts { influences: mods(&["Elder"]), has_implicit_mod: Some(true), ..of(&top, 16, "Rare") }, Some("Elder guardian maps (Tier 16)".into())),
        "citadel" => { let c = r.one(&["Crusader", "Hunter", "Redeemer", "Warlord"]); fall(top.clone(), Some("Citadel".into()), Facts { influences: mods(&[c]), has_implicit_mod: Some(true), ..of(&top, 16, "Rare") }, Some("Citadel maps (Tier 16)".into())) }
        "nightmare" => fall("Nightmare Map", None, of("Nightmare Map", 17, "Normal"), Some("Nightmare Map".into())),
        "temple" => fall("Vaal Temple Map", None, of("Vaal Temple Map", 16, "Normal"), Some("Vaal Temple Map".into())),
        "guardian" => fall("Shaper Guardian Map", None, of("Shaper Guardian Map", 16, "Normal"), Some("Shaper Guardian Map".into())),
        "valdo" => fall("Valdo Map", None, of("Valdo Map", 16, "Unique"), None),
        _ => { let rarity = any(r); let corrupted = r.next() < 0.1; fall(plain(t), None, Facts { corrupted: Some(corrupted), ..of(&plain(t), t, rarity) }, None) }
    }
}

const JEWELS: [(&str, f64); 8] = [("abyss-rare", 10.), ("abyss-low", 8.), ("abyss-five", 1.), ("plain-rare", 8.), ("plain-low", 6.), ("plain-corr", 2.), ("cluster", 5.), ("unique", 1.5)];
const ABYSS: [&str; 5] = ["Assembled Eye Jewel", "Ghastly Eye Jewel", "Hypnotic Eye Jewel", "Murderous Eye Jewel", "Searching Eye Jewel"];
const PLAIN: [&str; 3] = ["Cobalt Jewel", "Crimson Jewel", "Viridian Jewel"];
const LEVELS: [u32; 9] = [86, 85, 84, 83, 82, 81, 79, 75, 70];
const CLUSTERS: [(&str, [u32; 2], &str); 3] = [
    ("Large Cluster Jewel", [8, 12], "Added Small Passive Skills grant: 12% increased Fire Damage"),
    ("Medium Cluster Jewel", [4, 5], "Added Small Passive Skills grant: 6% increased Effect of Non-Damaging Ailments on Enemies"),
    ("Small Cluster Jewel", [2, 3], "Added Small Passive Skills grant: +5% to Chaos Resistance"),
];
pub fn jewels(seed: u32) -> Vec<Fall> {
    let mut r = Rng::new(seed, 48271, 7);
    let always: Vec<&'static str> = JEWELS.iter().map(|k| k.0).collect();
    let all = kinds(&JEWELS, &always, 24, &mut r);
    all.into_iter().map(|k| jewel(k, &mut r)).collect()
}
fn jewel(kind: &str, r: &mut Rng) -> Fall {
    match kind {
        "abyss-rare" => {
            let (b, n) = (r.one(&ABYSS), r.one(&LEVELS));
            let band = if n >= 86 { "item level 86+" } else if n >= 82 { "item level 82-85" } else { "item level under 82" };
            fall(b, Some(format!("Rare, ilvl {n}")), facts(b, "Abyss Jewels", "Rare", n), Some(format!("Rare abyss jewel, {band}")))
        }
        "abyss-low" => {
            let (b, n) = (r.one(&ABYSS), r.one(&LEVELS));
            let magic = r.next() < 0.7;
            fall(b, Some(format!("{}, ilvl {n}", if magic { "Magic" } else { "White" })), facts(b, "Abyss Jewels", if magic { "Magic" } else { "Normal" }, n), Some(format!("Magic or white abyss jewel, {}", if n >= 86 { "item level 86+" } else { "item level under 86" })))
        }
        "abyss-five" => {
            let b = r.one(&ABYSS);
            let mods = ["Tempered", "Hazardous", "of Rending", "of Shelter", "of the Elements"].map(Str::from).to_vec();
            fall(b, Some("Corrupted, 5 mods".into()), Facts { identified: Some(true), corrupted: Some(true), explicit_mod_names: mods, ..facts(b, "Abyss Jewels", "Rare", 84) }, Some("Rare abyss jewel, corrupted, 5 mods".into()))
        }
        "plain-rare" => { let (b, n) = (r.one(&PLAIN), r.one(&LEVELS)); fall(b, Some("Rare".into()), facts(b, "Jewels", "Rare", n), Some("Rare jewel".into())) }
        "plain-low" => {
            let (b, magic, n) = (r.one(&PLAIN), r.next() < 0.7, r.one(&LEVELS));
            fall(b, Some(if magic { "Magic" } else { "White" }.into()), facts(b, "Jewels", if magic { "Magic" } else { "Normal" }, n), Some("Magic or white jewel".into()))
        }
        "plain-corr" => {
            let (b, magic, n) = (r.one(&PLAIN), r.next() < 0.5, r.one(&LEVELS));
            let rarity = if magic { "Magic" } else { "Rare" };
            fall(b, Some("Corrupted implicit".into()), Facts { corrupted: Some(true), corrupted_mods: Some(1.), has_implicit_mod: Some(true), ..facts(b, "Jewels", rarity, n) }, Some(format!("{rarity} jewel with a corrupted implicit")))
        }
        "cluster" => {
            let (b, passives, enchant) = r.one(&CLUSTERS);
            let (p, n) = (r.one(&passives), r.one(&[84, 84, 75, 68, 60]));
            let rarity = r.one(&["Normal", "Magic", "Rare"]);
            fall(b, Some(format!("{p} passives, ilvl {n}")), Facts { enchantment_passive_num: Some(p as f64), enchantments: Some(vec![enchant.into()]), any_enchantment: Some(true), ..facts(b, "Jewels", rarity, n) }, None)
        }
        _ => {
            let (name, b) = r.one(&[("Watcher's Eye", "Prismatic Jewel"), ("Lethal Pride", "Timeless Jewel"), ("Thread of Hope", "Crimson Jewel")]);
            Fall { tip: name.into(), ..fall(b, None, facts(b, "Jewels", "Unique", 84), None) }
        }
    }
}

const LEAGUE: [(&str, f64); 11] = [("logbook", 5.), ("contract", 5.), ("blueprint", 3.), ("enchanted", 1.), ("chronicle", 2.), ("viscera", 4.), ("key", 2.), ("ultimatum", 2.), ("sanctum", 2.), ("chart", 1.), ("warrant", 1.)];
const JOBS: [&str; 9] = ["Bunker", "Laboratory", "Mansion", "Prohibited Library", "Records Office", "Repository", "Smuggler's Den", "Tunnels", "Underbelly"];
pub fn league(seed: u32) -> Vec<Fall> {
    let mut r = Rng::new(seed, 69621, 11);
    let all = kinds(&LEAGUE, &["logbook", "contract", "blueprint", "enchanted", "chronicle", "viscera", "key", "ultimatum", "sanctum"], 22, &mut r);
    all.into_iter().map(|k| league_item(k, &mut r)).collect()
}
fn league_item(kind: &str, r: &mut Rng) -> Fall {
    let band = |n: u32| if n >= 83 { "item level 83+" } else { "item level under 83" };
    let level = |r: &mut Rng| r.one(&[84, 83, 81, 75, 68]);
    let rarity = |r: &mut Rng| r.one(&["Normal", "Magic", "Rare"]);
    let one = |b: &str, class: &str, row: &str| fall(b, None, facts(b, class, "Normal", 83), Some(row.into()));
    match kind {
        "logbook" => { let n = level(r); fall("Expedition Logbook", Some(format!("ilvl {n}")), facts("Expedition Logbook", "Expedition Logbooks", rarity(r), n), Some(format!("Logbook, {}", band(n)))) }
        "contract" | "blueprint" => {
            let (word, class) = if kind == "contract" { ("Contract", "Contracts") } else { ("Blueprint", "Blueprints") };
            let b = format!("{word}: {}", r.one(&JOBS));
            let n = level(r);
            fall(b.clone(), Some(format!("ilvl {n}")), facts(&b, class, rarity(r), n), Some(format!("{word}, {}", band(n))))
        }
        "enchanted" => {
            let (word, class) = if r.next() < 0.5 { ("Blueprint", "Blueprints") } else { ("Contract", "Contracts") };
            let b = format!("{word}: {}", r.one(&JOBS));
            fall(b.clone(), Some("Enchanted".into()), Facts { any_enchantment: Some(true), ..facts(&b, class, "Rare", 83) }, Some(format!("{word}, enchanted")))
        }
        "chronicle" => one("Chronicle of Atzoatl", "Itemised Mirror of Delirium", "Chronicle of Atzoatl"),
        "viscera" => { let b = r.one(&["Maven's Orrery", "Elder's Head", "Baran's Head", "Hydra's Head", "Arachnid Leg", "Bear Head", "Blazing Skull"]); one(b, "Viscera", b) }
        "key" => { let b = r.one(&["Ancient Reliquary Key", "Cosmic Reliquary Key", "Visceral Reliquary Key", "Shiny Reliquary Key"]); one(b, "Vault Keys", b) }
        "ultimatum" => one("Inscribed Ultimatum", "Inscribed Ultimatum", "Inscribed Ultimatum"),
        "sanctum" => { let n = level(r); fall("Forbidden Tome", Some(format!("ilvl {n}")), facts("Forbidden Tome", "Sanctum Research", "Normal", n), Some(format!("Sanctum research, {}", band(n)))) }
        "chart" => one("Coral Reef Chart", "Chart", "Chart"),
        _ => one("Mercenary Warrant", "Mercenary Warrant", "Mercenary Warrant"),
    }
}

/// The colour the game writes an item in when no rule says (defaultTextColour).
pub fn text_colour(f: &Facts) -> [f64; 3] {
    match f.item_class.as_deref().unwrap_or("") {
        "Stackable Currency" | "Map Fragments" => return [170., 158., 130.],
        "Divination Cards" => return [14., 186., 255.],
        c if c.ends_with("Gems") => return [27., 162., 155.],
        _ => {}
    }
    match f.rarity.as_deref().unwrap_or("") { "Magic" => [136., 136., 255.], "Rare" => [255., 255., 119.], "Unique" => [175., 96., 37.], _ => [200., 200., 200.] }
}
/// How far a tag widens its label.
pub fn tag_width(kind: &str) -> f32 { js::len(kind) as f32 * 6. + 8. }

#[cfg(test)]
mod tests {
    use super::*;
    fn said(f: &Fall) -> String { format!("{}|{}|{}|{}|{}", f.label, f.kind.as_deref().unwrap_or(""), f.row.as_deref().unwrap_or(""), f.facts.rarity.as_deref().unwrap_or(""), js::num(f.facts.item_level.unwrap())) }
    /// What today's app drops for the same seeds (its own code, run).
    #[test]
    fn the_same_items_as_today() {
        let first = |v: Vec<Fall>, n: usize, want: &[&str], last: &str| {
            assert_eq!(v.len(), n);
            assert_eq!(v.iter().take(want.len()).map(said).collect::<Vec<_>>(), want);
            assert_eq!(said(&v[n - 1]), last);
        };
        first(maps(1), 26, &["Map (Tier 6)|||Magic|73", "Map (Tier 16)|||Magic|83", "Map (Tier 14)|Originator|Originator Map (Tier 14)|Rare|81", "Map (Tier 16)|||Magic|83", "Map (Tier 5)|Corrupted implicit|Corrupted implicit|Magic|72"], "Map (Tier 16)|8 mods|8 mods|Rare|83");
        first(maps(7), 26, &["Map (Tier 14)|Originator|Originator Map (Tier 14)|Rare|81", "Blighted Map (Tier 14)||Blighted Map (Tier 14)|Normal|81"], "Map (Tier 16)|||Rare|83");
        first(jewels(1), 24, &["Ghastly Eye Jewel|Corrupted, 5 mods|Rare abyss jewel, corrupted, 5 mods|Rare|84", "Murderous Eye Jewel|Rare, ilvl 81|Rare abyss jewel, item level under 82|Rare|81", "Prismatic Jewel|||Unique|84", "Crimson Jewel|Magic|Magic or white jewel|Magic|82"], "Cobalt Jewel|Rare|Rare jewel|Rare|81");
        first(jewels(7), 24, &["Viridian Jewel|Rare|Rare jewel|Rare|84", "Cobalt Jewel|Corrupted implicit|Magic jewel with a corrupted implicit|Magic|83"], "Hypnotic Eye Jewel|Corrupted, 5 mods|Rare abyss jewel, corrupted, 5 mods|Rare|84");
        first(league(1), 22, &["Hydra's Head||Hydra's Head|Normal|83", "Blueprint: Bunker|ilvl 81|Blueprint, item level under 83|Rare|81", "Coral Reef Chart||Chart|Normal|83", "Contract: Repository|ilvl 84|Contract, item level 83+|Normal|84"], "Chronicle of Atzoatl||Chronicle of Atzoatl|Normal|83");
        first(league(7), 22, &["Blueprint: Records Office|ilvl 83|Blueprint, item level 83+|Magic|83", "Forbidden Tome|ilvl 84|Sanctum research, item level 83+|Normal|84"], "Expedition Logbook|ilvl 84|Logbook, item level 83+|Rare|84");
    }
}
