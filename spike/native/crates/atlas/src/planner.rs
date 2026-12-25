//! Two other sites' atlas links, read into pathofexile.com's (planner-link.ts,
//! hypostasis.ts). Both can leave the passives' numbers out: a walk through the tree from
//! its start, each one's neighbours by number, says of each that it meets whether it's
//! taken, and goes on through those. So such a link means something only on its own tree.
use crate::model::Model;
use crate::tree::{bytes, encode, link, re, trim_end};
use regex::Regex;
use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

const LOADING: &str = "The atlas tree data is still loading. Try again in a moment.";
/// A passive and which of its types.
type Item = (u64, Option<usize>);

fn written(m: &Model, items: &[Item]) -> Option<String> {
    let nodes: Vec<u64> = items.iter().map(|i| i.0).collect();
    let picks: Vec<(u64, u64)> = items.iter().filter_map(|(id, v)| Some((*id, m.variants.get(id)?.get((*v)?)?.effect))).collect();
    (!nodes.is_empty()).then(|| encode(&nodes, &picks))
}
/// Every link of `all` in the text through `to`, a sentence's punctuation after one left there.
fn swap(all: &Regex, text: &str, to: impl Fn(&str) -> Result<String, String>) -> Result<String, String> {
    let (mut out, mut at) = (String::new(), 0);
    for m in all.find_iter(text) {
        let link = trim_end(m.as_str());
        out += &text[at..m.start()];
        out += &to(link)?;
        at = m.start() + link.len();
    }
    Ok(out + &text[at..])
}

// ---- atlas-blush-beta.vercel.app, "Atlas Tree Planner" ----

/// The site's tree is an older export (looked at 26 November 2026): it lacks these two, which
/// sit in the walk and shift every bit after them. A walk one bit out still reads as a tree, so
/// the site's own is tried first; when it moves to GGG's newer one, empty this.
pub const LACKS: [u64; 2] = [27261, 53484];

/// A 0xa1, a bit for each passive the walk meets, then three for the type of each taken one
/// that has types. None: it doesn't fit this tree. `skip`: not on the tree it was made on.
fn compact(m: &Model, b: &[u8], skip: &[u64]) -> Option<Vec<Item>> {
    let is = |i: usize| b.get(i >> 3).is_some_and(|b| b >> (7 - (i & 7)) & 1 == 1);
    let last = (8..b.len() * 8).rev().find(|i| is(*i));
    let (mut at, mut seen, mut order) = (8, HashSet::from([m.start]), vec![m.start]);
    let mut i = 0;
    while i < order.len() {
        for id in m.next_by_number(order[i]) {
            if skip.contains(&id) || !seen.insert(id) { continue }
            if is(at) { order.push(id) }
            at += 1;
            if at > b.len() * 8 + 4096 { return None }
        }
        i += 1;
    }
    let mut out: Vec<Item> = order.into_iter().map(|id| (id, None)).collect();
    for (id, v) in &mut out {
        let Some(types) = m.variants.get(id) else { continue };
        let x = (0..3).fold(0, |x, k| x * 2 + usize::from(is(at + k)));
        at += 3;
        if x >= types.len() { return None }
        *v = Some(x);
    }
    out.remove(0);
    (last.is_none_or(|l| at > l) && (1..=255).contains(&out.len())).then_some(out)
}
/// "id,id.v".
fn listed(m: &Model, list: &str) -> Option<String> {
    let mut want: HashMap<u64, Option<usize>> = HashMap::new();
    for part in list.split(',').filter(|p| !p.is_empty()) {
        let mut bits = part.split('.');
        let Some(id) = bits.next().and_then(|i| i.parse().ok()).filter(|id| m.takes(*id)) else { continue };
        want.insert(id, bits.next().and_then(|v| v.parse().ok()));
    }
    written(m, &m.joined(|id| want.contains_key(&id)).into_iter().map(|id| (id, want[&id])).collect::<Vec<_>>())
}
pub fn planner_link(m: &Model, url: &str) -> Option<String> {
    let hash = trim_end(url.split_once('#').map_or(url, |h| h.1));
    if hash.is_empty() { return None }
    if hash.bytes().all(|b| b.is_ascii_digit() || b".,".contains(&b)) { return listed(m, hash) }
    if !hash.bytes().all(|b| b.is_ascii_alphanumeric() || b"_-".contains(&b)) { return None }
    let b = bytes(hash)?;
    match b.first()? {
        0xa1 if b.len() > 1 => written(m, &compact(m, &b, &LACKS).or_else(|| compact(m, &b, &[]))?),
        // GGG's own code.
        0 if b.len() >= 7 => Some(link(hash)),
        _ => None,
    }
}

// ---- hypostasis.faith ----

const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
/// Of the code, before the walk.
const SUM: usize = 4;
/// The site takes no more.
const MOST: usize = 150;

fn sum(items: &[Item]) -> String {
    let mut all = items.to_vec();
    all.sort_by_key(|i| i.0);
    let said = all.iter().map(|(id, v)| v.map_or_else(|| id.to_string(), |v| format!("{id}:{v}"))).collect::<Vec<_>>().join(",");
    let h = said.bytes().fold(0x811c_9dc5u32, |h, b| (h ^ u32::from(b)).wrapping_mul(0x0100_0193));
    let h = h >> 24 ^ h;
    (0..SUM).map(|i| char::from(LETTERS[(h >> (6 * (SUM - 1 - i)) & 63) as usize])).collect()
}
/// A bit for each the walk meets; a taken one with types is followed by its pick, 0 for none, in
/// as few bits as hold it.
fn short(m: &Model, code: &str) -> Option<Vec<Item>> {
    if code.len() < SUM { return None }
    let bits: Vec<bool> = code.bytes().skip(SUM).map(|c| LETTERS.iter().position(|l| *l == c)).collect::<Option<Vec<_>>>()?.into_iter().flat_map(|x| (0..6).rev().map(move |b| x >> b & 1 == 1)).collect();
    let mut at = 0;
    let mut read = |n: u32| (0..n).fold(0usize, |x, _| { let b = bits.get(at) == Some(&true); at += 1; x * 2 + usize::from(b) });
    let (mut out, mut seen, mut to_go): (Vec<Item>, _, _) = (vec![], HashSet::from([m.start]), vec![m.start]);
    let mut i = 0;
    while i < to_go.len() {
        for id in m.next_by_number(to_go[i]) {
            if !seen.insert(id) || read(1) == 0 { continue }
            let types = m.variants.get(&id).map_or(0, Vec::len);
            let x = if types > 0 { read(usize::BITS - types.leading_zeros()) } else { 0 };
            if x > types { return None }
            out.push((id, x.checked_sub(1)));
            to_go.push(id);
        }
        i += 1;
    }
    (!out.is_empty() && !bits.iter().skip(at).any(|b| *b) && sum(&out) == code[..SUM]).then_some(out)
}
pub fn hypostasis_link(m: &Model, url: &str) -> Option<String> {
    re!(CODE, r"#t=([A-Za-z0-9_-]+)");
    re!(LIST, r"#s=([0-9,:]+)");
    if let Some(c) = CODE.captures(url) { return written(m, &short(m, &c[1])?) }
    // Only what joins the start: an old link's islands are left out.
    let list = LIST.captures(url)?;
    let all: Vec<Item> = list[1].split(',').filter_map(|p| { let mut b = p.split(':'); Some((b.next()?.parse().ok()?, b.next().and_then(|v| v.parse().ok()))) }).filter(|i| m.takes(i.0)).take(MOST).collect();
    let want: HashSet<u64> = all.iter().map(|i| i.0).collect();
    let near: HashSet<u64> = m.joined(|id| want.contains(&id)).into_iter().collect();
    written(m, &all.into_iter().filter(|i| near.contains(&i.0)).collect::<Vec<_>>())
}

/// Both sites' links in a text as pathofexile.com's, or why not.
pub fn rewrite(text: &str, m: Option<&Model>) -> Result<String, String> {
    re!(PLANNER, r#"(?i)https?://atlas-blush-beta\.vercel\.app/[^\s)"']*"#);
    re!(HYPOSTASIS, r#"(?i)https?://(?:www\.)?hypostasis\.faith/[^\s)"']*"#);
    re!(PAGE, r"(?i)^https?://(?:www\.)?hypostasis\.faith/atlas/(?:data\.html|index\.html)?(?:\?[^#]*)?#[st]=[A-Za-z0-9_,:-]+$");
    re!(TREE, r"#[st]=");
    let text = swap(&HYPOSTASIS, text, |url| {
        if url.to_lowercase().contains("/ruthless.html") { return Err("That hypostasis.faith link is a Ruthless atlas tree; only the normal tree can be imported.".into()) }
        if !TREE.is_match(url) { return Err("That hypostasis.faith link has no tree in it (pick passives there first, then copy the link).".into()) }
        if !PAGE.is_match(url) { return Err("That hypostasis.faith link isn't one of its atlas tree pages.".into()) }
        hypostasis_link(m.ok_or(LOADING)?, url).ok_or_else(|| "That hypostasis.faith link doesn't fit this league's atlas tree (made on an older tree, or cut short).".into())
    })?;
    swap(&PLANNER, &text, |url| {
        if url.split_once('#').is_none_or(|h| h.1.is_empty()) { return Err("That atlas planner link has no tree in it (pick passives there first, then copy the link).".into()) }
        planner_link(m.ok_or(LOADING)?, url).ok_or_else(|| "That atlas planner link doesn't fit this league's atlas tree (made on another tree, or cut short).".into())
    })
}
