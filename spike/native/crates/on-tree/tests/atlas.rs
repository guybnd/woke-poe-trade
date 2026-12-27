//! An atlas strategy on the atlas tree against today's page (goldens/builds/overlay.golden.ts).
use serde_json::{Value, json};
use std::path::Path;
use std::sync::Arc;
use woke_on_tree::plan::*;

mod like;
use like::*;

#[test]
fn an_atlas_strategy_is_drawn_as_today() {
    let file = std::fs::File::open(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../goldens/builds/overlay-atlas.json.gz")).unwrap();
    let g: Value = serde_json::from_reader(flate2::read::GzDecoder::new(file)).unwrap();
    let n = |v: &Value| v.as_f64().unwrap();
    let id = |v: &Value| v.as_u64().unwrap();
    let dots = g["nodes"].as_array().unwrap().iter().map(|d| {
        let kind = match d[3].as_str().unwrap() { "small" => Kind::Small, "notable" => Kind::Notable, "key" => Kind::Key, "jewel" => Kind::Jewel, "mastery" => Kind::Mastery, "start" => Kind::Start, "wormhole" => Kind::Wormhole, o => panic!("{o}") };
        (id(&d[0]), Dot { id: id(&d[0]), x: n(&d[1]), y: n(&d[2]), kind, named: true, out: d[4].as_array().unwrap().iter().map(id).collect(), group: d[5].as_u64().unwrap_or(u64::MAX) as usize, radius: n(&d[6]), angle: n(&d[7]) })
    }).collect();
    let tree = Arc::new(Tree { dots, groups: g["groups"].as_array().unwrap().iter().map(|g| (n(&g[0]), n(&g[1]))).collect() });
    same("points", &sorted_points(&tree.points()), &sorted_points(&g["points"]));
    for (i, c) in g["cases"].as_array().unwrap().iter().enumerate() {
        let inks = Inks { of: c["inks"].as_array().unwrap().iter().filter_map(|k| Some((id(&k[0]), k[1].as_str()?.to_string()))).collect(), none: g["none"].as_str().unwrap().into() };
        let plan = Arc::new(Plan { name: String::new(), tree: tree.clone(), stages: vec![Stage { title: "Harvest".into(), ids: c["ids"].as_array().unwrap().iter().map(id).collect(), under: vec![("Harvest".into(), "#e0605a".into())], ..Stage::default() }], refunds: true, start: Some(id(&g["start"])), inks: Some(inks) });
        let course = Course::new(&plan, 0);
        same(&format!("{i} probes"), &probes(&course.lines(), &course.probes()), &c["probes"]);
        assert_eq!(course.off(), c["off"], "{i}");
        for look in c["looks"].as_array().unwrap() {
            let f = course.found(&lit(&course.lines(), look, 0), &lit(&course.off_lines(), look, 2));
            let what = format!("{i} {}", look["lit"]);
            assert_eq!((json!(f.left), json!(f.to_refund())), (look["left"].clone(), look["refund"].clone()), "{what}");
            let m = course.marks(&f, json!({ "zoom": 1 }));
            same(&what, &strokes(&m), &look["strokes"]);
            let count = m["note"]["line"].as_array().unwrap().iter().map(|w| w["text"].as_str().unwrap()).collect::<String>();
            let refund = if f.to_refund().is_empty() { String::new() } else { format!(" · {} to refund", f.to_refund().len()) };
            assert_eq!(count, format!("{}{refund} · Harvest", if f.left > 0 { format!("{} to take", f.left) } else { "Strategy done".into() }));
        }
    }
}
