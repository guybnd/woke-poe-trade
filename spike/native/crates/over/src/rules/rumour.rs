//! Island Rumours (PoE 2): which one a handwritten line is, and how good. Ported from rumours.ts.
use super::text::{apart, words};
use serde::Deserialize;
use std::sync::LazyLock;

#[derive(Debug, Deserialize)]
pub struct Rumour {
    pub id: String,
    pub name: String,
    /// Other wordings the game prints.
    aliases: Vec<String>,
    /// The map it charts, and what that map is good for.
    pub map: String,
    pub mods: String,
    pub rating: String,
}
#[derive(Deserialize)]
struct File { rumours: Vec<Rumour> }
static RUMOURS: LazyLock<Vec<Rumour>> = LazyLock::new(|| serde_json::from_str::<File>(include_str!("../../../../../../renderer/src/web/woke/runeshape/data/rumours.json")).expect("the app's own file").rumours);
type Names = Vec<(String, &'static Rumour)>;
static LINES: LazyLock<Names> = LazyLock::new(|| RUMOURS.iter().flat_map(|r| std::iter::once(&r.name).chain(&r.aliases).map(move |t| (words(t), r))).filter(|(t, _)| !t.is_empty()).collect());
static MAPS: LazyLock<Names> = LazyLock::new(|| RUMOURS.iter().map(|r| (words(&r.map), r)).collect());

/// Edits a line may be off by. Map titles are in the clean block font: fewer.
const OFF: (usize, usize) = (9, 3);
/// The best must beat a different rumour by this many edits.
const MARGIN: usize = 2;

fn nearest(names: &Names, text: &str, most: usize) -> Option<&'static Rumour> {
    let text = words(text);
    if text.is_empty() { return None }
    let (mut best, mut next): (Option<(usize, &Rumour)>, Option<usize>) = (None, None);
    for &(ref name, r) in names {
        let Some(d) = apart(&text, name, most) else { continue };
        match best {
            Some((was, b)) if d >= was => if !std::ptr::eq(b, r) && next.is_none_or(|n| d < n) { next = Some(d) },
            _ => {
                // A rumour's own other wording isn't a competing answer.
                if let Some((was, b)) = best && !std::ptr::eq(b, r) { next = Some(was) }
                best = Some((d, r));
            }
        }
    }
    best.filter(|(d, _)| next.is_none_or(|n| n - d >= MARGIN)).map(|b| b.1)
}
pub fn of_line(line: &str) -> Option<&'static Rumour> { nearest(&LINES, line, OFF.0) }
pub fn of_map(title: &str) -> Option<&'static Rumour> { nearest(&MAPS, title, OFF.1) }

fn rank(rating: &str) -> usize {
    const ORDER: [&str; 9] = ["S+", "S", "A+", "A", "B+", "B", "C+", "C", "D"];
    ORDER.iter().position(|r| *r == rating.trim().to_uppercase()).unwrap_or(ORDER.len())
}
/// Each line's rumour, and which line has the best: the first on a tie.
pub fn rate<'a>(lines: impl Iterator<Item = &'a str>) -> (Vec<Option<&'static Rumour>>, Option<usize>) {
    let all: Vec<_> = lines.map(of_line).collect();
    let best = all.iter().enumerate().filter_map(|(i, r)| Some((rank(&(*r)?.rating), i))).min().map(|b| b.1);
    (all, best)
}
