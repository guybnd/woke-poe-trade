//! The trade site's allowance and who is using it. Told by the app of every
//! trade call it makes. Ported from main/src/woke/{trade-traffic,trade-allowance}.ts.
use super::limit::{Rule, header, retry_after, rules};
use crate::json::text;
use serde::{Serialize, Serializer};
use std::collections::VecDeque;
use std::sync::Mutex;
use woke_net::http::Headers;
use woke_base::sync::Anyway;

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
        let mut b = self.0.lock().anyway();
        b.last += 1;
        let token = b.last;
        b.starts.push((token, now));
        token
    }

    pub fn ended(&self, token: u64, now: f64) {
        let mut b = self.0.lock().anyway();
        b.starts.retain(|s| s.0 != token);
        b.ended = Some(now);
    }

    /// How long until the player's own trade calls leave room. 0: now.
    pub fn busy_for(&self, now: f64) -> f64 {
        let mut b = self.0.lock().anyway();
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

#[derive(Clone, Copy, Default, Serialize)]
struct Count {
    searches: u32,
    fetches: u32,
}

impl Count {
    fn add(&mut self, fetch: bool) {
        *(if fetch { &mut self.fetches } else { &mut self.searches }) += 1;
    }
}

#[derive(Serialize)]
struct Shown<'a> {
    at: f64,
    search: Option<Kind<'a>>,
    fetch: Option<Kind<'a>>,
    usage: Vec<Usage<'a>>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Kind<'a> {
    policy: Option<&'a str>,
    read_at: f64,
    windows: Vec<Window<'a>>,
    fullest: Option<Window<'a>>,
    blocked_until: Option<f64>,
}

#[derive(Serialize)]
struct Window<'a> {
    rule: &'a str,
    max: f64,
    period: f64,
    penalty: f64,
    hits: f64,
    share: f64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Usage<'a> {
    period: f64,
    by_source: BySource,
    #[serde(serialize_with = "pairs")]
    by_category: Vec<(&'a str, Count)>,
    by_tool: ByTool,
    by_type: Vec<OfType<'a>>,
}

#[derive(Serialize)]
#[serde(rename_all = "kebab-case")]
struct BySource {
    overlay: Count,
    stash_sync: Count,
}

#[derive(Default, Serialize)]
#[serde(rename_all = "kebab-case")]
struct ByTool {
    price_check: Count,
    stash_sync: Count,
    other: Count,
}

#[derive(Serialize)]
struct OfType<'a> {
    tool: &'static str,
    key: &'a str,
    #[serde(flatten)]
    count: Count,
}

fn pairs<S: Serializer>(list: &[(&str, Count)], to: S) -> Result<S::Ok, S::Error> {
    to.collect_map(list.iter().map(|(k, c)| (k, c)))
}

impl Allowance {
    /// One reply. The new state, when it says anything about the allowance.
    pub fn record(&self, kind: TradeKind, status: u16, headers: &Headers, tool: Tool, category: Option<&str>, now: f64) -> Option<String> {
        if kind == TradeKind::Other {
            return None;
        }
        let fetch = kind == TradeKind::Fetch;
        let rules: Vec<Rule> = rules(headers).into_iter().filter(|r| !r.windows.is_empty()).collect();
        let mut k = self.0.lock().anyway();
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

    /// As JSON text.
    pub fn snapshot(&self, now: f64) -> String {
        self.0.lock().anyway().snapshot(now)
    }
}

impl Known {
    fn snapshot(&self, now: f64) -> String {
        text(&Shown { at: now, search: self.kind(0, now), fetch: self.kind(1, now), usage: self.usage(now) })
    }

    fn kind(&self, i: usize, now: f64) -> Option<Kind<'_>> {
        let s = self.kinds[i].as_ref()?;
        // How the hits spread inside a window isn't said: they count until it has passed.
        let hits = |w: &Win| if now - s.at >= w.period * 1000. { 0. } else { w.hits };
        let share = |w: &Win| if w.max > 0. { hits(w) / w.max } else { 0. };
        let shown = |w| {
            let w: &Win = w;
            Window { rule: &w.rule, max: w.max, period: w.period, penalty: w.penalty, hits: hits(w), share: share(w) }
        };
        let fuller = |a: Option<&'_ Win>, w: &Win| a.is_none_or(|a| share(w) > share(a) || share(w) == share(a) && w.period > a.period);
        let mut fullest: Option<&Win> = None;
        for w in &s.windows {
            if fuller(fullest, w) {
                fullest = Some(w);
            }
        }
        Some(Kind {
            policy: s.policy.as_deref(),
            read_at: s.at,
            windows: s.windows.iter().map(shown).collect(),
            fullest: fullest.map(shown),
            blocked_until: Some(s.blocked_until).filter(|b| *b > now),
        })
    }

    /// Our calls over each window length the site announced.
    fn usage(&self, now: f64) -> Vec<Usage<'_>> {
        let mut periods: Vec<f64> = self.kinds.iter().flatten().flat_map(|s| s.windows.iter().map(|w| w.period)).collect();
        periods.sort_by(f64::total_cmp);
        periods.dedup();
        let one = |period: f64| {
            let mut tools = ByTool::default();
            let mut categories: Vec<(&str, Count)> = vec![];
            let mut types: Vec<((Tool, &str), Count)> = vec![];
            // Not always in the order of their time: the PC's clock can be set back.
            for c in self.calls.iter().filter(|c| now - c.at < period * 1000.) {
                let tool = match c.tool {
                    Tool::PriceCheck => &mut tools.price_check,
                    Tool::Other => &mut tools.other,
                    Tool::StashSync => &mut tools.stash_sync,
                };
                tool.add(c.fetch);
                let name = c.category.as_deref();
                if c.tool == Tool::StashSync {
                    add(&mut categories, name.unwrap_or("all"), c.fetch);
                }
                let skip = c.tool == Tool::Other || c.tool == Tool::StashSync && name == Some("all");
                if let Some(name) = name.filter(|n| !n.is_empty() && !skip) {
                    add(&mut types, (c.tool, name), c.fetch);
                }
            }
            types.sort_by_key(|(_, c)| std::cmp::Reverse(c.searches + c.fetches));
            let (check, other) = (tools.price_check, tools.other);
            let overlay = Count { searches: check.searches + other.searches, fetches: check.fetches + other.fetches };
            Usage {
                period,
                by_source: BySource { overlay, stash_sync: tools.stash_sync },
                by_category: categories,
                by_tool: tools,
                by_type: types.into_iter().map(|((tool, key), count)| OfType { tool: if tool == Tool::StashSync { "stash-sync" } else { "price-check" }, key, count }).collect(),
            }
        };
        periods.into_iter().map(one).collect()
    }
}

fn add<K: PartialEq>(to: &mut Vec<(K, Count)>, key: K, fetch: bool) {
    let at = to.iter().position(|(k, _)| *k == key).unwrap_or_else(|| {
        to.push((key, Count::default()));
        to.len() - 1
    });
    to[at].1.add(fetch);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Set back an hour, the PC's clock leaves later calls in front of the new ones.
    #[test]
    fn a_clock_set_back_hides_no_call() {
        let (a, h) = (Allowance::default(), 3_600_000.);
        let headers = Headers::new([("x-rate-limit-rules", "Ip"), ("x-rate-limit-ip", "8:60:60"), ("x-rate-limit-ip-state", "1:60:0")]);
        let at = |now| a.record(TradeKind::Search, 200, &headers, Tool::Other, None, now);
        at(10. * h);
        at(10. * h - 120_000.);
        at(10. * h - 119_000.);
        let shown = crate::json::parse(at(10. * h + 30_000.).unwrap().as_bytes()).unwrap();
        // The first and the last: the two between are more than a minute old.
        assert_eq!(shown["usage"][0]["byTool"]["other"]["searches"], 2);
    }
}
