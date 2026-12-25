//! What the card says of a build, against today's (goldens/campaign/build.golden.ts).
use serde_json::{Value, json};
use std::path::Path;
use std::sync::Arc;
use woke_campaign::build::plan;
use woke_pob::gems::ways_to;
use woke_pob::in_use::{Live, Progress};

fn read(name: &str) -> Value {
    let file = std::fs::File::open(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../goldens").join(name)).unwrap();
    serde_json::from_reader(flate2::read::GzDecoder::new(file)).unwrap()
}
#[test]
fn as_today() {
    let (all, builds) = (read("campaign/build.json.gz"), read("loot/build-poe1.json.gz"));
    let (mut wrong, cases) = (vec![], all["cases"].as_array().unwrap());
    let mut seen = [0; 4];
    for (i, c) in cases.iter().enumerate() {
        let now = Progress { level: c["level"].as_i64(), act: c["act"].as_i64(), skill_set: c["pick"].as_str().map(Into::into), ..Progress::default() };
        let live = c["have"].as_i64().map(|have| Live { have, points: Arc::new(|ids: &[u64]| ids.iter().filter(|x| **x < 40000).count() as i64) });
        let got: Vec<String> = serde_json::from_value(c["got"].clone()).unwrap();
        let p = plan(builds["xmls"][c["x"].as_u64().unwrap() as usize].as_str().unwrap(), &now, live.as_ref(), c["who"].as_str().unwrap(), &got, c["town"] == true);
        for (n, has) in seen.iter_mut().zip([!p.buys.is_empty(), p.next.is_some(), !p.rewards.is_empty(), p.links.len() == 2]) { *n += has as usize }
        let ours = json!({
            "tree": p.tree, "set": p.set, "next": p.next.map(|n| (n.name, n.level, n.from)),
            "buys": p.buys.into_iter().map(|b| (b.name, b.level, b.npc, b.quest, b.act)).collect::<Vec<_>>(),
            "rewards": p.rewards.into_iter().map(|r| (r.quest, r.npc, r.gems)).collect::<Vec<_>>(),
            "links": p.links.into_iter().map(|l| (l.colours.into_iter().collect::<String>(), l.gems)).collect::<Vec<_>>(),
        });
        for (k, v) in ours.as_object().unwrap() { if *v != c[k] { wrong.push(format!("{i} {k}: act {} level {} town {} who {}\n  ours  {v}\n  today {}", c["act"], c["level"], c["town"], c["who"], c[k])) } }
    }
    assert!(wrong.is_empty(), "{} of {} differ\n{}", wrong.len(), cases.len(), wrong[..wrong.len().min(6)].join("\n"));
    assert!(cases.len() > 3000 && seen.iter().all(|n| *n > 200), "{seen:?}");
    for w in all["where"].as_array().unwrap() { assert_eq!(ways_to(w[0].as_str().unwrap(), w[1].as_str().unwrap()).join("\n"), w[2].as_str().unwrap(), "{w}") }
}
