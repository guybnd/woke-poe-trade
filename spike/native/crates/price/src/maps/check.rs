//! Map mods' verdict on a map: its mods with their ratings, its numbers and
//! the juice score (TypeScript's check.ts, rules.ts and data.ts).
use super::settings::{MapMods, Mode, Rating, Ratings, Weights};
use super::{num, rounded};
use crate::filters::round::round_roll;
use regex::Regex;
use std::collections::{HashMap, HashSet};
use std::sync::{LazyLock, OnceLock};
use woke_core::data::{Decimals, FromAreaMods, Stat, StatMatcher};
use woke_core::parser::item::{ItemRarity, ParsedItem};
use woke_core::parser::meta::ItemCategory;
use woke_core::parser::modifiers::{ModifierType, StatCalculated, TotalMode, stat_sources_total, translate_stat_with_roll};
use woke_core::{GameData, js};

/// The worst rating a map has, as the badge's word.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict { Skip, Careful, Run }
impl Verdict {
    pub fn label(self) -> &'static str {
        match self { Self::Skip => "Dangerous", Self::Careful => "Risky", Self::Run => "Safe" }
    }
    pub fn of(ratings: impl IntoIterator<Item = Rating>) -> Verdict {
        match ratings.into_iter().min() {
            Some(Rating::Deadly) => Self::Skip,
            Some(Rating::Warn) => Self::Careful,
            _ => Self::Run,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct CheckedMod {
    pub matcher: String,
    /// With the roll filled in.
    pub text: String,
    pub rating: Rating,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MapCheck {
    pub mode: Mode,
    pub verdict: Verdict,
    /// The worst rated first.
    pub mods: Vec<CheckedMod>,
    /// `None` on heist items: nothing on them feeds the score.
    pub juice: Option<f64>,
    pub props: Vec<(&'static str, f64)>,
    pub unknown: Vec<String>,
    pub unidentified: bool,
}
impl MapCheck {
    pub fn rated(&self, r: Rating) -> usize { self.mods.iter().filter(|m| m.rating == r).count() }
    /// Safe can't be trusted when a mod couldn't be read; hidden mods say nothing.
    pub fn unsure(&self) -> bool {
        self.unidentified || (self.verdict == Verdict::Run && !self.unknown.is_empty())
    }
    pub fn badge(&self) -> &'static str { if self.unsure() { "?" } else { self.verdict.label() } }
}

fn is_heist(item: &ParsedItem) -> bool {
    matches!(item.category, Some(ItemCategory::HeistContract | ItemCategory::HeistBlueprint))
}
pub fn is_map_like(item: &ParsedItem) -> bool {
    (item.category == Some(ItemCategory::Map) && item.rarity != Some(ItemRarity::Unique))
        || matches!(item.category, Some(ItemCategory::Invitation | ItemCategory::Chart))
        || is_heist(item)
        || item.info.ref_name == "Expedition Logbook"
}
pub fn mode_of(item: &ParsedItem) -> Mode {
    if is_heist(item) { Mode::Heist } else if item.category == Some(ItemCategory::Chart) { Mode::Charts } else { Mode::Maps }
}

/// The wording a mod is rated by, and its roll.
pub fn prepare(calc: &StatCalculated) -> (String, Option<f64>) {
    let roll = stat_sources_total(&calc.sources, TotalMode::Sum);
    let translated = translate_stat_with_roll(calc, roll.as_ref());
    let first = || calc.sources.first().map(|s| s.stat.translation.string.clone());
    let own = if roll.is_some() { None } else { first() };
    let dp = translated.as_ref().and_then(|t| t.dp).unwrap_or(false);
    let value = roll.map(|r| round_roll(r.value, Decimals::Flag(dp)));
    let value = if translated.as_ref().is_some_and(|t| t.negate) { value.map(|v| -v) } else { value };
    (own.or(translated.map(|t| t.string)).or_else(first).unwrap_or_else(|| calc.stat.ref_.clone()), value)
}
/// The first number of a wording, filled in.
pub fn fill_roll(matcher: &str, roll: Option<f64>) -> String {
    match roll { Some(r) => matcher.replacen('#', &num(r), 1), None => matcher.to_owned() }
}

/// A wording with its numbers, "a" / "an" and plural endings out: the same for
/// "Areas contain a Mirror" and "Area contains a Mirror", not for "faster" and "slower".
fn canon(text: &str) -> String {
    static NUMBER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[+-]?\([0-9.]+-[0-9.]+\)%?|[+-]?[0-9.#]+%?").unwrap());
    static ARTICLE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\b(an|a)\b").unwrap());
    let text = text.to_lowercase();
    let text = NUMBER.replace_all(&text, "#");
    let text = ARTICLE.replace_all(&text, "#");
    let words: Vec<&str> = text.split_whitespace().map(|w| w.strip_suffix("es").or_else(|| w.strip_suffix('s')).unwrap_or(w)).collect();
    words.join(" ")
}
/// The wordings that say the same as `own`, never the opposite.
pub fn same_sense(matchers: &[StatMatcher], own: &str) -> Vec<String> {
    let Some(mine) = matchers.iter().find(|m| m.string == own) else { return vec![] };
    let negate = |m: &StatMatcher| m.negate.unwrap_or(false);
    let c = canon(own);
    matchers.iter().filter(|m| m.string == own || (negate(m) == negate(mine) && canon(&m.string) == c)).map(|m| m.string.clone()).collect()
}
pub fn area_stat(data: &GameData, matcher: &str) -> Option<Stat> {
    let stats = data.stat_or_group_by_match(matcher)?.into_stats();
    let mut stats: Vec<Stat> = stats.into_iter().filter(|s| s.matchers.iter().any(|m| m.string == matcher)).collect();
    let at = stats.iter().position(|s| tagged(s).is_some()).unwrap_or(0);
    (at < stats.len()).then(|| stats.swap_remove(at))
}
/// A mod over several lines: ratings may name a line alone.
fn line_wordings(data: &GameData, matcher: &str) -> Vec<String> {
    if !matcher.contains('\n') { return vec![] }
    matcher.split('\n').flat_map(|line| {
        let same = area_stat(data, line).map(|s| same_sense(&s.matchers, line)).unwrap_or_default();
        if same.is_empty() { vec![line.to_owned()] } else { same }
    }).collect()
}
/// The wordings whose rating counts for a mod.
pub fn wordings(data: &GameData, matchers: &[StatMatcher], own: &str) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut all = same_sense(matchers, own);
    all.extend(line_wordings(data, own));
    all.retain(|w| seen.insert(w.clone()));
    all
}
/// Its own rating, else the worst one on another of its wordings.
pub fn rating_of(ratings: &Ratings, matcher: &str, wordings: &[String]) -> Rating {
    ratings.get(matcher).or_else(|| wordings.iter().filter_map(|w| ratings.get(w)).min()).unwrap_or_default()
}

pub fn tagged(s: &Stat) -> Option<&str> {
    match s.from_area_mods.as_ref()? {
        FromAreaMods::Flag(on) => on.then_some("yes"),
        FromAreaMods::Kind(k) => Some(k.as_str()).filter(|k| !k.is_empty()),
    }
}
/// A Heist mod's row in Map mods by each of its wordings: opposite wordings share one rating.
pub fn heist_rows(data: &GameData) -> &'static HashMap<String, String> {
    static ROWS: OnceLock<HashMap<String, String>> = OnceLock::new();
    ROWS.get_or_init(|| {
        const GONE: [&str; 2] = ["+#% Chance to contain a Vaal Side Area", "Map has a Vaal Side Area"];
        let stats: Vec<Stat> = data.stats("AreaMods", &[]).collect();
        let maps: HashSet<&str> = stats.iter()
            .filter(|s| tagged(s).is_some_and(|k| k != "heist_exclusive") && !GONE.contains(&s.ref_.as_str()))
            .flat_map(|s| &s.matchers).map(|m| m.string.as_str()).collect();
        let mut out = HashMap::new();
        for stat in stats.iter().filter(|s| tagged(s) == Some("heist_exclusive")) {
            let own: Vec<&StatMatcher> = stat.matchers.iter().filter(|m| !maps.contains(m.string.as_str())).collect();
            let Some(row) = own.iter().find(|m| m.negate != Some(true)).or(own.first()) else { continue };
            for m in &own { out.insert(m.string.clone(), row.string.clone()); }
        }
        out
    })
}
/// The key a rating of this mod is saved under.
pub fn rating_key(data: &GameData, mode: Mode, matcher: &str) -> String {
    match mode {
        Mode::Heist => heist_rows(data).get(matcher).cloned().unwrap_or_else(|| matcher.to_owned()),
        _ => matcher.to_owned(),
    }
}
/// Rates a mod, with every wording of its stat that was rated: each counts for it.
pub fn rate(data: &GameData, item: &ParsedItem, set: &mut MapMods, matcher: &str, rating: Rating) {
    let mode = mode_of(item);
    let key = rating_key(data, mode, matcher);
    let ratings = set.profile_mut().ratings_mut(mode);
    let mut keys = vec![key.clone()];
    if let Some(c) = item.stats_by_type.iter().find(|c| c.stat.matchers.iter().any(|m| m.string == matcher)) {
        keys.extend(c.stat.matchers.iter().map(|m| m.string.clone()).filter(|m| *m != key && ratings.get(m).is_some()));
    }
    ratings.rate(&keys.iter().map(String::as_str).collect::<Vec<_>>(), rating);
}

fn part(value: Option<f64>, of: f64) -> f64 {
    match value { Some(v) if v > 0. => (v / of).min(1.25), _ => 0. }
}
/// 0 to 100; about 85 for a juiced tier 16 map with eight mods.
fn juice(item: &ParsedItem, good: usize, w: &Weights) -> f64 {
    let weight = w.quantity + w.rarity + w.pack_size;
    let quantity = item.area_atlas_drops.or(item.area_item_quantity);
    let base = if weight > 0. {
        (w.quantity * part(quantity, 120.) + w.rarity * part(item.area_item_rarity, 70.) + w.pack_size * part(item.area_pack_size, 40.)) / weight
    } else { 0. };
    let of = |x: Option<f64>| x.unwrap_or(0.);
    let more = w.currency * of(item.map_more_currency) + w.scarabs * of(item.map_more_threads)
        + w.maps * of(item.map_more_maps) + w.div_cards * of(item.map_more_div_cards);
    let raw = 0.7 * base + 0.25 * part(Some(more), 100.) + (good as f64 * 0.03).min(0.09);
    rounded(raw * 100.).clamp(0., 100.)
}

pub fn check(data: &GameData, item: &ParsedItem, set: &MapMods) -> MapCheck {
    let mode = mode_of(item);
    let rated = |k: ModifierType| k == ModifierType::Explicit || (mode == Mode::Charts && k == ModifierType::Implicit);
    let ratings = set.profile().ratings(mode);
    let mut mods: Vec<CheckedMod> = item.stats_by_type.iter()
        .filter(|c| rated(c.kind) && c.stat.ref_ != "Voyage Modifier will be revealed once Charted")
        .map(|c| {
            let (matcher, roll) = prepare(c);
            let mut rating = rating_of(ratings, &matcher, &wordings(data, &c.stat.matchers, &matcher));
            if mode == Mode::Heist { rating = ratings.get(&rating_key(data, mode, &matcher)).unwrap_or(rating) }
            CheckedMod { text: fill_roll(&matcher, roll), matcher, rating }
        }).collect();
    mods.sort_by_key(|m| m.rating);
    let good = mods.iter().filter(|m| m.rating == Rating::Good).count();
    let props = [
        ("Drops", item.area_atlas_drops), ("Quant", item.area_item_quantity), ("Rarity", item.area_item_rarity), ("Pack", item.area_pack_size),
        ("Currency", item.map_more_currency), ("Threads", item.map_more_threads), ("Maps", item.map_more_maps), ("Div cards", item.map_more_div_cards),
    ];
    MapCheck {
        mode,
        verdict: Verdict::of(mods.iter().map(|m| m.rating)),
        juice: (mode != Mode::Heist).then(|| juice(item, good, &set.weights)),
        props: props.into_iter().filter_map(|(l, v)| Some((l, js::truthy(v)?))).collect(),
        unknown: item.unknown_modifiers.iter().filter(|m| rated(m.kind)).map(|m| m.text.clone()).collect(),
        unidentified: item.is_unidentified,
        mods,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plurals_and_articles_say_the_same_and_opposites_do_not() {
        assert_eq!(canon("Areas contain a Mirror of Delirium"), canon("Area contains a Mirror of Delirium"));
        assert_eq!(canon("Area contains # additional Packs"), canon("Area contains an additional Pack"));
        assert_ne!(canon("Buffs on Players expire #% faster"), canon("Buffs on Players expire #% slower"));
        assert_eq!(canon("+(10-20)% to X"), canon("#% to X"));
    }

    #[test]
    fn the_worst_wording_counts_after_its_own() {
        let r = Ratings::of([("a", Rating::Good), ("b", Rating::Deadly)]);
        let words = ["a".to_owned(), "b".to_owned()];
        assert_eq!(rating_of(&r, "a\nb", &words), Rating::Deadly);
        assert_eq!(rating_of(&r, "a", &words), Rating::Good);
        assert_eq!(rating_of(&r, "c", &[]), Rating::Ok);
    }

    #[test]
    fn a_roll_fills_the_first_number_only() {
        assert_eq!(fill_roll("#% of # damage", Some(12.5)), "12.5% of # damage");
        assert_eq!(Verdict::of([Rating::Good, Rating::Warn]), Verdict::Careful);
        assert_eq!(Verdict::of([]).label(), "Safe");
    }
}
