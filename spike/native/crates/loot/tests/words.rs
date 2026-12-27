//! What each rule is called and why it shows or hides an item, as today's app says it.
mod common;
use common::golden;
use serde::Deserialize;
use woke_loot::doc::Cond;
use woke_loot::names::rule_label;
use woke_loot::rule_names::{LootHere, Plain, REST, chancing_why, kept_unique_why, key_word, plain_flask_why, rest_why, rule_note};
use woke_loot::tuning::Game;

#[derive(Deserialize)]
struct Rule {
    #[serde(rename = "type")]
    kind: Option<String>,
    tier: Option<String>,
    comment: String,
    conds: Vec<Cond>,
    label: String,
    rest: Vec<Option<String>>,
    kept: Option<String>,
    flask: Option<String>,
    chancing: Vec<String>,
    note: String,
}
#[derive(Deserialize)]
struct Words {
    rules: Vec<Rule>,
    keys: Vec<(String, String)>,
}
fn run(game: Game, name: &str) {
    let w: Words = golden(name);
    let on = LootHere::On;
    let plain = [
        Plain { visible: true, loot: on, gear: true, newest_flasks: false, in_maps: false },
        Plain { visible: false, loot: on, gear: true, newest_flasks: true, in_maps: true },
        Plain { visible: true, loot: LootHere::Off, gear: false, newest_flasks: false, in_maps: false },
        Plain { visible: true, loot: LootHere::Later, gear: false, newest_flasks: false, in_maps: false },
    ];
    assert!(w.rules.len() > 100, "only {}", w.rules.len());
    for r in &w.rules {
        let (kind, tier) = (r.kind.as_deref().unwrap_or(""), r.tier.as_deref().unwrap_or(""));
        assert_eq!(rule_label(game, kind, tier), r.label, "{kind} {tier}");
        if kind == REST {
            assert_eq!(plain.map(|p| rest_why(game, tier, &r.conds, p)).to_vec(), r.rest, "{tier}");
        }
        if let Some(k) = &r.kept {
            assert_eq!(kept_unique_why(game, tier), *k);
        }
        assert_eq!(plain_flask_why(&r.comment), r.flask, "{}", r.comment);
        if let [worth, added] = &r.chancing[..] {
            assert_eq!([&chancing_why(&r.comment, false), &chancing_why(&r.comment, true)], [worth, added]);
        }
        assert_eq!(rule_note(&r.comment), r.note, "{}", r.comment);
    }
    for (k, word) in &w.keys {
        assert_eq!(key_word(k), *word);
    }
}
#[test]
fn poe1() {
    run(Game::Poe1, "words-poe1");
}
#[test]
fn poe2() {
    run(Game::Poe2, "words-poe2");
}
