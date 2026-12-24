//! Your own rules in words, and what the builder offers (rules.ts).
use std::collections::HashSet;
use woke_loot::doc::{Cond, Doc, Visibility};
use woke_loot::own_rules::{Input, KINDS, KINDS2, Kinds, OwnRule, cut, known_base};
use woke_loot::style::Patch;
use woke_loot::{Ctx, Str, js, tables_gen};

pub const RARITIES: [&str; 4] = ["Normal", "Magic", "Rare", "Unique"];
pub const INFLUENCES: [&str; 6] = ["Shaper", "Elder", "Crusader", "Hunter", "Redeemer", "Warlord"];
pub const NUMBER_OPS: [&str; 5] = [">=", "<=", "==", ">", "<"];
pub const RARITY_OPS: [(&str, &str); 3] = [("==", "exactly"), ("<=", "up to"), (">=", "at least")];
pub const ITEM_TIERS: [u8; 4] = [2, 3, 4, 5];

pub fn kinds(poe2: bool) -> Kinds { if poe2 { KINDS2 } else { KINDS } }
pub fn input(kinds: Kinds, key: &str) -> Input { kinds.iter().find(|k| k.0 == key).map_or(Input::List, |k| k.2) }
pub fn name(kinds: Kinds, key: &str) -> String { kinds.iter().find(|k| k.0 == key).map_or(key.into(), |k| k.1.into()) }

/// Which tier buttons a tier condition lights.
pub fn tier_lit(op: &str, value: f64, tier: u8) -> bool {
    let t = f64::from(tier);
    match op { ">=" => t >= value, ">" => t > value, "<=" => t <= value, "<" => t < value, _ => t == value }
}
pub fn new_condition(kinds: Kinds, key: &str) -> Cond {
    let make = |op: &str, values: &[&str]| Cond::new(key.into(), op.into(), values.iter().copied());
    match input(kinds, key) {
        Input::Number(min, _) => make(">=", &[&js::num(min)]),
        Input::Rarity => make("==", &["Rare"]),
        Input::Bool => make("", &["False"]),
        Input::Influence => make("", &["None"]),
        Input::Tier(..) => make(">=", &["4"]),
        Input::List => make("==", &[]),
    }
}
pub fn new_rule(id: f64, n: usize) -> OwnRule {
    OwnRule { id, name: format!("My rule {n}").into(), on: true, conditions: vec![new_condition(KINDS, "Class")], visibility: Visibility::Show, patch: Patch::default() }
}
/// An id no rule or edit has yet.
pub fn next_id(rules: &[OwnRule], now: f64) -> f64 { rules.iter().map(|r| r.id + 1.).fold(now, f64::max) }
/// Values end up quoted in the file.
pub fn clean(v: &str) -> String { cut(v.replace(['"', '\r', '\n', '\t'], "").trim(), 120).to_string() }

/// The conditions a rule can take one more of: numbers repeat, for a range.
pub fn addable(kinds: Kinds, r: &OwnRule) -> Vec<(&'static str, &'static str)> {
    // Fractured in PoE 2 is only read, from a shared rule: today's builder doesn't offer it.
    let only_read = |key: &str| key == "FracturedItem" && kinds.iter().any(|k| k.0 == "WaystoneTier");
    kinds.iter().filter(|k| !only_read(k.0)).filter(|k| matches!(k.2, Input::Number(..)) || !r.conditions.iter().any(|c| c.key == k.0)).map(|k| (k.0, k.1)).collect()
}

fn describe(kinds: Kinds, c: &Cond) -> String {
    let label = name(kinds, &c.key);
    let join = |n: usize| c.values.iter().take(n).map(|v| v.as_str()).collect::<Vec<_>>().join(", ");
    match input(kinds, &c.key) {
        Input::Number(..) | Input::Tier(..) => format!("{label} {} {}", if c.op.is_empty() { "=" } else { &c.op }, c.first()),
        Input::Bool if c.first() == "True" => label,
        Input::Bool => format!("not {}", label.to_lowercase()),
        Input::Rarity => format!("{}{}", if c.op.is_empty() || c.op == "==" { String::new() } else { format!("{} ", c.op) }, join(usize::MAX)),
        _ => format!("{label}: {}{}", join(3), if c.values.len() > 3 { format!(" +{}", c.values.len() - 3) } else { String::new() }),
    }
}
pub fn summary(kinds: Kinds, r: &OwnRule) -> String { r.conditions.iter().filter(|c| !c.values.is_empty()).map(|c| describe(kinds, c)).collect::<Vec<_>>().join(" · ") }

const CLASSES: [&str; 11] = ["Body Armours", "Helmets", "Gloves", "Boots", "Shields", "Quivers", "Rings", "Amulets", "Belts", "Jewels", "Abyss Jewels"];
/// The names a filter knows, for the pickers and the spelling check.
#[derive(Default, Clone)]
pub struct Known { pub classes: Vec<Str>, pub bases: Vec<Str>, class_set: HashSet<Str>, base_set: HashSet<Str> }
impl Known {
    pub fn of(doc: &Doc) -> Known {
        let all = |key: &str| {
            let set: HashSet<Str> = doc.blocks().flat_map(|b| &b.conditions).filter(|c| c.key == key).flat_map(|c| c.values.iter().cloned()).collect();
            let mut list: Vec<Str> = set.iter().cloned().collect();
            js::sort_locale(&mut list);
            (list, set)
        };
        let ((classes, class_set), (bases, base_set)) = (all("Class"), all("BaseType"));
        Known { classes, bases, class_set, base_set }
    }
    pub fn base(&self, cx: &Ctx, v: &str) -> bool { self.base_set.contains(v) || known_base(cx, v) }
    pub fn class(&self, v: &str) -> bool { self.class_set.is_empty() || self.class_set.contains(v) || CLASSES.contains(&v) || tables_gen::WEAPON_CLASSES.iter().any(|c| *c == v) }
}
/// Why the rule is left out, None when it's in.
pub fn problem(cx: &Ctx, known: &Known, r: &OwnRule, kinds: Kinds) -> Option<String> { woke_loot::own_rules::problem(r, Some(&|v| known.base(cx, v)), kinds) }

#[cfg(test)]
mod tests {
    use super::*;
    use woke_loot::cond;
    #[test]
    fn in_words() {
        let mut r = new_rule(5., 2);
        assert_eq!((r.name.as_str(), summary(KINDS, &r)), ("My rule 2", String::new()));
        r.conditions = vec![cond!("Class", "==", "Rings", "Belts", "Amulets", "Boots"), cond!("ItemLevel", ">=", "84"), cond!("Corrupted", "", "False"), cond!("Rarity", "<=", "Rare"), cond!("Mirrored", "", "True")];
        assert_eq!(summary(KINDS, &r), "Item class: Rings, Belts, Amulets +1 · Item level >= 84 · not corrupted · <= Rare · Mirrored");
    }
    #[test]
    fn each_game_has_its_own_conditions() {
        let keys = |poe2| addable(kinds(poe2), &new_rule(1., 1)).iter().map(|k| k.0).collect::<Vec<_>>();
        assert!(keys(true).contains(&"WaystoneTier") && !["HasInfluence", "LinkedSockets", "FracturedItem"].iter().any(|k| keys(true).contains(k)), "{:?}", keys(true));
        assert!(["HasInfluence", "LinkedSockets", "FracturedItem"].iter().all(|k| keys(false).contains(k)) && !keys(false).contains(&"WaystoneTier"), "{:?}", keys(false));
    }
    #[test]
    fn numbers_repeat_and_the_rest_do_not() {
        let r = OwnRule { conditions: vec![cond!("Class", "==", "Rings"), cond!("ItemLevel", ">=", "84")], ..new_rule(1., 1) };
        let left: Vec<&str> = addable(KINDS, &r).iter().map(|k| k.0).collect();
        assert!(left.contains(&"ItemLevel") && !left.contains(&"Class") && left.contains(&"BaseType"));
    }
    #[test]
    fn tiers_and_values() {
        assert_eq!(ITEM_TIERS.map(|t| tier_lit(">=", 4., t)), [false, false, true, true]);
        assert_eq!(ITEM_TIERS.map(|t| tier_lit("", 3., t)), [false, true, false, false]);
        assert_eq!(clean(" \"Iron\tRing\" "), "IronRing");
        assert_eq!(new_condition(KINDS2, "UnidentifiedItemTier").first(), "1");
        assert_eq!(new_condition(KINDS, "UnidentifiedItemTier").first(), "4");
        assert_eq!(next_id(&[new_rule(90., 1)], 50.), 91.);
    }
}
