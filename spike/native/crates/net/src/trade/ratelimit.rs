//! The trade site's rate limits, counted on our side so a request that would
//! be refused is never sent. Times are milliseconds on a clock that only runs
//! forward (the PC's own can be put back), passed in by the caller.

use crate::http::{Headers, Response};
use crate::js;

/// One of the site's rules: `max` requests in `window` seconds.
#[derive(Clone, Debug)]
pub struct Limiter {
    pub max: f64,
    pub window: f64,
    /// When each request sent stops counting, oldest first.
    pub stack: Vec<f64>,
}

impl Limiter {
    pub fn new(max: f64, window: f64) -> Self {
        Limiter { max, window, stack: vec![] }
    }
    pub fn available(&self) -> f64 {
        (self.max - self.stack.len() as f64).max(0.0)
    }
    fn release(&mut self, now: f64) {
        self.stack.retain(|at| *at > now);
    }
    pub fn push(&mut self, now: f64) {
        self.stack.push(now + self.window * 1000.0);
    }
}

/// How long until `count` requests more could have gone out under `limiters`.
pub fn estimate_time(count: u32, limiters: &[Limiter], now: f64, ignore_state: bool) -> f64 {
    let mut sim: Vec<(f64, f64, Vec<f64>)> = limiters
        .iter()
        .map(|l| {
            let mut stack: Vec<f64> = if ignore_state { vec![] } else { l.stack.iter().map(|at| (at - now).min(l.window * 1000.0)).collect() };
            stack.sort_by(f64::total_cmp);
            (l.max, l.window, stack)
        })
        .collect();
    let full = |max: f64, stack: &[f64]| stack.len() as f64 >= max;
    let mut total = 0.0;
    for _ in 0..count {
        while sim.iter().any(|(max, _, stack)| full(*max, stack)) {
            let wait = sim.iter().filter(|(max, _, stack)| full(*max, stack)).fold(0.0, |ms: f64, (_, _, stack)| ms.max(stack[0] - total));
            total += wait;
            for (_, _, stack) in &mut sim {
                stack.retain(|at| *at > total);
            }
        }
        for (_, window, stack) in &mut sim {
            stack.push(total + *window * 1000.0);
        }
    }
    total
}

/// The limits of one of the site's policies (search, exchange or fetch).
#[derive(Clone, Debug)]
pub struct Limits {
    pub rules: Vec<Limiter>,
    /// When the server's penalty ends. It runs longer than a rule's window, so
    /// the rules alone would let a request through too soon.
    restricted_until: f64,
    burst: Burst,
}

/// Requests found out about late (on the app's start, or made in the browser)
/// hold their place for a whole window from then, longer than the site counts
/// them. So once every question under way has its answer, the site's count is
/// taken over where it's lower. The highest of those answers: they can cross,
/// and the one the site took last counted all the others.
#[derive(Clone, Debug, Default)]
struct Burst {
    next: u64,
    /// The questions without an answer, and when each went out.
    open: Vec<(u64, f64)>,
    highest: Vec<Told>,
    /// An answer came without its count.
    untold: bool,
}
/// A question the site never answers isn't waited for longer than this: the
/// site has counted it by then, or never will.
const LOST_AFTER_MS: f64 = 60_000.0;

/// A rule as an answer names it: requests, seconds (ours, with the margin), used.
type Told = (f64, f64, f64);

fn site_rules(headers: &Headers, margin: f64) -> Vec<Told> {
    let first = |s: &str| js::number(s.split(':').next().unwrap_or(""));
    let mut rules: Vec<Told> = vec![];
    for name in headers.get("x-rate-limit-rules").unwrap_or_default().split(',').map(str::trim).filter(|n| !n.is_empty()) {
        let row = |suffix: &str| headers.get(&format!("x-rate-limit-{name}{suffix}")).unwrap_or_default();
        let states = row("-state");
        let mut states = states.split(',').map(first);
        for rule in row("").split(',') {
            let used = states.next().filter(|s| s.is_finite()).unwrap_or(0.0);
            let (max, window) = (first(rule), js::number(rule.split(':').nth(1).unwrap_or("x")));
            // A rule that can't be read would block every request for good.
            if !(max > 0.0 && window > 0.0 && window.is_finite()) { continue }
            // The same rule under two names is one here, as used as the fuller of them.
            match rules.iter_mut().find(|r| r.0 == max && r.1 == window + margin) {
                Some(same) => same.2 = same.2.max(used),
                None => rules.push((max, window + margin, used)),
            }
        }
    }
    rules
}

/// A 429 that names no wait.
const UNKNOWN_PENALTY_SECONDS: f64 = 60.0;

impl Default for Limits {
    /// Until the first answer names the rules: one request in 5 seconds.
    fn default() -> Self {
        Limits { rules: vec![Limiter::new(1.0, 5.0)], restricted_until: f64::NEG_INFINITY, burst: Burst::default() }
    }
}

fn retry_after(ms: f64) -> String {
    format!("Retry after {} seconds", js::num((ms / 1000.0).ceil()))
}

impl Limits {
    pub fn release(&mut self, now: f64) {
        self.rules.iter_mut().for_each(|r| r.release(now));
    }

    pub fn restricted_ms(&self, now: f64) -> f64 {
        (self.restricted_until - now).max(0.0)
    }

    /// Never shortens a penalty already running.
    fn restrict_for(&mut self, seconds: f64, now: f64) {
        self.restricted_until = now + self.restricted_ms(now).max(seconds * 1000.0);
    }

    pub fn check_restricted(&self, now: f64) -> Result<(), String> {
        let ms = self.restricted_ms(now);
        if ms > 0.0 { Err(retry_after(ms)) } else { Ok(()) }
    }

    /// Takes a slot in every rule, or in none: then it says how long to wait
    /// before asking again.
    pub fn try_take(&mut self, now: f64) -> Result<(), f64> {
        self.release(now);
        let wait = self.rules.iter().filter(|r| r.available() <= 0.0).filter_map(|r| r.stack.iter().copied().reduce(f64::min)).fold(None, |a: Option<f64>, at| {
            Some(a.map_or(at, |a| a.max(at)))
        });
        match wait {
            Some(at) => Err((at - now).max(1.0)),
            None => {
                self.rules.iter_mut().for_each(|r| r.push(now));
                Ok(())
            }
        }
    }

    /// Takes a place if there is one now, and starts a question: hand its
    /// number to `answered`. A penalty stops it before it uses a place.
    pub fn ask(&mut self, now: f64) -> Result<Result<u64, String>, f64> {
        self.release(now);
        if self.rules.iter().all(|r| r.available() > 0.0)
            && let Err(e) = self.check_restricted(now)
        {
            return Ok(Err(e));
        }
        self.try_take(now)?;
        self.burst.next += 1;
        self.burst.open.push((self.burst.next, now));
        Ok(Ok(self.burst.next))
    }

    /// The answer's headers; none when no answer came.
    pub fn answered(&mut self, question: u64, headers: Option<&Headers>, margin: f64, now: f64) {
        if let Some(h) = headers { self.adjust(h, margin, now) }
        self.release(now);
        let b = &mut self.burst;
        // Given up as lost, and answered after all.
        let Some(at) = b.open.iter().position(|q| q.0 == question) else { return };
        b.open.remove(at);
        let told = headers.map(|h| site_rules(h, margin)).unwrap_or_default();
        // A question always counts itself: a 0 is a count that wasn't sent.
        b.untold |= told.is_empty() || told.iter().any(|r| r.2 <= 0.0);
        for r in told {
            match b.highest.iter_mut().find(|h| h.0 == r.0 && h.1 == r.1) {
                Some(h) => h.2 = h.2.max(r.2),
                None => b.highest.push(r),
            }
        }
        b.open.retain(|q| now - q.1 < LOST_AFTER_MS);
        if !b.open.is_empty() { return }
        let (highest, untold) = (std::mem::take(&mut b.highest), std::mem::take(&mut b.untold));
        if untold { return }
        for l in &mut self.rules {
            if let Some(h) = highest.iter().find(|h| h.0 == l.max && h.1 == l.window) {
                l.stack.drain(..l.stack.len().saturating_sub(h.2 as usize));
            }
        }
    }

    pub fn estimate(&self, count: u32, now: f64, ignore_state: bool) -> f64 {
        estimate_time(count, &self.rules, now, ignore_state)
    }

    /// Reads an answer's headers: the rules in force, how many requests the
    /// site has counted, and any penalty. `margin` seconds are added to each
    /// window for the time an answer takes.
    pub fn adjust(&mut self, headers: &Headers, margin: f64, now: f64) {
        self.release(now);
        let penalty = penalty_seconds(headers);
        if penalty > 0.0 {
            self.restrict_for(penalty, now);
        }
        let server = site_rules(headers, margin);
        // No rule named leaves those in force.
        if server.is_empty() { return }

        let same = |l: &Limiter, s: &Told| l.max == s.0 && l.window == s.1;
        self.rules.retain(|l| server.iter().any(|s| same(l, s)));
        for l in &mut self.rules {
            if let Some(s) = server.iter().find(|s| same(l, s)) {
                let behind = (s.2 - l.stack.len() as f64).min(l.available());
                for _ in 0..behind.max(0.0) as usize {
                    l.push(now);
                }
            }
        }
        for s in &server {
            if self.rules.iter().any(|l| same(l, s)) {
                continue;
            }
            let mut l = Limiter::new(s.0, s.1);
            // Over the limit the site can count past max.
            for _ in 0..s.2.min(s.0).max(0.0) as usize {
                l.push(now);
            }
            self.rules.push(l);
        }
    }

    /// Call after `adjust`: a 429 becomes the wait the server asked for.
    pub fn check_answer(&mut self, answer: &Response, now: f64) -> Result<(), String> {
        if answer.status != 429 {
            return Ok(());
        }
        if self.restricted_ms(now) == 0.0 {
            self.restrict_for(UNKNOWN_PENALTY_SECONDS, now);
        }
        self.check_restricted(now)
    }
}

/// Each rule's state is `hits:window:seconds restricted`.
fn penalty_seconds(headers: &Headers) -> f64 {
    let retry = headers.get("retry-after").map_or(0.0, |v| js::number(&v));
    let rules = headers.get("x-rate-limit-rules").unwrap_or_default();
    rules
        .split(',')
        .filter(|r| !r.is_empty())
        .filter_map(|r| headers.get(&format!("x-rate-limit-{}-state", r.trim())))
        .flat_map(|s| s.split(',').map(|s| js::number(s.split(':').nth(2).unwrap_or("x"))).collect::<Vec<_>>())
        .chain([retry])
        .filter(|s| s.is_finite())
        .fold(0.0, f64::max)
}

/// Fails, naming the wait, when these requests would have to queue for 1.5
/// seconds or more: the player sees a countdown instead of a stuck window.
pub fn prevent_queue(targets: &mut [(u32, &mut Limits)], now: f64) -> Result<(), String> { prevent_wait(targets, 1500.0, now) }

/// The same for a wait of `most` milliseconds or more.
pub fn prevent_wait(targets: &mut [(u32, &mut Limits)], most: f64, now: f64) -> Result<(), String> {
    for (_, limits) in targets.iter_mut() {
        limits.release(now);
        limits.check_restricted(now)?;
    }
    let ms = targets
        .iter()
        .map(|(count, limits)| {
            let estimated = limits.estimate(*count, now, false);
            // Ignored if it can't run without a queue even from a clean start.
            if estimated == limits.estimate(*count, now, true) { 0.0 } else { estimated }
        })
        .fold(0.0, f64::max);
    if ms >= most { Err(format!("Retry after {} seconds", js::num(js::round(ms / 1000.0)))) } else { Ok(()) }
}

/// The wait a rate limit error names, in seconds; None for any other error.
pub fn wait_named(error: &str) -> Option<f64> {
    let at = error.find("Retry after ")? + "Retry after ".len();
    let digits: String = error[at..].chars().take_while(char::is_ascii_digit).collect();
    if !error[at + digits.len()..].starts_with(" seconds") {
        return None;
    }
    digits.parse().ok()
}

/// "0:14", "1:05": the wait left, as the trade wait strip shows it.
pub fn wait_clock(seconds: f64) -> String {
    let s = seconds.ceil().max(0.0) as u64;
    format!("{}:{:02}", s / 60, s % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    const RESTRICTED: [(&str, &str); 4] = [
        ("x-rate-limit-rules", "Ip"),
        ("x-rate-limit-ip", "5:10:60,15:60:300,30:300:1800"),
        ("x-rate-limit-ip-state", "6:10:60,6:60:0,6:300:0"),
        ("retry-after", "60"),
    ];
    fn empty() -> Limits {
        Limits { rules: vec![], ..Default::default() }
    }
    fn used(n: u32) -> Headers {
        Headers::new([("X-Rate-Limit-Rules", "Ip".to_string()), ("X-Rate-Limit-Ip", "8:10:60".into()), ("X-Rate-Limit-Ip-State", format!("{n}:10:0"))])
    }
    fn answer(status: u16) -> Response {
        Response { status, ..Default::default() }
    }

    // rate-limit-catchup.test.ts
    #[test]
    fn catches_up_with_the_server_count() {
        for n in [1, 2, 4, 6, 8] {
            let mut l = empty();
            l.adjust(&used(0), 2.0, 0.0);
            assert_eq!(l.rules[0].available(), 8.0);
            assert_eq!(l.rules[0].window, 12.0);
            l.adjust(&used(n), 2.0, 0.0);
            assert_eq!(l.rules[0].available(), 8.0 - n as f64);
        }
    }

    // rate-limit-penalty.test.ts
    #[test]
    fn reads_the_penalty_from_the_rule_state_or_retry_after() {
        let mut l = empty();
        l.adjust(&Headers::new(RESTRICTED[..3].iter().copied()), 2.0, 0.0);
        assert_eq!(l.restricted_ms(0.0), 60_000.0);
        let mut l = empty();
        l.adjust(&Headers::new([("retry-after", "90")]), 2.0, 0.0);
        assert_eq!(l.restricted_ms(0.0), 90_000.0);
        l.adjust(&Headers::new([("retry-after", "5")]), 2.0, 0.0);
        assert_eq!(l.restricted_ms(0.0), 90_000.0, "never shortens a penalty already running");
    }

    #[test]
    fn a_count_past_the_limit_leaves_nothing_queued() {
        let mut l = empty();
        l.adjust(&Headers::new(RESTRICTED), 2.0, 0.0);
        let got: Vec<_> = l.rules.iter().map(|r| (r.max, r.stack.len())).collect();
        assert_eq!(got, [(5.0, 5), (15.0, 6), (30.0, 6)]);
    }

    #[test]
    fn a_normal_answer_is_no_penalty() {
        let mut l = empty();
        l.adjust(&Headers::new([("x-rate-limit-rules", "Ip"), ("x-rate-limit-ip", "5:10:60"), ("x-rate-limit-ip-state", "1:10:0")]), 2.0, 0.0);
        assert_eq!(l.restricted_ms(0.0), 0.0);
    }

    #[test]
    fn a_429_becomes_the_wait() {
        let mut l = empty();
        l.adjust(&Headers::new(RESTRICTED), 2.0, 0.0);
        assert_eq!(l.check_answer(&answer(429), 0.0), Err("Retry after 60 seconds".into()));
        assert_eq!(l.check_restricted(12_000.0), Err("Retry after 48 seconds".into()));
        assert_eq!(l.check_restricted(60_000.0), Ok(()));
        // One that says nothing: a minute.
        let mut l = empty();
        l.adjust(&Headers::default(), 2.0, 0.0);
        assert_eq!(l.check_answer(&answer(429), 0.0), Err("Retry after 60 seconds".into()));
        assert_eq!(empty().check_answer(&answer(200), 0.0), Ok(()));
    }

    #[test]
    fn starts_at_one_request_in_five_seconds() {
        let mut l = Limits::default();
        assert_eq!(l.try_take(0.0), Ok(()));
        assert_eq!(l.try_take(1000.0), Err(4000.0));
        assert_eq!(prevent_queue(&mut [(1, &mut l)], 1000.0), Err("Retry after 4 seconds".into()));
        assert_eq!(prevent_queue(&mut [(1, &mut l)], 3600.0), Ok(()), "a short wait just queues");
        assert_eq!(l.try_take(5000.0), Ok(()));
    }

    #[test]
    fn a_wait_even_a_clean_start_needs_is_not_an_error() {
        let mut l = Limits::default();
        assert_eq!(l.estimate(2, 0.0, false), 5000.0);
        assert_eq!(prevent_queue(&mut [(2, &mut l)], 0.0), Ok(()));
    }

    #[test]
    fn waits_for_every_rule_and_takes_all_or_none() {
        let mut l = Limits { rules: vec![Limiter::new(1.0, 5.0), Limiter::new(2.0, 60.0)], ..Default::default() };
        assert_eq!(l.try_take(0.0), Ok(()));
        assert!(l.try_take(0.0).is_err());
        assert_eq!(l.rules[1].stack.len(), 1);
        assert_eq!(l.try_take(5000.0), Ok(()));
        assert_eq!(l.try_take(10_000.0), Err(50_000.0));
    }

    #[test]
    fn a_rule_that_cannot_be_read_blocks_nothing() {
        let mut l = Limits::default();
        l.adjust(&Headers::new([("x-rate-limit-rules", "Ip,Account"), ("x-rate-limit-ip", "5:10:60")]), 2.0, 0.0);
        assert_eq!(l.rules.len(), 1);
        assert_eq!(l.try_take(0.0), Ok(()));
    }

    // rate-limit-catchup.test.ts: the site's lower count.
    fn asked(l: &mut Limits, now: f64) -> u64 { l.ask(now).unwrap().unwrap() }
    fn left(l: &Limits) -> f64 { l.rules[0].available() }

    #[test]
    fn takes_over_a_lower_count_once_every_answer_is_in() {
        for (first, second) in [(2, 3), (3, 2)] {
            let mut l = empty();
            l.adjust(&used(6), 2.0, 0.0);
            let both = [asked(&mut l, 0.0), asked(&mut l, 0.0)];
            assert_eq!(left(&l), 0.0);
            l.answered(both[0], Some(&used(first)), 2.0, 500.0);
            assert_eq!(left(&l), 0.0, "the other is still under way");
            l.answered(both[1], Some(&used(second)), 2.0, 600.0);
            assert_eq!(left(&l), 5.0);
        }
        // 10 + 6.1 - 6.1 isn't 10.
        let mut l = empty();
        l.adjust(&used(6), 6.1, 0.0);
        let q = asked(&mut l, 0.0);
        l.answered(q, Some(&used(2)), 6.1, 0.0);
        assert_eq!(left(&l), 6.0);
    }

    #[test]
    fn a_question_never_answered_is_given_up_after_a_minute() {
        let slow = |n: u32| Headers::new([("X-Rate-Limit-Rules", "Ip".to_string()), ("X-Rate-Limit-Ip", "8:300:60".into()), ("X-Rate-Limit-Ip-State", format!("{n}:300:0"))]);
        let mut l = empty();
        l.adjust(&slow(5), 2.0, 0.0);
        let lost = asked(&mut l, 0.0);
        let second = asked(&mut l, 0.0);
        l.answered(second, Some(&slow(2)), 2.0, 0.0);
        assert_eq!(left(&l), 1.0);
        let third = asked(&mut l, 61_000.0);
        l.answered(third, Some(&slow(3)), 2.0, 61_000.0);
        assert_eq!(left(&l), 5.0);
        l.answered(lost, Some(&slow(1)), 2.0, 61_000.0);
        assert_eq!(left(&l), 5.0);
    }

    #[test]
    fn an_answer_without_a_count_changes_nothing() {
        let mut l = empty();
        l.adjust(&used(5), 2.0, 0.0);
        let both = [asked(&mut l, 0.0), asked(&mut l, 0.0)];
        l.answered(both[0], Some(&Headers::default()), 2.0, 0.0);
        l.answered(both[1], Some(&used(2)), 2.0, 0.0);
        assert_eq!(left(&l), 1.0);
        let q = asked(&mut l, 0.0);
        l.answered(q, None, 2.0, 0.0);
        assert_eq!(left(&l), 0.0);
    }

    #[test]
    fn a_rule_named_twice_is_the_fuller_one() {
        let mut l = Limits::default();
        let q = asked(&mut l, 0.0);
        let twice = [("x-rate-limit-rules", "Ip,Account"), ("x-rate-limit-ip", "8:10:60"), ("x-rate-limit-ip-state", "7:10:0"), ("x-rate-limit-account", "8:10:60"), ("x-rate-limit-account-state", "1:10:0")];
        l.answered(q, Some(&Headers::new(twice)), 2.0, 0.0);
        assert_eq!((l.rules.len(), left(&l)), (1, 1.0));
    }

    #[test]
    fn a_penalty_uses_no_place() {
        let mut l = empty();
        l.adjust(&Headers::new([("x-rate-limit-rules", "Ip"), ("x-rate-limit-ip", "8:10:60"), ("x-rate-limit-ip-state", "1:10:60")]), 2.0, 0.0);
        assert!(l.ask(0.0).unwrap().is_err());
        assert_eq!(left(&l), 7.0);
    }

    #[test]
    fn a_longer_wait_can_be_allowed() {
        let mut l = Limits::default();
        assert_eq!(l.try_take(0.0), Ok(()));
        assert_eq!(prevent_wait(&mut [(1, &mut l)], 15_000.0, 0.0), Ok(()));
        assert_eq!(prevent_wait(&mut [(4, &mut l)], 15_000.0, 0.0), Err("Retry after 20 seconds".into()));
    }

    #[test]
    fn names_the_wait() {
        assert_eq!(wait_named("Retry after 14 seconds"), Some(14.0));
        assert_eq!(wait_named("Failed to fetch"), None);
        assert_eq!(wait_clock(65.0), "1:05");
        assert_eq!(wait_clock(13.2), "0:14");
    }
}
