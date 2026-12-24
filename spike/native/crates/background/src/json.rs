//! JSON as today's app writes and reads it, so files go back and forth between
//! the two unchanged.
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use serde_json::ser::{CompactFormatter, Formatter, PrettyFormatter, Serializer};
use serde_json::value::RawValue;
use std::borrow::Cow;
use std::io;

/// An answer as a value, or as JSON text that needs no second look: files of
/// megabytes go to the page as they are.
pub enum Out {
    Value(Value),
    Text(String),
}

impl Out {
    pub fn value(self) -> Result<Value, String> {
        match self {
            Out::Value(v) => Ok(v),
            Out::Text(t) => parse(t.as_bytes()),
        }
    }
    pub fn text(self) -> String {
        match self {
            Out::Value(v) => text(&v),
            Out::Text(t) => t,
        }
    }
}

impl From<Value> for Out {
    fn from(v: Value) -> Self {
        Out::Value(v)
    }
}

struct Js;
impl Formatter for Js {
    fn write_f64<W: ?Sized + io::Write>(&mut self, w: &mut W, x: f64) -> io::Result<()> {
        // The two agree on everything in between but whole numbers.
        if x.fract() != 0. && (1e-5..1e16).contains(&x.abs()) { CompactFormatter.write_f64(w, x) } else { w.write_all(woke_net::js::num(x).as_bytes()) }
    }
}

/// `JSON.stringify(v)`.
pub fn text(v: &impl Serialize) -> String {
    let mut out = Vec::with_capacity(256);
    text_to(&mut out, v);
    String::from_utf8(out).expect("JSON is UTF-8")
}

/// The same, put behind what is there.
pub fn text_to(out: &mut Vec<u8>, v: &impl Serialize) {
    Serialize::serialize(v, &mut Serializer::with_formatter(out, Js)).expect("a value is JSON");
}

struct Lined<'a>(PrettyFormatter<'a>);
impl Formatter for Lined<'_> {
    fn write_f64<W: ?Sized + io::Write>(&mut self, w: &mut W, x: f64) -> io::Result<()> {
        Js.write_f64(w, x)
    }
    fn begin_array<W: ?Sized + io::Write>(&mut self, w: &mut W) -> io::Result<()> {
        self.0.begin_array(w)
    }
    fn end_array<W: ?Sized + io::Write>(&mut self, w: &mut W) -> io::Result<()> {
        self.0.end_array(w)
    }
    fn begin_array_value<W: ?Sized + io::Write>(&mut self, w: &mut W, first: bool) -> io::Result<()> {
        self.0.begin_array_value(w, first)
    }
    fn end_array_value<W: ?Sized + io::Write>(&mut self, w: &mut W) -> io::Result<()> {
        self.0.end_array_value(w)
    }
    fn begin_object<W: ?Sized + io::Write>(&mut self, w: &mut W) -> io::Result<()> {
        self.0.begin_object(w)
    }
    fn end_object<W: ?Sized + io::Write>(&mut self, w: &mut W) -> io::Result<()> {
        self.0.end_object(w)
    }
    fn begin_object_key<W: ?Sized + io::Write>(&mut self, w: &mut W, first: bool) -> io::Result<()> {
        self.0.begin_object_key(w, first)
    }
    fn begin_object_value<W: ?Sized + io::Write>(&mut self, w: &mut W) -> io::Result<()> {
        self.0.begin_object_value(w)
    }
    fn end_object_value<W: ?Sized + io::Write>(&mut self, w: &mut W) -> io::Result<()> {
        self.0.end_object_value(w)
    }
}

/// `JSON.stringify(v, null, indent.length)`.
pub fn lined(v: &Value, indent: &str) -> String {
    let mut out = Vec::with_capacity(1024);
    let f = Lined(PrettyFormatter::with_indent(indent.as_bytes()));
    serde::Serialize::serialize(v, &mut Serializer::with_formatter(&mut out, f)).expect("a value is JSON");
    String::from_utf8(out).expect("JSON is UTF-8")
}

/// JavaScript cuts text between the two halves of an emoji without a word, and
/// writes the half as "\ud83d", which isn't a character to anybody else.
fn halves_out(s: &str) -> String {
    let b = s.as_bytes();
    let code = |at: usize| -> Option<u32> {
        if b.get(at..at + 2)? != b"\\u" { return None }
        u32::from_str_radix(s.get(at + 2..at + 6)?, 16).ok()
    };
    let (mut out, mut from, mut i) = (String::with_capacity(s.len()), 0, 0);
    while i < b.len() {
        if b[i] != b'\\' {
            i += 1;
            continue;
        }
        match code(i) {
            Some(0xd800..=0xdbff) if matches!(code(i + 6), Some(0xdc00..=0xdfff)) => i += 12,
            Some(0xd800..=0xdfff) => {
                out.push_str(&s[from..i]);
                out.push_str("\\ufffd");
                i += 6;
                from = i;
            }
            _ => i += 2,
        }
    }
    out.push_str(&s[from..]);
    out
}

/// `JSON.parse` of a file's or a page's message's bytes: whatever today's app
/// can read, this can. serde alone refuses a text cut in the middle of an emoji.
pub fn parse(bytes: &[u8]) -> Result<Value, String> {
    serde_json::from_slice(bytes).or_else(|_| serde_json::from_str(&halves_out(&String::from_utf8_lossy(bytes)))).map_err(|e| e.to_string())
}

/// A file's bytes as text, as Node reads them.
pub fn utf8(bytes: Vec<u8>) -> String {
    String::from_utf8(bytes).unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into_owned())
}

/// Text that is JSON, checked but not taken apart.
pub fn checked(bytes: Vec<u8>) -> Option<String> {
    let s = utf8(bytes);
    serde_json::from_str::<&RawValue>(&s).ok()?;
    Some(s)
}

/// The rows of a JSON array, each as its own text.
pub fn rows(s: &str) -> Option<Vec<&RawValue>> {
    serde_json::from_str(s).ok()
}

/// Some fields of an object. A field that isn't there is None.
pub fn fields<'a, T: Deserialize<'a>>(raw: &'a RawValue) -> Option<T> {
    // serde would take an array for one too.
    serde_json::from_str(raw.get()).ok().filter(|_| raw.get().starts_with('{'))
}

/// For a field that may be null, which serde takes for one that isn't there.
pub fn there<'de, D: Deserializer<'de>>(d: D) -> Result<Option<&'de RawValue>, D::Error> {
    <&RawValue>::deserialize(d).map(Some)
}

/// Rows side by side as one JSON array.
pub fn array<'a>(rows: impl IntoIterator<Item = &'a str>) -> String {
    let mut out = String::from("[");
    for (i, r) in rows.into_iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str(r);
    }
    out.push(']');
    out
}

/// A text field: None when it is anything else.
pub fn string<'a>(raw: Option<&'a RawValue>) -> Option<Cow<'a, str>> {
    let s = raw?.get();
    let inside = s.strip_prefix('"')?.strip_suffix('"')?;
    if !inside.contains('\\') {
        return Some(Cow::Borrowed(inside));
    }
    serde_json::from_str(s).ok().or_else(|| parse(s.as_bytes()).ok()?.as_str().map(str::to_string)).map(Cow::Owned)
}

pub fn num(raw: Option<&RawValue>) -> Option<f64> {
    raw?.get().parse().ok()
}

/// `${x}`.
pub fn shown<'a>(raw: Option<&'a RawValue>) -> Cow<'a, str> {
    match (string(raw), raw) {
        (Some(s), _) => s,
        (None, Some(raw)) => parse(raw.get().as_bytes()).map_or(Cow::Borrowed(raw.get()), |v| Cow::Owned(woke_net::js::text(&v))),
        (None, None) => Cow::Borrowed("undefined"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_as_javascript_writes_them() {
        let v = parse(br#"[1,0.1,1e21,1e-7,0.000001,-0.0,5.0,123456789012,0.30000000000000004,1.5e300]"#).unwrap();
        assert_eq!(text(&v), "[1,0.1,1e+21,1e-7,0.000001,0,5,123456789012,0.30000000000000004,1.5e+300]");
    }

    #[test]
    fn half_an_emoji_is_no_broken_file() {
        assert_eq!(parse(br#"{"a":"x\ud83d","b":"\ud83d\ude00\\ud83d"}"#).unwrap(), serde_json::json!({ "a": "x\u{fffd}", "b": "\u{1f600}\\ud83d" }));
        assert!(parse(b"{half").is_err());
    }
}
