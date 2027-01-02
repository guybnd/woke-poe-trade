//! What a build means for its window, against today's (goldens/builds/model.golden.ts).
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use woke_pob::gems::{Gems2, by_quest, by_uncut, ways_to};
use woke_pob::in_use::{Live, Progress, Reader};
use woke_pob::model::*;
use woke_pob::parse::{Group, Stats, details};

fn root() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../../goldens") }
fn read(name: &str) -> Value { serde_json::from_reader(flate2::read::GzDecoder::new(std::fs::File::open(root().join(name)).unwrap())).unwrap() }

fn game(poe2: bool) {
    let tag = if poe2 { "poe2" } else { "poe1" };
    let (all, builds) = (read(&format!("builds/model-{tag}.json.gz")), read(&format!("loot/build-{tag}.json.gz")));
    let gems = if poe2 { Gems2::read(&root().join("../../../renderer/public")).unwrap() } else { Gems2::default() };
    let (mut wrong, cases) = (vec![], all["cases"].as_array().unwrap());
    for (i, c) in cases.iter().enumerate() {
        let text = |v: &Value| v.as_str().map(str::to_string);
        let now = Progress { level: c["level"].as_i64(), act: c["act"].as_i64(), skill_set: text(&c["pick"]["skillSet"]), item_set: text(&c["pick"]["itemSet"]), quest_points: c["quests"].as_i64() };
        let live = c["have"].as_i64().map(|have| Live { have, points: Arc::new(|ids: &[u64]| ids.iter().filter(|x| **x < 40000).count() as i64) });
        let d = details(builds["xmls"][c["x"].as_u64().unwrap() as usize].as_str().unwrap());
        let r = Reader { poe2, now: &now, live: live.as_ref() };
        let l = r.loadout(&d);
        let name = |g: &Group| format!("{}|{}|{}", g.slot, g.label, g.gems.len());
        let row = |w: &Row| json!([w.slot, slot_label(w.slot), w.item.map(|i| i.label()), w.groups.iter().map(|g| name(g)).collect::<Vec<_>>()]);
        let empty = vec![];
        let groups = l.skills.as_ref().map_or(&empty, |s| &*s.item.groups);
        let lay = layout(l.gear.as_ref().map_or(&[][..], |g| &g.item.slots), groups);
        let next_skills = l.skills.as_ref().and_then(|s| r.next(&d.skill_sets, s.item));
        let next_gear = l.gear.as_ref().and_then(|s| r.next(&d.item_sets, s.item));
        let list = wanted(&d, &l);
        let mut ours = json!({
            "sets": [l.skills.as_ref().map(|s| (&s.item.title, s.by_stage, s.later.iter().map(|s| &s.title).collect::<Vec<_>>())), l.gear.as_ref().map(|s| (&s.item.title, s.by_stage, s.later.iter().map(|s| &s.title).collect::<Vec<_>>())), l.tree.map(|t| &t.title)],
            "next": [l.tree.and_then(|t| r.after(&d.trees, t, &[])).map(|t| &t.title), next_skills.map(|s| &s.title), next_gear.map(|s| &s.title)],
            "gems": next_skills.map(|n| { let (add, drop) = gem_change(l.skills.as_ref().unwrap().item, n); json!({ "add": add, "drop": drop }) }),
            "gear": next_gear.map(|n| gear_change(l.gear.as_ref().unwrap().item, n).into_iter().map(|(s, i)| (s, i.map(|i| i.name.clone()))).collect::<Vec<_>>()),
            "links": all_links(groups).into_iter().map(|g| (name(g), chain(g).into_iter().map(|x| &x.name).collect::<Vec<_>>())).collect::<Vec<_>>(),
            "layout": [json!(lay.main.as_ref().map(row)), json!(lay.linked.iter().map(row).collect::<Vec<_>>()), json!(lay.plain.iter().map(row).collect::<Vec<_>>()), json!(lay.loose.iter().map(|g| name(g)).collect::<Vec<_>>())],
            "list": if poe2 { json!(by_uncut(&list, &gems).into_iter().map(|c| (c.title, c.gems)).collect::<Vec<_>>()) } else {
                json!(by_quest(&list, c["who"].as_str().filter(|w| *w != "Nobody").unwrap_or("")).into_iter().flat_map(|q| { let at = q.at; q.gems.into_iter().map(move |g| json!([at.as_ref().map(|a| a.0), at.as_ref().map(|a| &a.1), g.name, g.level, g.npc])) }).collect::<Vec<_>>())
            },
        });
        if c.get("line").is_some() {
            ours["line"] = stat_line(&d.summary.stats).into();
            ours["cells"] = stat_cells(&d.summary.stats).into_iter().map(|c| match c { Cell::Number(k, v) => json!([k, v]), Cell::Resists(r) => json!(["Resists", r.map(|n| n.to_string()).join(" / ")]) }).collect();
        }
        for (k, v) in ours.as_object().unwrap() { if *v != c[k] { wrong.push(format!("{i} {k}\n  ours  {v}\n  today {}", c[k])) } }
    }
    assert!(wrong.is_empty(), "{} of {} differ\n{}", wrong.len(), cases.len(), wrong[..wrong.len().min(6)].join("\n"));
    for n in all["numbers"].as_array().unwrap() { assert_eq!(stat_line(&Stats(vec![("TotalEHP", n[0].as_f64().unwrap())])), n[1].as_str().unwrap(), "{n}") }
    for n in all["notes"].as_array().unwrap() { assert_eq!(json!(note_runs(n[0].as_str().unwrap()).into_iter().map(|(t, c)| (t, c.map(|c| format!("#{c:06x}")))).collect::<Vec<_>>()).to_string(), n[1].to_string().replace("#FF0000", "#ff0000"), "{n}") }
    for t in all["tips"].as_array().unwrap() {
        let name = t[0].as_str().unwrap();
        if poe2 { assert_eq!((gems.uncut(name).unwrap().line(), gems.colour(name).to_string()), (t[1].as_str().unwrap().into(), t[2].as_str().unwrap().into()), "{t}") }
        else { assert_eq!(ways_to(name, "Witch").join("\n"), t[1].as_str().unwrap(), "{t}") }
    }
}
#[test]
fn as_today_poe1() { game(false) }
#[test]
fn as_today_poe2() { game(true) }

/// Path of Building marks a desecrated mod; one that is fractured too counts as fractured, whichever mark comes first.
#[test]
fn a_desecrated_mod_keeps_its_mark() {
    let item = woke_pob::item::read("Rarity: RARE\nAgony Knuckle\nLazuli Ring\nImplicits: 0\n{desecrated}+13% to Cold and Chaos Resistances\n{desecrated}{fractured}+20 to Strength\n{fractured}{desecrated}+20 to Dexterity\n+30 to maximum Life", &[]);
    assert_eq!(item.mod_kinds.unwrap(), ["desecrated", "fractured", "fractured", ""]);
}
