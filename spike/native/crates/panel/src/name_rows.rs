//! poe.ninja's rows that are named after what sets their price, not after an item: a Forbidden jewel by its
//! notable, a cluster jewel by its enchant, a map by its tier, a coffin by its mod. The page's ninja-row-tip.ts.
use super::name_facts::Line;
use super::tables::Table;
use std::collections::HashMap;
use woke_ui::theme::*;

/// The item such a row stands for.
#[derive(Debug, Default, PartialEq)]
pub(crate) struct Stands {
    /// The name on its tooltip.
    pub name: String,
    pub under: &'static str,
    /// Whose text the data has for it, if anyone's.
    pub item: String,
    /// "unique" where it's drawn as one.
    pub frame: Option<&'static str>,
    /// What the row says of it, over that text and under it.
    pub over: Vec<Line>,
    pub below: Vec<Line>,
    /// The passive it's about, whose class and lines the tree has.
    pub notable: Option<String>,
}

#[derive(serde::Deserialize)]
struct Tree { nodes: Vec<Vec<serde_json::Value>> }
/// A Forbidden jewel's notable: its class, its ascendancy and what it gives. Reads the tree, so off the window's thread;
/// nothing where it doesn't have it.
pub(crate) fn notable(name: &str) -> Vec<Line> {
    use woke_price::filters::pick_list::{class_of, only_here, stat_lines};
    static ALL: Table<HashMap<String, Vec<Line>>> = Table::new();
    let all = ALL.get_or_read(|root| {
        let tree: Tree = serde_json::from_slice(&std::fs::read(root.join("data/tree/passive-tree.json")).ok()?).ok()?;
        Some(tree.nodes.iter().filter_map(|n| {
            let name = n.get(4)?.as_str()?;
            let asc = n.get(11).and_then(|a| a.as_str()).filter(|a| !a.is_empty());
            let class = match asc { Some(a) => class_of(a), None => only_here(name) }?;
            // The tree still calls the Warden by its old name.
            let group = asc.map(|a| pair("Ascendancy", if a == "Raider" { "Warden" } else { a }));
            let stats = n.get(5)?.as_array()?.iter().filter_map(|s| s.as_str()).flat_map(stat_lines).map(|l| vec![(l.to_string(), DIM)]);
            Some((name.to_string(), [pair("Requires Class", class)].into_iter().chain(group).chain(stats).collect()))
        }).collect())
    });
    all.and_then(|a| a.get(name).cloned()).unwrap_or_default()
}

fn pair(of: &str, is: impl Into<String>) -> Line { vec![(format!("{of}: "), DIM), (is.into(), FG)] }
fn rolled(text: String) -> Line { vec![(text, MAGIC)] }
/// A least level: poe.ninja's 1 is any.
fn from(level: &str) -> String { if level == "1" { "any".into() } else { format!("{level}+") } }
fn base_of(jewel: &str) -> &'static str { if jewel == "Forbidden Flame" { "Crimson Jewel" } else { "Cobalt Jewel" } }

/// `kind`: poe.ninja's word for the row's. None where the row is named after its item.
pub(crate) fn stands(kind: &str, name: &str, variant: Option<&str>) -> Option<Stands> {
    let parts: Vec<&str> = variant.unwrap_or("").split(',').map(str::trim).filter(|p| !p.is_empty()).collect();
    let plain = |name: &str| Stands { name: name.into(), item: name.into(), ..Stands::default() };
    Some(match kind {
        "ForbiddenJewel" => {
            let both = ["Forbidden Flame", "Forbidden Flesh"];
            let mod_of = |j: &str| rolled(format!("Allocates {name} if you have the matching modifier on {}", if j == both[0] { both[1] } else { both[0] }));
            match both.into_iter().find(|j| parts.contains(j)) {
                Some(j) => Stands { name: j.into(), under: base_of(j), item: j.into(), frame: Some("unique"), over: vec![mod_of(j)], notable: Some(name.into()), ..Stands::default() },
                // A list may have both jewels' rows under the notable.
                None => Stands { name: "Forbidden Flame + Flesh".into(), frame: Some("unique"), over: both.into_iter().flat_map(|j| [vec![(format!("{j} ({})", base_of(j)), UNIQUE)], mod_of(j)]).collect(), notable: Some(name.into()), ..Stands::default() },
            }
        }
        "ClusterJewel" => {
            let count: u32 = parts.first()?.strip_suffix(" passives").or(parts.first()?.strip_suffix(" passive"))?.parse().ok()?;
            let size = match count { 8.. => "Large", 4.. => "Medium", _ => "Small" };
            Stands {
                over: parts.get(1).map(|l| pair("Item Level", from(l))).into_iter().collect(),
                below: std::iter::once(format!("Adds {count} Passive Skills")).chain(name.split(", ").map(|g| format!("Added Small Passive Skills grant: {g}"))).map(rolled).collect(),
                ..plain(&format!("{size} Cluster Jewel"))
            }
        }
        "Map" | "BlightedMap" | "BlightRavagedMap" => {
            let (map, tier) = match name.strip_suffix(')').and_then(|n| n.rsplit_once(" (Tier ")) {
                Some(of) => of,
                None => (name, parts.iter().find_map(|p| p.strip_prefix("Tier "))?),
            };
            Stands { over: vec![pair("Map Tier", tier)], ..plain(map) }
        }
        "ValdoMap" => Stands { name: name.into(), under: "Valdo Map", over: parts.iter().find(|p| p.starts_with("Foil ")).map(|f| pair("Reward", *f)).into_iter().collect(), ..Stands::default() },
        "IncursionTemple" => Stands { name: super::strips::CHRONICLE.into(), over: vec![pair("Room", name)], ..Stands::default() },
        "Coffin" if name != "Filled Coffin" => Stands {
            name: "Filled Coffin".into(), over: parts.first().map(|l| pair("Corpse Level", from(l))).into_iter().chain([rolled(name.into())]).collect(), ..Stands::default()
        },
        _ => return None,
    })
}
/// What a row adds to the tooltip of the item it is named after.
pub(crate) fn adds(kind: &str, variant: Option<&str>) -> Option<String> {
    let of = match kind { "ImbuedGem" => "Imbued", "ShrineBelt" => "Shrine", _ => return None };
    Some(format!("{of}: {}", variant.filter(|v| !v.is_empty())?))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn said(s: &Stands) -> String { s.over.iter().chain(&s.below).map(|l| l.iter().map(|p| p.0.as_str()).collect::<String>()).collect::<Vec<_>>().join(" | ") }
    #[test]
    fn a_row_named_after_its_price_shows_its_item() {
        let of = |k, n, v| stands(k, n, v).unwrap();
        let flesh = of("ForbiddenJewel", "Bastion of Hope", Some("Forbidden Flesh, Guardian"));
        assert_eq!((flesh.name.as_str(), flesh.under, said(&flesh).as_str()), ("Forbidden Flesh", "Cobalt Jewel", "Allocates Bastion of Hope if you have the matching modifier on Forbidden Flame"));
        let pair = of("ForbiddenJewel", "Bastion of Hope", None);
        assert_eq!((pair.name.as_str(), pair.notable.as_deref()), ("Forbidden Flame + Flesh", Some("Bastion of Hope")));
        crate::item_tip::set_data_root(crate::testing::public());
        let words = |n: &str| notable(n).iter().map(|l| l.iter().map(|p| p.0.as_str()).collect::<String>()).collect::<Vec<_>>();
        assert_eq!(words("Bastion of Hope")[..2], ["Requires Class: Templar", "Ascendancy: Guardian"]);
        assert!(words("Bastion of Hope").len() > 2 && words("Nine Lives")[0] == "Requires Class: Witch" && !words("Nine Lives")[1].starts_with("Ascendancy"));
        assert!(words("Twin Terrors").is_empty());
        let axes = of("ClusterJewel", "Axe Attacks deal 12% increased Damage", Some("8 passives, 84"));
        assert_eq!((axes.item.as_str(), said(&axes).as_str()), ("Large Cluster Jewel", "Item Level: 84+ | Adds 8 Passive Skills | Added Small Passive Skills grant: Axe Attacks deal 12% increased Damage"));
        assert_eq!(of("ClusterJewel", "x", Some("2 passives, 1")).name, "Small Cluster Jewel");
        assert_eq!(said(&of("ClusterJewel", "x", Some("5 passives, 1"))).split(" | ").next(), Some("Item Level: any"));
        let map = of("Map", "The Purifier Map (Tier 16)", None);
        assert_eq!((map.item.as_str(), said(&map).as_str()), ("The Purifier Map", "Map Tier: 16"));
        assert_eq!(said(&of("BlightedMap", "Strand Map", Some("Tier 14"))), "Map Tier: 14");
        assert_eq!(said(&of("ValdoMap", "Pit", Some("Foil Brightbeak"))), "Reward: Foil Brightbeak");
        assert_eq!(said(&of("IncursionTemple", "Hatchery (Tier 1)", None)), "Room: Hatchery (Tier 1)");
        assert_eq!(said(&of("Coffin", "+1 to Modifier Tier", Some("80"))), "Corpse Level: 80+ | +1 to Modifier Tier");
        assert_eq!((stands("Coffin", "Filled Coffin", None), stands("Currency", "Divine Orb", None), stands("Map", "Strand Map", None)), (None, None, None));
        assert_eq!(adds("ShrineBelt", Some("Greater Freezing, Massive")).as_deref(), Some("Shrine: Greater Freezing, Massive"));
    }
}
