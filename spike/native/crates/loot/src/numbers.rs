//! The number checks of a rule you can change (numbers.ts).

use crate::doc::Cond;
use crate::{Str, js, l};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Bound {
    Min,
    Max,
    Exact,
}
impl Bound {
    fn op(self) -> Str {
        match self {
            Bound::Min => l!(">="),
            Bound::Max => l!("<="),
            Bound::Exact => l!("=="),
        }
    }
}
/// Key, label, lowest, highest.
pub static KEYS: [(Str, &str, f64, f64); 17] = [
    (l!("EnchantmentPassiveNum"), "Passives", 1.0, 12.0),
    (l!("MapTier"), "Map tier", 1.0, 17.0),
    (l!("WaystoneTier"), "Waystone tier", 1.0, 16.0),
    (l!("GemLevel"), "Gem level", 1.0, 21.0),
    (l!("Quality"), "Quality", 0.0, 30.0),
    (l!("LinkedSockets"), "Linked sockets", 0.0, 6.0),
    (l!("CorruptedMods"), "Corrupted mods", 0.0, 6.0),
    (l!("MemoryStrands"), "Memory strands", 0.0, 100.0),
    (l!("BaseArmour"), "Base armour", 0.0, 5000.0),
    (l!("BaseEvasion"), "Base evasion", 0.0, 5000.0),
    (l!("BaseEnergyShield"), "Base energy shield", 0.0, 1000.0),
    (l!("BaseWard"), "Base ward", 0.0, 1000.0),
    (l!("BaseDefencePercentile"), "Defence roll %", 0.0, 100.0),
    (l!("UnidentifiedItemTier"), "Unidentified tier", 1.0, 5.0),
    (l!("ItemLevel"), "Item level", 1.0, 100.0),
    (l!("DropLevel"), "Drop level", 1.0, 100.0),
    (l!("AreaLevel"), "Area level", 1.0, 100.0),
];
pub fn spec(key: &str) -> Option<&'static (Str, &'static str, f64, f64)> {
    KEYS.iter().find(|k| k.0 == key)
}
pub fn bound_of(c: &Cond) -> Option<Bound> {
    let digits = |v: &str| {
        let v = v.strip_prefix('-').unwrap_or(v);
        !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit())
    };
    if spec(&c.key).is_none() || c.count.is_some() || c.values.len() != 1 || !digits(&c.values[0]) {
        return None;
    }
    match c.op.as_str() {
        ">=" | ">" => Some(Bound::Min),
        "<=" | "<" => Some(Bound::Max),
        "" | "=" | "==" => Some(Bound::Exact),
        _ => None,
    }
}
/// The checks of a rule: key, bound, value.
pub fn checks(conds: &[Cond]) -> Vec<(Str, Bound, f64)> {
    let mut out: Vec<(Str, Bound, f64)> = Vec::new();
    for c in conds {
        let Some(b) = bound_of(c) else { continue };
        let v = js::number(&c.values[0]) + if c.op == ">" { 1.0 } else if c.op == "<" { -1.0 } else { 0.0 };
        match out.iter_mut().find(|x| x.0 == c.key && x.1 == b) {
            Some(p) => {
                p.2 = match b {
                    Bound::Min => p.2.max(v),
                    Bound::Max => p.2.min(v),
                    Bound::Exact => v,
                }
            }
            None => out.push((c.key.clone(), b, v)),
        }
    }
    out.sort_by_key(|x| KEYS.iter().position(|k| k.0 == x.0));
    out
}
/// `value` None takes the check away.
pub fn set(conds: &mut Vec<Cond>, key: &Str, bound: Bound, value: Option<f64>) {
    let mut next = value.map(|v| Cond::new(key.clone(), bound.op(), [v]));
    let asked = next.is_some();
    let mut out = Vec::with_capacity(conds.len() + 1);
    for c in conds.drain(..) {
        if c.key == *key {
            let b = bound_of(&c);
            if b == Some(bound) {
                out.extend(next.take());
                continue;
            }
            if asked && b.is_some_and(|b| (b == Bound::Exact) != (bound == Bound::Exact)) {
                continue;
            }
        }
        out.push(c);
    }
    out.extend(next);
    *conds = out;
}
