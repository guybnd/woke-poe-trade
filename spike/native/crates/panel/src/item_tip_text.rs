//! A tooltip's text: lines of mixed faces and sizes, laid out the way the page
//! lays out inline text, with the words that carry meaning in their colour and
//! the game's keywords underlined.
use gpui::{App, Bounds, Font, FontFallbacks, FontFeatures, FontStyle, FontWeight, Hsla, Pixels, Rgba, ShapedLine, SharedString, TextAlign, TextRun, Window, canvas, fill, font, point, prelude::*, px, size};
use super::inspect::Say;
use woke_ui::kept::{light_line, line_placed, says};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;
use woke_ui::theme::*;

#[derive(Clone, Copy)]
pub struct Face {
    pub family: &'static str,
    pub size: f32,
    pub weight: FontWeight,
    pub italic: bool,
    /// The line's height for each unit of size; 0 takes no room, as a raised number.
    pub lead: f32,
    pub rise: f32,
}
const fn face(family: &'static str, size: f32, weight: FontWeight) -> Face {
    Face { family, size, weight, italic: false, lead: 1.25, rise: 0. }
}
pub const LINE_FACE: Face = face(LABEL, 15., FontWeight::NORMAL);
pub const NAME_FACE: Face = face(LABEL, 18., FontWeight::NORMAL);
/// A skill's kinds, which the game writes in plain letters.
pub const KIND_FACE: Face = face(BODY, 15., FontWeight::NORMAL);
pub const HEADING_FACE: Face = face(LABEL, 13., FontWeight::NORMAL);
pub const FOOT_FACE: Face = face(BODY, 11.5, FontWeight::NORMAL);
/// Numbers stand in the game's own font, as its tooltips have them.
pub const NUMBER_FACE: Face = LINE_FACE;
pub const RANGE_FACE: Face = LINE_FACE;
/// What is written small on a badge.
pub const BADGE_FACE: Face = face(NUM, 11.5, FontWeight::SEMIBOLD);
pub const RAW_FACE: Face = Face { lead: 0., rise: 5., ..face(NUM, 11., FontWeight::NORMAL) };
pub const DESC_FACE: Face = Face { italic: true, ..face(BODY, 15., FontWeight::NORMAL) };

impl Face {
    fn font(self) -> Font {
        let mut f = font(self.family);
        f.weight = self.weight;
        f.style = if self.italic { FontStyle::Italic } else { FontStyle::Normal };
        if self.family == NUM { f.features = FontFeatures(Arc::new(vec![("tnum".into(), 1)])) }
        f.fallbacks = Some(FontFallbacks::from_fonts(vec![NUM.into()]));
        f
    }
}

#[derive(Clone)]
pub struct Span {
    pub text: String,
    pub face: Face,
    pub color: Hsla,
    pub under: Option<Hsla>,
    /// What it says with Alt held, or by itself where the pointer can get there.
    pub say: Option<Arc<Say>>,
}
pub fn span(text: impl Into<String>, face: Face, color: Rgba) -> Span {
    Span { text: text.into(), face, color: color.into(), under: None, say: None }
}

/// The same colour, brighter: a picked line's words.
pub fn brighter(c: Hsla) -> Hsla { Hsla { s: (c.s * 1.5).min(1.), l: c.l + (1. - c.l) * 0.38, ..c } }

struct Seg { x: f32, baseline: f32, width: f32, line: ShapedLine, under: Option<Hsla>, say: Option<Arc<Say>> }

/// Shaped and broken into lines, ready to paint.
pub struct Rich { pub w: f32, pub h: f32, segs: Vec<Seg>, text: String }

fn shape(s: &Span, text: &str, window: &Window) -> ShapedLine {
    let run = TextRun { len: text.len(), font: s.face.font(), color: s.color, background_color: None, underline: None, strikethrough: None };
    window.text_system().shape_line(SharedString::from(text.to_string()), px(s.face.size), &[run], None)
}

/// Lays the spans out in at most `max` px, each line in the middle or at the left.
pub fn lay(spans: &[Span], strut: Face, max: f32, left: bool, window: &Window) -> Rich {
    // Each line as pieces of the spans.
    let mut lines: Vec<Vec<(usize, String)>> = vec![vec![]];
    let whole: f32 = spans.iter().map(|s| f32::from(shape(s, &s.text.replace('\n', " "), window).width)).sum();
    let wraps = whole > max;
    let mut x = 0.;
    let mut word: Vec<(usize, String)> = vec![];
    let mut word_w = 0.;
    // A word can run over several spans ("+" "111" "(86-145)"), and moves whole.
    let place = |lines: &mut Vec<Vec<(usize, String)>>, word: &mut Vec<(usize, String)>, word_w: &mut f32, x: &mut f32| {
        let bare = word.last().map_or(0., |(i, t)| if t.ends_with(' ') { f32::from(shape(&spans[*i], " ", window).width) } else { 0. });
        if wraps && *x > 0. && *x + *word_w - bare > max {
            lines.push(vec![]);
            *x = 0.;
        }
        *x += *word_w;
        *word_w = 0.;
        let line = lines.last_mut().unwrap();
        for (i, t) in word.drain(..) {
            match line.last_mut() {
                Some(l) if l.0 == i => l.1.push_str(&t),
                _ => line.push((i, t)),
            }
        }
    };
    for (i, s) in spans.iter().enumerate() {
        for (n, hard) in s.text.split('\n').enumerate() {
            if n > 0 {
                place(&mut lines, &mut word, &mut word_w, &mut x);
                lines.push(vec![]);
                x = 0.;
            }
            for piece in hard.split_inclusive(' ') {
                if wraps { word_w += f32::from(shape(s, piece, window).width) }
                word.push((i, piece.into()));
                if piece.ends_with(' ') { place(&mut lines, &mut word, &mut word_w, &mut x) }
            }
        }
    }
    place(&mut lines, &mut word, &mut word_w, &mut x);

    let metrics = |f: Face, l: &ShapedLine| {
        // Whole pixels, as the page's text has.
        let (up, down) = (f32::from(l.ascent).round(), f32::from(l.descent).round());
        if f.lead == 0. { return (0., 0.) }
        let half = (f.size * f.lead - up - down) / 2.;
        (up + half + f.rise, down + half - f.rise)
    };
    let base = metrics(strut, &shape(&span("x", strut, FG), "x", window));
    let mut rows = vec![];
    let (mut y, mut w) = (0., 0f32);
    for mut line in lines {
        if let Some(last) = line.last_mut() { last.1.truncate(last.1.trim_end().len()) }
        let shaped: Vec<_> = line.iter().filter(|(_, t)| !t.is_empty()).map(|(i, t)| (*i, shape(&spans[*i], t, window))).collect();
        let (up, down) = shaped.iter().fold(base, |(u, d), (i, l)| { let m = metrics(spans[*i].face, l); (u.max(m.0), d.max(m.1)) });
        let width: f32 = shaped.iter().map(|(_, l)| f32::from(l.width)).sum();
        w = w.max(width);
        rows.push((shaped, width, y + up));
        y += up + down;
    }
    if rows.len() > 1 && wraps { w = max }
    let mut segs = vec![];
    for (shaped, width, baseline) in rows {
        let mut x = if left { 0. } else { (w - width) / 2. };
        for (i, line) in shaped {
            let width = f32::from(line.width);
            segs.push(Seg { x, baseline: baseline - spans[i].face.rise, width, line, under: spans[i].under, say: spans[i].say.clone() });
            x += width;
        }
    }
    if segs.iter().any(|s| s.say.is_some()) { says() }
    Rich { w, h: y, segs, text: spans.iter().map(|s| s.text.as_str()).collect() }
}

impl Rich {
    /// Where its last line ends.
    pub fn end(&self) -> f32 { self.segs.last().map_or(0., |s| s.x + s.width) }
    /// `lit`: it lights where a kept tooltip beside its own lacks it.
    fn paint(&self, lit: bool, b: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
        if lit { light_line(&self.text, b, window) }
        let k = window.scale_factor();
        let snap = |v: Pixels| px((f32::from(v) * k + 0.01).floor() / k);
        for s in &self.segs {
            let baseline = snap(b.origin.y + px(s.baseline));
            let x = b.origin.x + px(s.x);
            if let Some(color) = s.under {
                window.paint_quad(fill(Bounds::new(point(x, baseline + px(2.)), size(px(s.width), px(1.))), color));
            }
            let _ = s.line.paint(point(x, baseline - s.line.ascent), s.line.ascent + s.line.descent, TextAlign::Left, None, window, cx);
        }
    }
    /// `live`: its words open by themselves, without Alt.
    fn words(&self, lit: bool, live: bool, b: Bounds<Pixels>, w: &Window) {
        if lit { line_placed(&self.text) }
        woke_ui::places::line(&self.text, b, w);
        for s in &self.segs {
            let Some(say) = &s.say else { continue };
            let l = &s.line;
            let at = Bounds::new(point(b.origin.x + px(s.x), b.origin.y + px(s.baseline) - l.ascent), size(px(s.width), l.ascent + l.descent));
            if let Some(name) = say.name() { woke_ui::places::line(&name, at, w) }
            if !live { super::inspect::word(say, at, w) }
        }
    }
    /// Over each word that says more, its tooltip: a skill's, or what a keyword means.
    fn over(&self, poe2: bool) -> Vec<gpui::Stateful<gpui::Div>> {
        let mut out = vec![];
        let mut segs = self.segs.iter().peekable();
        while let Some(s) = segs.next() {
            let Some(say) = &s.say else { continue };
            // A keyword is drawn in parts where one of its words has a colour of its own.
            let mut right = s.x + s.width;
            while let Some(n) = segs.next_if(|n| n.baseline == s.baseline && n.say.as_ref().is_some_and(|n| Arc::ptr_eq(say, n))) { right = n.x + n.width }
            out.push(gpui::div().id(("word", out.len())).absolute().left(px(s.x)).top(px(s.baseline - f32::from(s.line.ascent))).w(px(right - s.x)).h(px(f32::from(s.line.ascent + s.line.descent) + 3.))
                .tooltip(super::inspect::word_tip(say.clone(), poe2)));
        }
        out
    }
    /// Drawn in place, where the pointer reaches its words.
    pub fn draw_live(self: &Rc<Self>, poe2: bool) -> gpui::Div { stack_live(std::slice::from_ref(self), poe2) }
    pub fn draw(self: &Rc<Self>) -> gpui::Canvas<()> { self.placed(true) }
    /// Only a soft glow round its letters, in their own colour: for under the words themselves.
    pub fn draw_glow(self: &Rc<Self>) -> gpui::Canvas<()> {
        let rich = self.clone();
        canvas(|_, _, _| (), move |b, _, window, cx| for s in &rich.segs {
            let at = point(b.origin.x + px(s.x), b.origin.y + px(s.baseline) - s.line.ascent);
            for far in [1.5, 3.] { for n in 0..8 {
                let (up, along) = (n as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
                let _ = s.line.paint(at + point(px(along * far), px(up * far)), s.line.ascent + s.line.descent, TextAlign::Left, None, window, cx);
            } }
        }).flex_none().w(px(self.w)).h(px(self.h))
    }
    /// The name bar's and the foot's, which two tooltips don't compare.
    pub fn draw_plain(self: &Rc<Self>) -> gpui::Canvas<()> { self.placed(false) }
    fn placed(self: &Rc<Self>, lit: bool) -> gpui::Canvas<()> {
        let (rich, words) = (self.clone(), self.clone());
        canvas(move |b, w, _| words.words(lit, false, b, w), move |b, _, w, cx| rich.paint(lit, b, w, cx)).flex_none().w(px(self.w)).h(px(self.h))
    }
}

/// Lines one under the other, drawn as one: each line's height ends in a part of a
/// pixel, and rounded one by one they would drift apart.
pub fn stack(lines: &[Rc<Rich>], lit: bool) -> gpui::Canvas<()> { stacked(lines, lit, false) }
/// The same in place: each word that says more opens its tooltip under the pointer.
pub fn stack_live(lines: &[Rc<Rich>], poe2: bool) -> gpui::Div {
    let w = lines.iter().map(|l| l.w).fold(0., f32::max);
    let mut y = 0.;
    let over: Vec<_> = lines.iter().enumerate().filter_map(|(i, l)| {
        let (top, over) = (y, l.over(poe2));
        y += l.h;
        // Two lines can name one skill.
        (!over.is_empty()).then(|| gpui::div().id(SharedString::from(format!("{i} {}", l.text))).absolute().left(px((w - l.w) / 2.)).top(px(top)).w(px(l.w)).h(px(l.h)).children(over))
    }).collect();
    gpui::div().relative().flex_none().child(stacked(lines, true, true)).children(over)
}
fn stacked(lines: &[Rc<Rich>], lit: bool, live: bool) -> gpui::Canvas<()> {
    let (lines, words) = (lines.to_vec(), lines.to_vec());
    let (w, h) = (lines.iter().map(|l| l.w).fold(0., f32::max), lines.iter().map(|l| l.h).sum::<f32>());
    fn each(lines: &[Rc<Rich>], b: Bounds<Pixels>, mut f: impl FnMut(&Rich, Bounds<Pixels>)) {
        let mut y = b.origin.y;
        for l in lines {
            f(l, Bounds::new(point(b.origin.x + (b.size.width - px(l.w)) / 2., y), size(px(l.w), px(l.h))));
            y += px(l.h);
        }
    }
    canvas(move |b, window, _| each(&words, b, |l, b| l.words(lit, live, b, window)), move |b, _, window, cx| each(&lines, b, |l, b| l.paint(lit, b, window, cx))).flex_none().w(px(w)).h(px(h))
}

// ---- words ----

const WORDS: [(&str, u32); 8] = [("Fire", 0xe05a3a), ("Cold", 0x5aa8e8), ("Lightning", 0xe8c84a), ("Chaos", 0xc060c8),
    ("Physical", 0xc8c0b0), ("Life", 0xe0605a), ("Mana", 0x6e8ef0), ("Energy Shield", 0x78c8d0)];
/// Ailments: a stem, the endings it may have, and its element's colour.
const AILMENTS: [(&str, &[&str], u32); 9] = [
    ("Ignit", &["ed", "es", "ing", "ion", "e"], 0xe05a3a), ("Scorch", &["ed", "es", "ing", ""], 0xe05a3a),
    ("Shock", &["ed", "ing", "s", ""], 0xe8c84a), ("Electrocut", &["ed", "es", "ion", "e"], 0xe8c84a),
    ("Freez", &["ed", "es", "ing", "e"], 0x5aa8e8), ("Frozen", &[""], 0x5aa8e8), ("Chill", &["ed", "ing", "s", ""], 0x5aa8e8),
    ("Poison", &["ous", "ed", "s", ""], 0x7cc060), ("Bleed", &["ing", "s", ""], 0xd0584a)];
const BUFF: Rgba = c(0xe2c77e);
const BUFFS: [&str; 13] = ["Onslaught", "ArcaneSurge", "Tailwind", "Rage", "Lucky", "Unlucky", "LowLife", "Surge", "StormSurge", "Empowered", "EmpoweredSpell", "Intangibility", "Toughness"];

fn is_word(ch: char) -> bool { ch.is_ascii_alphanumeric() || ch == '_' }

/// The coloured word at the start of `rest`.
fn coloured(rest: &str) -> Option<(usize, u32)> {
    let ends = |n: usize| !rest[n..].starts_with(is_word);
    if let Some((w, c)) = WORDS.iter().find(|(w, _)| rest.starts_with(w) && ends(w.len()) && (*w != "Fire" || !woke_price::look::text::fires(&rest[w.len()..]))) { return Some((w.len(), *c)) }
    AILMENTS.iter().find_map(|(stem, tails, c)| {
        let tail = rest.strip_prefix(stem)?;
        tails.iter().find(|t| tail.starts_with(**t) && ends(stem.len() + t.len())).map(|t| (stem.len() + t.len(), *c))
    })
}

fn words(text: &str, face: Face, color: Rgba, under: Option<Hsla>, say: Option<&Arc<Say>>, out: &mut Vec<Span>) {
    let mut push = |t: &str, c: Rgba| if !t.is_empty() { out.push(Span { under, say: say.cloned(), ..span(t, face, c) }) };
    let (mut from, mut at) = (0, 0);
    while at < text.len() {
        let hit = if text[..at].ends_with(is_word) { None } else { coloured(&text[at..]) };
        if let Some((len, hex)) = hit {
            push(&text[from..at], color);
            push(&text[at..at + len], c(hex));
            at += len;
            from = at;
        } else {
            at += text[at..].chars().next().map_or(1, char::len_utf8);
        }
    }
    push(&text[from..], color);
}

/// A definition as it reads: "[Thread|Threads]" links are their words.
fn shown(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some((before, (link, after))) = rest.split_once('[').and_then(|(b, r)| Some((b, r.split_once(']')?))) {
        out += before;
        out += link.rsplit('|').next().unwrap_or(link);
        rest = after;
    }
    out + rest
}

/// The phrases the game links in its tooltips (keywords.json).
#[derive(Default)]
pub struct Keywords(HashMap<char, Vec<Phrase>>);
/// Its words, whether it's a buff, and what it means.
type Phrase = (String, bool, Option<Arc<Say>>);

impl Keywords {
    pub fn read(json: &str) -> Option<Keywords> {
        let file: serde_json::Value = serde_json::from_str(json).ok()?;
        let mut by: HashMap<char, Vec<Phrase>> = HashMap::new();
        let mut said: HashMap<&str, Arc<Say>> = HashMap::new();
        for (id, k) in file.get("k")?.as_object()? {
            let (Some(term), Some(means)) = (k[0].as_str(), k[1].as_str()) else { continue };
            let Some(means) = woke_base::text::finished(means) else { continue };
            said.insert(id, Arc::new(Say::Keyword { term: term.into(), means: shown(means) }));
        }
        for p in file.get("p")?.as_array()? {
            let (Some(phrase), Some(id)) = (p[0].as_str(), p[1].as_str()) else { continue };
            if let Some(first) = phrase.chars().next() { by.entry(first).or_default().push((phrase.into(), BUFFS.contains(&id), said.get(id).cloned())) }
        }
        // Longest first, so "Critical Hit" wins over "Critical".
        for list in by.values_mut() { list.sort_by_key(|p| std::cmp::Reverse(p.0.encode_utf16().count())) }
        Some(Keywords(by))
    }

    /// The keywords of a text: where each begins, and what it is.
    fn found(&self, text: &str) -> Vec<(usize, &Phrase)> {
        let joins = |ch: char| is_word(ch) || ch == '\'' || ch == '-';
        let mut out = vec![];
        let mut at = 0;
        while at < text.len() {
            let ch = text[at..].chars().next().unwrap();
            let hit = if text[..at].ends_with(joins) { None } else {
                self.0.get(&ch).and_then(|l| l.iter().find(|(p, ..)| text[at..].starts_with(p.as_str()) && !text[at + p.len()..].starts_with(joins)))
            };
            match hit { Some(p) => { out.push((at, p)); at += p.0.len() } None => at += ch.len_utf8() }
        }
        out
    }
    /// Where the words are that there is something to say of, and what.
    pub fn said(&self, text: &str) -> Vec<(std::ops::Range<usize>, Arc<Say>)> { self.found(text).into_iter().filter_map(|(at, (p, _, say))| Some((at..at + p.len(), say.clone()?))).collect() }

    /// The same of a whole line of an item, where the skill it gives says more too.
    pub fn line(&self, text: &str, face: Face, color: Rgba, skill: Option<&super::Granted>) -> Vec<Span> {
        match skill.and_then(|s| Some((s, text.split_once(&s.name)?))) {
            Some((s, (before, after))) => [self.spans(before, face, color), vec![s.span(face, color)], self.spans(after, face, color)].concat(),
            None => self.spans(text, face, color),
        }
    }
    /// Item text as the tooltip draws it: keywords underlined, words coloured.
    pub fn spans(&self, text: &str, face: Face, color: Rgba) -> Vec<Span> {
        let mut out = vec![];
        let mut from = 0;
        for (at, (phrase, buff, say)) in self.found(text) {
            words(&text[from..at], face, color, None, None, &mut out);
            let own = if *buff { BUFF } else { color };
            // A word that opens nothing doesn't look as if it did.
            let under = say.as_ref().map(|_| Hsla::from(Rgba { a: own.a * 0.7, ..own }));
            if *buff { out.push(Span { under, say: say.clone(), ..span(phrase.as_str(), face, own) }) } else { words(phrase, face, own, under, say.as_ref(), &mut out) }
            from = at + phrase.len();
        }
        words(&text[from..], face, color, None, None, &mut out);
        out
    }
}
