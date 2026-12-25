//! A finished read of your stash: valued, set against the one before, and saved
//! as a point of the chart, with no window open too. Ported from net-worth/store.ts.
use super::files::{LeftOut, Summed};
use super::*;
use crate::baseline::diff;
use crate::guard::Guard;
use crate::ledger::{add_gain, gain_of, sell_from, top_changes, worth_selling};
use crate::price::{FRESH_DAYS, Prices, SAVED_DAYS, Saved};
use crate::value::{Stash, worth};
use crate::{glance, inflation, ledger, prefs};
use woke_core::js::truthy;

fn tab_set(s: &Stash) -> String { let mut ids: Vec<&str> = s.tabs.iter().map(|t| t.id.as_str()).collect(); ids.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16())); ids.join(",") }

impl NetWorth {
    /// The bigger files, for a window or for a read to count.
    pub(super) fn open(&mut self, cx: &mut Cx<Self>) -> Option<&mut Full> {
        let b = self.books.first_mut()?;
        if b.league.is_empty() { return None }
        let f = b.full.get_or_insert_with(|| Full::new(&b.league, b.poe2));
        if b.poe2 { let _ = f.listed.load(cx) & f.ledger.load(cx) & f.gains.load(cx); return Some(f) }
        let _ = f.history.load(cx) & f.ledger.load(cx) & f.gains.load(cx) & f.prefs.load(cx) & f.base.load(cx) & f.listed.load(cx) & f.cheapest.load(cx) & f.runs.load(cx);
        Some(f)
    }

    /// The same for something you did, also with nothing looking any more.
    pub(super) fn need(&mut self, cx: &mut Cx<Self>) -> Option<&mut Full> {
        if !self.looked_at() { self.left_at = Some(self.now()) }
        self.open(cx)
    }

    /// Goes on with what a window or an uncounted read needs, one answer at a time.
    pub(super) fn feed(&mut self, cx: &mut Cx<Self>) {
        let Some(b) = self.books.first() else { return };
        // PoE 2: a sync whose point isn't kept yet.
        let synced = b.poe2 && b.full.as_ref().and_then(|f| f.two.sync.as_ref()).is_some_and(|s| !s.items.is_empty());
        if b.league.is_empty() || b.want.is_none() && !self.looked_at() && !self.sell_again && !synced { return self.show(cx) }
        let (key, want) = (b.key(), b.want);
        if self.open(cx).is_none() { return }
        self.mark_back(cx);
        if key.0 { return self.feed_two(cx) }
        let priced = cx.prices().updated_at.is_some();
        let Some(f) = self.full() else { return };
        if f.waiting > 0 { return self.show(cx) }
        let number = f.number;
        // The stash as this read left it.
        if f.stash_of.is_none_or(|of| want.is_some_and(|w| w > of)) {
            f.stash_of = Some(want.unwrap_or(0));
            f.waiting += 1;
            let league = key.1.clone();
            cx.ask_later(Lane::Files, "stash-cache", json!({ "league": *league }), move |said, me, cx| {
                let Some(f) = me.at(&key).and_then(|b| b.full.as_mut()).filter(|f| f.number == number) else { return };
                f.waiting -= 1;
                // Not read now: what is here stays.
                if let Some(s) = said.ok().and_then(|t| serde_json::from_str::<Option<Stash>>(&t).ok()) { (f.stash, f.worth, f.moved) = (s.map(Arc::new), None, false) }
                me.feed(cx);
            });
            return self.show(cx)
        }
        // The app's own days of prices, which a jump on poe.ninja is checked against.
        let Some(uniques) = self.uniques(cx) else { return self.show(cx) };
        let now = self.now();
        let looked = self.looked_at();
        let Some(f) = self.full() else { return };
        let day = woke_base::time::utc_date(now as f64);
        if priced && let Some(stash) = &f.stash {
            let mut names: Vec<String> = stash.items().into_iter().map(|i| uniques.identify(i).map_or_else(|| i.known_as(), Into::into)).collect();
            names.sort_unstable();
            names.dedup();
            let league = cx.prices().league.to_string();
            let of = (day.clone(), league.clone(), names);
            if f.saved_of.as_ref() != Some(&of) {
                // Another league's never stand in for this one's.
                if f.saved_of.as_ref().is_some_and(|o| o.1 != of.1) { f.saved = Arc::default() }
                let args = json!({ "league": league, "names": of.2, "days": SAVED_DAYS, "before": day });
                f.saved_of = Some(of);
                f.waiting += 1;
                let fresh = woke_base::time::utc_date(now as f64 - FRESH_DAYS as f64 * ledger::DAY_MS as f64);
                cx.ask_later(Lane::Files, "market-daily-prices", args, move |said, me, cx| {
                    let Some(f) = me.at(&key).and_then(|b| b.full.as_mut()).filter(|f| f.number == number) else { return };
                    f.waiting -= 1;
                    // None were kept yet: poe.ninja's own line has to do.
                    if let Some(v) = said.ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()) { (f.saved, f.worth) = (Arc::new(Saved::read(&v, &fresh)), None) }
                    me.feed(cx);
                });
                return self.show(cx)
            }
        }
        // Prices typed under a name that moved go along, once a read.
        if let Some(stash) = &f.stash && !f.moved && f.prefs.ready() && (want.is_some() || looked) && !stash.tabs.is_empty() {
            f.moved = true;
            let (mut mine, items) = ((**f.prefs.get()).clone(), stash.items());
            if mine.move_old(&items, &uniques, false) { f.prefs.update(cx, move |p| *p.edit() = mine.clone()); }
        }
        self.value(cx);
        if std::mem::take(&mut self.sell_again) { self.glance_again(Again::Prices, cx) }
        if let Some(read) = want && priced { self.count(read, cx) }
        self.show(cx);
    }

    /// The stash and your listings at today's prices. On this thread, so that drawing never waits for it.
    pub(super) fn value(&mut self, cx: &mut Cx<Self>) {
        let (book, now, rest, start) = (cx.prices().clone(), self.now(), self.rest.clone(), cx.played().league_start);
        let Some(uniques) = self.uniques(cx) else { return };
        let stale = self.set.stale_days;
        let Some(b) = self.books.first_mut() else { return };
        let (league, poe2, Some(f)) = (b.league.clone(), b.poe2, b.full.as_mut()) else { return };
        if book.updated_at.is_none() { return }
        let saved = f.saved.clone();
        let unid = |name: &str| rest.unid(name, &league, start);
        let mut prices = Prices::new(&book, &uniques, &saved, &unid);
        if let Some(stash) = f.stash.as_ref().filter(|_| !poe2) {
            let items = stash.items();
            let before = f.base.get().as_ref().map(|b| b.with_kinds(&items, false));
            let new = worth(stash, &mut prices, f.prefs.get(), Guard { before: before.as_deref(), now }, false);
            match &mut f.worth { Some(w) => keep(w, new), w => *w = Some(Arc::new(new)) }
        }
        let days: Vec<(i64, Option<f64>)> = f.history.get().days.values().map(|d| (d.at, d.divine)).collect();
        keep(&mut self.sale_rates, sale::Rates::new(Some(&book), days.into_iter()));
        if poe2 && let Some(sync) = f.two.sync.as_ref().filter(|s| f.two.heard && !s.left.is_empty()) && !f.two.left.as_ref().is_some_and(|l| Arc::ptr_eq(&l.items, &sync.left) && Arc::ptr_eq(&l.book, &book)) {
            let sums = poe2::value(&sync.left, |i| market(&mut prices, i).map(|p| (p.chaos, None)), &IndexMap::new(), &IndexSet::new());
            f.two.left = Some(LeftOut { items: sync.left.clone(), book: book.clone(), tabs: Arc::new(sums.tabs) });
        }
        // Before you picked nothing counts: not as zero either.
        if poe2 && f.two.sync.as_ref().is_some_and(|s| s.needs_pick()) { (f.two.rows, f.two.of) = (None, None) }
        else if poe2 && let Some(sync) = f.two.sync.as_ref().filter(|_| f.two.heard) {
            let mine: IndexMap<String, f64> = serde_json::from_value(self.set.tool["poe2Prices"][&*league].clone()).unwrap_or_default();
            let out: IndexSet<String> = serde_json::from_value(self.set.tool["poe2Ignored"][&*league].clone()).unwrap_or_default();
            let same = f.two.rows.is_some() && f.two.of.as_ref().is_some_and(|o| Arc::ptr_eq(&o.items, &sync.items) && Arc::ptr_eq(&o.book, &book) && Arc::ptr_eq(&o.uniques, &uniques) && o.mine == mine && o.out == out && o.unids.iter().all(|(n, p)| unid(n) == *p));
            if !same {
                let unids = std::cell::RefCell::new(HashMap::new());
                let ask = |name: &str| { let p = unid(name); unids.borrow_mut().insert(name.to_string(), p); p };
                let mut prices = Prices::new(&book, &uniques, &saved, &ask);
                f.two.rows = Some(Arc::new(poe2::value(&sync.items, |i| market(&mut prices, i).map(|p| (p.chaos, p.graph.clone())), &mine, &out)));
                f.two.of = Some(Summed { items: sync.items.clone(), book: book.clone(), uniques: uniques.clone(), mine, out, unids: unids.into_inner() });
            }
        }
        keep(&mut self.asks, b.sales.list.iter().map(|s| market(&mut prices, &s.item()).map(|p| p.chaos)).collect());
        // Your listings, each against poe.ninja's price for one.
        let listed = f.listed.get().0.clone();
        if listed.league != *league || !b.sales.known { return keep(&mut f.rows, vec![]) }
        keep(&mut f.rows, listed::rows(&listed, &b.sales.list, &self.sale_rates, |s| { let i = s.item(); market(&mut prices, &i).map(|p| listed::Ninja { chaos: p.chaos, thin: p.thin, version: prices.version(&i, listed::sockets(s)) }) }, now, stale));
        if poe2 { return }
        let items: Vec<(String, f64)> = f.rows.iter().map(|r| (listed.listings[r.at].id.clone(), (r.worth() * 100.).round() / 100.)).collect();
        if b.small.each.get().as_ref().is_none_or(|e| e.league != *league || e.items != items) { b.small.each.update(cx, move |e| *e = Some(listed::Counted { league: league.to_string(), at: now, items: items.clone() })); }
    }

    /// One read, once: against the one before, unless other tabs were read then.
    fn count(&mut self, read: i64, cx: &mut Cx<Self>) {
        let divine = truthy(cx.prices().divine);
        let listed = self.listed_total(divine);
        let Some(b) = self.books.first_mut() else { return };
        let league = b.league.clone();
        let Some(f) = b.full.as_mut() else { return };
        b.want = None;
        let done = |me: &mut Self, cx: &mut Cx<Self>, counted: bool| me.read_done(read, counted, cx);
        if f.history.ready() && f.history.get().counted_read_at.is_some_and(|c| c >= read) {
            // The app ended before the dock's number was written.
            if let Some(g) = Glance::of_points(&league, &f.ledger.get().points).filter(|g| b.small.glance.get().as_ref().is_none_or(|was| g.at > was.at)) {
                b.small.glance.update(cx, move |x| *x = Some(g.clone()));
                self.glance_again(Again::Today, cx);
            }
            return done(self, cx, true)
        }
        // A tab that was never read counts as empty, and its things as new later: nothing is counted till then.
        let Some((stash, w)) = f.stash.clone().zip(f.worth.clone()).filter(|(s, _)| !s.tabs.is_empty() && s.tabs.iter().all(|t| t.read_at.is_some())) else { b.skipped = Some(read); return done(self, cx, false) };
        // Held by another program: this read is counted with the next one.
        if !(f.history.load(cx) & f.ledger.load(cx) & f.base.load(cx) & f.tabs.load(cx)) { b.skipped = Some(read); return done(self, cx, false) }
        f.gains.load(cx);
        let tabs = tab_set(&stash);
        let since = f.history.get().counted_read_at;
        let old = f.history.get().0.clone();
        let mut history = (*old).clone();
        history.record(&w, divine, read);
        let mut change = None;
        match (f.base.get(), f.tabs.get()) {
            (Some(before), Some(was)) if *was == tabs => {
                let d = diff(before, &w, f.prefs.get(), read);
                history.last_diff = Some(d.clone());
                let gain = gain_of(&d, since, divine, divine.or(old.last_divine()));
                f.gains.update(cx, move |g| add_gain(&mut g.edit().0, gain.clone()));
                change = Some(d);
            }
            // Other tabs now: neither profit nor loss.
            (_, Some(was)) if *was != tabs => {
                let from = history.today.points.len().saturating_sub(1);
                history.today.points.drain(..from);
                history.shift(old.today.points.last().map(|p| p.chaos), w.chaos, divine, read);
            }
            _ => {}
        }
        let mut led = (**f.ledger.get()).clone();
        led.add_point(ledger::Point { at: read, chaos: w.chaos, divine, by_category: crate::history::Cats(w.by_category), net_chaos: change.as_ref().map(|d| d.net_chaos), top: change.as_ref().map_or(vec![], top_changes), listed: Some(listed).filter(|l| *l > 0.), ..Default::default() });
        led.with_spends(&f.gains.get().0.0);
        if let Some(d) = &change { led.add_diff(d) }
        led.tab_chaos = ledger::TabChaos { prev: std::mem::take(&mut led.tab_chaos.last), last: stash.tabs.iter().zip(&w.tabs).map(|(t, c)| (t.id.clone(), *c)).collect() };
        let (h, l) = (Shared(Arc::new(history)), Shared(Arc::new(led)));
        // The history says that it was counted, so it comes after the gain and the point, which a second count
        // writes again; what the next read is set against comes after it, and the dock's number last.
        let (today, day) = today_of(&h, &l, w.chaos, divine, read, self.inflation);
        let from = day.filter(|d| glance::since(Some(d), read).0 != "today");
        let g = Glance { league: league.to_string(), at: read, chaos: w.chaos, net_chaos: change.as_ref().map(|d| d.net_chaos), divine, today_chaos: today.div.zip(divine).map(|(t, d)| t * d), today_from: from, selling: Some(selling(&w, divine)), ..Glance::default() };
        let base = Baseline::of(&w);
        let new = h.clone();
        f.ledger.update(cx, move |x| *x = l.clone());
        f.history.update(cx, move |x| *x = new.clone());
        f.base.update(cx, move |x| *x = Some(base.clone()));
        f.tabs.update(cx, move |x| *x = Some(tabs.clone()));
        let hours = self.hours_at(read, self.inflation, cx);
        let g = Glance { per_hour_chaos: hours.today().per_hour, rates: Some(glance::Hours::of(&hours)), ..g };
        if let Some(b) = self.books.first_mut() { b.small.glance.update(cx, move |x| *x = Some(g.clone())); }
        self.run_read(change.as_ref(), cx);
        // What is held back is measured against this read from here on.
        self.value(cx);
        self.trim(cx);
        self.read_done(read, true, cx);
    }

    /// What the dock's number is worked out from moved: your prices, a purchase, what counts as play.
    pub(super) fn glance_again(&mut self, again: Again, cx: &mut Cx<Self>) {
        let inflation = self.inflation;
        let divine = truthy(cx.prices().divine);
        let Some(b) = self.books.first() else { return };
        if b.poe2 { return self.glance_two(cx) }
        let (Some(was), Some(f)) = (b.small.glance.get().clone().filter(|g| g.league == *b.league), &b.full) else { return };
        let mut g = was.clone();
        if let Some(w) = &f.worth { g.selling = Some(selling(w, divine)) }
        if again != Again::Prices && f.ledger.ready() {
            if again == Again::Today && let Some(t) = today_of(f.history.get(), f.ledger.get(), g.chaos, divine, g.at, inflation).0.div.zip(divine) { g.today_chaos = Some(t.0 * t.1) }
            let hours = self.hours_at(g.at, self.inflation, cx);
            (g.per_hour_chaos, g.rates, g.divine) = (hours.today().per_hour, Some(glance::Hours::of(&hours)), divine.or(g.divine));
        }
        if g != was && let Some(b) = self.books.first_mut() { b.small.glance.update(cx, move |x| *x = Some(g.clone())); }
    }

    /// Per hour up to `now`, as the settings count time. `inflation`: with what prices did.
    pub(super) fn hours_at(&self, now: i64, inflation: bool, cx: &Cx<Self>) -> Rates {
        let time = RateTime::of(&cx.settings());
        let seen = &self.seen[cx.played().poe2() as usize];
        let Some(f) = self.books.first().and_then(|b| b.full.as_ref()) else { return Rates::default() };
        let two = cx.played().poe2().then(|| { let mut l = Ledger { points: f.two.points.as_ref().map_or(vec![], |p| poe2::ledger(p)), ..Ledger::default() }; l.with_spends(&f.gains.get().0.0); l.points });
        let points = two.as_ref().unwrap_or(&f.ledger.get().points);
        let at = now.max(points.last().map_or(0, |p| p.at));
        let marks = seen.at.until(at);
        let moves = inflation.then(|| { let times: Vec<i64> = points.iter().map(|p| p.at).collect(); inflation::shared(&inflation::by_read(points), &times, |a, b| rates::share(&marks, seen.read, time, a, b)) });
        let reads: Vec<rates::Read> = points.iter().map(|p| (p.at, match (p.gain(), &moves) { (Some(g), Some(m)) => Some(g + m.get(&p.at).unwrap_or(&0.)), (g, _) => g })).collect();
        Rates::of(&reads, &marks, at, seen.read, time, &seen.at.maps)
    }

    /// Your word on a read: a purchase, and how much of it, or not one.
    pub(super) fn spend(&mut self, at: i64, mark: Option<&'static str>, chaos: Option<f64>, cx: &mut Cx<Self>) {
        let b_poe2 = cx.played().poe2();
        let Some(f) = self.need(cx) else { return };
        if !f.gains.load(cx) { return self.tell("Couldn't read your saved refreshes. Try again", None, cx) }
        if !f.gains.get().0.0.iter().any(|g| g.at == at) { return }
        let saved = f.gains.update(cx, move |g| if let Some(g) = g.edit().0.iter_mut().find(|g| g.at == at) {
            g.mark = mark.map(Into::into);
            g.mark_chaos = chaos.filter(|c| mark == Some("spend") && c.is_finite() && *c >= 0.);
        });
        let gains = f.gains.get().0.clone();
        // PoE 2's points are kept by the background: they are marked as they are shown.
        if !b_poe2 { f.ledger.update(cx, move |l| l.edit().with_spends(&gains.0)); }
        if !saved { self.tell("Couldn't save that. It is tried again in a minute", None, cx) }
        self.glance_again(Again::Hours, cx);
    }
    /// Your price for one, or poe.ninja's again; counted, or left out.
    pub(super) fn prefer(&mut self, f: impl Fn(&mut prefs::Prefs) + Send + 'static, cx: &mut Cx<Self>) {
        let Some(full) = self.need(cx) else { return };
        if !full.prefs.load(cx) { return self.tell("Not loaded yet. Try again in a moment", None, cx) }
        if !full.prefs.update(cx, move |p| f(p.edit())) { self.tell("Couldn't save that. It is tried again in a minute", None, cx) }
        // An Undo after the window was let go: the stash has to come back first.
        if self.full().is_some_and(|f| f.stash_of.is_none()) { self.sell_again = true; return self.feed(cx) }
        self.value(cx);
        self.glance_again(Again::Prices, cx);
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Again { Prices, Hours, Today }

/// poe.ninja's price for an item for sale, unless a card's is more than one can be worth.
pub(super) fn market(prices: &mut Prices, i: &crate::item::Item) -> Option<Arc<crate::price::Priced>> { prices.of(i).filter(|p| p.chaos > 0. && !p.cap.is_some_and(|c| p.chaos > c)) }
pub(super) fn selling(w: &Worth, divine: Option<f64>) -> Vec<glance::Sell> { glance::Sell::all(&w.lines, &worth_selling(&w.lines, sell_from(divine))) }
/// "Today" as of a time, and the day it compares with.
pub(super) fn today_of(h: &History, l: &Ledger, chaos: f64, divine: Option<f64>, at: i64, with: bool) -> (inflation::Today, Option<String>) {
    let day = h.since_day(at);
    (inflation::today(h.since_yesterday(chaos, divine, at), &l.points, day.and_then(|d| h.days.get(d)).map(|d| d.at), at, divine, with), day.map(Into::into))
}
/// The new one only where it's another: what a window made from the old one stays.
pub(super) fn keep<T: PartialEq>(old: &mut Arc<T>, new: T) { if **old != new { *old = Arc::new(new) } }
