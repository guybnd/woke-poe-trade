//! What each finished search found, kept in the same file as today's app
//! (price-insight/price-log.ts, useCheckLog.ts). The chart's "My checks" is
//! this search's own line from it.
use super::Panel;
use super::docs;
use gpui::{AppContext as _, Context};
use serde_json::{Value, json};
use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;
use woke_base::text::base36;
use woke_net::js;
use woke_net::prices::history::Point;
use woke_net::table::insight::{Insight, SignalKind};
use woke_net::table::local::Results;

/// Listings keep coming for a moment after a search.
const SETTLE: Duration = Duration::from_millis(2500);
const MAX_ENTRIES: usize = 2000;
/// A repeat of a search this soon takes the last one's place.
const MERGE_MS: f64 = 600_000.;
const COLLECTION: &str = "price-log";
const KEY: &str = "checks";

#[derive(Default)]
pub(crate) struct CheckLog {
    /// The search whose checks the chart has, or is being given.
    read: Option<String>,
    /// The verdict on its way to the file.
    pub(crate) last: Option<(String, [f64; 4])>,
    /// Counts verdicts: only the newest is written.
    turn: Rc<Cell<u32>>,
}

/// A short name for a search: the league and what it asks, in PoE 1's layout in
/// both games (`search_request`). Today's app names it the same, so the checks
/// made there go on here.
pub fn log_key(league: &str, body: &Value) -> String { hash(&format!("{league}\0{}", js::json(body))) }
pub(crate) fn hash(text: &str) -> String {
    let (mut a, mut b) = (0x811c_9dc5_u32, 0_u32);
    for c in text.encode_utf16() {
        a = (a ^ u32::from(c)).wrapping_mul(0x0100_0193);
        b = b.wrapping_mul(31).wrapping_add(u32::from(c));
    }
    base36(a) + &base36(b)
}

fn entries(file: Value) -> Vec<Value> {
    match file { Value::Array(a) => a.into_iter().filter(|e| e["key"].is_string() && e["fair"].is_number()).collect(), _ => vec![] }
}
fn add(file: Value, mut entry: Value) -> Value {
    let mut all = entries(file);
    let last = all.iter().rposition(|e| e["key"] == entry["key"]);
    let ts = |e: &Value| e["ts"].as_f64().unwrap_or(0.);
    match last.filter(|i| ts(&entry) - ts(&all[*i]) < MERGE_MS) {
        Some(i) => { entry["ts"] = all[i]["ts"].clone(); all[i] = entry }
        None => all.push(entry),
    }
    let over = all.len().saturating_sub(MAX_ENTRIES);
    all.drain(..over);
    all.into()
}
fn own(file: Value, key: &str) -> Vec<Point> {
    let mut out: Vec<Point> = entries(file).iter().filter(|e| e["key"] == key)
        .filter_map(|e| Some(Point { ts: e["ts"].as_f64()?, chaos: e["fair"].as_f64().filter(|f| *f > 0.)? })).collect();
    out.sort_by(|a, b| a.ts.total_cmp(&b.ts));
    out
}

impl Panel {
    /// After each change of the listings. `found`: their verdict, once they're in.
    pub(crate) fn log_check(&mut self, found: Option<&Insight>, cx: &mut Context<Self>) {
        let (Some(shelf), Some(l)) = (self.shelf.clone(), self.listings.as_ref()) else { return };
        // Tightened here, filters changed since, or put back from an older search: not that search's own verdict.
        let key = (matches!(l.now, Results::Current) && !l.is_put_back()).then(|| l.name.clone()).filter(|_| found.is_some());
        let Some(key) = key else {
            if !matches!(l.now, Results::Current) && self.log.read.take().is_some() { self.set_mine(vec![], cx) }
            return;
        };
        let league = l.league().to_owned();
        if self.log.read.as_ref() != Some(&key) {
            self.log.read = Some(key.clone());
            self.set_mine(vec![], cx);
            let (shelf, of) = (shelf.clone(), key.clone());
            let read = cx.background_spawn(async move { own(docs::read(&shelf, COLLECTION, KEY), &of) });
            self.show_mine(key.clone(), async move { Some(read.await) }, cx);
        }
        let Some((found, r)) = found.and_then(|f| Some((f, f.range?))) else { return };
        // Listings in a coin without a rate were left out: nothing to compare with later.
        if found.signals.iter().any(|s| s.kind == SignalKind::NoRate) { return }
        let n = found.kept.len();
        let verdict = (key.clone(), [r.fair, r.low, r.high, n as f64]);
        if self.log.last.as_ref() == Some(&verdict) { return }
        self.log.last = Some(verdict);
        let mut entry = json!({ "key": key, "league": league, "label": self.log_label(), "ts": 0, "fair": r.fair, "low": r.low, "high": r.high, "n": n });
        if self.data.is_poe2() { entry["game"] = "poe2".into() }
        let turn = self.log.turn.clone();
        turn.set(turn.get() + 1);
        let mine = turn.get();
        let (timer, background) = (cx.background_executor().timer(SETTLE), cx.background_executor().clone());
        // Written also when the window shut meanwhile.
        self.show_mine(key.clone(), async move {
            timer.await;
            if turn.get() != mine { return None }
            background.spawn(async move {
                entry["ts"] = super::listed::now_ms().round().into();
                docs::edit(&shelf, COLLECTION, KEY, |file| add(file, entry)).map(|file| own(file, &key))
            }).await
        }, cx);
    }
    fn show_mine(&self, key: String, line: impl Future<Output = Option<Vec<Point>>> + 'static, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            let Some(line) = line.await else { return };
            let _ = this.update(cx, |this, cx| if this.log.read.as_ref() == Some(&key) { this.set_mine(line, cx) });
        }).detach();
    }
    fn log_label(&self) -> String {
        let base = woke_price::filters::waystone::name_at_tier(&self.item.info.name, self.preset().filters.map_tier);
        if self.item.rarity == Some(woke_core::parser::item::ItemRarity::Rare) { format!("Rare {base}") } else { base.into_owned() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_repeat_soon_after_takes_the_last_ones_place() {
        let e = |key: &str, ts: f64, fair: f64| json!({ "key": key, "ts": ts, "fair": fair });
        let file = add(add(Value::Null, e("a", 1000., 5.)), e("b", 2000., 9.));
        let soon = add(file.clone(), e("a", 1000. + MERGE_MS - 1., 6.));
        assert_eq!(soon, json!([e("a", 1000., 6.), e("b", 2000., 9.)]));
        let later = add(file, e("a", 1000. + MERGE_MS, 7.));
        assert_eq!(own(later, "a").iter().map(|p| p.chaos).collect::<Vec<_>>(), [5., 7.]);
        let full = Value::Array((0..MAX_ENTRIES).map(|i| e("x", i as f64 * MERGE_MS, 1.)).collect());
        let full = add(full, e("y", 1e12, 1.));
        assert_eq!((full.as_array().unwrap().len(), &full[0]["ts"]), (MAX_ENTRIES, &json!(MERGE_MS)));
    }

    /// Checks made in today's app are found again (goldens/price/names-golden.ts).
    #[test]
    fn a_search_has_the_name_todays_app_gives_it() {
        use std::io::Read;
        use woke_core::{Game, parse};
        let native = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().find(|p| p.join("goldens").is_dir()).expect("spike folder");
        let public = native.join("../../renderer/public");
        for (game, name) in [(Game::Poe1, "poe1"), (Game::Poe2, "poe2")] {
            let data = crate::testing::game_data(game);
            let tables = woke_price::tables::Tables::load(&public.join("data"), game).expect("tables");
            let (mut text, mut same, mut other) = (String::new(), 0, vec![]);
            let file = std::fs::File::open(native.join(format!("goldens/price/names-{name}.ndjson.gz"))).expect("goldens");
            flate2::read::GzDecoder::new(file).read_to_string(&mut text).expect("text");
            // Every item is there six times over, copied in other ways: this takes twenty of all kinds and ways.
            for line in text.lines() {
                let g: Value = serde_json::from_str(line).expect("json");
                let item = parse(&data, g["text"].as_str().expect("text")).expect("an item");
                let mut made = woke_price::create_presets(&data, &tables, &item, &woke_price::Options::new("Standard")).expect("presets");
                // Its base's implicit started on in today's app: the same search has the same name still.
                if item.is_unidentified && item.rarity == Some(woke_core::parser::item::ItemRarity::Unique) {
                    for r in made.presets.iter_mut().flat_map(|p| &mut p.stats).map(|s| s.head_mut()).filter(|r| r.is_kind(woke_core::parser::modifiers::ModifierType::Implicit)) { r.disabled = false }
                }
                // Three Affinities were all asked by name there.
                for k in made.presets.iter_mut().filter_map(|p| p.filters.picker.as_mut()).filter(|k| k.three == Some(true)) { k.three = Some(false); k.off.clear() }
                for today in g["names"].as_array().expect("names") {
                    let Some(p) = made.presets.iter().find(|p| p.id == today[0]) else { other.push(line); continue };
                    let mine = woke_price::trade::search_request(&data, &p.filters, &p.stats).map(|r| log_key("Standard", &r)).unwrap_or_default();
                    if mine == today[1] { same += 1 } else { other.push(line) }
                }
            }
            println!("{name}: {same} named as today, {} not", other.len());
            assert!(other.is_empty() && same > 15, "{name}: {} named otherwise, {}", other.len(), other.first().unwrap_or(&""));
        }
    }
}
