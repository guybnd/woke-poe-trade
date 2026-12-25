//! One league's prices as poe.ninja sent them. The text is kept and searched,
//! not turned into objects: tens of thousands of rows, a handful looked up.

use super::list::List;
use super::lookup::{ASSUMED_LEVEL, wombgift_level};
use super::units::{PriceUnit, Rates};
use crate::js;
use memchr::memmem;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use std::collections::HashMap;
use std::ops::Range;
use std::sync::{Arc, Mutex, OnceLock, Weak};
use unicode_normalization::UnicodeNormalization;

/// poe.ninja's page slugs and the category type each stands for.
pub const CATEGORY_TYPES: [(&str, &str); 44] = [
    ("currency", "Currency"),
    ("fragments", "Fragment"),
    ("delirium-orbs", "DeliriumOrb"),
    ("scarabs", "Scarab"),
    ("artifacts", "Artifact"),
    ("base-types", "BaseType"),
    ("fossils", "Fossil"),
    ("resonators", "Resonator"),
    ("incubators", "Incubator"),
    ("oils", "Oil"),
    ("vials", "Vial"),
    ("invitations", "Invitation"),
    ("blighted-maps", "BlightedMap"),
    ("blight-ravaged-maps", "BlightRavagedMap"),
    ("essences", "Essence"),
    ("maps", "Map"),
    ("tattoos", "Tattoo"),
    ("omens", "Omen"),
    ("coffins", "Coffin"),
    ("allflame-embers", "AllflameEmber"),
    ("djinn-coins", "DjinnCoin"),
    ("astrolabes", "Astrolabe"),
    ("runegrafts", "Runegraft"),
    ("ducats", "Ducat"),
    ("enshrouding-crystals", "EnshroudingCrystal"),
    ("corpses", "Corpse"),
    ("divination-cards", "DivinationCard"),
    ("beasts", "Beast"),
    ("unique-jewels", "UniqueJewel"),
    ("unique-flasks", "UniqueFlask"),
    ("unique-weapons", "UniqueWeapon"),
    ("unique-armours", "UniqueArmour"),
    ("unique-accessories", "UniqueAccessory"),
    ("unique-maps", "UniqueMap"),
    ("unique-relics", "UniqueRelic"),
    ("unique-tinctures", "UniqueTincture"),
    ("skill-gems", "SkillGem"),
    ("viscera", "Viscera"),
    ("threads", "Thread"),
    ("scrying-orbs", "ScryingOrb"),
    ("forbidden-jewels", "ForbiddenJewel"),
    ("shrine-belts", "ShrineBelt"),
    ("incursion-temples", "IncursionTemple"),
    ("flasks", "Flask"),
];

/// PoE 2 pages whose slug isn't its type's.
const POE2_SLUGS: [(&str, &str); 6] = [
    ("abyssal-bones", "Abyss"),
    ("distilled-emotions", "Delirium"),
    ("breach-catalyst", "Breach"),
    ("omens", "Ritual"),
    ("expedition", "Expedition"),
    ("verisium", "Verisium"),
];

fn find_slug(list: &[(&'static str, &str)], kind: &str) -> Option<&'static str> {
    list.iter().find(|(_, t)| *t == kind).map(|(s, _)| *s)
}

/// A category's page. One poe.ninja adds follows its pattern:
/// "AllflameEmber" is at "allflame-embers".
pub fn slug_for_type(kind: &str, poe2: bool) -> String {
    let known = if poe2 { find_slug(&POE2_SLUGS, kind) } else { None };
    if let Some(s) = known.or_else(|| find_slug(&CATEGORY_TYPES, kind)) {
        return s.into();
    }
    let mut words = String::new();
    let mut before = ' ';
    for c in kind.chars() {
        if c.is_ascii_uppercase() && (before.is_ascii_lowercase() || before.is_ascii_digit()) {
            words.push('-');
        }
        words.extend(c.to_lowercase());
        before = c;
    }
    if words.ends_with('s') {
        words
    } else if let Some(stem) = words.strip_suffix('y') {
        format!("{stem}ies")
    } else {
        words + "s"
    }
}

/// The category a page stands for. PoE 2's "Fragments" and "Essences" share their
/// page with PoE 1's types, and are listed, saved and watched under those.
pub fn type_for_slug<'a>(slug: &str, sent: &'a str, poe2: bool) -> &'a str {
    let of = |list: &[(&str, &'static str)]| list.iter().find(|(s, _)| *s == slug).map(|(_, t)| *t);
    if poe2 { of(&POE2_SLUGS) } else { None }.or_else(|| of(&CATEGORY_TYPES)).unwrap_or(sent)
}

/// The namespace the item data files a category's items under.
pub fn namespace_for_type(kind: &str) -> &'static str {
    match kind {
        "DivinationCard" => "DIVINATION_CARD",
        "Beast" => "CAPTURED_BEAST",
        "SkillGem" | "LineageSupportGems" => "GEM",
        _ if kind.starts_with("Unique") => "UNIQUE",
        _ => "ITEM",
    }
}

const MAX_UNLISTED_ENTRIES: usize = 500;

/// One row. `graph`: % change since a week ago, a value a day, today last.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Row {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variant: Option<String>,
    pub chaos: f64,
    #[serde(default)]
    pub graph: Vec<Option<f64>>,
    /// PoE 2 exchange rows: divines traded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vol: Option<f64>,
    /// PoE 2 uniques: how many are listed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub list: Option<f64>,
    /// PoE 2, a new league's first week: a stand-in ("day1" or "tier").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub est: Option<String>,
}

/// A row found by query, with its page.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Found {
    #[serde(flatten)]
    pub row: Row,
    pub slug: String,
    pub url: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Block {
    pub ns: &'static str,
    pub kind: String,
    pub slug: String,
    /// Kept out of the Market: found by lookups only, after the rest.
    pub lookup_only: bool,
    at: Range<usize>,
}

/// What a price is looked up by.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Query {
    pub ns: &'static str,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variant: Option<String>,
}

impl Query {
    pub fn new(ns: &'static str, name: &str, variant: Option<&str>) -> Self {
        Query { ns, name: name.into(), variant: variant.map(String::from) }
    }
    pub fn item(name: &str) -> Self {
        Self::new("ITEM", name, None)
    }
}

/// A league's prices, complete once made: share it freely.
#[derive(Clone, Debug, Default)]
pub struct PriceBook {
    pub league: String,
    pub poe2: bool,
    text: Arc<str>,
    pub blocks: Vec<Block>,
    pub divine: Option<f64>,
    /// PoE 2 only.
    pub exalt: Option<f64>,
    /// When these prices loaded (ms), for "4m ago".
    pub updated_at: Option<f64>,
    /// PoE 2's day-one stand-ins with nothing new from poe.ninja.
    pub not_live: bool,
    /// PoE 2: how many days ago each day of the app's own record was, today
    /// last. The rows' lines are of those days only.
    pub(super) recorded: Option<Vec<usize>>,
    /// Its prices as one list (`list`), while somebody holds it.
    pub(super) list: Arc<Mutex<Weak<List>>>,
    /// What the trade sites' orbs are worth (`Worth`), once asked for.
    pub(super) orbs: OnceLock<HashMap<String, f64>>,
}

fn quoted(s: &str) -> String {
    serde_json::Value::from(s).to_string()
}

/// The days a PoE 2 download's lines are of, at its end.
fn recorded(text: &str) -> Option<Vec<usize>> {
    use super::poe2::RECORDED;
    let list = text[text.rfind(RECORDED)? + RECORDED.len()..].strip_suffix("]}")?;
    let days: Vec<usize> = list.split(',').map(|d| d.parse().ok().filter(|d| *d < GRAPH_DAYS)).collect::<Option<_>>()?;
    (days.len() <= GRAPH_DAYS).then_some(days)
}

fn split_blocks(text: &str, poe2: bool) -> Vec<Block> {
    const START: &str = "{\"type\":\"";
    let starts: Vec<usize> = memmem::find_iter(text.as_bytes(), START).collect();
    let (mut listed, mut unlisted, mut lookup) = (vec![], vec![], vec![]);
    let mut seen: Vec<&str> = vec![];
    for (i, &start) in starts.iter().enumerate() {
        let end = starts.get(i + 1).copied().unwrap_or(text.len());
        let lines = &text[start..end];
        let rest = &lines[START.len()..];
        let Some(kind) = rest.split('"').next().filter(|t| !t.is_empty()) else { continue };
        // poe.ninja sends Currency and Fragment twice; what follows the last
        // bracket differs, so it isn't part of the comparison.
        let block = &lines[..memmem::rfind(lines.as_bytes(), b"]}").unwrap_or(lines.len() - 1)];
        if seen.contains(&block) {
            continue;
        }
        seen.push(block);
        let stand_in = rest[kind.len()..].starts_with("\",\"est\":1,");
        let is_listed = find_slug(&CATEGORY_TYPES, kind).is_some();
        let block = |lookup_only| {
            let slug = slug_for_type(kind, poe2);
            Block { ns: namespace_for_type(kind), kind: type_for_slug(&slug, kind, poe2).into(), slug, lookup_only, at: start..end }
        };
        if stand_in || (!is_listed && matches!(kind, "ClusterJewel" | "ValdoMap" | "ImbuedGem")) {
            lookup.push(block(true));
        } else if is_listed {
            listed.push(block(false));
        } else if memmem::find_iter(lines.as_bytes(), b"{\"name\":").count() <= MAX_UNLISTED_ENTRIES {
            // Searched after the ones we know, so it can't take over a name.
            unlisted.push(block(false));
        }
    }
    listed.extend(unlisted);
    listed.extend(lookup);
    listed
}

impl PriceBook {
    /// No prices yet.
    pub fn empty(league: &str, poe2: bool) -> Self {
        PriceBook { league: league.into(), poe2, ..Default::default() }
    }

    /// Reads a download. A cut-off body, an error page or a feed with no
    /// prices is an error, so it never replaces good prices.
    pub fn read(text: String, league: &str, poe2: bool, now: f64) -> Result<Self, String> {
        serde_json::from_str::<serde::de::IgnoredAny>(&text).map_err(|e| e.to_string())?;
        let mut book = PriceBook {
            league: league.into(),
            poe2,
            blocks: split_blocks(&text, poe2),
            not_live: text.starts_with("{\"live\":false,"),
            recorded: recorded(&text).filter(|_| poe2),
            text: text.into(),
            updated_at: Some(now),
            ..Default::default()
        };
        if !book.blocks.iter().any(|b| book.lines(b).contains("{\"name\":")) {
            return Err("No prices in the reply".into());
        }
        book.divine = book.find(&Query::item("Divine Orb")).map(|f| f.row.chaos).filter(|c| *c >= 1.0);
        if poe2 {
            book.exalt = book.find(&Query::item("Exalted Orb")).map(|f| f.row.chaos).filter(|c| *c > 0.0);
        }
        Ok(book)
    }

    pub fn is_empty(&self) -> bool {
        self.blocks.is_empty()
    }

    pub fn rates(&self, pick: PriceUnit) -> Rates {
        Rates { divine: self.divine, exalt: self.exalt, pick }
    }

    /// PoE 2's blocks of last league's first days, for what isn't priced yet.
    pub fn stand_ins(&self) -> impl Iterator<Item = &Block> {
        self.blocks.iter().filter(|b| b.lookup_only && self.lines(b).split_once("\",\"est\":1,").is_some_and(|(head, _)| !head.contains(',')))
    }

    pub(super) fn lines(&self, b: &Block) -> &str {
        &self.text[b.at.clone()]
    }

    /// The row starting at `at`: rows hold no objects, so its first "}" ends it.
    fn row_at(lines: &str, at: usize) -> Option<(Row, usize)> {
        let end = at + memchr::memchr(b'}', &lines.as_bytes()[at..])? + 1;
        Some((serde_json::from_str(&lines[at..end]).ok()?, end))
    }

    /// The row with exactly this name and variant.
    pub fn find(&self, q: &Query) -> Option<Found> {
        let needle = match &q.variant {
            Some(v) => format!("{{\"name\":{},\"variant\":{},\"chaos\":", quoted(&q.name), quoted(v)),
            None => format!("{{\"name\":{},\"chaos\":", quoted(&q.name)),
        };
        let finder = memmem::Finder::new(&needle);
        self.blocks.iter().filter(|b| b.ns == q.ns).find_map(|b| {
            let lines = self.lines(b);
            let (row, _) = Self::row_at(lines, finder.find(lines.as_bytes())?)?;
            let game = if self.poe2 { "poe2" } else { "poe1" };
            let id = details_id(&row.name, row.variant.as_deref());
            Some(Found { url: format!("https://poe.ninja/{game}/economy/{}/{}/{id}", league_slug(&self.league, self.poe2), b.slug), slug: b.slug.clone(), row })
        })
    }

    /// Every variant of an item, for when only its name is known.
    pub fn variants(&self, ns: &str, name: &str) -> Vec<Row> {
        let needle = format!("{{\"name\":{},\"variant\":\"", quoted(name));
        let finder = memmem::Finder::new(&needle);
        let mut out = vec![];
        for b in self.blocks.iter().filter(|b| b.ns == ns) {
            let lines = self.lines(b);
            for at in finder.find_iter(lines.as_bytes()) {
                out.extend(Self::row_at(lines, at).map(|(row, _)| row));
            }
        }
        out
    }

    /// An item known only by name: its plain row, else a map drop's row for
    /// one listed by level, else its first variant,
    /// never a PoE 2 unique's runic copy while it has a row on its own base.
    pub fn by_name(&self, ns: &'static str, name: &str) -> Option<Row> {
        if let Some(plain) = self.find(&Query::new(ns, name, None)) {
            return Some(plain.row);
        }
        let rows = self.variants(ns, name);
        let map_drop = |r: &&Row| r.variant.is_some() && r.variant == wombgift_level(&r.name, ASSUMED_LEVEL);
        rows.iter().find(map_drop).or_else(|| rows.iter().find(|r| !r.variant.as_deref().is_some_and(is_runic_base))).or(rows.first()).cloned()
    }

    /// What one of a currency is worth in chaos, by its full name.
    pub fn worth(&self, currency: &str) -> Option<f64> {
        if currency == "Chaos Orb" { Some(1.) } else { self.by_name("ITEM", currency).map(|r| r.chaos) }
    }

    /// Every row of a block, for lists.
    pub fn rows(&self, b: &Block) -> Vec<Row> {
        let lines = self.lines(b);
        let mut out = vec![];
        let mut at = 0;
        while let Some(i) = memmem::find(&lines.as_bytes()[at..], b"{\"name\":") {
            let start = at + i;
            match Self::row_at(lines, start) {
                Some((row, end)) => {
                    out.push(row);
                    at = end;
                }
                None => at = start + 1,
            }
        }
        out
    }

    /// A line for judging a price by, not for showing. In PoE 2 the app writes
    /// down only the days it runs on: those stand side by side, and what was
    /// priced on the first of them counts as priced before too. Else every price
    /// would look new in the record's first week, or after days not played.
    pub fn settled<'g>(&self, graph: &'g [Option<f64>]) -> Cow<'g, [Option<f64>]> {
        let Some(days) = self.recorded.as_ref().filter(|_| graph.len() == GRAPH_DAYS) else { return graph.into() };
        let own: Vec<_> = days.iter().map(|ago| graph[GRAPH_DAYS - 1 - ago]).collect();
        std::iter::repeat_n(own[0], GRAPH_DAYS - own.len()).chain(own.iter().copied()).collect()
    }

    /// How many of the last 7 days the league has prices for, by the Divine
    /// Orb's line; 7 when there is none, and by the app's own record (`settled`).
    pub fn feed_days(&self) -> usize {
        if self.recorded.is_some() { return GRAPH_DAYS }
        let divine = self.blocks.iter().filter(|b| b.kind == "Currency").find_map(|b| {
            let lines = self.lines(b);
            let (row, _) = Self::row_at(lines, memmem::find(lines.as_bytes(), b"{\"name\":\"Divine Orb\"")?)?;
            Some(graph_history(&row.graph)).filter(|d| *d > 0)
        });
        divine.unwrap_or(GRAPH_DAYS)
    }
}

/// A Runemastered or Runeforged base (PoE 2): a unique's rare runic copy.
pub fn is_runic_base(base: &str) -> bool {
    base.starts_with("Runemastered ") || base.starts_with("Runeforged ")
}

pub const GRAPH_DAYS: usize = 7;

/// Days poe.ninja has priced this item, from its first priced day to today.
pub fn graph_history(graph: &[Option<f64>]) -> usize {
    let tail = &graph[graph.len().saturating_sub(GRAPH_DAYS)..];
    tail.iter().position(Option::is_some).map_or(0, |i| tail.len() - i)
}

/// poe.ninja kept the old ids of what PoE 2's patch 1.0.1 renamed: (now, was).
pub const OLD_NAMES: [(&str, &str); 3] =
    [("Sanguar Resin", "Crimson Copper"), ("Sanguar Thread", "Crimson Leather"), ("Sanguar Oil", "Crimson Silver")];

/// The last part of an item's page link, and the id its details API takes.
pub fn details_id(name: &str, variant: Option<&str>) -> String {
    let name = OLD_NAMES.iter().find(|(now, _)| *now == name).map_or(name, |(_, was)| was);
    let full = match variant.filter(|v| !v.is_empty()) {
        Some(v) => format!("{name}, {v}"),
        None => name.to_string(),
    };
    full.nfkd()
        .map(|c| if c == '/' { ' ' } else { c })
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, ':' | '-' | ' '))
        .map(|c| if c == ' ' { '-' } else { c.to_ascii_lowercase() })
        .collect()
}

/// A league in poe.ninja's links: "Hardcore Covens" is "covenshc".
pub fn league_slug(league: &str, poe2: bool) -> String {
    if poe2 {
        let base = league.strip_prefix("HC ").or(league.strip_prefix("Hardcore ")).filter(|b| !b.is_empty());
        let id: String = base.unwrap_or(league).to_lowercase().chars().filter(char::is_ascii_alphanumeric).collect();
        return if base.is_some() { id + "hc" } else { id };
    }
    match league {
        "Standard" | "Hardcore" => league.to_lowercase(),
        _ => {
            let id = league.replacen("Hardcore ", "", 1).to_lowercase();
            if league.starts_with("Hardcore ") { id + "hc" } else { id }
        }
    }
}

/// PoE 1's whole economy in one answer.
pub fn poe1_path(league: &str) -> String {
    format!("/poe1/api/economy/current/dense/overviews?league={}&language=en", js::encode_uri_component(league))
}
