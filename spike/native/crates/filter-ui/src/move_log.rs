//! The log of price moves (move-log.ts): each item that went to another step
//! by its price, and each one you kept. One small file per day, read when you
//! open that day, and an index of how many moved each day. Slow: off the
//! window's thread.
use crate::store::Disk;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::io;
use std::sync::Mutex;
use woke_loot::Str;
use woke_loot::step_hold::{PriceReview, StepMove};
use woke_net::js::civil_from_days;
use woke_panel::chart::local;

/// Days kept in the index per league: a long league and some.
const LOG_DAYS: usize = 200;
const INDEX: &str = "move-log.json";
/// One reader or writer at a time, whoever asks.
static TURN: Mutex<()> = Mutex::new(());

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Who { Auto, You, Kept }
/// `f` and `t`: the step it showed at and the one it moved to (or would have).
/// `a` and `b`: the price it counted at and the new one, in chaos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Logged { pub k: Str, pub n: Str, pub c: Str, pub f: u8, pub t: u8, pub a: f64, pub b: f64, pub w: Who, pub at: f64 }
impl Logged {
    pub fn moved(m: &StepMove, w: Who, at: f64) -> Logged { Logged { k: m.key.clone(), n: m.name.clone(), c: m.cat.as_str().into(), f: m.from, t: m.to, a: m.was, b: m.live, w, at } }
    pub fn answered(m: &PriceReview, w: Who, at: f64) -> Logged { Logged { k: m.key.clone(), n: m.name.clone(), c: m.cat.as_str().into(), f: m.from, t: m.to, a: m.was, b: m.live, w, at } }
}
/// A day's counts: up, down, kept.
pub type Count = [u32; 3];
type Leagues = BTreeMap<String, BTreeMap<String, Count>>;
type Day = BTreeMap<String, Vec<Logged>>;

/// The local day a time falls on: 2026-12-22.
pub fn day_of(at: f64) -> String {
    let (y, m, d) = civil_from_days((local(at) / 86_400_000.).floor() as i64);
    format!("{y:04}-{m:02}-{d:02}")
}
fn file(day: &str) -> String { format!("move-log-{day}.json") }
fn is_day(s: &str) -> bool { s.len() == 10 && s.bytes().enumerate().all(|(i, b)| if i == 4 || i == 7 { b == b'-' } else { b.is_ascii_digit() }) }
pub fn count(moves: &[Logged]) -> Count {
    moves.iter().fold([0; 3], |mut n, m| { n[if m.w == Who::Kept { 2 } else if m.t > m.f { 0 } else { 1 }] += 1; n })
}

/// A file that's there but can't be read is an error: nothing is written over it.
fn strict(disk: &Disk, name: &str) -> io::Result<Value> {
    match std::fs::read_to_string(disk.dir.join(name)) {
        Ok(t) => serde_json::from_str(&t).map_err(io::Error::other),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Value::Null),
        Err(e) => Err(e),
    }
}
fn read_index(disk: &Disk) -> io::Result<Leagues> {
    let v = strict(disk, INDEX)?;
    Ok(v["leagues"].as_object().into_iter().flatten().map(|(l, days)| {
        (l.clone(), days.as_object().into_iter().flatten().filter(|(d, _)| is_day(d)).filter_map(|(d, n)| Some((d.clone(), serde_json::from_value(n.clone()).ok()?))).collect())
    }).collect())
}
fn read_day(disk: &Disk, day: &str) -> io::Result<Day> {
    let v = strict(disk, &file(day))?;
    Ok(v.as_object().into_iter().flatten().filter_map(|(l, list)| Some((l.clone(), list.as_array()?.iter().filter_map(|m| serde_json::from_value(m.clone()).ok()).collect()))).collect())
}
fn put_day(disk: &Disk, day: &str, d: &Day) -> io::Result<()> { disk.turn(&file(day)).write(&serde_json::to_string(d)?) }
/// Writes the index; days past `LOG_DAYS` leave it and their files.
fn commit(disk: &Disk, mut index: Leagues, league: &str) -> io::Result<()> {
    while index.get(league).is_some_and(|d| d.len() > LOG_DAYS) {
        let Some((day, _)) = index.get_mut(league).and_then(|d| d.pop_first()) else { break };
        if index.values().any(|l| l.contains_key(&day)) {
            let mut d = read_day(disk, &day)?;
            d.remove(league);
            put_day(disk, &day, &d)?;
        } else if let Err(e) = std::fs::remove_file(disk.dir.join(file(&day))) && e.kind() != io::ErrorKind::NotFound { return Err(e) }
    }
    disk.turn(INDEX).write(&json!({ "v": 1, "leagues": index }).to_string())
}

pub fn append(disk: &Disk, league: &str, moves: &[Logged]) -> io::Result<()> {
    if moves.is_empty() { return Ok(()) }
    let _turn = TURN.lock().unwrap();
    let mut index = read_index(disk)?;
    let mut by_day: BTreeMap<String, Vec<&Logged>> = BTreeMap::new();
    for m in moves { by_day.entry(day_of(m.at)).or_default().push(m) }
    for (day, list) in by_day {
        let mut d = read_day(disk, &day)?;
        let had = d.entry(league.into()).or_default();
        // A move made again after a quit before its hold was saved: logged once.
        let last: HashMap<Str, (Who, u8, u8)> = had.iter().map(|m| (m.k.clone(), (m.w, m.f, m.t))).collect();
        let before = had.len();
        had.extend(list.into_iter().filter(|m| m.w != Who::Auto || last.get(&m.k) != Some(&(Who::Auto, m.f, m.t))).cloned());
        if had.len() == before { continue }
        let n = count(had);
        put_day(disk, &day, &d)?;
        index.entry(league.into()).or_default().insert(day, n);
    }
    commit(disk, index, league)
}
/// Takes moves back out (Undo of an answer): by item and time.
pub fn remove(disk: &Disk, league: &str, moves: &[Logged]) -> io::Result<()> {
    if moves.is_empty() { return Ok(()) }
    let _turn = TURN.lock().unwrap();
    let mut index = read_index(disk)?;
    let gone = |m: &Logged| moves.iter().any(|x| x.k == m.k && x.at == m.at && x.w == m.w);
    for day in moves.iter().map(|m| day_of(m.at)).collect::<HashSet<_>>() {
        let mut d = read_day(disk, &day)?;
        let list = d.entry(league.into()).or_default();
        list.retain(|m| !gone(m));
        let n = count(list);
        put_day(disk, &day, &d)?;
        index.entry(league.into()).or_default().insert(day, n);
    }
    commit(disk, index, league)
}
/// The days of a league with moves, newest first.
pub fn days(disk: &Disk, league: &str) -> Vec<(String, Count)> {
    let _turn = TURN.lock().unwrap();
    read_index(disk).unwrap_or_default().remove(league).unwrap_or_default().into_iter().rev().filter(|(_, n)| n.iter().sum::<u32>() > 0).collect()
}
/// A day's moves in a league, newest first.
pub fn day(disk: &Disk, league: &str, day: &str) -> Vec<Logged> {
    let _turn = TURN.lock().unwrap();
    let mut out = read_day(disk, day).unwrap_or_default().remove(league).unwrap_or_default();
    out.reverse();
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use woke_loot::tuning::Game;

    const NOW: f64 = 1_766_400_000_000.;
    const DAY: f64 = 86_400_000.;
    fn disk(name: &str) -> Disk {
        let dir = std::env::temp_dir().join(format!("woke-move-log-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        Disk::new(&dir, Game::Poe1)
    }
    fn m(k: &str, f: u8, t: u8, w: Who, at: f64) -> Logged { Logged { k: k.into(), n: k.into(), c: "orbs".into(), f, t, a: 1., b: 9., w, at } }

    #[test]
    fn an_automatic_move_is_logged_once_and_undo_takes_yours_out() {
        let d = disk("once");
        append(&d, "L", &[m("a", 1, 2, Who::Auto, NOW), m("b", 3, 2, Who::Auto, NOW)]).unwrap();
        append(&d, "L", &[m("a", 1, 2, Who::Auto, NOW + 5.)]).unwrap();
        let (yours, kept) = (m("c", 1, 4, Who::You, NOW + 6.), m("d", 1, 4, Who::Kept, NOW + 7.));
        append(&d, "L", &[yours.clone(), kept]).unwrap();
        assert_eq!(days(&d, "L"), [(day_of(NOW), [2, 1, 1])]);
        remove(&d, "L", &[yours]).unwrap();
        assert_eq!(days(&d, "L"), [(day_of(NOW), [1, 1, 1])]);
        assert_eq!(day(&d, "L", &day_of(NOW)).iter().map(|m| m.k.as_str()).collect::<Vec<_>>(), ["d", "b", "a"]);
        assert!(days(&d, "Other").is_empty());
        let _ = std::fs::remove_dir_all(&d.dir);
    }
    #[test]
    fn old_days_go_with_their_files() {
        let d = disk("old");
        let list: Vec<Logged> = (0..LOG_DAYS + 2).map(|i| m("a", 1, 2, Who::You, NOW + i as f64 * DAY)).collect();
        append(&d, "L", &list).unwrap();
        assert_eq!(days(&d, "L").len(), LOG_DAYS);
        assert!(!d.dir.join(file(&day_of(NOW))).exists());
        assert!(d.dir.join(file(&day_of(NOW + 2. * DAY))).exists());
        let _ = std::fs::remove_dir_all(&d.dir);
    }
    #[test]
    fn a_file_that_cant_be_read_is_left_alone() {
        let d = disk("broken");
        std::fs::create_dir_all(&d.dir).unwrap();
        std::fs::write(d.dir.join(INDEX), "{broken").unwrap();
        assert!(append(&d, "L", &[m("a", 1, 2, Who::Auto, NOW)]).is_err());
        assert_eq!(std::fs::read_to_string(d.dir.join(INDEX)).unwrap(), "{broken");
        let _ = std::fs::remove_dir_all(&d.dir);
    }
}
