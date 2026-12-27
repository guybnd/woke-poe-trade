//! Your sold items. The site keeps the last 100, so every read is merged into
//! a file per league. Ported from main/src/woke/personal/trade-history.ts.
use super::items::{jn, s, sale_fields};
use super::run::{AppRun, Shared};
use super::{Fail, Reader, SIGNED_OUT};
use crate::files::{league_name, read_file, read_strict_text, write};
use crate::game::Game;
use crate::json::{fields, parse, rows, shown, text, utf8};
use crate::{number, spread};
use serde::Deserialize;
use serde_json::value::RawValue;
use serde_json::{Map, Value};
use std::borrow::Cow;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex};
use woke_net::http::Request;
use woke_base::sync::{Anyway, on_panic};

/// The limit is 15 calls in 3 hours, shared with your browser.
const AUTO_EVERY_MS: f64 = 30. * 60_000.;
const MANUAL_GAP_MS: f64 = 5. * 60_000.;
const MAX_SALES: usize = 5000;
const WAIT: &str = "pathofexile.com asks to wait before reading your sales again.";

#[derive(Clone, Copy, PartialEq)]
pub enum Mode {
    Manual,
    Auto,
    /// Only the file.
    Saved,
}

fn sale(e: &Value) -> Option<Value> {
    let (item, price) = (&e["item"], &e["price"]);
    let at = woke_net::js::date_parse(s(&e["time"]))?;
    let amount = Some(&price["amount"]).filter(|a| a.as_f64().is_some_and(|n| n > 0.))?;
    let currency = Some(s(&price["currency"])).filter(|c| !c.is_empty())?;
    let id = [&e["item_id"], &item["id"]].into_iter().map(s).find(|id| !id.is_empty()).filter(|_| item.is_object())?;
    let mut out = Map::new();
    out.insert("id".into(), id.into());
    out.insert("at".into(), jn(at));
    sale_fields(item, &mut out);
    out.insert("price".into(), serde_json::json!({ "amount": amount, "currency": currency }));
    Some(out.into())
}

/// A sale as it is saved: its id and time, and its text.
type Kept<'a> = (String, f64, Cow<'a, str>);

fn read_reply(body: &str) -> Option<Vec<Kept<'static>>> {
    let row = |v: &Value| {
        let v = sale(v)?;
        let at = v["at"].as_f64()?;
        Some((format!("{}|{}", s(&v["id"]), woke_net::js::num(at)), at, Cow::Owned(text(&v))))
    };
    #[derive(Deserialize)]
    struct Parts<'a> {
        #[serde(borrow)]
        result: &'a RawValue,
    }
    let parts = serde_json::from_str(body).ok().and_then(fields::<Parts>);
    if let Some(list) = parts.and_then(|p| rows(p.result.get())) {
        return Some(spread(&list, 300, |r| row(&parse(r.get().as_bytes()).ok()?)).into_iter().flatten().collect());
    }
    Some(parse(body.as_bytes()).ok()?["result"].as_array()?.iter().filter_map(row).collect())
}

#[derive(Deserialize)]
struct File<'a> {
    #[serde(borrow)]
    version: Option<&'a RawValue>,
    #[serde(borrow)]
    sales: Option<&'a RawValue>,
}

#[derive(Deserialize)]
struct Row<'a> {
    #[serde(borrow)]
    id: Option<&'a RawValue>,
    #[serde(borrow)]
    at: Option<&'a RawValue>,
}

fn ours<'a>(f: &File<'a>) -> Option<&'a str> {
    f.sales.map(RawValue::get).filter(|l| f.version.is_some_and(|v| v.get() == "1") && l.starts_with('['))
}

/// The sales of a file's text, when it is one of ours. Looked through once.
fn saved(file: &str) -> Option<Vec<&RawValue>> {
    #[derive(Deserialize)]
    struct Whole<'a> {
        #[serde(borrow)]
        version: Option<&'a RawValue>,
        #[serde(borrow)]
        sales: Vec<&'a RawValue>,
    }
    let f: Whole = serde_json::from_str(file).ok()?;
    f.version.is_some_and(|v| v.get() == "1").then_some(f.sales)
}

/// By id and time (an item sold again is another sale), newest first.
fn merge<'a>(old: &[&'a RawValue], fresh: Vec<Kept<'a>>) -> Vec<Cow<'a, str>> {
    let old = spread(old, 1000, |raw| {
        let r: Row = fields(raw).unwrap_or(Row { id: None, at: None });
        // `Number(at)`: anything may stand there in a damaged file.
        let at = crate::json::num(r.at).unwrap_or_else(|| number(r.at.and_then(|at| parse(at.get().as_bytes()).ok()).as_ref()));
        (format!("{}|{}", shown(r.id), shown(r.at)), at, Cow::Borrowed(raw.get()))
    });
    let mut place: HashMap<String, usize> = HashMap::new();
    let mut out: Vec<(f64, Cow<str>)> = vec![];
    for (key, at, row) in old.into_iter().chain(fresh) {
        match place.get(&key) {
            Some(i) => out[*i] = (at, row),
            None => {
                place.insert(key, out.len());
                out.push((at, row));
            }
        }
    }
    // Those without a time last. Told "equal" to every other, they would be no
    // order at all, and a sort may end the whole app for that.
    out.sort_by(|a, b| a.0.is_nan().cmp(&b.0.is_nan()).then(b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal)));
    out.truncate(MAX_SALES);
    out.into_iter().map(|(_, row)| row).collect()
}

fn file_text(league: &str, read_at: Option<f64>, sales: &[Cow<str>]) -> String {
    let at = read_at.map_or("null".into(), woke_net::js::num);
    format!("{{\"version\":1,\"league\":{},\"readAt\":{at},\"sales\":[{}]}}", text(&league), sales.join(","))
}

/// A file's text with the reply's error in it.
fn with_error(mut file: String, error: Option<&Fail>) -> String {
    let error = error.map_or("null".into(), |e| text(&e.json()));
    file.truncate(file.trim_end().len());
    file.pop();
    file.push_str(&format!(",\"error\":{error}}}"));
    file
}

#[derive(Default)]
struct State {
    running: Option<String>,
    /// Reads that wait for the one running: only they need its answer kept.
    waiting: usize,
    answer: Option<Result<String, String>>,
    last_fetch: f64,
}

/// Of this run of the app. The error with them: one that says "signed out"
/// makes the next read due at once.
#[derive(Default)]
pub struct Times {
    last_try: f64,
    last_auto: f64,
    error: Option<(String, Fail)>,
}

pub struct Sales {
    dir: PathBuf,
    game: Game,
    limiter: Shared,
    times: Arc<Mutex<Times>>,
    state: Mutex<State>,
    done: Condvar,
}

impl Sales {
    pub fn new(dir: PathBuf, game: Game, run: &AppRun) -> Self {
        Sales { dir, game, limiter: run.sales.clone(), times: run.times(game).sales.clone(), state: Mutex::default(), done: Condvar::new() }
    }

    fn file(&self, league: &str) -> PathBuf {
        self.dir.join(format!("{}.json", league_name(&league.into())))
    }

    /// When a call last went out: the windows hear of one after it.
    pub fn last_fetch(&self) -> f64 {
        self.state.lock().anyway().last_fetch
    }

    /// Signed in again: a read only turned away for that is due at once.
    pub fn signed_in(&self) {
        let mut t = self.times.lock().anyway();
        if t.error.as_ref().is_some_and(|(_, e)| e.kind == "signed-out") {
            *t = Times::default();
        }
    }

    fn set_error(&self, league: &str, error: Option<Fail>) {
        self.times.lock().anyway().error = error.map(|e| (league.to_string(), e));
    }

    /// The file, and this league's error unless its wait is over.
    fn reply(&self, r: &Reader, league: &str) -> String {
        let error = self.times.lock().anyway().error.clone().filter(|(l, _)| l == league).map(|(_, e)| e);
        let error = error.filter(|e| !(e.kind == "rate-limited" && e.retry_at.is_some_and(|at| at <= r.site.now())));
        // Looked through once: megabytes.
        let is_ours = |f: &String| serde_json::from_str::<File>(f).ok().and_then(|f| ours(&f)).is_some();
        let bytes = std::fs::read(self.file(league)).ok();
        let file = bytes.map(|b| String::from_utf8(b).unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into_owned())).filter(is_ours);
        with_error(file.unwrap_or_else(|| file_text(league, None, &[])), error.as_ref())
    }

    /// As JSON text. A quiet read asks the site when the last is half an hour
    /// old, Refresh when it is 5 minutes old.
    pub fn read(&self, r: &Reader, league: &str, mode: Mode) -> Result<String, String> {
        {
            let mut st = self.state.lock().anyway();
            if let Some(other) = &st.running {
                if other != league {
                    drop(st);
                    return Ok(self.reply(r, league));
                }
                st.waiting += 1;
                st = self.done.wait_while(st, |st| st.answer.is_none()).anyway();
                st.waiting -= 1;
                let answer = if st.waiting > 0 { st.answer.clone() } else { st.answer.take() };
                return answer.expect("a read that ended has an answer");
            }
            let now = r.site.now();
            let mut t = self.times.lock().anyway();
            let due = match mode {
                Mode::Saved => false,
                Mode::Auto => now - t.last_auto >= AUTO_EVERY_MS,
                Mode::Manual => now - t.last_try >= MANUAL_GAP_MS,
            };
            let wait = self.limiter.lock().anyway().delay(now);
            if !due || !r.site.live() || wait > 0. {
                // A quiet read just skips.
                if due && r.site.live() && mode == Mode::Manual {
                    t.error = Some((league.to_string(), Fail::new("rate-limited", WAIT).until(now + wait)));
                }
                drop((st, t));
                return Ok(self.reply(r, league));
            }
            // Any read counts for the quiet ones.
            (t.last_try, st.last_fetch, t.last_auto) = (now, now, now);
            st.running = Some(league.to_string());
            self.limiter.lock().anyway().record(now);
        }
        // Others wait for this one.
        let ended = on_panic(|| {
            let mut st = self.state.lock().anyway();
            (st.answer, st.running) = ((st.waiting > 0).then(|| Err(super::BROKE.into())), None);
            drop(st);
            self.done.notify_all();
        });
        let answer = self.ask(r, league);
        drop(ended);
        let mut st = self.state.lock().anyway();
        st.answer = (st.waiting > 0).then(|| answer.clone());
        st.running = None;
        drop(st);
        self.done.notify_all();
        answer
    }

    fn ask(&self, r: &Reader, league: &str) -> Result<String, String> {
        // PoE 2's trade site keeps a history of its own, in the same shape.
        let site = if self.game == Game::Poe2 { "trade2" } else { "trade" };
        let failed = |f: Fail| {
            self.set_error(league, Some(f));
            Ok(self.reply(r, league))
        };
        let reply = match r.site.send(Request::get(super::SITE, format!("/api/{site}/history/{}", woke_net::js::encode_uri_component(league)))) {
            Ok(reply) => reply,
            Err(e) => return failed(Fail::new("failed", if e.is_empty() { super::NO_ANSWER } else { &e })),
        };
        let blocked = {
            let mut l = self.limiter.lock().anyway();
            l.update(reply.status, &reply.headers, r.site.now());
            l.blocked_until
        };
        if !r.site.live() {
            return Ok(self.reply(r, league));
        }
        match reply.status {
            200 => {}
            // This call's 403 says nothing about the login.
            401 | 300..=399 if !reply.only_this => {
                self.set_error(league, Some(Fail::new("signed-out", SIGNED_OUT)));
                r.login_lost();
                return Ok(self.reply(r, league));
            }
            429 => return failed(Fail::new("rate-limited", WAIT).until(blocked)),
            n => {
                r.site.log(&format!("warn [trade-history] HTTP {n}"));
                let none = format!("pathofexile.com has no trade history for {league}.");
                return failed(Fail::new("failed", if n == 400 { none } else { format!("pathofexile.com answered {n}.") }));
            }
        }
        let Some(fresh) = read_reply(&reply.body) else { return failed(Fail::new("failed", "pathofexile.com's reply wasn't trade history.")) };
        let file = self.file(league);
        // A file that can't be read right now stops this: the sales in it that
        // the site no longer has would be gone.
        let add = |old: Vec<&RawValue>| {
            let next = file_text(league, Some(r.site.now()), &merge(&old, fresh));
            write(&file, &next).map(|_| next)
        };
        let kept = read_file(&file).and_then(|bytes| {
            let old = utf8(bytes.unwrap_or_default());
            if let Some(sales) = saved(&old) {
                return add(sales);
            }
            // Missing, damaged, or not ours: with all care.
            let old = read_strict_text(&file)?.unwrap_or_default();
            add(saved(&old).unwrap_or_default())
        });
        match kept {
            Ok(next) => {
                self.set_error(league, None);
                Ok(with_error(next, None))
            }
            Err(e) => {
                r.site.log(&format!("warn [trade-history] couldn't save: Error: {e}"));
                Err("Couldn't save the sales file. Try again in a moment.".into())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Rows without a time stay, at the end, and no order of them ends the app.
    #[test]
    fn a_sale_without_a_time_is_kept() {
        let row = |n: usize| if n % 3 == 0 { format!(r#"{{"id":"x{n}"}}"#) } else { format!(r#"{{"id":"x{n}","at":{}}}"#, n * 7919 % 1009) };
        let list = format!("[{}]", (0..900).map(row).collect::<Vec<_>>().join(","));
        let out = merge(&rows(&list).unwrap(), vec![]);
        assert_eq!(out.len(), 900);
        let at: Vec<Option<f64>> = out.iter().map(|r| parse(r.as_bytes()).unwrap()["at"].as_f64()).collect();
        assert!(at[..600].iter().all(Option::is_some) && at[..600].is_sorted_by(|a, b| a >= b));
        assert!(at[600..].iter().all(Option::is_none));
    }
}
