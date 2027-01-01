//! The chips over a boss's drops: where its numbers come from, and what is
//! rough, left out or missing. Only those that apply, in this order.
use crate::calc::{OWN_KILLS, RateFrom, Worth};
use crate::prefs::{Got, Kill};

/// A sign in front of it: an icon by its name, or a letter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sign { Icon(&'static str), Letter(&'static str) }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act { CheckTrade, FreeEntry }
#[derive(Clone, Debug, PartialEq)]
pub struct Note { pub key: &'static str, pub sign: Sign, pub text: String, pub warn: bool, pub tip: String, /** What a click does, with its word. */ pub act: Option<(Act, &'static str)> }

fn clip(s: &str, n: usize) -> String {
    if woke_base::text::utf16(s) <= n { return s.into() }
    format!("{}…", woke_base::text::cut(s, n - 1).trim_end())
}

pub fn notes(w: &Worth, poe2: bool, planned_runs: f64) -> Vec<Note> {
    let mut out: Vec<Note> = vec![];
    let mut add = |key, sign, text: String, warn, tip: String| out.push(Note { key, sign, text, warn, tip, act: None });
    let s = |n: usize, one: &'static str, many: &'static str| if n == 1 { one } else { many };
    if w.kills >= OWN_KILLS {
        add("rates", Sign::Icon("fas fa-user"), format!("mine · {} kills", w.kills), false, format!("Using your own drop rates from {} logged kills.", w.kills));
    } else if w.boss.fight.is_some_and(|f| !f.is_counted()) {
        add("rates", Sign::Icon("fas fa-users"), format!("no rates yet · {}/{} mine", w.kills, crate::calc::OWN_KILLS_ALONE), false, format!("{} Your own rates count after {} logged kills.", w.boss.fight.map_or(String::new(), |f| f.basis()), crate::calc::OWN_KILLS_ALONE));
    } else if let Some(src) = &w.boss.source {
        add("rates", Sign::Icon("fas fa-users"), format!("community · {}/{OWN_KILLS} mine", w.kills), false, format!("Rates: {}. Your own rates take over after {OWN_KILLS} logged kills.", src.label));
    }
    if w.estimated > 0 {
        let from = w.boss.estimate_source.as_ref().map_or("", |e| &e.label);
        add("estimate", Sign::Letter("~"), format!("{} {}", w.estimated, s(w.estimated, "estimate", "estimates")), true, format!("~ is an estimated chance ({from}). Loot and profit are rough."));
    }
    if w.excluded > 0 {
        let why = if planned_runs > 0. { format!(" (rarer than 1 in {planned_runs} runs, or switched off)") } else { String::new() };
        add("out", Sign::Icon("fas fa-ban"), format!("{} left out", w.excluded), false, format!("{} {} left out of the loot{why}.", w.excluded, s(w.excluded, "drop", "drops")));
    }
    if w.unrated > 0 {
        add("unrated", Sign::Letter("?"), format!("{} no rate", w.unrated), false, "? has no known drop rate and counts as 0. Log kills or type a rate under Rates & sources.".into());
    }
    if w.unpriced > 0 {
        add("unpriced", Sign::Icon("fas fa-tag"), format!("{} unpriced", w.unpriced), true, format!("{} {} no price yet and {} as 0.", w.unpriced, s(w.unpriced, "drop has", "drops have"), s(w.unpriced, "counts", "count")));
    }
    if !w.varies.is_empty() {
        add("varies", Sign::Icon("fas fa-gem"), format!("{} unidentified", w.varies.len()), false, format!("Unidentified {}: price depends on the hidden roll, counted as 0 until checked.", clip(&w.varies.join(", "), 70)));
    }
    if !w.entry_missing.is_empty() {
        add("entry", Sign::Icon("fas fa-puzzle-piece"), "no entry price".into(), true, format!("No price for {}. Profit is hidden.", clip(&w.entry_missing.join(", "), 70)));
    }
    for n in &mut out {
        n.act = match n.key {
            // PoE 2 has no trade look-up here: the chip only says so.
            "varies" if !poe2 => Some((Act::CheckTrade, "Check")),
            "entry" => Some((Act::FreeEntry, "Count as Free")),
            _ => None,
        }
    }
    out
}

impl RateFrom {
    pub fn sign(self) -> Sign {
        match self { RateFrom::Typed => Sign::Icon("fas fa-user"), RateFrom::Mine => Sign::Icon("fas fa-skull"), RateFrom::Counted => Sign::Icon("fas fa-users"), RateFrom::Estimate => Sign::Letter("~"), RateFrom::Nowhere => Sign::Letter("?") }
    }
    pub fn words(self) -> &'static str {
        match self {
            RateFrom::Typed => "Your rate", RateFrom::Mine => "From your logged kills", RateFrom::Counted => "Community rate",
            RateFrom::Estimate => "Estimated from the boss's pool, not measured", RateFrom::Nowhere => "No known rate: counts as 0",
        }
    }
}

/// A logged kill's drops, each name once with its count.
pub fn of_kill(kill: &Kill) -> Vec<Got> {
    let mut out: Vec<Got> = vec![];
    for d in &kill.drops {
        match out.iter_mut().find(|o| o.name == d.name) { Some(o) => o.qty += d.qty, None => out.push(d.clone()) }
    }
    out
}
