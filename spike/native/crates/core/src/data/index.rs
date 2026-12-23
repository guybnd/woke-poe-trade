//! Finds a line by the fnv1a hash of a name, as today's *.index.bin files do.
//! Built from the text when it loads: the files hold string offsets, which are
//! not byte offsets past a non-ASCII name, and building takes a few milliseconds.

use serde::Deserialize;
use std::borrow::Cow;
use std::collections::{HashMap, HashSet};

/// Pairs of hash and line start, sorted by hash.
pub struct Index(Box<[(u32, u32)]>);

const FNV_START: u32 = 2_166_136_261;

fn add(hash: u32, text: &str) -> u32 {
    text.bytes().fold(hash, |h, b| (h ^ u32::from(b)).wrapping_mul(16_777_619))
}

pub fn hash(text: &str) -> u32 {
    add(FNV_START, text)
}

pub fn hash_item(namespace: &str, name: &str) -> u32 {
    add(add(hash(namespace), "::"), name)
}

impl Index {
    fn new(mut rows: Vec<(u32, u32)>) -> Index {
        // Stable, as JavaScript's sort is: the order of equal hashes matters below.
        rows.sort_by_key(|row| row.0);
        Index(rows.into())
    }

    /// The same search as dataBinarySearch, step by step: when lines share a
    /// hash (two stats with one ref), it has to land on the same one.
    pub fn find(&self, hash: u32) -> Option<usize> {
        let (mut left, mut right) = (0, self.0.len());
        while left < right {
            let mid = (left + right - 1) / 2;
            let (at, start) = self.0[mid];
            if at < hash {
                left = mid + 1;
            } else if at > hash {
                right = mid;
            } else {
                return Some(start as usize);
            }
        }
        None
    }

    pub fn bytes(&self) -> usize {
        size_of_val(&*self.0)
    }
}

fn lines(text: &str) -> impl Iterator<Item = (u32, &str)> {
    let mut start = 0;
    text.split_inclusive('\n').map(move |line| {
        let at = start;
        start += line.len();
        (at as u32, line)
    })
}

/// Items by name and by reference name.
pub fn of_items(ndjson: &str) -> Result<(Index, Index), serde_json::Error> {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Line<'a> {
        #[serde(borrow)]
        name: Cow<'a, str>,
        #[serde(borrow)]
        ref_name: Cow<'a, str>,
        namespace: &'a str,
    }
    let (mut names, mut refs, mut seen) = (Vec::new(), Vec::new(), HashSet::new());
    for (start, line) in lines(ndjson) {
        let item: Line = serde_json::from_str(line)?;
        let name = hash_item(item.namespace, &item.name);
        let ref_name = hash_item(item.namespace, &item.ref_name);
        // Items of one name follow each other; the index has the first.
        if seen.insert((item.namespace, item.ref_name)) {
            names.push((name, start));
            refs.push((ref_name, start));
        }
    }
    Ok((Index::new(names), Index::new(refs)))
}

/// Stats by reference text and by wording.
pub fn of_stats(ndjson: &str) -> Result<(Index, Index), serde_json::Error> {
    #[derive(Deserialize)]
    struct Matcher<'a> {
        #[serde(borrow)]
        string: Cow<'a, str>,
        #[serde(borrow, default)]
        advanced: Option<Cow<'a, str>>,
    }
    #[derive(Deserialize)]
    struct Line<'a> {
        #[serde(borrow, default, rename = "ref")]
        ref_: Cow<'a, str>,
        #[serde(borrow, default)]
        matchers: Vec<Matcher<'a>>,
        #[serde(borrow, default)]
        stats: Vec<Line<'a>>,
    }
    let (mut refs, mut matchers) = (Vec::new(), Vec::new());
    // The plain wording of a matcher that has an advanced one finds it too,
    // unless another line has that wording. None: two lines share it.
    let mut plain: HashMap<u32, Option<u32>> = HashMap::new();
    for (start, line) in lines(ndjson) {
        let line: Line = serde_json::from_str(line)?;
        let stats = if line.stats.is_empty() { std::slice::from_ref(&line) } else { &line.stats };
        for stat in stats {
            refs.push((hash(&stat.ref_), start));
            for m in &stat.matchers {
                let advanced = m.advanced.as_deref().filter(|a| !a.is_empty());
                matchers.push((hash(advanced.unwrap_or(&m.string)), start));
                if advanced.is_some_and(|a| a != m.string) {
                    plain
                        .entry(hash(&m.string))
                        .and_modify(|seen| *seen = seen.filter(|&s| s == start))
                        .or_insert(Some(start));
                }
            }
        }
    }
    let taken: HashSet<u32> = matchers.iter().map(|m| m.0).collect();
    matchers.extend(
        plain.into_iter().filter_map(|(h, start)| Some((h, start?))).filter(|(h, _)| !taken.contains(h)),
    );
    Ok((Index::new(refs), Index::new(matchers)))
}
