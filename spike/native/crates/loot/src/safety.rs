//! The safety net: what is worth a lot by poe.ninja but would be hidden is
//! shown after all (safety.ts, poe2/safety2.ts).

use crate::doc::{Block, Cond, Doc, Visibility};
use crate::economy::{Group, Lookup, NET_GROUPS, Prices2};
use crate::items::{Items, Ns};
use crate::matcher::{Facts, Match, Matcher};
use crate::style::{self, some_num};
use crate::tuning::Game;
use crate::{Ctx, GameTables, Str, act, chancing, cond, js, l, own_base};
use indexmap::IndexMap;
use serde::Serialize;
use serde_json::Value;
use std::collections::{HashMap, HashSet};

pub const TYPE: Str = l!("woke->safety");

/// Bases the net lists: by name, uniques' bases, and by the stack it starts at.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct NetList {
    pub plain: Vec<Str>,
    pub unique: Vec<Str>,
    #[serde(skip_serializing_if = "Option::is_none", serialize_with = "stacks")]
    pub stacks: Option<Vec<(i64, Vec<Str>)>>,
    #[serde(skip_serializing_if = "Option::is_none", serialize_with = "some_num")]
    pub line: Option<f64>,
}
fn stacks<S: serde::Serializer>(v: &Option<Vec<(i64, Vec<Str>)>>, s: S) -> Result<S::Ok, S::Error> {
    s.collect_map(v.iter().flatten().map(|(k, l)| (k.to_string(), l)))
}
impl NetList {
    pub fn read(v: &Value) -> Option<NetList> {
        let list = |v: &Value| Some(v.as_array()?.iter().filter_map(Value::as_str).map(Str::from).collect::<Vec<_>>());
        let stacks = v["stacks"].as_object().map(|m| {
            let mut s: Vec<(i64, Vec<Str>)> = m.iter().filter_map(|(k, l)| Some((k.parse().ok()?, list(l)?))).collect();
            s.sort_by_key(|x| x.0);
            s
        });
        Some(NetList { plain: list(&v["plain"])?, unique: list(&v["unique"])?, stacks, line: v["line"].as_f64() })
    }
    pub fn stack_count(&self) -> usize {
        self.stacks.iter().flatten().map(|s| s.1.len()).sum()
    }
    pub fn count(&self) -> usize {
        self.plain.len() + self.unique.len() + self.stack_count()
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SafetyNet {
    pub on: bool,
    #[serde(serialize_with = "style::num")]
    pub min_chaos: f64,
    /// What the last prices listed, for when there are none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last: Option<NetList>,
}
impl SafetyNet {
    pub fn read(v: &Value) -> SafetyNet {
        SafetyNet { on: v["on"].as_bool().unwrap_or(true), min_chaos: v["minChaos"].as_f64().filter(|n| *n > 0.0).unwrap_or(20.0), last: NetList::read(&v["last"]) }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum State {
    Hidden,
    Small,
    Ok,
}
/// What the filter does with a base that has a price.
#[derive(Debug, Clone)]
pub struct Verdict {
    pub group: &'static Group<'static>,
    pub base: Str,
    pub chaos: f64,
    pub thin: bool,
    pub state: State,
    /// One of our own rules decides.
    pub mine: bool,
}

fn state_of(m: &Match) -> State {
    if m.hidden() {
        return State::Hidden;
    }
    let actions: Vec<_> = m.own_actions().into_iter().cloned().collect();
    let look = style::read(&actions);
    if look.font_size.unwrap_or(32.0) < 30.0 && !matches!(look.sound, Some(Some(_))) { State::Small } else { State::Ok }
}
/// A hiding rule about this very drop that might catch it.
fn unsure<'d>(m: &Match<'d>, base: &str, unique: bool) -> Option<&'d Block> {
    let about = |b: &Block| b.conditions.iter().any(|c| (c.key == "BaseType" && c.has(base)) || (unique && c.key == "Rarity" && c.has("Unique")));
    if m.hidden() { None } else { m.uncertain.iter().copied().find(|b| b.hidden() && about(b)) }
}
fn plain_drop(t: &GameTables, base: &Str, class: Option<Str>, unique: bool) -> Facts {
    let known = t.facts.get(base);
    let no = Some(false);
    let zero = Some(0.0);
    Facts {
        name: base.clone(),
        base_type: Some(base.clone()),
        item_class: class,
        rarity: Some(if unique { l!("Unique") } else { l!("Normal") }),
        item_level: Some(83.0),
        drop_level: known.map(|k| k.0 as f64),
        width: known.map(|k| k.1 as f64),
        height: known.map(|k| k.2 as f64),
        area_level: Some(83.0),
        quality: zero,
        stack_size: Some(1.0),
        memory_strands: zero,
        socket_groups: Some(vec![]),
        identified: Some(!unique),
        corrupted: no,
        mirrored: no,
        fractured: no,
        synthesised: no,
        replica: no,
        foulborn: no,
        vestigial: no,
        transfigured: no,
        imbued: no,
        zana_memory: no,
        exceptional: no,
        crucible_tree: no,
        blighted_map: no,
        uber_blighted_map: no,
        any_enchantment: no,
        has_implicit_mod: no,
        exarch_tier: zero,
        eater_tier: zero,
        corrupted_mods: zero,
        enchantment_passive_num: zero,
        enchant_passive_nodes: Some(vec![]),
        enchantments: Some(vec![]),
        ..Facts::default()
    }
}

/// Every base our rules name that's worth `min` or more, dearest first (auditBases).
pub fn audit(t: &GameTables, doc: &Doc, lookup: &dyn Lookup, min: f64) -> Vec<Verdict> {
    static GROUPS: [Group; 16] = NET_GROUPS;
    let mut named: IndexMap<&Str, Option<&Str>> = IndexMap::new();
    for b in doc.blocks().filter(|b| b.is_ours() && b.kind != chancing::TYPE && b.kind != TYPE) {
        let class = || b.conditions.iter().find(|c| c.key == "Class" && matches!(c.op.as_str(), "" | "=" | "==")).and_then(|c| c.values.first()).filter(|c| !c.is_empty());
        for c in b.conditions.iter().filter(|c| c.key == "BaseType" && c.op == "==") {
            let class = class();
            for v in &c.values {
                let at = named.entry(v).or_default();
                *at = at.or(class);
            }
        }
    }
    let rules = Matcher::without(t.game, doc, &TYPE);
    let mut out = Vec::new();
    for group in &GROUPS {
        for (base, class) in &named {
            let Some(p) = lookup.get(group, base).filter(|p| p.chaos >= min) else { continue };
            let m = rules.find(&plain_drop(t, base, class.cloned(), group.unique));
            let doubt = unsure(&m, base, group.unique);
            let block = doubt.or(m.rule);
            out.push(Verdict {
                group,
                base: (*base).clone(),
                chaos: p.chaos,
                thin: p.thin,
                state: if doubt.is_some() { State::Hidden } else { state_of(&m) },
                mine: block.is_some_and(|b| b.is_ours() && (!group.unique || b.cond("Rarity").is_some())),
            });
        }
    }
    out.sort_by(|a, b| b.chaos.total_cmp(&a.chaos));
    out
}
fn list<'a>(verdicts: impl Iterator<Item = &'a Verdict>) -> NetList {
    let mut out = NetList::default();
    for v in verdicts {
        if v.group.unique { &mut out.unique } else { &mut out.plain }.push(v.base.clone());
    }
    for l in [&mut out.plain, &mut out.unique] {
        l.sort();
        l.dedup();
    }
    out
}
/// What the net must show: hidden, and not by a rule of ours.
pub fn from_audit(verdicts: &[Verdict], skip: impl Fn(&Verdict) -> bool) -> NetList {
    list(verdicts.iter().filter(|v| v.state == State::Hidden && !v.mine && !skip(v)))
}
/// Everything worth the line, to remember for when there are no prices.
pub fn valuable(verdicts: &[Verdict]) -> NetList {
    list(verdicts.iter())
}

/// The last list, as prices: each of its bases at the line.
pub struct Last<'a> {
    list: Option<&'a NetList>,
    line: f64,
}
impl<'a> Last<'a> {
    pub fn new(last: Option<&'a NetList>, line: f64) -> Last<'a> {
        Last { list: last.filter(|l| l.line.is_none_or(|was| line <= was)), line }
    }
}
impl Lookup for Last<'_> {
    fn get(&self, g: &Group, base: &str) -> Option<crate::economy::Point> {
        let l = self.list?;
        let l = if g.unique { &l.unique } else { &l.plain };
        l.iter().any(|b| b == base).then(|| crate::economy::Point { chaos: self.line, ..Default::default() })
    }
}
/// Live prices, and the last list for kinds poe.ninja didn't answer.
pub struct WithLast<'a> {
    pub live: &'a dyn Lookup,
    pub last: Last<'a>,
    pub priced: HashSet<Str>,
}
impl Lookup for WithLast<'_> {
    fn get(&self, g: &Group, base: &str) -> Option<crate::economy::Point> {
        self.live.get(g, base).or_else(|| if g.ninja.iter().any(|k| self.priced.contains(*k)) { None } else { self.last.get(g, base) })
    }
}

pub fn blocks(net: &NetList) -> Vec<Block> {
    let made = |tier: Str, conds: Vec<Cond>| {
        let comment = Str::from(format!("$type->{TYPE} $tier->{tier} woke: safety net, worth more than your line on poe.ninja"));
        let actions = vec![
            act!("SetFontSize", "42"),
            act!("SetTextColor", "255", "255", "255", "255"),
            act!("SetBorderColor", "255", "255", "255", "255"),
            act!("SetBackgroundColor", "140", "20", "20", "255"),
            act!("PlayAlertSound", "6", "200"),
            act!("PlayEffect", "Red", "Temp"),
            act!("MinimapIcon", "1", "Red", "UpsideDownHouse"),
        ];
        Block { section: l!("Safety net"), ..Block::made(Visibility::Show, comment, TYPE, tier, conds, actions) }
    };
    let mut out = Vec::new();
    if !net.plain.is_empty() {
        out.push(made(l!("items"), vec![cond!("BaseType", "==", ..&net.plain)]));
    }
    if !net.unique.is_empty() {
        out.push(made(l!("uniques"), vec![cond!("Rarity", "==", "Unique"), cond!("BaseType", "==", ..&net.unique)]));
    }
    for (size, list) in net.stacks.iter().flatten().filter(|s| !s.1.is_empty()) {
        out.push(made(format!("stacks{size}").into(), vec![cond!("StackSize", ">=", *size), cond!("BaseType", "==", ..list)]));
    }
    out
}

// ---- PoE 2 -----------------------------------------------------------------------

const MIN_DIV: f64 = 0.1;
const AREA2: f64 = 82.0;

/// What the PoE 2 net looks up: name, class, and what kind of drop it is.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Drop2 {
    Stack,
    Gem,
    Relic,
}
/// `/^[A-Z][\w-]*'s? /`.
fn owned(n: &str) -> bool {
    let Some((who, _)) = n.split_once(' ') else { return false };
    let Some(who) = who.strip_suffix("'s").or_else(|| who.strip_suffix('\'')) else { return false };
    who.starts_with(|c: char| c.is_ascii_uppercase()) && who.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}
fn drops2(items: &Items) -> Vec<(&Str, Option<Str>, Drop2)> {
    items
        .iter()
        .filter_map(|i| {
            let cat = i.category.as_deref()?;
            if i.ns == Ns::Gem {
                return (cat == "Support Skill Gem" && owned(&i.name)).then(|| (&i.name, Some(l!("Support Gems")), Drop2::Gem));
            }
            if i.ns != Ns::Item {
                return None;
            }
            let cls = match cat {
                "Currency" => l!("Stackable Currency"),
                "Omen" => l!("Omen"),
                "SoulCore" => l!("Augment"),
                "MapFragment" | "PinnacleKey" | "Breachstone" | "MiscMapItem" | "TowerAugment" => return Some((&i.name, None, Drop2::Stack)),
                "VaultKey" => l!("Vault Keys"),
                "ExpeditionLogbook" => l!("Expedition Logbook"),
                "BrequelFruit" => l!("Wombgifts"),
                "Relic" => return Some((&i.name, Some(l!("Relics")), Drop2::Relic)),
                _ => return None,
            };
            Some((&i.name, Some(cls), Drop2::Stack))
        })
        .collect()
}
fn one2(name: &Str, class: Option<Str>, kind: Drop2) -> Facts {
    Facts {
        name: name.clone(),
        base_type: Some(name.clone()),
        item_class: class,
        rarity: Some(if kind == Drop2::Relic { l!("Magic") } else { l!("Normal") }),
        stack_size: (kind == Drop2::Stack).then_some(1.0),
        gem_level: (kind == Drop2::Gem).then_some(1.0),
        identified: Some(true),
        corrupted: Some(false),
        area_level: Some(AREA2),
        ..Facts::default()
    }
}
fn unique2(base: &Str) -> Facts {
    Facts {
        name: base.clone(),
        base_type: Some(base.clone()),
        rarity: Some(l!("Unique")),
        identified: Some(false),
        corrupted: Some(false),
        item_level: Some(82.0),
        area_level: Some(AREA2),
        ..Facts::default()
    }
}
/// PoE 2: one drop of everything with a name of its own (no gear, uncut gems or
/// gold), each once. Uniques go by base, all a filter sees of one.
pub fn samples2(t: &GameTables) -> Vec<Facts> {
    let mut seen = HashSet::new();
    let mut drops = drops2(&t.items);
    // A logbook is listed as a fragment and as a book: the fragment answers.
    drops.sort_by_key(|d| d.1.is_some());
    let mut out: Vec<Facts> = drops.into_iter().filter(|d| seen.insert(d.0)).map(|(n, cls, kind)| one2(n, cls, kind)).collect();
    out.extend(t.uniques.list.iter().map(|b| unique2(&b.base)));
    out.extend(t.items.iter().filter(|i| i.category.as_deref() == Some("Map")).filter_map(|i| {
        let tier: f64 = i.name.strip_prefix("Waystone (Tier ")?.strip_suffix(')')?.parse().ok()?;
        Some(Facts { waystone_tier: Some(tier), item_level: Some(65.0 + tier), stack_size: None, ..one2(&i.name, Some(l!("Waystones")), Drop2::Stack) })
    }));
    out
}
/// `prices` and `divine` in chaos.
pub fn net2(cx: &Ctx, doc: &Doc, prices: &Prices2, divine: f64) -> NetList {
    let mut out = NetList::default();
    let line = MIN_DIV * divine;
    let rules = Matcher::without(Game::Poe2, doc, &TYPE);
    // True when hidden by a rule that isn't one of our own lists.
    let lost = |f: &Facts| {
        let m = rules.find(f);
        let doubt = unsure(&m, f.base_type.as_deref().unwrap_or(""), f.rarity.as_deref() == Some("Unique"));
        (doubt.is_some() || m.hidden()) && !doubt.or(m.rule).is_some_and(|b| b.is_ours() && b.kind != own_base::REST)
    };
    let mut stacks: HashMap<i64, Vec<Str>> = HashMap::new();
    let mut seen = HashSet::new();
    for (name, cls, kind) in drops2(&cx.items) {
        // A logbook is in the data twice, as a fragment and as a book: each is judged.
        let Some(chaos) = prices.item(name).filter(|_| seen.insert((name, cls.clone()))) else { continue };
        let mut f = one2(name, cls, kind);
        if chaos >= line {
            if lost(&f) {
                out.plain.push(name.clone());
            }
        } else if kind == Drop2::Stack
            && let Some(size) = [5i64, 10, 20, 40].into_iter().find(|n| chaos * *n as f64 >= line)
        {
            f.stack_size = Some(size as f64);
            if lost(&f) {
                stacks.entry(size).or_default().push(name.clone());
            }
        }
    }
    for b in &cx.uniques.list {
        let best = b.names.iter().filter_map(|n| prices.unique(n, &b.base)).fold(0.0, f64::max);
        if best < line {
            continue;
        }
        let f = unique2(&b.base);
        if lost(&f) {
            out.unique.push(b.base.clone());
        }
    }
    js::sort(&mut out.plain);
    out.plain.dedup();
    js::sort(&mut out.unique);
    if !stacks.is_empty() {
        let mut s: Vec<_> = stacks.into_iter().collect();
        s.sort_by_key(|x| x.0);
        s.iter_mut().for_each(|x| x.1.sort());
        out.stacks = Some(s);
    }
    out
}
