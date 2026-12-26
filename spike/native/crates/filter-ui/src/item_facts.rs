//! What a loot filter can see of an item, read from its Ctrl+C copy
//! (item-facts.ts). What the copy can't tell stays None: "can't tell".
use woke_core::parser::item::{ItemInfluence, ItemRarity};
use woke_core::{Namespace, ParsedItem};
use woke_loot::matcher::Facts;
use woke_loot::{Ctx, Str, tables_gen as t};

/// The first whole number in a text: "Stack Size: 1,234/20" is 1234.
fn num(text: &str) -> Option<f64> {
    let at = text.find(|c: char| c.is_ascii_digit())?;
    let digits: String = text[at..].chars().take_while(|c| c.is_ascii_digit() || *c == ',').filter(|c| *c != ',').collect();
    digits.parse().ok().map(|n: f64| if text[..at].ends_with('-') { -n } else { n })
}
/// "{ Prefix Modifier "Merciless" (Tier: 1) }": the name, for a prefix or suffix.
fn mod_name(line: &str) -> Option<&str> {
    let l = line.strip_prefix("{ ")?;
    let l = l.strip_prefix("Fractured ").or_else(|| l.strip_prefix("Rare-only ")).unwrap_or(l);
    let l = l.strip_prefix("Prefix").or_else(|| l.strip_prefix("Suffix"))?.strip_prefix(" Modifier \"")?;
    l.split_once('"').map(|x| x.0).filter(|n| !n.is_empty())
}
/// A Searing Exarch (true) or Eater of Worlds implicit, and its tier.
fn eldritch(line: &str) -> Option<(bool, f64)> {
    let l = line.strip_prefix("{ ")?;
    let (exarch, l) = match l.strip_prefix("Searing Exarch") { Some(l) => (true, l), None => (false, l.strip_prefix("Eater of Worlds")?) };
    let rank = l.strip_prefix(" Implicit Modifier (")?.split(')').next()?;
    let tier = ["Lesser", "Greater", "Grand", "Exceptional", "Exquisite", "Perfect"].iter().position(|r| *r == rank);
    Some((exarch, tier.map_or(0., |i| i as f64 + 1.)))
}
fn is_implicit(line: &str) -> bool {
    let Some(l) = line.strip_prefix("{ ") else { return false };
    let Some(i) = l.find("Implicit Modifier") else { return false };
    let rest = l[i + "Implicit Modifier".len()..].chars().next();
    l[..i].chars().all(|c| c.is_alphanumeric() || matches!(c, '\'' | ' ' | '_')) && (i == 0 || l[..i].ends_with(' ')) && rest.is_none_or(|c| !c.is_alphanumeric())
}
/// The line with its numbers out.
fn shape(line: &str) -> String {
    let mut out = String::new();
    let mut chars = line.trim().chars().peekable();
    while let Some(c) = chars.next() {
        if c.is_ascii_digit() || (matches!(c, '+' | '-') && chars.peek().is_some_and(|n| n.is_ascii_digit())) {
            while chars.peek().is_some_and(|n| n.is_ascii_digit() || *n == '.') { chars.next(); }
            out.push('#');
        } else { out.push(c) }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}
/// The filter's name for a cluster jewel's small passives.
fn cluster_node(line: &str, size: Option<&str>) -> Option<&'static Str> {
    let want = shape(line);
    t::NODE_OF_TEXT.iter().find(|(k, _)| {
        let (of, lines) = k.split_once('|').unwrap_or(("", k));
        size.is_none_or(|s| s == of) && lines.split(", ").any(|l| shape(l) == want)
    }).map(|x| &x.1)
}
/// "Map (Tier 16)" out of a map's name.
fn map_base(name: &str) -> Option<&str> {
    let at = name.find("Map (Tier ")?;
    let end = name[at..].find(')')? + at + 1;
    Some(&name[at..end])
}
fn waystone_tier(lines: &[&str], class: Option<&str>) -> Option<f64> {
    if let Some(l) = lines.iter().find_map(|l| l.strip_prefix("Waystone Tier:")) { return num(l) }
    let own = lines.iter().find(|l| l.starts_with("Waystone (Tier ") && l.ends_with(')'));
    own.or_else(|| lines.iter().find(|l| class == Some("Waystones") && l.contains("Waystone (Tier "))).and_then(|l| num(&l[l.find("(Tier ")?..]))
}

/// `parsed`: the price check's reading of the same copy, where there is one; it
/// knows a magic item's base and a unique's.
pub fn item_facts(cx: &Ctx, copy: &str, parsed: Option<&ParsedItem>) -> Facts {
    let mut parts: Vec<Vec<&str>> = vec![vec![]];
    for l in copy.lines().map(str::trim) {
        if l == "--------" { parts.push(vec![]) } else if !l.is_empty() { parts.last_mut().unwrap().push(l) }
    }
    let all: Vec<&str> = parts.concat();
    let head = &parts[0];
    let line = |prefix: &str| all.iter().find_map(|l| l.strip_prefix(prefix)).map(str::trim);
    let class = head.iter().find_map(|l| l.strip_prefix("Item Class:")).map(|c| match c.trim() { "Inscribed Ultimatums" => "Inscribed Ultimatum", c => c });
    let rarity_text = head.iter().find_map(|l| l.strip_prefix("Rarity:")).map(str::trim);
    let names: Vec<&str> = head.iter().copied().filter(|l| !l.starts_with("Item Class:") && !l.starts_with("Rarity:")).collect();
    let name = names.join(" ");

    let mut base: Option<String> = parsed.and_then(|p| if p.info.namespace == Namespace::Unique { p.unique_base.as_ref().map(|b| b.ref_name.clone()) } else { Some(p.info.ref_name.clone()) }).filter(|b| !b.is_empty());
    if base.is_none() { base = names.last().map(|n| n.strip_prefix("Superior ").unwrap_or(n).to_string()) }
    let fated = match parsed { Some(p) => p.is_fated, None => rarity_text != Some("Unique") && base.as_ref().is_some_and(|b| b.starts_with("Fated ")) };
    if parsed.is_none() && fated { base = base.map(|b| b["Fated ".len()..].to_string()) }
    let map_tier = parsed.and_then(|p| p.map_tier).or_else(|| line("Map Tier:").and_then(num));
    if let (Some("Map" | "Blighted Map" | "Blight-ravaged Map"), Some(n)) = (base.as_deref(), map_tier) { base = Some(format!("Map (Tier {n})")) }
    else if class == Some("Maps") && let Some(m) = base.as_deref().and_then(map_base) { base = Some(m.to_string()) }

    let rarity = match parsed.and_then(|p| p.rarity) {
        Some(ItemRarity::Normal) => "Normal", Some(ItemRarity::Magic) => "Magic", Some(ItemRarity::Rare) => "Rare", Some(ItemRarity::Unique) => "Unique",
        None => rarity_text.filter(|r| matches!(*r, "Normal" | "Magic" | "Rare" | "Unique")).unwrap_or("Normal"),
    };
    let sockets = line("Sockets:").filter(|s| !s.is_empty());
    let enchants: Vec<&str> = all.iter().filter_map(|l| l.strip_suffix("(enchant)")).map(str::trim_end).collect();
    let (mut exarch, mut eater) = (0f64, 0f64);
    for (is_exarch, tier) in all.iter().filter_map(|l| eldritch(l)) { let at = if is_exarch { &mut exarch } else { &mut eater }; *at = at.max(tier) }
    let size = base.as_deref().and_then(|b| b.strip_suffix(" Cluster Jewel")).filter(|s| matches!(*s, "Small" | "Medium" | "Large"));
    let mut nodes: Vec<Str> = vec![];
    for g in enchants.iter().filter_map(|e| e.strip_prefix("Added Small Passive Skills grant: ")) {
        let node = cluster_node(g, size).cloned().unwrap_or_else(|| g.into());
        if !nodes.contains(&node) { nodes.push(node) }
    }
    let known = base.as_deref().and_then(|b| cx.facts.get(b));
    let is_gem = class.is_some_and(|c| c.contains("Gem"));
    let has = |l: &str| all.contains(&l);
    let unid = all.iter().find(|l| l.starts_with("Unidentified (Tier ")).and_then(|l| num(l));
    let gem = parsed.and_then(|p| p.info.gem.as_ref());
    let other = gem.is_some_and(|g| g.transfigured == Some(true));
    let maps = class == Some("Maps");
    let mut f = Facts {
        name: name.as_str().into(),
        item_class: class.map(Str::from),
        rarity: Some(rarity.into()),
        item_level: parsed.and_then(|p| p.item_level).or_else(|| line("Item Level:").and_then(num)),
        drop_level: known.map(|k| f64::from(k.0)),
        quality: Some(parsed.and_then(|p| p.quality).or_else(|| line("Quality:").and_then(num)).unwrap_or(0.)),
        stack_size: parsed.and_then(|p| p.stack_size.as_ref()).map(|s| s.value).or_else(|| line("Stack Size:").and_then(num)),
        map_tier,
        gem_level: parsed.and_then(|p| p.gem_level).or_else(|| if is_gem { line("Level:").and_then(num) } else { None }),
        width: parsed.and_then(|p| p.info.w).map(f64::from).or(known.map(|k| f64::from(k.1))),
        height: parsed.and_then(|p| p.info.h).map(f64::from).or(known.map(|k| f64::from(k.2))),
        memory_strands: Some(parsed.and_then(|p| p.memory_strands).or_else(|| line("Memory Strands:").and_then(num)).unwrap_or(0.)),
        socket_groups: sockets.map(|s| s.split_whitespace().map(|g| Str::from(g.replace('-', "").to_uppercase())).collect()),
        identified: Some(match parsed { Some(p) => !p.is_unidentified, None => !has("Unidentified") && unid.is_none() }),
        unidentified_item_tier: parsed.and_then(|p| p.unidentified_tier).or(unid),
        corrupted: Some(parsed.map_or_else(|| has("Corrupted"), |p| p.is_corrupted)),
        mirrored: Some(parsed.map_or_else(|| has("Mirrored"), |p| p.is_mirrored)),
        fractured: Some(parsed.map_or_else(|| has("Fractured Item"), |p| p.is_fractured)),
        synthesised: Some(parsed.map_or_else(|| has("Synthesised Item"), |p| p.is_synthesised)),
        replica: Some(rarity == "Unique" && names.first().is_some_and(|n| n.starts_with("Replica "))),
        foulborn: Some(parsed.map_or_else(|| name.starts_with("Foulborn ") && !matches!(name.as_str(), "Foulborn Exalted Orb" | "Foulborn Orb of Augmentation" | "Foulborn Regal Orb"), |p| p.is_foulborn)),
        fated: Some(fated),
        vestigial: Some(parsed.map_or_else(|| all.iter().any(|l| l.strip_prefix("Vestigial").is_some_and(|r| !r.starts_with(char::is_alphanumeric))), |p| p.is_vestigial)),
        transfigured: if parsed.is_some() { Some(other) } else if is_gem { None } else { Some(false) },
        filter_base: gem.filter(|_| other).and_then(|g| g.normal_variant.as_deref()).map(Str::from),
        zana_memory: Some(all.iter().any(|l| { let l = l.to_lowercase(); ["zana memory", "zana's memory", "zanas memory", "zana' memory", "originator's memories"].iter().any(|w| l.contains(w)) })),
        exceptional: Some(is_gem && all.iter().any(|l| l.split(", ").any(|w| w == "Exceptional"))),
        // "Imbued Wand" is a base.
        imbued: Some(is_gem && parsed.map_or_else(|| all.iter().any(|l| l.starts_with("Imbued")), |p| p.imbued_gem)),
        crucible_tree: Some(false),
        blighted_map: Some(maps && name.contains("Blighted") && !name.contains("Blight-ravaged")),
        uber_blighted_map: Some(maps && name.contains("Blight-ravaged")),
        any_enchantment: Some(!enchants.is_empty()),
        has_implicit_mod: Some(all.iter().any(|l| is_implicit(l))),
        exarch_tier: Some(exarch),
        eater_tier: Some(eater),
        corrupted_mods: Some(all.iter().filter(|l| l.starts_with("{ Corruption Implicit Modifier")).count() as f64),
        enchantment_passive_num: enchants.iter().filter_map(|e| e.strip_prefix("Adds ").filter(|r| r.contains(" Passive Skill")).and_then(num)).next_back(),
        enchant_passive_nodes: Some(nodes),
        enchantments: Some(enchants.iter().map(|e| Str::from(*e)).collect()),
        influences: match parsed {
            Some(p) => p.influences.iter().map(|i| Str::from(influence(*i))).collect(),
            None => all.iter().filter_map(|l| l.strip_suffix(" Item")).filter(|n| INFLUENCES.contains(n)).map(Str::from).collect(),
        },
        explicit_mod_names: all.iter().filter_map(|l| mod_name(l)).map(Str::from).collect(),
        ..Facts::default()
    };
    if cx.poe2() {
        f.waystone_tier = waystone_tier(&all, class);
        if let (Some("Waystones"), Some(n)) = (class, f.waystone_tier) { base = Some(format!("Waystone (Tier {n})")) }
        if class.is_some_and(|c| c.starts_with("Uncut")) && let Some(n) = base.as_deref().and_then(|b| b.split_once(" Gem (Level ")).and_then(|x| num(x.1)) { f.gem_level = Some(n) }
        f.socket_count = Some(sockets.map_or(0, |s| s.chars().filter(char::is_ascii_alphabetic).count()) as f64);
        f.socket_groups = None;
        f.twice_corrupted = if has("Twice Corrupted") { Some(true) } else if f.corrupted == Some(false) { Some(false) } else { None };
        if f.corrupted == Some(false) { (f.vaal_unique, f.vaal_unique_mod) = (Some(false), Some(false)) }
    }
    f.base_type = base.as_deref().map(Str::from);
    f
}
const INFLUENCES: [&str; 6] = ["Shaper", "Elder", "Crusader", "Hunter", "Redeemer", "Warlord"];
fn influence(i: ItemInfluence) -> &'static str {
    match i { ItemInfluence::Shaper => "Shaper", ItemInfluence::Elder => "Elder", ItemInfluence::Crusader => "Crusader", ItemInfluence::Hunter => "Hunter", ItemInfluence::Redeemer => "Redeemer", ItemInfluence::Warlord => "Warlord" }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lines() {
        assert_eq!(num("1,234/20"), Some(1234.));
        assert_eq!(num("+20% (augmented)"), Some(20.));
        assert_eq!(mod_name("{ Fractured Prefix Modifier \"Merciless\" (Tier: 1) — Damage }"), Some("Merciless"));
        assert_eq!(mod_name("{ Unique Modifier }"), None);
        assert_eq!(eldritch("{ Eater of Worlds Implicit Modifier (Grand) }"), Some((false, 3.)));
        assert!(is_implicit("{ Implicit Modifier — Life }") && is_implicit("{ Corruption Implicit Modifier }") && !is_implicit("Implicit Modifier"));
        assert_eq!(shape("+12.5% increased  Damage"), "#% increased Damage");
        assert_eq!(cluster_node("35% increased Lightning Damage", Some("Large")).map(|n| n.as_str()), Some("Lightning Damage"));
        assert_eq!(map_base("Chilling Map (Tier 16) of Fire"), Some("Map (Tier 16)"));
        assert_eq!(waystone_tier(&["Puncturing Waystone (Tier 2) of Smothering"], Some("Waystones")), Some(2.));
    }
}
