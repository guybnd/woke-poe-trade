//! A price as text, with the coins it's in for its units: "6.9 div", "40 ex", "12 c".
use crate::art;
use crate::widgets::picture;
use gpui::{Div, SharedString, div, prelude::*, px};

/// The picture of "c", "div" or "ex". PoE 2 has its own of each.
pub fn coin_file(unit: &str, poe2: bool) -> &'static str {
    let (one, two) = match unit {
        "div" => ("divine.png", "poe2/divine.png"),
        "ex" => ("exa.png", "poe2/exa.png"),
        _ => ("chaos.png", "poe2/chaos.png"),
    };
    if poe2 && art::image(two).is_some() { two } else { one }
}

/// Splits "6.9 div" or "281 per c": a unit counts only after a number or "per".
fn split_price(text: &str) -> Vec<(String, Option<&'static str>)> {
    let s: Vec<char> = text.chars().collect();
    let mut out: Vec<(String, Option<&'static str>)> = vec![];
    let (mut from, mut i) = (0, 0);
    let is = |at: usize, word: &str| word.chars().enumerate().all(|(k, ch)| s.get(at + k) == Some(&ch));
    while i < s.len() {
        let starts = i == 0 || !(s[i - 1].is_alphanumeric() || s[i - 1] == '.');
        let end = if !starts {
            None
        } else if is(i, "per") {
            Some(i + 3)
        } else {
            let digits = if s[i] == '-' { i + 1 } else { i };
            s.get(digits).filter(|ch| ch.is_ascii_digit()).map(|_| {
                (digits..s.len()).find(|k| !(s[*k].is_ascii_digit() || matches!(s[*k], ',' | '.'))).unwrap_or(s.len())
            })
        };
        let unit = end.and_then(|end| {
            let at = if s.get(end).is_some_and(|ch| ch.is_whitespace()) { end + 1 } else { end };
            let unit = ["div", "ex", "c"].into_iter().find(|u| is(at, u))?;
            let after = at + unit.len();
            s.get(after).is_none_or(|ch| !(ch.is_alphanumeric() || *ch == '-')).then_some((end, after, unit))
        });
        match unit {
            Some((end, after, unit)) => {
                let per = is(i, "per");
                out.push((s[from..end].iter().collect::<String>() + if per { " " } else { "" }, Some(unit)));
                (from, i) = (after, after);
            }
            None => i = end.unwrap_or(i + 1).max(i + 1),
        }
    }
    if from < s.len() { out.push((s[from..].iter().collect(), None)) }
    out
}

fn coin(unit: &str, size: f32, poe2: bool) -> Div {
    div().flex_none().ml(px(size * 0.08)).child(picture(coin_file(unit, poe2), size.max(12.)))
}

/// A price on one line, each unit as its coin. `size` is the text's own.
pub fn price_text(text: &str, size: f32, poe2: bool) -> Div {
    let parts = split_price(text).into_iter().map(|(t, unit)| {
        div().flex().flex_none().items_center().child(SharedString::from(t)).children(unit.map(|u| coin(u, size, poe2)))
    });
    div().flex().flex_none().items_center().whitespace_nowrap().text_size(px(size)).children(parts)
}

/// The same for a sentence, which may wrap between words.
pub fn price_lines(text: &str, size: f32, poe2: bool) -> Div {
    let words = split_price(text).into_iter().flat_map(|(t, unit)| {
        let words: Vec<String> = t.split_inclusive(' ').map(String::from).collect();
        let last = words.len().saturating_sub(1);
        words.into_iter().enumerate().map(move |(i, w)| (w, unit.filter(|_| i == last)))
    });
    div().flex().flex_wrap().items_center().text_size(px(size)).children(words.map(|(w, unit)| {
        div().flex().flex_none().items_center().whitespace_nowrap().child(SharedString::from(w)).children(unit.map(|u| coin(u, size, poe2)))
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn of(t: &str) -> Vec<(String, Option<&'static str>)> { split_price(t) }
    #[test]
    fn a_unit_counts_after_a_number() {
        assert_eq!(of("6.9 div"), [("6.9".into(), Some("div"))]);
        assert_eq!(of("-12c"), [("-12".into(), Some("c"))]);
        assert_eq!(of("281 per c"), [("281 per ".into(), Some("c"))]);
        assert_eq!(of("1 div / 12,000"), [("1".into(), Some("div")), (" / 12,000".into(), None)]);
        assert_eq!(of("no price"), [("no price".into(), None)]);
    }
}
