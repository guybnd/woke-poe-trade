//! Which words a line has, by the patterns today's app keeps for them. They are written as
//! there; `(?<!..)` before and `(?!..)` after one of the choices are looked at by hand,
//! as the `regex` crate has neither. Lines are given in lower case.
use regex::Regex;

struct Not { before: Option<Regex>, word: Regex, after: Option<Regex> }
pub struct Words { plain: Option<Regex>, not: Vec<Not> }

fn re(p: &str) -> Regex { Regex::new(&p.replace("\\b", "(?-u:\\b)").replace("\\d", "[0-9]")).expect("a fixed pattern") }
/// Its choices, not split inside brackets.
fn choices(p: &str) -> Vec<&str> {
    let (mut out, mut from, mut deep, mut escaped) = (vec![], 0, 0, false);
    for (i, c) in p.char_indices() {
        if escaped { escaped = false; continue }
        match c { '\\' => escaped = true, '(' | '[' => deep += 1, ')' | ']' => deep -= 1, '|' if deep == 0 => { out.push(&p[from..i]); from = i + 1 } _ => {} }
    }
    out.push(&p[from..]);
    out
}
/// Where the bracket that opens at the start closes.
fn close(p: &str) -> usize {
    let mut deep = 0;
    for (i, c) in p.char_indices() { match c { '(' => deep += 1, ')' => { deep -= 1; if deep == 0 { return i } } _ => {} } }
    p.len()
}
impl Words {
    pub fn new(pattern: &str) -> Words {
        let (mut plain, mut not) = (vec![], vec![]);
        for mut c in choices(pattern) {
            if !c.contains("(?!") && !c.contains("(?<!") { plain.push(c); continue }
            let before = c.strip_prefix("(?<!").map(|_| { let end = close(c); let b = re(&format!("(?:{})$", &c[4..end])); c = &c[end + 1..]; b });
            let after = c.find("(?!").map(|at| { let a = re(&format!("^(?:{})", &c[at + 3..c.len() - 1])); c = &c[..at]; a });
            not.push(Not { before, word: re(c), after });
        }
        Words { plain: (!plain.is_empty()).then(|| re(&plain.join("|"))), not }
    }
    pub fn in_line(&self, line: &str) -> bool {
        self.plain.as_ref().is_some_and(|p| p.is_match(line)) || self.not.iter().any(|n| {
            n.word.find_iter(line).any(|m| !n.before.as_ref().is_some_and(|b| b.is_match(&line[..m.start()])) && !n.after.as_ref().is_some_and(|a| a.is_match(&line[m.end()..])))
        })
    }
}
