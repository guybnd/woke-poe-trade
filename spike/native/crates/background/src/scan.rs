//! Finds where the values of a long JSON text are, by its quotes and brackets
//! alone. That is much quicker than a parser's look, and checks nothing: each
//! value found must be parsed by whoever uses it, and None means "read it the
//! ordinary way".
use memchr::memchr2;
use serde::Deserialize;

fn space(b: &[u8], mut at: usize) -> usize {
    while matches!(b.get(at), Some(b' ' | b'\n' | b'\r' | b'\t')) {
        at += 1;
    }
    at
}

/// Behind the text whose opening quote is just before `at`.
fn text_end(b: &[u8], mut at: usize) -> Option<usize> {
    loop {
        at += memchr2(b'"', b'\\', b.get(at..)?)?;
        if b[at] == b'"' {
            return Some(at + 1);
        }
        at += 2;
    }
}

/// Behind the value that starts at `at`.
fn end(b: &[u8], mut at: usize) -> Option<usize> {
    let (open, close) = match b.get(at)? {
        b'"' => return text_end(b, at + 1),
        b'{' => (b'{', b'}'),
        b'[' => (b'[', b']'),
        _ => {
            let n = b[at..].iter().position(|c| matches!(c, b',' | b']' | b'}' | b' ' | b'\n' | b'\r' | b'\t'))?;
            return (n > 0).then_some(at + n);
        }
    };
    let mut depth = 0usize;
    loop {
        let c = *b.get(at)?;
        at += 1;
        if c == b'"' {
            at = text_end(b, at)?;
        } else if c == open {
            depth += 1;
        } else if c == close {
            depth -= 1;
            if depth == 0 {
                return Some(at);
            }
        }
    }
}

/// What stands between two values: a comma, or the list's end (true).
fn next(b: &[u8], at: usize, close: u8) -> Option<(usize, bool)> {
    let at = space(b, at);
    match *b.get(at)? {
        b',' => Some((space(b, at + 1), false)),
        c if c == close => (space(b, at + 1) == b.len()).then_some((at, true)),
        _ => None,
    }
}

/// The start of what is inside the brackets, or None when there is nothing.
fn first(b: &[u8], open: u8, close: u8) -> Option<Option<usize>> {
    let at = space(b, 0);
    if b.get(at) != Some(&open) {
        return None;
    }
    let at = space(b, at + 1);
    if b.get(at) == Some(&close) { (space(b, at + 1) == b.len()).then_some(None) } else { Some(Some(at)) }
}

/// The values of a JSON list.
pub fn list(text: &str) -> Option<Vec<&str>> {
    let b = text.as_bytes();
    let Some(mut at) = first(b, b'[', b']')? else { return Some(vec![]) };
    let mut out = vec![];
    loop {
        let to = end(b, at)?;
        out.push(text.get(at..to)?);
        let (then, over) = next(b, to, b']')?;
        if over {
            return Some(out);
        }
        at = then;
    }
}

/// The keys of a JSON object, as they are written with their quotes, and its values.
pub fn members(text: &str) -> Option<Vec<(&str, &str)>> {
    let b = text.as_bytes();
    let Some(mut at) = first(b, b'{', b'}')? else { return Some(vec![]) };
    let mut out = vec![];
    loop {
        if b.get(at) != Some(&b'"') {
            return None;
        }
        let key = at..text_end(b, at + 1)?;
        let colon = space(b, key.end);
        if b.get(colon) != Some(&b':') {
            return None;
        }
        let from = space(b, colon + 1);
        let to = end(b, from)?;
        out.push((text.get(key)?, text.get(from..to)?));
        let (then, over) = next(b, to, b'}')?;
        if over {
            return Some(out);
        }
        at = then;
    }
}

/// Every object of a JSON list, parsed, with its place in the text. Looks at
/// the text once. None when anything in it isn't such an object.
pub fn objects<'a, T: Deserialize<'a>>(text: &'a str, mut each: impl FnMut(T, usize, usize)) -> Option<()> {
    let b = text.as_bytes();
    let Some(mut at) = first(b, b'[', b']')? else { return Some(()) };
    loop {
        if b.get(at) != Some(&b'{') {
            return None;
        }
        let mut one = serde_json::Deserializer::from_str(text.get(at..)?).into_iter::<T>();
        let row = one.next()?.ok()?;
        let to = at + one.byte_offset();
        each(row, at, to - at);
        let (then, over) = next(b, to, b']')?;
        if over {
            return Some(());
        }
        at = then;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    #[test]
    fn finds_what_a_parser_finds() {
        let good = [r#"[]"#, " [ ] ", r#"[1,"a]\"[",{"k":"}\\"},[[1],{}],null , -2.5e3]"#, r#"[ {"a":[{"b":"\\\""}]} ,{"é":"ü"}]"#, "[\n1\n]"];
        for t in good {
            let real: Vec<Value> = serde_json::from_str(t).unwrap();
            let found: Vec<Value> = list(t).unwrap().iter().map(|v| serde_json::from_str(v).unwrap()).collect();
            assert_eq!(found, real, "{t}");
        }
        for t in ["", "[", "[1", "[1,]", "[,1]", "[1 2]", "[1]x", r#"["a]"#, "{}", "[{]", r#"["\"#] {
            let sure = list(t).is_some_and(|l| l.iter().all(|v| serde_json::from_str::<Value>(v).is_ok()));
            assert!(!sure, "{t}");
        }
        let t = r#" {"a":1 , "b\"":{"c":[1,"}"]},"d":"x"} "#;
        assert_eq!(members(t).unwrap(), [("\"a\"", "1"), (r#""b\"""#, r#"{"c":[1,"}"]}"#), ("\"d\"", "\"x\"")]);
        assert_eq!(members("{}").unwrap(), []);
        for t in ["{", "{1:2}", r#"{"a" 1}"#, r#"{"a":1,}"#, r#"{"a":1}}"#, "[]"] {
            assert!(members(t).is_none(), "{t}");
        }
    }

    #[test]
    fn objects_and_where_they_are() {
        #[derive(Deserialize)]
        struct Named {
            #[serde(default)]
            name: Option<String>,
        }
        let t = r#"[{"name":"a","x":[1]}, {"y":{"name":"no"}} ,{"name":"é"}]"#;
        let mut out = vec![];
        objects(t, |r: Named, at, len| out.push((r.name, &t[at..at + len]))).unwrap();
        assert_eq!(out, [(Some("a".into()), r#"{"name":"a","x":[1]}"#), (None, r#"{"y":{"name":"no"}}"#), (Some("é".into()), r#"{"name":"é"}"#)]);
        for t in ["[1]", "[[1]]", r#"[{"name":"a"}"#, r#"[{"name":"a"}{}]"#, r#"[{"name":"a",}]"#, "{}"] {
            assert!(objects(t, |_: Named, _, _| ()).is_none(), "{t}");
        }
    }
}
