//! The seed finder: every seed of a jewel in one socket, ranked by the stats you want
//! (timeless/find.ts). Several threads share the seeds, so it's done between two frames.
use super::engine::{Change, Jewel, KINDS, Kind, Made, Row, Timeless, Walk};
use regex::Regex;
use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;
use std::sync::atomic::{AtomicU32, Ordering};
use woke_base::num::half_up;
use woke_net::client::number_text;

/// A stat a seed can put on a passive, however it does it.
#[derive(Clone, Debug)]
pub struct Stat {
    /// Its stats' names: what a want is saved under.
    pub key: String,
    /// The new passive's, when it's always the same one.
    pub name: String,
    pub lines: Vec<String>,
    pub kinds: Vec<Kind>,
    pub icon: Option<usize>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Want { pub key: String, /** What one passive with it is worth, at the top roll any can have. */ pub weight: f64, /** Every seed listed has it. */ pub must: bool }

fn key_of(t: &Timeless, r: &Row) -> String { r.stats.iter().map(|s| &*t.stats[s.0]).collect::<Vec<_>>().join("+") }
/// The kinds of passive whose stats depend on the seed.
pub fn seeded(t: &Timeless, jewel: Jewel) -> Vec<Kind> {
    let one = |rows: &[usize]| matches!(rows, [r] if t.rows[*r].stats.iter().all(|s| s.1 == s.2));
    let rule = jewel.rule();
    KINDS.into_iter().filter(|k| match k {
        Kind::Keystone => false,
        Kind::Ascendancy => rule.walks,
        // Which of the two a notable gets is the seed's too.
        Kind::Notable => { let mut rows = vec![]; if rule.replaces_notables() { rows.extend_from_slice(t.pool_rows(jewel, *k, false)) } if !rule.replaces_every_notable() { rows.extend_from_slice(t.pool_rows(jewel, *k, true)) } !one(&rows) }
        _ => !one(t.pool_rows(jewel, *k, !rule.replaces_small(*k))),
    }).collect()
}
fn rows_of<'a>(t: &'a Timeless, jewel: Jewel, k: Kind) -> impl Iterator<Item = usize> + 'a { t.pool_rows(jewel, k, false).iter().chain(t.pool_rows(jewel, k, true)).copied() }

pub fn options(t: &Timeless, jewel: Jewel) -> Vec<Stat> {
    let mut out: Vec<Stat> = vec![];
    for kind in seeded(t, jewel) {
        for r in rows_of(t, jewel, kind).map(|r| &t.rows[r]) {
            // Might and Legacy of the Vaal have no stat of their own, only the additions.
            if r.stats.is_empty() || r.lines.is_empty() { continue }
            let (key, name) = (key_of(t, r), r.name.as_deref().unwrap_or(""));
            match out.iter_mut().find(|o| o.key == key) {
                None => out.push(Stat { key, name: name.into(), lines: r.lines.clone(), kinds: vec![kind], icon: r.icon }),
                Some(o) => { o.lines = widest(&o.lines, &r.lines); if !o.kinds.contains(&kind) { o.kinds.push(kind) } if o.name != name { o.name.clear() } }
            }
        }
    }
    out
}
macro_rules! re { ($p:literal) => {{ static R: LazyLock<Regex> = LazyLock::new(|| Regex::new($p).expect("a fixed pattern")); &*R }} }
/// One stat's text on two kinds of passive, "+(9-12) to maximum Life" and "+(21-30)", as the range over both.
fn widest(a: &[String], b: &[String]) -> Vec<String> {
    let number = re!(r"\(([0-9.]+)-([0-9.]+)\)|[0-9.]+");
    let (a_text, b_text) = (a.join("\n"), b.join("\n"));
    if number.replace_all(&a_text, "#") != number.replace_all(&b_text, "#") { return a.to_vec() }
    let span = |c: &regex::Captures| { let n = |i: usize| c.get(i).map_or(f64::NAN, |m| m.as_str().parse().unwrap_or(f64::NAN)); if c.get(1).is_some() { (n(1), n(2)) } else { (n(0), n(0)) } };
    let mut other = number.captures_iter(&b_text);
    number.replace_all(&a_text, |c: &regex::Captures| {
        let (x, y) = (span(c), other.next().map(|o| span(&o)).unwrap_or((f64::NAN, f64::NAN)));
        let (lo, hi) = (x.0.min(x.1).min(y.0).min(y.1), x.0.max(x.1).max(y.0).max(y.1));
        if lo == hi { c[0].to_string() } else { format!("({}-{})", number_text(lo), number_text(hi)) }
    }).split('\n').map(Into::into).collect()
}

/// The best roll of a stat is its biggest: "(15-20)% reduced" is held as -20 to -15.
fn ends(s: &(usize, i32, i32)) -> (f64, f64) { let (a, b) = (f64::from(s.1.abs()), f64::from(s.2.abs())); (a.min(b), a.max(b)) }
/// The best roll of each of a stat's numbers on any passive that can have it. None: it's always the same.
fn best_of(rows: &[&Row]) -> Vec<Option<f64>> {
    let n = rows.first().map_or(0, |r| r.stats.len());
    (0..n).map(|i| {
        let all = rows.iter().filter_map(|r| r.stats.get(i)).map(ends);
        let (lo, hi) = all.fold((f64::INFINITY, 0f64), |(lo, hi), e| (lo.min(e.0), hi.max(e.1)));
        (lo != hi).then_some(hi)
    }).collect()
}
/// The rolls as a share of the best ones, over the stats that roll.
fn part(rolls: &[i32], best: &[Option<f64>]) -> f64 {
    let (mut sum, mut n) = (0., 0);
    for (v, top) in rolls.iter().zip(best) { if let Some(top) = top { sum += f64::from(v.abs()) / top; n += 1 } }
    if n > 0 { sum / f64::from(n) } else { 1. }
}
/// "(7-12)% increased Fire Damage" with its roll in place of the range. A range goes to the
/// stat whose ends fit it best, since the text can list them in another order and show one
/// at a fraction of its size (per minute as per second).
pub fn rolled_lines(t: &Timeless, made: &Made, c: &Change) -> Vec<String> {
    let row = &t.rows[c.row];
    let mut left: Vec<(f64, f64, f64)> = row.stats.iter().zip(made.rolls(c)).filter(|(s, _)| s.2 > s.1).map(|(s, v)| { let (lo, hi) = ends(s); (lo, hi, f64::from(v.abs())) }).collect();
    row.lines.iter().map(|l| re!(r"\((-?)([0-9.]+)-(-?)([0-9.]+)\)").replace_all(l, |m: &regex::Captures| {
        if left.is_empty() { return m[0].to_string() }
        let n = |i: usize| m[i].parse::<f64>().unwrap_or(f64::NAN);
        let (x, y) = (n(2).min(n(4)), n(2).max(n(4)));
        let off = |r: &(f64, f64, f64)| (r.0 / r.1 - x / y).abs() + if r.1 == y { 0. } else { 0.001 };
        let mut best = 0;
        for i in 1..left.len() { if off(&left[i]) < off(&left[best]) { best = i } }
        let (_, hi, v) = left.remove(best);
        format!("{}{}", if m[1].is_empty() { &m[3] } else { &m[1] }, number_text(half_up(v * y / hi * 10.) / 10.))
    }).into_owned()).collect()
}

// ---- the scan ----

pub struct Ask<'a> {
    pub jewel: Jewel,
    pub socket: u32,
    /// The passives that count. An Abyss jewel changes those of them its seed reaches.
    pub nodes: &'a [u32],
    /// The wanted stats' keys.
    pub keys: &'a [String],
    /// Zorath's jewel: your ascendancy. Each seed also changes one of its notables, which counts when it's among `nodes`.
    pub ascendancy: Option<&'a str>,
}
#[derive(Clone, Copy, Debug)]
pub struct Hit { /** Its place in the keys. */ pub want: u8, pub node: u32, /** How good the roll is, 0 to 1. Two of the stat on one passive add up. */ pub part: f64 }
/// Each seed's hits; those with none are left out.
#[derive(Default)]
pub struct Scan { hits: Vec<Hit>, /** A seed's place in the jewel's range, and where its hits are. */ seeds: Vec<(u32, u32, u32)>, /** The keys' own rows. */ wanted: HashMap<usize, u8> }
impl Scan {
    fn hits_at(&self, s: &(u32, u32, u32)) -> &[Hit] { &self.hits[s.1 as usize..s.2 as usize] }
    pub fn len(&self) -> usize { self.seeds.len() }
    pub fn is_empty(&self) -> bool { self.seeds.is_empty() }
    pub fn hits(&self, s: &Seed) -> &[Hit] { &self.hits[s.from as usize..s.to as usize] }
    /// What the seed gives a passive for one want, with its rolls filled in.
    pub fn lines(&self, t: &Timeless, jewel: Jewel, seed: u32, h: &Hit) -> Vec<String> {
        let mut made = Made::default();
        t.make(jewel, h.node, seed, &mut made);
        made.all().filter(|c| self.wanted.get(&c.row) == Some(&h.want)).flat_map(|c| rolled_lines(t, &made, c)).collect()
    }
}
/// None when `now` is another number than at the start: the answer is no longer wanted.
pub fn scan(t: &Timeless, ask: &Ask, now: &AtomicU32) -> Option<Scan> {
    let (rule, mine) = (ask.jewel.rule(), now.load(Ordering::Relaxed));
    let mut wanted: HashMap<usize, u8> = HashMap::new();
    let mut rows: Vec<Vec<&Row>> = ask.keys.iter().map(|_| vec![]).collect();
    // Only kinds of passive that can give a wanted stat are worked out.
    let mut kinds: HashSet<Kind> = HashSet::new();
    for kind in seeded(t, ask.jewel) {
        for r in rows_of(t, ask.jewel, kind) {
            let row = &t.rows[r];
            let Some(at) = ask.keys.iter().rposition(|k| *k == key_of(t, row)).filter(|_| !row.stats.is_empty()) else { continue };
            wanted.insert(r, at as u8);
            rows[at].push(row);
            kinds.insert(kind);
        }
    }
    let best: Vec<Vec<Option<f64>>> = rows.iter().map(|r| best_of(r)).collect();
    let mut had = HashSet::new();
    let (asc, nodes): (Vec<_>, Vec<_>) = ask.nodes.iter().filter(|id| had.insert(**id)).filter_map(|id| Some((*id, t.kind_for(ask.jewel, *id)?))).filter(|(_, k)| kinds.contains(k)).partition(|n| n.1 == Kind::Ascendancy);
    let ascendancy = ask.ascendancy.filter(|_| !asc.is_empty());
    if nodes.is_empty() && ascendancy.is_none() { return Some(Scan { wanted, ..Scan::default() }) }
    let scope: HashMap<u32, Kind> = nodes.iter().copied().collect();
    let part_of = |from: u32, to: u32| -> Option<Scan> {
        let (mut out, mut made, mut walk) = (Scan::default(), Made::default(), Walk::default());
        for at in from..to {
            if at % 64 == 0 && now.load(Ordering::Relaxed) != mine { return None }
            let (seed, first) = (rule.seed(at), out.hits.len());
            let mut look = |id: u32, kind: Kind| {
                if !t.make_kind(ask.jewel, id, kind, seed, &mut made) { return }
                let own = out.hits.len();
                for c in made.all() {
                    let Some(want) = wanted.get(&c.row) else { continue };
                    let part = part(made.rolls(c), &best[usize::from(*want)]);
                    match out.hits[own..].iter_mut().find(|h| h.want == *want) { Some(h) => h.part += part, None => out.hits.push(Hit { want: *want, node: id, part }) }
                }
            };
            if rule.spreads {
                t.spread(ask.socket, seed, &mut walk);
                for id in &walk.reached { if let Some(k) = scope.get(id) { look(*id, *k) } }
            } else { for (id, k) in &nodes { look(*id, *k) } }
            if let Some(id) = ascendancy.and_then(|a| t.ascendancy_pick(a, seed)).filter(|id| asc.iter().any(|a| a.0 == *id)) { look(id, Kind::Ascendancy) }
            if out.hits.len() > first { out.seeds.push((at, first as u32, out.hits.len() as u32)) }
        }
        Some(out)
    };
    // Not every core: the game is being played.
    let threads = std::thread::available_parallelism().map_or(1, |n| (n.get() as u32 / 2).clamp(1, 4));
    let each = rule.seeds().div_ceil(threads);
    let parts: Vec<Option<Scan>> = std::thread::scope(|s| {
        let part_of = &part_of;
        let all: Vec<_> = (0..threads).map(|i| s.spawn(move || part_of(i * each, ((i + 1) * each).min(rule.seeds())))).collect();
        all.into_iter().map(|h| h.join().unwrap_or_else(|e| std::panic::resume_unwind(e))).collect()
    });
    let mut out = Scan { wanted: HashMap::new(), ..Scan::default() };
    for p in parts { let p = p?; let by = out.hits.len() as u32; out.hits.extend(p.hits); out.seeds.extend(p.seeds.iter().map(|s| (s.0, s.1 + by, s.2 + by))) }
    out.wanted = wanted;
    Some(out)
}

// ---- the order ----

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Seed { pub seed: u32, pub score: f64, from: u32, to: u32 }
#[derive(Default)]
pub struct Ranked {
    /// Every seed that gives something and has every must, best first.
    pub seeds: Vec<Seed>,
    /// Your own, whether or not it's among them, with its rank when it is: 1 is best.
    pub mine: Option<(Option<usize>, Seed)>,
}
pub fn rank(jewel: Jewel, found: &Scan, wants: &[Want], mine: Option<u32>, keep: impl Fn(u32) -> bool) -> Ranked {
    let rule = jewel.rule();
    let of = |s: &(u32, u32, u32)| {
        let score: f64 = found.hits_at(s).iter().fold(0., |n, h| n + wants.get(usize::from(h.want)).map_or(0., |w| w.weight) * h.part);
        Seed { seed: rule.seed(s.0), score: half_up(score * 10.) / 10., from: s.1, to: s.2 }
    };
    let musts: Vec<u8> = wants.iter().enumerate().filter(|w| w.1.must).map(|w| w.0 as u8).collect();
    let mut seeds: Vec<Seed> = found.seeds.iter().filter(|s| musts.iter().all(|m| found.hits_at(s).iter().any(|h| h.want == *m)) && keep(rule.seed(s.0))).map(of).collect();
    // Ties: more passives first, then the lower seed, so the order never jumps.
    seeds.sort_unstable_by(|a, b| b.score.total_cmp(&a.score).then((b.to - b.from).cmp(&(a.to - a.from))).then(a.seed.cmp(&b.seed)));
    let mine = mine.map(|mine| {
        let at = (mine - rule.min) / rule.step;
        let own = found.seeds.binary_search_by_key(&at, |s| s.0).map_or(Seed { seed: mine, score: 0., from: 0, to: 0 }, |i| of(&found.seeds[i]));
        // Seeds that score the same share a rank.
        (seeds.iter().any(|s| s.seed == mine).then(|| seeds.partition_point(|s| s.score > own.score) + 1), own)
    });
    Ranked { seeds, mine }
}
