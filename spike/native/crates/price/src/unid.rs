//! An unidentified unique: which uniques it can be.
use std::collections::HashSet;
use std::sync::Arc;
use woke_core::parser::item::{ItemInfluence, ItemRarity};
use woke_core::{BaseType, GameData, Namespace, ParsedItem};

/// PoE 2's uniques that can't drop, from uniques.json.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RuledOut(HashSet<String>);
impl RuledOut {
    pub fn read(json: &str) -> Option<RuledOut> {
        let file: serde_json::Value = serde_json::from_str(json).ok()?;
        let on = |v: &serde_json::Value, k: &str| !matches!(v.get(k), None | Some(serde_json::Value::Null | serde_json::Value::Bool(false)));
        Some(RuledOut(file.get("uniques")?.as_object()?.iter().filter(|(_, u)| on(u, "removed") || on(u, "noDrop")).map(|(n, _)| n.clone()).collect()))
    }
    pub fn has(&self, name: &str) -> bool { self.0.contains(name) }
}

pub fn is_unid_unique(item: &ParsedItem) -> bool {
    item.rarity == Some(ItemRarity::Unique) && item.is_unidentified && item.info.unique.is_none()
}

/// The uniques that only drop with an influence, and which: S, E, or all six.
const INFLUENCED: [(&str, &str); 28] = [
    ("Blasphemer's Grasp", "E"), ("Call of the Void", "SE"), ("Cyclopean Coil", "E"), ("Disintegrator", "SE"), ("Echoes of Creation", "S"),
    ("Entropic Devastation", "S"), ("Hopeshredder", "E"), ("Impresence", "SE"), ("Indigon", "SE"), ("Mark of the Elder", "E"), ("Mark of the Shaper", "S"),
    ("Nebuloch", "E"), ("Replica Eternity Shroud", "SE"), ("Replica Voidwalker", "S"), ("Shaper's Touch", "S"), ("Shimmeron", "E"), ("Solstice Vigil", "S"),
    ("Soul Ascension", "E"), ("Starforge", "S"), ("Sublime Vision", "S"), ("The Devourer of Minds", "E"), ("The Eternity Shroud", "SE"),
    ("The Tides of Time", "S"), ("The Unblinking Eye", "S"), ("Venarius' Astrolabe", "SECRHW"), ("Voidfletcher", "SE"), ("Voidforge", "SE"), ("Voidwalker", "S"),
];
fn letter(i: ItemInfluence) -> char {
    match i {
        ItemInfluence::Shaper => 'S', ItemInfluence::Elder => 'E', ItemInfluence::Crusader => 'C',
        ItemInfluence::Redeemer => 'R', ItemInfluence::Hunter => 'H', ItemInfluence::Warlord => 'W',
    }
}
/// Those that carry every influence the item has; all of them if none do.
pub fn narrow(list: &[Arc<BaseType>], influences: &[ItemInfluence]) -> Vec<Arc<BaseType>> {
    let fits = |b: &Arc<BaseType>| {
        let has = INFLUENCED.iter().find(|(n, _)| *n == b.ref_name).map_or("", |(_, i)| i);
        influences.iter().all(|i| has.contains(letter(*i)))
    };
    let fitting: Vec<_> = if influences.is_empty() { vec![] } else { list.iter().filter(|b| fits(b)).cloned().collect() };
    if fitting.is_empty() { list.to_vec() } else { fitting }
}

/// The uniques on an item's base, and the ones it can be.
#[derive(Debug, Clone)]
pub struct Unid {
    pub item: Arc<ParsedItem>,
    /// Every one, for the Change list.
    pub on_base: Vec<Arc<BaseType>>,
    pub fits: Vec<Arc<BaseType>>,
}
pub fn resolve(data: &GameData, item: &Arc<ParsedItem>, out: Option<&RuledOut>) -> Option<Unid> {
    if !is_unid_unique(item) { return None }
    let base = item.info.ref_name.as_str();
    let mut on_base: Vec<Arc<BaseType>> = vec![];
    for b in data.items(&serde_json::Value::from(base).to_string(), &[]) {
        if b.namespace != Namespace::Unique || b.unique.as_ref().is_none_or(|u| u.base != base) { continue }
        if data.is_poe2() && b.ref_name.eq_ignore_ascii_case("INCOMPLETE") { continue }
        if !on_base.iter().any(|x| x.ref_name == b.ref_name) { on_base.push(Arc::new(b)) }
    }
    let drops: Vec<_> = on_base.iter().filter(|b| !(data.is_poe2() && out.is_some_and(|o| o.has(&b.ref_name)))).cloned().collect();
    let fits = narrow(if drops.is_empty() { &on_base } else { &drops }, &item.influences);
    Some(Unid { item: item.clone(), on_base, fits })
}
impl Unid {
    pub fn can_be(&self, b: &BaseType) -> bool { self.fits.iter().any(|f| f.ref_name == b.ref_name) }
    /// The Change list: ruled-out ones last, then the ones the art shows first, then the priciest.
    pub fn sort(&self, rows: &mut [(Arc<BaseType>, f64)], best: impl Fn(&BaseType) -> bool) {
        rows.sort_by(|a, b| self.can_be(&b.0).cmp(&self.can_be(&a.0)).then(best(&b.0).cmp(&best(&a.0))).then(b.1.total_cmp(&a.1)));
    }
    /// Why this one: picked by hand, or the only one left.
    pub fn why(&self, by_you: bool, poe2: bool) -> String {
        let base = &self.item.info.name;
        if by_you { format!("Your pick of {} {base} uniques", self.on_base.len()) }
        else if poe2 { format!("The only {base} unique that can drop") }
        else { format!("The only {base} unique with this influence") }
    }
    pub fn question(&self) -> String {
        format!("You are trying to price check unidentified Unique item with base type \"{}\". Which one?", self.item.info.name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rules_out_what_cannot_drop() {
        let r = RuledOut::read(r#"{"uniques":{"A":{"noDrop":true},"B":{"removed":"0.2"},"C":{},"D":{"noDrop":false}}}"#).unwrap();
        assert!(r.has("A") && r.has("B") && !r.has("C") && !r.has("D"));
        assert_eq!(RuledOut::read("[]"), None);
    }
    #[test]
    fn influence_narrows_and_never_empties() {
        let of = |n: &str| Arc::new(BaseType { ref_name: n.into(), name: n.into(), ..Default::default() });
        let list = [of("Impresence"), of("Voidwalker"), of("Plain")];
        let names = |i: &[ItemInfluence]| narrow(&list, i).iter().map(|b| b.ref_name.to_string()).collect::<Vec<_>>();
        assert_eq!(names(&[ItemInfluence::Elder]), ["Impresence"]);
        assert_eq!(names(&[ItemInfluence::Shaper]), ["Impresence", "Voidwalker"]);
        assert_eq!(names(&[ItemInfluence::Hunter]).len(), 3);
        assert_eq!(names(&[]).len(), 3);
    }
}
