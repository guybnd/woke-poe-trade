//! Shared builds: links from the sites PoB imports from, and PoB codes, which
//! are base64url(zlib(xml)). Ported from main/src/woke/pob-builds.ts.
use crate::disk::lossy;
use crate::launch::{POE2, has_root};
use crate::text::trim;
use regex::Regex;
use std::sync::{Arc, LazyLock, mpsc};
use std::time::Duration;
use woke_net::http::{Request, Transport};

/// The sites builds come from, for the app's list of sites it may ask.
pub const HOSTS: [&str; 9] = ["pobb.in", "pastebin.com", "pastebinp.com", "maxroll.gg", "api.pob.codes", "poe.ninja", "rentry.co", "poedb.tw", "poe2db.tw"];

const ID: &str = "([a-z0-9_-]+)";
const WORD: &str = "([a-z0-9_]+)";
type Rule = (Regex, &'static str, &'static str, &'static str);
/// A page's address, then where its code is: host, path before the id, path after.
fn rules(poe2: bool) -> &'static [Rule] {
    static RULES: LazyLock<[Vec<Rule>; 2]> = LazyLock::new(|| [false, true].map(|poe2| {
        let ninja: (&str, &str, &str, &str, &str) = if poe2 { (r"poe2?\.ninja/(?:poe2/)?pob/", WORD, "poe.ninja", "/poe2/pob/raw/", "") } else { (r"poe\.ninja/(?:poe1/)?pob/", WORD, "poe.ninja", "/poe1/pob/raw/", "") };
        let maxroll = if poe2 { (r"maxroll\.gg/poe2/pob/", ID, "maxroll.gg", "/poe2/api/pob/", "") } else { (r"maxroll\.gg/poe/pob/", ID, "maxroll.gg", "/poe/api/pob/", "") };
        let db = if poe2 { (r"poe2db\.tw/pob/", ID, "poe2db.tw", "/pob/", "/raw") } else { (r"poedb\.tw/pob/", ID, "poedb.tw", "/pob/", "/raw") };
        [
            (r"pobb\.in/(?:u/[^/]+/)?", ID, "pobb.in", "/pob/", ""), (r"pastebin\.com/(?:raw/)?", WORD, "pastebin.com", "/raw/", ""), (r"pastebinp\.com/(?:raw/)?", WORD, "pastebinp.com", "/raw/", ""),
            maxroll, (r"pob\.codes/b/", ID, "api.pob.codes", "/", "/raw"), ninja, (r"rentry\.co/", WORD, "rentry.co", "/paste/", "/raw"), db,
        ].map(|(page, id, host, before, after)| (Regex::new(&format!(r"^(?i)https?://(?:www\.)?{page}{id}/?$")).unwrap(), host, before, after)).into()
    }));
    &RULES[poe2 as usize]
}

/// Links as they're pasted: often without https://, or with a ?query. A code
/// never has a dot, so it can't look like one.
fn link(s: &str) -> String {
    static BARE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(?i)(?:www\.)?[a-z0-9_-]+(?:\.[a-z0-9_-]+)*\.[a-z]{2,}/\S*$").unwrap());
    let s = trim(s);
    let s = if BARE.is_match(s) { format!("https://{s}") } else { s.to_string() };
    if is_link(&s) { s.split(['?', '#']).next().unwrap_or("").into() } else { s }
}
fn is_link(s: &str) -> bool { ["http://", "https://"].iter().any(|h| s.get(..h.len()).is_some_and(|s| s.eq_ignore_ascii_case(h))) }

/// Where a link's code is: host and path.
pub fn raw(input: &str, poe2: bool) -> Option<(&'static str, String)> {
    let link = link(input);
    rules(poe2).iter().find_map(|(re, host, before, after)| Some((*host, format!("{before}{}{after}", &re.captures(&link)?[1]))))
}

// Solved Exile has its own format, and no PoB code behind its links.
const SOLVED_LINK: &str = "Solved Exile links don't carry a PoB code. On the build's page press Share, then Copy build code, and paste that here";
const SOLVED_CODE: &str = "That's Solved Exile's own code, not a PoB code. On the build's page press Share, then Copy build code, and paste that here";

/// The code itself, downloaded when it's a link.
pub fn code(input: &str, poe2: bool, http: Option<&Arc<dyn Transport>>) -> Result<String, String> {
    static SOLVED: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(?i)(?:https?://)?(?:[a-z0-9_-]+\.)*solvedexile\.com(?:[/?#]|$)").unwrap());
    let input = trim(input);
    if SOLVED.is_match(input) { return Err(SOLVED_LINK.into()) }
    let Some((host, path)) = raw(input, poe2) else {
        if !is_link(&link(input)) { return Ok(input.into()) }
        let sites = if poe2 { "pobb.in, poe.ninja, maxroll, pob.codes, poe2db, pastebin, rentry" } else { "pobb.in, poe.ninja, maxroll, pob.codes, pastebin, rentry, poedb" };
        return Err(format!("That site isn't one PoB imports from ({sites}); paste the code instead"));
    };
    let http = http.ok_or("Failed to fetch")?.clone();
    let (tell, told) = mpsc::channel();
    std::thread::spawn(move || tell.send(http.send(&Request::get(host, path).with("User-Agent", "woke-poe-trade"))));
    // Shorter than the page's own wait, so the player sees which site it was.
    let res = told.recv_timeout(Duration::from_secs(15)).map_err(|_| format!("{host} stopped answering. Try again later."))??;
    if !res.ok() { return Err(format!("Couldn't download the build ({})", res.status)) }
    Ok(lossy(res.body))
}

/// A build's XML from its code, or its file's own text. Each game takes only
/// its own PoB's builds: the other can't open them.
pub fn decode(code: &str, poe2: bool) -> Result<String, String> {
    const NOT: &str = "That code is not a Path of Building build";
    let text = trim(code);
    if text.starts_with("SEB1:") || text.strip_prefix("U0VCM").is_some_and(|r| r.starts_with(|c| matches!(c, 'Q'..='Z' | 'a'..='f'))) { return Err(SOLVED_CODE.into()) }
    let xml = if text.starts_with('<') {
        // Not another file of PoB's, such as its settings.
        if !has_root(text, "Build") { return Err(NOT.into()) }
        text.to_string()
    } else {
        inflate(&base64(text), MAX_XML).map(lossy).ok_or(NOT)?
    };
    if !xml.contains("<PathOfBuilding") { return Err(NOT.into()) }
    match (poe2, has_root(&xml, POE2.root)) {
        (true, false) => Err("That's a Path of Exile 1 build: PoE 2's Path of Building can't open it".into()),
        (false, true) => Err("That's a PoE 2 build: switch to PoE 2 to import it, as PoE 1's Path of Building can't open it".into()),
        _ => Ok(xml),
    }
}
/// Real builds are a few hundred kB; a made up code could unpack to anything.
const MAX_XML: usize = 256 << 20;

/// Both alphabets; whatever else is in it is skipped.
fn base64(s: &str) -> Vec<u8> {
    let (mut out, mut bits, mut have) = (Vec::with_capacity(s.len() * 3 / 4), 0u32, 0);
    for b in s.bytes() {
        let v = match b { b'A'..=b'Z' => b - b'A', b'a'..=b'z' => b - b'a' + 26, b'0'..=b'9' => b - b'0' + 52, b'+' | b'-' => 62, b'/' | b'_' => 63, _ => continue };
        bits = bits << 6 | v as u32;
        have += 6;
        if have >= 8 { have -= 8; out.push((bits >> have) as u8) }
    }
    out
}

/// None: broken, cut short, or bigger than `max`.
pub fn inflate(data: &[u8], max: usize) -> Option<Vec<u8>> {
    use flate2::{Decompress, FlushDecompress, Status};
    let mut z = Decompress::new(true);
    let mut out = Vec::with_capacity((data.len() * 8).clamp(4096, max));
    loop {
        let (was_in, was_out) = (z.total_in(), z.total_out());
        match z.decompress_vec(&data[was_in as usize..], &mut out, FlushDecompress::None).ok()? {
            Status::StreamEnd => return Some(out),
            _ if out.len() == out.capacity() => {
                if out.len() >= max { return None }
                out.reserve(out.len().min(max - out.len()));
            }
            _ if z.total_in() == was_in && z.total_out() == was_out => return None,
            _ => {}
        }
    }
}
