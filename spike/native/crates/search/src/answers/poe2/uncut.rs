//! "uncut skill gem": each level's price, and the gems it cuts.
use super::*;
use woke_search_rows::Tip;

pub struct Kind { id: &'static str, pub name: &'static str, label: &'static str, levels: std::ops::RangeInclusive<u32>, /** The lowest level that cuts a gem is its tier. */ tiers: &'static [u32] }
const KINDS: [Kind; 3] = [
    Kind { id: "skill", name: "Uncut Skill Gem", label: "Skill gems", levels: 1..=20, tiers: &[1, 3, 5, 7, 9, 11, 13] },
    Kind { id: "spirit", name: "Uncut Spirit Gem", label: "Spirit gems", levels: 4..=20, tiers: &[4, 8, 14] },
    Kind { id: "support", name: "Uncut Support Gem", label: "Support gems", levels: 1..=5, tiers: &[1, 2, 3, 4, 5] },
];
impl Kind {
    /// What a gem is cut from.
    pub fn of(gem: &Gem, tier: u32) -> &'static Kind { &KINDS[if gem.class == "support" { 2 } else if tier.is_multiple_of(2) { 1 } else { 0 }] }
    pub fn at(&self, level: u32) -> String { format!("{} (Level {level})", self.name) }
    fn cuts(&self, level: u32) -> String {
        let n = self.tiers.iter().filter(|t| **t <= level).count();
        if n == self.tiers.len() { "every tier".into() } else if n < 2 { format!("tier {}", self.tiers[0]) } else { format!("tiers {}-{}", self.tiers[0], self.tiers[n - 1]) }
    }
    /// The cheapest that cuts a gem of this tier.
    pub fn cheapest(&self, tier: u32, cx: &Cx) -> Option<(u32, f64)> {
        let priced = self.levels.clone().filter(|l| *l >= tier).filter_map(|l| Some((l, cx.prices.of_ns("ITEM", &self.at(l)).filter(|p| *p > 0.)?)));
        priced.fold(None, |best: Option<(u32, f64)>, x| if best.is_none_or(|b| x.1 < b.1) { Some(x) } else { best })
    }
}

pub fn look_up(_: &World, typed: &str, ask: &Ask) -> Vec<Card> {
    let q = typed.trim().to_lowercase();
    if q.encode_utf16().count() < 4 { return vec![] }
    if "uncut gems".starts_with(&q) || q == "uncut gem" { return vec![card(&KINDS, &ask.cx)] }
    if q.contains(|c: char| c.is_ascii_digit()) { return vec![] }
    // The name says gem.
    let one = q.strip_suffix("gems").map_or(q.clone(), |s| format!("{s}gem"));
    KINDS.iter().find(|k| crate::text::rank(k.name, &one) == Some(0)).map(|k| card(std::slice::from_ref(k), &ask.cx)).into_iter().collect()
}
fn card(kinds: &[Kind], cx: &Cx) -> Card {
    let one = if let [k] = kinds { Some(k) } else { None };
    let list = |k: &Kind| Section::rows(k.levels.clone().map(|l| bulk(k.at(l), cx).note(k.cuts(l))).collect());
    let priced = kinds.iter().any(|k| k.levels.clone().any(|l| cx.price(&k.at(l)).is_some()));
    let mut text = vec!["A level makes every gem of its tier or lower, and the gem starts at that level.".to_string()];
    if !priced { text.push("poe.ninja has no uncut gem prices for this league yet.".into()) }
    text.push("Cut gems have no poe.ninja price, so which gem is worth cutting isn't shown.".into());
    let id = format!("poe2:uncut:{}", kinds.iter().map(|k| k.id).collect::<Vec<_>>().join("-"));
    let sub = one.map_or("Skill, Spirit and Support, by level".into(), |k| format!("Levels {}-{}, priced", k.levels.start(), k.levels.end()));
    let card = Card::new(id, "Uncut gems", one.map_or("Uncut gems", |k| k.name), sub, "fas fa-gem")
        .sections(kinds.iter().map(|k| if one.is_some() { list(k) } else { list(k).label(k.label) }))
        .section(Section::text(text)).action(Action::stash("Find in stash", "Uncut"));
    match one { Some(k) => card.tip(Tip::of(k.name)), None => card }
}
