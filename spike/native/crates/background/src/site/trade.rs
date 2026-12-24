//! The trade site's allowance and who is using it. Told by the app of every
//! trade call it makes. Ported from main/src/woke/{trade-traffic,trade-allowance}.ts.
use super::items::jn;
use super::limit::{Rule, header, retry_after, rules};
use serde_json::{Map, Value, json};
use std::collections::VecDeque;
use std::sync::Mutex;
use woke_net::http::Headers;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TradeKind {
    Search,
    Fetch,
    Other,
}

impl TradeKind {
    /// "/api/trade2/search/poe2/Standard"; None is no trade call.
    pub fn of_path(path: &str) -> Option<TradeKind> {
        let rest = path.strip_prefix("/api/trade2/").or_else(|| path.strip_prefix("/api/trade/"))?;
        match rest.split_once('/')?.0 {
            "search" => Some(TradeKind::Search),
            "fetch" => Some(TradeKind::Fetch),
            "exchange" => Some(TradeKind::Other),
            _ => None,
        }
    }
}

/// Who made a call, for the allowance card.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tool {
    PriceCheck,
    Other,
    StashSync,
}

/// A trade call this recent still counts: fetches often follow a search.
const QUIET_MS: f64 = 8000.;
/// One that never ended stops counting.
const STUCK_MS: f64 = 60_000.;

#[derive(Default)]
struct Busy {
    last: u64,
    starts: Vec<(u64, f64)>,
    ended: Option<f64>,
}

#[derive(Default)]
pub struct Traffic(Mutex<Busy>);

impl Traffic {
    pub fn started(&self, now: f64) -> u64 {
        let mut b = self.0.lock().unwrap();
        b.last += 1;
        let token = b.last;
        b.starts.push((token, now));
        token
    }

    pub fn ended(&self, token: u64, now: f64) {
        let mut b = self.0.lock().unwrap();
        b.starts.retain(|s| s.0 != token);
        b.ended = Some(now);
    }

    /// How long until the player's own trade calls leave room. 0: now.
    pub fn busy_for(&self, now: f64) -> f64 {
        let mut b = self.0.lock().unwrap();
        b.starts.retain(|s| now - s.1 < STUCK_MS);
        if !b.starts.is_empty() {
            return QUIET_MS;
        }
        b.ended.map_or(0., |at| (at + QUIET_MS - now).max(0.))
    }
}

/// The site's longest window (3 hours) and some slack.
const KEEP_MS: f64 = 3. * 3_600_000. + 60_000.;
const MAX_CALLS: usize = 20_000;

struct Call {
    at: f64,
    fetch: bool,
    tool: Tool,
    category: Option<String>,
}

#[derive(Clone)]
struct Win {
    rule: String,
    max: f64,
    period: f64,
    penalty: f64,
    hits: f64,
}

#[derive(Clone)]
struct Stored {
    at: f64,
    policy: Option<String>,
    windows: Vec<Win>,
    blocked_until: f64,
}

#[derive(Default)]
struct Known {
    /// Of searches, of fetches.
    kinds: [Option<Stored>; 2],
    calls: VecDeque<Call>,
}

#[derive(Default)]
pub struct Allowance(Mutex<Known>);

/// Searches and fetches.
type Count = [u32; 2];
fn counts(c: Count) -> Value {
    json!({ "searches": c[0], "fetches": c[1] })
}

impl Allowance {
    /// One reply. The new state, when it says anything about the allowance.
    pub fn record(&self, kind: TradeKind, status: u16, headers: &Headers, tool: Tool, category: Option<&str>, now: f64) -> Option<Value> {
        if kind == TradeKind::Other {
            return None;
        }
        let fetch = kind == TradeKind::Fetch;
        let rules: Vec<Rule> = rules(headers).into_iter().filter(|r| !r.windows.is_empty()).collect();
        let mut k = self.0.lock().unwrap();
        k.calls.push_back(Call { at: now, fetch, tool, category: category.map(str::to_string) });
        while k.calls.len() > MAX_CALLS || k.calls.front().is_some_and(|c| now - c.at > KEEP_MS) {
            k.calls.pop_front();
        }
        if rules.is_empty() && status != 429 {
            return None;
        }
        let old = k.kinds[usize::from(fetch)].take();
        let mut blocked = old.as_ref().map_or(0., |o| o.blocked_until);
        if blocked <= now {
            blocked = 0.;
        }
        let mut windows = vec![];
        for r in &rules {
            for w in &r.windows {
                let state = r.state.iter().find(|s| s[1] == w.period);
                if let Some(s) = state.filter(|s| s[2] > 0.) {
                    blocked = blocked.max(now + s[2] * 1000.);
                }
                windows.push(Win { rule: r.name.clone(), max: w.max, period: w.period, penalty: w.penalty, hits: state.map_or(0., |s| s[0]) });
            }
        }
        if status == 429 {
            blocked = blocked.max(retry_after(header(headers, "retry-after"), now).unwrap_or(now + 60_000.));
        }
        let policy = header(headers, "x-rate-limit-policy").map(str::to_string).or_else(|| old.as_ref().and_then(|o| o.policy.clone()));
        let windows = if rules.is_empty() { old.map_or(vec![], |o| o.windows) } else { windows };
        k.kinds[usize::from(fetch)] = Some(Stored { at: now, policy, windows, blocked_until: blocked });
        Some(k.snapshot(now))
    }

    pub fn snapshot(&self, now: f64) -> Value {
        self.0.lock().unwrap().snapshot(now)
    }
}

impl Known {
    fn snapshot(&self, now: f64) -> Value {
        json!({ "at": jn(now), "search": self.kind(0, now), "fetch": self.kind(1, now), "usage": self.usage(now) })
    }

    fn kind(&self, i: usize, now: f64) -> Value {
        let Some(s) = &self.kinds[i] else { return Value::Null };
        // How the hits spread inside a window isn't said: they count until it has passed.
        let hits = |w: &Win| if now - s.at >= w.period * 1000. { 0. } else { w.hits };
        let share = |w: &Win| if w.max > 0. { hits(w) / w.max } else { 0. };
        let shown = |w: &Win| {
            json!({ "rule": w.rule, "max": jn(w.max), "period": jn(w.period), "penalty": jn(w.penalty), "hits": jn(hits(w)), "share": jn(share(w)) })
        };
        let fuller = |a: Option<&'_ Win>, w: &Win| a.is_none_or(|a| share(w) > share(a) || share(w) == share(a) && w.period > a.period);
        let mut fullest: Option<&Win> = None;
        for w in &s.windows {
            if fuller(fullest, w) {
                fullest = Some(w);
            }
        }
        json!({
            "policy": s.policy, "readAt": jn(s.at), "windows": s.windows.iter().map(shown).collect::<Vec<_>>(), "fullest": fullest.map(shown),
            "blockedUntil": Some(s.blocked_until).filter(|b| *b > now).map(jn),
        })
    }

    /// Our calls over each window length the site announced.
    fn usage(&self, now: f64) -> Vec<Value> {
        let mut periods: Vec<f64> = self.kinds.iter().flatten().flat_map(|s| s.windows.iter().map(|w| w.period)).collect();
        periods.sort_by(f64::total_cmp);
        periods.dedup();
        let one = |period: f64| {
            let (mut check, mut other, mut sync) = (Count::default(), Count::default(), Count::default());
            let mut categories: Vec<(&str, Count)> = vec![];
            let mut types: Vec<((Tool, &str), Count)> = vec![];
            // In the order of their time.
            let from = self.calls.partition_point(|c| now - c.at >= period * 1000.);
            for c in self.calls.range(from..) {
                let i = usize::from(c.fetch);
                match c.tool {
                    Tool::PriceCheck => check[i] += 1,
                    Tool::Other => other[i] += 1,
                    Tool::StashSync => sync[i] += 1,
                }
                let name = c.category.as_deref();
                if c.tool == Tool::StashSync {
                    add(&mut categories, name.unwrap_or("all"), i);
                }
                let skip = c.tool == Tool::Other || c.tool == Tool::StashSync && name == Some("all");
                if let Some(name) = name.filter(|n| !n.is_empty() && !skip) {
                    add(&mut types, (c.tool, name), i);
                }
            }
            types.sort_by_key(|(_, c)| std::cmp::Reverse(c[0] + c[1]));
            let by_type = types.iter().map(|((tool, key), c)| {
                let tool = if *tool == Tool::StashSync { "stash-sync" } else { "price-check" };
                json!({ "tool": tool, "key": key, "searches": c[0], "fetches": c[1] })
            });
            json!({
                "period": jn(period),
                "bySource": { "overlay": counts([check[0] + other[0], check[1] + other[1]]), "stash-sync": counts(sync) },
                "byCategory": categories.iter().map(|(k, c)| (k.to_string(), counts(*c))).collect::<Map<_, _>>(),
                "byTool": { "price-check": counts(check), "stash-sync": counts(sync), "other": counts(other) },
                "byType": by_type.collect::<Vec<_>>(),
            })
        };
        periods.into_iter().map(one).collect()
    }
}

fn add<K: PartialEq>(to: &mut Vec<(K, Count)>, key: K, i: usize) {
    match to.iter_mut().find(|(k, _)| *k == key) {
        Some((_, c)) => c[i] += 1,
        None => {
            let mut c = Count::default();
            c[i] = 1;
            to.push((key, c));
        }
    }
}
