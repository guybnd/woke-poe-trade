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

#[cfg(test)]
mod tests {
    use super::*;
    use base64::engine::general_purpose::URL_SAFE_NO_PAD as B64;

    fn of(name: &str, w: u32, h: u32) -> Arc<BaseType> {
        let packed = B64.encode(format!(r#"[25,14,{{"f":"2DItems/{name}","w":{w},"h":{h}}}]"#));
        Arc::new(BaseType { ref_name: name.into(), name: name.into(), icon: format!("https://web.poecdn.com/gen/image/{packed}/0/x.png"), ..Default::default() })
    }
    fn own(name: &str, w: u32, h: u32) -> Arc<BaseType> {
        Arc::new(BaseType { ref_name: name.into(), name: name.into(), icon: format!("/images/poe2-art/{name}.png"), w: Some(w), h: Some(h), ..Default::default() })
    }

    #[test]
    fn asks_only_about_art_it_can_read() {
        assert_eq!(art_cells(&[of("A", 1, 1), of("B", 1, 1)], false), Some((1, 1)));
        assert_eq!(art_cells(&[of("A", 2, 1), of("B", 2, 1)], false), None, "PoE 1 belts have sockets of their own");
        assert_eq!(art_cells(&[own("A", 2, 1), own("B", 2, 1)], true), Some((2, 1)));
        assert_eq!(art_cells(&[own("A", 2, 4), of("B", 2, 4)], true), Some((2, 4)));
        assert_eq!(art_cells(&[own("A", 1, 1), own("B", 1, 2)], true), None);
        assert_eq!(art_cells(&[own("A", 3, 3)], true), None);
        assert_eq!(art_cells(&[Arc::new(BaseType::default())], true), None);
        let q = question("text", &[own("A", 2, 1), of("B", 2, 1)], true).unwrap();
        assert_eq!((q["itemText"].as_str(), &q["size"]), (Some("text"), &json!({ "w": 2, "h": 1 })));
        assert_eq!(q["candidates"][0], json!({ "name": "A", "icon": "http://localhost:80/images/poe2-art/A.png" }));
        assert!(q["candidates"][1]["icon"].as_str().unwrap().starts_with("https://web.poecdn.com/gen/image/"));
    }
    #[test]
    fn only_a_sure_answer_is_a_best_match() {
        let (a, b, c) = (of("A", 1, 1), of("B", 1, 1), of("C", 1, 1));
        let ranked = json!([{ "name": "B", "score": 0.9 }, { "name": "A", "score": 0.4 }]);
        let list = [a.clone(), b.clone(), c.clone()];
        assert_eq!(answer(&json!({ "ranked": ranked, "sure": true }), &list), Guess::Best(vec!["B".into()]));
        assert_eq!(answer(&json!({ "ranked": ranked, "sure": false }), &list), Guess::Unsure);
        assert_eq!(answer(&json!({ "ranked": null, "reason": "no-art" }), &list), Guess::None);
        assert_eq!(answer(&json!("nonsense"), &list), Guess::None);
        // Two with one picture are both the match; all with one picture says nothing.
        let twin = Arc::new(BaseType { ref_name: "D".into(), name: "D".into(), icon: b.icon.clone(), ..Default::default() });
        assert_eq!(answer(&json!({ "ranked": ranked, "sure": true }), &[a, b.clone(), twin.clone()]), Guess::Best(vec!["B".into(), "D".into()]));
        assert_eq!(answer(&json!({ "ranked": ranked, "sure": true }), &[b.clone(), twin.clone()]), Guess::Unsure);
        let best = Guess::Best(vec!["B".into(), "D".into()]);
        assert_eq!(best.note([&*b, &*c].into_iter()), None, "it stands first: the tile says it");
        assert_eq!(best.note([&*c, &*b, &*twin].into_iter()).as_deref(), Some("Best match: B or D"));
    }
}
