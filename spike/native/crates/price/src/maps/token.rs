//! A stash search made of short texts: each mod becomes the shortest piece of
//! its line that nothing else on such an item has (TypeScript's regex.ts).
//!
//! What the game's search box does: capitals don't count, "quoted terms" apart
//! by a space must all be found, `|` in a term is or, and `!` at its start
//! turns the whole term round.
use regex::Regex;
use std::cell::LazyCell;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::LazyLock;

/// The game's search box takes no more letters.
pub const MAX_SEARCH: usize = 250;

/// What a map's lines can ask a minimum of, as the settings name it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Min { Quantity, Rarity, PackSize, Quality, Currency, Scarabs, Maps, DivCards }
impl Min {
    pub const ALL: [Min; 8] = [Min::Quantity, Min::Rarity, Min::PackSize, Min::Quality, Min::Currency, Min::Scarabs, Min::Maps, Min::DivCards];
    pub fn key(self) -> &'static str { ["quantity", "rarity", "packSize", "quality", "currency", "scarabs", "maps", "divCards"][self as usize] }
    pub fn label(self) -> &'static str { ["Atlas drops", "Item rarity", "Pack size", "Quality", "More currency", "More threads", "More maps", "More div cards"][self as usize] }
    /// The end of its line on a map ("Atlas Drops: +112%"), which no other line has. `.` is the plus.
    pub fn prefix(self) -> &'static str { ["ops: .", "rity: .", "ze: .", "lity: .", "ncy: .", "eads: .", "aps: .", "rds: ."][self as usize] }
}

/// What a map's tooltip says besides its mods.
pub const TOOLTIP: [&str; 34] = [
    "item class: maps", "rarity: rare", "rarity: magic", "rarity: normal", "map tier: 16", "atlas drops: +100%", "item quantity: +100%", "item rarity: +100%", "monster pack size: +100%", "quality: +20%",
    "more currency: +100%", "more threads: +100%", "more maps: +100%", "more divination cards: +100%", "item level: 83", "corrupted", "unidentified",
    "travel to this map by using it in a personal map device. maps can only be used once.", "delirium reward type", "map",
    // Influence, Conqueror and Citadel: no mods, but on the tooltip.
    "area is influenced by the elder", "area is influenced by the shaper", "map is occupied by the constrictor", "map is occupied by the enslaver", "map is occupied by the eradicator", "map is occupied by the purifier",
    "map contains al-hezmin's citadel", "map contains baran's citadel", "map contains drox's citadel", "map contains veritania's citadel",
    "item quantity increases amount of rewards al-hezmin drops by 20% of its value", "item quantity increases amount of rewards baran drops by 20% of its value",
    "item quantity increases amount of rewards drox drops by 20% of its value", "item quantity increases amount of rewards veritania drops by 20% of its value",
];

/// How texts are compared: small letters, and each number with its sign one `#`.
/// The stat data drops the plus the game shows, so a sign is never relied on.
fn canon(text: &str) -> String {
    static NUMBER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[+-]?[0-9#]+(?:\.[0-9#]+)?").unwrap());
    NUMBER.replace_all(&text.to_lowercase(), "#").into_owned()
}
/// As it's typed: a number may have a sign, and any other `+` would mean something.
fn typed(token: &str) -> String { token.replace('+', ".").replace('#', r"[+-]?\d+") }
/// A letter that means something to the search box or in a regex, `+` aside.
fn special(c: char) -> bool { "\"|!\\.*?()[]{}^$".contains(c) }
/// Two words joined by a single letter ("m h" of "from hits") are in a rare map's random name by chance.
fn joined_by_a_letter(body: &str) -> bool {
    !body.contains(['#', '%', '+']) && body.contains(' ') && body.split(' ').any(|w| w.chars().count() < 2)
}
/// Whether `text` has `body` at `at` letters in, a `+` standing for any letter but a new line.
fn has_at(text: &[u8], at: usize, body: &[u8]) -> bool { text.len() >= at + body.len() && body.iter().zip(&text[at..]).all(|(b, t)| if *b == b'+' { *t != b'\n' } else { b == t }) }

/// Lines to stay clear of, as one text, each between two new lines.
struct Hay(String);
impl Hay {
    fn new<'a>(others: impl Iterator<Item = &'a str>, own: &HashSet<&str>) -> Hay {
        let mut all = String::from("\n");
        for line in others.flat_map(|o| o.split('\n')).filter(|l| !own.contains(l)) { all.push_str(line); all.push('\n') }
        Hay(all)
    }
    fn has(&self, start: bool, body: &str, end: bool) -> bool {
        let text = format!("{}{body}{}", if start { "\n" } else { "" }, if end { "\n" } else { "" });
        if !body.contains('+') { return self.0.contains(&text) }
        (0..self.0.len()).any(|i| has_at(self.0.as_bytes(), i, text.as_bytes()))
    }
}

/// The lines a search's tokens must not find, ready to compare. `ends`: a token may say where a line
/// starts or ends (`^`, `$`). PoE 2's search box finds nothing by those.
pub struct Others { lines: Vec<String>, ends: bool }
impl Others {
    pub fn new<S: AsRef<str>>(all: impl IntoIterator<Item = S>, ends: bool) -> Others { Others { lines: all.into_iter().map(|o| lines_of(o.as_ref())).collect(), ends } }
}
fn lines_of(text: &str) -> String { canon(&text.replace(OR, "\n")) }
/// Between a mod's line and how it reads at another roll ("2 additional Shrines", "an additional Shrine").
pub const OR: char = '\u{1}';
/// The text that finds a mod however it reads: one for both when there is one, or each its own.
pub fn unique_of(target: &str, others: &Others, least: usize) -> Option<String> { one_for_all(target, &each_way(target, others, least)) }
/// A text for each way a mod reads.
fn each_way(target: &str, others: &Others, least: usize) -> Vec<Option<Token>> { target.split(OR).map(|w| token_of(w, others, least)).collect() }
fn one_for_all(target: &str, each: &[Option<Token>]) -> Option<String> {
    let ways: Vec<&str> = target.split(OR).collect();
    let mut all = each.iter().map(|t| t.as_ref().map(Token::text)).collect::<Option<Vec<_>>>()?;
    if all.len() == 1 { return all.pop() }
    let finds = |t: &str| Regex::new(&format!("(?im){t}")).is_ok_and(|re| ways.iter().all(|w| re.is_match(&w.replace('#', "2"))));
    if let Some(one) = all.iter().filter(|t| finds(t)).min_by_key(|t| t.len()) { return Some(one.clone()) }
    all.dedup();
    Some(all.join("|"))
}

/// The shortest search text that finds `target` and none of `others`; its plain
/// text at least `least` letters when it can be. One line at a time: the box takes no
/// line break. A line that reads like one of the target's own isn't in the way: it shows the same text.
/// Without `ends` there may be none, as another line has all of this one and more ("Map contains # additional
/// Azmeri Spirits"): then the text finds that one too.
pub fn unique(target: &str, others: &Others, least: usize) -> Option<String> { token_of(target, others, least).map(|t| t.text()) }
/// A piece of a line, as compared, and whether the line has to start or end there.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Token { start: bool, body: String, end: bool }
impl Token {
    fn text(&self) -> String { format!("{}{}{}", if self.start { "^" } else { "" }, typed(&self.body), if self.end { "$" } else { "" }) }
}
fn token_of(target: &str, others: &Others, least: usize) -> Option<Token> {
    let target = canon(target);
    let own: HashSet<&str> = target.split('\n').collect();
    let lines = || others.lines.iter().flat_map(|o| o.split('\n'));
    let hay = Hay::new(lines(), &own);
    shortest(&target, &hay, least, others.ends).or_else(|| shortest(&target, &hay, 3, others.ends).filter(|_| least > 3))
        .or_else(|| if others.ends { None } else { shortest(&target, &Hay::new(lines().filter(|l| !own.iter().any(|o| l.contains(o))), &own), least, false) })
}
fn shortest(target: &str, hay: &Hay, least: usize, ends: bool) -> Option<Token> {
    let lines: Vec<(&str, Vec<usize>)> = target.split('\n').map(|l| (l, l.char_indices().map(|(i, _)| i).chain([l.len()]).collect())).collect();
    // Whether what starts at a place is already its own: longer is then too.
    let mut alone: Vec<Vec<bool>> = lines.iter().map(|(_, at)| vec![false; at.len()]).collect();
    // Safe first, then short, then by the alphabet.
    let mut best: Option<((bool, usize, String), Token)> = None;
    for len in least..=60 {
        if best.as_ref().is_some_and(|(b, _)| !b.0 && len > b.1) { break }
        for (n, (line, at)) in lines.iter().enumerate() {
            for i in 0..at.len().saturating_sub(len) {
                let body = &line[at[i]..at[i + len]];
                if body.contains(special) { continue }
                let (first, last) = (i == 0, i + len == at.len() - 1);
                let risky = joined_by_a_letter(body);
                // A space at an open end is easily lost, and a number there says nothing.
                let (from, to) = (!body.starts_with([' ', '#']), !body.ends_with([' ', '#']));
                let typed = typed(body);
                for (start, end) in [(false, false), (true, false), (false, true), (true, true)] {
                    if ((start || end) && !ends) || (start && !first) || (end && !last) || (!start && !from) || (!end && !to) { continue }
                    let text = format!("{}{typed}{}", if start { "^" } else { "" }, if end { "$" } else { "" });
                    let mine = (risky, text.len(), text);
                    if best.as_ref().is_some_and(|(b, _)| *b <= mine) { continue }
                    if !alone[n][i] {
                        if hay.has(start, body, end) { continue }
                        if !start && !end { alone[n][i] = true }
                    }
                    best = Some((mine, Token { start, body: body.to_owned(), end }));
                }
            }
        }
    }
    best.map(|b| b.1)
}

/// Finds whole numbers from `n` on: 80 is ([8-9][0-9]|[1-9][0-9][0-9]). `digits`: as long as they get.
pub fn at_least(n: f64, digits: usize) -> String {
    let n = n.floor().clamp(1., 10f64.powi(digits as i32) - 1.) as u64;
    let range = |from: u8| if from == 9 { "9".to_owned() } else { format!("[{from}-9]") };
    let all: Vec<u8> = n.to_string().bytes().map(|b| b - b'0').collect();
    let mut out = vec![];
    // Zeros at the end go with the digit before them.
    let last = all.iter().rposition(|d| *d != 0).unwrap_or(0);
    for i in 0..=last {
        let front: String = all[..i].iter().map(|d| (b'0' + d) as char).collect();
        let rest = "[0-9]".repeat(all.len() - i - 1);
        if i == last { out.push(format!("{front}{}{rest}", range(all[i]))) }
        else if all[i] < 9 { out.push(format!("{front}{}{rest}", range(all[i] + 1))) }
    }
    out.extend((all.len() + 1..=digits).map(|len| format!("[1-9]{}", "[0-9]".repeat(len - 1))));
    if out.len() == 1 { out.remove(0) } else { format!("({})", out.join("|")) }
}

#[derive(Debug, Clone, Default)]
pub struct Input {
    pub avoid: Vec<String>,
    pub want: Vec<String>,
    /// In `Min`'s order.
    pub mins: Vec<(Min, f64)>,
    /// Light up what has a mod to avoid, in place of what can be run.
    pub bad: bool,
    /// One minimum met is enough.
    pub any: bool,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Search {
    pub text: String,
    pub too_long: bool,
    /// Mods with no text of their own.
    pub missing: Vec<String>,
    /// What each mod was shortened to.
    pub tokens: Vec<(String, String)>,
    /// Mods left out to make it fit.
    pub dropped: Vec<String>,
}
impl Search {
    pub fn len(&self) -> usize { woke_base::text::utf16(&self.text) }
    pub fn is_empty(&self) -> bool { self.text.is_empty() }
    pub fn token(&self, of: &str) -> Option<&str> { self.tokens.iter().find(|t| t.0 == of).map(|t| t.1.as_str()) }
    fn long(&self, of: &str) -> usize { self.token(of).map_or(0, str::len) }
}
/// What a token takes up, with its `|`.
pub fn cost(token: &str) -> usize { token.len() + 1 }

/// What tokens are made against: every line of such an item, its other text, the shortest token, and `Others`' `ends`.
pub struct Around<'a> { pub universe: &'a [String], pub extra: &'a [String], pub least: usize, pub ends: bool }

/// Builds one search after another and keeps the texts of the last. With a mod fewer, only what finds
/// that mod's lines is made anew: there is more to stay clear of, so any other text is still the shortest.
pub struct Builder<'a> { on: &'a Around<'a>, /** Each of `on.universe`: in small letters, and its lines. */ universe: Vec<(String, String)>, rest: Vec<String>, avoid: Group, want: Group }
/// The mods to avoid or those wanted, as last built.
#[derive(Default)]
struct Group { /** In small letters. */ mine: HashSet<String>, made: HashMap<String, Made> }
/// A mod's text for each way it reads, and the one the search takes.
struct Made { each: Vec<Option<Token>>, text: Option<String> }
impl<'a> Builder<'a> {
    pub fn new(on: &'a Around<'a>) -> Builder<'a> {
        Builder {
            on, universe: on.universe.iter().map(|u| (u.to_lowercase(), lines_of(u))).collect(),
            rest: TOOLTIP.into_iter().chain(on.extra.iter().map(String::as_str)).map(lines_of).collect(), avoid: Group::default(), want: Group::default(),
        }
    }
    pub fn build(&mut self, input: &Input) -> Search {
        let mut out = Search::default();
        let avoid = self.tokens(&input.avoid, true, &mut out);
        let want = if input.bad { vec![] } else { self.tokens(&input.want, false, &mut out) };
        written(input, &avoid, &want, out)
    }
    fn tokens(&mut self, mods: &[String], avoid: bool, out: &mut Search) -> Vec<String> {
        let last = std::mem::take(if avoid { &mut self.avoid } else { &mut self.want });
        // One that also finds another of its own group changes nothing, and is shorter.
        let mine: HashSet<String> = mods.iter().map(|m| m.to_lowercase()).collect();
        // What there is to stay clear of since the last one. With a mod more, the last texts may not be the shortest.
        let more: Option<Vec<&str>> = mine.is_subset(&last.mine).then(|| self.universe.iter().filter(|u| last.mine.contains(&u.0) && !mine.contains(&u.0)).map(|u| u.1.as_str()).collect());
        let others = LazyCell::new(|| Others { lines: self.universe.iter().filter(|u| !mine.contains(&u.0)).map(|u| &u.1).chain(&self.rest).cloned().collect(), ends: self.on.ends });
        let mut made = last.made;
        made.retain(|m, had| mine.contains(&m.to_lowercase()) && more.as_ref().is_some_and(|more| still_clear(m, &had.each, more)));
        let mut all = BTreeSet::new();
        for m in mods {
            let had = made.entry(m.clone()).or_insert_with(|| { let each = each_way(m, &others, self.on.least); Made { text: one_for_all(m, &each), each } });
            match &had.text { Some(t) => { all.insert(t.clone()); out.tokens.push((m.clone(), t.clone())) } None => out.missing.push(m.clone()) }
        }
        drop(others);
        *(if avoid { &mut self.avoid } else { &mut self.want }) = Group { mine, made };
        all.into_iter().collect()
    }
}
/// Whether a mod's texts find none of `more`, its own lines aside. A way with no text gets none by having more in its way.
fn still_clear(target: &str, each: &[Option<Token>], more: &[&str]) -> bool {
    more.is_empty() || target.split(OR).zip(each).all(|(way, t)| t.as_ref().is_none_or(|t| {
        let way = canon(way);
        !Hay::new(more.iter().copied(), &way.split('\n').collect()).has(t.start, &t.body, t.end)
    }))
}
fn written(input: &Input, avoid: &[String], want: &[String], mut out: Search) -> Search {
    let mut terms = vec![];
    if input.bad { if !avoid.is_empty() { terms.push(format!("\"{}\"", avoid.join("|"))) } }
    else {
        if !avoid.is_empty() { terms.push(format!("\"!{}\"", avoid.join("|"))) }
        if !want.is_empty() { terms.push(format!("\"{}\"", want.join("|"))) }
        let mins: Vec<String> = input.mins.iter().filter(|m| m.1 > 0.).map(|(m, v)| format!("{}{}%", m.prefix(), at_least(*v, 3))).collect();
        if input.any && mins.len() > 1 { terms.push(format!("\"{}\"", mins.join("|"))) } else { terms.extend(mins.iter().map(|m| format!("\"{m}\""))) }
    }
    out.text = terms.join(" ");
    out.too_long = out.len() > MAX_SEARCH;
    out
}
/// Leaves mods out until it fits: wanted ones first, then those to avoid, the
/// least important and longest first. `make` is asked each time: with one mod fewer the
/// others may not share its text (`Builder`).
pub fn trimmed(input: &Input, priority: impl Fn(&str) -> u32, mut make: impl FnMut(&Input) -> Search) -> Search {
    let mut now = input.clone();
    let mut out = make(&now);
    let mut dropped = vec![];
    while out.too_long {
        let pool = if !now.want.is_empty() && !now.bad { &mut now.want } else { &mut now.avoid };
        let Some(at) = (0..pool.len()).min_by_key(|&i| (priority(&pool[i]), std::cmp::Reverse(out.long(&pool[i])))) else { break };
        let gone = pool.remove(at);
        now.avoid.retain(|m| *m != gone);
        now.want.retain(|m| *m != gone);
        dropped.push(gone);
        out = make(&now);
    }
    out.dropped = dropped;
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn numbers_from() {
        assert_eq!([at_least(80., 3), at_least(1., 3), at_least(999., 3), at_least(1200., 4)], ["([8-9][0-9]|[1-9][0-9][0-9])", "([1-9]|[1-9][0-9]|[1-9][0-9][0-9])", "999", "([2-9][0-9][0-9][0-9]|1[2-9][0-9][0-9])"]);
        let re = |n| Regex::new(&format!("^{}$", at_least(n, 3))).unwrap();
        for n in [7, 45, 90, 105, 250] { for v in 1..1000 { assert_eq!(re(n as f64).is_match(&v.to_string()), v >= n, "{v} from {n}") } }
    }
    #[test]
    fn a_text_of_its_own() {
        let of = |t: &str, others: &[&str]| unique(t, &Others::new(others, true), 3);
        assert_eq!(of("Buffs on Players expire #% faster", &["Buffs on Players expire #% slower"]).as_deref(), Some("% f"));
        assert_eq!(of("Same", &["Not the same thing"]).as_deref(), Some("^sam"));
        assert_eq!(of("one two", &["one two three", "zero one two"]).as_deref(), Some("^one two$"));
        // PoE 2's has no ends: another part of the line, or one that finds the longer line too.
        let open = |t: &str, others: &[&str]| unique(t, &Others::new(others, false), 3);
        assert_eq!(open("Same", &["Not the same thing"]), Some("ame".into()));
        assert_eq!(open("one two", &["two three", "zero one"]).as_deref(), Some("ne tw"));
        // A line that reads the same is no reason to have none.
        assert!(of("100% Delirious", &["#% Delirious"]).is_some());
    }
}
