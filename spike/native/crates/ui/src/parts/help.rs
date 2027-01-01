//! The card of a help mark (HelpCard.vue): a lead line, lists, bold names and boxed keys. And the "?" of a window: its keys, and what each does.
use super::bits::{key, keys, text_width, words};
use super::look::*;
use crate::places::{Placed as _, spot, word};
use crate::widgets::{Act, tip_frame};
use gpui::{AnyElement, Context, Div, ElementId, FontWeight, HighlightStyle, Render, Rgba, SharedString, Stateful, StyledText, Window, div, prelude::*, px, rems};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Piece<'a> { Text(&'a str), Bold(&'a str), Keys(&'a str) }
/// A line's `**bold names**` and `[[keys]]`. A mark that isn't closed is text.
fn pieces(line: &str) -> Vec<Piece<'_>> {
    let (mut out, mut text, mut at) = (vec![], 0, 0);
    while let Some(next) = line[at..].find(['*', '[']).map(|i| at + i) {
        let found = [("**", "**", true), ("[[", "]]", false)].into_iter().find_map(|(open, close, bold)| {
            let inside = line[next..].strip_prefix(open)?;
            let end = inside.find(close).filter(|e| *e > 0)?;
            Some((if bold { Piece::Bold(&inside[..end]) } else { Piece::Keys(&inside[..end]) }, next + end + 4))
        });
        let Some((piece, end)) = found else { at = next + 1; continue };
        if next > text { out.push(Piece::Text(&line[text..next])) }
        out.push(piece);
        (text, at) = (end, end);
    }
    if text < line.len() { out.push(Piece::Text(&line[text..])) }
    out
}
/// Keys between words, a cap each. Before "to", "for", "or" and what it does the mouse stands alone; before a thing it's done to it keeps its word.
fn inline(all: &str, next: &str) -> Div {
    let next = next.trim_start();
    let alone = ["to ", "for ", "or "].iter().any(|w| next.starts_with(w)) || next.starts_with([',', '+']) || next.starts_with(char::is_uppercase);
    div().flex().flex_none().items_center().gap(px(3.)).children(all.split('+').map(str::trim).filter(|k| !k.is_empty()).map(|k| Act::named(k).filter(|_| alone).map_or_else(|| key(k), Act::sign)))
}
/// A plain tooltip's text. A line that starts with a key or the mouse says what that does: small and dim.
pub(crate) fn said(text: &SharedString) -> AnyElement {
    if !text.contains("[[") { return text.clone().into_any_element() }
    div().flex().flex_col().children(text.lines().enumerate().map(|(i, l)| {
        let act = l.starts_with("[[");
        div().when(l.is_empty(), |d| d.h(px(6.))).when(act, |d| d.text_size(XS).text_color(DIM)).when(act && i > 0, |d| d.mt(px(3.))).child(if act { act_line(l) } else { line(l) })
    })).into_any_element()
}
/// The keys, then what they do in one piece: the tooltip is as wide as that takes, and what wraps stays clear of the keys.
fn act_line(l: &str) -> AnyElement {
    let all = pieces(l);
    div().flex().items_start().gap(px(4.)).children(all.iter().enumerate().map(|(i, p)| {
        let next = match all.get(i + 1) { Some(Piece::Text(t) | Piece::Bold(t)) => t, _ => "" };
        match p {
            Piece::Keys(k) => inline(k, next).h(rems(1.)),
            Piece::Text(t) => div().min_w_0().child(t.trim().to_owned()),
            Piece::Bold(t) => div().min_w_0().font_weight(FontWeight::SEMIBOLD).text_color(FG).child(t.trim().to_owned()),
        }
    })).into_any_element()
}
/// One line of the help format: `**bold**`, and `[[Scroll]]` as the mouse or a key cap.
pub fn line(text: &str) -> AnyElement {
    let all = pieces(text);
    if !all.iter().any(|p| matches!(p, Piece::Keys(_))) {
        let (mut out, mut marks) = (String::new(), vec![]);
        for p in all {
            let from = out.len();
            match p { Piece::Text(t) | Piece::Keys(t) => out += t, Piece::Bold(t) => { out += t; marks.push((from..out.len(), HighlightStyle { font_weight: Some(FontWeight::SEMIBOLD), color: Some(FG.into()), ..HighlightStyle::default() })) } }
        }
        return StyledText::new(out).with_highlights(marks).into_any_element()
    }
    // Key caps stand between the words, so each word is a part of its own and the line still wraps. What touches stays together.
    let mut parts: Vec<Vec<AnyElement>> = vec![vec![]];
    for (i, p) in all.iter().enumerate() {
        let next = match all.get(i + 1) { Some(Piece::Text(t) | Piece::Bold(t)) => t, _ => "" };
        let (text, bold) = match *p { Piece::Keys(k) => { parts.last_mut().unwrap().push(inline(k, next).into_any_element()); continue } Piece::Text(t) => (t, false), Piece::Bold(t) => (t, true) };
        for one in text.split_inclusive(' ') {
            let d = div().flex_none().when(bold, |d| d.font_weight(FontWeight::SEMIBOLD).text_color(FG));
            let bare = one.trim_end();
            if !bare.is_empty() { parts.last_mut().unwrap().push(d.child(bare.to_string()).into_any_element()) }
            if bare.len() < one.len() { parts.push(vec![]) }
        }
    }
    div().flex().flex_wrap().items_center().gap_x(rems(0.25)).children(parts.into_iter().filter(|p| !p.is_empty()).map(|p| div().flex().flex_none().items_center().children(p))).into_any_element()
}
/// The button a list line is about, in place of its dot: `{up \u{f00c}} **Must**: ...` is the green tick. `dim` has no frame.
fn button(item: &str) -> Option<(Rgba, bool, char, &str)> {
    let (ink, rest) = item.strip_prefix('{')?.split_once(' ')?;
    let mut rest = rest.chars();
    let sign = rest.next()?;
    let (ink, framed) = match ink { "up" => (UP, true), "accent" => (ACCENT, true), "down" => (DOWN, true), "dim" => (DIM, false), _ => return None };
    Some((ink, framed, sign, rest.as_str().strip_prefix("} ")?))
}
/// The help format of help-tip.ts: a blank line starts a paragraph, the first one is brighter, "- " starts a line of a list, with a button's sign or a dot.
fn blocks(text: &str) -> Vec<Div> {
    let mut out: Vec<Div> = vec![];
    for part in text.split("\n\n") {
        let mut list = false;
        for (i, l) in part.lines().map(str::trim).filter(|l| !l.is_empty()).enumerate() {
            let first = out.is_empty();
            let item = l.strip_prefix("- ").or_else(|| l.strip_prefix("• "));
            let near = if item.is_some() == list && i > 0 { 3. } else { 5. };
            list = item.is_some();
            out.push(div().when(!first, |d| d.mt(px(near))).map(|d| match item {
                Some(l) if let Some((ink, framed, sign, says)) = button(l) => d.flex().items_start().gap(px(7.))
                    .child(div().flex().flex_none().items_center().justify_center().w(px(24.)).h(px(19.)).when(framed, |d| d.border_1().border_color(LINE_STRONG).rounded(px(2.)).bg(PANEL_2)).text_color(ink).child(icon(sign, px(11.))))
                    .child(div().flex_1().min_w_0().child(line(says))),
                Some(l) => d.flex().gap(px(6.)).child(div().flex_none().text_color(ACCENT).opacity(0.8).child("\u{2022}")).child(div().flex_1().min_w_0().child(line(l))),
                None => d.when(!first, |d| d.text_color(DIM)).child(line(l)),
            }));
        }
    }
    out
}

struct Card { text: SharedString, rows: Vec<(SharedString, SharedString)> }
impl Render for Card {
    fn render(&mut self, w: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let plain = words(&self.text.lines().map(|l| l.strip_prefix("- ").and_then(button).map_or_else(|| l.to_owned(), |b| format!("- {}", b.3))).collect::<Vec<_>>().join("\n"));
        // The keys' column is as wide as its longest.
        let wide = self.rows.iter().map(|(k, _)| k.split('+').map(|k| text_width(k.trim(), NUM, 11., w) + match Act::named(k.trim()) { Some(Act::Twice) => 40., Some(_) => 28., None => 15. }).sum::<f32>()).fold(0f32, f32::max) * gpui::text_scale();
        tip_frame().debug_selector(|| "tip".into()).max_w(px(300.)).relative().children(spot(|| "hint")).children(word(|| plain.clone())).children(spot(|| format!("tip {plain}"))).children(blocks(&self.text))
            .when(!self.rows.is_empty(), |d| d.child(div().flex().flex_col().gap(px(4.)).mt(px(6.)).children(self.rows.iter().map(|(k, says)| {
                div().flex().items_center().gap(px(8.)).child(div().w(px(wide)).flex_none().flex().child(keys(k))).child(div().flex_1().min_w_0().text_color(DIM).child(says.clone()))
            }))))
    }
}
/// For `.tooltip(..)` of a help mark: `text` in the help format, on the mark's right. The mark opens it with no wait (`tooltip_show_delay`).
pub fn card(text: impl Into<SharedString>, rows: Vec<(&'static str, &'static str)>) -> impl Fn(&mut Window, &mut gpui::App) -> gpui::AnyView {
    let (text, rows): (SharedString, Vec<(SharedString, SharedString)>) = (text.into(), rows.into_iter().map(|(k, s)| (k.into(), s.into())).collect());
    move |_, cx| { gpui::tooltip_is(gpui::TipKind::Help); cx.new(|_| Card { text: text.clone(), rows: rows.clone() }).into() }
}
/// `rows`: keys as the settings write them ("Ctrl + Z"), and what they do.
pub fn help(id: impl Into<ElementId>, lead: impl Into<SharedString> + 'static, rows: Vec<(&'static str, &'static str)>) -> Stateful<Div> {
    super::bits::coin_of("info", 24.).placed(id).cursor(crate::cursors::HELP).tooltip_show_delay(std::time::Duration::ZERO).tooltip(card(lead, rows))
}
