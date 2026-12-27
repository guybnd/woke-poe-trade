//! What Map mods' strip does to the search of a chart, contract or invitation:
//! the numbers, each mod's Any / Has / Not, and the plain search. A map's own
//! search box is board.rs, on the same rows.
use super::check::{MapCheck, Verdict, is_map_like};
use super::settings::{MapMods, Rating};
use super::{State, count, num};
use crate::add::{groups_of, home};
use crate::filters::pseudo::maps::{KIND_FAMILIES, own_option};
use crate::filters::types::*;
use std::collections::{HashMap, HashSet};
use woke_core::parser::item::ParsedItem;
use woke_core::parser::modifiers::ModifierMechanic;
use woke_core::{GameData, js};

/// Each number's label and the row that searches it.
pub const PROPS: [(&str, &str); 12] = [
    ("Drops", "item.map_atlas_drops"),
    ("Quant", "item.map_item_quantity"),
    ("Rarity", "item.map_item_rarity"),
    ("Pack", "item.map_pack_size"),
    ("Currency", "pseudo.pseudo_map_more_currency_drops"),
    ("Threads", "pseudo.pseudo_map_more_scarab_drops"),
    ("Maps", "pseudo.pseudo_map_more_map_drops"),
    ("Div cards", "pseudo.pseudo_map_more_card_drops"),
    // PoE 2's, with Rarity and Pack.
    ("Waystones", "item.map_drop_chance"),
    ("Mon. rarity", "item.map_rare_monsters"),
    ("Effect", "item.map_magic_monsters"),
    ("Revives", "item.map_revives"),
];
pub(super) fn label_of(f: &StatFilter) -> Option<&'static str> {
    let id = f.trade_id.first()?;
    PROPS.iter().find(|(_, p)| p == id).map(|(l, _)| *l)
}
fn raises(label: &str) -> &'static str {
    match label {
        "Drops" => "Atlas Drops raises Maps, Threads and league resources found (Splinters, Hiveblood, Lifeforce), not currency. It also counts as Item Rarity.",
        "Quant" => "Item Quantity: more items of every kind (old maps and charts only).",
        "Rarity" => "Item Rarity: better currency from monsters, and more magic, rare and unique items.",
        "Pack" => "Pack size: more monsters, so more of everything.",
        "Currency" => "More currency items dropped.",
        "Threads" => "More Threads dropped.",
        "Maps" => "More maps dropped.",
        "Waystones" => "Waystone Drop Chance: more waystones drop.",
        "Mon. rarity" => "Monster Rarity: more magic and rare monsters.",
        "Effect" => "Monster Effectiveness: harder monsters that give more.",
        "Revives" => "Revives Available: how many times you can come back.",
        _ => "More divination cards dropped.",
    }
}

// ------------------------------------------------------------ the map's kind

#[derive(Debug, Clone, PartialEq)]
pub struct KindChoice {
    pub key: String,
    pub label: String,
    /// Elder or Shaper, Citadel, Originator, as `MapKindRow::pick`.
    picks: [String; 3],
}
impl KindChoice {
    pub fn is_wide(&self) -> bool { self.key == "any" || self.key == "any-originator" }
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Kind { elder: Option<u32>, pub citadel: Option<u32>, originator: bool }
impl Kind {
    pub fn of(item: &ParsedItem) -> Kind {
        let own = |i: usize| own_option(item, &KIND_FAMILIES[i]);
        Kind { elder: own(0), citadel: own(1), originator: own(2).is_some() }
    }
    pub fn key(self) -> String {
        let base = match (self.elder, self.citadel) { (Some(2), _) => "elder", (Some(1), _) => "shaper", (_, Some(_)) => "citadel", _ => "normal" };
        format!("{base}{}", if self.originator { " Originator" } else { "" })
    }
    /// The menu: each kind without the Originator, then with it.
    pub fn choices(self) -> Vec<KindChoice> {
        let citadel = self.citadel.map_or("has:1,2,3,4".to_owned(), |c| format!("has:{c}"));
        let conqueror = match self.citadel { Some(1) => "Baran", Some(2) => "Veritania", Some(3) => "Al-Hezmin", Some(4) => "Drox", _ => "Conqueror" };
        let mut out = Vec::new();
        for (key, label, elder, citadel) in [
            ("normal", "Normal", "not", "not"), ("elder", "Elder", "has:2", "not"),
            ("shaper", "Shaper", "has:1", "not"), ("citadel", conqueror, "not", citadel.as_str()),
        ] {
            let with = |key: String, label: String, orig: &str| KindChoice { key, label, picks: [elder.into(), citadel.into(), orig.into()] };
            out.push(with(key.into(), label.into(), "not"));
            out.push(with(format!("{key} Originator"), if key == "normal" { "Originator".into() } else { format!("{label} Originator") }, "has"));
        }
        let any = |key: &str, label: &str, orig: &str| KindChoice { key: key.into(), label: label.into(), picks: ["off".into(), "off".into(), orig.into()] };
        out.push(any("any-originator", "Any Originator", "has"));
        out.push(any("any", "Any kind", "off"));
        out
    }
}
pub(super) fn family(f: &StatFilter) -> Option<usize> {
    let kind = f.map_kind.as_ref()?;
    KIND_FAMILIES.iter().position(|k| k.name == kind.family)
}

// ------------------------------------------------------------ rows

pub(super) fn rows(stats: &[FilterOrGroup]) -> impl Iterator<Item = &StatFilter> {
    stats.iter().filter_map(|s| match s { FilterOrGroup::Row(f) => Some(f), _ => None })
}
pub(super) fn rows_mut(stats: &mut [FilterOrGroup]) -> impl Iterator<Item = &mut StatFilter> {
    stats.iter_mut().filter_map(|s| match s { FilterOrGroup::Row(f) => Some(f), _ => None })
}
fn row_mut(stats: &mut [FilterOrGroup], id: RowId) -> Option<&mut StatFilter> { rows_mut(stats).find(|f| f.id == id) }
pub(super) fn prop<'a>(stats: &'a [FilterOrGroup], label: &str) -> Option<&'a StatFilter> { rows(stats).find(|f| label_of(f) == Some(label)) }
pub(super) fn prop_mut<'a>(stats: &'a mut [FilterOrGroup], label: &str) -> Option<&'a mut StatFilter> { rows_mut(stats).find(|f| label_of(f) == Some(label)) }
pub(super) fn is_line(f: &StatFilter) -> bool { f.map_mod || f.map_line }
pub(super) fn min_of(f: &StatFilter) -> Option<f64> { f.roll.as_ref()?.min }
pub fn state_of(f: &StatFilter) -> State { if f.disabled { State::Any } else if f.not { State::Not } else { State::Has } }
pub(super) fn is_any_of(f: &StatFilter) -> bool { f.trade_id.len() > 1 }
pub(super) fn is_rare_only(f: &StatFilter) -> bool { f.tag == FilterTag::Mechanic(ModifierMechanic::RareOnly) }
fn starts(text: &str, with: &str) -> bool { text.get(..with.len()).is_some_and(|t| t.eq_ignore_ascii_case(with)) }
/// The influence is what the map is: Base map never touches it.
pub(super) fn is_identity(f: &StatFilter) -> bool {
    let citadel = || {
        let rest = f.stat_ref.get("Map contains ".len()..)?;
        let (name, rest) = rest.split_once(' ')?;
        Some(!name.is_empty() && starts(rest, "Citadel"))
    };
    let t = &f.stat_ref;
    starts(t, "Area is influenced by") || starts(t, "Map is occupied by") || (starts(t, "Map contains ") && citadel() == Some(true))
}
/// The rows Base map unticks: all but the map's lines, its kind and its influence.
fn is_plain(s: &FilterOrGroup) -> bool {
    match s { FilterOrGroup::Group(_) => true, FilterOrGroup::Row(f) => !is_line(f) && f.map_kind.is_none() && !is_identity(f) }
}
/// A number may be over the map's own: a better one is looked for then. Revives go from one to six.
fn clamp_min(f: &StatFilter, n: f64) -> f64 { if label_of(f) == Some("Revives") { n.clamp(1., 6.) } else { n.max(0.) } }
pub(super) fn turn(f: &mut StatFilter, on: bool) {
    f.disabled = !on;
    // An added number with no minimum would search nothing: at least 1.
    if on && f.map_extra && let Some(r) = &mut f.roll { r.min = r.min.or(Some(1.)) }
}
/// The rows the strip stands in for, and those the list never shows on a map.
pub fn owned(stats: &[FilterOrGroup], strip: bool) -> HashSet<RowId> {
    rows(stats).filter(|f| {
        f.room_strip || f.valdo_void || f.map_kind.is_some() || f.map_extra
            || (strip && (is_line(f) || label_of(f).is_some() || KIND_FAMILIES.iter().any(|k| f.trade_id.first().is_some_and(|id| id == k.id))))
    }).map(|f| f.id).collect()
}
pub fn is_shown(item: &ParsedItem, set: &MapMods) -> bool {
    set.on && set.strip_on_price_check && is_map_like(item) && !item.is_unidentified && item.map_completion_reward.is_none()
}

// ------------------------------------------------------------ what it shows

#[derive(Debug, Clone, PartialEq)]
pub struct AnyOfBox { pub label: String, pub on: bool, pub title: String }
#[derive(Debug, Clone, PartialEq)]
pub struct ModRow {
    pub text: String,
    pub matcher: String,
    pub rating: Rating,
    /// Rated by Map mods; else a line it skips.
    pub rated: bool,
    pub filter: Option<RowId>,
    pub state: State,
    pub rare_only: bool,
    pub any_of: Option<AnyOfBox>,
}
#[derive(Debug, Clone, PartialEq)]
pub struct Tile {
    pub label: &'static str,
    /// `None`: not on this map.
    pub value: Option<f64>,
    /// `None`: the bulk search has no such row.
    pub filter: Option<RowId>,
    pub on: bool,
    pub min: Option<f64>,
    pub title: String,
}
#[derive(Debug, Clone, PartialEq)]
pub struct KindFacts {
    pub choices: Vec<KindChoice>,
    pub own: String,
    pub current: Option<String>,
    /// The choice its button names.
    pub shown: Option<usize>,
    pub citadel: Option<u32>,
    pub title: String,
}
#[derive(Debug, Clone, PartialEq)]
pub struct Facts {
    /// `None`: a mod couldn't be read.
    pub tone: Option<Verdict>,
    pub badge: &'static str,
    pub headline: &'static str,
    pub juice: Option<f64>,
    pub summary: String,
    pub picked: String,
    pub has_filters: bool,
    pub base_only: bool,
    pub base_title: &'static str,
    pub tiles: Vec<Tile>,
    pub rows: Vec<ModRow>,
}

struct Snapshot { preset: &'static str, on: Vec<RowId>, mods: Vec<(RowId, State)>, added: Vec<AddedMod> }

/// What the strip remembers while a check is open.
#[derive(Default)]
pub struct Strip {
    /// The mods in the order first shown: a rating never moves a row.
    order: Vec<String>,
    /// Presets that were set up once: clicks after that are kept.
    pub(super) applied: HashSet<&'static str>,
    /// The roll range each row was made with, for when Has follows Not.
    made: HashMap<(&'static str, RowId), (Option<f64>, Option<f64>)>,
    cleared: Option<Snapshot>,
    /// What only a map's own search box remembers.
    pub(super) board: super::board::Kept,
}

/// What every step works on.
pub struct At<'a> { pub data: &'a GameData, pub item: &'a ParsedItem, pub check: &'a MapCheck, pub preset: &'a mut FilterPreset }
impl At<'_> {
    pub(super) fn is_bulk(&self) -> bool { self.preset.id == "filters.preset_bulk" }
    pub(super) fn stats(&mut self) -> &mut Vec<FilterOrGroup> { &mut self.preset.stats }
}

impl Strip {
    pub(super) fn mod_rows(&mut self, at: &At) -> Vec<ModRow> {
        let mut used = HashSet::new();
        let stats = &at.preset.stats;
        let row = |f: Option<&StatFilter>, text: &str, matcher: &str, rating: Rating, rated: bool| ModRow {
            text: text.to_owned(), matcher: matcher.to_owned(), rating, rated,
            filter: f.map(|f| f.id), state: f.map_or(State::Any, state_of), rare_only: f.is_some_and(is_rare_only),
            any_of: f.and_then(|f| {
                let any = f.any_of.as_ref()?;
                let (on, n, label) = (is_any_of(f), any.ids.len(), &any.label);
                let title = if on { format!("Ticked: Has and Not count any {label} (all {n} kinds). Untick to count only this one.") }
                    else { format!("Unticked: Has and Not count only this {label}. Tick to count any of the {n} kinds.") };
                Some(AnyOfBox { label: any.label.clone(), on, title })
            }),
        };
        let mut rated: Vec<ModRow> = at.check.mods.iter().map(|m| {
            let says = |f: &StatFilter| f.stat_ref == m.matcher || f.sources.iter().any(|s| s.stat.stat.matchers.iter().any(|w| w.string == m.matcher));
            let f = rows(stats).find(|f| f.map_mod && !used.contains(&f.id) && says(f));
            used.extend(f.map(|f| f.id));
            row(f, &m.text, &m.matcher, m.rating, true)
        }).collect();
        for r in &rated { if !self.order.contains(&r.matcher) { self.order.push(r.matcher.clone()) } }
        rated.sort_by_key(|r| self.order.iter().position(|m| *m == r.matcher));
        let mut out: Vec<ModRow> = rows(stats).filter(|f| is_line(f) && !used.contains(&f.id)).map(|f| row(Some(f), &f.text, &f.stat_ref, Rating::Ok, false)).collect();
        out.append(&mut rated);
        out
    }

    pub fn set_state(&mut self, at: &mut At, id: RowId, state: State) {
        let key = (at.preset.id, id);
        let Some(f) = row_mut(at.stats(), id) else { return };
        f.disabled = state == State::Any;
        f.not = state == State::Not;
        if let Some(r) = &mut f.roll {
            let made = *self.made.entry(key).or_insert((r.min, r.max));
            (r.min, r.max) = if state == State::Not { (None, None) } else { made };
        }
    }
    pub fn toggle_any_of(&mut self, at: &mut At, id: RowId) {
        let Some(f) = row_mut(at.stats(), id) else { return };
        let on = is_any_of(f);
        if let Some(any) = &f.any_of { f.trade_id = if on { any.exact.clone() } else { any.ids.clone() } }
    }

    pub fn toggle_prop(&mut self, at: &mut At, label: &str) {
        if let Some(f) = prop_mut(at.stats(), label) { let on = f.disabled; turn(f, on) }
    }
    /// The wheel moves the min and turns the number on. False: nothing changed.
    pub fn wheel(&mut self, at: &mut At, label: &str, up: bool) -> bool {
        let Some(f) = prop_mut(at.stats(), label) else { return false };
        // A number the map hasn't got turns on only with a click.
        if f.roll.is_none() || (f.map_extra && f.disabled) { return false }
        let now = min_of(f).or(f.roll.as_ref().map(|r| r.value)).unwrap_or(0.);
        let to = clamp_min(f, now + if up { 1. } else { -1. });
        if let Some(r) = &mut f.roll { r.min = Some(to) }
        f.disabled = false;
        true
    }
    /// A drag moves the min to `n` and turns the number on.
    pub fn drag_min(&mut self, at: &mut At, label: &str, n: f64) {
        let Some(f) = prop_mut(at.stats(), label) else { return };
        let to = clamp_min(f, n);
        let Some(r) = &mut f.roll else { return };
        r.min = Some(to);
        f.disabled = false;
    }
    /// A typed min; empty searches any amount. What the box then shows.
    pub fn type_min(&mut self, at: &mut At, label: &str, n: Option<f64>) -> Option<f64> {
        let f = prop_mut(at.stats(), label)?;
        let to = n.filter(|n| n.is_finite()).map(|n| clamp_min(f, js::round(n))).or(f.map_extra.then_some(1.));
        f.roll.as_mut()?.min = to;
        to
    }

    pub fn pick_kind(&mut self, at: &mut At, key: &str) {
        let Some(c) = Kind::of(at.item).choices().into_iter().find(|c| c.key == key) else { return };
        for f in rows_mut(at.stats()) {
            if let Some(i) = family(f) {
                f.disabled = c.picks[i] == "off";
                if let Some(k) = &mut f.map_kind { k.pick = c.picks[i].clone() }
            } else if f.map_line && starts(&f.stat_ref, "Map is occupied by") {
                // A guardian comes only with the Elder: another kind would find nothing.
                f.disabled = c.picks[0] != "has:2";
            }
        }
    }

    pub(super) fn current_kind(at: &At, choices: &[KindChoice]) -> Option<usize> {
        let fits = |c: &KindChoice| rows(&at.preset.stats).all(|f| family(f).is_none_or(|i| {
            let pick = f.map_kind.as_ref().map_or("off", |k| k.pick.as_str());
            c.picks[i] == if f.disabled { "off" } else { pick }
        }));
        choices.iter().position(fits)
    }

    // ---------------------------------------- Base map

    fn is_base(&self, at: &At) -> bool {
        at.preset.stats.iter().filter(|s| is_plain(s)).all(|s| s.head().disabled)
            && rows(&at.preset.stats).filter(|f| is_line(f) && !is_identity(f)).all(|f| f.disabled)
            && at.preset.filters.added_mods.iter().all(|m| m.disabled)
    }
    /// Whether the plain map is searched, and what the button says.
    pub(super) fn base(&self, at: &At) -> (bool, &'static str) {
        let on = self.is_base(at);
        (on, match (on, self.cleared.is_some()) {
            (true, true) => "Searching the plain map. Click to bring back the numbers and mods you had ticked.",
            (true, false) => "Searching the plain map: no number or mod is ticked.",
            _ => "Plain map: unticks every number and mod (its kind stays). Click again to undo. Press Search to run it.",
        })
    }
    /// Unticks everything but what the map is; a second time brings it back.
    pub fn toggle_base(&mut self, at: &mut At) {
        if !self.is_base(at) {
            let stats = &at.preset.stats;
            let s = Snapshot {
                preset: at.preset.id,
                on: stats.iter().filter(|s| is_plain(s) && !s.head().disabled).map(|s| s.head().id).collect(),
                mods: rows(stats).filter(|f| is_line(f) && !is_identity(f) && !f.disabled).map(|f| (f.id, state_of(f))).collect(),
                added: at.preset.filters.added_mods.iter().filter(|m| !m.disabled).cloned().collect(),
            };
            for f in at.stats().iter_mut().filter(|f| is_plain(f)) { f.head_mut().disabled = true }
            for (id, _) in &s.mods { self.set_state(at, *id, State::Any) }
            for m in &mut at.preset.filters.added_mods { m.disabled = true }
            self.cleared = Some(s);
        } else if let Some(s) = self.cleared.take() {
            // Only rows still on show: another preset has its own.
            if s.preset != at.preset.id { return }
            for f in at.stats().iter_mut().map(|f| f.head_mut()).filter(|f| s.on.contains(&f.id)) { f.disabled = false }
            for (id, state) in s.mods { self.set_state(at, id, state) }
            for m in &mut at.preset.filters.added_mods {
                if s.added.iter().any(|a| a.stat_ref == m.stat_ref && a.kind == m.kind && a.trade_id == m.trade_id) { m.disabled = false }
            }
        }
    }

    // ---------------------------------------- the facts

    /// What to draw, after a change.
    pub fn facts(&mut self, at: &At) -> Facts {
        let rows_shown = self.mod_rows(at);
        let stats = &at.preset.stats;
        let c = at.check;
        let has_props = c.props.iter().any(|(l, _)| prop(stats, l).is_some());
        let tiles: Vec<Tile> = c.props.iter().map(|&(label, value)| {
            let f = prop(stats, label);
            let on = f.is_some_and(|f| !f.disabled);
            let title = match f {
                Some(_) => tile_title(label, on),
                None if at.is_bulk() => format!("{label}: The bulk search finds maps by type only. Switch to the normal search to use this number."),
                None => label.to_owned(),
            };
            Tile { label, value: Some(value), filter: f.map(|f| f.id), on, min: f.and_then(min_of), title }
        }).collect();
        let (base_only, base_title) = self.base(at);
        let base_mods: Vec<&StatFilter> = rows(stats).filter(|f| is_line(f) && !is_identity(f)).collect();
        let summary = [
            (c.rated(Rating::Deadly), "mod your build can't run", "mods your build can't run"), (c.rated(Rating::Warn), "risky mod", "risky mods"),
            (c.rated(Rating::Good), "good mod", "good mods"), (c.unknown.len(), "mod I couldn't read", "mods I couldn't read"),
        ].into_iter().filter(|(n, ..)| *n > 0).map(|(n, one, many)| count(n, one, many)).collect::<Vec<_>>().join(" \u{b7} ");
        let groups = groups_of(&at.preset.filters);
        let added: Vec<&AddedMod> = at.preset.filters.added_mods.iter().filter(|m| !m.disabled).collect();
        let is_not = |m: &AddedMod| { let id = home(m, &groups); groups.iter().any(|g| g.id == id && g.kind == AddedGroupType::Not) };
        let added_not = added.iter().filter(|m| is_not(m)).count();
        let states = |s: State| base_mods.iter().filter(|f| state_of(f) == s).count();
        let not = states(State::Not) + added_not;
        let picked = [(states(State::Has), "has ", ""), (not, "not ", ""), (added.len() - added_not, "+", " added")]
            .into_iter().filter(|(n, ..)| *n > 0).map(|(n, a, b)| format!("{a}{n}{b}")).collect::<Vec<_>>().join(" \u{b7} ");

        Facts {
            tone: (!c.unsure()).then_some(c.verdict),
            badge: c.badge(),
            headline: if c.verdict == Verdict::Run && !c.unknown.is_empty() { "Couldn't read every mod" } else { "" },
            juice: c.juice, summary, picked,
            has_filters: has_props || !base_mods.is_empty(),
            base_only,
            base_title,
            tiles, rows: rows_shown,
        }
    }
}

pub(super) fn tile_title(label: &str, on: bool) -> String {
    format!("{label}: {}\n\n{}", raises(label), if on { "In the search. Scroll, drag or type to change it, higher than this one has too. Click to leave it out." } else { "Click to search at least this. Scroll or drag to change it." })
}
pub(super) fn base36(mut n: u64) -> String {
    let mut out = Vec::new();
    loop {
        out.push(char::from_digit((n % 36) as u32, 36).unwrap_or('0'));
        n /= 36;
        if n == 0 { return out.iter().rev().collect() }
    }
}
/// A number tile's text: "84%", or a dash for one the map hasn't got.
pub fn tile_text(t: &Tile) -> String { t.value.map_or("\u{2013}".into(), |v| format!("{}%", num(v))) }

#[cfg(test)]
mod tests {
    use super::*;
    use woke_core::parser::modifiers::ModifierType;

    fn line(ref_: &str) -> StatFilter {
        let mut f = StatFilter::new(vec!["x".into()], ref_, ref_, FilterTag::Type(ModifierType::Implicit));
        f.map_line = true;
        f
    }

    #[test]
    fn the_influence_is_what_the_map_is() {
        assert!(is_identity(&line("Area is Influenced by the Originator's Memories")));
        assert!(is_identity(&line("Map contains Baran's Citadel")));
        assert!(is_identity(&line("Map is occupied by The Purifier")));
        assert!(!is_identity(&line("Map contains a Vaal Side Area")));
    }

    #[test]
    fn a_kind_has_ten_choices_and_its_own_key() {
        let k = Kind { elder: Some(2), citadel: None, originator: true };
        assert_eq!(k.key(), "elder Originator");
        let c = k.choices();
        assert_eq!(c.len(), 10);
        assert_eq!(c[7].label, "Conqueror Originator");
        assert_eq!(Kind { elder: None, citadel: Some(4), originator: false }.choices()[6].label, "Drox");
    }

    #[test]
    fn an_id_is_written_short() {
        assert_eq!(base36(35), "z");
        assert_eq!(base36(36), "10");
    }
}
