//! The rows of the Loot sections: every item that can drop, its section and
//! its price (currency-weights.ts currencyItems).

use crate::cats::{Cat, Kind, Mode};
use crate::clusters::{self, ClusterPrice};
use crate::currency::Edits;
use crate::doc::Cond;
use crate::economy::{ANY, Group, MAP_DROP_LEVEL, Lookup, Point, Pool, Price, REPLICAS, UNIQUES, net_group};
use crate::items::Ns;
use crate::lists::between;
use crate::tables::{SCond, SetRow, conds, get};
use crate::{Ctx, Str, cond, l, tables_gen as t};
use serde::ser::SerializeMap;
use serde::{Serialize, Serializer};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

pub const UNIQUE_CLS: Str = l!("Rarity Unique");

/// Why a price isn't what poe.ninja says now.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Held {
    pub live: f64,
    pub reference: Option<f64>,
    pub since: Option<f64>,
    pub review: bool,
    pub kept: bool,
    pub snoozed: Option<f64>,
    pub doubt: bool,
}

#[derive(Debug, Clone)]
pub struct Row {
    pub name: Str,
    /// The filter's class, several joined by `|`; empty for none.
    pub cls: Str,
    pub kind: Str,
    pub tier: Str,
    pub cat: Cat,
    pub chaos: f64,
    /// Not a price of today: a guess, a thin market or last league's.
    pub est: bool,
    pub own: bool,
    pub free: bool,
    pub none: bool,
    pub off: bool,
    pub off_from: Option<usize>,
    pub why: Option<&'static str>,
    pub full: f64,
    /// Of a unique's base: the unique its price is of, and how many are priced.
    pub top: Option<Str>,
    pub of: Option<usize>,
    pub pool: Option<Arc<Pool>>,
    /// Of a High variance base: its uniques whose roll sets their price.
    pub rolls: Vec<Str>,
    pub size: Option<(u8, u8)>,
    pub bt: Option<Str>,
    /// A Wombgift: the item level poe.ninja's row for it is listed at ("40").
    pub level: Option<Str>,
    pub bts: Option<Arc<[Str]>>,
    pub conds: Option<Arc<[Cond]>>,
    pub fixed: Option<u8>,
    pub floor: Option<u8>,
    pub floor_to: Option<usize>,
    pub held: Option<Box<Held>>,
}
impl Row {
    pub fn new(name: Str, cls: Str, kind: Str, cat: Cat) -> Row {
        Row {
            name,
            cls,
            kind,
            tier: Str::new(),
            cat,
            chaos: 0.0,
            est: false,
            own: false,
            free: false,
            none: false,
            off: false,
            off_from: None,
            why: None,
            full: 1.0,
            top: None,
            of: None,
            pool: None,
            rolls: Vec::new(),
            size: None,
            bt: None,
            level: None,
            bts: None,
            conds: None,
            fixed: None,
            floor: None,
            floor_to: None,
            held: None,
        }
    }
    pub fn slots(&self) -> f64 {
        self.size.map_or(1.0, |s| s.0 as f64 * s.1 as f64)
    }
    /// The bases a rule names for it.
    pub fn bases(&self) -> &[Str] {
        match (&self.bts, &self.bt) {
            (Some(b), _) => b,
            (None, Some(b)) => std::slice::from_ref(b),
            _ => std::slice::from_ref(&self.name),
        }
    }
    /// The dearest unique that counts, or the row's own price.
    pub fn top_price(&self) -> f64 {
        self.pool.iter().flat_map(|p| &p.uniques).filter(|u| u.counted && !u.no_drop && !u.out).fold(self.chaos, |a, u| a.max(u.chaos))
    }
}
/// The names today's app gives a row's parts.
impl Serialize for Row {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut m = s.serialize_map(None)?;
        macro_rules! put {
            ($k:literal, $v:expr) => {
                m.serialize_entry($k, &$v)?
            };
        }
        macro_rules! some {
            ($($k:literal $v:expr),*) => { $(if let Some(v) = &$v { put!($k, v); })* };
        }
        macro_rules! flag {
            ($($k:literal $v:expr),*) => { $(if $v { put!($k, true); })* };
        }
        put!("name", self.name);
        put!("cls", self.cls);
        put!("type", self.kind);
        put!("tier", Some(&self.tier).filter(|t| !t.is_empty()));
        put!("cat", self.cat);
        put!("chaos", self.chaos);
        put!("est", self.est);
        flag!("own" self.own, "free" self.free, "none" self.none, "off" self.off);
        some!("offFrom" self.off_from, "why" self.why, "top" self.top, "bt" self.bt, "level" self.level, "bts" self.bts, "conds" self.conds, "fixed" self.fixed, "floor" self.floor, "floorTo" self.floor_to);
        some!("of" self.of, "size" self.size.map(|(w, h)| format!("{w}x{h}")));
        put!("full", self.full);
        if let Some(p) = &self.pool {
            put!("avg", true);
            put!("uniques", p.uniques);
            if !p.chase.is_empty() {
                put!("chase", p.chase.iter().map(|c| serde_json::json!({ "name": c.0, "chaos": c.1 })).collect::<Vec<_>>());
            }
        }
        m.end()
    }
}

/// A gem at one level and quality, as poe.ninja lists it.
#[derive(Debug, Clone)]
pub struct GemLine {
    pub name: Str,
    pub variant: Str,
    pub chaos: f64,
    pub thin: bool,
}
pub fn gem_lines(items: &[Price]) -> Vec<GemLine> {
    items.iter().filter(|p| p.kind == "SkillGem").map(|p| GemLine { name: p.name.clone(), variant: p.variant.clone(), chaos: p.chaos, thin: p.thin() }).collect()
}
#[derive(Debug, Clone, Copy, PartialEq)]
struct Band {
    level: f64,
    quality: f64,
    corrupted: bool,
}
/// `21/20c`.
fn gem_band(v: &str) -> Option<Band> {
    let v = v.trim();
    let (v, corrupted) = v.strip_suffix('c').map_or((v, false), |v| (v, true));
    let digits = |s: &str| Some(crate::js::number(s)).filter(|_| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()));
    let (level, quality) = match v.split_once('/') {
        Some((l, q)) => (digits(l)?, digits(q)?),
        None => (digits(v)?, 0.0),
    };
    Some(Band { level, quality, corrupted })
}
fn gem_cat(name: &str, names: &HashSet<&str>) -> Cat {
    let plain = name.strip_prefix("Awakened ").unwrap_or(name);
    if matches!(plain, "Enlighten Support" | "Empower Support" | "Enhance Support") || t::VOIDSTONE_GEMS.iter().any(|g| g == name) {
        Cat::Gemexc
    } else if name.starts_with("Awakened ") {
        Cat::Gemawk
    } else if name.match_indices(" of ").any(|(i, _)| i > 0 && names.contains(&name[..i])) {
        // At any " of ": "Orb of Storms of Squalls" is of Orb of Storms.
        Cat::Gemtrans
    } else if name.starts_with("Vaal ") {
        Cat::Gemvaal
    } else if name.ends_with(" Support") {
        Cat::Gemsup
    } else {
        Cat::Gemskill
    }
}

/// `/^[A-Z][a-z]+ Word$/`: one capitalised word before it.
fn one_word(name: &str, word: &str) -> bool {
    let Some(w) = name.strip_suffix(word).and_then(|r| r.strip_suffix(' ')) else { return false };
    let b = w.as_bytes();
    b.len() > 1 && b[0].is_ascii_uppercase() && b[1..].iter().all(u8::is_ascii_lowercase)
}
fn fragment_cat(n: &str) -> Cat {
    const PARTS: [&str; 12] = ["Chimera", "Hydra", "Minotaur", "Phoenix", "Constriction", "Enslavement", "Eradication", "Purification", "Emptiness", "Shape", "Knowledge", "Terror"];
    if n.ends_with("Invitation") || n == "The Maven's Writ" {
        Cat::Invites
    } else if n.strip_prefix("Fragment of ").is_some_and(|r| PARTS.contains(&r.strip_prefix("the ").unwrap_or(r))) {
        Cat::Shaper
    } else if one_word(n, "Fragment") {
        Cat::Uber
    } else if n.ends_with("'s Crest") {
        Cat::Crests
    } else if between(n, "Timeless ", " Emblem").is_some_and(|m| !m.is_empty()) {
        Cat::Emblems
    } else if n.ends_with(" to the Goddess") {
        Cat::Lab
    } else {
        Cat::Fragother
    }
}
/// The section of an item by its name and the kind of rule that lists it.
pub fn category(n: &str, kind: &str) -> Cat {
    if let Some(id) = kind.strip_prefix("p2->") {
        return Cat::parse(id).unwrap_or(Cat::Currother2);
    }
    if kind == "fragments" && !one_word(n, "Thread") {
        return fragment_cat(n);
    }
    if n == "Divine Vessel" {
        return Cat::Fragother;
    }
    let by = match kind {
        "currency->essence" => Cat::Essences,
        "currency->fossil" => Cat::Fossils,
        "currency->oil" => Cat::Oils,
        "currency->deliriumorbs" => Cat::Delirium,
        "currency->trial->omen" => Cat::Omens,
        "currency->trial->tattoo" => Cat::Tattoos,
        "currency->ducats" => Cat::Ducats,
        "currency->others" => Cat::Other,
        "currency->splinter" | "currency->splinter->simulacrum" => Cat::Splinters,
        "currency->harvest" => Cat::Harvest,
        "fragments" => Cat::Threads,
        "mapenchantments" => Cat::Embers,
        "runesgrafts" => Cat::Runegrafts,
        _ => Cat::Other,
    };
    if by != Cat::Other || kind == "currency->others" {
        return by;
    }
    let ends = |l: &[&str]| l.iter().any(|x| n.ends_with(x));
    let starts = |l: &[&str]| l.iter().any(|x| n.starts_with(x));
    let is = |l: &[&str]| l.contains(&n);
    if ends(&["Crystallised Lifeforce"]) {
        Cat::Harvest
    } else if between(n, "Timeless ", " Splinter").is_some_and(|m| !m.is_empty()) || is(&["Simulacrum Splinter", "Ritual Splinter"]) {
        Cat::Splinters
    } else if ends(&["Catalyst"]) {
        Cat::Catalysts
    } else if starts(&["Tainted "]) {
        Cat::Tainted
    } else if is(&["Astragali", "Burial Medallion", "Exotic Coinage", "Scrap Metal"]) {
        Cat::Expedition
    } else if n.contains("Eldritch")
        || n.strip_suffix("'s Exalted Orb").is_some_and(|w| ["Crusader", "Hunter", "Redeemer", "Warlord", "Shaper", "Elder"].contains(&w))
        || is(&["Awakener's Orb", "Orb of Dominance", "Maven's Orb"])
    {
        Cat::Influence
    } else if n.contains("Astrolabe")
        || n.contains("Enshrouding Crystal")
        || starts(&["Memory of", "Maven's Chisel"])
        || is(&["Valdo's Puzzle Box", "Crescent Splinter", "Reflecting Mist", "Refracting Fog", "Frayed Thread", "Message in a Bottle"])
    {
        Cat::Atlas
    } else if ends(&["Orb", "Shard", "Scroll", "Prism", "Bauble", "Scrap", "Whetstone"]) || starts(&["Mirror", "Scroll", "Orb of ", "Foulborn Orb of "]) || n == "Stacked Deck" {
        Cat::Orbs
    } else {
        Cat::Other
    }
}
pub fn full_stack(cx: &Ctx, name: &str) -> f64 {
    let sizes = if cx.poe2() { t::BY_SIZE_POE2 } else { t::BY_SIZE };
    sizes.iter().find(|x| x.1.iter().any(|n| n == name)).map_or(10.0, |x| x.0)
}
/// `Map (Tier 16)`.
pub fn map_tier(name: &str) -> Option<i64> {
    between(name, "Map (Tier ", ")").filter(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()))?.parse().ok()
}

/// A thin price counts, but never more than ten times off the guess.
fn thin_price(p: f64, guess: f64) -> f64 {
    p.max(guess / 10.0).min(guess * 10.0)
}

struct Rows<'a> {
    cx: &'a Ctx<'a>,
    edits: &'a Edits,
    look: &'a dyn Lookup,
    list: Vec<Row>,
    at: HashMap<Str, u32>,
}
impl Rows<'_> {
    fn has(&self, name: &str) -> bool {
        self.at.contains_key(name)
    }
    /// A row again under the same name keeps its place.
    fn put(&mut self, r: Row) {
        match self.at.get(&r.name) {
            Some(i) => self.list[*i as usize] = r,
            None => {
                self.at.insert(r.name.clone(), self.list.len() as u32);
                self.list.push(r);
            }
        }
    }
    fn own(&self, name: &str) -> Option<f64> {
        self.edits.get(name)?.price
    }
    /// Your own price, else the given one, times your multiplier.
    fn price(&self, r: &mut Row, chaos: f64, est: bool) {
        let e = self.edits.get(&r.name);
        let own = e.and_then(|e| e.price);
        r.chaos = own.unwrap_or(chaos) * e.and_then(|e| e.mult).unwrap_or(1.0);
        r.own = own.is_some();
        r.est = !r.own && est;
    }
    fn find(&self, kind: &str, name: &str) -> Option<Point> {
        self.look.get(net_group(kind), name).or_else(|| self.look.get(&ANY, name))
    }
    fn set_row(&mut self, r: &SetRow, kind: Str, bt: Option<Str>) {
        let mut row = Row::new(r.name.clone(), r.cls.clone(), kind, Cat::parse(r.cat).unwrap());
        self.price(&mut row, r.guess, true);
        row.fixed = r.fixed.map(|n| n as u8);
        row.floor = r.floor.map(|n| n as u8);
        row.off_from = r.off_from.map(|n| n as usize);
        row.bt = bt;
        row.bts = Some(r.bts.into());
        row.conds = shared(r.conds);
        self.put(row);
    }
    fn by_name(&mut self, cls: Str, cat: Cat, group: &Group, guess: fn(&str) -> f64, fallback: &[Str]) {
        let cx = self.cx;
        let listed: Vec<Str> = cx.rows.iter().filter(|r| r.cls == cls).map(|r| r.name.clone()).collect();
        for name in if listed.is_empty() { fallback.to_vec() } else { listed } {
            if self.has(&name) {
                continue;
            }
            let p = self.look.get(group, &name);
            let guess = guess(&name);
            let mut r = Row::new(name, cls.clone(), l!("league"), cat);
            let has = p.as_ref().is_some_and(|p| p.chaos > 0.0);
            let (chaos, est) = priced(&p, guess);
            self.price(&mut r, chaos, est);
            r.free = !r.own && !has;
            self.put(r);
        }
    }
}
/// PoE 1's Wombgifts: poe.ninja prices each by item level and the low ones are the dear ones, so a
/// row per level. A level it doesn't list counts as a map drop; with that one missing too, a guess.
fn wombgifts(s: &mut Rows) {
    let cx = s.cx;
    let listed: Vec<Str> = cx.rows.iter().filter(|r| r.cls == "Wombgifts").map(|r| r.name.clone()).collect();
    let page = |level| Group { level: Some(level), ..*net_group("wombgifts") };
    for name in if listed.is_empty() { WOMBGIFTS.to_vec() } else { listed } {
        for (i, (level, text)) in WOMBGIFT_BANDS.iter().enumerate() {
            let p = s.look.get(&page(level), &name).or_else(|| s.look.get(&page(MAP_DROP_LEVEL), &name));
            let has = p.as_ref().is_some_and(|p| p.chaos > 0.0);
            let (chaos, est) = priced(&p, if name.starts_with("Ancient ") { 3.0 } else { 1.0 });
            let mut r = Row::new(wombgift_row(&name, text), l!("Wombgifts"), l!("league"), Cat::Lgwomb);
            s.price(&mut r, chaos, est);
            r.free = !r.own && !has;
            r.bt = Some(name.clone());
            r.level = Some(Str::from(*level));
            let from = (i > 0).then(|| cond!("ItemLevel", ">=", *level));
            let to = WOMBGIFT_BANDS.get(i + 1).map(|b| cond!("ItemLevel", "<", b.0));
            r.conds = Some(from.into_iter().chain(to).collect());
            s.put(r);
        }
    }
}
pub const WOMBGIFTS: [Str; 4] = [l!("Mysterious Wombgift"), l!("Lavish Wombgift"), l!("Provisioning Wombgift"), l!("Ancient Wombgift")];
/// The item levels poe.ninja lists them from, as the filter reads them.
pub const WOMBGIFT_BANDS: [(&str, &str); 4] = [("40", "under 68"), ("68", "68 to 74"), ("75", "75 to 83"), ("84", "84+")];
pub fn wombgift_row(name: &str, text: &str) -> Str {
    Str::from(format!("{name}, item level {text}"))
}
/// The price, a thin one kept near the guess, or the guess; and whether it's no solid live price.
fn priced(p: &Option<Point>, guess: f64) -> (f64, bool) {
    match p {
        Some(p) if p.chaos > 0.0 => (if p.thin { thin_price(p.chaos, guess) } else { p.chaos }, p.thin || p.day1),
        _ => (guess, true),
    }
}
fn shared(c: &[SCond]) -> Option<Arc<[Cond]>> {
    Some(conds(c).into())
}

/// Prices the Loot sections read besides the lookup.
#[derive(Default)]
pub struct Extra<'a> {
    pub gems: &'a [GemLine],
    pub clusters: &'a [ClusterPrice],
}

pub fn rows(cx: &Ctx, look: &dyn Lookup, edits: &Edits, extra: &Extra) -> Vec<Row> {
    let p1 = !cx.poe2();
    let mut s = Rows { cx, edits, look, list: Vec::with_capacity(4096), at: HashMap::with_capacity(4096) };
    listed(&mut s);
    uniques(&mut s);
    if p1 && !extra.gems.is_empty() {
        gems(&mut s, extra.gems);
    }
    let mut gold = Row::new(l!("Gold"), l!(""), l!("gold"), Cat::Gold);
    (gold.est, gold.full, gold.bt) = (true, 1e7, Some(l!("Gold")));
    s.put(gold);
    if p1 {
        maps(&mut s);
        for base in cx.uniques.replicas() {
            let name = Str::from(format!("Replica {base}"));
            let p = look.get(&REPLICAS, &base);
            let (chaos, est) = priced(&p, 10.0);
            let mut r = Row::new(name, UNIQUE_CLS, l!("uniques"), Cat::Uniqrep);
            s.price(&mut r, chaos, est);
            r.bt = Some(base);
            r.conds = Some([cond!("Replica", "", "True")].into());
            if let Some(p) = p.filter(|p| p.top.is_some()) {
                (r.top, r.of) = (p.top, Some(p.of));
            }
            s.put(r);
        }
        for j in t::JEWEL_ROWS {
            s.set_row(j, l!("jewels"), Some(j.bts[0].clone()));
        }
        clusters(&mut s, extra.clusters);
        flasks(&mut s);
        s.by_name(l!("Corpses"), Cat::Lgcorpse, net_group("corpses"), |n| if n.starts_with("Perfect ") { 5.0 } else if n.starts_with("Imperfect ") { 0.3 } else { 1.0 }, &[]);
        wombgifts(&mut s);
        for r in t::SPECIAL_ROWS.iter().filter(|r| !edits.get(r.name).is_some_and(|e| e.gone)) {
            s.set_row(r, l!("special"), r.tip.cloned());
        }
        for r in t::LEAGUE_ROWS {
            s.set_row(r, l!("league"), r.tip.or(r.bts.first()).cloned());
        }
        chronicle(&mut s);
        let viscera: Vec<Str> = crate::js::unique(cx.items.iter().filter(|i| i.category.as_deref() == Some("Viscera")).map(|i| i.name.clone()));
        s.by_name(l!("Viscera"), Cat::Lgviscera, &Group::of("lgviscera", &["Viscera"]), |_| 0.5, &viscera);
        s.by_name(l!("Vault Keys"), Cat::Lgkeys, &Group::of("lgkeys", &["Fragment"]), |_| 3.0, &[]);
    } else {
        for j in t::JEWEL_ROWS2 {
            s.set_row(j, l!("jewels"), Some(j.bts[0].clone()));
        }
        let unique: Arc<[Cond]> = [cond!("Rarity", "", "Unique")].into();
        for b in cx.uniques.list.iter().filter(|b| b.base.ends_with(" Tablet")) {
            let p = look.get(&UNIQUES, &b.base);
            let guess = p.as_ref().map(|p| p.chaos).filter(|c| *c > 0.0).unwrap_or(1.0);
            let mut r = Row::new(Str::from(format!("Unique {}", b.base)), l!("Tablet"), l!("uniques"), Cat::Uniqtablet2);
            s.price(&mut r, guess, true);
            r.bt = Some(b.base.clone());
            r.bts = Some([b.base.clone()].into());
            r.conds = Some(unique.clone());
            r.pool = p.and_then(|p| p.pool);
            r.of = r.pool.as_ref().map(|p| p.of);
            s.put(r);
        }
    }
    s.list.shrink_to_fit();
    s.list
}

/// Currency, fragments and cards from the game's own lists.
fn listed(s: &mut Rows) {
    // Rows come a kind of rule at a time.
    let mut groups: Vec<((&Str, &Str), Vec<&crate::lists::ListRow>)> = vec![];
    for r in s.cx.rows.iter().filter(|r| !r.kind.is_empty()) {
        if r.retired && s.find(&r.kind, &r.name).is_none_or(|p| p.chaos == 0.0) {
            continue;
        }
        let key = (&r.kind, &r.cls);
        match groups.iter_mut().find(|g| g.0 == key) {
            Some(g) => g.1.push(r),
            None => groups.push((key, vec![r])),
        }
    }
    let not_unique: Arc<[Cond]> = [cond!("Rarity", "", "Normal", "Magic", "Rare")].into();
    for ((kind, cls), list) in groups {
        let (frags, card, p2) = (kind == "fragments", kind == "divination", kind.starts_with("p2->"));
        for x in list {
            if s.has(&x.name) {
                continue;
            }
            let name = &x.name;
            let listed = if name == "Chaos Orb" { Some(Point { chaos: 1.0, ..Point::default() }) } else { s.find(kind, name) };
            let whole = get(t::SHARD_OF, name).and_then(|orb| if orb == "Chaos Orb" { Some(1.0) } else { s.find(kind, orb).map(|p| p.chaos) });
            let part = whole.filter(|w| *w > 0.0).map(|w| w / if name == "Scroll Fragment" { 5.0 } else { 20.0 });
            let sold = listed.as_ref().is_some_and(|p| p.chaos > 0.0);
            let p = match part {
                Some(part) if !listed.as_ref().is_some_and(|p| p.chaos > 0.0 && p.chaos <= part) => Some(Point { chaos: part, ..Point::default() }),
                _ => listed,
            };
            let solid = p.as_ref().is_some_and(|p| !p.thin && p.chaos > 0.0);
            let cat = if card { x.card.map_or(Cat::Cardother, |c| c.1) } else { category(name, kind) };
            let mut r = Row::new(name.clone(), cls.clone(), kind.clone(), cat);
            let (chaos, est) = priced(&p, x.guess.unwrap_or(0.3));
            s.price(&mut r, chaos, est);
            let unknown = x.guess.is_none() && !sold;
            r.none = !r.own && !solid && unknown;
            let loose = !card && cat == Cat::Other && !["Shard", "Fragment", "Splinter", "Scrap"].iter().any(|e| name.ends_with(e));
            r.free = !r.own && !solid && (loose || unknown);
            r.full = if card {
                x.card.map_or(10.0, |c| c.0 as f64)
            } else if (frags && !one_word(name, "Thread")) || (p2 && matches!(cat.kind(), Kind::Gems | Kind::Jewels | Kind::League)) {
                1.0
            } else {
                full_stack(s.cx, name)
            };
            if (if card { t::STACK_CARDS } else { t::STACK_SINGLES }).contains(name) {
                (r.floor, r.floor_to) = (Some(1), Some(4));
            }
            if cat == Cat::Gemlineage2 {
                r.floor = Some(3);
            }
            if cat == Cat::Tablets2 {
                r.conds = Some(not_unique.clone());
            }
            s.put(r);
        }
    }
}

fn crafted2(name: &str) -> bool {
    ["Legacy of ", "Runeforged ", "Runemastered "].iter().any(|p| name.starts_with(p))
}
fn uniques(s: &mut Rows) {
    let cx = s.cx;
    let mut tiers: Vec<(Str, Cat, Vec<(&crate::lists::UniqueBase, Option<Point>)>)> = vec![];
    for b in &cx.uniques.list {
        let p = s.look.get(&UNIQUES, &b.base);
        if !p.as_ref().is_some_and(|p| p.chaos > 0.0) && b.guess.is_none() && (!b.picked || crafted2(&b.base)) {
            continue;
        }
        let (tier, cat) = if !b.variable.is_empty() {
            (l!("ownvar"), Cat::Uniqvar)
        } else if b.guess.is_some_and(|g| g.early) {
            (l!("ownearly"), Cat::Uniqearly)
        } else {
            (l!("own"), Cat::Uniqplain)
        };
        match tiers.iter_mut().find(|g| g.1 == cat) {
            Some(g) => g.2.push((b, p)),
            None => tiers.push((tier, cat, vec![(b, p)])),
        }
    }
    for (tier, ucat, list) in tiers {
        for (b, p) in list {
            let name = &b.base;
            if s.has(name) {
                continue;
            }
            // Those a boss keeps to itself aren't what this base drops.
            let mut rolls = if ucat == Cat::Uniqvar { b.variable.clone() } else { vec![] };
            let pool = p.as_ref().and_then(|p| p.pool.as_ref());
            if let Some(pool) = pool {
                rolls.retain(|n| pool.uniques.iter().any(|u| u.name == *n && !u.boss && !u.no_drop));
            }
            // None left: a base like any other.
            let ucat = if ucat != Cat::Uniqvar || pool.is_none() || !rolls.is_empty() {
                ucat
            } else if b.guess.is_some_and(|g| g.early) {
                Cat::Uniqearly
            } else {
                Cat::Uniqplain
            };
            let early = ucat == Cat::Uniqearly;
            let guess = b.guess.map_or(1.0, |g| if early { g.chaos.max(g.first) } else { g.chaos });
            let (mut chaos, est) = priced(&p, guess);
            if early {
                if let Some(p) = p.as_ref().filter(|p| p.thin && p.chaos > 0.0) {
                    chaos = guess.max(p.chaos);
                }
            }
            let p = p.unwrap_or_default();
            let mut cat = if cx.poe2() && crafted2(name) {
                Cat::Uniqcraft2
            } else if p.no_world {
                Cat::Uniqboss
            } else if p.pool.is_some() && p.boss && ucat == Cat::Uniqplain {
                Cat::Uniqbossmix
            } else {
                ucat
            };
            if p.pool.as_ref().is_some_and(|x| !x.chase.is_empty()) && (cat != Cat::Uniqboss || p.no_world) && cat != Cat::Uniqcraft2 {
                cat = Cat::Uniqchase;
            }
            let mut r = Row::new(name.clone(), UNIQUE_CLS, l!("uniques"), cat);
            s.price(&mut r, chaos, est);
            r.tier = tier.clone();
            if cat == Cat::Uniqvar {
                r.rolls = rolls;
            }
            r.size = cx.items.get(Ns::Item, name).map(|i| (i.w, i.h));
            if let Some(pool) = p.pool {
                r.of = Some(pool.of);
                r.pool = Some(pool);
            } else if p.top.is_some() {
                (r.top, r.of) = (p.top, Some(p.of));
            }
            s.put(r);
        }
    }
}

fn gems(s: &mut Rows, gems: &[GemLine]) {
    let names: HashSet<&str> = gems.iter().map(|g| g.name.as_str()).collect();
    let mut solid: HashMap<&str, Vec<(Band, f64)>> = HashMap::new();
    for g in gems.iter().filter(|g| !g.thin && g.chaos > 0.0) {
        if let Some(b) = gem_band(&g.variant) {
            solid.entry(&g.name).or_default().push((b, g.chaos));
        }
    }
    let mut kept: HashMap<(u64, u64, bool, bool), Arc<[Cond]>> = HashMap::new();
    let cls = |n: &str| if n.ends_with(" Support") { l!("Support Gems") } else { l!("Skill Gems") };
    for g in gems.iter().filter(|g| g.chaos > 0.0) {
        let Some(b) = gem_band(&g.variant) else { continue };
        let name = Str::from(format!("{} {}", g.name, g.variant));
        if s.has(&name) {
            continue;
        }
        let cat = gem_cat(&g.name, &names);
        let mut chaos = g.chaos;
        if g.thin {
            // No more than three times what an equal or better one sells for.
            let better = solid.get(g.name.as_str()).into_iter().flatten().filter(|x| x.0.level >= b.level && x.0.quality >= b.quality && x.0.corrupted == b.corrupted);
            if let Some(m) = better.map(|x| x.1).reduce(f64::max) {
                chaos = chaos.min(m * 3.0);
            }
        }
        let mut r = Row::new(name, cls(&g.name), l!("gems"), cat);
        s.price(&mut r, chaos, g.thin);
        r.bt = Some(g.name.clone());
        let trans = cat == Cat::Gemtrans;
        let conds = kept.entry((b.level.to_bits(), b.quality.to_bits(), b.corrupted, trans)).or_insert_with(|| {
            let mut c = vec![cond!("GemLevel", ">=", b.level)];
            if b.quality > 0.0 {
                c.push(cond!("Quality", ">=", b.quality));
            }
            if b.corrupted {
                c.push(cond!("Corrupted", "", "True"));
            }
            if !trans {
                c.push(cond!("TransfiguredGem", "", "False"));
            }
            c.into()
        });
        r.conds = Some(conds.clone());
        s.put(r);
    }
    let plain: Arc<[Cond]> = [cond!("TransfiguredGem", "", "False")].into();
    let cx = s.cx;
    for i in cx.items.iter().filter(|i| i.ns == Ns::Gem && !i.gem.as_ref().is_some_and(|g| g.transfigured)) {
        if names.contains(i.name.as_str()) || s.has(&i.name) {
            continue;
        }
        let mut r = Row::new(i.name.clone(), cls(&i.name), l!("gems"), gem_cat(&i.name, &names));
        s.price(&mut r, 1.0, true);
        r.free = !r.own;
        r.bt = Some(i.name.clone());
        r.conds = Some(plain.clone());
        s.put(r);
    }
}

fn maps(s: &mut Rows) {
    let group = Group::of("maps", &["Map"]);
    let look = s.look;
    let cx = s.cx;
    for tier in 1..=16i64 {
        let name = Str::from(format!("Map (Tier {tier})"));
        let p = look.get(&group, &name).filter(|p| p.chaos > 0.0);
        let own = s.own(&name);
        let mut r = Row::new(name.clone(), l!("Maps"), l!("maps"), Cat::Mapnormal);
        // Your multiplier isn't read here.
        r.chaos = own.or(p.as_ref().map(|p| p.chaos)).unwrap_or(0.5);
        r.own = own.is_some();
        r.est = !r.own && p.is_none_or(|p| p.thin || p.day1);
        r.bt = Some(name);
        r.conds = Some([cond!("MapTier", "==", tier), cond!("BlightedMap", "", "False"), cond!("UberBlightedMap", "", "False")].into());
        s.put(r);
    }
    for m in t::SPECIAL_MAPS {
        let names = if m.unique_maps { cx.uniques.on("Map") } else { m.ninja.unwrap_or(&[]) };
        let all: Vec<(&Str, Point)> = names.iter().filter_map(|n| Some((n, look.get(if m.unique_maps { &ANY } else { &group }, n).filter(|p| p.chaos > 0.0)?))).collect();
        let solid = if m.unique_maps { all.iter().filter(|x| !x.1.thin).collect() } else { vec![] };
        let of: Vec<&(&Str, Point)> = if solid.is_empty() { all.iter().collect() } else { solid };
        if m.ninja.is_some() && of.is_empty() {
            continue;
        }
        let p = of.into_iter().map(|x| &x.1).reduce(|a, b| if b.chaos < a.chaos { b } else { a });
        let mut r = Row::new(m.name.clone(), l!("Maps"), l!("maps"), Cat::parse(&m.cat).unwrap());
        s.price(&mut r, p.map_or(m.guess.unwrap_or(1.0), |p| p.chaos), p.is_none_or(|p| p.thin || p.day1));
        let top = all.iter().filter(|_| m.unique_maps).reduce(|a, b| if b.1.chaos > a.1.chaos { b } else { a }).map(|x| x.0.clone());
        r.bt = top.clone().or(m.bts.last().cloned());
        r.of = top.as_ref().map(|_| all.len());
        r.top = top;
        r.bts = Some(m.bts.into());
        r.conds = shared(m.conds);
        s.put(r);
    }
}

fn clusters(s: &mut Rows, prices: &[ClusterPrice]) {
    for e in clusters::enchant_rows(prices) {
        let mut r = Row::new(e.name, l!(""), l!("jewels"), Cat::Jewclus);
        s.price(&mut r, e.chaos, false);
        r.bt = Some(e.row.bts[0].clone());
        r.bts = Some(e.row.bts.into());
        r.conds = Some(e.conds.into());
        s.put(r);
    }
    for c in t::CLUSTER_ROWS {
        let floor = clusters::floor(c, prices);
        let mut r = Row::new(c.name.clone(), l!(""), l!("jewels"), Cat::Jewclus);
        s.price(&mut r, floor.unwrap_or(c.guess), floor.is_none());
        r.bt = Some(c.bts[0].clone());
        r.bts = Some(c.bts.into());
        r.conds = shared(c.conds);
        s.put(r);
    }
}

fn flasks(s: &mut Rows) {
    let group = Group::of("flasks", &["Flask"]);
    for f in t::FLASK_ROWS {
        let (bases, max) = f.ninja.unwrap_or((&[], false));
        let base = bases.iter().filter_map(|b| s.look.get(&group, b)).filter(|p| !p.thin && p.chaos > 0.0).map(|p| p.chaos).reduce(f64::min);
        let quality = f.conds.iter().any(|c| c.key == "Quality" && c.op == ">=");
        let price = base.map(|b| if max { b.max(f.guess) } else { b });
        let mut r = Row::new(f.name.clone(), f.cls.clone(), l!("flasks"), Cat::parse(f.cat).unwrap());
        s.price(&mut r, price.unwrap_or(f.guess), price.is_none() || quality);
        if !r.own {
            r.why = match price {
                Some(p) if quality && max && p == f.guess => Some("A guess: its base sells for less on poe.ninja, and poe.ninja doesn't count quality"),
                Some(_) if quality => Some("Its cheapest base on poe.ninja; quality not counted"),
                _ if f.ninja.is_none() => Some("A guess from trade: poe.ninja's flask prices aren't what a white base sells for"),
                _ => None,
            };
        }
        r.floor = f.floor.map(|n| n as u8);
        r.off = f.off;
        r.bt = f.tip.cloned();
        r.bts = Some(f.bts.into());
        r.conds = shared(f.conds);
        s.put(r);
    }
}

fn chronicle(s: &mut Rows) {
    let group = Group::of("lgchron", &["IncursionTemple"]);
    let named = s.look.get(&group, "Chronicle of Atzoatl");
    let rooms = t::TEMPLE_ROOMS.iter().filter_map(|n| s.look.get(&group, n)).filter(|p| !p.thin && p.chaos > 0.0);
    let by_room = named.is_none();
    let p = named.or_else(|| rooms.reduce(|a, b| if b.chaos < a.chaos { b } else { a }));
    let mut r = Row::new(l!("Chronicle of Atzoatl"), l!(""), l!("league"), Cat::Lgchron);
    s.price(&mut r, p.as_ref().map(|p| p.chaos).filter(|c| *c > 0.0).unwrap_or(3.0), p.as_ref().is_none_or(|p| !(p.chaos > 0.0) || p.thin || p.day1));
    if !r.own && by_room && p.is_some() {
        r.why = Some("The cheapest Chronicle on poe.ninja, which lists them by room");
    }
    s.put(r);
}

/// A section's mode, or by price for a row you set to that.
pub fn mode_of(eff: &crate::currency::Eff, r: &Row) -> Mode {
    if eff.edit(&r.name).is_some_and(|e| e.priced) { Mode::Auto } else { eff.c.mode(r.cat) }
}

