//! What the Alt+F card says of an item, the same for every one: whether it
//! shows, why, what it's worth and its step (item-card.ts, card-row.ts). A step
//! is set where the item is decided: its row on the Loot tab, its base's rank
//! in Gear, or else a rule of its own.
use crate::altf::{Found, Rule, Source, WEIGHTS, plain_map};
use crate::answer::{Drag, answer};
use crate::model::Filter;
use crate::names;
use crate::parts::bits::STEP_CSS;
use crate::parts::points_ruler::GEAR_CSS;
use crate::price::Rates;
use crate::score_card::{SHORT, Score};
use gpui::Rgba;
use woke_loot::cats::{Cat, Mode};
use woke_loot::Ctx;
use woke_loot::compose::Config;
use woke_loot::currency::{Currency, Eff, ItemEdit, STEP_NAMES, TYPE as STEPS};
use woke_loot::doc::Visibility;
use woke_loot::edits::{Edit, What};
use woke_loot::js;
use woke_loot::levelling;
use woke_loot::levelling_gear::{QUESTLIKE_NOTE, TYPE as LEVELLING, note_of};
use woke_loot::look::full;
use woke_loot::matcher::{Facts, eval};
use woke_loot::names2::can_name;
use woke_loot::rule_names::{LootHere, Plain, REST, chancing_why, kept_unique_why, plain_flask_why, rest_why, rule_note};
use woke_loot::style::Patch;
use woke_loot::tuning::Game;
use woke_loot::weight_settings::{BaseMode, Wk};

/// What a key of the card does.
#[derive(Debug, Clone, PartialEq)]
pub enum Act {
    /// Its row on the Loot tab at a step (0 hides), always shown, or as it was.
    Step(u8),
    Always,
    Back,
    /// Its base: at a rank, always hidden, or by its score with our rank.
    Rank(Wk),
    HideBase,
    Unrank,
    /// A rule for just this item, and none.
    Own(Visibility, Patch),
    DropOwn,
}
#[derive(Debug, Clone)]
pub struct Key { pub key: u8, pub label: String, pub title: String, pub css: Option<Rgba>, pub on: bool, pub act: Option<Act> }

#[derive(Debug, Clone)]
pub struct Says {
    pub name: String,
    pub verdict: String,
    pub visible: bool,
    pub maybe: bool,
    pub why: String,
    pub price: String,
    pub keys: Vec<Key>,
    pub hide: Key,
    pub auto: Key,
    /// How it lies on the ground; None: as the rule draws it.
    pub look: Option<Patch>,
    /// No row and no score: its area level can be set.
    pub levels: bool,
}

/// The step a Loot, Gear or levelling gear rule shows its items at.
fn step_of(r: &Rule) -> Option<u8> {
    if r.kind != STEPS && r.kind != WEIGHTS && r.kind != LEVELLING { return None }
    if r.tier == "faint" { return Some(0) }
    let head = r.tier.strip_prefix('s').filter(|t| t.len() == 1).or_else(|| r.tier.strip_prefix("flask").map(|t| t.trim_start_matches(|c: char| c.is_ascii_lowercase())))?;
    head.parse().ok().filter(|n| *n <= 5)
}
/// A gem section's own Always show or hide rule, by its comment.
pub fn gem_rule(note: &str) -> Option<(Cat, &'static str, bool)> {
    let rest = &note[note.find(": gem")? + 2..];
    let (cat, how) = rest.split_once(", ")?;
    let (cat, shows) = (Cat::parse(cat)?, how.starts_with("always"));
    if !shows && !how.starts_with("off") { return None }
    let name = match cat { Cat::Gemexc => "Exceptional gems", Cat::Gemawk => "Awakened gems", Cat::Gemtrans => "Transfigured gems", _ => names::section(cat).map_or(cat.as_str(), |s| s.name) };
    Some((cat, name, shows))
}
/// Why an item with no row shows or hides: which of the tab's own rules it is.
fn place_line(tier: &str, note: &str, f: &Facts, c: &Currency, poe2: bool) -> String {
    if tier == "mapfloor" {
        let from = match c.map_normal { Some(Mode::Always) => 1, Some(Mode::Off) => 17, _ => c.map_from };
        let (head, plain, one, special) = if poe2 { ("Waystones", "waystones", "waystone", "plain waystone hides. Special waystones") } else { ("Maps", "normal maps", "map", "normal map hides. Special maps") };
        return match if poe2 { f.waystone_tier } else { f.map_tier } {
            _ if c.map_normal == Some(Mode::Auto) => format!("{head}: {plain} show by price."),
            _ if from > 16 => format!("{head}: every {special} still show."),
            _ if from <= 1 => format!("{head}: {plain} of every tier show."),
            Some(t) => format!("{head}: {plain} show from tier {from}, so this tier {} {one} {}.", js::num(t), if t >= from as f64 { "shows" } else { "hides" }),
            None => format!("{head}: {plain} show from tier {from}. Lower ones hide."),
        };
    }
    if tier.starts_with("lg") && let Some(s) = Cat::parse(tier).and_then(names::section) { return format!("League: {} is set to Always hide.", s.name) }
    if let Some(i) = note.find(": recipe: ") { return format!("Recipes: {} shows at this step in maps (Loot › Recipes).", &note[i + 10..]) }
    if tier.starts_with("u-") { return kept_unique_why(if poe2 { Game::Poe2 } else { Game::Poe1 }, tier) }
    if let Some((_, name, shows)) = gem_rule(note) {
        return if shows { format!("Shown: {name} is set to Always show, which also shows gems poe.ninja doesn't list.") } else { format!("Hidden: {name} is set to Always hide.") };
    }
    if note.ends_with("20% quality") { return "Shown at Small by the 20% quality floor: a Gemcutter's Prism at the vendor.".into() }
    "The Loot tab writes this rule; open it to see its items.".into()
}
/// "Your price safety net shows it: worth 20c or more."
fn net_price(cfg: &Config, rates: Rates) -> String {
    if !rates.poe2 { return format!("{}c", js::num(cfg.safety_net.min_chaos)) }
    rates.text(0.1 * rates.divine.unwrap_or(20.), None)
}
/// Changes of yours to the whole rule, from an older version: whether there
/// are any, and whether one shows or hides it.
fn older(edits: &[Edit], r: &Rule) -> (bool, bool) {
    let mut out = (false, false);
    for e in edits.iter().filter(|e| e.rule == r.kind) {
        let (tier, switch) = match &e.what {
            What::Group { .. } => (None, true),
            What::Visibility { tier, .. } => (Some(tier), true),
            What::Style { tier, .. } | What::Stack { tier, .. } | What::Number { tier, .. } => (Some(tier), false),
            What::Move { .. } | What::Item { .. } => continue,
        };
        if tier.is_none_or(|t| *t == r.tier) { out = (true, out.1 || switch) }
    }
    out
}
pub fn own_edit<'a>(edits: &'a [Edit], x: &Found) -> Option<&'a Edit> {
    let id = x.rule.as_ref().filter(|r| r.own())?.edit_id?;
    edits.iter().find(|e| e.id == id && matches!(e.what, What::Item { .. }))
}
/// The look a step gives an item with a rule of its own.
fn step_look(n: u8, c: &Currency) -> Patch { full(n, Cat::Other, c, None, None, false) }

/// What the card reads of a filter.
pub struct View<'a> { pub cx: Ctx<'a>, pub eff: Eff<'a>, pub cfg: &'a Config, pub rates: Rates }
impl<'a> View<'a> { pub fn of(f: &'a Filter) -> Option<View<'a>> { Some(View { cx: f.ctx()?, eff: f.eff()?, cfg: &f.cfg, rates: f.rates() }) } }

pub fn says(f: &View, facts: &Facts, x: &Found, score: Option<&Score>) -> Says {
    let (cx, eff, c, poe2, rates) = (&f.cx, &f.eff, &f.cfg.presets.currency, f.cx.poe2(), f.rates);
    let game = if poe2 { Game::Poe2 } else { Game::Poe1 };
    let name = facts.base_type.as_ref().unwrap_or(&facts.name).to_string();
    let net = x.source == Source::Net;
    let rule = x.rule.as_ref();
    let by_loot = !net && x.priced;
    let row = x.row.as_ref();
    let on_row = row.filter(|_| by_loot);
    let stack = facts.stack_size.unwrap_or(1.).max(1.);
    let loot = on_row.map(|r| answer(eff, &rates, r, stack, Drag::default()));

    let score = score.filter(|_| !net && x.scored());
    let w = &f.cfg.presets.weights;
    let mode_of = |b: &str| w.bases.iter().find(|m| m.0 == b).map(|m| m.1);
    // Always show / Always hide is for a rare's base; a flask has its rank only.
    // Never on Base ranks hides its white and magic ones too.
    let base = score.and_then(|s| s.base.as_ref()).filter(|b| !score.is_some_and(|s| s.flask) && (facts.rarity.as_deref() == Some("Rare") || mode_of(b) == Some(BaseMode::Never)));
    let base_mode = base.and_then(|b| mode_of(b)).map(|m| if m == BaseMode::Never { BaseMode::Off } else { m });
    let own_rank = score.and_then(|s| s.base.as_ref()).is_some_and(|b| w.ranks.iter().any(|r| r.0 == *b));

    let is_own = rule.is_some_and(Rule::own);
    let own = own_edit(&f.cfg.edits, x);
    let named = facts.base_type.as_ref().is_some_and(|b| can_name(cx, b, f.cfg.presets.currency.on));
    let can_own = !by_loot && score.is_none() && named && if is_own { own.is_some() } else { rule.is_some_and(|r| !r.kind.is_empty() && !r.tier.is_empty()) };

    // What it does now is always the matched rule's doing. What the settings say
    // only gives the reason, while it comes to the same.
    let visible = !x.hidden;
    let said = if let Some(a) = &loot { a.shown }
        else if let Some(s) = score { match base_mode { Some(BaseMode::Off) => 0, Some(BaseMode::Always) => s.step.max(1), _ => s.step } }
        else if let Some(What::Item { visibility: Visibility::Show, patch, .. }) = own.map(|e| &e.what) {
            (1..=5).find(|n| { let s = step_look(*n, c); patch.font_size == s.font_size && patch.text == s.text && patch.background == s.background && patch.border == s.border }).unwrap_or(0)
        } else { 0 };
    let by_levelling = !net && rule.is_some_and(|r| r.kind == LEVELLING);
    let step = if visible { rule.filter(|r| !net || r.kind != LEVELLING).and_then(step_of).unwrap_or(said) } else { 0 };
    let agrees = step == said && visible == (said != 0 || loot.as_ref().is_some_and(|a| a.verdict == "Faint"));
    let (changed, switched) = rule.map_or((false, false), |r| older(&f.cfg.edits, r));
    // A showing rule above might catch it first: never claim "Hidden" then.
    let maybe = x.maybe_shown;
    let verdict = match &loot {
        _ if maybe => "Probably shows".into(),
        Some(a) if agrees => a.verdict.clone(),
        _ if !visible => "Hidden".into(),
        _ if step == 0 || loot.is_none() && score.is_none() && !by_levelling => "Shows".into(),
        _ => format!("Shows · {}", if score.is_some() { SHORT[step.min(4) as usize] } else { STEP_NAMES[step as usize] }),
    };

    let why = rule.map_or("No rule matches, so it drops with the game's default look.".to_string(), |r| {
        let place = r.place.as_str();
        // A rule that isn't the Loot or Gear settings' own answer: what it's for.
        let rule_why = |r: &Rule| {
            // Its look or limits aren't what the filter wrote.
            if changed { return format!("An older change of yours is on this rule ({place}). See it in the editor, on History.") }
            let note = rule_note(&r.note);
            match r.kind.as_str() {
                REST => {
                    let runs = !c.on || !levelling::gate_conds(cx, c).iter().any(|g| eval(game, g, facts) == Some(false));
                    let loot = if !c.on { LootHere::Off } else if runs { LootHere::On } else { LootHere::Later };
                    if let Some(why) = rest_why(game, &r.tier, &r.conds, Plain { visible, loot, gear: w.on, newest_flasks: x.newest_flasks, in_maps: facts.area_level.is_some_and(|a| a >= if poe2 { 65. } else { 68. }) }) { return why }
                }
                "woke->preset" if !note.is_empty() => return format!("Preset: {note}."),
                "woke->build" if !note.is_empty() => return format!("Your build: {note}."),
                "woke->rule" if !note.is_empty() => return format!("Your rule: {note}."),
                STEPS if r.tier.starts_with("u-") => return kept_unique_why(game, &r.tier),
                "woke->chancing" => return chancing_why(&r.note, facts.base_type.as_ref().is_some_and(|b| f.cfg.presets.chancing.extra.contains(b))),
                WEIGHTS if [": always hide: these bases", ": never: these bases"].iter().any(|e| r.note.ends_with(e)) => return format!("{name}: Always hide."),
                WEIGHTS => return plain_flask_why(&r.note).unwrap_or_else(|| {
                    let who = if score.is_some() || visible { "A rule of Gear's" } else { "Gear has no score for it, so its rule for the rest" };
                    let does = if !visible { "hides it".into() } else if step > 0 { format!("shows it at {}", SHORT[step.min(4) as usize]) } else { "shows it faint".to_string() };
                    format!("{who} {does}.")
                }),
                _ => {}
            }
            format!("Rule: {place}.")
        };
        // When the settings say something else or nothing.
        let other = || {
            let always = r.note.split_once("always: ").map(|a| a.1).filter(|a| visible && !a.is_empty()).zip(score);
            if let Some((why, s)) = always && !changed { return format!("Always shows: {why}. {}.", s.words()) }
            if switched { return format!("An older change of yours {} this whole rule ({place}). Drop it in the editor, on History.", if visible { "shows" } else { "hides" }) }
            if r.note.contains(": levelling: ") { return format!("The levelling rules show it at {} below maps.", STEP_NAMES[step as usize]) }
            // The game knows a transfigured gem only by its base gem.
            if loot.is_some() && facts.transfigured == Some(true) { return format!("The filter can't tell the versions of {} apart, so the loudest one's step decides.", facts.base().map_or("a transfigured gem", |b| b.as_str())) }
            if r.note.contains(": recipe: ") { place_line(&r.tier, &r.note, facts, c, poe2) } else { rule_why(r) }
        };
        if net {
            let says = format!("Your price safety net shows it: worth {} or more.", net_price(f.cfg, rates));
            return x.without.map_or(says.clone(), |hides| format!("{says} Without it: {place}, {}.", if hides { "hidden" } else { "shown" }));
        }
        if if loot.is_some() || score.is_some() { !agrees } else { switched } { return other() }
        if let Some(a) = &loot { return format!("{}Set by {}.", if a.why.is_empty() { String::new() } else { format!("{}. ", a.why) }, a.decides) }
        if by_loot { return place_line(if plain_map(r) { "mapfloor" } else { &r.tier }, &r.note, facts, c, poe2) }
        if let Some(s) = score {
            let base = s.base.as_deref().unwrap_or_default();
            let own = match base_mode { Some(BaseMode::Off) => format!("{base}: Always hide. "), Some(BaseMode::Always) if s.step == 0 => format!("{base}: Always show. "), _ => s.pinned.map_or(String::new(), |p| format!("Always shows: {p}. ")) };
            return format!("{own}{}.", s.words());
        }
        if by_levelling {
            let note = note_of(&r.note);
            return if note == QUESTLIKE_NOTE { format!("Always shows: {note}.") } else { format!("The levelling rules {} it: {note}.", if visible { "show" } else { "hide" }) }
        }
        if is_own { return if visible { "Your own rule for this item." } else { "Your own rule hides it." }.into() }
        rule_why(r)
    });

    // What it's worth: the price the filter uses. Gear has none: it's scored.
    let price = match row.map(|r| (r, loot.clone().unwrap_or_else(|| answer(eff, &rates, r, stack, Drag::default())))) {
        _ if score.is_some() => "No price: scored by its base and mods".into(),
        Some((r, a)) if a.fixed.is_none() && (!r.none || a.edit.price.is_some()) => {
            let n = r.pool.as_ref().map_or(0, |p| p.uniques.iter().filter(|u| u.counted).count());
            let from = if a.edit.price.is_some() { "yours".into() } else if n > 0 { format!("average of {n} unique{}", if n == 1 { "" } else { "s" }) } else if r.why.is_some() { "base price".into() } else if r.est { "a guess".into() } else { "poe.ninja".to_string() };
            let (each, pile) = (rates.text(a.base, Some(&r.name)), stack.min(r.full).max(1.));
            if pile > 1. { format!("~{each} each, {} of them ({from})", js::num(pile)) } else { format!("~{each} ({from})") }
        }
        _ => "No price".into(),
    };

    // ---- its step ----
    let reason = if by_loot { "It has no row of its own on the Loot tab: Go to rule opens the rule" }
        else if score.is_some() { "Its mods decide it, not its base: Go to rule opens Gear" }
        else if named { "No rule to change for this item" } else { "The filter can't name this item, so it can't have a rule of its own" };
    let keys: Vec<Key> = if let Some(a) = loot.as_ref().filter(|a| a.normal_map) {
        vec![Key { key: 1, label: "Show".into(), title: "A map keeps the look of its tier; this shows it".into(), css: None, on: a.says == Mode::Always, act: Some(Act::Always) }]
    } else if let Some(s) = score {
        (1..=4u8).map(|n| {
            let (to, at, short) = (s.rank_for(n), step == n, SHORT[n as usize]);
            let title = match (&s.base, to) {
                (None, _) => reason.into(), _ if at => format!("{name} lands on {short}"),
                (Some(b), Some(r)) => format!("{b}: {}, for every one of it", r.label), _ => format!("No rank of its base brings it to {short}"),
            };
            Key { key: n, label: short.into(), title, css: Some(GEAR_CSS[n as usize]), on: at, act: to.map(|r| Act::Rank(r.rank)) }
        }).collect()
    } else {
        (1..=5u8).map(|n| {
            let named = STEP_NAMES[n as usize];
            let (title, act) = match on_row {
                Some(r) => (format!("{}: always {named}, whatever the price", r.name), Some(Act::Step(n))),
                None if can_own => (format!("A rule of its own: {name} always shows, looking {named}"), Some(Act::Own(Visibility::Show, step_look(n, c)))),
                None => (reason.into(), None),
            };
            Key { key: n, label: named.into(), title, css: Some(STEP_CSS[n as usize]), on: step == n, act }
        }).collect()
    };
    let hide = Key {
        key: 0, label: "Hide".into(), css: None,
        on: match (&loot, base) { (Some(a), _) => a.says == Mode::Off, (_, Some(_)) => base_mode == Some(BaseMode::Off), _ => is_own && !visible },
        title: if let Some(b) = base { format!("Always hide every rare {b}") } else if on_row.is_some() || can_own { format!("Always hide {name}") }
            else if score.is_some_and(|s| s.flask) { "A flask has no Always hide: Don't care, in Gear, is the lowest".into() } else { reason.into() },
        act: if on_row.is_some() { Some(Act::Step(0)) } else if base.is_some() { Some(Act::HideBase) } else { can_own.then(|| Act::Own(Visibility::Hide, Patch::default())) },
    };
    // Takes back what the item itself was set to: its price, score or the rule
    // below decides again.
    let auto = {
        let (label, set, act) = match (&loot, score) {
            (Some(a), _) => (if a.normal_map { "By tier" } else if a.mode == Mode::Auto { "By price" } else { "As its section" }, a.edit.step.is_some() || a.edit.supply == Some(1.) || a.edit.priced, Act::Back),
            (_, Some(_)) => ("By score", base_mode.is_some() || own_rank, Act::Unrank),
            _ => ("Filter decides", is_own, Act::DropOwn),
        };
        let low = label.to_lowercase();
        Key { key: 9, label: label.into(), title: if set { format!("Back to {low}") } else { format!("Nothing set for this item: {low}") }, css: None, on: !set, act: set.then_some(act) }
    };
    let look = loot.as_ref().zip(on_row).filter(|_| agrees && !changed).map(|(a, r)| full(a.shown.max(1), r.cat, c, r.conds.as_deref(), Some(&r.name), a.shown == 0));
    Says { name, verdict, visible, maybe, why, price, keys, hide, auto, look, levels: on_row.is_none() && score.is_none() }
}

/// The row's own edit after a key of the card.
pub fn stepped(e: &ItemEdit, act: &Act) -> ItemEdit {
    let e = ItemEdit { step: None, supply: None, priced: false, ..e.clone() };
    match act { Act::Step(n) => ItemEdit { step: Some(*n), ..e }, Act::Always => ItemEdit { supply: Some(1.), ..e }, _ => e }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rules_name_their_step() {
        let r = |kind: &str, tier: &str| Rule { kind: kind.into(), tier: tier.into(), class: None, line: 1, added: true, edit_id: None, visibility: Visibility::Show, note: Default::default(), conds: vec![], look: Patch::default(), signature: Default::default(), place: String::new() };
        assert_eq!((step_of(&r(STEPS, "s4")), step_of(&r(STEPS, "faint")), step_of(&r(WEIGHTS, "flasktinc2"))), (Some(4), Some(0), Some(2)));
        assert_eq!((step_of(&r(STEPS, "u-t1")), step_of(&r("woke->rest", "s4")), step_of(&r(WEIGHTS, "s9"))), (None, None, None));
    }
    #[test]
    fn a_levelling_rules_reason() {
        assert_eq!(note_of("$type->woke->levelling $tier->s3 woke: levelling, decent: 4-links"), "4-links");
        assert_eq!(note_of("woke: orbs"), "levelling gear");
        assert_eq!(note_of(&woke_loot::levelling_gear::questlike().comment), QUESTLIKE_NOTE);
    }
    #[test]
    fn a_gem_sections_rule() {
        let (cat, name, shows) = gem_rule("$type->x $tier->s1 woke: currency weights, small: gemexc, always show").unwrap();
        assert_eq!((cat, name, shows), (Cat::Gemexc, "Exceptional gems", true));
        assert!(gem_rule("woke: currency weights, small: gemexc, 2+").is_none() && gem_rule("woke: orbs").is_none());
    }
    #[test]
    fn a_step_takes_the_rest_off() {
        let e = ItemEdit { price: Some(3.), supply: Some(1.), ..Default::default() };
        assert_eq!(stepped(&e, &Act::Step(4)), ItemEdit { price: Some(3.), step: Some(4), ..Default::default() });
        assert_eq!(stepped(&e, &Act::Back), ItemEdit { price: Some(3.), ..Default::default() });
        assert_eq!(stepped(&ItemEdit { step: Some(2), ..Default::default() }, &Act::Always), ItemEdit { supply: Some(1.), ..Default::default() });
    }
}
