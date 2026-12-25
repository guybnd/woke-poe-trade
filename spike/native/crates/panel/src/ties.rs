//! What every item's tooltip and right-click menu needs of the app: prices for
//! an item known by its name, and the menu's buttons that reach other tools.
use super::Market;
use super::edits::Kit;
use super::own::Files;
use super::prices::Sources;
use gpui::{App, Global, Pixels, Point};
use serde_json::Value;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use woke_boss_runs::prefs::Prefs as BossRuns;
use woke_core::ParsedItem;

/// Puts back what a click changed.
pub type Undo = Rc<dyn Fn(&mut App)>;

/// The menu's buttons that lead out of the price check.
pub trait MenuTies {
    /// Types the name into the stash's own search.
    fn stash(&self, name: &str);
    /// Ctrl + Space's own keys, "" for none. None: it's switched off.
    fn search_keys(&self) -> Option<String>;
    fn search(&self, name: &str, cx: &mut App);
    /// The price check of an item that is in no check yet. `listing`: which of your listings it is.
    /// `at`: where the mouse is, in the window's own pixels.
    fn check(&self, item: ParsedItem, listing: Option<String>, at: Point<Pixels>, cx: &mut App);
    /// A page of the trade site.
    fn trade(&self, url: &str, cx: &mut App);
    /// The wiki's page in Item info. `plate`: the item's text down to its name.
    fn wiki(&self, plate: &str, cx: &mut App);
    /// One of its pages there, asked for by name and not with the mouse on the item (Ctrl + Space): it stays on the
    /// side it was on last. `site`: "wiki", "poedb" or "coe", the played game's own.
    fn lookup(&self, site: &'static str, plate: &str, cx: &mut App);
    /// Whether Market watches it. `kind`: poe.ninja's word for it, `variant`: its version, "" for none. None: Market is off.
    fn watched(&self, kind: &str, name: &str, variant: &str) -> Option<bool>;
    /// Whether a tooltip still says what a right-click opens; counts as shown.
    fn menu_hint(&self) -> bool;
    /// The menu was opened: nobody needs telling any more.
    fn menu_known(&self, cx: &mut App);
    fn watch(&self, kind: &str, name: &str, variant: &str, on: bool, cx: &mut App) -> Undo;
}

/// What the last read of the stash holds, for a tooltip's "You have 34". Nothing
/// is asked of the game's site for it.
pub struct Stash { read: Box<dyn Fn(&str) -> Option<Value> + Send + Sync>, last: Mutex<Option<(Instant, String, HashMap<String, f64>)>> }
impl Stash {
    /// `read`: the saved tabs of the league, as `{ tabs: [{ items }] }` or, PoE 2's
    /// stash sync, `{ items }`. It may read files: it's asked off the window's thread.
    pub fn new(read: impl Fn(&str) -> Option<Value> + Send + Sync + 'static) -> Stash { Stash { read: Box::new(read), last: Mutex::default() } }
    pub(crate) fn holds(&self, league: &str, name: &str) -> Option<f64> {
        const FRESH: Duration = Duration::from_secs(30);
        let mut last = self.last.lock().unwrap_or_else(|e| e.into_inner());
        if last.as_ref().is_none_or(|l| l.0.elapsed() > FRESH || l.1 != league) { *last = Some((Instant::now(), league.into(), (self.read)(league).map(|v| count(&v)).unwrap_or_default())) }
        last.as_ref()?.2.get(name).copied()
    }
}
/// A unique by its name; normal, magic and rare items by their base, so a "Superior
/// Strand Map" counts as a Strand Map and a "Blighted Strand Map" stays its own; the rest by type line.
fn count(read: &Value) -> HashMap<String, f64> {
    let mut out = HashMap::new();
    let tabs = read["tabs"].as_array().into_iter().flatten().chain(read["items"].is_array().then_some(read));
    for item in tabs.flat_map(|t| t["items"].as_array().into_iter().flatten()) {
        let text = |k: &str| item[k].as_str().unwrap_or("");
        let frame = item["frame"].as_u64().or(item["frameType"].as_u64()).unwrap_or(0);
        let (name, line, base) = (text("name"), text("typeLine"), text("baseType"));
        let blight = ["Blighted ", "Blight-ravaged "].into_iter().find(|b| line.starts_with(b)).unwrap_or("");
        let key = if matches!(frame, 3 | 9 | 10) && !name.is_empty() { name.to_owned() } else if frame <= 2 && !base.is_empty() { format!("{blight}{base}") } else { line.to_owned() };
        *out.entry(key).or_default() += item["stack"].as_f64().filter(|n| *n > 0.).unwrap_or(1.);
    }
    out
}

#[derive(Default)]
pub struct Ties { pub market: Option<Market>, pub sources: Option<Sources>, pub kit: Option<Arc<Kit>>, pub menu: Option<Rc<dyn MenuTies>>, pub stash: Option<Arc<Stash>>, /** What the app has saved. */ pub files: Option<Files>, /** Boss runs' own numbers, PoE 1's. */ pub bosses: Arc<BossRuns> }
impl Global for Ties {}

pub(crate) fn menu(cx: &App) -> Option<Rc<dyn MenuTies>> { cx.try_global::<Ties>()?.menu.clone() }

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn the_stash_is_counted_by_name() {
        let tabs = json!({ "tabs": [{ "items": [{ "name": "", "typeLine": "Orb of Annulment", "frame": 5, "stack": 30 }, { "name": "", "typeLine": "Orb of Annulment", "frame": 5, "stack": 4 },
            { "name": "Headhunter", "typeLine": "Leather Belt", "frame": 3, "stack": 0 }, { "name": "", "typeLine": "Superior Strand Map", "baseType": "Strand Map", "frame": 0, "stack": 1 },
            { "name": "", "typeLine": "Blighted Strand Map", "baseType": "Strand Map", "frame": 0, "stack": 1 }] }] });
        let one = Stash::new(move |_| Some(tabs.clone()));
        assert_eq!(["Orb of Annulment", "Headhunter", "Strand Map", "Blighted Strand Map", "Leather Belt"].map(|n| one.holds("L", n)), [Some(34.), Some(1.), Some(1.), Some(1.), None]);
        let two = Stash::new(|_| Some(json!({ "items": [{ "name": "", "typeLine": "Iron Rune", "frameType": 5, "stack": 3 }] })));
        assert_eq!(two.holds("L", "Iron Rune"), Some(3.));
        assert_eq!(Stash::new(|_| None).holds("L", "Iron Rune"), None);
    }
}
