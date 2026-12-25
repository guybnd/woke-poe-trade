//! Your character as a Path of Building build: gear, gems, passives and jewels of the
//! last read, written as Live/<name>.xml in the builds folder each time. PoB opens it
//! like any other, with numbers of its own. PoE 1 only.
use crate::character::Read;
use woke_base::time::iso;
use woke_pob::gems::{CLASSES, class};
use woke_pob::item::Item;

/// PoB's number of each class, in the order of `CLASSES`: the game's own.
const IDS: [i64; 7] = [4, 1, 2, 0, 6, 5, 3];
fn esc(s: &str) -> String { s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;") }

/// As PoB keeps an item in a build's file.
pub fn item_text(i: &Item) -> String {
    let named = matches!(i.rarity.as_str(), "RARE" | "UNIQUE" | "RELIC");
    let mut out = vec![format!("Rarity: {}", if named || i.rarity == "MAGIC" { &i.rarity } else { "NORMAL" })];
    let or = |a: &str, b: &str| if a.is_empty() { b.to_string() } else { a.to_string() };
    if named { out.extend([i.name.clone(), or(&i.base, &i.name)]) } else { out.push(or(&i.name, &i.base)) }
    let [quality, .., level, asks] = i.numbers.0;
    let mut told = |head: &str, v: Option<String>| if let Some(v) = v.filter(|v| !v.is_empty() && v != "0") { out.push(format!("{head}: {v}")) };
    let n = |n: Option<f64>| n.map(|n| n.to_string());
    told("Quality", n(quality));
    told("Sockets", Some(i.sockets.clone()));
    told("Item Level", n(level));
    told("LevelReq", n(asks));
    // Without it a timeless jewel converts nothing.
    told("Radius", i.radius.clone());
    out.extend(i.influences.iter().map(|n| format!("{n} Item")));
    fn marked<'a>(lines: &'a [String], kinds: &'a Option<Vec<&'static str>>, marks: &'a [&str]) -> impl Iterator<Item = String> + 'a {
        lines.iter().enumerate().flat_map(move |(i, line)| {
            let mark = kinds.as_ref().and_then(|k| k.get(i)).filter(|k| marks.contains(*k)).map(|k| format!("{{{k}}}")).unwrap_or_default();
            line.split('\n').map(move |part| format!("{mark}{part}"))
        })
    }
    // PoB counts lines, and one implicit can be two.
    let implicits: Vec<_> = marked(&i.implicits, &i.implicit_kinds, &["crafted"]).collect();
    out.push(format!("Implicits: {}", implicits.len()));
    out.extend(implicits);
    out.extend(marked(&i.mods, &i.mod_kinds, &["crafted", "fractured"]));
    out.extend([(i.corrupted, "Corrupted"), (i.mirrored, "Mirrored")].into_iter().filter(|x| x.0).map(|x| x.1.to_string()));
    out.join("\n")
}

/// `jewel_slots`: the game's own order of the sockets.
pub fn xml(r: &Read, jewel_slots: &[u64], now: i64) -> String {
    let mut items: Vec<String> = vec![];
    let mut add = |i: &Item| { items.push(format!("<Item id=\"{}\">\n{}\n</Item>", items.len() + 1, esc(&item_text(i)))); items.len() };
    let slots: String = r.gear.iter().map(|g| format!("<Slot name=\"{}\" itemId=\"{}\"/>", esc(&g.slot), add(&g.item))).collect();
    let sockets: String = r.jewels.iter().filter_map(|(x, i)| { let id = add(i); jewel_slots.get(*x).map(|n| format!("<Socket nodeId=\"{n}\" itemId=\"{id}\"/>")) }).collect();
    let skills: String = r.gems.iter().map(|g| {
        let gems: String = g.gems.iter().map(|x| format!("<Gem nameSpec=\"{}\" level=\"{}\" quality=\"{}\" enabled=\"true\"/>", esc(x.name.strip_suffix(" Support").unwrap_or(&x.name)), x.level.unwrap_or(1.), x.quality.unwrap_or(0.))).collect();
        format!("<Skill slot=\"{}\" enabled=\"true\" mainActiveSkill=\"1\">{gems}</Skill>", esc(&g.slot))
    }).collect();
    let masteries = r.masteries.iter().map(|(n, e)| format!("{{{n},{e}}}")).collect::<Vec<_>>().join(",");
    // Cluster jewels' passives by the site's ids: with clusterHashFormatVersion 2 PoB reads them as such.
    let nodes = r.nodes.iter().chain(&r.cluster_nodes).map(u64::to_string).collect::<Vec<_>>().join(",");
    let of = class(&r.class);
    let base = of.map_or(r.class.as_str(), |c| CLASSES[c]);
    let level = |or: &str| r.level.map_or(or.into(), |l| l.to_string());
    let at = |ms: i64, gap: &str| iso(ms)[..16].replace('T', gap);
    let notes = format!("{}, {} {}, as pathofexile.com showed it at {} (UTC). Woke PoE Trade writes this file again on each read: edits here don't last. Saved {}.", r.name, r.class, level(""), at(r.read_at as i64, " "), at(now, "T"));
    [
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>".into(),
        "<PathOfBuilding>".into(),
        format!("<Build level=\"{}\" targetVersion=\"3_0\" className=\"{}\" ascendClassName=\"{}\" mainSocketGroup=\"1\" viewMode=\"ITEMS\" characterLevelAutoMode=\"false\"/>", level("1"), esc(base), esc(if base == r.class { "None" } else { &r.class })),
        "<Tree activeSpec=\"1\">".into(),
        format!("<Spec title=\"{}\" treeVersion=\"latest\" classId=\"{}\" ascendClassId=\"{}\" clusterHashFormatVersion=\"2\" masteryEffects=\"{masteries}\" nodes=\"{nodes}\">", esc(&r.name), r.class_id.or(of.map(|c| IDS[c])).unwrap_or(0), r.ascend_class_id.unwrap_or(0)),
        format!("<Sockets>{sockets}</Sockets>"),
        "</Spec>".into(),
        "</Tree>".into(),
        format!("<Items activeItemSet=\"1\">{}<ItemSet id=\"1\" title=\"Worn\">{slots}</ItemSet></Items>", items.join("\n")),
        format!("<Skills activeSkillSet=\"1\"><SkillSet id=\"1\" title=\"Socketed\">{skills}</SkillSet></Skills>"),
        format!("<Notes>{}</Notes>", esc(&notes)),
        "</PathOfBuilding>".into(),
    ].join("\n")
}
