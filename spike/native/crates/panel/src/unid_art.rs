//! Which of the uniques an unidentified one can be its picture shows. The app
//! keeps the picture taken at the key press and answers; this asks, and the
//! tiles go by it. It only suggests: the player picks, however clear the match.
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde_json::{Value, json};
use std::sync::Arc;
use woke_core::BaseType;

/// Takes {itemText, candidates: [{name, icon}], size: {w, h}}, best called off the
/// drawing thread. Answers {ranked: [{name, score}] or null, sure}.
pub type ArtLook = Arc<dyn Fn(Value) -> Value + Send + Sync>;

/// How long an answer is waited for at all.
pub(crate) const GIVE_UP: std::time::Duration = std::time::Duration::from_secs(10);

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) enum Guess {
    /// Nothing to say: no picture, or art that isn't read.
    #[default]
    None,
    Reading,
    /// Read, but it fits no unique clearly (a chat link, art half off the slot).
    Unsure,
    /// The unique it shows, more than one when they share the same art.
    Best(Vec<String>),
}
impl Guess {
    pub(crate) fn is_best(&self, name: &str) -> bool { matches!(self, Guess::Best(names) if names.iter().any(|n| n == name)) }
    /// The line over the tiles. `rows`: their names, as they stand.
    pub(crate) fn note<'a>(&self, rows: impl Iterator<Item = &'a BaseType>) -> Option<String> {
        match self {
            Guess::None => None,
            Guess::Reading => Some("Reading the art…".into()),
            Guess::Unsure => Some("Not clear from the art: pick one.".into()),
            Guess::Best(_) => {
                let rows: Vec<_> = rows.collect();
                // The answer came after the tiles: its tile stays put, so say which.
                rows.first().filter(|r| !self.is_best(&r.ref_name))?;
                Some(format!("Best match: {}", rows.iter().filter(|r| self.is_best(&r.ref_name)).map(|r| r.name.as_str()).collect::<Vec<_>>().join(" or ")))
            }
        }
    }
}

type Cells = (u32, u32);
fn is_own_art(icon: &str) -> bool { icon.starts_with("/images/poe2-art/") }
/// poecdn icon links carry the item's size: /gen/image/<base64 of [.., .., { w, h }]>/...
fn icon_cells(url: &str) -> Option<Cells> {
    let packed = url.split_once("/gen/image/")?.1;
    let packed = packed.split(|c: char| !c.is_ascii_alphanumeric() && c != '-' && c != '_').next()?;
    let opts: Value = serde_json::from_slice(&URL_SAFE_NO_PAD.decode(packed).ok()?).ok()?;
    Some((opts[2]["w"].as_u64()? as u32, opts[2]["h"].as_u64()? as u32))
}
/// How high the picture of these stands for its width. The first one's: they share a base.
pub(crate) fn tallness(list: &[Arc<BaseType>]) -> f32 {
    let size = |b: &Arc<BaseType>| icon_cells(&b.icon).or(b.w.zip(b.h)).filter(|s| s.0 > 0 && s.1 > 0);
    list.first().and_then(size).map_or(1., |(w, h)| h as f32 / w as f32)
}
/// The size the art is read at; none for the plain list. PoE 1 reads one-slot
/// items only (sockets and links are drawn over bigger art); PoE 2 also reads
/// belts, armour and weapons up to 2x4. The candidates share a base, so a size.
fn art_cells(list: &[Arc<BaseType>], poe2: bool) -> Option<Cells> {
    // Art shipped with the app has no size in its path: the item's.
    let size = |b: &Arc<BaseType>| icon_cells(&b.icon).or_else(|| if is_own_art(&b.icon) { b.w.zip(b.h).filter(|s| s.0 > 0 && s.1 > 0) } else { None });
    let first = size(list.first()?)?;
    if !list.iter().all(|b| size(b) == Some(first)) { return None }
    (first == (1, 1) || (poe2 && first.0 <= 2 && first.1 <= 4)).then_some(first)
}

/// What to ask about these; none for art that isn't read.
pub(crate) fn question(text: &str, list: &[Arc<BaseType>], poe2: bool) -> Option<Value> {
    let (w, h) = art_cells(list, poe2)?;
    // The app's own pictures are asked for by an address too, as today's pages do.
    let url = |icon: &str| if is_own_art(icon) { format!("http://localhost:80{icon}") } else { icon.into() };
    Some(json!({ "itemText": text, "candidates": list.iter().map(|b| json!({ "name": b.ref_name, "icon": url(&b.icon) })).collect::<Vec<_>>(), "size": { "w": w, "h": h } }))
}
pub(crate) fn answer(said: &Value, list: &[Arc<BaseType>]) -> Guess {
    let Some(ranked) = said["ranked"].as_array() else { return Guess::None };
    // A weak match is no match: a wrong "best match" misleads more than none.
    let best = said["sure"].as_bool().filter(|sure| *sure).and_then(|_| ranked.first()?["name"].as_str()).and_then(|n| list.iter().find(|b| b.ref_name == n));
    let names: Vec<String> = best.map_or(vec![], |best| list.iter().filter(|b| b.icon == best.icon).map(|b| b.ref_name.clone()).collect());
    // All of them share one art: marking every tile says nothing.
    if names.is_empty() || names.len() == list.len() { Guess::Unsure } else { Guess::Best(names) }
}
