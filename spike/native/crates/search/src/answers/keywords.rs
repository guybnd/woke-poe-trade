//! "onslaught", "what is blind": one of the game's own words, what it means, and
//! what has it in its text.
use super::*;
use super::passives::Tree;
use super::pool::{Mods, kind_label};
use crate::text::one_line;
use crate::world::Ordered;
use serde::Deserialize;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::Arc;
use woke_base::text::finished;
use woke_core::data::Namespace;
use woke_net::related::locale_cmp;
use woke_net::related::tips::Poe2Unique;
use woke_search_rows::Row;

#[derive(Default, Deserialize)]
struct File { #[serde(default)] k: Ordered<(String, String)>, #[serde(default)] p: Vec<(String, String)> }
struct Word { id: String, term: String, means: String, phrases: Vec<String> }
/// A word's place in `all`, by its id and by the letters it starts with.
struct Words { all: Vec<Word>, ids: HashMap<String, usize>, by_letter: HashMap<char, Vec<(String, usize)>> }
fn low(s: &str) -> String { one_line(&s.to_lowercase().replace(['’', '`'], "'")) }
impl Words {
    fn read(w: &World) -> Words {
        let file: File = w.json(if w.poe2 { "poe2/keywords.json" } else { "tips/keywords.json" });
        let mut all: Vec<Word> = file.k.0.into_iter().filter_map(|(id, (term, means))| Some(Word { id, means: finished(&means)?.into(), term, phrases: vec![] })).collect();
        let ids: HashMap<String, usize> = all.iter().enumerate().map(|(i, w)| (w.id.clone(), i)).collect();
        let mut by_letter: HashMap<char, Vec<(String, usize)>> = HashMap::new();
        for (phrase, id) in file.p {
            let (Some(i), Some(first)) = (ids.get(&id), phrase.chars().next()) else { continue };
            all[*i].phrases.push(phrase.clone());
            by_letter.entry(first).or_default().push((phrase, *i));
        }
        // Longest first, so "Critical Hit" wins over "Critical".
        for l in by_letter.values_mut() { l.sort_by_key(|p| std::cmp::Reverse(p.0.len())) }
        Words { all, ids, by_letter }
    }
    /// The words it has, and the text as it's read. "[Id|shown]" links are the
    /// game's own; other text has a word where a phrase of it stands by itself.
    fn split(&self, text: &str) -> (String, Vec<usize>) {
        let (mut out, mut found, mut last) = (String::new(), vec![], 0);
        for m in re!(r"\[([^\]|\n]+)(?:\|([^\]\n]+))?\]").captures_iter(text) {
            let all = m.get(0).map_or(0..0, |m| m.range());
            self.plain(&text[last..all.start], &mut found);
            out.push_str(&text[last..all.start]);
            found.extend(self.ids.get(m[1].trim()));
            out.push_str(m.get(2).unwrap_or(m.get(1).unwrap_or_else(|| m.get(0).expect("the match"))).as_str().trim());
            last = all.end;
        }
        self.plain(&text[last..], &mut found);
        out.push_str(&text[last..]);
        (out, found)
    }
    fn plain(&self, text: &str, found: &mut Vec<usize>) {
        let joins = |c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '\'' | '-');
        let (mut at, mut inside) = (0, false);
        while let Some(c) = text[at..].chars().next() {
            let hit = if inside { None } else { self.by_letter.get(&c).and_then(|l| l.iter().find(|(p, _)| text[at..].strip_prefix(p.as_str()).is_some_and(|r| !r.starts_with(joins)))) };
            match hit {
                Some((p, i)) => { found.push(*i); at += p.len(); inside = p.ends_with(joins) }
                None => { inside = joins(c); at += c.len_utf8() }
            }
        }
    }
}

/// How a row about it reads.
#[derive(Clone, Copy, PartialEq)]
enum Is { Item, Mod, Passive, Word }
struct Mention { name: Arc<str>, line: String, is: Is }
/// A kind of thing, and which of it have a word, by the word's place.
struct Source { label: &'static str, by: HashMap<usize, Vec<Mention>> }
struct Sources(Vec<Source>);
/// Each sentence on its own: a row shows the one with the word.
fn sentences(text: &str) -> Vec<&str> {
    let mut out = vec![];
    for line in text.split('\n') {
        let mut from = 0;
        for m in re!(r"[.!?]\s+").find_iter(line) {
            if line[m.end()..].starts_with(|c: char| c.is_ascii_uppercase()) { out.push(&line[from..m.start() + 1]); from = m.end() }
        }
        out.push(&line[from..]);
    }
    out.into_iter().map(str::trim).filter(|s| !s.is_empty()).collect()
}
struct Reader<'a> { words: &'a Words, out: Vec<Source> }
impl Reader<'_> {
    fn add<'t>(&mut self, label: &'static str, things: impl Iterator<Item = (String, Is, Vec<std::borrow::Cow<'t, str>>)>) {
        let mut by: HashMap<usize, Vec<Mention>> = HashMap::new();
        for (name, is, lines) in things {
            let (name, mut seen): (Arc<str>, HashSet<usize>) = (name.into(), HashSet::new());
            for line in lines.iter().filter_map(|l| finished(l)).flat_map(sentences) {
                let (line, found) = self.words.split(line);
                for i in found { if seen.insert(i) { by.entry(i).or_default().push(Mention { name: name.clone(), line: line.clone(), is }) } }
            }
        }
        self.out.push(Source { label, by });
    }
}
fn sources(w: &World) -> Sources {
    use std::borrow::Cow;
    let words = w.kept(Words::read);
    let mut r = Reader { words: &words, out: vec![] };
    if w.poe2 {
        #[derive(Default, Deserialize)]
        struct Uniques { uniques: Ordered<Poe2Unique> }
        #[derive(Default, Deserialize)]
        #[serde(default)]
        struct Texts { gems: Ordered<Gem>, stackables: Ordered<Stack> }
        #[derive(Deserialize)]
        struct Gem { text: Option<String> }
        #[derive(Default, Deserialize)]
        #[serde(default)]
        struct Stack { text: Option<String>, /** As the game has it since the wiki's. */ now: Option<String>, stats: Vec<String>, augment: Option<Augment> }
        #[derive(Default, Deserialize)]
        #[serde(default)]
        struct Augment { stats: Vec<String>, bonded: Vec<String> }
        let mut uniques: Uniques = w.json("poe2/uniques.json");
        let skills = super::poe2::skills(w);
        uniques.uniques.0.iter_mut().for_each(|(n, u)| skills.give(n, u));
        r.add("Uniques", uniques.uniques.0.iter().map(|(n, u)| (n.clone(), Is::Item, unique_lines(u).into_iter().map(Cow::Owned).collect())));
        let texts: Texts = w.json("poe2/item-text.json");
        r.add("Gems", texts.gems.0.iter().filter_map(|(n, g)| Some((n.clone(), Is::Item, vec![Cow::Borrowed(g.text.as_deref().filter(|t| !t.is_empty())?)]))));
        r.add("Currency and Runes", texts.stackables.0.iter().map(|(n, s)| (n.clone(), Is::Item, s.now.iter().chain(&s.text).filter(|t| !t.is_empty()).take(1).chain(&s.stats).chain(s.augment.iter().flat_map(|a| a.stats.iter().chain(&a.bonded))).map(|l| Cow::Owned(varies(l))).collect())));
    } else {
        let index = w.kept(crate::mods::Index::read);
        // Its Vestigial lines are at the end of the list.
        let mut all: std::collections::BTreeMap<&str, Vec<Cow<str>>> = Default::default();
        for (unique, line) in index.own_lines() { all.entry(unique).or_default().push(line.into()) }
        r.add("Uniques", all.into_iter().map(|(n, l)| (n.into(), Is::Item, l)));
    }
    let mods = Mods::of(w);
    // "+(30-39) to maximum Life" and "+(40-49) to maximum Life" are one wording.
    let (mut at, mut all) = (HashMap::<String, usize>::new(), Vec::<(&str, BTreeSet<String>)>::new());
    for kind in mods.kinds() {
        let label = kind_label(kind);
        for text in mods.rolls(kind).iter().map(|m| m.text).chain(mods.essences(kind).iter().map(|e| e.text)).chain(mods.desecrated(kind).iter().map(|m| m.text)).chain(mods.otherworldly(kind).iter().map(|m| m.text)) {
            let i = *at.entry(re!(r"\(?-?[0-9]+(?:\.[0-9]+)?(?:-[0-9]+(?:\.[0-9]+)?)?\)?").replace_all(text, "#").into_owned()).or_insert_with(|| { all.push((text, BTreeSet::new())); all.len() - 1 });
            if !all[i].1.contains(&label) { all[i].1.insert(label.clone()); }
        }
    }
    r.add("Mods", all.into_iter().map(|(text, kinds)| {
        let (n, first) = (kinds.len(), kinds.into_iter().take(3).collect::<Vec<_>>().join(", "));
        (if n > 3 { format!("{first} +{}", n - 3) } else { first }, Is::Mod, vec![text.into()])
    }));
    let (tree, mut seen) = (Tree::of(w), HashSet::new());
    r.add("Passives", tree.all.iter().filter(|p| !p.anoint_only && seen.insert(&p.name)).map(|p| (p.name.clone(), Is::Passive, p.lines.iter().map(|l| l.as_str().into()).collect())));
    // PoE 2's Gelid Fangs is a skill and its gem.
    let is_item = |n: &str| [Namespace::Unique, Namespace::Item, Namespace::Gem].into_iter().any(|ns| w.data.items_by_ref(ns, n).is_some_and(|l| !l.is_empty()));
    r.add("Keywords", words.all.iter().map(|k| (k.term.clone(), if is_item(&k.term) { Is::Item } else { Is::Word }, vec![k.means.as_str().into()])));
    Sources(r.out)
}

/// PoE 2's text keeps "#" for a number each copy has its own ("Area Level: #").
pub fn varies(line: &str) -> String {
    if let Some(m) = re!(r"(?i)^(.*\bto )level #$").captures(line) { return format!("{}a level that varies", &m[1]) }
    if let Some(m) = re!(r"^([^<]+): <(.+)>$").captures(line).filter(|m| m[1] == m[2]) { return format!("{}: varies", &m[1]) }
    re!(r"^([^#]+: )#(?:/([0-9]+))?$").captures(line).map_or(line.into(), |m| m.get(2).map_or_else(|| format!("{}varies", &m[1]), |n| format!("{}varies, out of {}", &m[1], n.as_str())))
}
/// Every mod line of a PoE 2 unique.
pub fn unique_lines(u: &Poe2Unique) -> Vec<String> {
    use super::worth::shown;
    shown(&u.implicit).map(|l| varies(&l)).chain(shown(&u.explicit)).chain(u.variants.iter().flat_map(|v| shown(&v.implicit).chain(shown(&v.explicit)))).collect()
}

pub fn look_up(w: &World, typed: &str, ask: &Ask) -> Vec<Card> {
    /// Rows a kind of thing lists.
    const MOST: usize = 25;
    const CARDS: usize = 2;
    let q = low(typed);
    let Some(word) = re!(r"^(?:what (?:is|are|does) |define |keyword:? )?(.+?)(?: keywords?| means?| meaning)?\??$").captures(&q).map(|m| m[1].to_string()).filter(|w| w.encode_utf16().count() >= 3) else { return vec![] };
    let words = w.kept(Words::read);
    // The term first ("Blind"), then a phrase that links to it ("Blinded").
    let mut hits: Vec<usize> = (0..words.all.len()).filter(|i| low(&words.all[*i].term) == word).collect();
    hits.extend((0..words.all.len()).filter(|i| low(&words.all[*i].term) != word && words.all[*i].phrases.iter().any(|p| low(p) == word)));
    hits.truncate(CARDS);
    if hits.is_empty() { return vec![] }
    let all = w.kept(sources);
    hits.into_iter().map(|i| {
        let k = &words.all[i];
        let mut total = 0;
        let parts: Vec<Section> = all.0.iter().filter_map(|s| {
            let price = |m: &Mention| if m.is == Is::Item { ask.cx.price(&m.name).unwrap_or(-1.) } else { -1. };
            let mut list: Vec<(f64, &Mention)> = s.by.get(&i)?.iter().filter(|m| *m.name != *k.term).map(|m| (price(m), m)).collect();
            if list.is_empty() { return None }
            total += list.len();
            // Items priciest first, the rest by name.
            list.sort_by(|a, b| b.0.total_cmp(&a.0).then_with(|| locale_cmp(&a.1.name, &b.1.name)));
            let count = if list.len() > MOST { format!("{MOST} of {}", list.len()) } else { list.len().to_string() };
            Some(Section::rows(list.iter().take(MOST).map(|(_, m)| {
                let row = Row::new(&*m.name).value(&m.line);
                let row = if m.is == Is::Item { row.item(&*m.name) } else { row };
                let why = match m.is { Is::Passive => Some("a passive, not an item"), Is::Word => Some("a game keyword, not an item"), _ => None };
                // A keyword's own card, for one that's an item too.
                let row = if m.is == Is::Passive || s.label == "Keywords" { row.action(Action::search(format!("Search {}", m.name), &*m.name)) } else { row };
                Row { not_item: why.map(String::from), ..row }
            }).collect()).label(format!("{} · {count}", s.label)))
        }).collect();
        let means = words.split(&k.means).0.split('\n').map(str::trim).filter(|l| !l.is_empty()).map(String::from).collect();
        let sub = if total > 0 { format!("Keyword · {}", crate::text::count(total, "mention")) } else { "Keyword".into() };
        Card { not_item: Some("a game keyword, not an item".into()), ..Card::new(format!("keyword:{}", k.id), "Keywords", &k.term, sub, "fas fa-book-open") }
            .section(Section::text(means)).sections(if total == 0 { vec![Section::line("Nothing else mentions it.")] } else { parts })
    }).collect()
}
