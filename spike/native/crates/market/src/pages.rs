//! What the tools here ask for: poe.ninja's page of a category
//! (woke_net::prices::overview), and the last prices the app saved.
use crate::moves::Snapshot;
use serde_json::{Value, json};
use woke_feature::{Asked, Cx, Feature, Lane};
use woke_net::prices::list::List;
use woke_net::prices::overview::{OP, Of};

#[derive(Clone, Debug, PartialEq)]
pub enum Reply { Page(Value), /** It has no such category in this league. */ Nothing, /** It asked to slow down: so many ms. */ Wait(f64), Failed(String) }
impl Reply {
    fn read(said: Asked) -> Reply {
        let v = match said.and_then(|t| serde_json::from_str::<Value>(&t).map_err(|e| e.to_string())) { Ok(v) => v, Err(e) => return Reply::Failed(e) };
        match v { v if v["none"] == true => Reply::Nothing, v if v["wait"].is_number() => Reply::Wait(v["wait"].as_f64().unwrap_or(0.)), Value::Object(mut o) => o.remove("page").map_or(Reply::Failed("no page".into()), Reply::Page), _ => Reply::Failed("no page".into()) }
    }
}
pub fn ask<F: Feature>(cx: &mut Cx<F>, of: Of, league: &str, kind: &str, then: impl FnOnce(Reply, &mut F, &mut Cx<F>) + Send + 'static) {
    let of = if of == Of::Exchange { "exchange" } else { "stash" };
    cx.ask_later(Lane::Aside, OP, json!({ "of": of, "league": league, "type": kind }), move |said, me, cx| then(Reply::read(said), me, cx));
}
/// The newest of "market-latest", with when it was saved.
pub fn last_saved(text: &str, poe2: bool) -> Option<(f64, List)> {
    let s = serde_json::from_str::<Vec<Snapshot>>(text).ok()?.into_iter().next()?;
    // Before December 2026 some rows were saved twice.
    let mut seen = std::collections::HashSet::new();
    Some((s.ts, List::new(s.items.into_iter().filter(|i| seen.insert((i.kind.clone(), i.name.clone(), i.variant.clone()))).collect(), poe2)))
}
/// "Foulborn Kaom's Heart" is counted with its unique; the orbs that make them are their own.
pub fn plain_unique(name: &str) -> &str {
    const ORBS: [&str; 3] = ["Exalted Orb", "Orb of Augmentation", "Regal Orb"];
    name.strip_prefix("Foulborn ").filter(|n| !ORBS.contains(n)).unwrap_or(name)
}
/// A row of a unique with five or six links, or a relic: other copies, at their own prices.
pub fn special_copy(row: &Value) -> bool { row["detailsId"].as_str().is_some_and(|id| ["-5l", "-6l", "-relic"].iter().any(|e| id.ends_with(e))) }
