//! Which unique an unidentified one looks like, from its art. The square
//! around the mouse is kept when its text is copied, before the price check
//! draws over it; the price check then asks which candidate it shows. It only
//! puts the likeliest first: every candidate comes back, and none is picked.
//! Ported from main/src/woke/unid-art.ts.
use crate::art::{BIGGEST, CELL, Icon, MARGIN, Square, guess};
use crate::image::{Rect, round};
use crate::{Fetch, Game};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use woke_base::sync::Anyway;

/// Asked for right after the copy; an older square is another item's.
const KEEP: Duration = Duration::from_secs(20);

struct Kept { at: Instant, text: String, square: Square }
type Cells = (i32, i32);
pub struct Unid { game: Arc<dyn Game>, fetch: Option<Arc<Fetch>>, kept: Mutex<Option<Arc<Kept>>>, icons: Mutex<HashMap<(String, Cells), Option<Arc<Icon>>>> }

fn plain(t: &str) -> String { t.replace('\r', "").trim().to_string() }
/// Where item art may come from: the game's site, or the app's own pages.
fn ours(url: &str) -> bool {
    if url.starts_with("https://web.poecdn.com/") { return true }
    let Some(rest) = ["http://localhost:", "http://127.0.0.1:"].iter().find_map(|h| url.strip_prefix(h)) else { return false };
    let Some((port, path)) = rest.split_once('/') else { return false };
    let Some(name) = path.strip_prefix("images/poe2-art/").and_then(|p| p.strip_suffix(".png")) else { return false };
    let name = match name.rsplit_once('.') { Some((n, size)) if size.split_once('x').is_some_and(|(w, h)| [w, h].iter().all(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))) => n, _ => name };
    (2..=5).contains(&port.len()) && port.bytes().all(|b| b.is_ascii_digit()) && !name.is_empty() && name.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'/' | b'-'))
}

impl Unid {
    pub fn new(game: Arc<dyn Game>, fetch: Option<Arc<Fetch>>) -> Unid { Unid { game, fetch, kept: Mutex::default(), icons: Mutex::default() } }

    /// `mouse`: where it was at the key press, in screen pixels.
    pub fn keep(&self, text: &str, mouse: (i32, i32)) {
        let has = |l: &str| text.split('\n').any(|t| t.strip_suffix('\r').unwrap_or(t) == l);
        let kept = (has("Rarity: Unique") && has("Unidentified")).then(|| {
            let b = self.game.bounds()?;
            let (x, y) = (mouse.0 - b.x, mouse.1 - b.y);
            if x < 0 || y < 0 || x >= b.w || y >= b.h { return None }
            let cell = b.h as f64 * CELL;
            let half = |n: i32| round(cell * (n as f64 + MARGIN));
            let (x0, y0) = ((x - half(BIGGEST.0)).max(0), (y - half(BIGGEST.1)).max(0));
            let img = self.game.shot(Rect { x: x0, y: y0, w: b.w.min(x + half(BIGGEST.0)) - x0, h: b.h.min(y + half(BIGGEST.1)) - y0 }).ok()?;
            Some(Arc::new(Kept { at: Instant::now(), text: plain(text), square: Square { img, mouse: (x - x0, y - y0), cell } }))
        }).flatten();
        *self.kept.lock().anyway() = kept;
    }
    /// A failed copy, or another item's, leaves no square behind.
    pub fn forget(&self) { *self.kept.lock().anyway() = None }

    fn icon(&self, url: &str, cells: Cells) -> Result<Option<Arc<Icon>>, String> {
        let key = (url.to_string(), cells);
        if let Some(had) = self.icons.lock().anyway().get(&key) { return Ok(had.clone()) }
        if !ours(url) { return Ok(None) }
        // A failed download is tried again next time.
        let bytes = self.fetch.as_ref().ok_or("No way to get icons")?(url)?;
        let icon = crate::picture::decode(&bytes, 4096 * 4096).ok().and_then(|img| Icon::of(&img, cells)).map(Arc::new);
        self.icons.lock().anyway().insert(key, icon.clone());
        Ok(icon)
    }

    pub fn guess(&self, args: &Value) -> Value {
        let none = |why: &str| json!({ "ranked": null, "reason": why });
        // Every candidate has one size: they share a base.
        let side = |k: &str, most: i32| args["size"][k].as_f64().filter(|n| n.fract() == 0. && *n >= 1. && *n <= most as f64).map(|n| n as i32);
        let cells = side("w", BIGGEST.0).zip(side("h", BIGGEST.1)).unwrap_or((1, 1));
        let list: Vec<(&str, &str)> = args["candidates"].as_array().into_iter().flatten().take(60).map(|c| (c["name"].as_str().unwrap_or(""), c["icon"].as_str().unwrap_or(""))).collect();
        let kept = self.kept.lock().anyway().clone();
        let Some(kept) = kept.filter(|k| k.at.elapsed() <= KEEP && list.len() >= 2 && args["itemText"].as_str().is_some_and(|t| plain(t) == k.text)) else { return none("no-art") };
        // Together: most of the wait is the web's.
        let next = std::sync::atomic::AtomicUsize::new(0);
        let work = || {
            let mut got = vec![];
            while let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed) && let Some((_, url)) = list.get(i) { got.push((i, self.icon(url, cells)?)) }
            Ok::<_, String>(got)
        };
        let new = { let had = self.icons.lock().anyway(); list.iter().filter(|(_, url)| !had.contains_key(&(url.to_string(), cells))).count() };
        let mut icons = vec![None; list.len()];
        let got: Result<Vec<_>, String> = std::thread::scope(|s| {
            let others: Vec<_> = (1..new.min(8)).map(|_| s.spawn(work)).collect();
            let mut all = vec![work()];
            all.extend(others.into_iter().map(|t| t.join().unwrap_or_else(|_| Err("icon".into()))));
            all.into_iter().collect()
        });
        let Ok(got) = got else { return none("icons") };
        for (i, icon) in got.into_iter().flatten() { icons[i] = icon }
        let g = guess(&kept.square.ready(cells), &icons.iter().map(Option::as_deref).collect::<Vec<_>>(), &list.iter().map(|l| l.1).collect::<Vec<_>>());
        json!({ "ranked": g.ranked.iter().map(|(i, score)| json!({ "name": list[*i].0, "score": score })).collect::<Vec<_>>(), "sure": g.sure })
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn art_comes_from_two_places_only() {
        for (url, ok) in [
            ("https://web.poecdn.com/gen/image/x.png", true), ("http://web.poecdn.com/x.png", false), ("https://web.poecdn.com.evil.com/x.png", false), ("http://localhost:8584/images/poe2-art/a/B-c_1.png", true),
            ("http://127.0.0.1:80/images/poe2-art/a.2x4.png", true), ("http://127.0.0.1:80/images/poe2-art/../a.png", false), ("http://localhost:8584/images/other/a.png", false), ("http://localhost:x/images/poe2-art/a.png", false), ("file:///a.png", false),
        ] { assert_eq!(super::ours(url), ok, "{url}") }
    }
}
