//! Saves the prices of the league you play each time new ones come: what
//! Movers, the price lines and "usually" look back in. A feature of its own, so
//! it's done whichever of the tools that need it is on. The files are the same
//! as today's app writes (background/src/files/market.rs).
use serde_json::json;
use woke_feature::{Cx, Feature, Lane};

/// How the last save went.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Saved { pub league: String, pub poe2: bool, /** When the prices were loaded. */ pub at: f64, /** Another number after every save: look again. */ pub count: u64, pub error: Option<String> }

#[derive(Default)]
pub struct Recorder { last: Saved, /** Given to the files, so a book isn't saved twice. */ given: Option<(String, bool, f64)> }

impl Feature for Recorder {
    /// Those that hold prices in today's app (useMarketCollector, usePriceIndex): with all of them off
    /// it saves none, nor does this. The Jewel searcher does for its Forbidden tab, Boss runs for the
    /// price check's Nightmare strip too. Net worth looks back in them, and there has them saved here.
    const KINDS: &'static [&'static str] = &[
        "woke-market-tracker", "woke-lab-gems", "woke-scarab-flip", "woke-disenchant", "woke-stacked-decks", "woke-boss-runs", "woke-session-analytics", "woke-trade",
        "woke-loot-filter", "woke-mechanics", "woke-atlas-strategies", "woke-essence-scan", "woke-megalo", "woke-scrying", "woke-net-worth",
    ];
    /// Those have features of their own.
    const ONLY_LISTENS: bool = true;
    type State = Saved;
    type Do = ();
    fn state(&self) -> Saved { self.last.clone() }
    fn act(&mut self, (): (), _: &mut Cx<Self>) {}
    fn prices(&mut self, cx: &mut Cx<Self>) {
        let book = cx.prices().clone();
        // Last league's first days, standing in for a new one, are no history of it.
        let Some(at) = book.updated_at.filter(|_| !book.not_live && !book.league.is_empty()) else { return };
        let now = (book.league.clone(), book.poe2, at);
        if self.given.as_ref() == Some(&now) { return }
        self.given = Some(now);
        let list = book.list();
        if list.items.is_empty() { return }
        let snapshot = json!({ "league": book.league, "ts": at, "divine": list.divine, "items": list.items });
        let (league, poe2) = (book.league.clone(), book.poe2);
        cx.ask_later(Lane::Files, "market-save", json!({ "snapshot": snapshot }), move |said, me, cx| {
            me.last = Saved { league, poe2, at, count: me.last.count + 1, error: said.err() };
            // The pages that look back in them save none of their own in this app.
            if me.last.error.is_none() { cx.tell_page("market-saved", json!({ "league": me.last.league, "ts": at })) }
            cx.changed();
        });
    }
}
