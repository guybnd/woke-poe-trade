//! A levelling build for PoE 1, as a guide would have it: stages with trees that
//! grow along the real one, gems, uniques and rares.
use std::collections::{BTreeSet, HashMap};
use woke_builds::passives::{Kind, Passives};

/// Passives next to each other from the Witch's start on, the nearest first to where it's going.
pub fn grown(p: &Passives, class: usize, all: usize) -> Vec<u64> {
    let mut next: HashMap<u64, Vec<u64>> = HashMap::new();
    for n in p.nodes.values() { for o in &n.out { next.entry(n.id).or_default().push(*o); next.entry(*o).or_default().push(n.id) } }
    let starts: Vec<u64> = p.nodes.values().filter(|n| n.kind == Kind::Start).map(|n| n.id).collect();
    let start = starts[class % starts.len()];
    let goes = |id: u64| matches!(p.nodes[&id].kind, Kind::Small | Kind::Notable | Kind::Key | Kind::Jewel);
    let (mut out, mut edge) = (vec![start], BTreeSet::new());
    let far = |id: u64| { let n = &p.nodes[&id]; (((n.x - 4000.).hypot(n.y + 5000.)) * 10.) as i64 - if n.kind == Kind::Notable { 9000 } else { 0 } };
    for n in &next[&start] { if goes(*n) { edge.insert((far(*n), *n)); } }
    while out.len() <= all && let Some(one) = edge.pop_first() {
        out.push(one.1);
        for n in &next[&one.1] { if goes(*n) && !out.contains(n) { edge.insert((far(*n), *n)); } }
    }
    out
}
pub fn poe1(p: &Passives) -> String {
    let nodes = |n: usize| grown(p, 5, n).iter().map(u64::to_string).collect::<Vec<_>>().join(",");
    let trees: String = [("Act 1", 8), ("Act 3", 40), ("Act 6", 70), ("Endgame", 105)].iter().map(|(t, n)| format!("<Spec title=\"{t}\" treeVersion=\"3_27\" classId=\"3\" ascendClassId=\"0\" nodes=\"{}\"><URL>https://www.pathofexile.com/passive-skill-tree/AAAA</URL></Spec>", nodes(*n))).collect();
    let gem = |(n, l, q): &(&str, i64, i64)| format!("<Gem nameSpec=\"{n}\" level=\"{l}\" quality=\"{q}\" enabled=\"true\"/>");
    let skill = |slot: &str, gems: &[(&str, i64, i64)]| format!("<Skill slot=\"{slot}\" enabled=\"true\" mainActiveSkill=\"1\">{}</Skill>", gems.iter().map(gem).collect::<String>());
    let sets = [
        ("Act 1", vec![skill("Weapon 1", &[("Rolling Magma", 1, 0), ("Combustion", 1, 0)]), skill("Boots", &[("Flame Wall", 1, 0), ("Frostblink", 1, 0)])]),
        ("Act 3", vec![skill("Body Armour", &[("Armageddon Brand", 8, 0), ("Combustion", 8, 0), ("Controlled Destruction", 8, 0)]), skill("Boots", &[("Flame Wall", 6, 0), ("Frostblink", 6, 0)]), skill("Helmet", &[("Clarity", 10, 0), ("Flammability", 5, 0)])]),
        ("Endgame", vec![skill("Body Armour", &[("Righteous Fire", 21, 20), ("Elemental Focus", 20, 20), ("Efficacy", 20, 20), ("Burning Damage", 20, 20), ("Swift Affliction", 20, 20), ("Increased Area of Effect", 20, 20)]), skill("Helmet", &[("Fire Trap", 20, 20), ("Combustion", 20, 0), ("Trap and Mine Damage", 20, 0)]), skill("", &[("Determination", 20, 0), ("Purity of Fire", 20, 0)]), skill("Boots", &[("Shield Charge", 20, 0), ("Faster Attacks", 20, 20)])]),
    ];
    let skills: String = sets.iter().enumerate().map(|(i, (t, s))| format!("<SkillSet id=\"{}\" title=\"{t}\">{}</SkillSet>", i + 1, s.concat())).collect();
    let items = [
        "Rarity: UNIQUE\nTabula Rasa\nSimple Robe\nSockets: W-W-W-W-W-W\nImplicits: 0\nItem has no level requirement and Energy Shield",
        "Rarity: UNIQUE\nGoldrim\nLeather Cap\nEvasion: 36\nSockets: G-B-R\nImplicits: 0\n+10 to Evasion Rating\n10% increased Rarity of Items found\n+35% to all Elemental Resistances",
        "Rarity: RARE\nDoom Stride\nTwo-Toned Boots\nSockets: R-B-B\nImplicits: 1\n+10% to Fire and Cold Resistances\n+78 to maximum Life\n30% increased Movement Speed\n+41% to Lightning Resistance",
        "Rarity: UNIQUE\nKaom's Heart\nGlorious Plate\nArmour: 553\nQuality: 20\nLevelReq: 68\nImplicits: 0\nHas no Sockets\n+500 to maximum Life\n25% increased Fire Damage",
        "Rarity: UNIQUE\nRise of the Phoenix\nMosaic Kite Shield\nSockets: R-B-B\nImplicits: 0\n+37 to Strength\n+15% to maximum Fire Resistance\nRegenerate 16 Life per second",
        "Rarity: RARE\nFoe Turn\nAmethyst Ring\nImplicits: 1\n+21% to Chaos Resistance\n+71 to maximum Life\n+44% to Fire Resistance",
        "Rarity: MAGIC\nBubbling Divine Life Flask of Staunching\nImplicits: 0\n50% reduced Amount Recovered",
        "Rarity: UNIQUE\nThe Taming\nPrismatic Ring\nImplicits: 1\n+10% to all Elemental Resistances\n+27% to all Elemental Resistances\n30% increased Elemental Damage",
    ];
    let item: String = items.iter().enumerate().map(|(i, t)| format!("<Item id=\"{}\">\n{t}\n</Item>", i + 1)).collect();
    let slot = |all: &[(&str, usize)]| all.iter().map(|(s, i)| format!("<Slot name=\"{s}\" itemId=\"{i}\"/>")).collect::<String>();
    let gear = format!("<ItemSet id=\"1\" title=\"Act 1\">{}</ItemSet><ItemSet id=\"2\" title=\"Act 3\">{}</ItemSet><ItemSet id=\"3\" title=\"Endgame\">{}</ItemSet>",
        slot(&[("Helmet", 2)]), slot(&[("Helmet", 2), ("Body Armour", 1), ("Boots", 3), ("Ring 1", 6)]), slot(&[("Body Armour", 4), ("Helmet", 2), ("Boots", 3), ("Weapon 2", 5), ("Ring 1", 6), ("Ring 2", 8), ("Flask 1", 7)]));
    let stats: String = [("CombinedDPS", 1_534_000.), ("Life", 5210.), ("EnergyShield", 120.), ("Mana", 890.), ("TotalEHP", 63_487.), ("FireResist", 85.), ("ColdResist", 75.), ("LightningResist", 61.), ("ChaosResist", 21.)].iter().map(|(k, v)| format!("<PlayerStat stat=\"{k}\" value=\"{v}\"/>")).collect();
    format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<PathOfBuilding><Build level=\"92\" targetVersion=\"3_0\" className=\"Templar\" ascendClassName=\"Inquisitor\" mainSocketGroup=\"1\" pantheonMajorGod=\"TheBrineKing\" pantheonMinorGod=\"Shakari\">{stats}</Build><Tree activeSpec=\"4\">{trees}</Tree><Items activeItemSet=\"3\">{item}{gear}</Items><Skills activeSkillSet=\"3\">{skills}</Skills><Notes>^7Level with ^xFF8833Rolling Magma^7 until Act 3.\nBuy Kaom's Heart first.</Notes></PathOfBuilding>")
}
