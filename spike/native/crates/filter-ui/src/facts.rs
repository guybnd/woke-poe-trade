//! What a Loot page shows, worked out once per change: each row's steps and
//! words, the sections and their counts (loot-page.ts, stack-bar.ts, CurrencyTab.vue).
use crate::edit::{State, pinned, state};
use crate::move_log::day_of;
use crate::review::{time_text, until_text};
use crate::names::{Section as Named, group_of, groups};
use crate::price::{Rates, grouped};
use std::collections::HashMap;
use woke_loot::cats::{Cat, Kind, Mode};
use woke_loot::currency::{Eff, ItemEdit, STEP_NAMES};
use woke_loot::rows::{Held, Row, mode_of};
use woke_loot::step_hold::{DOUBT_MS, HOLD_MS};
use woke_loot::steps::{Stacks, fixed_of};
use woke_loot::{Str, js};

/// Piles of these sizes get this step. `off`: a step you turned off, so they hide.
#[derive(Debug, Clone, PartialEq)]
pub struct Seg { pub step: u8, pub from: f64, pub to: f64, pub off: bool }
#[derive(Debug, Clone, PartialEq)]
pub struct Pill { pub step: u8, pub text: String }

#[derive(Debug, Clone)]
pub struct RowFacts {
    /// Its place in the built filter's rows.
    pub at: usize,
    pub name: Str,
    pub cat: Cat,
    /// The step one of it shows at; 0 hides.
    pub one: u8,
    pub shows: bool,
    pub never: bool,
    pub state: State,
    pub pinned: bool,
    pub pinnable: bool,
    /// Its section is on Hide, and nothing of its own shows it.
    pub locked: bool,
    pub edited: bool,
    pub fixed: bool,
    pub pills: Vec<Pill>,
    /// None for gold, which keeps its pills.
    pub segs: Option<Vec<(Seg, f64)>>,
    /// Words beside the bar when a rule decides, not the price.
    pub note: String,
    pub bias: Option<String>,
    pub under: &'static str,
    pub why: String,
}
/// The line above a row where one of an item stops reaching a step.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cut { pub step: u8, pub price: Option<f64> }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Whole { One(Mode), Mixed }
#[derive(Debug, Clone)]
pub struct Group {
    /// Empty: the section has no folds.
    pub name: &'static str,
    pub all: usize,
    pub shown: usize,
    pub steps: [usize; 6],
    pub whole: Whole,
    /// Places in `Page::rows`, those the search and the chips leave.
    pub rows: Vec<usize>,
    pub cuts: HashMap<usize, Cut>,
    pub names: Vec<Str>,
}
#[derive(Debug, Clone)]
pub struct Section {
    pub cat: Cat,
    pub name: &'static str,
    pub art: &'static str,
    /// The picture it wears: an item, a file or one icon.
    pub icon: &'static str,
    pub all: usize,
    pub shown: usize,
    pub edited: usize,
    pub steps: [usize; 6],
    /// The middle item by price on Normal now, and on each step.
    pub sample: Option<usize>,
    pub picks: [Option<usize>; 6],
    pub groups: Vec<Group>,
}
#[derive(Debug, Clone, Default)]
pub struct Page {
    /// Priciest first.
    pub rows: Vec<RowFacts>,
    pub sections: Vec<Section>,
    pub shown: usize,
    pub edited: usize,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Only { #[default] All, Shown, Hidden, Edited }

pub fn segs(stacks: &Stacks, off: &[u8], full: f64) -> Vec<Seg> {
    let top = full.floor().max(1.);
    let mut starts: Vec<f64> = std::iter::once(1.).chain(stacks.iter().flatten().copied().filter(|k| *k >= 1. && *k <= top)).collect();
    starts.sort_by(f64::total_cmp);
    starts.dedup();
    let mut out: Vec<Seg> = vec![];
    for (i, from) in starts.iter().enumerate() {
        let to = starts.get(i + 1).copied().unwrap_or(top + 1.) - 1.;
        let step = (1..=5u8).rev().find(|s| stacks[*s as usize - 1].is_some_and(|k| *from >= k)).unwrap_or(0);
        let hid = step > 0 && off.contains(&step);
        match out.last_mut() {
            Some(l) if l.step == step && l.off == hid => l.to = to,
            _ => out.push(Seg { step, from: *from, to, off: hid }),
        }
    }
    out
}
/// How wide each piece is, in %: by count, or by log for big stacks.
pub fn widths(segs: &[Seg]) -> Vec<f64> {
    let full = segs.last().map_or(1., |s| s.to);
    let len = |s: &Seg| if full > 200. { (s.to + 1.).ln() - s.from.ln() } else { s.to - s.from + 1. };
    let sum: f64 = segs.iter().map(len).sum();
    segs.iter().map(|s| len(s) / if sum == 0. { 1. } else { sum } * 100.).collect()
}
pub fn seg_text(s: &Seg, under: &str, why: &str) -> String {
    let range = if s.from == s.to { js::num(s.from).to_string() } else { format!("{}–{}", js::num(s.from), grouped(s.to)) };
    let name = STEP_NAMES[s.step as usize];
    if s.off { format!("{range}: {name}, which is off, so hidden") }
    else if s.step == 0 && !why.is_empty() { format!("{range}: {why}") }
    else if s.step == 0 { format!("{range}: {under} (under the min price)") }
    else { format!("{range}: {name}") }
}

fn pills(stacks: &Stacks, e: Option<&ItemEdit>, fixed: Option<u8>, section_off: bool, off: &[u8], under: &str) -> Vec<Pill> {
    let one = |step: u8, text: String| vec![Pill { step, text }];
    if stacks.iter().all(Option::is_none) {
        return one(0, if e.is_some_and(|e| e.step == Some(0)) { "Hidden, set by you".into() } else if section_off && under == "Hidden" { "Hidden, section off".into() } else { format!("{under} at any stack") });
    }
    if let Some(s) = e.and_then(|e| e.step) { return one(s, format!("{} at any stack, set by you", STEP_NAMES[s as usize])) }
    if let Some(f) = fixed { return one(f, STEP_NAMES[f as usize].into()) }
    let mut out = vec![];
    if let Some(k) = stacks[0].filter(|k| *k > 1.) {
        out.push(Pill { step: 0, text: if k == 2. { format!("{under} at 1") } else { format!("{under} 1–{}", js::num(k - 1.)) } });
    }
    for (i, k) in stacks.iter().enumerate() {
        let Some(k) = *k else { continue };
        if stacks[i + 1..].iter().flatten().next() == Some(&k) { continue }
        let from = if k == 1. { "any".to_string() } else { format!("{}+", grouped(k)) };
        let step = i as u8 + 1;
        out.push(if off.contains(&step) { Pill { step: 0, text: format!("Hidden {from} ({} off)", STEP_NAMES[i + 1]) } } else { Pill { step, text: format!("{} {from}", STEP_NAMES[i + 1]) } });
    }
    out
}

fn row(at: usize, r: &Row, eff: &Eff) -> RowFacts {
    let e = eff.c.items.get(&r.name);
    let (stacks, off) = (eff.stacks(r), eff.off_steps(r));
    let mode = eff.c.mode(r.cat);
    let edit = e.cloned().unwrap_or_default();
    let fixed = fixed_of(r, &edit, mode);
    let faint = eff.faint() && !eff.forced_hidden(r);
    let pills = pills(&stacks, e, fixed, mode == Mode::Off, &off, if faint { "Faint" } else { "Hidden" });
    let gold = r.kind == "gold";
    let first = pills.first().map_or("", |p| p.text.as_str());
    let ruled = stacks.iter().all(Option::is_none) && (first.contains("set by you") || first.contains("section off"));
    let hand = edit.step.is_some() || ruled || fixed.is_some();
    let shows = eff.steps(r).iter().any(|s| !s.2);
    let unticked = ItemEdit { step: edit.step.filter(|s| *s != 0), ..edit.clone() };
    let pin = pinned(e);
    let own_shows = edit.supply == Some(1.) || edit.step.is_some_and(|s| s != 0) || edit.min.is_some();
    let bias = edit.mult.map(|m| js::round(m * 100.)).filter(|p| *p != 100.).map(|p| format!("{}%", js::num(p)));
    RowFacts {
        at,
        name: r.name.clone(),
        cat: r.cat,
        one: eff.step_of(r, 1.),
        shows,
        never: !shows && !faint && !pin,
        state: state(e),
        pinned: pin,
        pinnable: !gold && edit.step.is_none_or(|s| s == 0) && fixed_of(r, &unticked, mode).is_none(),
        locked: mode == Mode::Off && edit.step != Some(0) && !own_shows,
        edited: e.is_some(),
        fixed: fixed.is_some(),
        segs: (!gold).then(|| { let s = segs(&stacks, &off, r.full); let w = widths(&s); s.into_iter().zip(w).collect() }),
        note: if hand { first.to_string() } else { String::new() },
        why: if ruled { first.to_string() } else { String::new() },
        under: if faint { "Faint" } else { "hidden" },
        bias,
        pills,
    }
}

fn mode_of_edit(e: Option<&ItemEdit>) -> Mode {
    match e {
        Some(e) if e.step == Some(0) => Mode::Off,
        Some(e) if e.step.is_some() || e.supply == Some(1.) => Mode::Always,
        _ => Mode::Auto,
    }
}
fn cuts(list: &[usize], rows: &[RowFacts], all: &[Row], eff: &Eff, cat: Cat) -> HashMap<usize, Cut> {
    let (starts, off) = (eff.starts(cat), eff.off_in(cat));
    let mut out = HashMap::new();
    let (mut seen, mut prev) = ([false; 6], None::<u8>);
    for i in list {
        let r = &all[rows[*i].at];
        let Some(first) = rows[*i].segs.as_ref().and_then(|s| s.first()).filter(|_| rows[*i].note.is_empty()) else { continue };
        let by_price = (1..=5u8).rev().find(|k| r.chaos >= starts[*k as usize - 1]).unwrap_or(0);
        let s = first.0.step;
        if s != by_price || r.est { continue }
        if let Some(p) = prev.filter(|p| s < *p && !seen[*p as usize]) {
            seen[p as usize] = true;
            if !off.contains(&p) { out.insert(*i, Cut { step: p, price: (cat.kind() != Kind::Uniques).then_some(starts[p as usize - 1]) }); }
        }
        prev = Some(s);
    }
    out
}
/// The middle one by price.
fn middle(mut at: Vec<usize>) -> Option<usize> {
    at.reverse();
    at.get(at.len() / 2).copied()
}

pub fn page(eff: &Eff, all: &[Row], sections: &[Named], query: &str, only: Only) -> Page {
    let wanted: Vec<Cat> = sections.iter().map(|s| s.cat).collect();
    let mut rows: Vec<RowFacts> = all.iter().enumerate().filter(|(_, r)| wanted.contains(&r.cat)).map(|(i, r)| row(i, r, eff)).collect();
    rows.sort_by(|a, b| all[b.at].chaos.total_cmp(&all[a.at].chaos).then_with(|| js::locale_cmp(&a.name, &b.name)));
    let q = query.trim().to_lowercase();
    let left = |r: &RowFacts| (q.is_empty() || r.name.to_lowercase().contains(&q)) && match only {
        Only::All => true,
        Only::Shown => r.shows,
        Only::Hidden => !r.shows,
        Only::Edited => r.edited,
    };
    let count = |list: &[usize]| { let mut n = [0; 6]; for i in list { n[rows[*i].one as usize] += 1 } n };
    let shown = |list: &[usize]| list.iter().filter(|i| rows[**i].shows).count();
    let out = sections.iter().filter_map(|s| {
        let here: Vec<usize> = (0..rows.len()).filter(|i| rows[*i].cat == s.cat).collect();
        let names: &[&str] = if groups(s.cat).is_empty() { &[""] } else { groups(s.cat) };
        let groups: Vec<Group> = names.iter().filter_map(|name| {
            let inside: Vec<usize> = here.iter().copied().filter(|i| name.is_empty() || group_of(&rows[*i].name, s.cat) == *name).collect();
            let kept: Vec<usize> = inside.iter().copied().filter(|i| left(&rows[*i])).collect();
            if kept.is_empty() { return None }
            let mut modes = inside.iter().map(|i| mode_of_edit(eff.c.items.get(&rows[*i].name)));
            let first = modes.next().unwrap_or(Mode::Auto);
            Some(Group {
                name, all: inside.len(), shown: shown(&inside), steps: count(&inside),
                whole: if modes.all(|m| m == first) { Whole::One(first) } else { Whole::Mixed },
                cuts: cuts(&kept, &rows, all, eff, s.cat),
                names: inside.iter().map(|i| rows[*i].name.clone()).collect(),
                rows: kept,
            })
        }).collect();
        if groups.is_empty() { return None }
        Some(Section {
            cat: s.cat, name: s.name, art: s.art, icon: s.icon, all: here.len(), shown: shown(&here),
            edited: here.iter().filter(|i| rows[**i].edited).count(),
            steps: count(&here),
            sample: middle(here.iter().copied().filter(|i| rows[*i].one == 2 && rows[*i].note.is_empty()).collect()),
            picks: std::array::from_fn(|s| { let at: Vec<usize> = here.iter().copied().filter(|i| rows[*i].one as usize == s).collect(); at.get(at.len() / 2).copied() }),
            groups,
        })
    }).collect();
    Page { shown: rows.iter().filter(|r| r.shows).count(), edited: rows.iter().filter(|r| r.edited).count(), sections: out, rows }
}

// ---- a row's words ----

/// What the state spot says.
pub fn state_tip(r: &RowFacts) -> String {
    if r.locked { return "This section is on Hide. Set its header to show its rows".into() }
    let now = match r.state {
        State::Hidden => "Hidden by you",
        State::Always => "Always shows: every stack, at least Small, at every Strictness",
        State::Price => "Shows in maps as its price decides",
    };
    format!("{now}. Click: {}", crate::edit::next_state(r.state, r.pinnable).words())
}
pub fn price_tip(r: &Row, fixed: bool, eff: &Eff, rates: &Rates, now: f64) -> String {
    const EDIT: &str = "Set a step or price to change it";
    let one = || rates.text(1., None);
    debug_assert!(mode_of(eff, r) as u8 <= 2);
    if fixed { format!("No price: a filter can't see which implicit or mods it has, so it shows at a set step. {EDIT}") }
    else if r.kind == "gold" { "No price: the Gold ruler steps each pile by its size".into() }
    else if r.own { "Your price".into() }
    else if r.none { if rates.poe2 { format!("No price now or last league: always shown. {EDIT}") } else { format!("No price now or last league: counts as {}. {EDIT}", one()) } }
    else if r.free { format!("No price on poe.ninja: counts as {}", one()) }
    else if let Some(why) = r.why { format!("{why}. {EDIT}") }
    else if r.est { format!("No usable price: a guess. {EDIT}") }
    else { held_title(r, rates, now).unwrap_or_else(|| "poe.ninja".into()) }
}
/// Why a held price isn't what poe.ninja says, and when it moves (heldTitle).
pub fn held_title(r: &Row, rates: &Rates, now: f64) -> Option<String> {
    if r.kind == "gold" || r.none || r.est { return None }
    Some(held_says(r.held.as_deref()?, rates, now))
}
fn held_says(h: &Held, rates: &Rates, now: f64) -> String {
    let live = rates.text(h.live, None);
    let same_day = |at: f64| day_of(at) == day_of(now);
    if h.review { return format!("Waiting for you: poe.ninja says {live} now. Apply or Keep it on the Prices tab.") }
    if let Some(at) = h.snoozed { return format!("You said ask me later: poe.ninja says {live} now. It asks again on the Prices tab {} {}.", if same_day(at) { "at" } else { "tomorrow at" }, time_text(at)) }
    if h.kept { return format!("You kept it here: poe.ninja says {live} now. A price that moves it to other steps asks again.") }
    let lead = if h.doubt { format!("Held until the price proves real: poe.ninja says {live} now, from few listings or a 10x rise.") } else { format!("Held so its step doesn't flip: poe.ninja says {live} now.") };
    let Some(since) = h.since else { return format!("{lead} It moves once the price clears the step's line by 20% (50% going down) for {}.", if h.doubt { "3 days" } else { "a day" }) };
    let when = since + if h.doubt { DOUBT_MS } else { HOLD_MS };
    let at = if same_day(when) { format!("at {}", time_text(when)) } else if h.doubt { until_text(when).replacen(' ', " at ", 1) } else { format!("tomorrow at {}", time_text(when)) };
    format!("{lead} Past the step's line since {}: it moves {at} if it stays there.", time_text(since))
}
/// The tag beside a price: "est.", "held · now 5c".
pub fn price_tag(r: &Row, fixed: bool, rates: &Rates) -> Option<String> {
    if r.kind == "gold" || fixed || r.none { return None }
    if r.est { return Some("est.".into()) }
    let h: &Held = r.held.as_deref()?;
    let word = if h.review { "waits" } else if h.kept { "kept" } else if h.snoozed.is_some() { "later" } else { "held" };
    let now = h.reference.filter(|v| h.live > 0. && *v > 0.).map(|v| format!(" · now {}", rates.text(r.chaos * h.live / v, Some(&r.name))));
    Some(format!("{word}{}", now.unwrap_or_default()))
}
pub fn count_of(n: usize, what: &str) -> String { format!("{} {what}{}", grouped(n as f64), if n == 1 { "" } else { "s" }) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_held_price_says_why() {
        let rates = Rates::default();
        let now = 1_798_000_000_000.;
        let says = |h: Held| held_says(&h, &rates, now);
        let h = Held { live: 5., ..Default::default() };
        assert_eq!(says(Held { review: true, ..h.clone() }), format!("Waiting for you: poe.ninja says {} now. Apply or Keep it on the Prices tab.", rates.text(5., None)));
        assert!(says(Held { kept: true, ..h.clone() }).starts_with("You kept it here"));
        assert!(says(h.clone()).ends_with("for a day.") && says(Held { doubt: true, ..h.clone() }).ends_with("for 3 days."));
        assert!(says(Held { snoozed: Some(now), ..h.clone() }).contains(&format!("tab at {}.", time_text(now))) && says(Held { snoozed: Some(now + HOLD_MS), ..h.clone() }).contains("tab tomorrow at"));
        assert!(says(Held { since: Some(now), ..h.clone() }).contains(&format!("since {0}: it moves tomorrow at {0} if", time_text(now))));
        assert!(says(Held { since: Some(now), doubt: true, ..h }).contains(&until_text(now + DOUBT_MS).replacen(' ', " at ", 1)));
    }
    #[test]
    fn a_stack_in_pieces() {
        let s = segs(&[Some(3.), Some(10.), None, None, None], &[], 20.);
        assert_eq!(s.iter().map(|s| (s.step, s.from, s.to)).collect::<Vec<_>>(), [(0, 1., 2.), (1, 3., 9.), (2, 10., 20.)]);
        assert_eq!(widths(&s).iter().sum::<f64>().round(), 100.);
        assert_eq!(seg_text(&s[0], "hidden", ""), "1–2: hidden (under the min price)");
        let off = segs(&[Some(1.), Some(10.), None, None, None], &[1], 20.);
        assert_eq!(seg_text(&off[0], "hidden", ""), "1–9: Small, which is off, so hidden");
        assert_eq!(segs(&[None; 5], &[], 1.), [Seg { step: 0, from: 1., to: 1., off: false }]);
    }
    #[test]
    fn words_for_stacks() {
        let p = pills(&[Some(2.), Some(10.), Some(10.), None, None], None, None, false, &[], "Hidden");
        assert_eq!(p.iter().map(|p| p.text.as_str()).collect::<Vec<_>>(), ["Hidden at 1", "Small 2+", "Decent 10+"]);
        let e = ItemEdit { step: Some(0), ..Default::default() };
        assert_eq!(pills(&[None; 5], Some(&e), None, false, &[], "Hidden")[0].text, "Hidden, set by you");
    }
}
