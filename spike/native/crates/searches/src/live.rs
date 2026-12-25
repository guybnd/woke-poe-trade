//! A live search on the trade site: what its page is asked while it's open, and
//! what is new since the player last looked. The page is only read, nothing is requested.
use serde_json::Value;
use std::time::Duration;

/// How often the page of a live search is asked. No other page ever is.
pub const EVERY: Duration = Duration::from_millis(1500);
/// How many results it lists, and the newest three.
pub const SCRIPT: &str = "(() => { const all = document.querySelectorAll('.resultset > .row[data-id]'); const words = (r, at) => ((r.querySelector(at) || {}).innerText || '').replace(/\\s+/g, ' ').trim(); \
    return { count: all.length, latest: Array.from(all).slice(0, 3).map(r => ({ name: words(r, '.itemName'), price: words(r, '[data-field=\"price\"]') })) } })()";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Found { pub name: String, pub price: String }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Rows { pub count: usize, pub latest: Vec<Found> }
/// The script's answer, as JSON. None: the page was changing.
pub fn read(answer: &str) -> Option<Rows> {
    let v: Value = serde_json::from_str(answer).ok()?;
    // A page can say anything: no more than a card has room for.
    let short = |v: &Value, most| v.as_str().unwrap_or("").chars().take(most).collect();
    Some(Rows { count: v["count"].as_u64()?.min(100_000) as usize, latest: v["latest"].as_array().into_iter().flatten().take(3).map(|r| Found { name: short(&r["name"], 120), price: short(&r["price"], 60) }).collect() })
}

/// Since it was opened.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Live {
    /// Since you last looked.
    pub unseen: usize,
    /// On the page; None until it answered.
    pub total: Option<usize>,
    /// The newest, as they were when something new came.
    pub latest: Vec<Found>,
    /// Counts up with each time something new came.
    pub came: u32,
}
impl Live {
    /// True: there is something new.
    pub fn hear(&mut self, rows: Rows) -> bool {
        // What it opened with isn't new.
        let more = self.total.map_or(0, |had| rows.count.saturating_sub(had));
        self.total = Some(rows.count);
        if more == 0 { return false }
        self.unseen = self.unseen.saturating_add(more);
        self.latest = rows.latest;
        self.came += 1;
        true
    }
    /// For a moment next to its icon: "Mageblood · 120 divine".
    pub fn line(&self) -> Option<String> { self.latest.first().map(|r| format!("{} · {}", if r.name.is_empty() { "New result" } else { &r.name }, r.price)) }
}
