//! A listed item in the shape the item tooltip draws, all from what the trade
//! site sends with each listing.

use woke_base::text::capital;
use crate::js;
use serde::Serialize;
use serde_json::Value;

pub use woke_base::text::without_links as strip_links;

fn text<'a>(v: &'a Value, key: &str) -> Option<&'a str> {
    v.get(key)?.as_str()
}
pub(super) fn on(v: &Value, key: &str) -> bool {
    v.get(key) == Some(&Value::Bool(true))
}

/// A mod list of the item. A mod is plain text or an object naming its own kind.
pub(super) fn mods<'a>(item: &'a Value, list: &str) -> &'a [Value] {
    item.get(list).and_then(Value::as_array).map_or(&[], Vec::as_slice)
}
pub fn mod_text(m: &Value) -> String {
    strip_links(m.as_str().or_else(|| text(m, "description")).unwrap_or(""))
}
pub fn mod_domain(m: &Value) -> &str {
    let flag = |name| m.get("flags").is_some_and(|f| on(f, name));
    if flag("fractured") {
        "fractured"
    } else if flag("crafted") {
        "crafted"
    } else if flag("desecrated") {
        "desecrated"
    } else {
        text(m, "domain").unwrap_or("")
    }
}
/// The trade stat it is, "stat.implicit.stat_1880071428".
pub(super) fn mod_hash(m: &Value) -> Option<&str> {
    text(m, "hash").filter(|h| !h.is_empty())
}

/// A property's first value.
pub(super) fn prop_text(prop: &Value) -> Option<String> {
    prop.pointer("/values/0/0").filter(|v| !v.is_null()).map(js::text)
}
pub(super) fn quality_prop(item: &Value) -> Option<&Value> {
    // By type: its name varies, as in "Quality (Attack Modifiers)".
    mods(item, "properties").iter().find(|p| p.get("type").and_then(Value::as_u64) == Some(6))
}
/// The digits of a value: "+20%" is 20.
pub(super) fn digits(text: &str) -> f64 {
    js::number(&text.chars().filter(|c| c.is_ascii_digit() || *c == '.').collect::<String>())
}

/// 6L, 6S (six sockets, not all linked), 5L, else the socket count.
pub fn socket_summary(item: &Value) -> String {
    let sockets = mods(item, "sockets");
    let group = |s: &Value| s.get("group").and_then(Value::as_i64);
    let link = sockets.iter().map(|s| sockets.iter().filter(|o| group(o) == group(s)).count()).max().unwrap_or(0);
    match (sockets.len(), link) {
        (_, 6..) => "6L".into(),
        (6.., _) => "6S".into(),
        (_, 5) => "5L".into(),
        (0, _) => String::new(),
        (n, _) => format!("{n}S"),
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SocketDot {
    /// "r", "g", "b", "w", "a" or "dv".
    pub colour: String,
    /// Joined to the one before.
    pub link: bool,
}

pub fn socket_dots(item: &Value) -> Vec<SocketDot> {
    let sockets = mods(item, "sockets");
    let dot = |(i, s): (usize, &Value)| SocketDot {
        colour: text(s, "sColour").unwrap_or("").to_lowercase(),
        link: i > 0 && sockets[i - 1].get("group") == s.get("group"),
    };
    sockets.iter().enumerate().map(dot).collect()
}

/// Your item's sockets as dots, from the copy's "R-R-G B".
pub fn own_socket_dots(layout: &str) -> Vec<SocketDot> {
    let group = |g: &str| g.split('-').enumerate().map(|(i, c)| SocketDot { colour: c.to_lowercase(), link: i > 0 }).collect::<Vec<_>>();
    layout.split(' ').filter(|g| !g.is_empty()).flat_map(group).collect()
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct RuneSlot {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
}

/// PoE 2: the augment sockets in order, each with the rune or soul core in it.
pub fn rune_slots(item: &Value) -> Vec<RuneSlot> {
    // A socketed item's `socket` counts every socket, so keep the full list's index.
    let sockets = mods(item, "sockets").iter().enumerate().filter(|(_, s)| text(s, "type") == Some("rune"));
    sockets
        .map(|(i, _)| {
            let inside = mods(item, "socketedItems").iter().find(|x| x.get("socket").and_then(Value::as_u64) == Some(i as u64));
            inside.map_or_else(RuneSlot::default, |x| RuneSlot {
                name: text(x, "baseType").or_else(|| text(x, "typeLine")).map(String::from),
                icon: text(x, "icon").map(String::from),
            })
        })
        .collect()
}

fn sockets_text(item: &Value) -> String {
    let sockets = mods(item, "sockets");
    let colour = |s| text(s, "sColour").unwrap_or("");
    // PoE 2: "S S", as its copy says them.
    if sockets.iter().all(|s| colour(s).is_empty()) {
        return sockets.iter().map(|s| if text(s, "type") == Some("gem") { "G" } else { "S" }).collect::<Vec<_>>().join(" ");
    }
    let mut groups: Vec<(Option<i64>, Vec<&str>)> = vec![];
    for s in sockets {
        let group = s.get("group").and_then(Value::as_i64);
        match groups.iter_mut().find(|g| g.0 == group) {
            Some(g) => g.1.push(colour(s)),
            None => groups.push((group, vec![colour(s)])),
        }
    }
    groups.iter().map(|g| g.1.join("-")).collect::<Vec<_>>().join(" ")
}

/// PoE 2: the granted skills as the game writes them, "Level 17 Unleash".
pub fn skill_lines(item: &Value) -> Vec<String> {
    let mut out = vec![];
    for g in mods(item, "grantedSkills") {
        match g.as_str() {
            Some(line) => out.push(line.to_string()),
            None => out.extend(mods(g, "values").iter().filter_map(|v| v.get(0)?.as_str().map(String::from))),
        }
    }
    out.iter().map(|l| js::trim(&strip_links(l)).to_string()).filter(|l| !l.is_empty()).collect()
}

/// The item as its tooltip draws it.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TipItem {
    /// "NORMAL", "MAGIC", "RARE", "UNIQUE" or "RELIC".
    pub rarity: &'static str,
    pub name: String,
    pub base: String,
    pub sockets: String,
    pub implicits: Vec<String>,
    /// How many of those, the first ones, are enchantments.
    #[serde(skip)]
    pub enchant_lines: usize,
    pub mods: Vec<String>,
    /// "fractured", "crafted", "cultivated", "desecrated" (both PoE 2) or "", one a mod.
    pub mod_kinds: Vec<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quality: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub armour: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub evasion: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub energy_shield: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ward: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub item_level: Option<f64>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub granted_skills: Vec<String>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub corrupted: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub twice_corrupted: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub sanctified: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub mirrored: bool,
    pub influences: Vec<String>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub vestigial: bool,
}

/// What only armour and weapons list: a white item with none of these is no gear.
const WHITE_GEAR: [&str; 8] =
    ["Armour", "Evasion Rating", "Energy Shield", "Ward", "Physical Damage", "Attacks per Second", "Chance to Block", "Block chance"];

/// None for what has no mods to show: gems, currency and the like.
pub fn tip_item(item: &Value) -> Option<TipItem> {
    let rarity = match item.get("frameType").and_then(Value::as_i64) {
        Some(0) => "NORMAL",
        Some(1) => "MAGIC",
        Some(2) => "RARE",
        Some(3) => "UNIQUE",
        Some(9) => "RELIC",
        Some(4..=8) => return None,
        // A frame that is no rarity, such as a Viscera's, still names one.
        _ => match text(item, "rarity")? {
            "Normal" => "NORMAL",
            "Magic" => "MAGIC",
            "Rare" => "RARE",
            "Unique" => "UNIQUE",
            _ => return None,
        },
    };
    let texts = |list: &str| mods(item, list).iter().map(mod_text).filter(|t| !t.is_empty()).collect::<Vec<_>>();
    let listed = |keep: &dyn Fn(&str) -> bool| -> Vec<String> {
        mods(item, "explicitMods").iter().filter(|m| keep(mod_domain(m))).map(mod_text).filter(|t| !t.is_empty()).collect()
    };
    let of = |domain: &'static str| listed(&|d| d == domain);
    let enchants = [texts("enchantMods"), of("enchant")].concat();
    let enchant_lines = enchants.len();
    let implicits = [enchants, texts("implicitMods"), of("implicit")].concat();
    let fractured = [texts("fracturedMods"), of("fractured")].concat();
    let is_plain = |m: &&Value| !["enchant", "implicit", "fractured", "crafted"].contains(&mod_domain(m)) && !mod_text(m).is_empty();
    let own: Vec<&Value> = mods(item, "explicitMods").iter().filter(is_plain).collect();
    let utility = texts("utilityMods");
    let plain_kinds: Vec<&str> = std::iter::repeat_n("", utility.len()).chain(own.iter().map(|m| if m.get("flags").is_some_and(|f| on(f, "mutated")) { "cultivated" } else if mod_domain(m) == "desecrated" { "desecrated" } else { "" })).collect();
    let plain = [utility, own.into_iter().map(mod_text).collect()].concat();
    let crafted = [texts("craftedMods"), of("crafted")].concat();
    let mod_kinds = [vec!["fractured"; fractured.len()], plain_kinds, vec!["crafted"; crafted.len()]].concat();
    let mod_lines = [fractured, plain, crafted].concat();

    let props = mods(item, "properties");
    let name_of = |p: &Value| text(p, "name").map(strip_links).unwrap_or_default();
    let item_level = item.get("ilvl").and_then(Value::as_f64);
    // White maps, flasks and contracts keep their name lookup instead.
    let white_gear =
        || rarity == "NORMAL" && js::truthy(item_level).is_some() && props.iter().any(|p| WHITE_GEAR.contains(&name_of(p).as_str()));
    if mod_lines.is_empty() && implicits.is_empty() && !white_gear() {
        return None;
    }
    let number = |p: Option<&Value>| p.and_then(prop_text).map(|t| digits(&t)).filter(|n| n.is_finite() && *n > 0.0);
    let named = |name: &str| number(props.iter().find(|p| name_of(p) == name));
    Some(TipItem {
        rarity,
        name: text(item, "name").unwrap_or("").into(),
        base: text(item, "typeLine").or_else(|| text(item, "baseType")).unwrap_or("").into(),
        sockets: sockets_text(item),
        implicits,
        enchant_lines,
        mods: mod_lines,
        mod_kinds,
        quality: number(quality_prop(item)),
        armour: named("Armour"),
        evasion: named("Evasion Rating"),
        energy_shield: named("Energy Shield"),
        ward: named("Ward"),
        item_level,
        granted_skills: skill_lines(item),
        corrupted: on(item, "corrupted"),
        twice_corrupted: on(item, "doubleCorrupted"),
        sanctified: on(item, "sanctified"),
        mirrored: on(item, "mirrored"),
        influences: item.get("influences").and_then(Value::as_object).map(|o| o.keys().map(|k| capital(k)).collect()).unwrap_or_default(),
        vestigial: on(item, "vestigial"),
    })
}

/// PoE 2: the gem tooltip a gem's row opens.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct GemTip {
    pub name: String,
    /// "20/20c": level, quality and corrupted, as poe.ninja writes it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variant: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sockets: Option<usize>,
}

/// `level` and `quality` are the listing's own ("20 (Max)", "+20%").
pub fn gem_tip(item: &Value, level: Option<&str>, quality: Option<&str>) -> Option<GemTip> {
    if item.get("frameType").and_then(Value::as_i64) != Some(4) {
        return None;
    }
    let name = text(item, "typeLine").or_else(|| text(item, "baseType")).filter(|n| !n.is_empty())?;
    let first = |t: Option<&str>| -> u32 {
        let t = t.unwrap_or("").trim_start_matches(|c: char| !c.is_ascii_digit());
        t[..t.find(|c: char| !c.is_ascii_digit()).unwrap_or(t.len())].parse().unwrap_or(0)
    };
    let (level, quality) = (first(level), first(quality));
    let sockets = mods(item, "sockets").len();
    Some(GemTip {
        name: name.into(),
        variant: (level > 0).then(|| {
            let q = if quality > 0 { format!("/{quality}") } else { String::new() };
            format!("{level}{q}{}", if on(item, "corrupted") { "c" } else { "" })
        }),
        sockets: (sockets > 0).then_some(sockets),
    })
}
