//! Rows as the goldens saved them, tied back to the item's own mods: lets the
//! drawing side be tested, and shown, without the code that makes the rows.
use woke_price::*;
use flate2::read::GzDecoder;
use serde_json::Value;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::sync::Arc;
use woke_core::data::Decimals;
use woke_core::{GameData, StatOrGroup};
use woke_core::parser::item::ParsedItem;
use woke_core::parser::mods::ParsedModifier;
use woke_core::parser::stats::{ParsedStat, Roll};
use woke_core::parser::modifiers::{ModifierMechanic, ModifierType, StatRoll, StatSource};

pub fn lines(path: &Path) -> impl Iterator<Item = Value> + use<> {
    let file = std::fs::File::open(path).expect("goldens");
    BufReader::new(GzDecoder::new(file)).lines().map(|l| serde_json::from_str(&l.expect("line")).expect("json"))
}

fn text(v: &Value) -> Option<String> { v.as_str().map(Into::into) }
/// Numbers JSON can't hold are saved as text.
fn num(v: &Value) -> Option<f64> { v.as_f64().or_else(|| v.as_str()?.parse().ok()) }
fn on(v: &Value) -> bool { v.as_bool().unwrap_or(false) }
fn range(v: &Value) -> Option<Range> { Some(Range { min: num(&v["min"])?, max: num(&v["max"])? }) }

fn tag(name: &str) -> Option<FilterTag> {
    use FilterTag::*;
    use ModifierMechanic as M;
    use ModifierType as T;
    [T::Pseudo, T::Explicit, T::Implicit, T::Fractured, T::Enchant, T::Crafted, T::Veiled, T::Scourge].into_iter().map(Type)
        .chain([M::Shaper, M::Elder, M::Crusader, M::Hunter, M::Redeemer, M::Warlord, M::Delve, M::Unveiled, M::Incursion, M::Infamous,
            M::Essence, M::RareOnly, M::Foulborn, M::Vestigial, M::Corruption, M::Synthesised, M::Eldritch].into_iter().map(Mechanic))
        .chain([Variant, Property, Brick, MercenaryPrimary, MercenarySecondary, MercenaryUtility, MercenarySupport, FilterGroup])
        .find(|t| t.as_str() == name)
}

/// The item's own mod and line a saved source names.
fn source(item: &ParsedItem, v: &Value) -> Option<StatSource> {
    let sum = v[5].as_array().and_then(|c| Some(StatRoll { value: num(&c[0])?, min: num(&c[1])?, max: num(&c[2])? }));
    let found: Vec<_> = item.new_mods.iter()
        .filter(|m| {
            let i = &m.info;
            i.kind.as_str() == v[0] && i.tier == num(&v[1]) && i.name.as_deref() == v[3].as_str()
                && i.generation.map(|g| format!("{g:?}").to_lowercase()) == text(&v[2])
        })
        .filter_map(|m| Some((m, m.stats.iter().find(|s| s.stat.ref_ == v[4])?)))
        .collect();
    let same = |s: &ParsedStat| sum.is_some_and(|c| s.roll.as_ref().is_some_and(|r| r.value == c.value));
    let (modifier, stat) = found.iter().find(|f| same(f.1)).or(found.first())?;
    Some(StatSource { modifier: (*modifier).clone(), stat: (*stat).clone(), contributes: sum })
}

/// A mod the filters make themselves: a rune's line, a timeless jewel's other names.
fn made(data: &GameData, item: &ParsedItem, v: &Value) -> Option<StatSource> {
    let kind = match v[0].as_str()? { "rune" => ModifierType::Enchant, "explicit" => ModifierType::Explicit, _ => return None };
    let StatOrGroup::Stat(stat) = data.stat_by_ref(v[4].as_str()?)? else { return None };
    let stat = ParsedStat { translation: stat.matchers.first()?.clone(), stat: stat.into(), roll: None };
    let sum = v[5].as_array().and_then(|c| Some(StatRoll { value: num(&c[0])?, min: num(&c[1])?, max: num(&c[2])? }));
    let mut stat = stat;
    // The golden keeps only the average of "Adds 1 to 10"; the item's line has both.
    let pair = item.rune_mods.iter().flatten().filter(|_| v[4].as_str().is_some_and(|r| r.contains("# to #"))).find_map(|l| {
        let nums: Vec<&str> = l.split(' ').filter(|w| w.parse::<f64>().is_ok()).collect();
        let [a, b] = nums[..] else { return None };
        (l.replacen(a, "#", 1).replacen(b, "#", 1) == stat.stat.ref_).then(|| [a.parse().ok(), b.parse().ok()])
    });
    if let (Some([Some(a), Some(b)]), Some(c)) = (pair, sum) {
        stat.roll = Some(Roll { unscalable: false, generation: None, dp: Decimals::Flag(false), value: c.value, min: c.min, max: c.max, pair: Some([a, b]), ranges: None });
    }
    Some(StatSource { modifier: Arc::new(ParsedModifier::new(kind, vec![stat.clone()])), stat, contributes: sum })
}

/// `None` for a row whose mods aren't the item's own lines (a temple's rooms).
pub fn row(data: &GameData, item: &ParsedItem, id: u32, v: &Value) -> Option<StatFilter> {
    let ids = v["tradeId"].as_array()?.iter().filter_map(text).collect();
    let mut f = StatFilter::new(ids, text(&v["statRef"])?, text(&v["text"])?, tag(v["tag"].as_str()?)?);
    f.id = RowId(id);
    f.disabled = on(&v["disabled"]);
    f.not = on(&v["not"]);
    f.in_total = on(&v["inTotal"]);
    f.frac_lead = on(&v["fracLead"]);
    f.map_mod = on(&v["mapMod"]);
    f.hidden = text(&v["hidden"]).map(|h| &*h.leak());
    f.option = num(&v["option"]["value"]);
    f.tip = text(&v["tip"]);
    f.item_tip = text(&v["itemTip"]);
    f.fold = match v["fold"].as_str() { Some("item") => Some(Fold::Item), Some("skill") => Some(Fold::Skill), Some("rune") => Some(Fold::Rune), _ => None };
    f.origin = match v["origin"].as_str() { Some("rune") => Some(Origin::Rune), Some("desecrated") => Some(Origin::Desecrated), Some("crafted") => Some(Origin::Crafted), _ => None };
    if let Some(s) = v["sources"].as_array() { f.sources = s.iter().map(|s| source(item, s).or_else(|| made(data, item, s))).collect::<Option<_>>()? }
    let r = &v["roll"];
    if r.is_object() {
        f.roll = Some(RowRoll {
            value: num(&r["value"])?, min: num(&r["min"]), max: num(&r["max"]), default: range(&r["default"])?,
            bounds: range(&r["bounds"]), plain: range(&r["plain"]), trade_invert: on(&r["tradeInvert"]),
            dp: on(&r["dp"]) || r["dp"].is_number(), dp_places: r["dp"].as_u64().map(|n| n as u8), is_negated: on(&r["isNegated"]),
            goodness: num(&r["goodness"]), better: num(&r["better"]).map(|b| b as i8),
        });
    }
    Some(f)
}

pub fn rows(data: &GameData, item: &ParsedItem, stats: &Value) -> Option<Vec<FilterOrGroup>> {
    let stats = stats.as_array().map_or(&[][..], |s| s);
    stats.iter().enumerate().map(|(i, v)| {
        if !v["group"].is_string() { return row(data, item, i as u32, v).map(FilterOrGroup::Row) }
        let kind = match v["group"].as_str()? { "not" => GroupKind::Not, "one" => GroupKind::One, _ => GroupKind::Mercenary };
        let list = v["stats"].as_array().map_or(&[][..], |s| s);
        Some(FilterOrGroup::Group(FilterGroup {
            kind, expanded: on(&v["expanded"]), meta: row(data, item, i as u32, &v["meta"])?,
            stats: list.iter().enumerate().map(|(k, s)| row(data, item, (1000 * (i + 1) + k) as u32, s)).collect::<Option<_>>()?,
        }))
    }).collect()
}

pub fn read(data: &GameData, golden: &Value) -> Option<Arc<ParsedItem>> {
    woke_core::parse(data, golden["text"].as_str()?).ok().map(Arc::new)
}
