//! The Immortal Syndicate: what each member gives in each division and what
//! that's worth, the slots you want, and what to do with whom you meet.
use crate::rows::{Price, plain_rows};
use crate::table::{Table, table};
use woke_base::num::median;
use woke_base::text::capital;

/// The divisions by their number.
pub fn divisions() -> &'static [(String, String)] { &table(false).divisions }
pub fn members() -> impl Iterator<Item = &'static str> { table(false).members.iter().map(|m| &*m.0) }
pub fn slot_key(member: &str, division: usize) -> String { format!("{member}|{division}") }

/// What one kind of reward is worth. It gives one of many, so the typical one counts.
#[derive(Clone, Debug, PartialEq)]
pub struct Worth { /** The middle price, thin markets left out. */ pub chaos: f64, pub best: String, pub most: f64, pub count: usize }
pub fn worth(reward: &str, all: &[Price]) -> Option<Worth> {
    let ember = reward.strip_prefix("Embers of ").filter(|w| { let w = w.strip_prefix("the ").unwrap_or(w); !w.is_empty() && w.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') });
    let ember = ember.map(|w| format!("Allflame Ember of {w}"));
    let any = |_: &str| true;
    // A Frayed Thread opens into a random Thread: not one itself.
    let thread = |n: &str| n.strip_suffix(" Thread").is_some_and(|w| !w.is_empty() && w != "Frayed" && !w.contains(char::is_whitespace));
    let (types, fits): (&[&str], &dyn Fn(&str) -> bool) = match reward {
        _ if ember.is_some() => (&["AllflameEmber"], &|n| Some(n) == ember.as_deref()),
        "Threads" | "Trapped chest: Threads" => (&["Thread", "Fragment"], &thread),
        "Ancient Orbs" => (&["Currency"], &|n| n == "Ancient Orb"),
        "Fossils" => (&["Fossil"], &any),
        "Essences" => (&["Essence"], &any),
        "Catalysts" => (&["Currency"], &|n| n.ends_with("Catalyst")),
        "Orb of Unmaking" => (&["Currency"], &|n| n == "Orb of Unmaking"),
        "Breach splinters" => (&["Fragment"], &|n| n.starts_with("Splinter of ")),
        "Legion splinters" => (&["Fragment"], &|n| n.starts_with("Timeless ") && n.ends_with("Splinter")),
        "Expedition currency" => (&["Artifact"], &any),
        "Map fragments" => (&["Fragment"], &any),
        _ => return None,
    };
    let rows = plain_rows(types, fits, all, 500);
    let best = rows.first()?;
    let solid: Vec<f64> = rows.iter().filter(|r| r.of.thin(false).is_none()).map(|r| r.chaos).collect();
    let chaos = median(&if solid.is_empty() { rows.iter().map(|r| r.chaos).collect() } else { solid })?;
    Some(Worth { chaos, best: best.of.name.to_string(), most: best.chaos, count: rows.len() })
}
/// What it is first and where it's from last, so a narrow row still says what you get: "Unique gloves, trapped chest".
pub fn reward_first(reward: &str) -> String {
    match reward.split_once(": ") { Some((from @ ("Trapped chest" | "Crafting bench"), what)) if !what.is_empty() => format!("{}, {}", capital(what), from.to_lowercase()), _ => reward.into() }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Slot { pub member: &'static str, pub division: usize, pub reward: String, pub worth: Option<Worth>, pub starred: bool, /** Among the top tenth by value. */ pub hot: bool }
impl Slot {
    pub fn key(&self) -> String { slot_key(self.member, self.division) }
    pub fn chaos(&self) -> Option<f64> { self.worth.as_ref().map(|w| w.chaos) }
}
/// Every slot, by member. `own`: what the player wrote over a reward.
pub fn slots(all: &[Price], stars: &[String], own: impl Fn(&str) -> Option<String>) -> Vec<Slot> {
    let t: &'static Table = table(false);
    let mut known: std::collections::HashMap<String, Option<Worth>> = Default::default();
    let mut out: Vec<Slot> = t.members.iter().flat_map(|(m, rewards)| rewards.iter().enumerate().map(|(d, r)| (&**m, d, r))).map(|(member, division, usual)| {
        let key = slot_key(member, division);
        let reward = own(&key).map(|o| woke_base::text::trim(&o).to_string()).filter(|o| !o.is_empty()).unwrap_or_else(|| usual.clone());
        let worth = known.entry(reward.clone()).or_insert_with(|| worth(&reward, all)).clone();
        Slot { member, division, worth, starred: stars.contains(&key), hot: false, reward }
    }).collect();
    let mut values: Vec<f64> = out.iter().filter_map(Slot::chaos).collect();
    values.sort_by(|a, b| b.total_cmp(a));
    if let Some(least) = values.get((values.len().div_ceil(10)).max(1) - 1) { for s in &mut out { s.hot = s.chaos().is_some_and(|c| c >= *least) } }
    out
}
fn by_value(a: &Slot, b: &Slot) -> std::cmp::Ordering { b.chaos().unwrap_or(-1.).total_cmp(&a.chaos().unwrap_or(-1.)) }
/// One division's, those you starred first.
pub fn of_division(all: &[Slot], division: usize) -> Vec<&Slot> {
    let mut l: Vec<&Slot> = all.iter().filter(|s| s.division == division).collect();
    l.sort_by(|a, b| b.starred.cmp(&a.starred).then(by_value(a, b)));
    l
}
/// For the icon's card: those you starred, or the four worth most.
pub fn top(all: &[Slot]) -> Vec<&Slot> {
    let starred = all.iter().any(|s| s.starred);
    let mut l: Vec<&Slot> = all.iter().filter(|s| if starred { s.starred } else { s.worth.is_some() }).collect();
    l.sort_by(|a, b| by_value(a, b));
    l.truncate(4);
    l
}

/// Where you want whom.
#[derive(Clone, Debug, PartialEq)]
pub struct Goal { pub member: String, pub division: usize }
/// The first star of each member.
pub fn goals(stars: &[String]) -> Vec<Goal> {
    let mut out: Vec<Goal> = vec![];
    for (member, d) in stars.iter().filter_map(|s| s.split_once('|')) {
        if let Ok(division) = d.parse() && division < divisions().len() && !member.is_empty() && !out.iter().any(|g| g.member == member) { out.push(Goal { member: member.into(), division }) }
    }
    out
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Advice { Move, Keep, Execute, Any }
/// What to do with one you meet. `at`: where each is now, as the player last set it.
pub fn advice(member: &str, goals: &[Goal], at: impl Fn(&str) -> Option<usize>) -> (Advice, String) {
    let name = |d: usize| divisions().get(d).map_or("", |d| &*d.0);
    let now = at(member);
    if let Some(g) = goals.iter().find(|g| g.member == member) {
        return if now == Some(g.division) { (Advice::Keep, "Keep: pick the option that raises their rank, otherwise Interrogate.".into()) }
            else { (Advice::Move, format!("Move: pick the option that sends them to {}, otherwise Interrogate.", name(g.division))) }
    }
    if let Some(d) = now && let Some(g) = goals.iter().find(|g| g.division == d && at(&g.member) != Some(d)) { return (Advice::Execute, format!("Execute: frees a {} slot for {}.", name(d), g.member)) }
    (Advice::Any, "Not part of a goal: Interrogate, or take whatever pays most now.".into())
}
