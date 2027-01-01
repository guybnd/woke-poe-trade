//! Island Rumours (PoE 2): which one a handwritten line is, and how good. Ported from rumours.ts.
use super::text::{apart, words};
use serde::Deserialize;
use std::sync::LazyLock;
use woke_net::boss2::Fight;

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
type Names<T = Rumour> = Vec<(String, &'static T)>;
static LINES: LazyLock<Names> = LazyLock::new(|| RUMOURS.iter().flat_map(|r| std::iter::once(&r.name).chain(&r.aliases).map(move |t| (words(t), r))).filter(|(t, _)| !t.is_empty()).collect());
static MAPS: LazyLock<Names> = LazyLock::new(|| RUMOURS.iter().map(|r| (words(&r.map), r)).collect());

/// Where PoE 2's bosses are fought.
static ARENAS: LazyLock<Names<Fight>> = LazyLock::new(|| woke_net::boss2::arenas().map(|(m, f)| (words(m), f)).collect());

/// Edits a line may be off by. Map titles are in the clean block font: fewer.
const OFF: (usize, usize) = (9, 3);
/// The best must beat a different rumour by this many edits.
const MARGIN: usize = 2;

fn nearest<T>(names: &Names<T>, text: &str, most: usize) -> Option<&'static T> {
    let text = words(text);
    if text.is_empty() { return None }
    let (mut best, mut next): (Option<(usize, &'static T)>, Option<usize>) = (None, None);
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
    // Read to the letter it is that one, however near another is: The Patriarch Halls, The Matriarch Halls.
    best.filter(|(d, _)| next.is_none_or(|n| n - d >= MARGIN || *d == 0 && n > 0)).map(|b| b.1)
}
pub fn of_line(line: &str) -> Option<&'static Rumour> { nearest(&LINES, line, OFF.0) }
/// Who is fought on this map. Fewer edits than an island's: Arid Reservoir is not Sacred Reservoir.
pub fn boss_of(title: &str) -> Option<&'static Fight> { nearest(&ARENAS, title, 2) }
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
