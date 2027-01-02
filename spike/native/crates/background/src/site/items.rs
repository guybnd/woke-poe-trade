//! An item as pathofexile.com sends it, as the records the windows know.
//! Ported from main/src/woke/personal/{stash-parse,trade-history,worn-items}.ts.
use crate::json::{parse, text, text_to};
use crate::scan;
use serde::Deserialize;
use serde_json::value::RawValue;
use serde_json::{Map, Value, json};
use std::borrow::Cow;
use woke_core::js::trim;

macro_rules! re {
    ($name:ident, $re:expr) => {
        pub(super) static $name: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| regex::Regex::new($re).expect("a pattern"));
    };
}
pub(super) use re;

re!(TERM_AS, r"\[([^\]|]*)\|([^\]]*)\]");
re!(TERM, r"\[([^\]|]*)\]");
re!(CATALYST, r"^Quality \([^\n\r\x{2028}\x{2029}]+\)$");

/// A time or count, written as JavaScript does.
pub fn jn(x: f64) -> Value {
    if x.fract() == 0. && x.abs() < 9e15 { json!(x as i64) } else { json!(x) }
}

pub fn s(v: &Value) -> &str {
    v.as_str().unwrap_or("")
}

/// Removes the <<set:MS>> tags the game marks some names with: /<<[^>]*>>/g.
/// By hand, as are the numbers below: a pattern search for each of thousands of
/// items, on several threads, was most of the time a big read took.
pub fn clean(text: &str) -> String {
    let (mut out, mut rest) = (String::with_capacity(text.len()), text);
    while let Some(at) = rest.find("<<") {
        let Some(end) = rest[at..].find('>').map(|e| at + e) else { break };
        if rest[end..].starts_with(">>") {
            out.push_str(&rest[..at]);
            rest = &rest[end + 2..];
        } else {
            out.push_str(&rest[..=end]);
            rest = &rest[end + 1..];
        }
    }
    out.push_str(rest);
    trim(&out).to_string()
}

fn list(v: &Value) -> &[Value] {
    v.as_array().map_or(&[], |l| l)
}

fn first_value<'a>(item: &'a Value, is: impl Fn(&str) -> bool) -> &'a Value {
    let p = list(&item["properties"]).iter().find(|p| p["name"].as_str().is_some_and(&is));
    p.map_or(&Value::Null, |p| &p["values"][0][0])
}

/// /-?[0-9]+/
fn first_number(text: &str) -> Option<f64> {
    let at = text.find(|c: char| c.is_ascii_digit())?;
    let end = text[at..].find(|c: char| !c.is_ascii_digit()).map_or(text.len(), |n| at + n);
    text[if text[..at].ends_with('-') { at - 1 } else { at }..end].parse().ok()
}

/// /\(Tier ([0-9]+)\)/
fn tier(text: &str) -> Option<f64> {
    text.split("(Tier ").skip(1).find_map(|t| {
        let n = t.split_once(')')?.0;
        (!n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())).then(|| n.parse().ok())?
    })
}

/// "20 (Max)", "+20%": the first number.
pub fn property(item: &Value, name: &str) -> Option<f64> {
    first_number(first_value(item, |n| n == name).as_str()?)
}

/// What a sale takes: the first digits, with no sign.
fn digits(item: &Value, name: &str) -> Option<f64> {
    property(item, name).map(f64::abs)
}

fn more_than_one(v: &Value) -> Value {
    if v.as_f64().is_some_and(|n| n > 1.) { v.clone() } else { json!(1) }
}

/// Sockets per linked group: the most of them.
fn links(sockets: &Value, no_group: Option<f64>) -> usize {
    largest(list(sockets).iter().filter_map(|s| s["group"].as_f64().or(no_group)))
}

fn largest(sockets: impl Iterator<Item = f64>) -> usize {
    let mut groups: Vec<(f64, usize)> = vec![];
    for g in sockets {
        match groups.iter_mut().find(|(k, _)| *k == g) {
            Some((_, n)) => *n += 1,
            None => groups.push((g, 1)),
        }
    }
    groups.iter().map(|g| g.1).max().unwrap_or(0)
}

/// A mod's text: a plain line, or { description, flags }.
fn mod_text(m: &Value) -> Option<&str> {
    m.as_str().or_else(|| m["description"].as_str())
}

/// An item of a stash tab.
pub fn stash_item(item: &Value) -> Option<Value> {
    let type_line = clean(s(&item["typeLine"]));
    if type_line.is_empty() {
        return None;
    }
    let frame = if item["frameType"].is_number() { item["frameType"].clone() } else { json!(0) };
    let base = clean(s(&item["baseType"]));
    let mut out = Map::new();
    let mut put = |k: &str, v: Value| out.insert(k.to_string(), v);
    put("name", clean(s(&item["name"])).into());
    put("typeLine", type_line.clone().into());
    put("baseType", if base.is_empty() { type_line } else { base }.into());
    put("frame", frame.clone());
    put("stack", more_than_one(&item["stackSize"]));
    put("icon", s(&item["icon"]).into());
    if item["ilvl"].as_f64().is_some_and(|n| n != 0.) {
        put("ilvl", item["ilvl"].clone());
    }
    let frame = frame.as_f64().unwrap_or(0.);
    if frame == 4. {
        if let Some(n) = property(item, "Level") {
            put("gemLevel", jn(n));
        }
        put("quality", jn(property(item, "Quality").unwrap_or(0.)));
    }
    if let Some(n) = property(item, "Map Tier").filter(|n| *n != 0.) {
        put("mapTier", jn(n));
    }
    if !list(&item["sockets"]).is_empty() {
        put("links", links(&item["sockets"], Some(0.)).into());
    }
    for (key, from, when) in [("corrupted", "corrupted", true), ("unidentified", "identified", false), ("foulborn", "mutated", true)] {
        if item[from] == json!(when) {
            put(key, json!(true));
        }
    }
    // Relics and foils are uniques too.
    if [1., 2., 3., 9., 10.].contains(&frame) {
        let keys = ["enchantMods", "implicitMods", "fracturedMods", "explicitMods", "craftedMods"];
        let mods: Vec<&str> = keys.iter().flat_map(|k| list(&item[*k])).filter_map(mod_text).filter(|t| !t.is_empty()).collect();
        if !mods.is_empty() {
            put("mods", json!(mods));
        }
    }
    Some(Value::Object(out))
}

/// What `stash_item` looks at, as the text it is.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Raw<'a> {
    #[serde(borrow, default)]
    type_line: Option<&'a RawValue>,
    #[serde(borrow, default)]
    name: Option<&'a RawValue>,
    #[serde(borrow, default)]
    base_type: Option<&'a RawValue>,
    #[serde(borrow, default)]
    frame_type: Option<&'a RawValue>,
    #[serde(borrow, default)]
    stack_size: Option<&'a RawValue>,
    #[serde(borrow, default)]
    icon: Option<&'a RawValue>,
    #[serde(borrow, default)]
    ilvl: Option<&'a RawValue>,
    #[serde(borrow, default)]
    properties: Option<&'a RawValue>,
    #[serde(borrow, default)]
    sockets: Option<&'a RawValue>,
    #[serde(borrow, default)]
    corrupted: Option<&'a RawValue>,
    #[serde(borrow, default)]
    identified: Option<&'a RawValue>,
    #[serde(borrow, default)]
    mutated: Option<&'a RawValue>,
    #[serde(borrow, default)]
    enchant_mods: Option<&'a RawValue>,
    #[serde(borrow, default)]
    implicit_mods: Option<&'a RawValue>,
    #[serde(borrow, default)]
    fractured_mods: Option<&'a RawValue>,
    #[serde(borrow, default)]
    explicit_mods: Option<&'a RawValue>,
    #[serde(borrow, default)]
    crafted_mods: Option<&'a RawValue>,
}

/// `stash_item` from an item's text to its record's, with a comma behind it.
/// Most of it goes across as it stands. None: the text is no JSON.
pub fn stash_item_text(item: &str, out: &mut Vec<u8>) -> Option<()> {
    let from = out.len();
    if quick_item(item, out).is_none() {
        out.truncate(from);
        if let Some(i) = stash_item(&parse(item.as_bytes()).ok()?) {
            text_to(out, &i);
            out.push(b',');
        }
    }
    Some(())
}

/// A JSON text as `text` would write it again, or cleaned first. "" when it is
/// anything but a text. Nearly always it can stay the way it was sent.
fn same_text(t: &str, cleaned: bool) -> Option<Cow<'_, str>> {
    if !t.starts_with('"') {
        return Some("\"\"".into());
    }
    let inside = &t.as_bytes()[1..t.len() - 1];
    // No space at an end, and no tag.
    let clear = || inside.first().is_none_or(u8::is_ascii_graphic) && inside.last().is_none_or(u8::is_ascii_graphic) && !inside.windows(2).any(|w| w == b"<<");
    if memchr::memchr(b'\\', inside).is_none() && (!cleaned || clear()) {
        return Some(t.into());
    }
    let said: String = serde_json::from_str(t).ok().or_else(|| Some(parse(t.as_bytes()).ok()?.as_str()?.to_string()))?;
    Some(if cleaned { text(&clean(&said)) } else { text(&said) }.into())
}

/// A count, and as JavaScript writes it: only digits. None for other numbers.
fn count(t: &str) -> Option<(u32, &str)> {
    if !t.starts_with(|c: char| c == '-' || c.is_ascii_digit()) {
        return Some((0, "0"));
    }
    t.bytes().all(|b| b.is_ascii_digit()).then(|| Some((t.parse().ok()?, t)))?
}

/// The most sockets in one group.
fn most_linked(sockets: &str) -> Option<usize> {
    #[derive(Deserialize)]
    struct Socket {
        #[serde(default)]
        group: Option<f64>,
    }
    // A list in the list would pass for a socket.
    if !sockets[1..].contains('[')
        && let Ok(list) = serde_json::from_str::<Vec<Socket>>(sockets)
    {
        return Some(largest(list.iter().map(|s| s.group.unwrap_or(0.))));
    }
    Some(links(&parse(sockets.as_bytes()).ok()?, Some(0.)))
}

/// None for an item with anything unusual about it.
fn quick_item(item: &str, out: &mut Vec<u8>) -> Option<()> {
    let raw: Raw = serde_json::from_str(item).ok().filter(|_| item.starts_with('{'))?;
    fn get<'a>(r: Option<&'a RawValue>) -> &'a str {
        r.map_or("null", RawValue::get)
    }
    let mut put = |key: &str, v: &str| {
        out.extend_from_slice(key.as_bytes());
        out.extend_from_slice(v.as_bytes());
    };
    let type_line = same_text(get(raw.type_line), true)?;
    if type_line == "\"\"" {
        return Some(());
    }
    let base = same_text(get(raw.base_type), true)?;
    let (frame, frame_text) = count(get(raw.frame_type))?;
    let stack = count(get(raw.stack_size))?;
    put("{\"name\":", &same_text(get(raw.name), true)?);
    put(",\"typeLine\":", &type_line);
    put(",\"baseType\":", if base == "\"\"" { &type_line } else { &base });
    put(",\"frame\":", frame_text);
    put(",\"stack\":", if stack.0 > 1 { stack.1 } else { "1" });
    put(",\"icon\":", &same_text(get(raw.icon), false)?);
    let ilvl = count(get(raw.ilvl))?;
    if ilvl.0 != 0 {
        put(",\"ilvl\":", ilvl.1);
    }
    // Taken apart only for a gem or a map. An escape could hide the word.
    let properties = get(raw.properties);
    if frame == 4 || properties.contains("Map Tier") || properties.contains('\\') {
        let item = json!({ "properties": parse(properties.as_bytes()).ok()? });
        if frame == 4 {
            if let Some(n) = property(&item, "Level") {
                put(",\"gemLevel\":", &text(&jn(n)));
            }
            put(",\"quality\":", &text(&jn(property(&item, "Quality").unwrap_or(0.))));
        }
        if let Some(n) = property(&item, "Map Tier").filter(|n| *n != 0.) {
            put(",\"mapTier\":", &text(&jn(n)));
        }
    }
    if let Some(sockets) = raw.sockets.map(RawValue::get).filter(|s| s.starts_with('[')) {
        let n = most_linked(sockets)?;
        // None at all when there are no sockets.
        if n > 0 {
            put(",\"links\":", &n.to_string());
        }
    }
    for (key, flag, when) in [(",\"corrupted\":", raw.corrupted, "true"), (",\"unidentified\":", raw.identified, "false"), (",\"foulborn\":", raw.mutated, "true")] {
        if get(flag) == when {
            put(key, "true");
        }
    }
    if matches!(frame, 1 | 2 | 3 | 9 | 10) {
        let mut before = ",\"mods\":[";
        for mods in [raw.enchant_mods, raw.implicit_mods, raw.fractured_mods, raw.explicit_mods, raw.crafted_mods] {
            let mods = get(mods);
            if !mods.starts_with('[') {
                continue;
            }
            for m in scan::list(mods)? {
                let line = if m.starts_with('{') { text(&mod_text(&parse(m.as_bytes()).ok()?).unwrap_or("")).into() } else { same_text(m, false)? };
                if line != "\"\"" {
                    put(before, &line);
                    before = ",";
                }
            }
        }
        if before == "," {
            put("]", "");
        }
    }
    put("},", "");
    Some(())
}

/// Gear's mods and properties for the item tooltip. None for what its name
/// alone gives: gems, currency, cards, and anything with no mods.
fn tip(item: &Value) -> Option<Value> {
    if [4., 5., 6., 7., 8.].contains(&item["frameType"].as_f64().unwrap_or(-1.)) {
        return None;
    }
    let slim = |m: &Value| -> Option<Value> {
        if m.is_string() {
            return Some(m.clone());
        }
        if !m.is_object() && !m.is_array() {
            return None;
        }
        let mut out = Map::new();
        for k in ["description", "domain"] {
            if m[k].is_string() {
                out.insert(k.into(), m[k].clone());
            }
        }
        if m["flags"].is_object() || m["flags"].is_array() {
            out.insert("flags".into(), m["flags"].clone());
        }
        Some(Value::Object(out))
    };
    let mut out = Map::new();
    // PoE 2's unrevealed desecrated mods; PoE 1's tooltips of sales never had their veiled ones.
    let unrevealed = (item["realm"] == "poe2").then_some("veiledMods");
    for k in ["implicitMods", "enchantMods", "utilityMods", "fracturedMods", "explicitMods", "craftedMods"].into_iter().chain(unrevealed) {
        let mods: Vec<Value> = list(&item[k]).iter().filter_map(slim).collect();
        if !mods.is_empty() {
            out.insert(k.into(), mods.into());
        }
    }
    if out.is_empty() {
        return None;
    }
    for k in ["name", "typeLine", "baseType", "frameType", "rarity", "ilvl", "corrupted", "mirrored", "influences", "sockets"] {
        if let Some(v) = item.get(k) {
            out.insert(k.into(), v.clone());
        }
    }
    // Quality, whose name varies by kind.
    let props: Vec<Value> = list(&item["properties"]).iter().filter(|p| p["type"].as_f64() == Some(6.)).cloned().collect();
    if !props.is_empty() {
        out.insert("properties".into(), props.into());
    }
    Some(Value::Object(out))
}

/// What a sale, or a listing of the PoE 2 stash, keeps of its item.
pub fn sale_fields(item: &Value, out: &mut Map<String, Value>) {
    let mut put = |k: &str, v: Value| {
        out.insert(k.to_string(), v);
    };
    let type_line = clean(s(&item["typeLine"]));
    let base = clean(Some(s(&item["baseType"])).filter(|b| !b.is_empty()).unwrap_or(s(&item["typeLine"])));
    let frame = item["frameType"].as_f64().unwrap_or(0.);
    let in_name = tier(&type_line).or_else(|| tier(&base));
    put("name", clean(s(&item["name"])).into());
    put("typeLine", type_line.into());
    put("baseType", base.into());
    put("frameType", if item["frameType"].is_number() { item["frameType"].clone() } else { json!(0) });
    put("icon", s(&item["icon"]).into());
    put("stack", more_than_one(&item["stackSize"]));
    if item["ilvl"].as_f64().is_some_and(|n| n != 0.) {
        put("ilvl", item["ilvl"].clone());
    }
    if item["corrupted"] == json!(true) {
        put("corrupted", json!(true));
    }
    let mut number = |k: &str, n: Option<f64>| {
        if let Some(n) = n.filter(|n| *n != 0.) {
            put(k, jn(n));
        }
    };
    if frame == 4. {
        number("gemLevel", digits(item, "Level"));
    }
    number("quality", digits(item, "Quality"));
    // PoE 2 has waystones, some with the tier only in the name.
    number("mapTier", digits(item, "Map Tier").or_else(|| digits(item, "Waystone Tier")).or(in_name));
    let links = links(&item["sockets"], None);
    if links >= 5 {
        put("links", links.into());
    }
    if let Some(tip) = tip(item) {
        put("tip", tip);
    }
}

/// "[ElementalDamage|Elemental Damage]" reads as "Elemental Damage".
pub fn clean_mod(line: &str) -> String {
    let line = TERM_AS.replace_all(line, "$2");
    trim(&TERM.replace_all(&line, "$1")).to_string()
}

struct Line {
    text: String,
    kind: &'static str,
    vestigial: bool,
}

fn mod_lines(v: &Value, kind: &'static str) -> Vec<Line> {
    let one = |m: &Value| {
        // A mod over two lines (a flask's two immunities) stays one.
        let text = clean_mod(&mod_text(m)?.replace("\r\n", "\n"));
        let on = |k: &str| !m.is_string() && m["flags"][k] == json!(true);
        let kind = if on("fractured") { "fractured" } else if on("crafted") { "crafted" } else if on("mutated") { "cultivated" } else { kind };
        (!text.is_empty()).then_some(Line { text, kind, vestigial: on("vestigial") })
    };
    list(v).iter().filter_map(one).collect()
}

/// R, G, B, W or A (abyss). Newer replies may only give the attribute.
pub fn socket_colour(socket: &Value) -> &str {
    match s(&socket["sColour"]) {
        "" => match s(&socket["attr"]) {
            "S" => "R",
            "D" => "G",
            "I" => "B",
            "A" | "DV" => "A",
            _ => "W",
        },
        "DV" => "A",
        c => c,
    }
}

/// "R-G-B G": sockets of one group are linked.
fn socket_text(item: &Value) -> String {
    let mut out = String::new();
    let mut group: Option<&Value> = None;
    for socket in list(&item["sockets"]) {
        if !out.is_empty() {
            out.push(if socket.get("group") == group { '-' } else { ' ' });
        }
        out.push_str(socket_colour(socket));
        group = socket.get("group");
    }
    out
}

/// A worn item, in the shape of one from a PoB build.
pub fn worn(raw: &Value) -> Value {
    let rarity = match raw["frameType"].as_f64().unwrap_or(-1.) {
        0. => "NORMAL",
        1. => "MAGIC",
        2. => "RARE",
        9. => "RELIC",
        // 3, and 10, a supporter's foil. One we don't know counts as a unique.
        _ => "UNIQUE",
    };
    let type_line = clean(s(&raw["typeLine"]));
    let base = Some(clean(s(&raw["baseType"]))).filter(|b| !b.is_empty()).unwrap_or_else(|| type_line.clone());
    let named = matches!(rarity, "RARE" | "UNIQUE" | "RELIC");
    let enchants = mod_lines(&raw["enchantMods"], "");
    let implicits = mod_lines(&raw["implicitMods"], "");
    // Fractured first, crafted last, as PoB orders them.
    let mut mods = mod_lines(&raw["fracturedMods"], "fractured");
    for (key, kind) in [("utilityMods", ""), ("explicitMods", ""), ("mutatedMods", ""), ("craftedMods", "crafted")] {
        mods.extend(mod_lines(&raw[key], kind));
    }
    mods.sort_by_key(|m| match m.kind {
        "fractured" => 0,
        "crafted" => 2,
        _ => 1,
    });
    let influence = |k: &str| {
        Some(match k {
            "shaper" => "Shaper",
            "elder" => "Elder",
            "crusader" => "Crusader",
            "redeemer" => "Redeemer",
            "hunter" => "Hunter",
            "warlord" => "Warlord",
            _ => return None,
        })
    };
    let influences: Vec<&str> = raw["influences"].as_object().into_iter().flatten().filter(|(_, v)| **v == json!(true)).filter_map(|(k, _)| influence(k)).collect();
    let texts = |lines: &[Line]| -> Vec<Value> { lines.iter().map(|m| m.text.clone().into()).collect() };
    let radius = first_value(raw, |n| n == "Radius").as_str().map(trim).filter(|r| !r.is_empty());
    let catalyst = first_value(raw, |n| CATALYST.is_match(n)).as_str().and_then(first_number).map(f64::abs);

    let mut out = Map::new();
    let mut put = |k: &str, v: Option<Value>| {
        if let Some(v) = v {
            out.insert(k.to_string(), v);
        }
    };
    let flag = |k: &str| (raw[k] == json!(true)).then(|| json!(true));
    let name = if named { clean(s(&raw["name"])) } else if rarity == "NORMAL" { base.clone() } else { type_line };
    put("rarity", Some(rarity.into()));
    put("name", Some(name.into()));
    put("base", Some(if named { base } else { String::new() }.into()));
    put("sockets", Some(socket_text(raw).into()));
    put("radius", radius.map(Value::from));
    put("implicits", Some([texts(&enchants), texts(&implicits)].concat().into()));
    let kinds = enchants.iter().map(|_| "crafted").chain(implicits.iter().map(|m| if m.vestigial { "vestigial" } else { "" }));
    put("implicitKinds", Some(kinds.collect()));
    put("mods", Some(texts(&mods).into()));
    put("modKinds", Some(mods.iter().map(|m| m.kind).collect()));
    put("itemLevel", Some(raw["ilvl"].clone()).filter(Value::is_number));
    put("quality", property(raw, "Quality").map(jn));
    put("catalystQuality", catalyst.map(jn));
    for (key, name) in [("armour", "Armour"), ("evasion", "Evasion Rating"), ("energyShield", "Energy Shield"), ("ward", "Ward")] {
        put(key, property(raw, name).map(jn));
    }
    put("corrupted", flag("corrupted"));
    put("mirrored", flag("duplicated"));
    put("influences", (!influences.is_empty()).then(|| json!(influences)));
    put("vestigial", flag("vestigial"));
    Value::Object(out)
}

/// `URLSearchParams`' text.
pub fn query(pairs: &[(&str, &str)]) -> String {
    let enc = |v: &str| {
        let mut out = String::new();
        for b in v.bytes() {
            match b {
                b' ' => out.push('+'),
                b if b.is_ascii_alphanumeric() || b"*-._".contains(&b) => out.push(b as char),
                b => out.push_str(&format!("%{b:02X}")),
            }
        }
        out
    };
    pairs.iter().map(|(k, v)| format!("{}={}", enc(k), enc(v))).collect::<Vec<_>>().join("&")
}

/// Text of a reply: a mark at its start isn't JSON to JavaScript either.
pub fn body(bytes: &[u8]) -> Cow<'_, str> {
    String::from_utf8_lossy(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn as_the_patterns_found_them() {
        for (text, is) in [("<<set:MS>><<set:M>>Head hunter ", "Head hunter"), ("a<<b>c>>d<<e>>", "a<<b>c>>d"), ("<<<x>>y", "y"), ("<<x", "<<x"), ("<<a<<b>>c", "c"), ("", ""), ("1 << 2 >> 3", "1  3")] {
            assert_eq!(clean(text), is, "{text}");
        }
        for (text, is) in [("20 (Max)", Some(20.)), ("+20%", Some(20.)), ("--5", Some(-5.)), ("5-3", Some(5.)), ("é-7é", Some(-7.)), ("none", None)] {
            assert_eq!(first_number(text), is, "{text}");
        }
        for (text, is) in [("Waystone (Tier 15)", Some(15.)), ("(Tier x) (Tier 3)", Some(3.)), ("(Tier ) (Tier 3", None), ("Tier 4", None)] {
            assert_eq!(tier(text), is, "{text}");
        }
    }

    /// A PoE 2 sale keeps what marks a desecrated mod, and its unrevealed ones. A PoE 1 sale is as it was.
    #[test]
    fn a_sale_keeps_desecrated_mods() {
        let desecrated = json!({ "description": "+13% to Cold and Chaos Resistances", "domain": "desecrated", "flags": { "desecrated": true } });
        let veiled = json!({ "description": "Suffix Modifier \"of the Veil\"", "flags": { "veiled": true } });
        let sale = |realm: &str| tip(&json!({ "realm": realm, "frameType": 2, "typeLine": "Lazuli Ring", "explicitMods": [desecrated], "veiledMods": [veiled] })).unwrap();
        assert_eq!((&sale("poe2")["explicitMods"], &sale("poe2")["veiledMods"]), (&json!([desecrated]), &json!([veiled])));
        assert!(sale("pc")["veiledMods"].is_null());
    }

    /// The quick way and the careful way write the same.
    #[test]
    fn a_stash_item_either_way() {
        let whole = r#"{"typeLine":"<<set:MS>>Head hunter ","name":"A\u00e9\/b","baseType":"","frameType":3,"stackSize":12,"icon":"https:\/\/x/y.png","ilvl":80,
            "properties":[{"name":"Map Tier","values":[["16",0]]},{"name":"Level","values":[["20 (Max)",0]]},{"name":"Quality","values":[["+5%",1]]}],
            "sockets":[{"group":0},{"group":1},{"group":1},{}],"corrupted":true,"identified":false,"mutated":true,
            "enchantMods":["a","","b\"c"],"explicitMods":[{"description":"d","flags":{}},{"x":1},5,null," e "],"craftedMods":"no"}"#;
        let whole: Value = serde_json::from_str(whole).unwrap();
        let odd = [
            json!(null), json!(0), json!(1), json!(-3), json!(2.5), json!(7.0), json!(1e30), json!(4), json!(9), json!(true), json!(false), json!(""), json!(" x "), json!("a<<b>>c"), json!("Map Tier"),
            json!("\u{2028}\u{a0}q\u{a0}"), json!("\u{7f}é\n\\"), json!([]), json!({}), json!([[]]), json!([[1], { "group": 2 }, { "group": "2" }, null]), json!([{ "group": -1.5 }, { "group": -1.5 }]),
            json!(["a", "<<b>>", 3, { "description": "" }, { "description": "z" }]), json!([{ "name": "Level", "values": [] }, { "name": "Map Tier", "values": [["0"]] }]),
        ];
        let mut items = vec![whole.clone(), json!([1]), json!("x"), json!(null), json!({}), json!({ "typeLine": "Only this" })];
        for k in whole.as_object().unwrap().keys() {
            for v in &odd {
                for frame in [0, 3, 4] {
                    let mut i = whole.clone();
                    (i["frameType"], i[k]) = (json!(frame), v.clone());
                    items.push(i.clone());
                }
            }
            let mut i = whole.clone();
            i.as_object_mut().unwrap().shift_remove(k);
            items.push(i);
        }
        let texts = items.iter().map(|i| i.to_string()).chain([
            r#"{"typeLine":"a","typeLine":"b"}"#, r#"{"typeLine":"half \ud83d","icon":"\ud83d\ude00"}"#, r#"{"type\u004cine":"key","frameType":1e1}"#, r#"{ "typeLine" : "Map" , "properties":[{"name":"Map\u0020Tier","values":[["5"]]}] }"#,
        ].map(String::from));
        for t in texts {
            let careful = stash_item(&parse(t.as_bytes()).unwrap()).map_or(String::new(), |i| text(&i) + ",");
            let mut quick = vec![];
            stash_item_text(&t, &mut quick).unwrap();
            assert_eq!(String::from_utf8(quick).unwrap(), careful, "{t}");
        }
        assert!(stash_item_text("{\"typeLine\":}", &mut vec![]).is_none());
    }
}
