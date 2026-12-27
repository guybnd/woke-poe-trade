//! Which rule a dropped item hits, and what it does to it (match.ts, poe2/match.ts).

use crate::doc::{Action, Block, Cond, Doc, Visibility};
use crate::{Str, js, tuning::Game};
use serde::Deserialize;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::sync::{Arc, OnceLock};

/// What is known of a dropped item; None is "can't tell".
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Facts {
    pub name: Str,
    pub item_class: Option<Str>,
    pub base_type: Option<Str>,
    pub rarity: Option<Str>,
    pub item_level: Option<f64>,
    pub drop_level: Option<f64>,
    pub quality: Option<f64>,
    pub stack_size: Option<f64>,
    pub map_tier: Option<f64>,
    pub gem_level: Option<f64>,
    pub width: Option<f64>,
    pub height: Option<f64>,
    pub memory_strands: Option<f64>,
    pub socket_groups: Option<Vec<Str>>,
    pub identified: Option<bool>,
    pub corrupted: Option<bool>,
    pub mirrored: Option<bool>,
    pub fractured: Option<bool>,
    pub synthesised: Option<bool>,
    pub replica: Option<bool>,
    pub foulborn: Option<bool>,
    pub fated: Option<bool>,
    pub vestigial: Option<bool>,
    pub transfigured: Option<bool>,
    /// The base as the filter knows it, where it isn't the item's own.
    pub filter_base: Option<Str>,
    pub imbued: Option<bool>,
    pub zana_memory: Option<bool>,
    pub exceptional: Option<bool>,
    pub crucible_tree: Option<bool>,
    pub blighted_map: Option<bool>,
    pub uber_blighted_map: Option<bool>,
    pub any_enchantment: Option<bool>,
    pub has_implicit_mod: Option<bool>,
    pub exarch_tier: Option<f64>,
    pub eater_tier: Option<f64>,
    pub unidentified_item_tier: Option<f64>,
    pub corrupted_mods: Option<f64>,
    pub enchantment_passive_num: Option<f64>,
    pub enchant_passive_nodes: Option<Vec<Str>>,
    pub enchantments: Option<Vec<Str>>,
    pub influences: Vec<Str>,
    pub explicit_mod_names: Vec<Str>,
    pub area_level: Option<f64>,
    pub waystone_tier: Option<f64>,
    pub socket_count: Option<f64>,
    pub twice_corrupted: Option<bool>,
    pub vaal_unique: Option<bool>,
    pub vaal_unique_mod: Option<bool>,
    pub base_armour: Option<f64>,
    pub base_evasion: Option<f64>,
    pub base_energy_shield: Option<f64>,
}
impl Facts {
    /// The base the filter reads.
    pub fn base(&self) -> Option<&Str> {
        self.filter_base.as_ref().or(self.base_type.as_ref())
    }
}

/// True, false, or None: can't tell from what is known.
pub type Tri = Option<bool>;

fn compare(op: &str, a: f64, b: f64) -> bool {
    match op {
        "<" => a < b,
        "<=" => a <= b,
        ">" => a > b,
        ">=" => a >= b,
        "!=" | "!" => a != b,
        _ => a == b,
    }
}
fn not(op: &str) -> bool {
    op == "!=" || op == "!"
}
fn numeric(c: &Cond, actual: Option<f64>) -> Tri {
    let actual = actual?;
    let mut values = c.values.iter().map(|v| js::number(v)).filter(|v| !v.is_nan()).peekable();
    values.peek()?;
    Some(if not(&c.op) { values.all(|v| actual != v) } else { values.any(|v| compare(&c.op, actual, v)) })
}
fn boolean(c: &Cond, actual: Option<bool>) -> Tri {
    let want = c.values.first().is_none_or(|v| v.eq_ignore_ascii_case("true"));
    Some((actual? == want) != not(&c.op))
}
fn strings(c: &Cond, actual: Option<&[Str]>) -> Tri {
    let list = actual?;
    if let Some(count) = c.count {
        let hits = list.iter().filter(|a| c.values.iter().any(|v| a.contains(v.as_str()))).count();
        return Some(compare(if c.op.is_empty() { ">=" } else { &c.op }, hits as f64, count as f64));
    }
    let exact = c.op == "==";
    let hit = c.values.iter().any(|v| list.iter().any(|a| if exact { a == v } else { a.contains(v.as_str()) }));
    Some(hit != not(&c.op))
}
fn rarity(c: &Cond, actual: Option<&Str>) -> Tri {
    let actual = actual.filter(|a| !a.is_empty())?;
    let at = |r: &str| ["Normal", "Magic", "Rare", "Unique"].iter().position(|x| *x == r).map_or(-1.0, |i| i as f64);
    Some(match c.op.as_str() {
        "" | "=" | "==" => c.has(actual),
        "!=" | "!" => !c.has(actual),
        op => c.values.iter().any(|v| compare(op, at(actual), at(v))),
    })
}
fn sockets(c: &Cond, groups: Option<&[Str]>, linked: bool) -> bool {
    let groups = groups.unwrap_or_default();
    let all;
    let empty = [Str::new()];
    let pools: &[Str] = if linked {
        if groups.is_empty() { &empty } else { groups }
    } else {
        all = [groups.iter().map(|g| g.as_str()).collect::<String>().into()];
        &all
    };
    c.values.iter().any(|v| {
        let digits = v.bytes().take_while(u8::is_ascii_digit).count();
        let (n, colours) = v.split_at(digits);
        let colours = colours.to_ascii_uppercase();
        if !colours.bytes().all(|b| b"RGBWAD".contains(&b)) {
            return false;
        }
        let n = (digits > 0).then(|| js::number(n));
        pools.iter().any(|pool| n.is_none_or(|n| compare(&c.op, js::len(pool) as f64, n)) && colours.chars().all(|ch| pool.matches(ch).count() >= colours.matches(ch).count()))
    })
}
fn influence(c: &Cond, actual: &[Str]) -> bool {
    if c.has("None") {
        return actual.is_empty();
    }
    let has = |v: &Str| actual.contains(v);
    if c.op == "==" { c.values.iter().all(has) } else { c.values.iter().any(has) }
}

/// One condition on its own.
pub fn eval(game: Game, c: &Cond, i: &Facts) -> Tri {
    let of_class = |ok: fn(&str) -> bool, n: Option<f64>| match &i.item_class {
        Some(cls) if !ok(cls) => Some(false),
        _ => numeric(c, n),
    };
    // Only a corrupted unique can be one of these.
    let vaal = |v: Option<bool>| boolean(c, if i.rarity.as_ref().is_some_and(|r| r != "Unique") || i.corrupted == Some(false) { Some(false) } else { v });
    match c.key.as_str() {
        "Class" => strings(c, i.item_class.as_ref().map(std::slice::from_ref)),
        "BaseType" => strings(c, i.base().map(std::slice::from_ref)),
        "Rarity" => rarity(c, i.rarity.as_ref()),
        "ItemLevel" => numeric(c, i.item_level),
        "DropLevel" => numeric(c, i.drop_level),
        "Quality" => numeric(c, i.quality),
        "AreaLevel" => numeric(c, i.area_level),
        "MapTier" => of_class(|x| x == "Maps", i.map_tier),
        "GemLevel" => of_class(|x| x.contains("Gem"), i.gem_level),
        "WaystoneTier" => of_class(|x| x == "Waystones", i.waystone_tier),
        "StackSize" => numeric(c, Some(i.stack_size.unwrap_or(1.0))),
        "Width" => numeric(c, i.width),
        "Height" => numeric(c, i.height),
        "MemoryStrands" => numeric(c, i.memory_strands),
        "CorruptedMods" => numeric(c, i.corrupted_mods),
        "EnchantmentPassiveNum" => numeric(c, i.enchantment_passive_num.or(i.enchantments.as_ref().map(|_| 0.0))),
        "LinkedSockets" | "SocketGroup" if game == Game::Poe2 || i.socket_count.is_some() => None,
        "LinkedSockets" => numeric(c, Some(i.socket_groups.iter().flatten().map(|g| js::len(g)).filter(|n| *n > 1).max().unwrap_or(0) as f64)),
        "SocketGroup" => Some(sockets(c, i.socket_groups.as_deref(), true)),
        "Sockets" if game == Game::Poe2 || i.socket_count.is_some() => numeric(c, i.socket_count),
        "Sockets" => Some(sockets(c, i.socket_groups.as_deref(), false)),
        "TwiceCorrupted" => boolean(c, i.twice_corrupted),
        "IsVaalUnique" => vaal(i.vaal_unique),
        "HasVaalUniqueMod" => vaal(i.vaal_unique_mod),
        "BaseArmour" => numeric(c, i.base_armour),
        "BaseEvasion" => numeric(c, i.base_evasion),
        "BaseEnergyShield" => numeric(c, i.base_energy_shield),
        "Identified" => boolean(c, i.identified),
        "Corrupted" => boolean(c, i.corrupted),
        "Mirrored" => boolean(c, i.mirrored),
        "FracturedItem" => boolean(c, i.fractured),
        "SynthesisedItem" => boolean(c, i.synthesised),
        "Replica" => boolean(c, i.replica),
        "Foulborn" => boolean(c, i.foulborn),
        "Fated" => boolean(c, i.fated),
        "Vestigial" => boolean(c, i.vestigial),
        "TransfiguredGem" => boolean(c, i.transfigured),
        "BlightedMap" => boolean(c, i.blighted_map),
        "UberBlightedMap" => boolean(c, i.uber_blighted_map),
        "Imbued" => boolean(c, i.imbued),
        "ZanaMemory" => boolean(c, i.zana_memory),
        "Exceptional" => boolean(c, i.exceptional),
        "ShaperItem" => boolean(c, Some(i.influences.iter().any(|x| x == "Shaper"))),
        "ElderItem" => boolean(c, Some(i.influences.iter().any(|x| x == "Elder"))),
        "HasCruciblePassiveTree" => boolean(c, i.crucible_tree),
        "AnyEnchantment" => boolean(c, i.any_enchantment),
        "HasImplicitMod" => boolean(c, i.has_implicit_mod),
        "HasSearingExarchImplicit" => numeric(c, i.exarch_tier),
        "HasEaterOfWorldsImplicit" => numeric(c, i.eater_tier),
        "UnidentifiedItemTier" => numeric(c, if i.identified == Some(true) { Some(0.0) } else { i.unidentified_item_tier }),
        "HasInfluence" => Some(influence(c, &i.influences)),
        "HasExplicitMod" => strings(c, Some(if i.identified == Some(false) { &[] } else { &i.explicit_mod_names })),
        "HasEnchantment" => strings(c, i.enchantments.as_deref()),
        "EnchantmentPassiveNode" => strings(c, i.enchant_passive_nodes.as_deref()),
        _ => None,
    }
}
fn eval_block(game: Game, b: &Block, i: &Facts) -> Tri {
    let mut out = Some(true);
    for c in &b.conditions {
        match eval(game, c, i) {
            Some(false) => return Some(false),
            None if !c.assume_met => out = None,
            _ => {}
        }
    }
    out
}

/// What the filter does with an item.
#[derive(Debug, Clone)]
pub struct Match<'d> {
    /// The rule that decides; None when no rule fits.
    pub rule: Option<&'d Block>,
    /// Rules before it that fit and go on.
    pub layers: Vec<&'d Block>,
    /// Rules before it that might fit, by something not known of the item.
    pub uncertain: Vec<&'d Block>,
    pub visibility: Visibility,
}
impl<'d> Match<'d> {
    fn rules(&self) -> impl Iterator<Item = &'d Block> {
        self.layers.iter().copied().chain(self.rule)
    }
    fn merged(rules: impl Iterator<Item = &'d Block>, of: impl Fn(&'d Block) -> &'d [Action]) -> Vec<&'d Action> {
        let mut out: Vec<&Action> = Vec::new();
        for b in rules {
            let top = of(b);
            out.retain(|a| !top.iter().any(|t| t.key == a.key));
            out.extend(top);
        }
        out
    }
    /// The look the item gets.
    pub fn actions(&self) -> Vec<&'d Action> {
        Match::merged(self.rules(), |b| &b.actions)
    }
    /// The same, before the look strip changed it.
    pub fn own_actions(&self) -> Vec<&'d Action> {
        Match::merged(self.rules().filter(|b| b.kind != crate::label_look::TYPE), |b| b.unlooked.as_deref().unwrap_or(&b.actions))
    }
    pub fn hidden(&self) -> bool {
        self.visibility == Visibility::Hide
    }
}

/// Which rules can take an item: those that list bases by name are found by
/// the item's base. Made once for a filter, as that reads every name in it.
#[derive(Default)]
pub(crate) struct Index {
    open: Vec<u32>,
    /// By a name's hash. Two names with one hash do no harm: each rule still looks at the item itself.
    named: HashMap<u64, Vec<u32>>,
}
fn mark(name: &str) -> u64 {
    let mut h = std::hash::DefaultHasher::new();
    name.hash(&mut h);
    h.finish()
}
impl Index {
    fn of(blocks: &[&Block]) -> Index {
        let mut out = Index { open: Vec::new(), named: HashMap::with_capacity(2048) };
        for (i, b) in blocks.iter().enumerate() {
            match b.conditions.iter().find(|c| c.key == "BaseType" && c.op == "==" && c.count.is_none()) {
                Some(list) => {
                    for v in &list.values {
                        let at = out.named.entry(mark(v)).or_default();
                        if at.last() != Some(&(i as u32)) {
                            at.push(i as u32);
                        }
                    }
                }
                None => out.open.push(i as u32),
            }
        }
        out
    }
}

/// A filter ready to look items up in.
pub struct Matcher<'d> {
    game: Game,
    blocks: Vec<&'d Block>,
    index: Arc<Index>,
}
impl<'d> Matcher<'d> {
    pub fn new(game: Game, doc: &'d Doc) -> Matcher<'d> {
        Matcher::without(game, doc, "")
    }
    /// Leaves one kind of rule out.
    pub fn without(game: Game, doc: &'d Doc, kind: &str) -> Matcher<'d> {
        let blocks: Vec<&Block> = doc.blocks().filter(|b| !b.disabled && (kind.is_empty() || b.kind != kind)).collect();
        let index = Arc::new(Index::of(&blocks));
        Matcher { game, blocks, index }
    }
    /// The whole filter, with its index kept in `kept` for the next time.
    pub(crate) fn kept(game: Game, doc: &'d Doc, kept: &OnceLock<Arc<Index>>) -> Matcher<'d> {
        let blocks: Vec<&Block> = doc.blocks().filter(|b| !b.disabled).collect();
        let index = kept.get_or_init(|| Arc::new(Index::of(&blocks))).clone();
        Matcher { game, blocks, index }
    }
    pub fn find(&self, i: &Facts) -> Match<'d> {
        let out = Match { rule: None, layers: Vec::new(), uncertain: Vec::new(), visibility: Visibility::Show };
        match i.base() {
            Some(b) => self.walk(&self.index.open, self.index.named.get(&mark(b)).map_or(&[], |v| v), i, out),
            None => self.walk(&(0..self.blocks.len() as u32).collect::<Vec<_>>(), &[], i, out),
        }
    }
    fn walk<'a>(&self, mut open: &'a [u32], mut mine: &'a [u32], i: &Facts, mut out: Match<'d>) -> Match<'d> {
        loop {
            let next = match (open.first(), mine.first()) {
                (Some(a), Some(b)) if b < a => &mut mine,
                (Some(_), _) => &mut open,
                (None, Some(_)) => &mut mine,
                (None, None) => break,
            };
            let b = self.blocks[next[0] as usize];
            *next = &next[1..];
            match eval_block(self.game, b, i) {
                Some(false) => {}
                None => {
                    if !b.goes_on {
                        out.uncertain.push(b);
                    }
                }
                Some(true) => {
                    out.visibility = b.visibility;
                    if !b.goes_on {
                        out.rule = Some(b);
                        return out;
                    }
                    out.layers.push(b);
                }
            }
        }
        out.rule = out.layers.pop();
        out
    }
}
