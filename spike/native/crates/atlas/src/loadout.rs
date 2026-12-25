//! What a strategy's maps take: Threads and other items, what they cost, and what its tree says
//! about them (loadout.ts, thread-art.ts, totals.ts, guide.ts).
use crate::model::Model;
use crate::strategies::{Strategy, THREAD_TYPES, SLOTS, MOST};
use crate::tree::{re, trim_end};
use indexmap::IndexMap;
use regex::Regex;
use std::collections::BTreeMap;
use std::sync::LazyLock;
use woke_base::text::{locale_cmp, trim, utf16};
use woke_net::prices::list::Item;
use woke_net::prices::lookup::{ASSUMED_LEVEL, wombgift_level};

#[derive(Clone, Debug, PartialEq)]
pub struct Thread { pub kind: String, pub count: u32 }

#[derive(Clone, Debug, PartialEq)]
pub struct Cost { pub count: u32, pub name: String }
/// "4x Vaal Orb", "Orb of Alchemy x2", "2 Chaos Orbs", "Orb of Scouring".
pub fn costs(text: &str) -> Vec<Cost> {
    re!(BEFORE, r"(?i)^(\d+)\s*[x×]?\s+(.+)$");
    re!(AFTER, r"(?i)^(.+?)\s*[x×]\s*(\d+)$");
    text.split(['\n', ';']).filter_map(|raw| {
        let line = trim(bare(raw));
        if line.is_empty() { return None }
        let (n, name) = BEFORE.captures(line).map(|c| (c[1].to_string(), c[2].to_string())).or_else(|| AFTER.captures(line).map(|c| (c[2].to_string(), c[1].to_string()))).unwrap_or(("1".into(), line.into()));
        Some(Cost { count: n.parse::<u32>().unwrap_or(99).clamp(1, 99), name: trim(&name).into() }).filter(|c| !c.name.is_empty())
    }).collect()
}
/// Without a list's bullet.
fn bare(line: &str) -> &str { line.trim_start_matches(|c: char| woke_base::text::is_space(c) || "-*•·".contains(c)) }

/// poe.ninja's row for each: its very name, else its plural or a near name among currency and the like.
pub fn priced<'a>(all: &[Cost], items: &'a [Item]) -> Vec<Option<&'a Item>> {
    let find = |want: &str| {
        let mut named = items.iter().filter(|i| i.name.to_lowercase() == want);
        let first = named.next()?;
        // Wombgifts go by level: what a map drops counts.
        Some(std::iter::once(first).chain(named).filter(|i| wombgift_level(&i.name, ASSUMED_LEVEL).as_deref() == Some(&*i.variant)).last().unwrap_or(first))
    };
    let near = |want: &str| {
        let kind = |i: &&Item| { let k = i.kind.to_lowercase(); ["currency", "scarab", "fragment", "thread", "essence", "oil", "fossil", "catalyst"].iter().any(|w| k.contains(w)) };
        items.iter().filter(kind).filter(|i| { let n = i.name.to_lowercase(); n.contains(want) || want.contains(&n) }).min_by_key(|i| utf16(&i.name).abs_diff(utf16(want)))
    };
    all.iter().map(|c| { let want = c.name.to_lowercase(); find(&want).or_else(|| find(want.strip_suffix('s').unwrap_or(&want))).or_else(|| near(&want)) }).collect()
}
/// Once poe.ninja lists them ("Breach Thread").
pub fn thread_item<'a>(kind: &str, items: &'a [Item]) -> Option<&'a Item> {
    let kind = kind.to_lowercase();
    items.iter().find(|i| { let n = i.name.to_lowercase(); n.contains("thread") && n.contains(&kind) })
}
/// One map's price in chaos; none when nothing it takes has one.
pub fn map_cost(costs_text: &str, threads: &[Thread], items: &[Item]) -> Option<f64> {
    let all = costs(costs_text);
    let of = priced(&all, items).into_iter().zip(&all).filter_map(|(i, c)| Some(i?.chaos * f64::from(c.count)))
        .chain(threads.iter().filter_map(|t| Some(thread_item(&t.kind, items)?.chaos * f64::from(t.count)))).collect::<Vec<_>>();
    (!of.is_empty()).then(|| of.iter().sum())
}

/// It changes how many Thread types a map takes, and how many of each.
const ONE_TYPE: &str = "Unwavering Vision";
pub fn cap(m: Option<&Model>, taken: &[u64]) -> (u32, bool) {
    let one = m.is_some_and(|m| taken.iter().any(|id| m.node(*id).is_some_and(|n| n.name == ONE_TYPE)));
    (if one { MOST + 2 } else { MOST }, one)
}
/// What the tree and the Threads don't agree on.
pub fn warnings(m: Option<&Model>, taken: &[u64], threads: &[Thread]) -> Vec<String> {
    let (cap, one) = cap(m, taken);
    let mut out = vec![];
    if one && threads.iter().any(|t| t.kind != threads[0].kind) { out.push(format!("{ONE_TYPE} allows one Thread type")) }
    if threads.iter().any(|t| t.count > cap) { out.push(format!("More than {cap} of one Thread")) }
    if let Some(m) = m && let used = taken.iter().filter(|t| **t != m.start).count() && used > m.points { out.push(format!("{} over the {} points", used - m.points, m.points)) }
    out
}

/// What stands for a Thread type until poe.ninja has the items' own art: another item's picture
/// (a name) or one of the app's (a path), a sign for when that is missing, and its edge's colour.
pub struct ThreadArt { pub item: &'static str, pub sign: char, pub edge: u32 }
pub fn thread_art(kind: &str) -> ThreadArt {
    let (item, sign, edge) = match kind {
        "Breach" => ("Breach Ring", '\u{f256}', 0xb05cff), "Ritual" => ("Ritual Splinter", '\u{f1ce}', 0xd0403a), "Ultimatum" => ("Ultimatum Scarab", '\u{f6d9}', 0xd6b25a), "Expedition" => ("Exotic Coinage", '\u{f14e}', 0xe0a43a),
        "Incursion" => ("/images/incursion.png", '\u{f6d9}', 0x5fb2a8), "Abyss" => ("Abyss Scarab", '\u{f06e}', 0x6fb04a), "Bestiary" => ("Bestiary Scarab", '\u{f1b0}', 0xe06a3a), "Blight" => ("Clear Oil", '\u{f043}', 0x5fb04a),
        "Betrayal" => ("/images/veiled.png", '\u{f21b}', 0x8a9ad8), "Legion" => ("Timeless Karui Splinter", '\u{f3ed}', 0xc49a52), _ => ("", '\u{f111}', 0x5a4c36),
    };
    ThreadArt { item, sign, edge }
}
/// Each type once, in the strategy's order.
pub fn thread_counts(all: &[Thread]) -> Vec<Thread> {
    let mut out: Vec<Thread> = vec![];
    for t in all.iter().filter(|t| t.count > 0) { match out.iter_mut().find(|o| o.kind == t.kind) { Some(o) => o.count += t.count, None => out.push(t.clone()) } }
    out
}

// ---- what the tree adds up to ----

/// Passives on the paths between wheels.
pub const GENERAL: &str = "General";
#[derive(Clone, Debug, PartialEq)]
pub struct Total { pub text: String, pub ids: Vec<u64> }
/// A line cut at its amounts: those before "%" or after "+". Tiers and ranges stay as written.
fn amounts(line: &str) -> (Vec<&str>, Vec<f64>) {
    let (b, digits) = (line.as_bytes(), |mut i: usize| { while line.as_bytes().get(i).is_some_and(u8::is_ascii_digit) { i += 1 } i });
    let (mut parts, mut values, mut from, mut i) = (vec![], vec![], 0, 0);
    while i < b.len() {
        if !b[i].is_ascii_digit() { i += 1; continue }
        let mut end = digits(i);
        if b.get(end) == Some(&b'.') && digits(end + 1) > end + 1 { end = digits(end + 1) }
        if i > 0 && b[i - 1] == b'+' || b.get(end) == Some(&b'%') { parts.push(&line[from..i]); values.push(line[i..end].parse().unwrap_or(0.)); (from, i) = (end, end) } else { i += 1 }
    }
    parts.push(&line[from..]);
    (parts, values)
}
/// Each stat added up over the passives that give it, by mechanic, the one with most lines first.
/// `picks`: the type picked for a passive.
pub fn totals(m: &Model, taken: &[u64], picks: &BTreeMap<u64, u64>) -> Vec<(String, Vec<Total>)> {
    let mut sums: IndexMap<(&str, Vec<String>), (Vec<f64>, Vec<u64>)> = IndexMap::new();
    for id in taken.iter().filter(|id| m.takes(**id)) {
        let Some(n) = m.node(*id) else { continue };
        let kind = m.mechanic.get(id).map_or(GENERAL, |k| k);
        let pick = m.variant(*id, picks.get(id).copied()).map(|v| v.text.as_str());
        let lines: Vec<String> = if !m.variants.contains_key(id) { n.stats.clone() }
            // One whose stat is all in the type reads as the type's own lines.
            else if n.stats.is_empty() { pick.map_or_else(|| vec!["No type picked".into()], |p| p.split(" / ").map(Into::into).collect()) }
            else { n.stats.iter().map(|s| format!("{s}: {}", pick.unwrap_or("no type picked"))).collect() };
        for line in lines {
            let line = line.split('\n').enumerate().map(|(i, l)| if i == 0 { woke_base::text::trim_end(l) } else { trim(l) }).collect::<Vec<_>>().join(" ");
            let (parts, values) = amounts(&line);
            let (sum, ids) = sums.entry((kind, parts.into_iter().map(Into::into).collect())).or_insert_with(|| (vec![0.; values.len()], vec![]));
            for (s, v) in sum.iter_mut().zip(values) { *s += v }
            if !ids.contains(id) { ids.push(*id) }
        }
    }
    let mut by: IndexMap<&str, Vec<Total>> = IndexMap::new();
    for ((kind, parts), (values, ids)) in sums {
        let text = parts.iter().enumerate().map(|(i, p)| match values.get(i) { Some(v) => format!("{p}{}", woke_base::num::half_up(v * 10.) / 10.), None => p.clone() }).collect();
        by.entry(kind).or_default().push(Total { text, ids });
    }
    let mut out: Vec<(String, Vec<Total>)> = by.into_iter().map(|(k, v)| (k.into(), v)).collect();
    out.sort_by(|a, b| (a.0 == GENERAL).cmp(&(b.0 == GENERAL)).then(b.1.len().cmp(&a.1.len())).then_with(|| locale_cmp(&a.0, &b.0)));
    out
}
pub fn filtered(all: &[(String, Vec<Total>)], typed: &str) -> Vec<(String, Vec<Total>)> {
    let q = trim(typed).to_lowercase();
    if q.is_empty() { return all.to_vec() }
    all.iter().map(|(k, rows)| (k.clone(), if k.to_lowercase().contains(&q) { rows.clone() } else { rows.iter().filter(|r| r.text.to_lowercase().contains(&q)).cloned().collect() })).filter(|g| !g.1.is_empty()).collect()
}

// ---- a guide's text ----

re!(TREE, r#"(?i)https?://(?:www\.)?(?:pathofexile\.com/(?:fullscreen-)?atlas-skill-tree/[^\s)"']+|poeplanner\.com/[^\s)"']+|poeatlasplanner\.com/[^\s)"']+)"#);
/// A tree's address in a text.
pub fn tree_in(text: &str) -> &str { TREE.find(text).map_or("", |m| trim_end(m.as_str())) }
/// Copied from a guide, a video's description or a forum post: the tree's link, Threads, what each
/// map takes, the map device, a map regex, a name, and the rest as notes.
pub fn read_guide(text: &str) -> Strategy {
    static THREAD: LazyLock<Regex> = LazyLock::new(|| Regex::new(&format!(r"(?i)^(?:(\d+)\s*[x×]?\s+)?({})\s+Threads?(?:\s*[x×]\s*(\d+))?$", THREAD_TYPES.join("|"))).expect("a fixed pattern"));
    re!(DEVICE, r"(?i)\b(map device|kirac|atlas memor|memory|sextant|omen|altar|eldritch|maven'?s invitation|delirium orb|map craft|alch|chisel|scour|vaal orb|8.?mod)");
    re!(SEARCH, r#"^"[^"]*!?[^"]*"(\s+"[^"]*")*$"#);
    re!(TAKES, r"^\d+\s*[x×]?\s+[A-Z][A-Za-z0-9_' -]{2,40}$");
    let mut s = Strategy { tree: tree_in(text).into(), ..Strategy::default() };
    let (mut takes, mut device, mut notes) = (vec![], vec![], vec![]);
    for line in text.split('\n').map(trim).filter(|l| !l.is_empty()) {
        let clean = bare(line);
        if TREE.is_match(line) && TREE.replace(clean, "").bytes().filter(|b| b.is_ascii_alphanumeric() || *b == b'_').count() < 15 { continue }
        if s.regex.is_empty() && SEARCH.is_match(clean) { s.regex = clean.into(); continue }
        if let Some(c) = THREAD.captures(clean) {
            let kind = THREAD_TYPES.iter().find(|t| t.eq_ignore_ascii_case(&c[2])).expect("one of them");
            let count = c.get(1).or(c.get(3)).map_or(1, |n| n.as_str().parse().unwrap_or(MOST + 2)).clamp(1, MOST + 2);
            if s.threads.len() < SLOTS && !s.threads.iter().any(|t| t.kind == *kind) { s.threads.push(Thread { kind: (*kind).into(), count }) }
            continue
        }
        if clean.to_lowercase().contains("scarab") || TAKES.is_match(clean) { takes.push(clean) }
        else if DEVICE.is_match(clean) { device.push(clean) }
        else if s.name.is_empty() && utf16(clean) <= 60 && !clean.contains("http://") && !clean.contains("https://") { s.name = clean.trim_end_matches([':', '#']).into() }
        else { notes.push(clean) }
    }
    if s.name.is_empty() { s.name = "Imported strategy".into() }
    (s.costs, s.device, s.notes) = (takes.join("\n"), device.join("\n"), notes.join("\n"));
    s
}
