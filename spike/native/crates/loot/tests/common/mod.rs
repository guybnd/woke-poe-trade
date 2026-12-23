#![allow(dead_code)]
pub mod prices;
use serde::Deserialize;
use std::io::Read;
use std::path::PathBuf;
use woke_loot::{GameTables, tuning::Game};

pub fn native() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}
pub fn renderer() -> PathBuf {
    native().join("../../renderer")
}
pub fn tables(game: Game) -> GameTables {
    GameTables::load(&renderer(), game).unwrap()
}
pub fn golden<T: serde::de::DeserializeOwned>(name: &str) -> T {
    let dir = native().join("goldens/loot");
    let mut text = String::new();
    if let Ok(f) = std::fs::File::open(dir.join(format!("{name}.json.br"))) {
        brotli_decompressor::Decompressor::new(f, 1 << 16).read_to_string(&mut text).unwrap();
    } else {
        let f = std::fs::File::open(dir.join(format!("{name}.json.gz"))).unwrap_or_else(|e| panic!("{name}: {e}"));
        flate2::read::GzDecoder::new(f).read_to_string(&mut text).unwrap();
    }
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{name}: {e}"))
}

#[derive(Deserialize)]
struct Texts {
    lines: Vec<String>,
    cases: Vec<Case>,
}
#[derive(Deserialize)]
struct Case {
    id: String,
    #[serde(default)]
    input: serde_json::Value,
    runs: Vec<usize>,
}
pub struct Text {
    pub id: String,
    pub input: serde_json::Value,
    pub text: String,
}
/// One file at a time: a golden's texts are hundreds of MB together.
pub fn each(name: &str) -> impl Iterator<Item = Text> {
    let Texts { lines, cases } = golden(name);
    cases.into_iter().map(move |c| {
        let text = c.runs.chunks(2).flat_map(|r| lines[r[0]..r[0] + r[1]].iter().map(String::as_str)).collect::<Vec<_>>().join("\n");
        Text { id: c.id, input: c.input, text }
    })
}
pub fn texts(name: &str) -> Vec<Text> {
    each(name).collect()
}

/// None when equal; else the first rule that differs, both sides, with the rule before it.
pub fn diff(got: &str, want: &str) -> Option<String> {
    if got == want {
        return None;
    }
    let (g, w): (Vec<_>, Vec<_>) = (got.split('\n').collect(), want.split('\n').collect());
    let at = g.iter().zip(&w).position(|(a, b)| a != b).unwrap_or(g.len().min(w.len()));
    let start = |v: &[&str]| (0..at.min(v.len())).rev().filter(|i| !v[*i].starts_with(['\t', '#'])).nth(1).unwrap_or(0);
    let show = |v: &[&str]| {
        let from = start(v).max(at.saturating_sub(24));
        v[from.min(v.len())..(at + 12).min(v.len())].iter().enumerate().map(|(i, l)| format!("{} {:.260}\n", if from + i == at { ">>" } else { "  " }, l)).collect::<String>()
    };
    // The rest in short, when the files are the same length.
    let more: Vec<usize> = if g.len() == w.len() { (at + 1..g.len()).filter(|i| g[*i] != w[*i]).collect() } else { vec![] };
    let rest: String = more.iter().take(12).map(|i| format!("line {}\n  got {:.200}\n want {:.200}\n", i + 1, g[*i], w[*i])).collect();
    Some(format!("first difference at line {} (got {} lines, want {})\n--- got\n{}--- want\n{}{} more lines differ\n{rest}", at + 1, g.len(), w.len(), show(&g), show(&w), more.len()))
}

/// Compares every case; fails after listing how many differ and the first of them.
#[track_caller]
pub fn check(name: &str, results: impl IntoIterator<Item = (String, String, String)>) {
    let mut bad: Vec<(String, String)> = Vec::new();
    let mut n = 0;
    for (id, got, want) in results {
        n += 1;
        if let Some(d) = diff(&got, &want) {
            bad.push((id, d));
        }
    }
    if !bad.is_empty() {
        let ids: Vec<&str> = bad.iter().map(|b| b.0.as_str()).collect();
        panic!("{name}: {} of {n} differ: {}\n{}: {}", bad.len(), ids.join(", "), bad[0].0, bad[0].1);
    }
}
