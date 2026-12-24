//! Spaces calls to pathofexile.com by the limits it sends back, and never uses
//! more than a share of them. Ported from main/src/woke/personal/rate-limit.ts.
use woke_core::js::number;
use woke_net::http::Headers;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Window {
    pub max: f64,
    pub period: f64,
    pub penalty: f64,
}

pub struct Rule {
    pub name: String,
    pub windows: Vec<Window>,
    /// Hits so far, period, seconds of penalty left.
    pub state: Vec<[f64; 3]>,
}

pub fn header<'a>(headers: &'a Headers, name: &str) -> Option<&'a str> {
    headers.iter().find(|(k, _)| k.eq_ignore_ascii_case(name)).map(|(_, v)| v)
}

fn triples(text: Option<&str>) -> Vec<[f64; 3]> {
    let part = |p: &str| {
        let n: Vec<f64> = p.trim().split(':').map(number).collect();
        <[f64; 3]>::try_from(n).ok().filter(|n| n.iter().all(|x| x.is_finite() && *x >= 0.))
    };
    text.unwrap_or("").split(',').filter_map(part).collect()
}

pub fn rules(headers: &Headers) -> Vec<Rule> {
    let names = header(headers, "x-rate-limit-rules").unwrap_or("").split(',').map(str::trim).filter(|n| !n.is_empty());
    names.map(|name| Rule {
        name: name.to_string(),
        windows: triples(header(headers, &format!("x-rate-limit-{name}"))).into_iter().map(|[max, period, penalty]| Window { max, period, penalty }).collect(),
        state: triples(header(headers, &format!("x-rate-limit-{name}-state"))),
    }).collect()
}

/// "Wed, 21 Oct 2026 07:28:00 GMT".
fn http_date(s: &str) -> Option<f64> {
    const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    let p: Vec<&str> = s.split_whitespace().collect();
    let [_, d, m, y, clock, "GMT"] = p[..] else { return None };
    let m = MONTHS.iter().position(|x| *x == m)? as i64 + 1;
    let t: Vec<i64> = clock.split(':').map(|x| x.parse().ok()).collect::<Option<_>>()?;
    let [h, min, sec] = t[..] else { return None };
    Some(((woke_net::js::days_from_civil(y.parse().ok()?, m, d.parse().ok()?) * 86_400 + h * 3600 + min * 60 + sec) * 1000) as f64)
}

/// Seconds, or a date.
pub fn retry_after(value: Option<&str>, now: f64) -> Option<f64> {
    let value = value.filter(|v| !v.is_empty())?;
    let secs = number(value);
    if secs.is_finite() && secs >= 0. {
        return Some(now + secs * 1000.);
    }
    http_date(value).or_else(|| woke_net::js::date_parse(value)).map(|at| at.max(now))
}

pub struct Options {
    /// Never closer together than this.
    pub min_gap: f64,
    /// Of each window; the rest is the browser's and other tools'.
    pub share: f64,
    /// Until the first reply says otherwise.
    pub assumed: &'static [Window],
}

const fn w(max: u32, period: u32, penalty: u32) -> Window {
    Window { max: max as f64, period: period as f64, penalty: penalty as f64 }
}

pub const STASH: Options = Options { min_gap: 2000., share: 0.6, assumed: &[w(30, 60, 60)] };
/// /api/stash, which has a limit of its own.
pub const MAP_TAB: Options = Options { min_gap: 2000., share: 0.6, assumed: &[w(15, 10, 60), w(30, 300, 300)] };
/// Tight, and shared with the player's browser.
pub const SALES: Options = Options { min_gap: 60_000., share: 0.5, assumed: &[w(5, 60, 60), w(10, 600, 120), w(15, 10_800, 3600)] };
/// The trade site's, a third of it: price checks come first.
pub const SEARCH: Options =
    Options { min_gap: 5000., share: 1. / 3., assumed: &[w(3, 5, 60), w(8, 10, 60), w(15, 60, 120), w(60, 300, 1800), w(600, 10_800, 3600)] };
pub const FETCH: Options =
    Options { min_gap: 1000., share: 1. / 3., assumed: &[w(6, 4, 10), w(12, 4, 60), w(16, 12, 60), w(100, 300, 1800), w(1000, 10_800, 3600)] };

/// Windows this long or shorter set the pace; longer ones only cap the count.
const PACE_S: f64 = 120.;

pub struct Limiter {
    opts: Options,
    windows: Vec<Window>,
    /// Hits, period and when we were told.
    reported: Vec<(f64, f64, f64)>,
    calls: Vec<f64>,
    pub blocked_until: f64,
}

impl Limiter {
    pub fn new(opts: Options) -> Self {
        Limiter { windows: opts.assumed.to_vec(), opts, reported: vec![], calls: vec![], blocked_until: 0. }
    }

    fn allowed(&self, w: &Window) -> usize {
        (w.max * self.opts.share).floor().max(1.) as usize
    }

    /// Right before sending.
    pub fn record(&mut self, now: f64) {
        self.calls.push(now);
        let longest = self.windows.iter().map(|w| w.period).fold(PACE_S, f64::max) * 1000.;
        self.calls.retain(|t| *t > now - longest);
    }

    /// With every reply, errors too.
    pub fn update(&mut self, status: u16, headers: &Headers, now: f64) {
        let rules = rules(headers);
        let windows: Vec<Window> = rules.iter().flat_map(|r| r.windows.clone()).collect();
        if !windows.is_empty() {
            self.windows = windows;
        }
        let states: Vec<[f64; 3]> = rules.into_iter().flat_map(|r| r.state).collect();
        if !states.is_empty() {
            self.reported = states.iter().map(|s| (s[0], s[1], now)).collect();
        }
        for [_, _, left] in states {
            if left > 0. {
                self.blocked_until = self.blocked_until.max(now + left * 1000.);
            }
        }
        if status == 429 {
            // Nothing said: the longest penalty we know of.
            let known = self.windows.iter().map(|w| w.penalty).fold(60., f64::max);
            let until = retry_after(header(headers, "retry-after"), now).unwrap_or(now + known * 1000.);
            self.blocked_until = self.blocked_until.max(until);
        }
    }

    /// How long to wait before the next call. 0: go now.
    pub fn delay(&self, now: f64) -> f64 {
        if self.blocked_until > now {
            return self.blocked_until - now;
        }
        let paced = self.windows.iter().filter(|w| w.period <= PACE_S);
        let gap = paced.map(|w| (w.period * 1000. / self.allowed(w) as f64).ceil()).fold(self.opts.min_gap, f64::max);
        let mut wait = self.calls.last().map_or(0., |last| (last + gap - now).max(0.));
        for w in &self.windows {
            let span = w.period * 1000.;
            let mine: Vec<f64> = self.calls.iter().copied().filter(|t| *t > now - span).collect();
            let theirs = self.reported.iter().find(|r| r.1 == w.period && r.2 > now - span);
            let hits = theirs.map_or(0., |r| r.0);
            let allowed = self.allowed(w);
            if (mine.len() as f64).max(hits) < allowed as f64 {
                continue;
            }
            // Free again when the oldest call drops out of the window. Hits we
            // didn't make are counted from when we were told.
            let frees = if mine.len() as f64 >= hits && !mine.is_empty() {
                mine.len().checked_sub(allowed).map_or(mine[0], |i| mine[i])
            } else {
                theirs.map_or(now, |r| r.2)
            };
            wait = wait.max(frees + span - now);
        }
        wait
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reply_may_name_a_date() {
        assert_eq!(retry_after(Some("Wed, 21 Oct 2026 07:28:00 GMT"), 0.), Some(1_792_567_680_000.));
        assert_eq!((retry_after(Some("30"), 5.), retry_after(Some("soon"), 5.), retry_after(None, 5.)), (Some(30_005.), None, None));
    }
}
