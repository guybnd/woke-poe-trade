//! Presets written the way the goldens write today's: TypeScript's names, and
//! nothing for undefined, null, false, an empty box or an empty list.
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;
use woke_core::parser::modifiers::StatSource;
use woke_price::*;

/// Numbers JSON can't hold are saved as JavaScript's text for them.
fn n(v: f64) -> Value {
    if v.is_nan() { json!("NaN") } else if v.is_infinite() { json!(if v > 0. { "Infinity" } else { "-Infinity" }) } else { json!(v) }
}
fn on(v: Option<f64>) -> Value { v.map_or(Value::Null, n) }

pub fn plain(v: Value) -> Value {
    match v {
        Value::Bool(false) => Value::Null,
        Value::Array(a) if a.is_empty() => Value::Null,
        Value::Array(a) => a.into_iter().map(plain).collect(),
        Value::Object(o) => Value::Object(o.into_iter().map(|(k, v)| (k, plain(v))).filter(|(_, v)| !v.is_null()).collect()),
        v => v,
    }
}

fn numeric(f: &Option<FilterNumeric>) -> Value {
    f.map_or(Value::Null, |f| json!({ "value": n(f.value), "max": on(f.max), "disabled": f.disabled, "suggested": f.suggested }))
}
fn switch(s: &Option<Switch>) -> Value { s.map_or(Value::Null, |s| json!({ "disabled": s.disabled, "hidden": s.hidden })) }

fn search(s: &SearchFilter) -> Map<String, Value> {
    let sub = s.sub.as_ref().map(|sub| {
        let mut o = search(&sub.search);
        o.insert("disabled".into(), sub.disabled.into());
        o
    });
    let v = json!({
        "name": s.name, "nameTrade": s.name_trade, "baseType": s.base_type, "baseTypeTrade": s.base_type_trade,
        "discriminatorTrade": s.discriminator_trade, "category": s.category.as_ref().map(|c| c.as_str()),
        "categoryTrade": s.category_trade, "sub": sub,
    });
    match v { Value::Object(o) => o, _ => Map::new() }
}

pub fn filters(f: &ItemFilters) -> Value {
    let relaxed = f.search_relaxed.as_ref().map(|r| {
        let mut o = search(&r.search);
        o.insert("disabled".into(), r.disabled.into());
        o.insert("magicGroup".into(), json!(r.magic_group));
        o
    });
    let blighted = |b| match b { MapBlighted::Blighted => json!("Blighted"), MapBlighted::BlightRavaged => json!("Blight-ravaged"), MapBlighted::No => json!(false) };
    let mods: Vec<Value> = f.added_mods.iter().map(|m| json!({ "statRef": m.stat_ref })).collect();
    plain(json!({
        "searchExact": search(&f.search_exact), "searchRelaxed": relaxed,
        "rarity": f.rarity.as_ref().map(|r| json!({ "value": r.value, "disabled": r.disabled })),
        "linkedSockets": numeric(&f.linked_sockets), "whiteSockets": numeric(&f.white_sockets),
        "socketColours": f.socket_colours.map(|[r, g, b]| json!({ "r": numeric(&Some(r)), "g": numeric(&Some(g)), "b": numeric(&Some(b)) })),
        "notCatalysed": switch(&f.not_catalysed),
        "corrupted": f.corrupted.map(|c| json!({ "twice": c.twice, "search": match c.search {
            CorruptedSearch::Any => "any", CorruptedSearch::Corrupted => "corrupted", CorruptedSearch::NotCorrupted => "not-corrupted" } })),
        "fractured": f.fractured.map(|v| json!({ "value": v })),
        "imbuedGem": f.imbued_gem.then(|| json!({ "disabled": true })),
        "mirrored": switch(&f.mirrored), "split": switch(&f.split), "foil": switch(&f.foil),
        "foulborn": f.foulborn.map(|v| json!({ "value": v })),
        "vestigial": f.vestigial.map(|v| json!({ "value": v })),
        "influences": f.influences.iter().map(|i| json!({ "value": format!("{:?}", i.value), "disabled": i.disabled })).collect::<Vec<_>>(),
        "quality": numeric(&f.quality), "gemLevel": numeric(&f.gem_level), "mapTier": numeric(&f.map_tier),
        "mapBlighted": f.map_blighted.map(|b| json!({ "value": blighted(b) })),
        "mapCompletionReward": f.map_completion_reward.as_ref().map(|r| json!({ "name": r.name, "nameTrade": r.name_trade, "disabled": r.disabled })),
        "itemLevel": numeric(&f.item_level), "requiredLevel": numeric(&f.required_level), "stackSize": numeric(&f.stack_size),
        "unidentified": f.unidentified.map(|u| json!({ "value": true, "disabled": u.disabled })),
        "veiled": f.veiled.as_ref().map(|v| json!({ "statRefs": v.stat_refs, "disabled": v.disabled })),
        "areaLevel": numeric(&f.area_level), "sentinelCharge": numeric(&f.sentinel_charge), "sanctified": switch(&f.sanctified),
        "mageblood": f.mageblood.as_ref().map(|m| json!({ "picks": m.picks, "extra": m.extra, "disabled": m.disabled, "copiesOf": if m.copies_of_picks { "picks" } else { "any" } })),
        "picker": f.picker.as_ref().map(|p| json!({
            "kind": format!("{:?}", p.kind).to_lowercase(), "picks": p.picks, "must": p.must, "need": p.need, "cls": p.class, "disabled": p.disabled,
            "num": p.num.map(|(min, max)| json!({ "min": on(min), "max": on(max) })),
        })),
        "addedMods": mods,
        "trade": {
            "offline": f.trade.offline, "onlineInLeague": f.trade.online_in_league, "merchantOnly": f.trade.merchant_only,
            "listed": f.trade.listed, "currency": f.trade.currency, "league": f.trade.league, "collapseMerchant": f.trade.collapse_merchant,
            "collapseListings": match f.trade.collapse_listings { Collapse::Api => "api", Collapse::App => "app" },
        },
    }))
}

fn source(row: &StatFilter, s: &StatSource) -> Value {
    let i = &s.modifier.info;
    let kind = if row.origin == Some(Origin::Rune) { "rune" } else { i.kind.as_str() };
    json!([kind, on(i.tier), i.generation.map(|g| format!("{g:?}").to_lowercase()), i.name, s.stat.stat.ref_,
        s.contributes.map(|c| [n(c.value), n(c.min), n(c.max)])])
}

fn row_value(f: &StatFilter) -> Value {
    let families = f.families.iter().map(|x| json!({ "family": x.iter().map(|s| &s.ref_).collect::<Vec<_>>() }));
    let sources: Vec<Value> = f.sources.iter().map(|s| source(f, s)).chain(families).collect();
    let range = |r: &Range| json!({ "min": n(r.min), "max": n(r.max) });
    let kind = f.map_kind.as_ref().map(|k| {
        let options = |list: &str| list.split(',').filter_map(|o| o.parse::<u32>().ok()).collect::<Vec<_>>();
        let pick = match k.pick.strip_prefix("has") { Some("") => json!({ "has": true }), Some(list) => json!({ "has": options(list.trim_start_matches(':')) }), None => json!(k.pick) };
        json!({ "family": k.family, "pick": pick })
    });
    json!({
        "tradeId": f.trade_id, "statRef": f.stat_ref, "text": f.text, "tag": f.tag.as_str(), "oils": f.oils,
        "mercenary": f.mercenary.as_ref().map(|m| json!({ "icon": m.icon, "tier": on(m.tier), "maxTier": m.max_tier })),
        "reminderText": f.reminder_text, "sources": sources, "not": f.not, "mapMod": f.map_mod, "mapLine": f.map_line,
        "valdoVoid": f.valdo_void, "mapKind": kind, "mapExtra": f.map_extra, "roomStrip": f.room_strip,
        "anyOf": f.any_of.as_ref().map(|a| json!({ "label": a.label, "ids": a.ids, "exact": a.exact })),
        "roll": f.roll.as_ref().map(|r| json!({
            "value": n(r.value), "min": on(r.min), "max": on(r.max), "default": range(&r.default), "bounds": r.bounds.as_ref().map(range),
            "plain": r.plain.as_ref().map(range), "tradeInvert": r.trade_invert, "isNegated": r.is_negated, "goodness": on(r.goodness),
            "dp": r.dp_places.map_or(json!(r.dp), |p| json!(p)), "better": r.better,
        })),
        "option": f.option.map(|o| json!({ "value": n(o) })), "hidden": f.hidden, "inTotal": f.in_total, "fracLead": f.frac_lead,
        "origin": f.origin.map(|o| format!("{o:?}").to_lowercase()), "fold": f.fold.map(|o| format!("{o:?}").to_lowercase()),
        "tip": f.tip, "itemTip": f.item_tip, "disabled": f.disabled,
        "clusterSpot": f.cluster_spot.map(|(points, side)| json!({ "points": points, "side": side.map(|s| format!("{s:?}").to_lowercase()),
            "index": f.cluster_ring.map(|r| r.0), "slots": f.cluster_ring.map(|r| r.1) })),
    })
}

pub fn row(s: &FilterOrGroup) -> Value {
    plain(match s {
        FilterOrGroup::Row(f) => row_value(f),
        FilterOrGroup::Group(g) => json!({
            "group": format!("{:?}", g.kind).to_lowercase(), "expanded": g.expanded, "meta": row_value(&g.meta),
            "stats": g.stats.iter().map(row_value).collect::<Vec<_>>(),
        }),
    })
}
pub fn rows(stats: &[FilterOrGroup]) -> Value { stats.iter().map(row).collect() }

/// Where the same keys stand in another order. A search's text names it in the
/// player's own price checks, so its order counts too.
pub fn order(path: &str, mine: &Value, today: &Value, out: &mut Vec<(String, String)>) {
    match (mine, today) {
        (Value::Object(a), Value::Object(b)) => {
            let (x, y): (Vec<_>, Vec<_>) = (a.keys().collect(), b.keys().collect());
            if x != y { out.push((format!("{path} order"), format!("mine  {x:?}\n      today {y:?}"))) }
            for (k, v) in a { order(&format!("{path}.{k}"), v, b.get(k).unwrap_or(&Value::Null), out) }
        }
        (Value::Array(a), Value::Array(b)) => for (a, b) in a.iter().zip(b) { order(&format!("{path}[]"), a, b, out) },
        _ => {}
    }
}

/// Each place the two differ: its path, mine and today's. Numbers must be the
/// same number, however they are written.
pub fn differ(path: &str, mine: &Value, today: &Value, out: &mut Vec<(String, String)>) {
    match (mine, today) {
        (Value::Object(a), Value::Object(b)) => {
            for k in a.keys().chain(b.keys().filter(|k| !a.contains_key(*k))) {
                let null = Value::Null;
                differ(&format!("{path}.{k}"), a.get(k).unwrap_or(&null), b.get(k).unwrap_or(&null), out);
            }
        }
        (Value::Array(a), Value::Array(b)) if a.len() == b.len() => {
            for (a, b) in a.iter().zip(b) { differ(&format!("{path}[]"), a, b, out) }
        }
        (Value::Number(a), Value::Number(b)) if a.as_f64() == b.as_f64() => {}
        _ if mine == today => {}
        _ => out.push((path.to_owned(), format!("mine  {}\n      today {}", short(mine), short(today)))),
    }
}
fn short(v: &Value) -> String {
    let s = match v.as_array() {
        Some(a) if a.iter().any(|x| x["statRef"].is_string()) => {
            let names: Vec<&str> = a.iter().map(|x| x["statRef"].as_str().unwrap_or("(group)")).collect();
            format!("{} rows: {}", a.len(), names.join(" | "))
        }
        _ => v.to_string(),
    };
    s.chars().take(700).collect()
}

/// What was compared, and the first few that differ, by where they do.
#[derive(Default)]
pub struct Tally {
    pub equal: usize,
    pub not: usize,
    wrong: BTreeMap<String, (usize, Vec<String>)>,
}
impl Tally {
    pub fn check(&mut self, at: &str, found: Vec<(String, String)>) {
        if found.is_empty() {
            self.equal += 1;
            return;
        }
        self.not += 1;
        for (path, text) in found {
            let w = self.wrong.entry(path).or_default();
            w.0 += 1;
            if w.1.len() < 3 { w.1.push(format!("{at}\n      {text}")) }
        }
    }
    pub fn show(&self, what: &str) {
        println!("{what}: {} equal, {} not", self.equal, self.not);
        let mut wrong: Vec<_> = self.wrong.iter().collect();
        wrong.sort_by_key(|(_, w)| std::cmp::Reverse(w.0));
        for (path, (count, some)) in wrong {
            println!("  {path}: {count}");
            for s in some { println!("    {s}") }
        }
    }
}
