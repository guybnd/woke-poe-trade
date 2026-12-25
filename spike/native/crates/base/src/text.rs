//! Text as JavaScript and today's app have it.

/// JavaScript's whitespace (`\s`, `trim`).
pub fn is_space(c: char) -> bool { (c.is_whitespace() && c != '\u{85}') || c == '\u{feff}' }
/// `s.trim()`.
pub fn trim(s: &str) -> &str { s.trim_matches(is_space) }
/// `s.trimEnd()`.
pub fn trim_end(s: &str) -> &str { s.trim_end_matches(is_space) }
/// `s.trimStart()`.
pub fn trim_start(s: &str) -> &str { s.trim_start_matches(is_space) }

/// `s.length`: UTF-16 units.
pub fn utf16(s: &str) -> usize { s.encode_utf16().count() }
/// `s.slice(0, n)`, but never half an emoji.
pub fn cut(s: &str, n: usize) -> &str {
    let mut left = n;
    let end = s.char_indices().find(|(_, c)| {
        let wide = c.len_utf16();
        let over = wide > left;
        left = left.saturating_sub(wide);
        over
    });
    end.map_or(s, |(i, _)| &s[..i])
}
/// The first letter large, the rest as it is.
pub fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
}
/// A file's bytes as text, as Node reads them: what isn't UTF-8 becomes the replacement character.
pub fn lossy(bytes: Vec<u8>) -> String { String::from_utf8(bytes).unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into_owned()) }

/// A line of the game's data as a player may read it. The game marks some that
/// aren't finished "DNT" (do not translate): "DNT Deals 10% more Damage per
/// active wall", "[DNT] Danced with Death is a ...". Those are in the game, so
/// only the mark goes. None: nothing to read is left, or the line is unused.
pub fn finished(line: &str) -> Option<&str> {
    let t = trim_start(line);
    let Some(rest) = t.strip_prefix('[').unwrap_or(t).strip_prefix("DNT") else { return Some(line) };
    if rest.starts_with('-') { return None }
    // "DNTs" is a word.
    if rest.starts_with(|c: char| c.is_alphanumeric()) { return Some(line) }
    Some(trim(rest.strip_prefix(']').unwrap_or(rest))).filter(|t| !t.is_empty() && *t != "Description")
}

/// A league or an id as a file name: short words with spaces.
pub fn safe_name(s: &str) -> String {
    let mut name = String::new();
    'all: for c in s.chars() {
        let ok = c.is_ascii_alphanumeric() || matches!(c, '_' | ' ' | '.' | '-');
        for _ in 0..if ok { 1 } else { c.len_utf16() } {
            if name.len() == 80 { break 'all }
            name.push(if ok { c } else { '_' });
        }
    }
    // "." and ".." would point at the folder itself or the one above it.
    if name.chars().all(|c| c == '.') { "_".into() } else { name }
}

/// JavaScript cuts text between the two halves of an emoji without a word, and
/// writes the half as "\ud83d" in JSON, which serde refuses: "\ufffd" here.
pub fn halves_out(json: &str) -> String {
    let b = json.as_bytes();
    let code = |at: usize| -> Option<u32> {
        if b.get(at..at + 2)? != b"\\u" { return None }
        u32::from_str_radix(json.get(at + 2..at + 6)?, 16).ok()
    };
    let (mut out, mut from, mut i) = (String::with_capacity(json.len()), 0, 0);
    while i < b.len() {
        if b[i] != b'\\' { i += 1; continue }
        match code(i) {
            Some(0xd800..=0xdbff) if matches!(code(i + 6), Some(0xdc00..=0xdfff)) => i += 12,
            Some(0xd800..=0xdfff) => {
                out.push_str(&json[from..i]);
                out.push_str("\\ufffd");
                i += 6;
                from = i;
            }
            _ => i += 2,
        }
    }
    out.push_str(&json[from..]);
    out
}

/// `(n >>> 0).toString(36)`.
pub fn base36(mut n: u32) -> String {
    let mut out = vec![];
    loop {
        out.push(char::from_digit(n % 36, 36).expect("a digit"));
        n /= 36;
        if n == 0 { return out.into_iter().rev().collect() }
    }
}

fn sixes(bytes: &[u8], last: [u8; 2], fill: bool) -> String {
    const ABC: &[u8; 62] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let n = chunk.iter().fold(0u32, |n, b| n << 8 | u32::from(*b)) << (8 * (3 - chunk.len()));
        for i in 0..4 {
            let at = (n >> (18 - 6 * i) & 63) as usize;
            if i <= chunk.len() { out.push(char::from(if at < 62 { ABC[at] } else { last[at - 62] })) } else if fill { out.push('=') }
        }
    }
    out
}
pub fn base64(bytes: &[u8]) -> String { sixes(bytes, *b"+/", true) }
/// For links and codes: `-` and `_`, and nothing at the end.
pub fn base64_url(bytes: &[u8]) -> String { sixes(bytes, *b"-_", false) }

/// Both alphabets; whatever else is in it is skipped.
pub fn from_base64(s: &str) -> Vec<u8> {
    let (mut out, mut bits, mut have) = (Vec::with_capacity(s.len() * 3 / 4), 0u32, 0);
    for b in s.bytes() {
        let v = match b { b'A'..=b'Z' => b - b'A', b'a'..=b'z' => b - b'a' + 26, b'0'..=b'9' => b - b'0' + 52, b'+' | b'-' => 62, b'/' | b'_' => 63, _ => continue };
        bits = bits << 6 | u32::from(v);
        have += 6;
        if have >= 8 { have -= 8; out.push((bits >> have) as u8) }
    }
    out
}

/// Text for a Windows call, with its end.
#[cfg(windows)]
pub fn wide(s: impl AsRef<std::ffi::OsStr>) -> Vec<u16> { std::os::windows::ffi::OsStrExt::encode_wide(s.as_ref()).chain([0]).collect() }

// ---- localeCompare -----------------------------------------------------------
// ICU's root order for the characters item names use: spaces and marks before
// digits before letters, accents only as a tie-break, then lower before upper.

fn primary(c: char) -> (u16, u8, u8) {
    let (base, accent) = match c {
        'ö' => ('o', 1),
        'Ö' => ('O', 1),
        'ó' => ('o', 2),
        'á' => ('a', 4),
        'é' => ('e', 1),
        'è' => ('e', 2),
        'ä' => ('a', 1),
        'ü' => ('u', 1),
        'û' => ('u', 2),
        'í' => ('i', 1),
        'ñ' => ('n', 1),
        'â' => ('a', 2),
        'ā' => ('a', 3),
        _ => (c, 0),
    };
    const MARKS: &str = "\t\n\r _-–—,;:!?.'‘’\"“”()[]{}@*/\\&#%`´^¯¨°©®+±÷×<=>|~$";
    let p = if base.is_ascii_alphabetic() {
        1000 + (base.to_ascii_lowercase() as u16)
    } else if base.is_ascii_digit() {
        500 + base as u16
    } else if let Some(i) = MARKS.chars().position(|m| m == base) {
        i as u16 + 1
    } else {
        2000u16.saturating_add((base as u32).min(60000) as u16)
    };
    (p, accent, base.is_ascii_uppercase() as u8)
}

pub fn locale_cmp(a: &str, b: &str) -> std::cmp::Ordering {
    let by = |pick: fn((u16, u8, u8)) -> u16| a.chars().map(|c| pick(primary(c))).cmp(b.chars().map(|c| pick(primary(c))));
    by(|k| k.0).then_with(|| by(|k| k.1 as u16)).then_with(|| by(|k| k.2 as u16))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lengths_and_cuts_count_as_javascript() {
        assert_eq!((utf16("a😀"), cut("a😀b", 2), cut("a😀b", 3), cut("ab", 9)), (3, "a", "a😀", "ab"));
        assert_eq!((trim("\u{feff} a \u{a0}\n"), trim("\u{85}a")), ("a", "\u{85}a"));
        assert_eq!((capital("élan vital"), capital("")), ("Élan vital".into(), String::new()));
    }
    #[test]
    fn the_games_unfinished_lines() {
        assert_eq!(finished("DNT Deals 10% more Damage per active wall"), Some("Deals 10% more Damage per active wall"));
        assert_eq!(finished("[DNT] Hits with [Parry]"), Some("Hits with [Parry]"));
        for none in ["DNT Description", "[DNT]", "DNT-UNUSED Blasphemy has no Reservation", "[DNT-UNUSED] Howl"] { assert_eq!(finished(none), None, "{none}") }
        for same in ["", "Deals 5 Damage", "DNTs"] { assert_eq!(finished(same), Some(same)) }
    }
    #[test]
    fn names_as_today() {
        assert_eq!(safe_name("Mirage HC (PL1)/x"), "Mirage HC _PL1__x");
        assert_eq!((safe_name(".."), safe_name(""), safe_name("a.b")), ("_".into(), "_".into(), "a.b".into()));
        assert_eq!(safe_name(&"é".repeat(90)).len(), 80);
    }
    #[test]
    fn half_an_emoji_goes() {
        assert_eq!(halves_out(r#"{"a":"x\ud83d","b":"\ud83d\ude00\\ud83d"}"#), r#"{"a":"x\ufffd","b":"\ud83d\ude00\\ud83d"}"#);
    }
    #[test]
    fn numbers_as_letters() {
        assert_eq!((base36(0), base36(35), base36(36), base36(u32::MAX)), ("0".into(), "z".into(), "10".into(), "1z141z3".into()));
        for (bytes, plain, url) in [(&b""[..], "", ""), (b"a", "YQ==", "YQ"), (b"ab", "YWI=", "YWI"), (b"abc", "YWJj", "YWJj"), (&[0xfb, 0xff, 0xfe], "+//+", "-__-")] {
            assert_eq!((base64(bytes).as_str(), base64_url(bytes).as_str()), (plain, url));
            assert_eq!((from_base64(plain), from_base64(url)), (bytes.to_vec(), bytes.to_vec()));
        }
    }
}
