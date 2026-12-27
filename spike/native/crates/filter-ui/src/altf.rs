//! What the filter does with one copied item, for the Alt+F card and the price
//! check's chip (rule-conds.ts, loot-place.ts, loot-focus.ts).
//! It needs only the built filter, so it runs off the window's thread.
use woke_loot::cats::{Cat, Kind};
use woke_loot::compose::Built;
use woke_loot::currency::{STEP_NAMES, TYPE as STEPS};
use woke_loot::doc::{Action, Block, Cond, Doc, Visibility};
use woke_loot::edits::{OWN, signature};
use woke_loot::matcher::{Facts, Match, Matcher, eval};
use woke_loot::names::rule_label;
use woke_loot::rule_names::{REST, key_word};
use woke_loot::rows::Row;
use woke_loot::safety::TYPE as NET;
use woke_loot::style::{self, Patch};
use woke_loot::tuning::Game;
use woke_loot::{Str, js};

pub const WEIGHTS: &str = "woke->weights";

/// A rule as the card shows it.
#[derive(Debug, Clone, PartialEq)]
pub struct Rule {
    pub kind: Str,
    pub tier: Str,
    /// The item's own class, when the way to its page needs it.
    pub class: Option<Str>,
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
    fn of(game: Game, b: &Block, row: Option<&Row>) -> Rule {
        Rule {
            kind: b.kind.clone(), tier: b.tier.clone(), class: None, line: b.line, added: b.added, edit_id: b.edit_id, visibility: b.visibility, note: b.comment.clone(), conds: b.conditions.clone(),
            look: style::read(b.unlooked.as_deref().unwrap_or(&b.actions)), signature: signature(b).as_str().into(), place: place(game, &b.kind, &b.tier, row),
        }
    }
    /// A rule known by its name alone.
    pub fn named(game: Game, b: &Block) -> Rule { Rule::of(game, b, None) }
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
    /// Earlier rules that might catch it, and what the copy doesn't say of each.
    pub maybe: Vec<(Rule, Vec<Str>)>,
    pub maybe_shown: bool,
    /// The filter keeps showing the newest flask sizes in maps.
    pub newest_flasks: bool,
    /// Its row on the Loot tab.
    pub row: Option<Row>,
    /// The Loot tab's own card shows it.
    pub priced: bool,
    /// No prices were in yet, so no item had a row.
    pub bare: bool,
}

/// "s0" to "s5": the step rules every Loot section shares.
fn step_of(kind: &str, tier: &str) -> Option<usize> {
    if kind != STEPS { return None }
    match tier.as_bytes() { [b's', n @ b'0'..=b'5'] => Some((n - b'0') as usize), _ => None }
}
fn digits(s: &str) -> bool { !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()) }
/// A normal map's or waystone's tier rule.
pub fn map_band(kind: &str, tier: &str) -> bool { kind == REST && tier.strip_prefix("maps").is_some_and(|t| digits(t.strip_prefix("up").unwrap_or(t))) }
/// A normal map's own tier rule.
pub fn plain_map(r: &Rule) -> bool { r.kind == REST && r.tier.strip_prefix("maps").is_some_and(digits) }
/// "Decent": a Loot step's own name.
pub fn step_name(kind: &str, tier: &str) -> Option<&'static str> { step_of(kind, tier).map(|n| STEP_NAMES[n]) }
/// Rules whose item has a row of its own on the Loot tab.
pub fn has_row(r: &Rule) -> bool { step_of(&r.kind, &r.tier).is_some() || map_band(&r.kind, &r.tier) }

/// The section a row stands in.
pub fn section(row: &Row, poe2: bool) -> &'static str {
    crate::always::section_name(row.cat, poe2)
}
/// What a rule is called: a shared step rule by the item's own section.
fn place(game: Game, kind: &str, tier: &str, row: Option<&Row>) -> String {
    let named = |r: &Row| section(r, r.cat.as_str().ends_with('2'));
    match row {
        Some(r) if step_of(kind, tier).is_some() => format!("Loot › {}, {}", named(r), STEP_NAMES[step_of(kind, tier).unwrap_or(0)]),
        Some(r) if map_band(kind, tier) => format!("Loot › {}, {}", named(r), r.name),
        _ => rule_label(game, kind, tier),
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
    let row = row_of(b.game, b.item_rows(), f, rule.map_or(&[], |r| &r.conditions));
    let made = |r: &Block| Rule::of(b.game, r, row);
    let hidden = m.hidden();
    let maybe: Vec<(Rule, Vec<Str>)> = m.uncertain.iter().map(|r| {
        let mut keys: Vec<Str> = vec![];
        for c in r.conditions.iter().filter(|c| eval(b.game, c, f).is_none()) { if !keys.contains(&c.key) { keys.push(c.key.clone()) } }
        (made(r), keys)
    }).collect();
    let read = |a: Vec<&Action>| style::read(&a.into_iter().cloned().collect::<Vec<_>>());
    Found {
        hidden, look: read(m.actions()), own_look: read(m.own_actions()), priced,
        source: match m.rule { None => Source::None, Some(r) if r.kind == NET => Source::Net, Some(r) if r.kind == OWN => Source::Own, _ => Source::Woke },
        rule: rule.map(made), without: behind.map(|m| m.hidden()),
        maybe_shown: hidden && m.uncertain.iter().any(|r| !r.hidden()), maybe, row: row.cloned(), bare: b.item_rows().is_empty(),
        newest_flasks: b.doc.blocks().any(|r| r.kind == REST && r.tier == "newestflasks"),
    }
}
/// What an older version of the filter, the one the game still runs, does with
/// the item. None: the same as this one.
pub fn in_older(b: &Built, old: &Doc, f: &Facts, row: Option<&Row>) -> Option<String> {
    let (now, then) = (b.matcher().find(f), Matcher::new(b.game, old).find(f));
    let same_rule = now.rule.map(|r| (&r.kind, &r.tier)) == then.rule.map(|r| (&r.kind, &r.tier));
    let looks = |m: &Match| { let mut a: Vec<Action> = m.actions().into_iter().cloned().collect(); a.sort_by(|x, y| x.key.cmp(&y.key)); a };
    if now.visibility == then.visibility && same_rule && looks(&now) == looks(&then) { return None }
    let rule = then.rule.map_or_else(|| "no rule, the game default".into(), |r| place(b.game, &r.kind, &r.tier, row));
    Some(if then.hidden() { format!("is hidden: {rule}") }
        // Shown either way, so it's the look or sound that differs.
        else if !now.hidden() && same_rule { format!("shows with that version's look or sound: {rule}") }
        else { format!("shows: {rule}") })
}
impl Found {
    /// "If Vaal: 2 earlier rules".
    pub fn maybe_label(&self) -> String {
        let mut words: Vec<String> = vec![];
        for k in self.maybe.iter().flat_map(|m| &m.1) {
            let w = key_word(k);
            if !words.contains(&w) { words.push(w) }
        }
        let n = self.maybe.len();
        format!("If {}: {n} earlier rule{}", words.join(" / "), if n == 1 { "" } else { "s" })
    }
    pub fn maybe_tip(&self) -> String {
        self.maybe.iter().map(|(r, keys)| {
            let mut words: Vec<String> = vec![];
            for w in keys.iter().map(|k| key_word(k)) { if !words.contains(&w) { words.push(w) } }
            format!("Might be caught earlier by {} (the copy doesn't say: {})", r.place, words.join(", "))
        }).collect::<Vec<_>>().join("\n")
    }
    /// Scored gear and flasks have a card of their own.
    pub fn scored(&self) -> bool { self.source == Source::Woke && self.rule.as_ref().is_some_and(|r| r.kind == WEIGHTS) }
    /// "Go to rule" opens the item's own row, which comes with the prices.
    pub fn row_to_come(&self) -> bool {
        self.bare && self.row.is_none() && self.rule.as_ref().is_some_and(|r| on_own_row(r) || r.kind == REST && !r.tier.starts_with("maps") && !matches!(r.tier.as_str(), "rares" | "plaingear"))
    }
}
/// The rule opens the item's own row, not a page.
fn on_own_row(r: &Rule) -> bool { has_row(r) || crate::card::says::gem_rule(&r.note).is_some() || r.kind == STEPS && r.tier == "mapfloor" }

/// Where "Go to rule" lands.
#[derive(Debug, Clone, PartialEq)]
pub enum Spot { Row(Kind, Str), Section(Cat), Kind(Kind), Maps, Recipes, Chancing, Rares, Flasks, Levelling, Own, Style, Nowhere }
pub fn spot(r: &Rule, row: Option<&Row>) -> Spot {
    let on_row = |row: &Row| Spot::Row(row.cat.kind(), row.name.clone());
    let gem = crate::card::says::gem_rule(&r.note);
    if on_own_row(r) && let Some(row) = row { return on_row(row) }
    match r.kind.as_str() {
        REST if r.tier.starts_with("maps") => Spot::Maps,
        REST if matches!(r.tier.as_str(), "rares" | "plaingear") => Spot::Rares,
        REST => row.map_or(Spot::Nowhere, on_row),
        WEIGHTS if r.tier.starts_with("flask") => Spot::Flasks,
        WEIGHTS => Spot::Rares,
        "woke->levelling" | "woke->build" => Spot::Levelling,
        "woke->rule" => Spot::Own,
        "woke->look" => Spot::Style,
        "woke->chancing" => Spot::Chancing,
        STEPS => match r.tier.as_str() {
            _ if r.note.contains(": recipe: ") => Spot::Recipes,
            _ if gem.is_some() => gem.map_or(Spot::Nowhere, |g| Spot::Section(g.0)),
            "mapfloor" => Spot::Maps,
            "recipes" => Spot::Recipes,
            "levelling" => Spot::Levelling,
            "chancing" => Spot::Chancing,
            t if t.starts_with("u-") => Spot::Kind(Kind::Uniques),
            t => Spot::Kind(Cat::parse(t).map_or(Kind::Currency, Cat::kind)),
        },
        _ => Spot::Nowhere,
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
