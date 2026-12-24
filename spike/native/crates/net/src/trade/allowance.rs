//! How much of the trade site's allowance is used: the last answer's counts,
//! and which checks used them. Times are milliseconds on the caller's clock.
use crate::http::Headers;
use crate::js;
use serde_json::Value;
use std::collections::VecDeque;
use woke_core::ParsedItem;
use woke_core::parser::item::ItemRarity;
use woke_core::parser::meta::ItemCategory;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind { Search, Fetch }
impl Kind {
    pub const ALL: [Kind; 2] = [Kind::Search, Kind::Fetch];
    pub fn label(self) -> &'static str { match self { Kind::Search => "Searches", Kind::Fetch => "Item reads" } }
    pub fn unit(self, n: usize) -> &'static str {
        match (self, n) { (Kind::Search, 1) => "search", (Kind::Search, _) => "searches", (Kind::Fetch, 1) => "read", _ => "reads" }
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Level { Ok, Warn, Bad }
/// The bar shows from here, and turns amber; red from 80%.
pub const WARN_SHARE: f64 = 0.5;
pub const BAD_SHARE: f64 = 0.8;
pub fn level_of(share: f64) -> Level { if share >= BAD_SHARE { Level::Bad } else if share >= WARN_SHARE { Level::Warn } else { Level::Ok } }

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Span { pub hits: f64, pub max: f64, /** Seconds. */ pub period: f64 }
impl Span { pub fn share(&self) -> f64 { if self.max > 0. { self.hits / self.max } else { 0. } } }

#[derive(Clone, Debug, Default)]
struct Read { at: f64, windows: Vec<Span>, blocked_until: f64 }
#[derive(Clone, Debug)]
struct Call { at: f64, kind: Kind, about: String }

const KEEP_MS: f64 = 3. * 3_600_000. + 60_000.;
const MOST: usize = 20_000;

#[derive(Debug, Default)]
pub struct Ledger { search: Option<Read>, fetch: Option<Read>, calls: VecDeque<Call>, /** What the calls now are for. */ pub about: String }

impl Ledger {
    /// One answer of the trade site. `status` 429 with no wait named locks for a minute.
    pub fn record(&mut self, kind: Kind, status: u16, headers: &Headers, now: f64) {
        let about = self.about.clone();
        self.record_for(&about, kind, status, headers, now);
    }
    pub fn record_for(&mut self, about: &str, kind: Kind, status: u16, headers: &Headers, now: f64) {
        self.calls.push_back(Call { at: now, kind, about: about.into() });
        while self.calls.len() > MOST || self.calls.front().is_some_and(|c| now - c.at > KEEP_MS) { self.calls.pop_front(); }
        let old = if kind == Kind::Search { &mut self.search } else { &mut self.fetch };
        let mut blocked = old.as_ref().map(|o| o.blocked_until).filter(|b| *b > now).unwrap_or(0.);
        let mut windows = vec![];
        let rules = headers.get("x-rate-limit-rules").unwrap_or_default();
        for rule in rules.split(',').map(str::trim).filter(|r| !r.is_empty()) {
            let read = |suffix: &str| -> Vec<[f64; 3]> {
                let line = headers.get(&format!("x-rate-limit-{}{suffix}", rule.to_lowercase())).unwrap_or_default();
                line.split(',').filter_map(|part| {
                    let n: Vec<f64> = part.split(':').map(js::number).collect();
                    <[f64; 3]>::try_from(n).ok().filter(|n| n.iter().all(|v| v.is_finite()))
                }).collect()
            };
            let state = read("-state");
            for [max, period, _] in read("") {
                let s = state.iter().find(|s| s[1] == period);
                if let Some([_, _, active]) = s && *active > 0. { blocked = blocked.max(now + active * 1000.) }
                windows.push(Span { hits: s.map_or(0., |s| s[0]), max, period });
            }
        }
        if windows.is_empty() && status != 429 { return }
        if status == 429 {
            let wait = headers.get("retry-after").map(|v| js::number(&v)).filter(|s| s.is_finite() && *s >= 0.).map_or(60_000., |s| s * 1000.);
            blocked = blocked.max(now + wait);
        }
        if windows.is_empty() { windows = old.take().map(|o| o.windows).unwrap_or_default() }
        *old = Some(Read { at: now, windows, blocked_until: blocked });
    }

    pub fn snapshot(&self, now: f64) -> Allowance {
        let at = |r: &Option<Read>| r.as_ref().map(|r| {
            // Nothing asked for a whole window: its count is back to none.
            let windows = r.windows.iter().map(|w| Span { hits: if now - r.at >= w.period * 1000. { 0. } else { w.hits }, ..*w });
            let fullest = windows.fold(None, |a: Option<Span>, w| match a {
                Some(a) if w.share() < a.share() || (w.share() == a.share() && w.period <= a.period) => Some(a),
                _ => Some(w),
            });
            Use { fullest, read_at: r.at, blocked_for: (r.blocked_until - now).max(0.) }
        });
        Allowance { search: at(&self.search), fetch: at(&self.fetch) }
    }

    /// What this app's own price checks used, as the card reads it.
    pub fn traffic(&self, now: f64) -> Traffic {
        let uses = self.snapshot(now);
        let usage = Kind::ALL.iter().filter_map(|k| uses.of(*k)?.fullest).map(|w| {
            let mut u = Usage { period: w.period, ..Default::default() };
            for c in self.calls.iter().filter(|c| now - c.at < w.period * 1000.) {
                let n = usize::from(c.kind == Kind::Fetch);
                u.by_tool[0][n] += 1;
                if c.about.is_empty() { continue }
                let i = u.by_type.iter().position(|t| t.1 == c.about).unwrap_or_else(|| { u.by_type.push((Tool::PriceCheck, c.about.clone(), [0, 0])); u.by_type.len() - 1 });
                u.by_type[i].2[n] += 1;
            }
            u
        }).collect();
        Traffic { now, uses, usage, sync: None }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tool { PriceCheck, StashSync, Other }
impl Tool {
    pub const ALL: [Tool; 3] = [Tool::PriceCheck, Tool::StashSync, Tool::Other];
    pub fn label(self) -> &'static str { ["Price check", "Stash sync", "Other tools"][self as usize] }
}

/// The calls of one window's length: searches and reads, by tool and by what they were for.
#[derive(Clone, Debug, Default, PartialEq)]
struct Usage { period: f64, by_tool: [[usize; 2]; 3], by_type: Vec<(Tool, String, [usize; 2])> }

/// PoE 2's stash sync, while it is on.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sync { /** Milliseconds; 0: it runs. */ pub paused_for: f64, /** Kinds left out of it. */ pub excluded: Vec<String>, /** Every kind that can be, and its name. */ pub labels: Vec<(String, String)> }

/// The allowance and who used it: the price check, the stash sync, the other tools.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Traffic { now: f64, pub uses: Allowance, usage: Vec<Usage>, pub sync: Option<Sync> }

/// The app's answer to "trade-allowance", which counts every tool's calls.
impl From<&Value> for Traffic {
    fn from(v: &Value) -> Traffic {
        let now = v["at"].as_f64().unwrap_or(0.);
        let one = |k: &Value| k.is_object().then(|| {
            let w = &k["fullest"];
            let span = || Some(Span { hits: w["hits"].as_f64()?, max: w["max"].as_f64()?, period: w["period"].as_f64()? });
            Use { fullest: span(), read_at: k["readAt"].as_f64().unwrap_or(now), blocked_for: k["blockedUntil"].as_f64().map_or(0., |b| (b - now).max(0.)) }
        });
        let count = |c: &Value| ["searches", "fetches"].map(|k| c[k].as_u64().unwrap_or(0) as usize);
        let usage = v["usage"].as_array().into_iter().flatten().map(|u| Usage {
            period: u["period"].as_f64().unwrap_or(0.),
            by_tool: ["price-check", "stash-sync", "other"].map(|t| count(&u["byTool"][t])),
            by_type: u["byType"].as_array().into_iter().flatten().filter_map(|t| {
                let tool = if t["tool"] == "stash-sync" { Tool::StashSync } else { Tool::PriceCheck };
                Some((tool, t["key"].as_str()?.to_string(), count(t)))
            }).collect(),
        }).collect();
        Traffic { now, uses: Allowance { search: one(&v["search"]), fetch: one(&v["fetch"]) }, usage, sync: None }
    }
}

impl Traffic {
    fn used(&self, period: f64) -> Usage { self.usage.iter().find(|u| u.period == period).cloned().unwrap_or_default() }

    /// When it was read, on its own clock.
    pub fn now(&self) -> f64 { self.now }
    /// The hover card of one kind.
    pub fn card(&self, kind: Kind) -> Option<Card> {
        let k = self.uses.of(kind)?;
        let window = k.fullest?;
        let used = self.used(window.period);
        let of = kind as usize;
        let on = self.sync.is_some();
        let tools: Vec<_> = Tool::ALL.iter().map(|t| (*t, used.by_tool[*t as usize][of]))
            .filter(|(t, n)| *n > 0 || *t == Tool::PriceCheck || (*t == Tool::StashSync && on)).collect();
        let sync = self.sync.clone().unwrap_or_default();
        let mut types: Vec<_> = used.by_type.iter().filter(|t| t.2[of] > 0).map(|(tool, key, n)| {
            let mine = *tool == Tool::StashSync;
            let named = sync.labels.iter().find(|l| mine && l.0 == *key).map(|l| l.1.clone());
            let excluded = mine && sync.excluded.contains(key);
            TypeRow { tool: *tool, key: key.clone(), can_exclude: named.is_some() && !excluded, label: named.unwrap_or_else(|| key.trim_start_matches('=').into()), n: n[of], searches: n[0], excluded }
        }).collect();
        types.sort_by_key(|t| std::cmp::Reverse(t.n));
        types.truncate(6);
        let level = if k.blocked_for > 0. { Level::Bad } else { level_of(window.share()) };
        let ours: usize = tools.iter().map(|t| t.1).sum();
        let synced = used.by_tool[Tool::StashSync as usize][of];
        let mut tips = vec![];
        if level != Level::Ok {
            if synced > 0 && synced * 3 >= ours {
                let top = types.iter().find(|t| t.tool == Tool::StashSync);
                let most = top.map_or(String::new(), |t| format!(", most on {} ({})", t.label.to_lowercase(), t.n));
                tips.push(Tip {
                    sync: true, exclude: top.filter(|t| t.can_exclude).map(|t| (t.key.clone(), t.label.to_lowercase())),
                    line: format!("Stash sync used {synced} of these {}{most}. Exclude a type below, or pause the sync.", js::num(window.hits)),
                    short: format!("sync {synced}{}", top.map_or(String::new(), |t| format!(" \u{b7} {} {}", t.label.to_lowercase(), t.n))),
                });
            }
            if let Some(TypeRow { tool: Tool::PriceCheck, label, n, searches, .. }) = types.first() {
                let line = if kind == Kind::Fetch { format!("{label}: {n} {} from {searches} price {}.", kind.unit(*n), if *searches == 1 { "check" } else { "checks" }) }
                    else { format!("{label}: {n} {}.", kind.unit(*n)) };
                tips.push(Tip { sync: false, exclude: None, line, short: format!("{label} {n}") });
            }
        }
        Some(Card { kind, window, level, clears_in: (k.read_at + window.period * 1000. - self.now).max(0.), blocked_for: k.blocked_for, tools, types, tips })
    }

    /// Under the "Retry after" error: "16 searches in 60 s (limit 15): 11 price checks, 4 stash sync, 1 other.",
    /// and how many of them the stash sync made.
    pub fn why(&self) -> Option<(String, usize)> {
        let kind = self.uses.worst()?;
        let w = self.uses.of(kind)?.fullest?;
        let used = self.used(w.period).by_tool.map(|t| t[kind as usize]);
        let parts: Vec<_> = Tool::ALL.iter().map(|t| (*t, used[*t as usize])).filter(|t| t.1 > 0).map(|(t, n)| match (t, kind) {
            (Tool::PriceCheck, Kind::Search) => format!("{n} price {}", if n == 1 { "check" } else { "checks" }),
            (Tool::PriceCheck, Kind::Fetch) => format!("{n} by price check"),
            (Tool::StashSync, _) => format!("{n} stash sync"),
            (Tool::Other, _) => format!("{n} other"),
        }).collect();
        let head = format!("{} {} in {} (limit {})", js::num(w.hits), kind.unit(w.hits as usize), period_label(w.period), js::num(w.max));
        Some((if parts.is_empty() { format!("{head}.") } else { format!("{head}: {}.", parts.join(", ")) }, used[1]))
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Use { pub fullest: Option<Span>, pub read_at: f64, pub blocked_for: f64 }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Allowance { pub search: Option<Use>, pub fetch: Option<Use> }
impl Allowance {
    pub fn of(&self, kind: Kind) -> Option<Use> { if kind == Kind::Search { self.search } else { self.fetch } }
    /// The kind to show: a locked one, else the fuller one.
    pub fn worst(&self) -> Option<Kind> {
        let (s, f) = (self.search, self.fetch);
        if s.is_none() && f.is_none() { return None }
        let locked = |u: Option<Use>| u.is_some_and(|u| u.blocked_for > 0.);
        let share = |u: Option<Use>| u.and_then(|u| u.fullest).map_or(-1., |w| w.share());
        Some(match (locked(s), locked(f)) {
            (true, false) => Kind::Search,
            (false, true) => Kind::Fetch,
            _ => if share(s) >= share(f) { Kind::Search } else { Kind::Fetch },
        })
    }
    pub fn top_share(&self) -> f64 {
        let both = [self.search, self.fetch];
        if both.iter().flatten().any(|u| u.blocked_for > 0.) { return 1. }
        both.iter().flatten().filter_map(|u| u.fullest).map(|w| w.share()).fold(0., f64::max)
    }
    /// "Searches 13/60 · 5 min", with its share: from half the allowance on.
    pub fn bar(&self) -> Option<(Kind, f64, Level, String)> {
        if self.top_share() < WARN_SHARE { return None }
        let kind = self.worst()?;
        let u = self.of(kind)?;
        if u.blocked_for > 0. { return Some((kind, 1., Level::Bad, format!("{} Locked", kind.label()))) }
        let share = u.fullest.map_or(0., |w| w.share());
        Some((kind, share.min(1.), level_of(share), format!("{} {}", kind.label(), meter_line(u.fullest))))
    }
}
pub fn meter_line(w: Option<Span>) -> String {
    w.map_or("\u{2014}".into(), |w| format!("{}/{} \u{b7} {}", js::num(w.hits), js::num(w.max), period_label(w.period)))
}

#[derive(Clone, Debug, PartialEq)]
pub struct Card {
    pub kind: Kind,
    pub window: Span,
    pub level: Level,
    /// When its count runs out with no new call.
    pub clears_in: f64,
    pub blocked_for: f64,
    /// Calls of this app in the window.
    pub tools: Vec<(Tool, usize)>,
    pub types: Vec<TypeRow>,
    pub tips: Vec<Tip>,
}
/// Calls for one kind of item.
#[derive(Clone, Debug, PartialEq)]
pub struct TypeRow { pub tool: Tool, /** "=Name" is one item. */ pub key: String, pub label: String, pub n: usize, searches: usize, pub can_exclude: bool, pub excluded: bool }
/// A chip's words and its hover. `exclude`: the stash sync's most used kind, and its name.
#[derive(Clone, Debug, PartialEq)]
pub struct Tip { pub sync: bool, pub short: String, pub line: String, pub exclude: Option<(String, String)> }

/// What an item's calls count under: "Rare belts", "Skill gems", "=Mageblood".
pub fn type_label(item: &ParsedItem) -> String {
    use ItemCategory::*;
    let Some(category) = item.category.as_ref().filter(|_| item.rarity != Some(ItemRarity::Unique)) else { return format!("={}", item.info.name) };
    let plural = match category {
        Gloves => "gloves".into(), Boots => "boots".into(), Currency => "currency".into(), Staff => "staves".into(), Warstaff => "warstaves".into(),
        BodyArmour => "body armours".into(), Gem => "skill gems".into(), DivinationCard => "divination cards".into(), Focus => "foci".into(), Trap => "traps".into(),
        c => format!("{}s", c.as_str().to_lowercase()),
    };
    let rarity = match item.rarity { Some(ItemRarity::Rare) => "Rare", Some(ItemRarity::Magic) => "Magic", Some(ItemRarity::Normal) => "Normal", _ => "" };
    if !rarity.is_empty() && !matches!(category, Gem | Currency | DivinationCard | Map) { return format!("{rarity} {plural}") }
    let mut letters = plural.chars();
    letters.next().map(|f| f.to_uppercase().chain(letters).collect()).unwrap_or_default()
}

pub fn period_label(sec: f64) -> String {
    if sec < 60. { return format!("{} s", js::num(sec)) }
    if sec < 3600. { return format!("{} min", js::num((sec / 60. + 0.5).floor())) }
    format!("{} h", js::num((sec / 360.).round() / 10.))
}
pub fn wait_label(ms: f64) -> String {
    let s = (ms / 1000.).ceil().max(1.) as u64;
    let (m, r) = (s / 60, s % 60);
    match () {
        _ if s < 60 => format!("{s} s"),
        _ if m < 60 => if r > 0 { format!("{m} min {r} s") } else { format!("{m} min") },
        _ => if m % 60 > 0 { format!("{} h {} min", m / 60, m % 60) } else { format!("{} h", m / 60) },
    }
}
/// "3m", "40s", "2h".
pub fn short_wait(ms: f64) -> String {
    let s = (ms / 1000.).ceil().max(1.) as u64;
    let m = s.div_ceil(60);
    if s < 60 { format!("{s}s") } else if m < 60 { format!("{m}m") } else { format!("{}h", m.div_ceil(60)) }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn headers(max: &str, state: &str) -> Headers {
        Headers::new([("X-Rate-Limit-Rules", "Ip"), ("X-Rate-Limit-Ip", max), ("X-Rate-Limit-Ip-State", state)])
    }
    #[test]
    fn half_used_shows_the_bar() {
        let mut l = Ledger::default();
        l.record(Kind::Search, 200, &headers("15:60:60,60:300:1800", "3:60:0,29:300:0"), 0.);
        assert_eq!(l.snapshot(0.).bar(), None);
        l.record(Kind::Search, 200, &headers("15:60:60,60:300:1800", "3:60:0,30:300:0"), 0.);
        assert_eq!(l.snapshot(0.).bar(), Some((Kind::Search, 0.5, Level::Warn, "Searches 30/60 \u{b7} 5 min".into())));
        assert_eq!(l.snapshot(299_999.).top_share(), 0.5);
        assert_eq!(l.snapshot(300_000.).top_share(), 0.);
    }
    #[test]
    fn a_refusal_locks() {
        let mut l = Ledger::default();
        l.record(Kind::Search, 200, &headers("15:300:60", "3:300:0"), 0.);
        l.record(Kind::Fetch, 429, &Headers::default(), 0.);
        let a = l.snapshot(1000.);
        assert_eq!((a.worst(), a.top_share()), (Some(Kind::Fetch), 1.));
        assert_eq!(a.bar().unwrap().3, "Item reads Locked");
        assert_eq!(l.snapshot(60_000.).top_share(), 0.2);
    }
    #[test]
    fn the_card_says_what_used_it() {
        let mut l = Ledger::default();
        for (about, n) in [("Rare belts", 3), ("=Mageblood", 5)] {
            l.about = about.into();
            for _ in 0..n { l.record(Kind::Search, 200, &headers("10:60:60", "8:60:0"), 0.) }
        }
        let c = l.traffic(10_000.).card(Kind::Search).unwrap();
        assert_eq!((&c.tools[..], c.level, c.clears_in), (&[(Tool::PriceCheck, 8)][..], Level::Bad, 50_000.));
        assert_eq!(c.types.iter().map(|t| (t.label.as_str(), t.n)).collect::<Vec<_>>(), [("Mageblood", 5), ("Rare belts", 3)]);
        assert_eq!((c.tips[0].short.as_str(), c.tips[0].line.as_str()), ("Mageblood 5", "Mageblood: 5 searches."));
        assert_eq!(l.traffic(10_000.).why(), Some(("8 searches in 1 min (limit 10): 8 price checks.".into(), 0)));
    }
    /// The app's count has every tool in it, the PoE 2 stash sync's kinds of item too.
    #[test]
    fn the_stash_sync_has_its_share() {
        let count = |s: u32, f: u32| serde_json::json!({ "searches": s, "fetches": f });
        let mut t = Traffic::from(&serde_json::json!({
            "at": 100_000, "fetch": null,
            "search": { "readAt": 90_000, "blockedUntil": 130_000, "fullest": { "hits": 16, "max": 15, "period": 60 } },
            "usage": [{ "period": 60, "byTool": { "price-check": count(1, 4), "stash-sync": count(9, 9), "other": count(6, 0) },
                "byType": [{ "tool": "stash-sync", "key": "gem", "searches": 7, "fetches": 9 }, { "tool": "price-check", "key": "Rare belts", "searches": 1, "fetches": 4 }] }],
        }));
        assert_eq!(t.why(), Some(("16 searches in 1 min (limit 15): 1 price check, 9 stash sync, 6 other.".into(), 9)));
        t.sync = Some(Sync { labels: vec![("gem".into(), "Skill gems".into())], ..Default::default() });
        let c = t.card(Kind::Search).unwrap();
        assert_eq!((c.tools.len(), c.blocked_for, c.clears_in), (3, 30_000., 50_000.));
        assert!(c.types[0].can_exclude && !c.types[1].can_exclude);
        assert_eq!(c.tips.len(), 1);
        assert_eq!((c.tips[0].short.as_str(), c.tips[0].exclude.clone()), ("sync 9 \u{b7} skill gems 7", Some(("gem".into(), "skill gems".into()))));
        t.sync.as_mut().unwrap().excluded.push("gem".into());
        let c = t.card(Kind::Search).unwrap();
        assert!(c.types[0].excluded && c.tips[0].exclude.is_none());
    }
    #[test]
    fn words() {
        assert_eq!([10., 60., 300., 5400.].map(period_label), ["10 s", "1 min", "5 min", "1.5 h"]);
        assert_eq!([100., 61_000., 120_000., 3_660_000., 7_200_000.].map(wait_label), ["1 s", "1 min 1 s", "2 min", "1 h 1 min", "2 h"]);
        assert_eq!([40_000., 61_000., 3_600_000.].map(short_wait), ["40s", "2m", "1h"]);
    }
}
