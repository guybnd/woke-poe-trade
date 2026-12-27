//! "crossbow skills", "minion supports": gems by the weapon they need or by a tag.
use super::*;
use super::classes::{asked, CLASSES};
use crate::text::plain;
use crate::world::Ordered;
use serde::Deserialize;
use woke_net::js::num;
use woke_net::related::locale_cmp;
use woke_search_rows::Row;

/// `at`: PoE 2's tier, or the level PoE 1's asks for.
struct Skill { name: String, tags: Vec<String>, support: bool, weapons: Vec<String>, at: Option<f64> }
struct Skills(Vec<Skill>);
fn read(w: &World) -> Skills {
    if !w.poe2 {
        #[derive(Deserialize)]
        struct Gem { #[serde(default)] t: Vec<String>, #[serde(default)] lv: std::collections::HashMap<String, Level> }
        #[derive(Deserialize)]
        struct Level { r: Option<f64> }
        return Skills(w.json::<Ordered<Gem>>("tips/gems.json").0.into_iter().map(|(name, g)| {
            let has = |t: &str| g.t.iter().any(|x| x == t);
            Skill { name, support: has("Support"), weapons: if has("Bow") { vec!["Bow".into()] } else { vec![] }, at: g.lv.get("1").and_then(|l| l.r), tags: g.t }
        }).collect());
    }
    #[derive(Deserialize)]
    struct Gem { class: Option<String>, #[serde(default)] tags: Vec<String>, tier: Option<f64> }
    #[derive(Default, Deserialize)]
    struct Texts { gems: Ordered<Gem> }
    #[derive(Deserialize)]
    struct Uses { #[serde(default)] weapons: Vec<String> }
    #[derive(Default, Deserialize)]
    struct Levels { gems: std::collections::HashMap<String, Uses> }
    let levels: Levels = w.json("poe2/gem-levels.json");
    Skills(w.json::<Texts>("poe2/item-text.json").gems.0.into_iter().filter(|g| g.1.class.as_deref() != Some("meta")).map(|(name, g)| {
        let weapons = levels.gems.get(&name).into_iter().flat_map(|u| &u.weapons).flat_map(|w| w.split(',')).map(str::trim).filter(|w| !w.is_empty()).map(|w| match w {
            "Quarterstaff" => "Warstaff".into(),
            "Trap" => "TrapTool".into(),
            w => pool::same_category(w).into_owned(),
        }).collect();
        Skill { support: g.class.as_deref() == Some("support"), tags: g.tags, weapons, at: g.tier, name }
    }).collect())
}

pub fn look_up(w: &World, typed: &str, _: &Ask) -> Vec<Card> {
    const MOST: usize = 40;
    let q = plain(typed);
    let Some(m) = re!(r"^(?:(.+?) (skills?|gems?|spells?|attacks?|supports?)|(skills?|gems?|supports?) (?:for|with|of) (.+))$").captures(&q) else { return vec![] };
    let (word, kind) = (m.get(1).or(m.get(4)).map_or("", |m| m.as_str()), m.get(2).or(m.get(3)).map_or("", |m| m.as_str()));
    let supports = kind.starts_with("support");
    let only = if kind.starts_with("spell") { Some("Spell") } else if kind.starts_with("attack") { Some("Attack") } else { None };
    let all = w.kept(read);
    let mut class = asked(word, w.poe2).class;
    // No PoE 2 skill needs a staff: "staff skills" are the quarterstaff's.
    if class.is_some_and(|c| c.label == "Staves") && !all.0.iter().any(|s| s.weapons.iter().any(|w| w == "Staff")) { class = CLASSES.iter().find(|c| c.label == "Quarterstaves") }
    // Supports name no weapon, and PoE 1's Trap is only a tag: both go by tag.
    let by_weapon: Vec<&Skill> = class.filter(|c| c.label != "Weapons" && !supports).map(|c| all.0.iter().filter(|s| !s.support && s.weapons.iter().any(|w| c.has(w))).collect()).unwrap_or_default();
    let (mut hits, label) = match class.filter(|_| !by_weapon.is_empty()) {
        Some(c) => (by_weapon, format!("{} skills", woke_base::text::capital(c.first()))),
        None => {
            let one = word.strip_suffix('s').unwrap_or(word);
            let Some(tag) = all.0.iter().flat_map(|s| &s.tags).find(|t| { let t = t.to_lowercase(); t == word || t == one }) else { return vec![] };
            let what = if supports { "supports".into() } else { only.map_or("skills".into(), |o| format!("{}s", o.to_lowercase())) };
            (all.0.iter().filter(|s| s.support == supports && s.tags.contains(tag)).collect(), format!("{tag} {what}"))
        }
    };
    if let Some(o) = only { hits.retain(|s| s.tags.iter().any(|t| t == o)) }
    if hits.is_empty() { return vec![] }
    hits.sort_by(|a, b| a.at.unwrap_or(0.).total_cmp(&b.at.unwrap_or(0.)).then_with(|| locale_cmp(&a.name, &b.name)));
    let by_tier = w.poe2 && hits[0].at.is_some();
    let rows = hits.iter().take(MOST).map(|s| {
        let at = s.at.map(|n| format!("{} {}", if w.poe2 { "tier" } else { "lv" }, num(n)));
        let tags = s.tags.iter().filter(|t| *t != "Support").take(3).cloned().collect::<Vec<_>>().join(", ");
        Row::new(&s.name).item(&s.name).note(at.into_iter().chain(Some(tags).filter(|t| !t.is_empty())).collect::<Vec<_>>().join(" · "))
    }).collect();
    vec![Card::new(format!("skills:{label}"), "Gems", label, format!("{} · {}", hits.len(), if by_tier { "by tier" } else { "by level" }), "fas fa-gem")
        .section(Section::rows(rows))
        .sections((hits.len() > MOST).then(|| Section::line(format!("And {} more.", hits.len() - MOST))))]
}
