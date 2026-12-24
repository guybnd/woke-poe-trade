//! What the app saved of the player's own that poe.ninja's word is checked
//! against: its daily prices of an item, and the Stacked Decks they opened.
use super::ninja::About;
use super::ties::Ties;
use gpui::{AppContext as _, Context};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};
use woke_net::prices::book::Found;
use woke_net::prices::cards::{DeckSession, STACKED_DECK};
use woke_net::prices::{poe2::utc_day, trust::daily_series};

/// Answers one of the app's own questions with what is saved on this PC. Called
/// off the drawing thread: it may read files.
pub type Files = Arc<dyn Fn(&str, &Value) -> Option<Value> + Send + Sync>;

/// A slower answer comes in on its own, so the line under a price rarely changes while it's up.
const WAIT: Duration = Duration::from_millis(400);

enum Days { Asked(Instant), Read(Vec<Option<f64>>) }

/// Shared by every part of one check.
#[derive(Default)]
pub struct Own { days: Mutex<HashMap<String, Days>>, decks: OnceLock<Vec<DeckSession>> }

fn key(about: &About, f: &Found) -> String { [&about.league, &f.slug, &f.row.name, f.row.variant.as_deref().unwrap_or("")].join("\0") }

impl Own {
    fn days(&self) -> std::sync::MutexGuard<'_, HashMap<String, Days>> { self.days.lock().unwrap_or_else(|e| e.into_inner()) }
    /// The item's prices on the days before today. None: still being read.
    pub(crate) fn usual(&self, about: &About, f: &Found) -> Option<Vec<Option<f64>>> {
        match self.days().get(&key(about, f)) {
            Some(Days::Asked(at)) if at.elapsed() < WAIT => None,
            Some(Days::Read(days)) => Some(days.clone()),
            _ => Some(vec![]),
        }
    }
    pub(crate) fn decks(&self) -> &[DeckSession] { self.decks.get().map_or(&[], |d| d) }

    /// Asks for what this item's price needs, once. `then` runs when some of it is in.
    pub(crate) fn load<E: 'static>(about: &About, cx: &mut Context<E>, then: fn(&mut E, &mut Context<E>)) {
        // PoE 2's prices carry their own warnings, and its decks don't exist.
        if about.poe2() { return }
        let Some(files) = cx.try_global::<Ties>().and_then(|t| t.files.clone()) else { return };
        let own = about.own.clone();
        if about.name() == STACKED_DECK && own.decks.get().is_none() {
            let (files, own) = (files.clone(), own.clone());
            let read = cx.background_spawn(async move {
                let all = files("deck-sessions-list", &json!({}))?;
                // One that isn't as it should be is left out alone.
                own.decks.set(all.as_array()?.iter().filter_map(|s| DeckSession::deserialize(s).ok()).collect()).ok()
            });
            cx.spawn(async move |this, cx| if read.await.is_some() { let _ = this.update(cx, |this, cx| { then(this, cx); cx.notify() }); }).detach();
        }
        for f in [about.found(), about.near()].into_iter().flatten() {
            let (kind, key) = (about.kind(&f), key(about, &f));
            // The app's saved prices leave these two out.
            if f.slug.is_empty() || kind.is_empty() || matches!(kind.as_str(), "ClusterJewel" | "BaseType") { continue }
            if own.days().contains_key(&key) { continue }
            own.days().insert(key.clone(), Days::Asked(Instant::now()));
            let args = json!({ "league": about.league, "type": kind, "name": f.row.name, "variant": f.row.variant.as_deref().unwrap_or("") });
            let (files, own, today) = (files.clone(), own.clone(), utc_day(about.market.client.now()));
            let read = cx.background_spawn(async move {
                let rows: Vec<(String, f64)> = files("market-daily-item", &args).as_ref().and_then(Value::as_array).into_iter().flatten()
                    .filter_map(|r| Some((r["date"].as_str()?.to_owned(), r["chaos"].as_f64()?))).collect();
                own.days().insert(key, Days::Read(daily_series(&rows, &today, 14, 2).unwrap_or_default()));
            });
            let late = cx.background_executor().timer(WAIT);
            cx.spawn(async move |this, cx| {
                // Shown without them after the wait, and once more when they come.
                let read = match futures::future::select(read, late).await {
                    futures::future::Either::Left(_) => None,
                    futures::future::Either::Right((_, read)) => Some(read),
                };
                let _ = this.update(cx, |this, cx| { then(this, cx); cx.notify() });
                if let Some(read) = read { read.await; let _ = this.update(cx, |this, cx| { then(this, cx); cx.notify() }); }
            }).detach();
        }
    }
}
