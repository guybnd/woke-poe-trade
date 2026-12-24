//! Your own changes to a filter's rules, and putting them on (edits.ts).

use crate::doc::{Action, Block, Chunk, Cond, Doc, Muted, Visibility};
use crate::names::rule_label;
use crate::numbers::{self, Bound};
use crate::style::{self, Patch, SOUND_KEYS, num, slot};
use crate::{Str, act, cond, js, l};
use serde::Serialize;
use serde_json::Value;

pub const OWN: Str = l!("woke->own");
const STACK_MAX: f64 = 99999.0;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Edit {
    #[serde(serialize_with = "num")]
    pub id: f64,
    /// The kind of rule it changes.
    #[serde(rename = "type")]
    pub rule: Str,
    #[serde(flatten)]
    pub what: What,
}
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum What {
    Move { base: Str, from: Str, to: Str },
    Style { tier: Str, patch: Patch },
    Visibility {
        tier: Str,
        visibility: Visibility,
        #[serde(skip_serializing_if = "Option::is_none")]
        on: Option<bool>,
    },
    Group { hidden: bool },
    Stack {
        tier: Str,
        #[serde(serialize_with = "num")]
        size: f64,
    },
    Number {
        tier: Str,
        key: Str,
        bound: Bound,
        #[serde(serialize_with = "style::some_num")]
        value: Option<f64>,
    },
    Item {
        tier: Str,
        base: Str,
        visibility: Visibility,
        patch: Patch,
        #[serde(skip_serializing_if = "Option::is_none")]
        anchor: Option<Str>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pin: Option<bool>,
    },
}
impl Edit {
    /// None when the saved value isn't an edit.
    pub fn read(v: &Value) -> Option<Edit> {
        let s = |k: &str| v[k].as_str().map(Str::from);
        let visibility = || serde_json::from_value::<Visibility>(v["visibility"].clone()).ok();
        let what = match v["kind"].as_str()? {
            "move" => {
                let (from, to) = (s("from")?, s("to")?);
                if from.is_empty() && to.is_empty() {
                    return None;
                }
                What::Move { base: s("base")?, from, to }
            }
            "style" => What::Style { tier: s("tier")?, patch: Patch::read(&v["patch"])? },
            "visibility" => What::Visibility {
                tier: s("tier")?,
                visibility: visibility()?,
                on: match v.get("on") {
                    None => None,
                    Some(x) => Some(x.as_bool()?),
                },
            },
            "group" => What::Group { hidden: v["hidden"].as_bool()? },
            "stack" => What::Stack { tier: s("tier")?, size: v["size"].as_f64().filter(|n| n.fract() == 0.0 && *n > 0.0 && *n <= STACK_MAX)? },
            "number" => {
                let key = s("key")?;
                let spec = numbers::spec(&key)?;
                What::Number {
                    tier: s("tier")?,
                    bound: serde_json::from_value(v["bound"].clone()).ok()?,
                    value: match v.get("value")? {
                        Value::Null => None,
                        x => Some(x.as_f64().filter(|n| n.fract() == 0.0 && *n >= spec.2 && *n <= spec.3)?),
                    },
                    key,
                }
            }
            "item" => What::Item { tier: s("tier")?, base: s("base")?, visibility: visibility()?, patch: Patch::read(&v["patch"])?, anchor: s("anchor"), pin: v["pin"].as_bool() },
            _ => return None,
        };
        Some(Edit { id: v["id"].as_f64()?, rule: s("type")?, what })
    }
}
/// How an edit went.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Status {
    #[serde(serialize_with = "num")]
    pub id: f64,
    pub ok: bool,
    /// How many rules it changed.
    pub blocks: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<Str>,
    /// It names an item the filter can't.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub unnamed: bool,
}

fn loud(a: &Action) -> bool {
    SOUND_KEYS.contains(&a.key.as_str()) || a.key == "PlayEffect" || a.key == "MinimapIcon"
}
fn silence(b: &mut Block) {
    let (removed, kept): (Vec<Action>, Vec<Action>) = std::mem::take(&mut b.actions).into_iter().partition(loud);
    b.actions = kept;
    let add = !b.actions.iter().any(|a| a.key == "DisableDropSound");
    if add {
        b.actions.push(act!("DisableDropSound", "True"));
    }
    let m = b.muted.get_or_insert_with(|| Box::new(Muted::default()));
    m.removed.extend(removed);
    m.added_disable |= add;
}
fn unsilence(b: &mut Block) {
    let Some(m) = b.muted.take() else { return };
    if m.added_disable {
        b.actions.retain(|a| a.key != "DisableDropSound");
    }
    for a in m.removed {
        if !b.actions.iter().any(|x| slot(&x.key) == slot(&a.key)) {
            b.actions.push(a);
        }
    }
}
pub fn set_visibility(b: &mut Block, v: Visibility) {
    if b.visibility == v {
        return;
    }
    let was = std::mem::replace(&mut b.visibility, v);
    if v == Visibility::Hide {
        silence(b);
    } else if was == Visibility::Hide && v == Visibility::Show {
        unsilence(b);
    }
    b.dirty = true;
}
fn list(b: &Block) -> Option<&Cond> {
    b.conditions.iter().find(|c| c.key == "BaseType" && c.op == "==")
}
fn list_mut(b: &mut Block) -> Option<&mut Cond> {
    b.conditions.iter_mut().find(|c| c.key == "BaseType" && c.op == "==")
}
pub fn has_base(b: &Block, base: &str) -> bool {
    list(b).is_some_and(|c| c.has(base))
}
/// What tells rules of one tier apart: every condition but the bases.
pub fn signature(b: &Block) -> String {
    let conds: Vec<_> = b.conditions.iter().filter(|c| c.key != "BaseType").map(|c| (&c.key, &c.op, &c.count, &c.values)).collect();
    serde_json::to_string(&conds).unwrap_or_default()
}
pub fn slug(text: &str) -> String {
    text.to_lowercase().chars().filter(|c| c.is_ascii_lowercase() || c.is_ascii_digit()).collect()
}
fn unlist(b: &mut Block, base: &str) {
    if let Some(c) = list_mut(b) {
        c.values.retain(|v| v != base);
        let empty = c.values.is_empty();
        b.dirty = true;
        b.disabled |= empty;
    }
}
/// Changes a rule's list, and the rules that hold the same one.
fn relist(doc: &mut Doc, at: &[usize], mut f: impl FnMut(&mut Block)) {
    for i in at {
        let b = doc.chunks[*i].block_mut().unwrap();
        f(b);
        let twin = b.twin;
        if twin == 0 {
            continue;
        }
        let Some(values) = list(b).map(|c| c.values.clone()) else { continue };
        for (n, chunk) in doc.chunks.iter_mut().enumerate() {
            if n != *i
                && let Some(c) = chunk.block_mut().filter(|b| b.twin == twin).and_then(list_mut)
            {
                c.values.clone_from(&values);
            }
        }
    }
}
/// Its own text is a rule turned off that lists bases.
fn off_with_bases(b: &Block) -> bool {
    let bases = |l: &Str| l.find("BaseType").is_some_and(|i| l[i + 8..].trim_start().strip_prefix("==").is_some_and(|r| r.trim_start().starts_with('"')));
    b.raw.first().is_some_and(|l| l.trim_start().starts_with('#')) && b.raw.iter().any(bases)
}

fn one(doc: &mut Doc, e: &Edit) -> Result<usize, Str> {
    const NO_TIER: Str = l!("Tier not found in this filter");
    let of = |doc: &Doc, fits: &dyn Fn(&Block) -> bool| -> Vec<usize> { (0..doc.chunks.len()).filter(|i| doc.chunks[*i].block().is_some_and(|b| b.kind == e.rule && fits(b))).collect() };
    let some = |v: Vec<usize>| if v.is_empty() { Err(NO_TIER) } else { Ok(v) };
    fn each(doc: &mut Doc, at: &[usize], mut f: impl FnMut(&mut Block)) -> usize {
        for i in at {
            f(doc.chunks[*i].block_mut().unwrap());
        }
        at.len()
    }
    match &e.what {
        What::Group { hidden } => {
            let at = of(doc, &|_| true);
            if at.is_empty() {
                return Err(l!("Group not found in this filter"));
            }
            Ok(each(doc, &at, |b| {
                if *hidden {
                    set_visibility(b, Visibility::Hide);
                }
            }))
        }
        What::Visibility { tier, visibility, on } => {
            let at = some(of(doc, &|b| b.tier == *tier))?;
            Ok(each(doc, &at, |b| {
                // Moves go first: a tier they emptied stays off.
                if let Some(on) = on
                    && b.disabled == *on
                    && !(*on && b.conditions.iter().any(|c| c.key == "BaseType" && c.values.is_empty()))
                {
                    b.disabled = !on;
                    b.dirty = true;
                }
                set_visibility(b, *visibility);
            }))
        }
        What::Style { tier, patch } => {
            let at = some(of(doc, &|b| b.tier == *tier))?;
            Ok(each(doc, &at, |b| style::apply(b, patch)))
        }
        What::Stack { tier, size } => {
            some(of(doc, &|b| b.tier == *tier))?;
            let sized = |c: &Cond| c.key == "StackSize" && c.op == ">=";
            let at = of(doc, &|b| b.tier == *tier && b.conditions.iter().any(sized));
            if at.is_empty() {
                return Err(l!("This tier has no stack size in this filter"));
            }
            Ok(each(doc, &at, |b| {
                for c in b.conditions.iter_mut().filter(|c| sized(c)) {
                    c.values = vec![js::num(*size)];
                }
                b.dirty = true;
            }))
        }
        What::Number { tier, key, bound, value } => {
            let all = some(of(doc, &|b| b.tier == *tier))?;
            let checking = of(doc, &|b| b.tier == *tier && b.conditions.iter().any(|c| c.key == *key && numbers::bound_of(c).is_some()));
            let at = if checking.is_empty() { all } else { checking };
            Ok(each(doc, &at, |b| {
                numbers::set(&mut b.conditions, key, *bound, *value);
                b.dirty = true;
            }))
        }
        What::Move { base, from, to } => {
            let named = of(doc, &|b| b.tier != *to && b.tier == *from && has_base(b, base));
            let sources = if from.is_empty() {
                Vec::new()
            } else if !named.is_empty() || to.is_empty() {
                named
            } else {
                of(doc, &|b| b.tier != *to && has_base(b, base))
            };
            if to.is_empty() {
                relist(doc, &sources, |b| unlist(b, base));
                return Ok(sources.len());
            }
            let live = of(doc, &|b| b.tier == *to && list(b).is_some() && !b.disabled);
            let targets = if live.is_empty() { of(doc, &|b| b.tier == *to && list(b).is_some()) } else { live };
            if targets.is_empty() {
                return Err(Str::from(format!("Tier {to} not found")));
            }
            if !from.is_empty() && sources.is_empty() && !targets.iter().any(|i| has_base(doc.chunks[*i].block().unwrap(), base)) {
                return Err(Str::from(format!("{base} is no longer in this group")));
            }
            relist(doc, &sources, |b| unlist(b, base));
            relist(doc, &targets, |b| {
                if b.disabled && list(b).is_some_and(|c| c.values.is_empty()) && !off_with_bases(b) {
                    b.disabled = false;
                    b.dirty = true;
                }
                let c = list_mut(b).unwrap();
                if !c.has(base) {
                    c.values.push(base.clone());
                    js::sort_locale(&mut c.values);
                    b.dirty = true;
                }
            });
            Ok(sources.len() + targets.len())
        }
        What::Item { tier, base, visibility, patch, anchor, pin } => {
            let pin = *pin == Some(true);
            let at = |fits: &dyn Fn(&Block) -> bool| of(doc, fits).first().copied();
            let live = |b: &Block| b.tier == *tier && !b.disabled;
            let anchored = anchor.as_ref().and_then(|a| at(&|b| live(b) && signature(b) == **a));
            let source = anchored
                .filter(|i| {
                    let b = doc.chunks[*i].block().unwrap();
                    list(b).is_none() || has_base(b, base)
                })
                .or_else(|| at(&|b| live(b) && has_base(b, base)))
                .or_else(|| at(&|b| !b.disabled && has_base(b, base)))
                .or(anchored)
                .or_else(|| at(&live))
                .or_else(|| at(&|b| b.tier == *tier))
                .ok_or(NO_TIER)?;
            let mut b = doc.chunks[source].block().unwrap().clone();
            b.conditions.retain(|c| c.key != "BaseType" && (!pin || c.key == "Class" || c.key == "Rarity"));
            b.conditions.push(cond!("BaseType", "==", base));
            b.disabled = false;
            let name = format!("{}-{}", slug(base), js::num(e.id));
            b.comment = Str::from(format!("$type->{OWN} $tier->{name} woke: own rule for {base} (from {} {tier})", e.rule));
            b.kind = OWN;
            b.tier = Str::from(name);
            b.goes_on = false;
            b.raw = Vec::new();
            b.dirty = true;
            b.added = true;
            b.inherited = true;
            b.edit_id = Some(e.id);
            b.twin = 0;
            style::apply(&mut b, patch);
            set_visibility(&mut b, *visibility);
            if *visibility == Visibility::Hide {
                silence(&mut b);
            }
            let before = if pin { doc.first().unwrap_or(source) } else { source };
            doc.chunks.insert(before, Chunk::Block(Box::new(b)));
            Ok(1)
        }
    }
}

/// Moves first; the answers come in the edits' own order.
pub fn apply(doc: &mut Doc, edits: &[&Edit]) -> Vec<Status> {
    let mut out: Vec<Option<Status>> = vec![None; edits.len()];
    for moves in [true, false] {
        for (i, e) in edits.iter().enumerate() {
            if matches!(e.what, What::Move { .. }) == moves {
                let r = one(doc, e);
                out[i] = Some(Status { id: e.id, ok: r.is_ok(), blocks: *r.as_ref().unwrap_or(&0), message: r.err(), unnamed: false });
            }
        }
    }
    out.into_iter().flatten().collect()
}

fn over(a: &Patch, b: &Patch) -> Patch {
    let (a, b) = (a.clone(), b.clone());
    Patch {
        font_size: b.font_size.or(a.font_size),
        text: b.text.or(a.text),
        border: b.border.or(a.border),
        background: b.background.or(a.background),
        sound: b.sound.or(a.sound),
        effect: b.effect.or(a.effect),
        icon: b.icon.or(a.icon),
    }
}
/// Adds an edit to the list, or folds it into the one it follows up on.
pub fn add(list: &mut Vec<Edit>, edit: Edit, separate_moves: bool) {
    use What::*;
    let same = |e: &Edit| {
        e.rule == edit.rule
            && match (&e.what, &edit.what) {
                (Move { base: b, to: t, from: f }, Move { base, from, to }) => b == base && t == from && (!separate_moves || f == to),
                (Item { base: b, tier: t, .. }, Item { base, tier, .. }) => b == base && t == tier,
                (Style { tier: t, .. }, Style { tier, .. }) | (Visibility { tier: t, .. }, Visibility { tier, .. }) | (Stack { tier: t, .. }, Stack { tier, .. }) => t == tier,
                (Number { tier: t, key: k, bound: b, .. }, Number { tier, key, bound, .. }) => t == tier && k == key && b == bound,
                (Group { .. }, Group { .. }) => true,
                _ => false,
            }
    };
    let Some(at) = list.iter().position(same) else {
        if !matches!(edit.what, Group { hidden: false }) {
            list.push(edit);
        }
        return;
    };
    let prev = &list[at];
    let id = prev.id;
    let next = match (&prev.what, edit.what) {
        (Style { patch: p, .. }, Style { tier, patch }) => Some((id, Style { tier, patch: over(p, &patch) })),
        (Visibility { on: was, .. }, Visibility { tier, visibility, on }) => Some((edit.id, Visibility { tier, visibility, on: on.or(*was) })),
        (Move { from: f, .. }, Move { base, to, .. }) => (*f != to).then(|| (id, Move { base, from: f.clone(), to })),
        (Item { patch: p, anchor: a, pin: q, .. }, Item { tier, base, visibility, patch, anchor, pin }) => {
            Some((id, Item { tier, base, visibility, patch: over(p, &patch), anchor: anchor.or_else(|| a.clone()), pin: pin.or(*q) }))
        }
        (_, Group { hidden: false }) => None,
        (_, w @ (Stack { .. } | Number { .. })) => Some((id, w)),
        (_, w) => Some((edit.id, w)),
    };
    match next {
        Some((id, what)) => list[at] = Edit { id, rule: edit.rule, what },
        None => {
            list.remove(at);
        }
    }
}

// ---- a new home ----

/// A place in today's filter for an edit whose own rule is gone.
#[derive(Debug, Clone, PartialEq)]
pub struct Home {
    pub kind: Str,
    pub tier: Str,
    pub label: String,
}
fn has_base(b: &Block, base: Option<&str>) -> bool {
    b.conditions.iter().any(|c| c.key == "BaseType" && c.op == "==" && base.is_none_or(|n| c.values.iter().any(|v| v == n)))
}
/// Where it could go, best guesses first (rehomeOptions).
pub fn homes(doc: &Doc, edit: &Edit) -> Vec<Home> {
    fn put(out: &mut Vec<Str>, s: &Str) {
        if !s.is_empty() && !out.contains(s) {
            out.push(s.clone());
        }
    }
    let of = |kind: &Str| doc.blocks().filter(move |b| b.kind == *kind);
    let mine = edit.rule.as_str();
    let last = |s: &str| s.rsplit("->").next().unwrap_or("").to_string();
    let under = |a: &str, b: &str| a.strip_prefix(b).is_some_and(|r| r.starts_with("->"));
    // The same last word, or a parent or child of it.
    let mut like = vec![];
    for b in doc.blocks().filter(|b| b.kind != mine && (last(&b.kind) == last(mine) || under(&b.kind, mine) || under(mine, &b.kind))) {
        put(&mut like, &b.kind);
    }
    if matches!(edit.what, What::Group { .. }) {
        return like.into_iter().map(|kind| Home { label: rule_label(&kind, ""), kind, tier: Str::default() }).collect();
    }
    let mut kinds: Vec<Str> = vec![];
    if let What::Move { base, .. } | What::Item { base, .. } = &edit.what {
        for b in doc.blocks().filter(|b| !b.disabled && b.kind != mine && !like.contains(&b.kind) && has_base(b, Some(base))) {
            put(&mut kinds, &b.kind);
        }
    }
    kinds.push(edit.rule.clone());
    kinds.extend(like);
    let mut out = vec![];
    for kind in kinds {
        let mut tiers = vec![];
        for b in of(&kind).filter(|b| !b.disabled && (!matches!(edit.what, What::Move { .. }) || has_base(b, None))) {
            put(&mut tiers, &b.tier);
        }
        for tier in tiers {
            let some = |ok: &dyn Fn(&Cond) -> bool| of(&kind).filter(|b| b.tier == tier).any(|b| b.conditions.iter().any(ok));
            let fits = match &edit.what {
                What::Stack { .. } => some(&|c| c.key == "StackSize" && c.op == ">="),
                What::Number { key, .. } => some(&|c| c.key == *key),
                What::Move { .. } => !tier.starts_with('#'),
                _ => true,
            };
            if !fits {
                continue;
            }
            let mut label = rule_label(&kind, &tier);
            // Rules with no tags all read the same, so say what each one is.
            if tier.starts_with('#') {
                let first = of(&kind).find(|b| b.tier == tier);
                let what: Vec<String> = first.into_iter().flat_map(|b| b.conditions.iter().take(2)).map(|c| format!("{} {}", c.key, c.values.iter().take(2).map(|v| v.as_str()).collect::<Vec<_>>().join(" "))).collect();
                label = format!("{label}: {}", if what.is_empty() { "every item".to_string() } else { what.join(", ") });
            }
            out.push(Home { kind: kind.clone(), tier, label });
        }
    }
    out
}
/// The edit pointed at another rule. A move keeps its base and goes to that tier.
pub fn rehome(edit: &Edit, to: &Home) -> Edit {
    let mut e = edit.clone();
    e.rule = to.kind.clone();
    match &mut e.what {
        What::Group { .. } => {}
        What::Move { to: t, .. } => *t = to.tier.clone(),
        What::Style { tier, .. } | What::Visibility { tier, .. } | What::Stack { tier, .. } | What::Number { tier, .. } | What::Item { tier, .. } => *tier = to.tier.clone(),
    }
    e
}
