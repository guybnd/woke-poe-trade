//! Against what today's app makes of pasted item text (goldens/pasted.ts).
use serde_json::Value;
use std::io::BufRead;
use std::path::Path;
use woke_core::{Game, GameData};
use woke_pob::pasted::item_text;

fn as_today(game: Game, file: &str) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let data = GameData::load(&root.join("../../renderer/public"), game).unwrap();
    let (mut n, mut other, mut wrong) = (0, 0, vec![]);
    for line in std::io::BufReader::new(flate2::read::GzDecoder::new(std::fs::File::open(root.join("goldens").join(file)).unwrap())).lines() {
        let [text, want]: [Value; 2] = serde_json::from_str(&line.unwrap()).unwrap();
        let text = text.as_str().unwrap();
        let want = if want == 0 { Some(text) } else { want.as_str() };
        let got = item_text(&data, text);
        (n, other) = (n + 1, other + usize::from(want != Some(text)));
        if got.as_deref() != want { wrong.push(format!("{text}\n== ours ==\n{}\n== today ==\n{}", got.unwrap_or("none".into()), want.unwrap_or("none"))) }
    }
    assert!(n > 500 && other > 300, "{n} texts, {other} changed");
    assert!(wrong.is_empty(), "{} of {n} differ, the first:\n{}", wrong.len(), wrong[0]);
}
#[test]
fn as_today_poe1() { as_today(Game::Poe1, "pasted-poe1.ndjson.gz") }
#[test]
fn as_today_poe2() { as_today(Game::Poe2, "pasted-poe2.ndjson.gz") }
