//! What your profile adds to the guide's ticks, the count and the next ones the
//! icon shows, and which league a count is of (challenges/widget.ts).
use crate::pages::{Reached, Told};
use serde_json::{Value, json};
use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq)]
pub struct Row { pub n: i64, pub name: String, pub anchor: String, pub done: bool, pub have: Option<i64>, pub need: Option<i64> }
impl Row {
    pub fn part(&self) -> Option<f64> { part(self.done, self.have, self.need) }
    pub fn found(&self, typed: &str) -> bool {
        let q = woke_base::text::trim(typed).to_lowercase();
        q.is_empty() || format!("{} {}", self.n, self.name).to_lowercase().contains(&q)
    }
}
/// How full the bar of one is that has parts, some of them done.
pub fn part(done: bool, have: Option<i64>, need: Option<i64>) -> Option<f64> {
    let (have, need) = (have.filter(|h| *h > 0)?, need.filter(|n| *n != 0)?);
    (!done).then(|| (have as f64 / need as f64).min(1.))
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Merged { pub rows: Vec<Row>, /** Finished in the game and not ticked in the guide. */ pub to_tick: Vec<i64>, pub matched: usize }
/// Spelling differences in punctuation and case don't count.
fn key(name: &str) -> String { name.to_lowercase().chars().filter(|c| c.is_ascii_lowercase() || c.is_ascii_digit()).collect() }
/// Only ever adds ticks: one you made that the game disagrees with stays. A row
/// shows the guide's own state, so one you took away after shows too.
pub fn merge(guide: &[Told], profile: Option<&[Reached]>) -> Merged {
    let by_name: HashMap<String, &Reached> = profile.unwrap_or_default().iter().map(|p| (key(&p.name), p)).collect();
    let mut out = Merged::default();
    for g in guide {
        let p = by_name.get(&key(&g.name));
        out.matched += usize::from(p.is_some());
        if p.is_some_and(|p| p.done) && !g.done { out.to_tick.push(g.n) }
        out.rows.push(Row { n: g.n, name: g.name.clone(), anchor: g.anchor.clone(), done: g.done, have: p.and_then(|p| p.have), need: p.and_then(|p| p.need) });
    }
    out
}
/// What is kept for the icon's card: the count and the next three.
pub fn summary(rows: &[Row]) -> Value {
    let open: Vec<&Row> = rows.iter().filter(|r| !r.done).collect();
    let next: Vec<Value> = open.iter().take(3).map(|r| match r.have.zip(r.need) {
        Some((have, need)) => json!({ "n": r.n, "name": r.name, "have": have, "need": need }),
        None => json!({ "n": r.n, "name": r.name }),
    }).collect();
    json!({ "done": rows.len() - open.len(), "total": rows.len(), "next": next })
}

/// Rewards come at set counts. The guide doesn't list them, so these are the usual
/// ones of a league with 40, scaled for another total.
pub fn rewards(total: usize) -> Vec<usize> {
    let mut at: Vec<usize> = [12, 24, 36].iter().map(|n| (n * total * 2 + 40) / 80).filter(|n| *n > 0 && *n <= total).collect();
    at.dedup();
    at
}
pub fn reward_tip(at: usize, done: usize) -> String { if done >= at { format!("Reward at {at}: reached") } else { format!("Reward at {at}: {} to go", at - done) } }

/// The league whose challenges these are: Hardcore, SSF and Ruthless share theirs.
/// None for Standard and private leagues, which don't say.
pub fn league(id: &str) -> Option<&str> {
    let low = id.to_ascii_lowercase();
    let private = low.split("(pl").skip(1).any(|r| { let n = r.bytes().take_while(u8::is_ascii_digit).count(); n > 0 && r[n..].starts_with(')') });
    if private || matches!(low.as_str(), "" | "standard" | "hardcore" | "ssf standard" | "ssf hardcore" | "ruthless") { return None }
    let mut own = id;
    while let Some(p) = ["hardcore ", "hc ", "ssf ", "ruthless "].iter().find(|p| own.get(..p.len()).is_some_and(|s| s.eq_ignore_ascii_case(p))) { own = &own[p.len()..] }
    Some(woke_base::text::trim(own)).filter(|s| !s.is_empty())
}
/// A count read in one league still counts in the other. One that doesn't say never makes it old.
pub fn is_of(was: &str, now: &str) -> bool { league(was).zip(league(now)).is_none_or(|(a, b)| a == b) }
