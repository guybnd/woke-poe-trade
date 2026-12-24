//! Path of Building's files are read as today's app reads them, by looking for
//! tags. These do what its patterns do, in one pass.

/// JavaScript's trim: a byte order mark is a space too.
pub fn trim(s: &str) -> &str { s.trim_matches(|c: char| c.is_whitespace() && c != '\u{85}' || c == '\u{feff}') }

fn word(b: u8) -> bool { b.is_ascii_alphanumeric() || b == b'_' }

/// Where `<tag` starts, as a whole word, from `at` on.
fn find(s: &str, tag: &str, mut at: usize) -> Option<(usize, usize)> {
    loop {
        let start = at + s[at..].find(tag)?;
        let end = start + tag.len();
        if !s.as_bytes().get(end).is_some_and(|b| word(*b)) { return Some((start, end)) }
        at = end;
    }
}

/// `<Tag ...>` or `<Tag .../>`: what each has between its name and its end.
/// `tag` starts with "<".
pub fn tags<'a>(s: &'a str, tag: &'a str) -> impl Iterator<Item = &'a str> {
    let mut at = 0;
    std::iter::from_fn(move || {
        let (_, from) = find(s, tag, at)?;
        let end = from + s[from..].find('>')?;
        at = end + 1;
        Some(s[from..end].strip_suffix('/').unwrap_or(&s[from..end]))
    })
}

/// Every `<Tag ...>body</Tag>` and, with `short`, `<Tag .../>`: attributes and body.
pub fn blocks<'a>(s: &'a str, tag: &'a str, short: bool) -> impl Iterator<Item = Block<'a>> {
    let close = format!("</{}>", &tag[1..]);
    let mut at = 0;
    std::iter::from_fn(move || loop {
        let (start, from) = find(s, tag, at)?;
        let end = from + s[from..].find('>')?;
        let attrs = &s[from..end];
        if let Some(attrs) = attrs.strip_suffix('/').filter(|_| short) {
            at = end + 1;
            return Some(Block { attrs, body: "", start, end: at });
        }
        match s[end + 1..].find(&close) {
            Some(n) => {
                at = end + 1 + n + close.len();
                return Some(Block { attrs, body: &s[end + 1..end + 1 + n], start, end: at });
            }
            None => at = from,
        }
    })
}
#[derive(Clone, Copy)]
pub struct Block<'a> { pub attrs: &'a str, pub body: &'a str, pub start: usize, pub end: usize }

/// The attributes of a tag; one said twice is the last.
pub struct Attrs(Vec<(String, String)>);
impl Attrs {
    pub fn of(tag: &str) -> Attrs {
        let (mut out, mut at) = (vec![], 0);
        while let Some(n) = tag[at..].find("=\"") {
            let eq = at + n;
            let run = tag[at..eq].bytes().rev().take_while(|b| word(*b) || matches!(b, b':' | b'.' | b'-')).count();
            let name = tag[eq - run..eq].trim_start_matches(|c: char| !(c.is_ascii_alphabetic() || c == '_' || c == ':'));
            if name.is_empty() { at = eq + 2; continue }
            let Some(len) = tag[eq + 2..].find('"') else { break };
            out.push((name.to_string(), entities(&tag[eq + 2..eq + 2 + len])));
            at = eq + 3 + len;
        }
        Attrs(out)
    }
    pub fn get(&self, name: &str) -> Option<&str> { self.0.iter().rev().find(|(k, _)| k == name).map(|(_, v)| v.as_str()) }
    /// None when empty too.
    pub fn some(&self, name: &str) -> Option<&str> { self.get(name).filter(|v| !v.is_empty()) }
    pub fn num(&self, name: &str) -> Option<f64> { self.get(name).and_then(num) }
}

pub fn entities(s: &str) -> String {
    if !s.contains('&') { return s.to_string() }
    let s = s.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&apos;", "'");
    let s = numbered(&s, "&#", 10);
    numbered(&s, "&#x", 16).replace("&amp;", "&")
}
fn numbered(s: &str, head: &str, base: u32) -> String {
    let (mut out, mut rest) = (String::with_capacity(s.len()), s);
    while let Some(at) = rest.find(head) {
        let digits = &rest[at + head.len()..];
        let n = digits.bytes().take_while(|b| (*b as char).is_digit(base)).count();
        if n > 0 && digits.as_bytes().get(n) == Some(&b';') {
            out.push_str(&rest[..at]);
            out.push(u32::from_str_radix(&digits[..n], base).ok().and_then(char::from_u32).unwrap_or('\u{fffd}'));
            rest = &digits[n + 1..];
        } else {
            out.push_str(&rest[..at + head.len()]);
            rest = digits;
        }
    }
    out + rest
}

/// JavaScript's Number(), for text that says a finite one.
pub fn num(s: &str) -> Option<f64> {
    if s.is_empty() { return None }
    number(s)
}
/// The same, where nothing at all is 0.
pub fn number(s: &str) -> Option<f64> {
    let t = trim(s);
    if t.is_empty() { return Some(0.) }
    for (head, base) in [("0x", 16), ("0X", 16), ("0b", 2), ("0B", 2), ("0o", 8), ("0O", 8)] {
        if let Some(d) = t.strip_prefix(head) { return if d.starts_with(['+', '-']) { None } else { u64::from_str_radix(d, base).ok().map(|n| n as f64) } }
    }
    // Rust also takes "inf" and "nan".
    if t.bytes().any(|b| b.is_ascii_alphabetic() && !matches!(b, b'e' | b'E')) { return None }
    t.parse::<f64>().ok().filter(|n| n.is_finite())
}

/// A number as JavaScript writes it, for the sizes a build has.
pub fn show(n: f64) -> String { if n == 0. { "0".into() } else { format!("{n}") } }

/// PoB's colour codes (^7, ^xFFFFFF) out.
pub fn plain(s: &str) -> String {
    let (mut out, b, mut i, mut from) = (String::with_capacity(s.len()), s.as_bytes(), 0, 0);
    while i < b.len() {
        let len = match (b[i], b.get(i + 1)) {
            (b'^', Some(b'x')) if b.len() >= i + 8 && b[i + 2..i + 8].iter().all(u8::is_ascii_hexdigit) => 8,
            (b'^', Some(d)) if d.is_ascii_digit() => 2,
            _ => { i += 1; continue }
        };
        out.push_str(&s[from..i]);
        i += len;
        from = i;
    }
    out.push_str(&s[from..]);
    trim(&out).to_string()
}

/// A number in an answer: whole ones as whole, as JSON.stringify has them.
pub fn json_num<S: serde::Serializer>(n: &f64, s: S) -> Result<S::Ok, S::Error> {
    if n.fract() == 0. && n.abs() < 9e15 { s.serialize_i64(*n as i64) } else { s.serialize_f64(*n) }
}
pub fn json_some<S: serde::Serializer>(n: &Option<f64>, s: S) -> Result<S::Ok, S::Error> {
    match n { Some(n) => json_num(n, s), None => s.serialize_none() }
}
