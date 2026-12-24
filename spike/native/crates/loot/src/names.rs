//! What rule groups, tiers and your changes are called on screen (names.ts,
//! tag-words.ts, ruleLabel in parse.ts, describeEdit in edits.ts).

use crate::doc::Visibility;
use crate::edits::{Edit, What};
use crate::js;
use crate::names_gen::{PARTS, WHOLE_TIERS, WHOLE_TYPES, WORDS};
use crate::numbers::{self, Bound};
use crate::rule_names::own_tier_label;
use crate::tuning::Game;

const EDITOR_GROUPS: &[(&str, &str)] = &[
    ("woke->own", "Your own rules"),
    ("woke->build", "Your build"),
    ("woke->safety", "Safety net"),
    ("woke->rule", "Rules you made"),
    ("woke->preset", "Presets"),
    ("woke->levelling", "Levelling"),
    ("woke->chancing", "Bases worth chancing"),
    ("woke->look", "Label look"),
    // By their tabs.
    ("woke->weights", "Gear"),
    ("woke->currency", "Loot"),
    ("woke->rest", "Everything else"),
];
const ITEM_WORDS: [&str; 10] = ["exalted", "divine", "annul", "chaos", "alchemy", "chrom", "chance", "trans", "armour", "lifeforce"];
pub const UNTAGGED: &str = "untagged:";

fn get(table: &[(&'static str, &'static str)], key: &str) -> Option<&'static str> {
    table.iter().find(|x| x.0 == key).map(|x| x.1)
}
fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
}
fn digits(s: &str) -> usize {
    s.bytes().take_while(u8::is_ascii_digit).count()
}
/// The numbers of a tag shaped like `form`, where `#` stands for digits.
fn shaped<'a>(tag: &'a str, form: &str) -> Option<Vec<&'a str>> {
    let mut parts = form.split('#');
    let mut rest = tag.strip_prefix(parts.next()?)?;
    let mut out = vec![];
    for p in parts {
        let n = digits(rest);
        if n == 0 {
            return None;
        }
        out.push(&rest[..n]);
        rest = rest[n..].strip_prefix(p)?;
    }
    rest.is_empty().then_some(out)
}

/// Splits run-together words into the fewest known ones.
fn split(s: &str) -> Option<Vec<String>> {
    let longest = WORDS.iter().map(|w| w.0.len()).max().unwrap_or(0);
    let mut best: Vec<Option<Vec<String>>> = vec![None; s.len() + 1];
    best[0] = Some(vec![]);
    for i in 0..s.len() {
        let (Some(here), Some(rest)) = (best[i].clone(), s.get(i..)) else { continue };
        let mut put = |end: usize, piece: String| {
            if best[end].as_ref().is_none_or(|b| b.len() > here.len() + 1) {
                best[end] = Some(here.iter().cloned().chain([piece]).collect());
            }
        };
        let n = digits(rest);
        if n > 0 {
            put(i + n, rest[..n].to_string());
        }
        if let Some(t) = rest.strip_prefix('t') {
            let n = digits(t);
            if n > 0 {
                put(i + 1 + n, format!("tier {}", &t[..n]));
            }
        }
        for len in (1..=longest.min(rest.len())).rev() {
            if let Some(w) = rest.get(..len).and_then(|w| get(WORDS, w)) {
                put(i + len, w.to_string());
            }
        }
    }
    best.pop().flatten()
}
fn words_in(body: &str) -> Option<Vec<String>> {
    if let Some(w) = split(body) {
        return Some(w);
    }
    let mut out = vec!["special".to_string()];
    out.extend(split(body.strip_prefix("ex")?)?);
    Some(out)
}
/// A filter's run-together tag in words, None when it isn't made of known ones.
pub fn tag_words(tag: &str) -> Option<String> {
    let mut out: Vec<String> = vec![];
    for p in tag.to_lowercase().split('_').filter(|p| !p.is_empty()) {
        let n = digits(p);
        match p[n..].strip_prefix('x').filter(|b| n > 0 && !b.is_empty()) {
            Some(body) => {
                let words = words_in(body)?;
                out.push(format!("{}×", &p[..n]));
                out.extend(words);
            }
            None => out.extend(words_in(p)?),
        }
    }
    if !out.iter().any(|w| w.bytes().any(|b| b.is_ascii_alphabetic())) || out.iter().any(|w| w.len() >= 4 && digits(w) == w.len()) {
        return None;
    }
    Some(capital(out.join(" ").replace("non- ", "non-").trim()))
}

pub fn group_label(kind: &str) -> String {
    if let Some(w) = get(WHOLE_TYPES, kind) {
        return w.to_string();
    }
    let part = |p: &str| get(PARTS, p).map(String::from).or_else(|| tag_words(p)).unwrap_or_else(|| capital(p));
    kind.split("->").map(part).collect::<Vec<_>>().join(" › ")
}

pub fn tier_label(tier: &str) -> String {
    if tier.starts_with('#') {
        return "Rule".to_string();
    }
    if let Some(w) = get(WHOLE_TIERS, tier) {
        return w.to_string();
    }
    if let Some(m) = shaped(tier, "t#_#") {
        return format!("Tier {}, item level {}", m[0], m[1]);
    }
    if let Some(m) = shaped(tier, "n#_i#_t#") {
        return format!("{} nodes, item level {}, tier {}", m[0], m[1], m[2]);
    }
    if let Some(m) = ["maps_a_t#", "maps_b_t#", "maps_c_t#", "maps_d_t#"].iter().find_map(|f| shaped(tier, f)) {
        let n = js::number(m[0]);
        let colour = if n >= 11.0 { "red" } else if n >= 6.0 { "yellow" } else { "white" };
        return format!("Map tier {}{}, {colour}", m[0], if m[0] == "16" { "+" } else { "" });
    }
    if let Some(m) = shaped(tier, "t#r#").filter(|m| m.iter().all(|n| n.len() == 1)) {
        return format!("Item tier {}, rank {}", m[0], m[1]);
    }
    if let Some(m) = shaped(tier, "any#") {
        return if m[0].len() == 1 { format!("Any base, item tier {}+", js::num(js::number(m[0]) - 1.0)) } else { format!("Any, item level {}", m[0]) };
    }
    if let Some(m) = shaped(tier, "stack#") {
        return format!("Stack tier {}", m[0]);
    }
    if let Some(m) = shaped(tier, "t#f") {
        return format!("Tier {}, Fated", m[0]);
    }
    if let Some(rest) = tier.strip_prefix('t') {
        let (n, word) = rest.split_at(digits(rest));
        if !n.is_empty() && word.bytes().all(|b| b.is_ascii_lowercase() || b == b'_') {
            return if word.is_empty() || ITEM_WORDS.contains(&word) { format!("Tier {n}") } else { tag_words(tier).unwrap_or_else(|| format!("Tier {n} {word}")) };
        }
    }
    tag_words(tier).unwrap_or_else(|| capital(&tier.replace('_', " ")))
}

fn tier_words(game: Game, kind: &str, tier: &str) -> String {
    own_tier_label(game, kind, tier).unwrap_or_else(|| tier_label(tier))
}
/// A rule as the editor names it: its group, and its tier when it has one.
pub fn rule_label(game: Game, kind: &str, tier: &str) -> String {
    if kind.is_empty() {
        return "no rule".to_string();
    }
    let group: String = match (get(EDITOR_GROUPS, kind), kind.strip_prefix(UNTAGGED)) {
        (Some(g), _) => g.to_string(),
        (None, Some("")) => "Rule".to_string(),
        (None, Some(rest)) => rest.to_string(),
        (None, None) => group_label(kind),
    };
    if !tier.is_empty() && !tier.starts_with('#') && kind != "woke->own" { format!("{group} › {}", tier_words(game, kind, tier)) } else { group }
}

fn number_words(key: &str, bound: Bound, value: Option<f64>) -> String {
    let label = numbers::spec(key).map_or(key, |s| s.1).to_lowercase();
    match (value.map(|v| js::num(v)), bound) {
        (None, Bound::Min) => format!("no lowest {label}"),
        (None, Bound::Max) => format!("no highest {label}"),
        (None, Bound::Exact) => format!("no exact {label}"),
        (Some(v), Bound::Min) => format!("{label} {v}+"),
        (Some(v), Bound::Max) => format!("{label} up to {v}"),
        (Some(v), Bound::Exact) => format!("{label} {v}"),
    }
}
pub fn describe_edit(game: Game, e: &Edit) -> String {
    let rule = |tier: &str| rule_label(game, &e.rule, tier);
    match &e.what {
        What::Move { base, from, to } if to.is_empty() => format!("{base}: taken off {}", rule(from)),
        What::Move { base, from, to } if from.is_empty() => format!("{base}: added to {}", rule(to)),
        What::Move { base, from, to } => format!("{base}: {}, {} → {}", rule(""), tier_words(game, &e.rule, from), tier_words(game, &e.rule, to)),
        What::Style { tier, .. } => format!("Restyled {}", rule(tier)),
        What::Visibility { tier, on: Some(on), .. } => format!("Turned {} {}", if *on { "on" } else { "off" }, rule(tier)),
        What::Visibility { tier, visibility, .. } => format!("{} {}", visibility.as_str(), rule(tier)),
        What::Group { .. } => format!("Hid the whole {} group", rule("")),
        What::Stack { tier, size } => format!("{}: stacks of {} or more", rule(tier), js::num(*size)),
        What::Number { tier, key, bound, value } => format!("{}: {}", rule(tier), number_words(key, *bound, *value)),
        What::Item { base, visibility, .. } => format!("Own rule for {base} ({})", if *visibility == Visibility::Hide { "hidden" } else { "restyled" }),
    }
}
