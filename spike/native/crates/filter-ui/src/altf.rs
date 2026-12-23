//! What the filter does with one copied item, for the Alt+F card and the price
//! check's chip (item-panel.ts, rule-conds.ts, loot-place.ts, loot-focus.ts).
//! It needs only the built filter, so it runs off the window's thread.
use crate::names;
use woke_loot::cats::Kind;
use woke_loot::compose::Built;
use woke_loot::currency::{STEP_NAMES, TYPE as STEPS};
use woke_loot::doc::{Block, Cond, Visibility, write_condition};
use woke_loot::edits::{OWN, has_base, signature};
use woke_loot::matcher::{Facts, Matcher, Tri, eval};
use woke_loot::names::rule_label;
use woke_loot::rows::Row;
use woke_loot::safety::TYPE as NET;
use woke_loot::style::{self, Patch};
use woke_loot::tuning::Game;
use woke_loot::{Str, js};

pub const REST: &str = "woke->rest";
pub const WEIGHTS: &str = "woke->weights";
/// Without a zone seen, rules on the area level read this one.
pub const AREA: f64 = 83.;

/// A rule as the card shows it.
#[derive(Debug, Clone, PartialEq)]
pub struct Rule {
    pub kind: Str,
    pub tier: Str,
    pub line: u32,
    pub added: bool,
    pub edit_id: Option<f64>,
    pub visibility: Visibility,
    pub note: Str,
    pub conds: Vec<Cond>,
    /// The look it gives by itself.
    pub look: Patch,
    pub signature: Str,
    /// "Loot › Orbs, Tink".
    pub place: String,
}
impl Rule {
    fn of(b: &Block, row: Option<&Row>) -> Rule {
        Rule {
            kind: b.kind.clone(), tier: b.tier.clone(), line: b.line, added: b.added, edit_id: b.edit_id, visibility: b.visibility, note: b.comment.clone(), conds: b.conditions.clone(),
            look: style::read(b.unlooked.as_deref().unwrap_or(&b.actions)), signature: signature(b).as_str().into(), place: place(&b.kind, &b.tier, row),
        }
    }
    pub fn own(&self) -> bool { self.kind == OWN }
    /// It has a page to go to.
    pub fn goes(&self) -> bool { !self.kind.is_empty() && !self.tier.is_empty() && !self.tier.starts_with('#') }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source { None, Net, Own, Woke }

#[derive(Debug, Clone)]
pub struct Found {
    pub hidden: bool,
    pub source: Source,
    /// The rule that decides; behind the safety net, the one it overrides.
    pub rule: Option<Rule>,
    /// Behind the safety net: whether the item hides without it.
    pub without: Option<bool>,
    /// What the item looks like in game, and before the look strip.
    pub look: Patch,
    pub own_look: Patch,
    /// Rules that styled it on the way.
    pub layers: Vec<String>,
    /// Earlier rules that might catch it, and what the copy doesn't say of each.
    pub maybe: Vec<(Rule, Vec<Str>)>,
    pub maybe_shown: bool,
    /// Other rules that list its base.
    pub also: Vec<Rule>,
    /// Its row on the Loot tab.
    pub row: Option<Row>,
    /// The Loot tab's own card shows it.
    pub priced: bool,
    /// A unique's row, with what else its base can be.
    pub drops: Option<Row>,
}

/// "s0" to "s5": the step rules every Loot section shares.
fn step_of(kind: &str, tier: &str) -> Option<usize> {
    if kind != STEPS { return None }
    match tier.as_bytes() { [b's', n @ b'0'..=b'5'] => Some((n - b'0') as usize), _ => None }
}
fn digits(s: &str) -> bool { !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()) }
/// A normal map's or waystone's tier rule.
pub fn map_band(kind: &str, tier: &str) -> bool { kind == REST && tier.strip_prefix("maps").is_some_and(|t| digits(t.strip_prefix("up").unwrap_or(t))) }
/// Rules whose item has a row of its own on the Loot tab.
pub fn has_row(r: &Rule) -> bool { step_of(&r.kind, &r.tier).is_some() || map_band(&r.kind, &r.tier) }

/// The section a row stands in.
pub fn section(row: &Row, poe2: bool) -> &'static str {
    names::sections(row.cat.kind(), poe2).and_then(|s| s.iter().find(|s| s.cat == row.cat)).map_or("Other", |s| s.name)
}
/// What a rule is called: a shared step rule by the item's own section.
fn place(kind: &str, tier: &str, row: Option<&Row>) -> String {
    let named = |r: &Row| section(r, r.cat.as_str().ends_with('2'));
    match row {
        Some(r) if step_of(kind, tier).is_some() => format!("Loot › {}, {}", named(r), STEP_NAMES[step_of(kind, tier).unwrap_or(0)]),
        Some(r) if map_band(kind, tier) => format!("Loot › {}, {}", named(r), r.name),
        _ => rule_label(kind, tier),
    }
}

// ---- its row ---------------------------------------------------------------------

fn same_cond(a: &Cond, b: &Cond) -> bool {
    let op = |c: &Cond| if c.op == "=" || c.op == "==" { Str::new() } else { c.op.clone() };
    a.key == b.key && op(a) == op(b) && a.values == b.values
}
fn conds(r: &Row) -> &[Cond] { r.conds.as_deref().unwrap_or(&[]) }
fn base(r: &Row) -> &str { r.bt.as_ref().unwrap_or(&r.name) }
/// A unique's row is never a magic, rare or white item's on the same base.
fn wrong_rarity(r: &Row, f: &Facts) -> bool { r.kind == "uniques" && f.rarity.as_ref().is_some_and(|x| x != "Unique") }

fn row_named<'a>(rows: &'a [Row], name: &str, rule: &[Cond]) -> Option<&'a Row> {
    let mut best: Option<(&Row, (usize, bool))> = None;
    for r in rows {
        let mine = base(r) == name;
        if !(mine || r.bts.as_ref().is_some_and(|b| b.iter().any(|x| x == name))) || conds(r).is_empty() { continue }
        if !conds(r).iter().all(|c| rule.iter().any(|x| same_cond(c, x))) { continue }
        let rank = (conds(r).len(), mine);
        if best.is_none_or(|b| rank > b.1) { best = Some((r, rank)) }
    }
    best.map(|b| b.0).or_else(|| rows.iter().find(|r| r.name == name && conds(r).is_empty()))
}
/// "21/20c" of "Arc 21/20c": level, quality, corrupted.
fn gem_band(s: &str) -> Option<(f64, f64, bool)> {
    let (s, corrupted) = s.strip_suffix('c').map_or((s, false), |s| (s, true));
    let (level, quality) = s.split_once('/').unwrap_or((s, "0"));
    (digits(level) && digits(quality)).then(|| (js::number(level), js::number(quality), corrupted))
}
fn row_of_gem<'a>(rows: &'a [Row], gem: &str, f: &Facts, rule: &[Cond]) -> Option<&'a Row> {
    let band = |c: &[Cond]| -> Vec<Cond> { c.iter().filter(|c| matches!(c.key.as_str(), "GemLevel" | "Quality" | "Corrupted")).cloned().collect() };
    let mine = || rows.iter().filter(|r| r.bt.as_ref().is_some_and(|b| b == gem));
    if rule.iter().any(|c| c.key == "GemLevel") {
        let want = band(rule);
        let same = |r: &Row| { let b = band(conds(r)); !conds(r).is_empty() && b.len() == want.len() && b.iter().zip(&want).all(|(a, b)| a.key == b.key && a.op == b.op && a.values == b.values) };
        if let Some(r) = mine().find(|r| same(r)) { return Some(r) }
    }
    dearest(mine().filter(|r| r.name.get(gem.len() + 1..).and_then(gem_band).is_some_and(|b| f.gem_level.unwrap_or(1.) >= b.0 && f.quality.unwrap_or(0.) >= b.1 && (!b.2 || f.corrupted == Some(true)))))
}
/// The dearest, the first of them on a tie.
fn dearest<'a>(rows: impl Iterator<Item = &'a Row>) -> Option<&'a Row> {
    let mut best: Option<&Row> = None;
    for r in rows { if best.is_none_or(|b| r.chaos > b.chaos) { best = Some(r) } }
    best
}
/// The item as the Loot tab lists it; `rule`: what the rule that caught it asks.
pub fn row_of<'a>(game: Game, rows: &'a [Row], f: &Facts, rule: &[Cond]) -> Option<&'a Row> {
    let name = f.base_type.as_ref().unwrap_or(&f.name).as_str();
    if game == Game::Poe1 && f.item_class.as_ref().is_some_and(|c| c.ends_with(" Gems")) { return row_of_gem(rows, name, f, rule) }
    if let Some(r) = row_named(rows, name, rule).filter(|r| !wrong_rarity(r, f)) { return Some(r) }
    // Whatever row its base and conditions fit; the dearest, as its rule comes first.
    let holds = |r: &Row| match &r.bts {
        Some(b) if b.is_empty() => f.item_class.as_ref() == Some(&r.cls),
        Some(b) => b.iter().any(|x| x == name),
        None => base(r) == name,
    };
    dearest(rows.iter().filter(|r| !wrong_rarity(r, f) && holds(r) && conds(r).iter().all(|c| eval(game, c, f) != Some(false))))
}

// ---- the verdict -------------------------------------------------------------------

/// `prices`: the Loot tab's steps are on.
pub fn find(b: &Built, f: &Facts, prices: bool) -> Found {
    let m = b.matcher().find(f);
    let net = m.rule.is_some_and(|r| r.kind == NET);
    let behind = net.then(|| Matcher::without(b.game, &b.doc, &NET).find(f)).filter(|m| m.rule.is_some());
    let rule = behind.as_ref().and_then(|m| m.rule).or(m.rule);
    let plain_map = |r: &Block| prices && r.kind == REST && r.tier.strip_prefix("maps").is_some_and(digits);
    let priced = m.rule.is_some_and(|r| r.kind == STEPS || plain_map(r));
    let stepped = |r: &Block| step_of(&r.kind, &r.tier).is_some() || map_band(&r.kind, &r.tier);
    let row = rule.filter(|r| priced || stepped(r)).and_then(|r| row_of(b.game, &b.rows, f, &r.conditions));
    let made = |r: &Block| Rule::of(r, row);
    let hidden = m.hidden();
    let maybe: Vec<(Rule, Vec<Str>)> = m.uncertain.iter().map(|r| {
        let mut keys: Vec<Str> = vec![];
        for c in r.conditions.iter().filter(|c| eval(b.game, c, f).is_none()) { if !keys.contains(&c.key) { keys.push(c.key.clone()) } }
        (made(r), keys)
    }).collect();
    let mut also: Vec<Rule> = vec![];
    if let Some(name) = &f.base_type {
        for r in b.doc.blocks().filter(|r| !r.disabled && has_base(r, name)) {
            if also.len() == 4 { break }
            let now = rule.is_some_and(|x| x.kind == r.kind && x.tier == r.tier);
            if now || r.kind.is_empty() || r.tier.is_empty() || also.iter().any(|a| a.kind == r.kind && a.tier == r.tier) { continue }
            also.push(made(r));
        }
    }
    let read = |a: Vec<&woke_loot::doc::Action>| style::read(&a.into_iter().cloned().collect::<Vec<_>>());
    Found {
        hidden, look: read(m.actions()), own_look: read(m.own_actions()), priced,
        source: match m.rule { None => Source::None, Some(r) if r.kind == NET => Source::Net, Some(r) if r.kind == OWN => Source::Own, _ => Source::Woke },
        rule: rule.map(made), without: behind.map(|m| m.hidden()), layers: m.layers.iter().map(|r| made(r).place).collect(),
        maybe_shown: hidden && m.uncertain.iter().any(|r| !r.hidden()), maybe, also, row: row.cloned(),
        drops: f.rarity.as_ref().filter(|r| *r == "Unique").and_then(|_| row.filter(|r| r.pool.is_some()).or_else(|| row_of(b.game, &b.rows, f, &[]))).filter(|r| r.kind == "uniques" && r.pool.is_some()).cloned(),
    }
}
impl Found {
    /// The card's line about the rule. `min`: the safety net's price, as text.
    pub fn why(&self, min: &str) -> String {
        let place = self.rule.as_ref().map_or("", |r| r.place.as_str());
        match self.source {
            Source::None => "No rule matches, so it drops with the game's default look.".into(),
            Source::Net => {
                let net = format!("Your price safety net shows it: worth {min} or more.");
                match self.without { Some(hides) => format!("{net} Without it: {place}, {}.", if hides { "hidden" } else { "shown" }), None => net }
            }
            Source::Own if self.hidden => "Your own rule hides it.".into(),
            Source::Own => "Your own rule for this item.".into(),
            Source::Woke => format!("Woke rule: {place}."),
        }
    }
    pub fn who(&self) -> &'static str { match self.source { Source::Own => "Yours", Source::Net => "Safety net", _ => "Woke" } }
    /// "If Vaal: 2 earlier rules".
    pub fn maybe_label(&self) -> String {
        let mut words: Vec<&str> = vec![];
        for k in self.maybe.iter().flat_map(|m| &m.1) {
            let w = match k.as_str() { "HasVaalUniqueMod" | "IsVaalUnique" => "Vaal", "Corrupted" => "corrupted", "Mirrored" => "mirrored", "Identified" => "identified", "Scourged" => "scourged", k => k };
            if !words.contains(&w) { words.push(w) }
        }
        let n = self.maybe.len();
        format!("If {}: {n} earlier rule{}", words.join(" / "), if n == 1 { "" } else { "s" })
    }
    pub fn maybe_tip(&self) -> String {
        self.maybe.iter().map(|(r, keys)| format!("Might be caught earlier by {} (the copy doesn't say {})", r.place, keys.join(", "))).collect::<Vec<_>>().join("\n")
    }
    /// Scored gear and flasks have a card of their own.
    pub fn scored(&self) -> bool { self.source == Source::Woke && self.rule.as_ref().is_some_and(|r| r.kind == WEIGHTS) }
}

/// Where "Go to rule" lands.
#[derive(Debug, Clone, PartialEq)]
pub enum Spot { Row(Kind, Str), Maps, Rares, Flasks, Levelling, Own, Style, Priced, Nowhere }
pub fn spot(r: &Rule, row: Option<&Row>) -> Spot {
    if has_row(r) && let Some(row) = row { return Spot::Row(row.cat.kind(), row.name.clone()) }
    match r.kind.as_str() {
        REST if r.tier.starts_with("maps") => Spot::Maps,
        WEIGHTS if r.tier.starts_with("flask") => Spot::Flasks,
        WEIGHTS => Spot::Rares,
        "woke->levelling" | "woke->build" => Spot::Levelling,
        "woke->rule" => Spot::Own,
        "woke->look" => Spot::Style,
        STEPS => Spot::Priced,
        _ => Spot::Nowhere,
    }
}

// ---- conditions in words -------------------------------------------------------------

pub fn tri(r: Tri) -> (&'static str, &'static str) {
    match r { Some(true) => ("✓", "The item meets this"), Some(false) => ("✗", "The item fails this"), None => ("?", "The item's copy doesn't say") }
}
fn capital(s: &str) -> String { let mut c = s.chars(); c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect()) }
fn axis(key: &str) -> String {
    if key == "LinkedSockets" { return "links".into() }
    let mut out = String::new();
    let mut before = ' ';
    for c in key.chars() {
        if c.is_ascii_uppercase() && before.is_ascii_lowercase() { out.push(' ') }
        out.push(c.to_ascii_lowercase());
        before = c;
    }
    out
}
fn list(v: &[Str]) -> String { if v.len() > 4 { format!("{} +{}", v[..4].join(", "), v.len() - 4) } else { v.join(", ") } }
fn negative(op: &str) -> bool { op == "!=" || op == "!" }
/// "5RRG" as (5, "RRG").
fn sockets(v: &str) -> Option<(&str, String)> {
    let (n, letters) = v.split_at(v.bytes().take_while(u8::is_ascii_digit).count());
    let letters = letters.to_ascii_uppercase();
    letters.bytes().all(|b| b"RGBWAD".contains(&b)).then_some((n, letters))
}
fn socket_words(c: &Cond) -> Option<String> {
    let all: Vec<(&str, String)> = c.values.iter().map(|v| sockets(v)).collect::<Option<_>>()?;
    if !all.iter().any(|v| !v.1.is_empty()) { return None }
    let say = |(n, letters): &(&str, String)| {
        let words = [('R', "red"), ('G', "green"), ('B', "blue"), ('W', "white"), ('A', "abyss"), ('D', "delve")].iter()
            .filter_map(|(l, w)| Some(letters.matches(*l).count()).filter(|n| *n > 0).map(|n| format!("{n} {w}"))).collect::<Vec<_>>().join(", ");
        match (n.is_empty(), words.is_empty()) { (true, _) => words, (_, true) => format!("{n} sockets"), _ => format!("{n} sockets with {words}") }
    };
    let at = match c.op.as_str() { ">=" | ">" | "" => "at least ", "<" | "<=" => "at most ", op if negative(op) => "not ", _ => "" };
    let linked = all.iter().all(|(n, l)| l.len() + n.parse::<usize>().unwrap_or(0) >= 2);
    let head = if c.key == "Sockets" { "Sockets:" } else if linked { "Linked:" } else { "Socket:" };
    Some(format!("{head} {at}{}", all.iter().map(say).collect::<Vec<_>>().join(" or ")))
}
fn plain(c: &Cond) -> String {
    let mut out = c.key.to_string();
    let op = format!("{}{}", c.op, c.count.map_or(String::new(), |n| n.to_string()));
    if !op.is_empty() { out = format!("{out} {op}") }
    for v in c.values.iter().take(3) { out = format!("{out} {v}") }
    if c.values.len() > 3 { out.push_str(" …") }
    out
}
/// One condition in words. A long item list names the item's own entry first.
pub fn cond_words(c: &Cond, base: &str) -> String {
    if c.key == "BaseType" && c.values.len() > 3 {
        return match c.values.iter().find(|v| *v == base || !base.is_empty() && base.contains(v.as_str())) {
            Some(hit) => format!("Item: {hit} and {} more", c.values.len() - 1),
            None => format!("Item: {} more", c.values.len()),
        };
    }
    if c.key == "HasExplicitMod" { let mut s = String::new(); write_condition(&mut s, c); return s.trim().to_string() }
    let name = axis(&c.key);
    if let [v] = c.values.as_slice() && (v == "True" || v == "False") {
        return if (v == "True") != negative(&c.op) { capital(&name) } else { format!("Not {name}") };
    }
    match c.key.as_str() {
        "Class" => return format!("Class: {}", list(&c.values)),
        "BaseType" => return format!("Item: {}", list(&c.values)),
        "Rarity" => return format!("Rarity: {}{}", list(&c.values), if matches!(c.op.as_str(), "" | "=" | "==") { String::new() } else { format!(" ({})", c.op) }),
        "EnchantmentPassiveNode" => return format!("Cluster passive: {}", list(&c.values)),
        "HasInfluence" if c.values.len() == 1 && c.has("None") => return "No influence".into(),
        "HasInfluence" => return format!("Influence: {}{}", if c.op == "==" && c.values.len() > 1 { "all of " } else { "" }, list(&c.values)),
        "SocketGroup" | "Sockets" => if let Some(s) = socket_words(c) { return s },
        _ => {}
    }
    let one = match c.values.as_slice() { [v] if c.count.is_none() && digits(v) => Some(js::number(v)), _ => None };
    let Some(n) = one else { return plain(c) };
    let size = match c.key.as_str() { "Width" => Some("wide"), "Height" => Some("tall"), _ => None };
    let (from, to) = match c.op.as_str() { ">=" => (Some(n), None), ">" => (Some(n + 1.), None), "<=" => (None, Some(n)), "<" => (None, Some(n - 1.)), "" | "=" | "==" => (Some(n), Some(n)), _ => return plain(c) };
    match (size, from, to) {
        (Some(w), Some(a), None) => format!("{a}+ {w}"),
        (Some(w), None, Some(b)) => format!("Up to {b} {w}"),
        (Some(w), ..) => format!("{n} {w}"),
        (None, Some(a), None) => format!("{} {a}+", capital(&name)),
        (None, None, Some(b)) => format!("{} up to {b}", capital(&name)),
        _ => format!("{} {n}", capital(&name)),
    }
}

// ---- the card's own undo --------------------------------------------------------------

/// Takes back only what was changed on the card, never the editor's older steps.
pub struct Trail<S> { seen: S, done: Vec<(S, S, String)>, undone: Vec<(S, S, String)> }
impl<S: Clone + PartialEq> Trail<S> {
    pub fn new(now: S) -> Trail<S> { Trail { seen: now, done: vec![], undone: vec![] } }
    /// The settings as they are now. Back to how they were before an earlier
    /// change, those changes cancel out.
    pub fn look(&mut self, now: &S, label: impl FnOnce(&S, &S) -> String) {
        if *now == self.seen { return }
        match self.done.iter().position(|d| d.0 == *now) {
            Some(i) => self.done.truncate(i),
            None => { let l = label(&self.seen, now); self.done.push((self.seen.clone(), now.clone(), l)) }
        }
        self.undone.clear();
        self.seen = now.clone();
    }
    pub fn labels(&self) -> Vec<String> { self.done.iter().map(|d| d.2.clone()).collect() }
    /// What to put back; None when there is nothing.
    pub fn undo(&mut self) -> Option<S> {
        let d = self.done.pop()?;
        self.seen = d.0.clone();
        self.undone.push(d);
        Some(self.seen.clone())
    }
    pub fn redo(&mut self) -> Option<S> {
        let d = self.undone.pop()?;
        self.seen = d.1.clone();
        self.done.push(d);
        Some(self.seen.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use woke_loot::cond;

    #[test]
    fn conditions_read_as_words() {
        let say = |c: Cond| cond_words(&c, "Vaal Regalia");
        assert_eq!(say(cond!("ItemLevel", ">=", "68")), "Item level 68+");
        assert_eq!(say(cond!("MapTier", "<", "14")), "Map tier up to 13");
        assert_eq!(say(cond!("Mirrored", "", "False")), "Not mirrored");
        assert_eq!(say(cond!("FracturedItem", "", "True")), "Fractured item");
        assert_eq!(say(cond!("Rarity", "<=", "Rare")), "Rarity: Rare (<=)");
        assert_eq!(say(cond!("Class", "==", "Amulets", "Belts", "Boots", "Gloves", "Rings")), "Class: Amulets, Belts, Boots, Gloves +1");
        assert_eq!(say(cond!("BaseType", "==", "A", "B", "C", "Vaal Regalia")), "Item: Vaal Regalia and 3 more");
        assert_eq!(say(cond!("BaseType", "==", "A", "B", "C", "D")), "Item: 4 more");
        assert_eq!(say(cond!("LinkedSockets", ">=", "6")), "Links 6+");
        assert_eq!(say(cond!("Height", "<=", "3")), "Up to 3 tall");
        assert_eq!(say(cond!("SocketGroup", ">=", "RGB")), "Linked: at least 1 red, 1 green, 1 blue");
        assert_eq!(say(cond!("SocketGroup", "", "A")), "Socket: at least 1 abyss");
        assert_eq!(say(cond!("Sockets", ">=", "5RRG")), "Sockets: at least 5 sockets with 2 red, 1 green");
        assert_eq!(say(cond!("HasInfluence", "", "None")), "No influence");
    }
    #[test]
    fn gem_bands() {
        assert_eq!(gem_band("21/20c"), Some((21., 20., true)));
        assert_eq!(gem_band("20"), Some((20., 0., false)));
        assert_eq!(gem_band("of Something"), None);
    }
    #[test]
    fn map_rules() {
        assert!(map_band(REST, "maps16") && map_band(REST, "mapsup14"));
        assert!(!map_band(REST, "mapsblight") && !map_band(STEPS, "maps16"));
        assert_eq!(step_of(STEPS, "s5"), Some(5));
        assert_eq!(step_of(STEPS, "s6"), None);
    }
    #[test]
    fn undo_takes_back_only_the_cards_own() {
        let name = |a: &i32, b: &i32| format!("{a} to {b}");
        let mut t = Trail::new(1);
        t.look(&2, name);
        t.look(&2, name);
        t.look(&3, name);
        assert_eq!(t.labels(), ["1 to 2", "2 to 3"]);
        assert_eq!(t.undo(), Some(2));
        assert_eq!(t.redo(), Some(3));
        // Switched back to where it began: nothing left to undo.
        t.look(&1, name);
        assert!(t.labels().is_empty());
        assert_eq!(t.undo(), None);
    }
}
