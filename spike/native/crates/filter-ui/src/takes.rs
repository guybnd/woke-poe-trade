//! Which rule takes an item the page names, and whether it shows: what
//! Ctrl + Space says of it in PoE 2 (poe2/search.ts).
use crate::altf::{Source, find, step_name};
use serde_json::{Map, Value, json};
use woke_loot::Str;
use woke_loot::compose::Built;
use woke_loot::matcher::Facts;
use woke_loot::names::rule_label;

fn facts(v: &Value, area: f64) -> Facts {
    let text = |k: &str| v[k].as_str().map(Str::from);
    Facts {
        name: text("name").unwrap_or_default(), base_type: text("baseType"), item_class: text("itemClass"), rarity: text("rarity"),
        stack_size: v["stackSize"].as_f64(), gem_level: v["gemLevel"].as_f64(), item_level: v["itemLevel"].as_f64(), waystone_tier: v["waystoneTier"].as_f64(), socket_count: v["socketCount"].as_f64(),
        identified: v["identified"].as_bool(), corrupted: v["corrupted"].as_bool(), area_level: Some(area), ..Facts::default()
    }
}
/// `asked`: the items' facts by the page's own keys. `prices`: the Loot tab's steps are on.
pub fn takes(b: &Built, asked: &Value, area: f64, prices: bool) -> Value {
    let one = |v: &Value| {
        let f = facts(v, area);
        let x = find(b, &f, prices);
        let place = match (&x.rule, &x.row) {
            // The safety net's own word, not the rule it overrides.
            _ if x.source == Source::Net => b.matcher().find(&f).rule.map_or(String::new(), |r| rule_label(b.game, &r.kind, &r.tier)),
            // A step with no item of the Loot tab to name it by.
            (Some(r), None) if let Some(step) = step_name(&r.kind, &r.tier) => format!("Loot › {step}"),
            (Some(r), _) => r.place.clone(),
            (None, _) => rule_label(b.game, "", ""),
        };
        json!({ "shown": !x.hidden, "where": place })
    };
    Value::Object(asked.as_object().into_iter().flatten().map(|(k, v)| (k.clone(), one(v))).collect::<Map<_, _>>())
}
