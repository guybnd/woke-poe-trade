//! A column for each stat ticked in the filters, read from what the trade site
//! already sends with every listing.

use super::tip::{mod_domain, mod_hash, mod_text, mods, prop_text, skill_lines, strip_links};
use crate::js;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::LazyLock;
use woke_core::GameData;
use woke_core::data::{Decimals, StatOrGroup};
use woke_core::parser::ParsedItem;
use woke_core::parser::meta::ItemCategory;
use woke_core::parser::modifiers::ModifierType;
use woke_core::parser::stats::{lines_to_stats, parse_stat};

/// What a column needs of a filter row. An empty number box is None.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct StatRow {
    pub trade_id: Vec<String>,
    pub stat_ref: String,
    /// The row's own wording, for the header's hover.
    pub text: String,
    pub disabled: bool,
    /// A group's own row, which has no number.
    pub is_group: bool,
    pub not: bool,
    pub has_option: bool,
    /// A number this map hasn't got, added on the map strip.
    pub map_extra: bool,
    pub roll: Option<RowRoll>,
    /// A swap pick: the row searches the mod as any of these.
    pub swap: Vec<SwapKey>,
    /// A total's parts, each mod's ref and how many times it counts: the price
    /// crate's `rule_parts`, or a cluster jewel's resistance lines.
    pub total: Option<Vec<(String, f64)>>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct RowRoll {
    pub value: f64,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub dp: bool,
    pub is_negated: bool,
    /// 1: higher is better, -1: lower is, 0: neither; None when not worked out.
    pub better: Option<i8>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct SwapKey {
    pub label: String,
    #[serde(rename = "ref")]
    pub ref_: String,
}

/// A mod added under the stats, with its group.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AddedRow {
    pub stat_ref: String,
    pub trade_id: Vec<String>,
    /// "pseudo", "explicit", "implicit", "crafted", "fractured", "enchant" or "rune".
    pub kind: String,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub disabled: bool,
    pub group: u32,
    /// In a Not group: no listing has it, so it gets no column.
    pub not_group: bool,
    pub total: Option<Vec<(String, f64)>>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Prop {
    /// The site's own number at 20% quality, which the filters search on.
    Extended(&'static str),
    /// PoE 1's name, then PoE 2's.
    Named(&'static [&'static str]),
    /// Also listed as a pseudo line when the search asked: (that name, the property's).
    MapMore(&'static str, &'static str),
    RuneSockets,
}

#[derive(Clone, Debug, PartialEq)]
enum Source {
    Property(Prop),
    SkillLevel(String),
    Total { parts: Vec<(String, f64)>, negated: bool, pseudo_id: Option<String> },
    Mod { refs: Vec<String>, labels: Vec<String>, ids: Vec<String>, domains: Vec<String>, negated: bool, pseudo_id: Option<String> },
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Column {
    pub key: String,
    pub label: String,
    pub title: String,
    /// Your item's number; None when it hasn't got the mod.
    pub yours: Option<f64>,
    pub better: i8,
    /// Shows decimals, as many as its size calls for unless `places` says.
    pub dp: bool,
    #[serde(skip)]
    places: Option<u8>,
    /// Shown, but a newly ticked one searches again instead of filtering here.
    pub show_only: bool,
    #[serde(skip)]
    source: Source,
}

impl Column {
    /// The listing's number is one the loaded listings can be checked against.
    pub(super) fn can_filter(&self, ids: usize) -> bool {
        !self.show_only
            && match &self.source {
                Source::Mod { pseudo_id: Some(_), .. } => false,
                // Several ids are searched as "any one of them"; a column adds them up.
                Source::Mod { labels, .. } => !labels.is_empty() || ids <= 1,
                _ => true,
            }
    }
}

/// The columns read by id: label, where from, and whether it only shows.
fn property(id: &str) -> Option<(&'static str, Prop, bool)> {
    use Prop::*;
    Some(match id {
        "item.armour" => ("AR", Extended("ar"), false),
        "item.evasion_rating" => ("EV", Extended("ev"), false),
        "item.energy_shield" => ("ES", Extended("es"), false),
        "item.ward" => ("Ward", Extended("ward"), false),
        "item.rune_sockets" => ("Sockets", RuneSockets, false),
        "item.block" => ("Block", Named(&["Chance to Block", "Block chance"]), false),
        "item.base_percentile" => ("Base", Extended("base_defence_percentile"), false),
        "item.total_dps" => ("DPS", Extended("dps"), false),
        "item.physical_dps" => ("pDPS", Extended("pdps"), false),
        "item.elemental_dps" => ("eDPS", Extended("edps"), false),
        "item.aps" => ("APS", Named(&["Attacks per Second"]), false),
        "item.crit" => ("Crit", Named(&["Critical Strike Chance", "Critical Hit Chance"]), false),
        "item.map_item_quantity" => ("Qty", Named(&["Item Quantity"]), true),
        "item.map_item_rarity" => ("Rarity", Named(&["Item Rarity"]), true),
        "item.map_pack_size" => ("Pack", Named(&["Monster Pack Size", "Pack Size"]), true),
        "item.map_drop_chance" => ("Drop", Named(&["Waystone Drop Chance"]), true),
        "item.map_rare_monsters" => ("Rares", Named(&["Monster Rarity", "Rare Monsters"]), true),
        "item.map_magic_monsters" => ("Effect", Named(&["Monster Effectiveness", "Magic Monsters"]), true),
        "item.map_revives" => ("Revive", Named(&["Revives Available"]), true),
        "item.map_atlas_drops" => ("Atlas", Named(&["Atlas Drops"]), true),
        "pseudo.pseudo_map_more_currency_drops" => ("Curr", MapMore("more currency", "More Currency"), true),
        // The map says Threads since 3.30; the pseudo filter keeps the old name.
        "pseudo.pseudo_map_more_scarab_drops" => ("Thread", MapMore("more scarabs", "More Threads"), true),
        "pseudo.pseudo_map_more_map_drops" => ("Maps", MapMore("more maps", "More Maps"), true),
        "pseudo.pseudo_map_more_card_drops" => ("Cards", MapMore("more divination cards", "More Divination Cards"), true),
        _ => return None,
    })
}

fn named(item: &Value, names: &[&str]) -> Option<f64> {
    let prop = item.get("properties")?.as_array()?.iter().find(|p| {
        p.get("name").and_then(Value::as_str).is_some_and(|n| names.contains(&strip_links(n).as_str()))
    })?;
    Some(js::parse_float(&prop_text(prop)?)).filter(|n| n.is_finite())
}

/// "+205% More Currency" or "More Currency: +205%".
fn map_more_line(text: &str, name: &str) -> Option<f64> {
    let t = text.to_ascii_lowercase();
    let number = t
        .strip_suffix(name)
        .and_then(|n| n.strip_suffix("% "))
        .or_else(|| t.strip_prefix(name)?.strip_prefix(": ")?.strip_suffix('%'))?;
    let number = number.strip_prefix('+').unwrap_or(number);
    let digits = number.strip_prefix('-').unwrap_or(number);
    let plain = !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit() || b == b'.');
    plain.then(|| js::parse_float(number))
}

impl Prop {
    fn read(self, item: &Value) -> Option<f64> {
        match self {
            Prop::Extended(key) => item.get("extended")?.get(key)?.as_f64(),
            Prop::Named(names) => named(item, names),
            Prop::MapMore(line, prop) => named(item, &[prop])
                .or_else(|| mods(item, "pseudoMods").iter().find_map(|m| map_more_line(&mod_text(m), line))),
            Prop::RuneSockets => {
                let n = item.get("sockets")?.as_array()?.iter().filter(|s| s.get("type").and_then(Value::as_str) == Some("rune")).count();
                (n > 0).then_some(n as f64)
            }
        }
    }
}

/// "Level 17 Eternal Screams (Max Level 18)".
fn skill_level(item: &Value, name: &str) -> Option<f64> {
    skill_lines(item).iter().find_map(|line| {
        let rest = line.strip_prefix("Level ")?;
        let (level, mut skill) = rest.split_once(' ')?;
        if let Some((s, max)) = skill.rsplit_once(" (Max Level ")
            && max.strip_suffix(')').is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
        {
            skill = s;
        }
        (skill == name).then(|| level.parse().ok())?
    })
}

/// The first whose words are all in the ref, in order, names it.
const LABELS: &[(&[&str], &str)] = &[
    (&["as extra fire damage"], "→Fire"),
    (&["as extra cold damage"], "→Cold"),
    (&["as extra lightning damage"], "→Light"),
    (&["as extra chaos damage"], "→Chaos"),
    (&["total elemental resistance"], "Res"),
    (&["total resistance"], "Res"),
    (&["fire resistance"], "Fire"),
    (&["cold resistance"], "Cold"),
    (&["lightning resistance"], "Light"),
    (&["chaos resistance"], "Chaos"),
    (&["elemental resistance"], "Res"),
    (&["maximum life"], "Life"),
    (&["maximum mana"], "Mana"),
    (&["energy shield per second"], "Regen"),
    (&["regenerate ", "energy shield"], "Regen"),
    (&["maximum energy shield"], "ES"),
    (&["increased energy shield"], "ES"),
    (&["life regeneration"], "Regen"),
    (&["regenerate ", "life"], "Regen"),
    (&["movement speed"], "MS"),
    (&["attack speed"], "AS"),
    (&["cast speed"], "CS"),
    (&["critical strike multiplier"], "Multi"),
    (&["critical strike chance"], "Crit"),
    (&["all attributes"], "Attr"),
    (&["strength"], "Str"),
    (&["dexterity"], "Dex"),
    (&["intelligence"], "Int"),
    (&["spell damage"], "Spell"),
    (&["suppress"], "Supp"),
    (&["stun and block"], "Stun"),
];
const LABEL_FILLER: &[&str] = &[
    "increased", "reduced", "more", "less", "to", "of", "the", "a", "an", "and", "with", "from", "your", "chance", "adds", "added",
    "additional", "total", "maximum", "global", "gain",
];
const LABEL_MAX: usize = 6;

/// A word short enough for a narrow column.
pub fn column_label(stat_ref: &str) -> String {
    let text = stat_ref.to_ascii_lowercase();
    let has = |parts: &[&str]| {
        let mut rest = text.as_str();
        parts.iter().all(|p| match rest.find(p) {
            Some(at) => {
                rest = &rest[at + p.len()..];
                true
            }
            None => false,
        })
    };
    if let Some((_, label)) = LABELS.iter().find(|(parts, _)| has(parts)) {
        return (*label).into();
    }
    let word_end = |rest: &str| !rest.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_');
    if text.match_indices("aura").any(|(i, _)| {
        let rest = &text[i + 4..];
        word_end(rest) || rest.strip_prefix('s').is_some_and(word_end)
    }) {
        return "Aura".into();
    }
    if has(&["explicit ", "modifier"]) {
        return "Enchnt".into();
    }
    let word = stat_ref
        .split(|c: char| !c.is_ascii_alphabetic())
        .find(|w| !w.is_empty() && !LABEL_FILLER.contains(&w.to_ascii_lowercase().as_str()))
        .unwrap_or(stat_ref);
    let mut chars = word.chars().take(LABEL_MAX);
    chars.next().map(|c| c.to_uppercase().chain(chars).collect()).unwrap_or_default()
}

/// An id without its search hint: "{empty}fractured.stat_1".
fn without_hint(id: &str) -> &str {
    id.strip_prefix('{').and_then(|r| r.split_once('}')).map_or(id, |(_, rest)| rest)
}
fn stat_number(id: &str) -> &str {
    let id = without_hint(id);
    id.split_once('.').map_or(id, |(_, n)| n)
}
fn domain(id: &str) -> &str {
    without_hint(id).split('.').next().unwrap_or("")
}
/// "explicit.stat_1": a hinted id counts scaled, and other ids may not be what
/// a listing's hash names.
fn is_plain_id(id: &str) -> bool {
    id.split_once(".stat_").is_some_and(|(kind, n)| {
        !kind.is_empty() && kind.bytes().all(|b| b.is_ascii_lowercase()) && !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())
    })
}

fn source_of(row: &StatRow, negated: bool) -> Option<Source> {
    let id = row.trade_id.first()?;
    if let Some((_, prop, _)) = property(id) {
        return Some(Source::Property(prop));
    }
    if id.starts_with("skill.") {
        let name = row.stat_ref.strip_prefix("Grants Skill: ").unwrap_or(&row.stat_ref);
        return Some(Source::SkillLevel(name.into()));
    }
    // Any other item.* filter (map rewards, heist jobs) has nothing to read.
    if id.starts_with("item.") {
        return None;
    }
    let pseudo_id = id.starts_with("pseudo.").then(|| id.clone());
    if let Some(parts) = &row.total {
        return Some(Source::Total { parts: parts.clone(), negated: negated && pseudo_id.is_some(), pseudo_id });
    }
    if pseudo_id.is_some() {
        // No rule for it: the mod wherever it is on the listing.
        let (labels, ids) = (vec![], vec![]);
        return Some(Source::Mod { refs: vec![row.stat_ref.clone()], labels, ids, domains: vec!["pseudo".into()], negated, pseudo_id });
    }
    let plain = row.swap.is_empty() && row.trade_id.iter().all(|t| is_plain_id(t));
    Some(Source::Mod {
        refs: if row.swap.is_empty() { vec![row.stat_ref.clone()] } else { row.swap.iter().map(|k| k.ref_.clone()).collect() },
        labels: row.swap.iter().map(|k| k.label.clone()).collect(),
        ids: if plain { row.trade_id.iter().map(|t| stat_number(t).to_string()).collect() } else { vec![] },
        domains: row.trade_id.iter().map(|t| domain(t).to_string()).collect(),
        negated,
        pseudo_id: None,
    })
}

/// The column of one row, if a listing can answer it. `index`: its place in the list.
pub fn stat_column(index: usize, row: &StatRow) -> Option<Column> {
    let roll = row.roll?;
    if row.is_group || row.disabled || row.not || row.has_option {
        return None;
    }
    // A value every listing must equal adds nothing to compare.
    if roll.better == Some(0) && roll.min == roll.max {
        return None;
    }
    let source = source_of(row, roll.is_negated)?;
    let id = &row.trade_id[0];
    let known = property(id);
    Some(Column {
        // The index: a corrupted item can have two rows on one stat.
        key: format!("{index}|{}|{}", row.trade_id.join("|"), row.stat_ref),
        label: match (known, row.swap.as_slice()) {
            (Some((label, ..)), _) => label.into(),
            _ if id.starts_with("skill.") => "Skill".into(),
            (_, []) => column_label(&row.stat_ref),
            (_, [only]) => column_label(&only.ref_),
            _ => "Any".into(),
        },
        title: row.text.clone(),
        yours: Some(if row.map_extra { roll.min.unwrap_or(0.0) } else { roll.value }),
        better: roll.better.unwrap_or(0),
        dp: roll.dp,
        places: None,
        show_only: known.is_some_and(|k| k.2),
        source,
    })
}

pub fn stat_columns(rows: &[StatRow]) -> Vec<Column> {
    rows.iter().enumerate().filter_map(|(i, r)| stat_column(i, r)).collect()
}

/// The same, with each row's set number of decimals (the price crate's
/// `dp_places`), which a few PoE 2 stats have.
pub fn stat_columns_with_places(rows: &[StatRow], places: &[Option<u8>]) -> Vec<Column> {
    let mut columns = stat_columns(rows);
    for c in &mut columns {
        // The key starts with the row's place in the list.
        let row = c.key.split('|').next().and_then(|n| n.parse::<usize>().ok());
        c.places = row.and_then(|n| places.get(n).copied().flatten());
    }
    columns
}

/// The ref is the game's negated wording ("#% reduced Effect of Shock on you"):
/// read as a negative number, but shown and searched as positive.
fn ref_negated(data: &GameData, ref_: &str) -> bool {
    let Some(found) = data.stat_by_ref(ref_) else { return false };
    let stat = match &found {
        StatOrGroup::Stat(s) => Some(&**s),
        StatOrGroup::Group(g) => g.stats.iter().find(|s| s.ref_ == ref_),
    };
    stat.and_then(|s| s.matchers.iter().find(|m| m.string == ref_)).is_some_and(|m| m.negates())
}

/// Your item's number for an added mod it has anyway: its row's, or its own lines added up.
fn own_number(data: &GameData, m: &AddedRow, rows: &[StatRow], item: Option<&ParsedItem>) -> Option<f64> {
    let kinds: &[&str] = if m.kind == "explicit" { &["explicit", "fractured"] } else { &[&m.kind] };
    let row = rows.iter().find_map(|r| {
        let roll = r.roll.filter(|_| !r.is_group && r.stat_ref == m.stat_ref)?;
        kinds.contains(&domain(r.trade_id.first().map_or("", String::as_str))).then_some(roll.value)
    });
    if row.is_some() || m.kind == "pseudo" {
        return row;
    }
    let total = sum(item?
        .stats_by_type
        .iter()
        .filter(|c| c.stat.ref_ == m.stat_ref && kinds.contains(&c.kind.as_str()))
        .flat_map(|c| &c.sources)
        .filter_map(|s| s.contributes.map(|r| r.value).or(s.stat.roll.as_ref().map(|r| r.value))))?;
    Some(if ref_negated(data, &m.stat_ref) { -total } else { total })
}

fn range_text(min: Option<f64>, max: Option<f64>) -> String {
    let n = js::num;
    match (min, max) {
        (Some(a), Some(b)) => format!("{} to {}", n(a), n(b)),
        (Some(a), None) => format!("{} or more", n(a)),
        (None, Some(b)) => format!("{} or less", n(b)),
        (None, None) => "any value".into(),
    }
}

/// A column for each mod added under the stats, after the item's own.
pub fn added_columns(data: &GameData, added: &[AddedRow], rows: &[StatRow], item: Option<&ParsedItem>) -> Vec<Column> {
    let column = |(index, m): (usize, &AddedRow)| {
        if m.disabled || m.trade_id.is_empty() || m.not_group {
            return None;
        }
        let row = StatRow { trade_id: m.trade_id.clone(), stat_ref: m.stat_ref.clone(), total: m.total.clone(), ..Default::default() };
        let stat_dp = data.stat_by_ref(&m.stat_ref).is_some_and(|s| s.stats().iter().any(|s| s.dp.is_some_and(Decimals::is_on)));
        let dp = stat_dp || [m.min, m.max].into_iter().flatten().any(|n| n.fract() != 0.0);
        let kind = match m.kind.as_str() {
            "pseudo" => "pseudo total",
            "rune" => "augment",
            other => other,
        };
        Some(Column {
            // The index: the same mod can sit in a group twice.
            key: format!("added|{index}|{}|{}|{}", m.group, m.kind, m.stat_ref),
            label: property(&m.trade_id[0]).map_or_else(|| column_label(&m.stat_ref), |p| p.0.into()),
            title: format!("{}\nAdded mod ({kind}), {}", m.stat_ref, range_text(m.min, m.max)),
            yours: own_number(data, m, rows, item).map(|v| round_roll(v, dp, None)),
            better: 1,
            dp,
            places: None,
            show_only: false,
            source: source_of(&row, ref_negated(data, &m.stat_ref))?,
        })
    };
    added.iter().enumerate().filter_map(column).collect()
}

#[derive(Clone, Debug, PartialEq, Serialize)]
struct ListedStat {
    ref_: String,
    domain: String,
    value: f64,
    /// The stat the listing names for this line ("stat_681332047").
    id: Option<String>,
    pseudo_id: Option<String>,
}

/// A listing's mod lines read once, for all its columns: keep it with the listing.
#[derive(Clone, Debug, Default)]
pub struct ListedStats(Vec<ListedStat>);

/// Each list and what the filters search its mods as.
const LISTS: [(&str, &str); 8] = [
    ("implicitMods", "implicit"),
    ("enchantMods", "enchant"),
    ("fracturedMods", "fractured"),
    ("craftedMods", "crafted"),
    ("explicitMods", "explicit"),
    ("utilityMods", "explicit"),
    ("runeMods", "rune"),
    ("scourgeMods", "scourge"),
];

static NUMBERS: LazyLock<Option<regex::Regex>> = LazyLock::new(|| regex::Regex::new(r"[+-]?\d+(?:\.\d+)?").ok());

/// The text with each number as "#", and the numbers.
fn hashed(text: &str) -> (String, Vec<f64>) {
    let Some(re) = &*NUMBERS else { return (text.into(), vec![]) };
    let numbers = re.find_iter(text).map(|m| js::number(m.as_str())).collect();
    (re.replace_all(text, "#").into_owned(), numbers)
}

/// A line PoE 2 lists under rune ids only: core reads the kinds an item's copy has, and rune isn't one.
fn rune_line(data: &GameData, line: &str) -> Option<(String, f64)> {
    let (text, numbers) = hashed(line);
    // The sign stays in the wording: "+5% to ..." is "#% to ..." in PoE 2's data.
    let (stat, matcher) = data.stat_by_match(&text)?;
    if !stat.trade.ids.has("rune") || numbers.is_empty() {
        return None;
    }
    let mean = numbers.iter().sum::<f64>() / numbers.len() as f64;
    Some((stat.ref_.clone(), if matcher.negates() { -mean } else { mean }))
}

impl ListedStats {
    /// `category`: the checked item's.
    pub fn read(data: &GameData, item: &Value, category: Option<&ItemCategory>) -> ListedStats {
        let mut out = vec![];
        for (list, list_domain) in LISTS {
            for m in mods(item, list) {
                let text = mod_text(m);
                if text.is_empty() {
                    continue;
                }
                // Only explicitMods mixes kinds. Elsewhere a mod's own domain can
                // be a mechanic, while its list says what the filters search.
                let own = if list == "explicitMods" { mod_domain(m) } else { "" };
                read_lines(data, &text, if own.is_empty() { list_domain } else { own }, category, mod_hash(m), &mut out);
            }
        }
        out.extend(mods(item, "pseudoMods").iter().filter_map(|m| pseudo_line(data, m)));
        ListedStats(out)
    }

    /// The explicit-kind stats with their numbers, for telling which of several mods it has.
    pub fn explicits(&self) -> impl Iterator<Item = (&str, f64)> {
        self.0
            .iter()
            .filter(|s| !["implicit", "enchant", "rune", "pseudo", "scourge"].contains(&s.domain.as_str()))
            .map(|s| (s.ref_.as_str(), s.value))
    }
}

fn read_lines(data: &GameData, text: &str, domain: &str, category: Option<&ItemCategory>, hash: Option<&str>, out: &mut Vec<ListedStat>) {
    let kind = match domain {
        "implicit" => ModifierType::Implicit,
        "enchant" => ModifierType::Enchant,
        "fractured" => ModifierType::Fractured,
        "crafted" => ModifierType::Crafted,
        "scourge" => ModifierType::Scourge,
        _ => ModifierType::Explicit,
    };
    let start = out.len();
    let lines: Vec<String> = text.split('\n').map(String::from).collect();
    // A line that can't be read counts as no stat.
    let _ = lines_to_stats(data, &lines, |line, unscalable| {
        let read = |kind| parse_stat(data, line, unscalable, kind, category).ok().flatten();
        let mut push = |ref_: &str, value: f64| {
            out.push(ListedStat { ref_: ref_.into(), domain: domain.into(), value, id: None, pseudo_id: None });
        };
        if domain == "rune"
            && let Some((ref_, value)) = rune_line(data, line)
        {
            push(&ref_, value);
            return Ok(true);
        }
        let found = read(kind).or_else(|| if kind == ModifierType::Explicit { None } else { read(ModifierType::Explicit) });
        if let Some(f) = &found
            && let Some(roll) = &f.roll
        {
            push(&f.stat.ref_, roll.value);
        }
        Ok(found.is_some())
    });
    // The hash names one stat: only a line read as exactly one takes it.
    if let Some(hash) = hash
        && out.len() == start + 1
    {
        out[start].id = Some(stat_number(hash.strip_prefix("stat.").unwrap_or(hash)).into());
    }
}

/// "+45% total to Fire Resistance": which pseudo it is, by its hash or its wording.
fn pseudo_line(data: &GameData, m: &Value) -> Option<ListedStat> {
    let text = mod_text(m);
    let (ref_, numbers) = hashed(js::trim(&text));
    if numbers.is_empty() {
        return None;
    }
    let id = |ref_: &str| data.pseudo_stat_by_ref(ref_)?.trade.ids.get("pseudo")?.first().cloned();
    let pseudo_id = match mod_hash(m).filter(|h| h.starts_with("stat.pseudo.")) {
        Some(h) => h["stat.".len()..].to_string(),
        // Signs aside: "-15% total" is the "+#% total" stat; PoE 2's refs have no "+".
        None => id(&ref_).or_else(|| ref_.starts_with('#').then(|| id(&format!("+{ref_}")))?)?,
    };
    let value = numbers.iter().sum::<f64>() / numbers.len() as f64;
    Some(ListedStat { ref_, domain: "pseudo".into(), value, id: None, pseudo_id: Some(pseudo_id) })
}

/// A fractured mod still counts as an explicit one on the trade site.
fn domain_matches(domains: &[String], domain: &str) -> bool {
    let has = |d: &str| domains.iter().any(|x| x == d);
    // The site's pseudo lines are only read by their id; a pseudo counts the mod wherever it is.
    domain != "pseudo"
        && (has(domain) || has("pseudo") || (has("explicit") && !["implicit", "enchant", "crafted", "rune", "scourge"].contains(&domain)))
}

fn sum(values: impl Iterator<Item = f64>) -> Option<f64> {
    values.reduce(|a, b| a + b)
}

/// PoE 2's refs drop PoE 1's leading "+", so a rule's wording matches either there.
fn same_ref(rule: &str, ref_: &str, poe2: bool) -> bool {
    rule == ref_ || (poe2 && rule.strip_prefix('+') == Some(ref_))
}

impl Column {
    /// A swap pick's best element on the listing, by its place among the picks: the search wants any one of them.
    fn best_picked(&self, stats: &ListedStats) -> Option<(usize, f64)> {
        let Source::Mod { refs, labels, domains, .. } = &self.source else { return None };
        if labels.is_empty() {
            return None;
        }
        let mut best: Option<(usize, f64)> = None;
        for (i, ref_) in refs.iter().enumerate() {
            let of = stats.0.iter().filter(|s| s.ref_ == *ref_ && domain_matches(domains, &s.domain));
            if let Some(v) = sum(of.map(|s| s.value))
                && best.is_none_or(|(_, b)| v > b)
            {
                best = Some((i, v));
            }
        }
        best
    }

    /// The listing's number, or None when it can't be read. `stats` are `item`'s.
    pub fn value(&self, item: &Value, stats: &ListedStats, poe2: bool) -> Option<f64> {
        let (negated, pseudo_id) = match &self.source {
            Source::Property(p) => return p.read(item),
            Source::SkillLevel(name) => return skill_level(item, name),
            Source::Total { negated, pseudo_id, .. } | Source::Mod { negated, pseudo_id, .. } => (*negated, pseudo_id),
        };
        // A "reduced" filter shows its number as positive, so the listing's must match.
        let sign = |v: f64| if negated { -v } else { v };
        // The trade site's own total, when the search asked for it.
        if let Some(own) = pseudo_id.as_ref().and_then(|id| stats.0.iter().find(|s| s.pseudo_id.as_ref() == Some(id))) {
            return Some(sign(own.value));
        }
        match &self.source {
            Source::Total { parts, .. } => sum(stats.0.iter().filter(|s| s.domain != "pseudo").filter_map(|s| {
                parts.iter().find(|(ref_, _)| same_ref(ref_, &s.ref_, poe2)).map(|(_, times)| s.value * times)
            })),
            Source::Mod { labels, .. } if !labels.is_empty() => self.best_picked(stats).map(|b| b.1),
            Source::Mod { refs, ids, domains, .. } => sum(stats
                .0
                .iter()
                .filter(|s| {
                    // By its stat number when the listing names it, else by its wording:
                    // the same words can be a local or a global stat.
                    domain_matches(domains, &s.domain)
                        && match &s.id {
                            Some(id) if !ids.is_empty() => ids.contains(id),
                            _ => refs.contains(&s.ref_),
                        }
                })
                .map(|s| s.value)),
            _ => None,
        }
        .map(sign)
    }

    /// Which of a swap pick's keys the number is for ("Cold").
    pub fn picked_label(&self, stats: &ListedStats) -> Option<&str> {
        let (at, _) = self.best_picked(stats)?;
        let Source::Mod { labels, .. } = &self.source else { return None };
        labels.get(at).map(String::as_str)
    }

    pub fn text(&self, value: Option<f64>) -> String {
        value.map_or_else(|| "–".into(), |v| js::num(round_roll(v, self.dp, self.places)))
    }

    /// Where the listing's number sits against yours.
    pub fn tone(&self, value: Option<f64>) -> Option<Tone> {
        let yours = self.yours?;
        let diff = round_roll(value?, self.dp, self.places) - yours;
        if diff == 0.0 {
            return None;
        }
        let share = if yours == 0.0 { 1.0 } else { diff.abs() / yours.abs() };
        Some(Tone { higher: diff > 0.0, strength: js::round((share / FULL_AT).min(1.0) * 100.0) / 100.0 })
    }
}

/// `strength`: 0 to 1, how far from yours; fixed to yours, so it never shifts as listings load.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Tone {
    pub higher: bool,
    pub strength: f64,
}

/// This far from yours, as a share of it, gets the full colour.
const FULL_AT: f64 = 0.05;

fn round_roll(value: f64, dp: bool, places: Option<u8>) -> f64 {
    let places = match (places, value.abs()) {
        (Some(n), _) => i32::from(n),
        (None, a) if !dp || a >= 10.0 => 0,
        (None, a) if a < 2.3 => 2,
        _ => 1,
    };
    let rounding = 10f64.powi(places);
    // 1.15 * 100 is 114.999...: a nudge away from zero keeps the float error out.
    let scaled = value * rounding;
    (scaled + js::sign(scaled) * 1e-9).trunc() / rounding
}

const STAT_WIDTH: f64 = 50.0;
const MORE_WIDTH: f64 = 22.0;

/// How many stat columns fit once the table's other columns have their room.
pub fn columns_that_fit(table_width: f64, other_columns: f64, text_scale: f64, total: usize) -> usize {
    if table_width <= 0.0 {
        return 4;
    }
    let fit = |reserved: f64| ((table_width - reserved * text_scale) / (STAT_WIDTH * text_scale)).floor().max(0.0) as usize;
    let all = fit(other_columns);
    // Hiding any means room for the "+N" column as well.
    if total > all { fit(other_columns + MORE_WIDTH) } else { all }.max(1)
}
