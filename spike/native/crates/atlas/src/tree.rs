//! Atlas tree links: pathofexile.com's, poeplanner's and poeatlasplanner's, read into
//! passives (tree.ts), and written back as pathofexile.com's.
use regex::Regex;
use std::collections::{BTreeMap, HashMap};
use std::sync::LazyLock;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Decoded {
    pub version: u32,
    pub nodes: Vec<u64>,
    /// Passive and the effect picked for it.
    pub picks: Vec<(u64, u64)>,
    /// They come by number, not in the order taken (poeatlasplanner).
    pub sorted: bool,
}
const NOT: &str = "Not a tree link";
const SHORT: &str = "Tree link is cut short";

macro_rules! re { ($name:ident, $what:expr) => { pub(crate) static $name: LazyLock<Regex> = LazyLock::new(|| Regex::new($what).expect("a fixed pattern")); }; }
pub(crate) use re;

/// As a browser reads base64: none when it isn't.
pub fn bytes(code: &str) -> Option<Vec<u8>> {
    let code = code.trim_end_matches('=');
    if code.len() % 4 == 1 { return None }
    let (mut out, mut hold, mut n) = (Vec::with_capacity(code.len() * 3 / 4), 0u32, 0);
    for c in code.bytes() {
        let v = match c { b'A'..=b'Z' => c - b'A', b'a'..=b'z' => c - b'a' + 26, b'0'..=b'9' => c - b'0' + 52, b'+' | b'-' => 62, b'/' | b'_' => 63, _ => return None };
        (hold, n) = (hold << 6 | u32::from(v), n + 6);
        if n >= 8 { n -= 8; out.push((hold >> n) as u8) }
    }
    Some(out)
}
/// A sentence's punctuation after a link isn't the link's.
pub fn trim_end(link: &str) -> &str { link.trim_end_matches(['.', ',', ';', ':', '!', '?']) }

/// Of a whole link, or the code alone.
pub fn code_of(input: &str) -> Option<&str> {
    re!(PLANNER, r"(?:^|&)p=([^&]+)");
    let t = trim_end(woke_base::text::trim(input));
    let web = t.split_once("://").filter(|(s, _)| s.starts_with(|c: char| c.is_ascii_alphabetic()) && s.chars().all(|c| c.is_ascii_alphanumeric() || "+-.".contains(c)));
    let code = match web {
        Some((_, rest)) => {
            let (rest, hash) = rest.split_once('#').unwrap_or((rest, ""));
            let rest = rest.split('?').next().unwrap_or("");
            let (host, path) = rest.split_once('/').unwrap_or((rest, ""));
            if host.contains(char::is_whitespace) { return None }
            if host.to_lowercase().ends_with("poeatlasplanner.com") && let Some(p) = PLANNER.captures(hash) {
                return p.get(1).map(|m| m.as_str()).filter(|c| c.bytes().all(|b| b.is_ascii_alphanumeric() || b"_-".contains(&b)))
            }
            path.rsplit('/').find(|p| !p.is_empty()).unwrap_or("")
        }
        None => t.split(['?', '#']).next().unwrap_or(""),
    };
    (!code.is_empty() && code.bytes().all(|b| b.is_ascii_alphanumeric() || b"_-+/=".contains(&b))).then_some(code)
}
/// GGG's: version, class, ascendancy; to 4 a byte and the passives to the end, from 5
/// counted ones, cluster ones, and from 6 the picked effects. Numbers big end first.
pub fn decode(input: &str) -> Result<Decoded, String> {
    let code = code_of(input).ok_or(NOT)?;
    let low = input.to_lowercase();
    // poeplanner's character trees share the form, not the numbers.
    if low.contains("poeplanner.com/") && !low.contains("poeplanner.com/atlas-tree/") { return Err("Not an atlas tree link".into()) }
    let b = bytes(code).ok_or(NOT)?;
    if b.len() < 7 { return Err("Tree link is too short".into()) }
    if is_planner(&b) { return planner(&b) }
    if b[0] != 0 { return if b[0] > 15 || b[1] != 0 { Err(NOT.into()) } else { little(&b) } }
    let two = |at: usize| b.get(at..at + 2).map(|x| u64::from(u16::from_be_bytes([x[0], x[1]])));
    let version = u32::from_be_bytes([b[0], b[1], b[2], b[3]]);
    let mut out = Decoded { version, ..Decoded::default() };
    if version <= 4 { out.nodes = (7..).step_by(2).map_while(two).collect(); return Ok(out) }
    let count = |at: usize| b.get(at).map_or(0, |n| usize::from(*n));
    let n = count(6);
    out.nodes = (0..n).map_while(|i| two(7 + i * 2)).collect();
    let mut at = 7 + out.nodes.len() * 2;
    at += 1 + count(at) * 2;
    if version >= 6 { out.picks = (0..count(at)).map_while(|i| Some((two(at + 3 + i * 4)?, two(at + 1 + i * 4)?))).collect() }
    Ok(out)
}
/// poeplanner.com/atlas-tree: little end first, its count at the fifth byte.
fn little(b: &[u8]) -> Result<Decoded, String> {
    let two = |at: usize| u16::from_le_bytes([b[at], b[at + 1]]);
    let count = usize::from(two(5));
    if 7 + count * 2 > b.len() { return Err(NOT.into()) }
    Ok(Decoded { version: two(0).into(), nodes: (0..count).map(|i| two(7 + i * 2).into()).collect(), ..Decoded::default() })
}
/// poeatlasplanner.com: a 2, the game's version and the data's, then numbers of seven bits a
/// byte: points and count, each passive as the step from the one before, and the picks.
fn is_planner(b: &[u8]) -> bool {
    re!(VERSION, r"^\d+\.\d+");
    let n = usize::from(b[1]);
    b[0] == 2 && n > 0 && n < 32 && VERSION.is_match(&b[2..b.len().min(2 + n)].iter().map(|c| char::from(*c)).collect::<String>())
}
fn planner(b: &[u8]) -> Result<Decoded, String> {
    let mut head = 1;
    for _ in 0..2 { head += 1 + usize::from(*b.get(head).ok_or(SHORT)?); if head > b.len() { return Err(SHORT.into()) } }
    let read = |count_first: bool| -> Result<Decoded, String> {
        let mut at = head;
        let mut next = || -> Result<u64, String> {
            let (mut x, mut shift) = (0u64, 0);
            loop {
                let c = *b.get(at).ok_or(SHORT)?;
                at += 1;
                x += u64::from(c & 127) << shift;
                shift += 7;
                if c & 128 == 0 { return Ok(x) }
                if shift > 28 { return Err(NOT.into()) }
            }
        };
        let (one, two) = (next()?, next()?);
        let count = if count_first { one } else { two };
        if count > 1024 { return Err(NOT.into()) }
        let (mut nodes, mut id) = (vec![], 0);
        for _ in 0..count { id += next()?; if id > 0xffff { return Err(NOT.into()) } nodes.push(id) }
        let mut picks = vec![];
        // None said is as good as none left.
        match next() {
            Ok(n) => for _ in 0..n { let (i, effect) = (next()?, next()?); if let Some(id) = nodes.get(i as usize) { picks.push((*id, effect)) } },
            Err(e) if at != b.len() => return Err(e),
            Err(_) if b[at - 1] & 128 != 0 => return Err(SHORT.into()),
            Err(_) => {}
        }
        if at != b.len() { return Err(NOT.into()) }
        Ok(Decoded { version: 6, nodes, picks, sorted: true })
    };
    // Both are 150 on a full tree: the order that reads it to its very end is right.
    read(false).or_else(|_| read(true))
}

/// The website's own link, version 6. Picked types go where a character's masteries do.
pub fn encode(nodes: &[u64], picks: &[(u64, u64)]) -> String {
    let mut ids: Vec<u64> = vec![];
    for n in nodes { if ids.len() < 255 && !ids.contains(n) { ids.push(*n) } }
    let picks: BTreeMap<u64, u64> = picks.iter().filter(|p| ids.contains(&p.0)).copied().collect();
    let mut b = vec![0, 0, 0, 6, 0, 0, ids.len() as u8];
    let two = |b: &mut Vec<u8>, n: u64| b.extend((n as u16).to_be_bytes());
    for id in &ids { two(&mut b, *id) }
    b.extend([0, picks.len() as u8]);
    for (node, effect) in &picks { two(&mut b, *effect); two(&mut b, *node) }
    link(&woke_base::text::base64_url(&b))
}
pub(crate) fn link(code: &str) -> String { format!("https://www.pathofexile.com/fullscreen-atlas-skill-tree/{code}") }

// ---- poeplanner's short links: only its site knows what they stand for ----

re!(SHORT_LINK, r"(?i)https?://(?:www\.)?poeplanner\.com/a/([A-Za-z0-9]{1,32})\b");
pub fn short_links(text: &str) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    for c in SHORT_LINK.captures_iter(text) { if !out.iter().any(|o| *o == c[1]) { out.push(c[1].into()) } }
    out
}
/// `codes`: what the site answered for each.
pub fn expand(text: &str, codes: &HashMap<String, String>) -> Result<String, String> {
    for id in short_links(text) {
        let fine = codes.get(&id).is_some_and(|c| (8..=8192).contains(&c.len()) && c.bytes().all(|b| b.is_ascii_alphanumeric() || b"_-+/=".contains(&b)));
        if !fine { return Err(format!("Couldn't open the poeplanner link …/a/{id}")) }
    }
    Ok(SHORT_LINK.replace_all(text, |c: &regex::Captures| format!("https://poeplanner.com/atlas-tree/{}", codes[&c[1]])).into_owned())
}

/// The same passives in the same order with the same types picked.
pub fn same(a: &str, b: &str) -> bool {
    if a == b { return true }
    let key = |t: &Decoded| { let mut p = t.picks.clone(); p.sort_unstable(); (t.nodes.clone(), p) };
    matches!((decode(a), decode(b)), (Ok(a), Ok(b)) if key(&a) == key(&b))
}
/// What `b` has over `a`, and what it lacks.
pub fn diff(a: &[u64], b: &[u64]) -> (Vec<u64>, Vec<u64>) {
    let less = |x: &[u64], y: &[u64]| x.iter().filter(|n| !y.contains(n)).copied().collect();
    (less(b, a), less(a, b))
}
