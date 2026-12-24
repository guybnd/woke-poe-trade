//! Which tips and tours the player is done with. They are kept in the settings
//! (`woke.hints`), where today's app and the tools' pages keep theirs
//! (shared/hints.ts), so one seen there doesn't come again here, and the one
//! Tips switch rules them all. The app fills this in and writes down what
//! changes; a window only asks.
use serde_json::{Value, json};
use std::sync::{Mutex, MutexGuard, OnceLock};

#[derive(Default)]
struct Tips { hints: Value, /** Not in the settings yet. */ news: Vec<News> }
enum News { Done(String), Shown(String, u64), Checks(u64) }
static TIPS: Mutex<Tips> = Mutex::new(Tips { hints: Value::Null, news: vec![] });
static TELL: OnceLock<Box<dyn Fn() + Send + Sync>> = OnceLock::new();

fn tips() -> MutexGuard<'static, Tips> { TIPS.lock().unwrap_or_else(|e| e.into_inner()) }
/// Whether a tip may show now, and how often the overlay was opened.
static HERE: Mutex<(bool, bool, u64)> = Mutex::new((true, false, 0));
fn here_now() -> MutexGuard<'static, (bool, bool, u64)> { HERE.lock().unwrap_or_else(|e| e.into_inner()) }
/// `open`: the overlay has the keyboard; `calm`: in a town or hideout, or nobody knows where.
/// Never over a fight.
pub fn place(open: bool, calm: bool) {
    let mut h = here_now();
    if open && !h.1 { h.2 += 1 }
    (h.0, h.1) = (open || calm, open);
}
pub fn may_show() -> bool { here_now().0 }

/// Told when something is to be written down (`keep`).
pub fn heard_by(f: impl Fn() + Send + Sync + 'static) { let _ = TELL.set(Box::new(f)); }

fn put(hints: &mut Value, n: &News) {
    if !hints.is_object() { *hints = json!({}) }
    match n {
        News::Done(id) => {
            if !hints["done"].is_array() { hints["done"] = json!([]) }
            if !done(hints, id) && let Some(d) = hints["done"].as_array_mut() { d.push(id.as_str().into()) }
        }
        News::Shown(id, n) => {
            if !hints["shows"].is_object() { hints["shows"] = json!({}) }
            hints["shows"][id] = (*n).into();
        }
        News::Checks(n) => hints["checks"] = (*n).into(),
    }
}
fn news(n: News) {
    let mut t = tips();
    put(&mut t.hints, &n);
    t.news.push(n);
    drop(t);
    if let Some(tell) = TELL.get() { tell() }
}
fn done(hints: &Value, id: &str) -> bool { hints["done"].as_array().is_some_and(|d| d.iter().any(|d| d == id)) }

/// The settings as they are now, `woke` of them. What was noted meanwhile goes
/// in first: true when that changed them.
pub fn keep(woke: &mut Value) -> bool {
    let mut t = tips();
    let news = std::mem::take(&mut t.news);
    // Before the first setup there is no place for it, as in today's app.
    let changed = woke.is_object() && !news.is_empty();
    if changed { for n in &news { put(&mut woke["hints"], n) } }
    t.hints = woke["hints"].clone();
    changed
}

/// Tips are off in Settings.
pub fn off() -> bool { tips().hints["off"] == true }
/// Tips are off, or this one is done with.
pub fn gone(id: &str) -> bool { let t = tips(); t.hints["off"] == true || done(&t.hints, id) }
pub fn shows(id: &str) -> u64 { tips().hints["shows"][id].as_u64().unwrap_or(0) }
/// Whether it may show in this overlay open, counting it if so.
pub fn take(id: &str, most: u64) -> bool {
    let n = shows(id);
    if gone(id) || n >= most { return false }
    news(News::Shown(id.into(), n + 1));
    true
}
/// The same for a line that stays through many windows: one overlay open counts once.
pub fn line(id: &str, most: u64) -> bool {
    static COUNTED: Mutex<Vec<(String, u64)>> = Mutex::new(vec![]);
    let open = here_now().2;
    let mut counted = COUNTED.lock().unwrap_or_else(|e| e.into_inner());
    if counted.iter().any(|c| c.0 == id && c.1 == open) { return !gone(id) }
    let on = take(id, most);
    if on { counted.retain(|c| c.0 != id); counted.push((id.into(), open)) }
    on
}
/// The player did what it says, or closed it.
pub fn retire(id: &str) { if !done(&tips().hints, id) { news(News::Done(id.into())) } }

/// Price checks opened in the window while tips were on: one more.
pub fn count_check() -> u64 {
    let n = tips().hints["checks"].as_u64().unwrap_or(0);
    if off() { return n }
    news(News::Checks(n + 1));
    n + 1
}

#[cfg(test)]
mod tests {
    use super::*;

    // One test: the tips are the whole app's.
    #[test]
    fn as_the_settings_have_them() {
        // Seen in today's app, and shown twice there.
        let mut woke = json!({ "hints": { "done": ["price-check-tour"], "shows": { "keys": 2 }, "checks": 7, "since": "2026-12-01" } });
        assert!(!keep(&mut woke));
        assert!(gone("price-check-tour") && !gone("loot-filter-tour"));
        assert!(take("keys", 3) && !take("keys", 3));
        retire("loot-filter-tour");
        retire("loot-filter-tour");
        assert_eq!(count_check(), 8);
        // Something else changed the settings before it was written down.
        assert!(keep(&mut woke) && !keep(&mut woke));
        assert_eq!(woke["hints"], json!({ "done": ["price-check-tour", "loot-filter-tour"], "shows": { "keys": 3 }, "checks": 8, "since": "2026-12-01" }));
        // Off: none shows, none is counted.
        woke["hints"]["off"] = true.into();
        assert!(!keep(&mut woke) && gone("new") && !take("new", 3) && count_check() == 8 && !keep(&mut woke));
        woke["hints"]["off"] = false.into();
        assert!(!keep(&mut woke) && !gone("new") && take("new", 3));
        // Never over a fight; once for each time the overlay opens.
        place(false, false);
        assert!(!may_show());
        place(false, true);
        assert!(may_show() && line("mods", 2) && line("mods", 2) && shows("mods") == 1);
        place(true, false);
        assert!(may_show() && line("mods", 2) && shows("mods") == 2);
        place(false, false);
        place(true, false);
        assert!(!line("mods", 2) && keep(&mut woke));
        // No setup yet: nothing to keep it in.
        let mut none = Value::Null;
        assert!(!keep(&mut none) && none.is_null());
        // Hints reset elsewhere come again.
        assert!(!keep(&mut json!({})) && !gone("price-check-tour"));
    }
}
