//! Against what today's app reads from the same settings (goldens/choices).
use serde_json::{Value, json};
use std::io::Read;
use woke_choices::{Choices, Seller, keep_league, keep_unit, league, unit};
use woke_net::trade::leagues::{Leagues, poe1_listed, poe2_listed};
use woke_price::filters::{Collapse, magic_base::MagicBase};

fn lines(kind: &str) -> Vec<Value> {
    let mut text = String::new();
    let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../../goldens/choices/choices.ndjson.gz");
    flate2::read::GzDecoder::new(std::fs::File::open(file).unwrap()).read_to_string(&mut text).unwrap();
    let all: Vec<&str> = text.lines().filter(|l| l.starts_with(&format!("{{\"kind\":\"{kind}\""))).collect();
    let distinct = all.iter().collect::<std::collections::HashSet<_>>().len();
    println!("{kind}: {} cases, {distinct} distinct", all.len());
    assert_eq!(distinct, all.len());
    all.into_iter().map(|l| serde_json::from_str(l).unwrap()).collect()
}

#[test]
fn choices() {
    let all = lines("choices");
    assert_eq!(all.len(), 800);
    for l in all {
        let c = Choices::read(&l["config"], l["poe2"] == true);
        let last = l["last"].get(0).map(|v| v.as_str().map(String::from));
        let o = c.options("A league", last);
        let want = &l["want"];
        // Groups count in "group" only.
        let magic = match want["magic"]["mode"].as_str().unwrap() {
            "group" => MagicBase::Groups(serde_json::from_value(want["magic"]["groups"].clone()).unwrap()),
            "always" => MagicBase::Always,
            _ => MagicBase::Never,
        };
        assert_eq!(o.magic_base, magic, "{want}");
        assert_eq!(o.search_stat_range, want["searchStatRange"].as_f64().unwrap());
        assert_eq!(c.latency, want["latency"].as_f64().unwrap());
        let picks: std::collections::BTreeMap<_, _> = ["ex", "chaos", "div"].map(|u| {
            let (mut to, u2) = (l["config"].clone(), serde_json::from_value(json!(u)).unwrap());
            let changed = keep_unit(&mut to, l["poe2"] == true, u2);
            assert_eq!(changed, to != l["config"]);
            (u, json!(unit(&to, l["poe2"] == true)))
        }).into_iter().collect();
        let got = json!({
            "league": o.league, "merchantOnly": o.merchant_only, "currency": o.currency, "activateStockFilter": o.activate_stock_filter,
            "collapseListings": if o.collapse_listings == Collapse::Api { "api" } else { "app" }, "autoTick": o.rare_auto_tick,
            "auto": c.auto_search, "locked": c.auto_search_locked, "ninjaFirst": c.ninja_first, "card": c.ninja_card, "account": c.account,
            "unit": unit(&l["config"], l["poe2"] == true),
            "picks": picks,
            "seller": match c.seller { Seller::No => "no", Seller::Account => "account", Seller::Character => "character" },
        });
        for (k, v) in got.as_object().unwrap() { assert_eq!(*v, want[k], "{k} of {want}") }
        for k in want.as_object().unwrap().keys() {
            assert!(got.get(k).is_some() || ["magic", "searchStatRange", "latency"].contains(&k.as_str()), "{k} is not compared");
        }
    }
}

/// Every launch played again, the settings compared after each step.
#[test]
fn leagues() {
    let all = lines("league");
    assert_eq!(all.len(), 60);
    let none = |v: &Value, k: &str| v.get(k).cloned().unwrap_or(Value::Null);
    for l in all {
        let poe2 = l["poe2"] == true;
        let mut settings = l["config"].clone();
        let mut state = Leagues::new(poe2, league(&settings, poe2));
        for (n, s) in l["steps"].as_array().unwrap().iter().enumerate() {
            match s["what"].as_str().unwrap() {
                "list" => {
                    let list = if poe2 { poe2_listed(&s["answer"]) } else { poe1_listed(&s["answer"]) };
                    // As `Client::leagues` hands it on.
                    state.loaded(if list.is_empty() { Err("empty".into()) } else { Ok(list) }, 0., 0.);
                }
                "fail" => { state.loaded(Err("no".into()), 0., 0.); }
                "pick" => state.saved.league_id = s["pick"].as_str().map(Into::into),
                "take" => state.settle_offer(true),
                "stay" => state.settle_offer(false),
                x => panic!("{x}"),
            }
            let before = settings.clone();
            let changed = keep_league(&mut settings, poe2, &state.saved);
            assert_eq!(changed, before != settings);
            assert_eq!(league(&settings, poe2), state.saved, "reads back");
            let want = &s["config"];
            assert_eq!(state.offer.as_deref(), s["offer"].as_str(), "step {n}");
            assert_eq!(state.selected(), s["selected"].as_str(), "step {n}");
            assert_eq!(none(&settings, "leagueId"), none(want, "leagueId"), "step {n}");
            for k in ["leagues", "poe2"] { assert_eq!(none(&settings["woke"], k), none(&want["woke"], k), "{k}, step {n}") }
            // Nothing else moved.
            let rest = |v: &Value| { let mut v = v.clone(); v.as_object_mut().unwrap().remove("leagueId"); let w = v["woke"].as_object_mut().unwrap(); w.remove("leagues"); w.remove("poe2"); v };
            assert_eq!(rest(&settings), rest(&l["config"]));
        }
    }
}
