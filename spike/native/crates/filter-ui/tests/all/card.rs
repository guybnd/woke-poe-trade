//! The whole Alt+F card of each item, against today's (goldens/loot/card.golden.ts).
use crate::common::*;
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use woke_core::GameData;
use woke_filter_ui::altf;
use woke_filter_ui::card::says::{Key, View, says};
use woke_filter_ui::item_facts::item_facts;
use woke_filter_ui::price::{PriceUnit, Rates};
use woke_filter_ui::score_card;
use woke_loot::build_rules::BuildInput;
use woke_loot::compose::{self, Config, Input, Mods, Snapshot};
use woke_loot::currency::{Eff, shown_level};
use woke_loot::matcher::Matcher;
use woke_loot::{Str, doc, dust, id_mods, tables_gen::DEFAULT_SEED, tuning::*};

#[derive(Deserialize)]
struct In { config: Value, set: String, level: usize, build: Option<Build> }
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Build { build_name: Str, gems: Vec<Str>, link_colours: Vec<Str>, unique_bases: Vec<Str>, rare_bases: Vec<Str>, weapon_classes: Vec<Str> }
#[derive(Deserialize)]
struct Case { id: String, unit: PriceUnit, input: In, rows: Vec<Value> }

fn run(game: Game, name: &str) {
    let t = tables(game);
    let poe2 = game == Game::Poe2;
    let public = renderer().join("public");
    let data = GameData::load(&public, if poe2 { woke_core::Game::Poe2 } else { woke_core::Game::Poe1 }).unwrap();
    let affixes: id_mods::AffixTable = woke_loot::ranks::json(&public.join("data/affix-tiers.json")).unwrap();
    let dust = dust::Table::load(&public).unwrap();
    let (mut n, mut bad, mut old) = (0, BTreeMap::<&str, Vec<String>>::new(), None::<doc::Doc>);
    for c in golden::<Vec<Case>>(&format!("card-{name}")) {
        let mut raw = c.input.config;
        raw["neversink"] = json!({ "level": c.input.level });
        let cfg = Config::read(&raw, game).own(game);
        let priced = c.input.set != "none";
        let set = if priced { prices::live() } else { prices::none() };
        let divine = priced.then(|| if poe2 { prices::divine2() } else { 174. });
        let snap = if poe2 { Snapshot { divine, two: set.two, ..Snapshot::default() } } else { Snapshot { divine, items: set.items, clusters: set.clusters, ..Snapshot::default() } };
        let build = c.input.build.map(|b| BuildInput { build_name: b.build_name, gems: b.gems, link_colours: b.link_colours, unique_bases: b.unique_bases, rare_bases: b.rare_bases, weapon_classes: b.weapon_classes });
        let b = compose::build(&t, &cfg, &Input { prices: Some(&snap), build: build.as_ref(), mods: Some(Mods { table: &affixes, seed: None }), hold: None, start: None, dust: Some(&dust) });
        let cur = &cfg.presets.currency;
        let level = shown_level(cur.mult, cfg.level);
        let rates = Rates { poe2, divine, exalt: poe2.then(|| snap.two.item.get("Exalted Orb").copied()).flatten(), pick: c.unit };
        let cx = t.ctx(cur.tuning_id());
        let before = old.take();
        let then = before.as_ref().map(|o| Matcher::new(game, o));
        for w in &c.rows {
            let text = w["text"].as_str().unwrap();
            let parsed = woke_core::parse(&data, text).ok();
            let mut f = item_facts(&cx, text, parsed.as_ref());
            f.area_level = w["area"].as_f64();
            let x = altf::find(&b, &f, cur.on);
            let mods = if poe2 { vec![] } else { id_mods::counted(&affixes, f.item_class.as_deref().unwrap_or_default(), &f.explicit_mod_names, DEFAULT_SEED) };
            let score = if x.scored() { score_card::score(&cx, &cfg.presets.weights, level, &f, x.rule.as_ref().unwrap(), &mods) } else { None };
            let s = says(&View { cx, eff: Eff::new(cx, cur, &cur.items, cfg.level, None), cfg: &cfg, rates }, &f, &x, score.as_ref());
            let key = |k: &Key| json!([k.label, k.title, k.on, i32::from(k.act.is_some())]);
            let got = json!({
                "name": s.name, "verdict": s.verdict, "why": s.why, "price": s.price, "keys": s.keys.iter().map(key).collect::<Vec<_>>(), "hide": key(&s.hide), "auto": [s.auto.label, s.auto.title, s.auto.on],
                "go": x.rule.as_ref().filter(|r| r.goes()).map(|r| &r.place), "own": s.look.is_some(), "maybe": (!x.maybe.is_empty()).then(|| x.maybe_label()),
                "older": then.as_ref().and_then(|o| altf::in_older(&b, o, &f, x.row.as_ref())),
            });
            n += 1;
            for (k, v) in got.as_object().unwrap() {
                // Not asked where the settings before these aren't in the file. Names have the game's capitals now, also inside a sentence.
                if v.to_string().to_lowercase() != w[k].to_string().to_lowercase() && w.get(k).is_some() {
                    let k = ["name", "verdict", "why", "price", "keys", "hide", "auto", "go", "own", "maybe", "older"].into_iter().find(|x| x == k).unwrap();
                    bad.entry(k).or_default().push(format!("{} · {} · area {} · {}\n  got  {v}\n  want {}", c.id, text.replace('\n', " | "), w["area"], w["tier"], w[k]));
                }
            }
        }
        // As the game reads it back from the file.
        old = Some(doc::parse(&doc::serialize(&b.doc, &[])));
    }
    let show = |l: &Vec<String>| l.iter().step_by((l.len() / 10).max(1)).take(10).cloned().collect::<Vec<_>>().join("\n");
    assert!(bad.is_empty(), "{name}, of {n} cards:\n{}", bad.iter().map(|(k, l)| format!("==== {k}: {} differ\n{}\n", l.len(), show(l))).collect::<String>());
    assert!(n > 400, "only {n}");
}
#[test]
fn poe1() { run(Game::Poe1, "poe1") }
#[test]
fn poe2() { run(Game::Poe2, "poe2") }
