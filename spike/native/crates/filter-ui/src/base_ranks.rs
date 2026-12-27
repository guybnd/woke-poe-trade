//! Base ranks without a window (BaseRanks.vue's script, base-ranks-view.ts,
//! base-families.ts and the parts of gear.ts it uses): which bases a view
//! shows, in what order, and what a rank picked for them changes.
use crate::look::c;
use gpui::Rgba;
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use woke_loot::items::{Defence, Ns};
use woke_loot::weight_settings::{BaseMode, EXTRA_MAX, Weights, Wk};
use woke_loot::weights::base_rows;
use woke_loot::{Ctx, Str, levelling_gear, names};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Lane { Top, Exotic, R1, R2, R3, None, Never }
pub const ORDER: [Lane; 7] = [Lane::Top, Lane::Exotic, Lane::R1, Lane::R2, Lane::R3, Lane::None, Lane::Never];
impl Lane {
    pub fn label(self) -> &'static str { match self { Lane::Top => "Exotic, valuable", Lane::Exotic => "Exotic", Lane::R1 => "Rank 1", Lane::R2 => "Rank 2", Lane::R3 => "Rank 3", Lane::None => "Unranked", Lane::Never => "Never" } }
    pub fn ink(self) -> Rgba { c(match self { Lane::Top => 0xff4fd0, Lane::Exotic => 0xff8fc0, Lane::R1 => 0xf0d27a, Lane::R2 => 0xd2cab6, Lane::R3 => 0xc8925e, Lane::None => 0x8a8070, Lane::Never => 0xd46a5a }) }
    pub fn key(self) -> &'static str { match self { Lane::Top => "Shift+1", Lane::Exotic => "Shift+2", Lane::R1 => "1", Lane::R2 => "2", Lane::R3 => "3", Lane::None => "0", Lane::Never => "X" } }
    fn exotic(self) -> bool { matches!(self, Lane::Top | Lane::Exotic) }
    /// Its name in the settings (gear.moves).
    fn saved(self) -> &'static str { match self { Lane::R1 => "r1", Lane::R2 => "r2", Lane::R3 => "r3", _ => "none" } }
    fn read(s: &str) -> Option<Lane> { Some(match s { "r1" => Lane::R1, "r2" => Lane::R2, "r3" => Lane::R3, "none" => Lane::None, _ => return None }) }
}
/// A lane in a tooltip, Never with what it does.
pub fn lane_tip(l: Lane, first: &str, poe2: bool) -> String {
    if l != Lane::Never { first.into() } else if poe2 { format!("{first}\nHides the base in maps.") } else { format!("{first}\nHides the base in maps, except special ones such as white influenced gear.") }
}
pub const DEFENCES: [&str; 7] = ["AR", "EV", "ES", "AR/EV", "AR/ES", "EV/ES", "Ward"];
pub fn needs(d: &str) -> &'static str { match d { "AR" => "Str", "EV" => "Dex", "ES" => "Int", "AR/EV" => "Str/Dex", "AR/ES" => "Str/Int", _ => "Dex/Int" } }
pub fn defence_ink(part: &str) -> Rgba { c(match part { "AR" => 0xd0503c, "EV" => 0x4caf50, "ES" => 0x5a8cff, _ => 0xc8a050 }) }

/// Exotic bases have no Unranked, the rest no exotic lanes.
pub fn choices(exotic: bool) -> &'static [Lane] { if exotic { &[Lane::Top, Lane::Exotic, Lane::R1, Lane::R2, Lane::R3, Lane::Never] } else { &ORDER[2..] } }
/// From a rank into an exotic lane the rank goes first, so the exotic list shows it again.
fn moves_for(from: Lane, to: Lane, exotic: bool) -> Vec<Lane> {
    if from == to || (to.exotic() && !exotic) || (exotic && to == Lane::None) { return vec![] }
    if to.exotic() && !from.exotic() { vec![Lane::None, to] } else { vec![to] }
}
pub fn lane_of_key(key: &str, shift: bool) -> Option<Lane> {
    Some(match (key, shift) { ("1" | "!", true) => Lane::Top, ("2" | "@", true) => Lane::Exotic, (_, true) => return None, ("1", _) => Lane::R1, ("2", _) => Lane::R2, ("3", _) => Lane::R3, ("0", _) => Lane::None, ("x" | "delete", _) => Lane::Never, _ => return None })
}

// ---- slots and kinds ---------------------------------------------------------------

pub struct Slot { pub key: &'static str, pub label: &'static str, cats: &'static [&'static str], cats2: &'static [&'static str], pub at: (f32, f32, f32, f32) }
const ONE: &[&str] = &["Claw", "Dagger", "Rune Dagger", "One-Handed Sword", "One-Handed Axe", "One-Handed Mace", "Sceptre", "Wand", "Bow", "Staff", "Warstaff", "Two-Handed Sword", "Two-Handed Axe", "Two-Handed Mace"];
const TWO: &[&str] = &["Dagger", "One Hand Sword", "One Hand Axe", "One Hand Mace", "Flail", "Spear", "Sceptre", "Wand", "TrapTool", "Bow", "Crossbow", "Staff", "Warstaff", "Talisman", "Two Hand Sword", "Two Hand Axe", "Two Hand Mace"];
pub fn weapons(poe2: bool) -> &'static [&'static str] { if poe2 { TWO } else { ONE } }
/// Inventory cells: the weapon left, the body in the middle, rings beside it.
pub const DOLL: [Slot; 10] = [
    Slot { key: "weapon", label: "Weapons", cats: ONE, cats2: TWO, at: (0., 1., 2., 4.) },
    Slot { key: "helm", label: "Helmets", cats: &["Helmet"], cats2: &["Helmet"], at: (3., 0., 2., 2.) },
    Slot { key: "amulet", label: "Amulets", cats: &["Amulet"], cats2: &["Amulet"], at: (5., 1.5, 1., 1.) },
    Slot { key: "ring", label: "Rings", cats: &["Ring"], cats2: &["Ring"], at: (2., 3., 1., 1.) },
    Slot { key: "body", label: "Body armours", cats: &["Body Armour"], cats2: &["Body Armour"], at: (3., 2., 2., 3.) },
    Slot { key: "ring", label: "Rings", cats: &["Ring"], cats2: &["Ring"], at: (5., 3., 1., 1.) },
    Slot { key: "shield", label: "Shields", cats: &["Shield"], cats2: &["Shield", "Buckler", "Focus"], at: (6., 1., 2., 4.) },
    Slot { key: "gloves", label: "Gloves", cats: &["Gloves"], cats2: &["Gloves"], at: (0., 5.2, 2., 2.) },
    Slot { key: "belt", label: "Belts", cats: &["Belt"], cats2: &["Belt"], at: (3., 5.2, 2., 1.) },
    Slot { key: "boots", label: "Boots", cats: &["Boots"], cats2: &["Boots"], at: (6., 5.2, 2., 2.) },
];
impl Slot {
    pub fn cats(&self, poe2: bool) -> &'static [&'static str] { if poe2 { self.cats2 } else { self.cats } }
    pub fn label(&self, poe2: bool) -> &'static str { if poe2 && self.key == "shield" { "Off hands" } else { self.label } }
}
pub fn kind_label(poe2: bool, k: &'static str) -> &'static str {
    match k {
        "Claw" => "Claws", "Dagger" => "Daggers", "Rune Dagger" => "Rune daggers", "One-Handed Sword" | "One Hand Sword" => "One hand swords", "One-Handed Axe" | "One Hand Axe" => "One hand axes", "One-Handed Mace" | "One Hand Mace" => "One hand maces",
        "Sceptre" => "Sceptres", "Wand" => "Wands", "Bow" => "Bows", "Staff" => "Staves", "Warstaff" => if poe2 { "Quarterstaves" } else { "Warstaves" }, "Two-Handed Sword" | "Two Hand Sword" => "Two hand swords", "Two-Handed Axe" | "Two Hand Axe" => "Two hand axes",
        "Two-Handed Mace" | "Two Hand Mace" => "Two hand maces", "Quiver" => "Quivers", "Flail" => "Flails", "Spear" => "Spears", "Talisman" => "Talismans", "Crossbow" => "Crossbows", "Focus" => "Foci", "Buckler" => "Bucklers", "TrapTool" => "Traps",
        "Helmet" => "Helmets", "Body Armour" => "Body armours", "Shield" => "Shields", "Amulet" => "Amulets", "Ring" => "Rings", "Belt" => "Belts", k => k,
    }
}
/// All gear's folds, each one category.
pub fn groups(poe2: bool) -> Vec<&'static str> {
    let armour: &[&str] = if poe2 { &["Helmet", "Body Armour", "Gloves", "Boots", "Shield", "Buckler", "Focus", "Amulet", "Ring", "Belt", "Quiver"] } else { &["Helmet", "Body Armour", "Gloves", "Boots", "Shield", "Amulet", "Ring", "Belt", "Quiver"] };
    armour.iter().chain(weapons(poe2)).copied().collect()
}

// ---- families ------------------------------------------------------------------------

pub type Family = (&'static str, &'static str);
/// The art's path inside its web address.
pub fn art_path(icon: &str) -> Option<String> {
    if let Some(own) = icon.strip_prefix("/images/poe2-art/") { return Some(own.strip_suffix(".png").unwrap_or(own).into()) }
    let seg = icon.split("/image/").nth(1)?.split('/').next()?;
    let (mut bytes, mut bits, mut n) = (vec![], 0u32, 0);
    for ch in seg.bytes() {
        let v = match ch { b'A'..=b'Z' => ch - b'A', b'a'..=b'z' => ch - b'a' + 26, b'0'..=b'9' => ch - b'0' + 52, b'-' | b'+' => 62, b'_' | b'/' => 63, _ => break };
        bits = bits << 6 | u32::from(v);
        n += 6;
        if n >= 8 { n -= 8; bytes.push((bits >> n) as u8); }
    }
    let v: Value = serde_json::from_slice(&bytes).ok()?;
    let f = v.get(2)?.get("f")?.as_str()?;
    Some(f.strip_prefix("2DItems/").unwrap_or(f).into())
}
pub fn family(name: &str, icon: Option<&str>) -> Option<Family> {
    if name.starts_with("Runemastered ") { return Some(("runemastered", "Runemastered")) }
    if name.starts_with("Runeforged ") { return Some(("runeforged", "Runeforged")) }
    let p = art_path(icon?)?;
    let has = |w: &str| p.contains(w);
    let any = |a: &str, ends: &[&str]| ends.iter().any(|e| p.contains(&format!("{a}{e}")));
    let ritual = ["Str", "Dex", "Int"].iter().any(|s| any(&format!("Ritual{s}"), &["Gloves", "Boots"]));
    let f = if p.to_lowercase().contains("talisman") { ("talisman", "Talismans") } else if ["Helmet", "Gloves", "Boots"].iter().any(|s| has(&format!("Spirit{s}BaseType"))) { ("runic", "Runic (ward)") } else if has("BreachlordRing") { ("breachring", "Breach rings") }
        else if has("LakeRing") { ("lakering", "Lake rings") } else if has("/Heist") || p.starts_with("Heist") || has("HeistShield") { ("heist", "Heist gear") } else if ritual { ("ritual", "Ritual gear") } else if has("Abyss") || p.ends_with("Eye") { ("abyss", "Abyss") }
        else if has("MaskCrown") || p.ends_with("HelmetStrDexR") || p.ends_with("HelmetDexIntR") { ("crown", "Crowns and masks") } else { return None };
    // Jet Amulet and an orb share talisman art.
    (f.0 != "talisman" || name.ends_with("Talisman")).then_some(f)
}

// ---- the settings -----------------------------------------------------------------------

/// Bases with a lane of your own, from the saved gear settings.
pub fn moved(gear: &Value) -> Vec<(Str, Lane)> { gear["moves"].as_object().into_iter().flatten().filter_map(|(k, v)| Some((Str::from(k.as_str()), Lane::read(v.as_str()?)?))).collect() }
fn put(gear: &mut Value, f: impl FnOnce(&mut serde_json::Map<String, Value>)) {
    if !gear.is_object() { *gear = json!({}) }
    let Some(o) = gear.as_object_mut() else { return };
    o.insert("on".into(), true.into());
    f(o);
}
fn put_moves(gear: &mut Value, moves: &[(Str, Lane)]) { let v: serde_json::Map<String, Value> = moves.iter().map(|(b, l)| (b.to_string(), l.saved().into())).collect(); put(gear, |o| { o.insert("moves".into(), v.into()); }) }
/// Bases in Never: a mode of its own on top of the base's rank.
pub fn nevers(w: &Weights) -> impl Iterator<Item = &Str> { w.bases.iter().filter(|b| b.1 == BaseMode::Never).map(|b| &b.0) }
/// How many bases Reset ranks puts back.
pub fn moved_count(gear: &Value, w: &Weights) -> usize {
    let mut all: HashSet<Str> = moved(gear).into_iter().map(|m| m.0).collect();
    all.extend(nevers(w).cloned());
    all.len()
}
/// Back to the filter's ranks. A rank set on a test drop alone stays.
pub fn reset(gear: &mut Value, w: &mut Weights) {
    let moves = moved(gear);
    w.bases.retain(|b| b.1 != BaseMode::Never);
    w.ranks.retain(|r| !moves.iter().any(|m| m.0 == r.0));
    put_moves(gear, &[]);
}

// ---- extra scores ---------------------------------------------------------------------------

/// The extra score of a base, or of a whole class, in points.
pub fn extra_of(w: &Weights, name: &str) -> f64 { w.extra.iter().find(|x| x.0 == *name).map_or(0., |x| x.1) }
/// The one extra score they all have; None when they differ.
pub fn same_extra<'a>(w: &Weights, names: impl IntoIterator<Item = &'a Str>) -> Option<f64> {
    let mut all = names.into_iter().map(|n| extra_of(w, n));
    let first = all.next()?;
    all.all(|p| p == first).then_some(first)
}
/// A new extra score for each: 0 takes it off.
pub fn put_extra(w: &mut Weights, names: &[Str], to: impl Fn(f64) -> f64) {
    for n in names {
        let p = woke_loot::js::round(to(extra_of(w, n))).clamp(-EXTRA_MAX, EXTRA_MAX) + 0.;
        match w.extra.iter_mut().find(|x| x.0 == *n) {
            Some(x) => x.1 = p,
            None => w.extra.push((n.clone(), p)),
        }
    }
    w.extra.retain(|x| x.1 != 0.);
}
pub fn signed(p: f64) -> String { if p > 0. { format!("+{p}") } else { format!("{}", p + 0.) } }

// ---- the board ----------------------------------------------------------------------------

pub struct Info { pub name: Str, pub cat: Str, pub class: Option<Str>, pub defence: Option<&'static str>, pub drop: u16, pub icon: Option<String>, pub family: Option<Family>, pub exotic: bool }
/// Every gear base and its facts: the same for as long as the game is.
pub struct Bases { pub list: Vec<Info>, at: HashMap<Str, usize>, ours: HashMap<Str, Wk> }
/// How a weapon is held, by its category (gear-bases.ts).
fn held(cat: &str, poe2: bool) -> Option<&'static str> {
    Some(match cat {
        "Rune Dagger" | "Sceptre" | "Wand" | "TrapTool" => "Caster",
        "Staff" => if poe2 { "Caster" } else { "2H" },
        "Bow" | "Crossbow" => "Bow",
        "Warstaff" | "Talisman" => "2H",
        c if c.starts_with("Two") => "2H",
        c if weapons(poe2).contains(&c) => "1H",
        _ => return None,
    })
}
/// Bases that only exist as one unique, whose art stands in for theirs.
pub fn only_as(name: &str) -> Option<&'static str> { match name { "Ring" => Some("Kalandra's Touch"), "Ruby Amulet" => Some("Star of Wraeclast"), _ => None } }
fn word(d: Defence) -> &'static str { match d { Defence::Ar => "AR", Defence::Ev => "EV", Defence::Es => "ES", Defence::ArEv => "AR/EV", Defence::ArEs => "AR/ES", Defence::EvEs => "EV/ES", Defence::Ward => "Ward", Defence::All => "All" } }
impl Bases {
    pub fn new(cx: &Ctx, icon: impl Fn(&str) -> Option<String>) -> Bases {
        let ranks = &cx.tables.ranks;
        let mut names = levelling_gear::gear_bases(cx);
        names.extend([&ranks.r1, &ranks.r2, &ranks.r3].into_iter().flatten().filter(|b| cx.gear_class(b).is_some()).cloned());
        names.sort();
        names.dedup();
        let exotics: HashSet<&Str> = ranks.x1.iter().chain(&ranks.x2).collect();
        let list: Vec<Info> = names.into_iter().filter_map(|n| {
            let it = cx.items.get(Ns::Item, &n)?;
            let icon = icon(&n).or_else(|| icon(only_as(&n)?));
            Some(Info { cat: it.category.clone()?, class: cx.gear_class(&n), defence: it.defence.map(word), drop: cx.facts.get(&n).map_or(0, |f| f.0), family: family(&n, icon.as_deref()), icon, exotic: exotics.contains(&n), name: n })
        }).collect();
        Bases { at: list.iter().enumerate().map(|(i, b)| (b.name.clone(), i)).collect(), ours: base_rows(cx, &Weights::defaults(cx.tables.game)).into_iter().map(|r| (r.name, r.rank)).collect(), list }
    }
    pub fn find(&self, name: &str) -> Option<usize> { self.at.get(name).copied() }
    fn our_lane(&self, i: usize) -> Lane { match self.ours.get(&self.list[i].name) { Some(Wk::R1) => Lane::R1, Some(Wk::R2) => Lane::R2, Some(Wk::R3) => Lane::R3, _ => Lane::None } }
    /// Every base's lane, as the settings have them.
    pub fn lanes(&self, gear: &Value, w: &Weights) -> Vec<Lane> {
        let moves: HashMap<Str, Lane> = moved(gear).into_iter().collect();
        let never: HashSet<&Str> = nevers(w).collect();
        let own: HashMap<&Str, Wk> = w.ranks.iter().map(|r| (&r.0, r.1)).collect();
        self.list.iter().enumerate().map(|(i, b)| match moves.get(&b.name).copied().unwrap_or_else(|| self.our_lane(i)) {
            Lane::None if b.exotic => if own.get(&b.name).copied().or_else(|| self.ours.get(&b.name).copied()) == Some(Wk::X1) { Lane::Top } else { Lane::Exotic },
            l => l,
        }).enumerate().map(|(i, l)| if never.contains(&self.list[i].name) { Lane::Never } else { l }).collect()
    }
    /// A rank for these bases, each by the moves its own lane needs; the rare
    /// score's rank follows. False: nothing moves.
    pub fn rank(&self, bases: &[usize], to: Lane, lanes: &[Lane], gear: &mut Value, w: &mut Weights) -> bool {
        let mut any = false;
        let mut moves = moved(gear);
        for i in bases {
            let b = &self.list[*i];
            for m in moves_for(lanes[*i], to, b.exotic) {
                any = true;
                if to == Lane::Never || lanes[*i] == Lane::Never { w.bases.retain(|x| x.0 != b.name) }
                if m == Lane::Never { w.bases.push((b.name.clone(), BaseMode::Never)); continue }
                let ours = self.ours.get(&b.name).copied();
                if m.exotic() {
                    let ours = if ours == Some(Wk::X1) { Wk::X1 } else { Wk::X2 };
                    w.set_rank(&b.name, ours, if m == Lane::Top { Wk::X1 } else { Wk::X2 });
                    continue;
                }
                moves.retain(|x| x.0 != b.name);
                if self.our_lane(*i) != m { moves.push((b.name.clone(), m)) }
                let rank = match m { Lane::R1 => Wk::R1, Lane::R2 => Wk::R2, Lane::R3 => Wk::R3, Lane::None => Wk::R0, _ => continue };
                if let Some(ours) = ours.filter(|o| !matches!(o, Wk::X1 | Wk::X2)) { w.set_rank(&b.name, ours, rank) }
            }
        }
        if any { put_moves(gear, &moves) }
        any
    }
    /// Its tooltip's line.
    pub fn note(&self, i: usize, lane: Lane, gear: &Value, w: &Weights) -> String {
        let b = &self.list[i];
        let mut out = vec![lane.label().to_string()];
        if w.on {
            let (own, class) = (extra_of(w, &b.name), b.class.as_ref().map(|c| (c, extra_of(w, c))).filter(|c| c.1 != 0.));
            if own != 0. { out.push(format!("extra score {}", signed(own))) }
            if let Some((c, p)) = class { out.push(format!("all {c} {}", signed(p))) }
        }
        if let Some(u) = only_as(&b.name) { out.push(format!("only exists as {u}, never drops as a base")) }
        if moved(gear).iter().any(|m| m.0 == b.name) { out.push(format!("was {}", self.our_lane(i).label())) }
        out.extend(b.family.map(|f| f.1.to_string()));
        if b.exotic { out.push(format!("the Exotic bases rules show it first ({})", names::tier_label(if self.ours.get(&b.name) == Some(&Wk::X1) { "exotic_valuable" } else { "exotic" }))) }
        out.join(" · ")
    }
    /// Armour your build doesn't wear, by its defences, and weapons it doesn't
    /// use, by how they're held: what it wears itself and Never stay out.
    pub fn off_build(&self, lanes: &[Lane], own: &[Str], poe2: bool) -> Vec<usize> {
        let mine: Vec<&Info> = own.iter().filter_map(|n| Some(&self.list[self.find(n)?])).collect();
        let wears: HashSet<&str> = mine.iter().filter_map(|i| i.defence).collect();
        let holds: HashSet<&str> = mine.iter().filter_map(|i| held(&i.cat, poe2)).collect();
        if wears.is_empty() && holds.is_empty() { return vec![] }
        (0..self.list.len()).filter(|i| {
            let b = &self.list[*i];
            if lanes[*i] == Lane::Never || own.contains(&b.name) { return false }
            !wears.is_empty() && b.defence.is_some_and(|d| !wears.contains(d)) || !holds.is_empty() && held(&b.cat, poe2).is_some_and(|h| !holds.contains(h))
        }).collect()
    }
    /// The picture of a list: its best ranked base with art.
    pub fn top_art(&self, list: &[usize], lanes: &[Lane]) -> Option<&str> {
        list.iter().filter(|i| self.list[**i].icon.is_some()).min_by_key(|i| (lanes[**i], std::cmp::Reverse(self.list[**i].drop))).and_then(|i| self.list[*i].icon.as_deref())
    }
    /// A kind's picture: its highest drop level base with art.
    pub fn kind_art(&self, cat: &str) -> Option<&str> {
        let mut best: Option<&Info> = None;
        for b in self.list.iter().filter(|b| b.cat == cat && b.icon.is_some()) { if best.is_none_or(|x| b.drop > x.drop) { best = Some(b) } }
        best?.icon.as_deref()
    }
    pub fn in_cats(&self, cats: &[&str]) -> Vec<usize> { (0..self.list.len()).filter(|i| cats.contains(&self.list[*i].cat.as_str())).collect() }
    /// By rank, then the highest drop level, then name.
    pub fn sort(&self, list: &mut [usize], lanes: &[Lane]) { list.sort_by(|a, b| { let (x, y) = (&self.list[*a], &self.list[*b]); lanes[*a].cmp(&lanes[*b]).then(y.drop.cmp(&x.drop)).then_with(|| x.name.to_lowercase().cmp(&y.name.to_lowercase())) }) }
    pub fn passes(&self, i: usize, query: &str, defence: Option<&str>, level: u16) -> bool {
        let b = &self.list[i];
        (query.is_empty() || b.name.to_lowercase().contains(query)) && b.drop >= level
            && defence.is_none_or(|d| b.defence == Some(d) || !matches!(b.cat.as_str(), "Helmet" | "Body Armour" | "Gloves" | "Boots" | "Shield"))
    }
    /// The rows of one list: 3 or more of a family in one lane fold into one.
    pub fn fold(&self, mut list: Vec<usize>, lanes: &[Lane], at: &str, open: &HashSet<String>) -> Vec<Row> {
        self.sort(&mut list, lanes);
        let mut out = vec![];
        for lane in ORDER {
            let mine: Vec<usize> = list.iter().copied().filter(|i| lanes[*i] == lane).collect();
            let mut done = vec![];
            for i in &mine {
                let kin: Vec<usize> = match self.list[*i].family { Some(f) => mine.iter().copied().filter(|x| self.list[*x].family == Some(f)).collect(), None => vec![] };
                let Some(f) = self.list[*i].family.filter(|_| kin.len() >= 3) else { out.push(Row::Base { base: *i, kid: false }); continue };
                if done.contains(&f.0) { continue }
                done.push(f.0);
                let key = format!("{at}:{lane:?}:{}", f.0);
                let shown = open.contains(&key);
                out.push(Row::Family { key, label: f.1, open: shown, bases: kin.clone() });
                if shown { out.extend(kin.into_iter().map(|base| Row::Base { base, kid: true })) }
            }
        }
        out
    }
}
#[derive(Debug, Clone, PartialEq)]
pub enum Row { Base { base: usize, kid: bool }, Family { key: String, label: &'static str, open: bool, bases: Vec<usize> }, Group { cat: &'static str, open: bool, count: usize, all: Vec<usize> } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn moves_between_lanes() {
        assert_eq!(moves_for(Lane::R1, Lane::Top, true), [Lane::None, Lane::Top]);
        assert_eq!(moves_for(Lane::Exotic, Lane::Top, true), [Lane::Top]);
        assert!(moves_for(Lane::R1, Lane::Exotic, false).is_empty() && moves_for(Lane::Exotic, Lane::None, true).is_empty());
        assert_eq!((lane_of_key("1", false), lane_of_key("1", true), lane_of_key("delete", false), lane_of_key("3", true)), (Some(Lane::R1), Some(Lane::Top), Some(Lane::Never), None));
    }
    #[test]
    fn families_by_art() {
        // [25,14,{"f":"2DItems/Rings/HeistRing1","w":1}]
        let icon = "https://web.poecdn.com/gen/image/WzI1LDE0LHsiZiI6IjJESXRlbXMvUmluZ3MvSGVpc3RSaW5nMSIsInciOjF9XQ/0/x.png";
        assert_eq!(art_path(icon).as_deref(), Some("Rings/HeistRing1"));
        assert_eq!(family("Cogwork Ring", Some(icon)), Some(("heist", "Heist gear")));
        assert_eq!(family("Runeforged Vest", None), Some(("runeforged", "Runeforged")));
        assert_eq!(family("Jet Amulet", Some("/images/poe2-art/Amulets/Talisman1.png")), None);
    }
    fn board(names: &[(&str, u16, Wk, bool)]) -> Bases {
        let list: Vec<Info> = names.iter().map(|(n, drop, _, exotic)| Info { name: Str::from(*n), cat: "Helmet".into(), class: Some("Helmets".into()), defence: Some("AR"), drop: *drop, icon: None, family: n.starts_with("Rune").then_some(("runic", "Runic (ward)")), exotic: *exotic }).collect();
        Bases { at: list.iter().enumerate().map(|(i, b)| (b.name.clone(), i)).collect(), ours: names.iter().map(|x| (Str::from(x.0), x.2)).collect(), list }
    }
    #[test]
    fn ranks_follow_into_the_score() {
        let b = board(&[("Hat", 60, Wk::R2, false), ("Crown", 80, Wk::X2, true)]);
        let (mut gear, mut w) = (Value::Null, Weights::defaults(woke_loot::tuning::Game::Poe1));
        let lanes = b.lanes(&gear, &w);
        assert_eq!(lanes, [Lane::R2, Lane::Exotic]);
        assert!(b.rank(&[0, 1], Lane::R1, &lanes, &mut gear, &mut w));
        assert_eq!(moved(&gear).len(), 2);
        assert_eq!(w.ranks, [("Hat".into(), Wk::R1)]);
        let lanes = b.lanes(&gear, &w);
        assert_eq!(lanes, [Lane::R1, Lane::R1]);
        // Back where it was: nothing left of the move.
        b.rank(&[0], Lane::R2, &lanes, &mut gear, &mut w);
        b.rank(&[1], Lane::Top, &lanes, &mut gear, &mut w);
        assert_eq!((moved(&gear).len(), w.ranks.clone()), (0, vec![("Crown".into(), Wk::X1)]));
        assert_eq!(b.lanes(&gear, &w), [Lane::R2, Lane::Top]);
        // Never sits on top of the rank, and any other move takes it off.
        let lanes = b.lanes(&gear, &w);
        b.rank(&[0, 1], Lane::Never, &lanes, &mut gear, &mut w);
        let lanes = b.lanes(&gear, &w);
        assert_eq!((lanes.clone(), moved(&gear).len(), moved_count(&gear, &w), w.ranks.len()), (vec![Lane::Never; 2], 0, 2, 1));
        b.rank(&[0], Lane::R3, &lanes, &mut gear, &mut w);
        assert_eq!((b.lanes(&gear, &w), w.bases.len()), (vec![Lane::R3, Lane::Never], 1));
        reset(&mut gear, &mut w);
        assert_eq!((b.lanes(&gear, &w), moved_count(&gear, &w)), (vec![Lane::R2, Lane::Top], 0));
    }
    #[test]
    fn what_the_build_does_not_use() {
        let mut b = board(&[("Hat", 60, Wk::R2, false), ("Hood", 60, Wk::R2, false), ("Bow", 1, Wk::R3, false), ("Rod", 1, Wk::R3, false), ("Ring", 1, Wk::R3, false)]);
        for (i, (cat, def)) in [("Helmet", Some("AR")), ("Helmet", Some("EV")), ("Bow", None), ("Staff", None), ("Ring", None)].into_iter().enumerate() { (b.list[i].cat, b.list[i].defence) = (cat.into(), def) }
        let lanes = vec![Lane::R1; 5];
        let own = |l: &[&str]| l.iter().map(|n| Str::from(*n)).collect::<Vec<_>>();
        assert_eq!(b.off_build(&lanes, &own(&["Hat", "Rod"]), false), [1, 2]);
        // Only armour known: every weapon stays. Nothing known: no button.
        assert_eq!(b.off_build(&lanes, &own(&["Hood"]), true), [0]);
        assert!(b.off_build(&lanes, &own(&["Ring"]), true).is_empty() && b.off_build(&[Lane::Never; 5], &own(&["Hat", "Rod"]), false).is_empty());
        assert_eq!([held("Staff", true), held("Staff", false), held("Spear", true), held("Shield", true)], [Some("Caster"), Some("2H"), Some("1H"), None]);
    }
    #[test]
    fn extra_scores() {
        let mut w = Weights::defaults(woke_loot::tuning::Game::Poe1);
        let (hat, crown): (Str, Str) = ("Hat".into(), "Crown".into());
        put_extra(&mut w, &[hat.clone(), crown.clone()], |_| 12.4);
        assert_eq!(same_extra(&w, [&hat, &crown]), Some(12.));
        put_extra(&mut w, &[hat.clone()], |n| n + 200.);
        assert_eq!((extra_of(&w, "Hat"), same_extra(&w, [&hat, &crown])), (99., None));
        put_extra(&mut w, &[hat, crown], |_| 0.);
        assert!(w.extra.is_empty());
    }
    #[test]
    fn three_of_a_family_fold() {
        let b = board(&[("Rune A", 10, Wk::R1, false), ("Rune B", 50, Wk::R1, false), ("Rune C", 30, Wk::R1, false), ("Hat", 40, Wk::R1, false)]);
        let lanes = vec![Lane::R1; 4];
        let shut = b.fold(vec![0, 1, 2, 3], &lanes, "one", &HashSet::new());
        assert_eq!(shut.len(), 2);
        let Row::Family { key, bases, .. } = &shut[0] else { panic!("{shut:?}") };
        assert_eq!(bases, &[1, 2, 0]);
        assert_eq!(b.fold(vec![0, 1, 2, 3], &lanes, "one", &HashSet::from([key.clone()])).len(), 5);
    }
}
