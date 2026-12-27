//! Each Viscera as another of its versions, as today's app writes it (goldens/net/net-viscera-poe1.golden.ts). PoE 1 only.
use flate2::read::GzDecoder;
use serde::Deserialize;
use std::path::{Path, PathBuf};
use woke_core::{Game, GameData};
use woke_net::prices::special::{VisceraTable, other_tier_text};

fn root() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().find(|p| p.join("testing/fixtures").is_dir()).unwrap().into() }

#[derive(Deserialize)]
struct Case { name: String, others: Vec<Other> }
#[derive(Deserialize)]
struct Other { raw: String, from: usize, to: usize, out: Option<String> }

#[test]
fn another_version_starts_at_its_weakest_rolls() {
    let public = root().join("renderer/public");
    let (data, table) = (GameData::load(&public, Game::Poe1).unwrap(), VisceraTable::read(&public).unwrap());
    let file = std::fs::File::open(root().join("spike/native/goldens/net/net-viscera-poe1.json.gz")).unwrap();
    let cases: Vec<Case> = serde_json::from_reader(GzDecoder::new(file)).unwrap();
    let (mut seen, mut wrong) = (0, vec![]);
    for c in cases.iter().step_by(8) {
        let v = table.get(&c.name).unwrap();
        for o in &c.others {
            seen += 1;
            let got = other_tier_text(&data, v, &o.raw, o.from, o.to);
            if got != o.out { wrong.push(format!("{} {} to {}\nwant {:?}\ngot  {:?}", c.name, o.from, o.to, o.out, got)) }
        }
    }
    assert!(seen > 200 && wrong.is_empty(), "{} of {seen} wrong\n{}", wrong.len(), wrong.iter().take(12).cloned().collect::<Vec<_>>().join("\n"));
}
