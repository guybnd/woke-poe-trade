//! PoE 2: your public tabs as the background syncs them, a point of the chart a
//! sync, and what has a price in them as your listings. Ported from
//! net-worth/poe2-stash-store.ts and poe2-ledger-store.ts.
use super::files::{Against, Shown2};
use crate::baseline::{Baseline, Diff, diff};
use crate::ledger::{add_gain, gain_of};
use super::*;
use crate::poe2::Sync;
use woke_net::prices::units::PriceUnit;

const AGAIN: i64 = 2000;

impl Full {
    fn show_two(&mut self) { if let Some(s) = Shown2::of(self, self.two.shown.as_deref()) { self.two.shown = Some(s) } }
    /// What came and went with a sync, against the one before: kept, as PoE 1's reads are, so that older ones can be looked at too.
    fn came_two(&mut self, p: &poe2::Point, before: Option<i64>, cx: &mut Cx<NetWorth>) -> Option<Diff> {
        // One that can't be read now is never written over.
        if !(self.ledger.load(cx) & self.gains.load(cx) & self.base.load(cx) & self.tabs.load(cx)) { return None }
        let (Some(rows), Some(of)) = (&self.two.rows, &self.two.of) else { return None };
        let mut came = None;
        let worth = rows.worth();
        let known = before.filter(|b| self.tabs.get().as_deref() == Some(&*b.to_string()));
        if let (Some(since), Some(base), Some(net)) = (known, self.base.get(), p.gain.flatten()) {
            let prefs = crate::prefs::Prefs { prices: of.mine.clone(), ignored: of.out.clone(), ..Default::default() };
            // The line's own number, which counts what each was worth at the same prices.
            let d = Diff { net_chaos: net, ..diff(base, &worth, &prefs, p.at) };
            let gain = gain_of(&d, Some(since), p.divine, p.divine);
            self.gains.update(cx, move |g| add_gain(&mut g.edit().0, gain.clone()));
            came = Some(d.clone());
            self.ledger.update(cx, move |l| l.edit().add_diff(&d));
        }
        let (base, at) = (Baseline::of(&worth), p.at.to_string());
        self.base.update(cx, move |b| *b = Some(base.clone()));
        self.tabs.update(cx, move |t| *t = Some(at.clone()));
        came
    }
}

impl NetWorth {
    /// Goes on with what a finished sync or a window needs.
    pub(super) fn feed_two(&mut self, cx: &mut Cx<Self>) {
        let key = self.whose(cx);
        self.value(cx);
        let priced = cx.prices().updated_at.is_some();
        let (divine, exalt) = (cx.prices().divine, cx.prices().rates(PriceUnit::default()).exalt);
        let Some(f) = self.full() else { return };
        let done = f.two.done();
        if f.two.points.is_none() && !f.two.asked_points {
            f.two.asked_points = true;
            self.points_of_two(key, Value::Null, cx);
        } else if let (Some(at), Some(points), Some(rows), None, true) = (done, &f.two.points, &f.two.rows, f.two.adding, priced) && !points.iter().any(|p| p.at == at) {
            let scope = f.two.sync.as_ref().and_then(|s| s.scope());
            let p = poe2::Point::of(at, rows, divine, scope, exalt).since(points);
            f.two.adding = Some(at);
            let came = f.came_two(&p, points.iter().rfind(|b| b.at < at).map(|b| b.at), cx);
            self.run_read(came.as_ref(), cx);
            self.points_of_two(key, serde_json::to_value(p).unwrap_or_default(), cx);
        } else {
            // Other tabs or kinds count than when it was added: the dock's number goes with them.
            if done.is_some() && f.two.adding.is_none() { self.glance_two(cx) }
            self.light(cx)
        }
        self.show(cx);
    }
    /// Before a window draws it.
    pub(super) fn set_against(&mut self, now: i64) {
        let looked = self.looked_at();
        let Some(f) = self.full() else { return };
        let two = &mut f.two;
        if !looked || two.points.is_none() { (two.against, two.shown) = (None, None); return }
        let (Some(rows), Some(points)) = (&two.rows, &two.points) else { two.against = None; return f.show_two() };
        let (day, sync) = (woke_clock::day_start(now), two.sync.as_ref());
        let (scope, read_at) = (sync.and_then(|s| s.scope()), sync.and_then(|s| s.status.read_at));
        if !two.against.as_ref().is_some_and(|a| a.is_of(rows, points, &scope, read_at, day)) { two.against = Some(Arc::new(Against::of(rows, points, scope, read_at, day))) }
        f.show_two();
    }
    /// What moving prices did to what you held, over the hours' windows: a move
    /// counts for the part of its stretch whose time does.
    pub(super) fn moved_two(&self, now: i64, cx: &Cx<Self>) -> [f64; 4] {
        let Some(points) = self.books.first().filter(|b| b.poe2).and_then(|b| b.full.as_ref()).and_then(|f| f.two.points.as_ref()) else { return [0.; 4] };
        let (exalt, small) = (self.prices.rates(PriceUnit::default()).exalt, self.set.tool["salesUnit"] == "c");
        let (unit, worth) = match truthy(self.prices.divine).filter(|_| !small) { Some(d) => (poe2::Unit::Divine, Some(d)), None if exalt.is_some() => (poe2::Unit::Exalt, exalt), None => (poe2::Unit::Chaos, None) };
        let raw = poe2::moves(points, unit, worth);
        let (time, seen) = (RateTime::of(&cx.settings()), &self.seen[1]);
        let at = now.max(raw.last().map_or(0, |r| r.0));
        let marks = seen.at.until(at);
        let (told, times): (HashMap<i64, f64>, Vec<i64>) = (raw.iter().filter_map(|r| Some((r.0, r.1?))).collect(), raw.iter().map(|r| r.0).collect());
        let part = inflation::shared(&told, &times, |a, b| rates::share(&marks, seen.read, time, a, b));
        let reads: Vec<rates::Read> = times.iter().map(|t| (*t, part.get(t).copied())).collect();
        Rates::of(&reads, &marks, at, seen.read, time, &seen.at.maps).each.map(|r| r.chaos)
    }
    /// The dock's number, as of the last sync.
    pub(super) fn glance_two(&mut self, cx: &mut Cx<Self>) {
        let (divine, now) = (truthy(cx.prices().divine), self.now());
        let Some(b) = self.books.first().filter(|b| b.poe2) else { return };
        let Some((f, points)) = b.full.as_ref().and_then(|f| Some((f, f.two.points.clone()?))) else { return };
        let Some(last) = points.last() else { return };
        let was = b.small.glance.get().clone().filter(|g| g.league == *b.league);
        // One of a newer sync than the points that were just read.
        if was.as_ref().is_some_and(|g| g.at > last.at) { return }
        let same = was.filter(|g| g.at == last.at);
        let rows = f.two.rows.as_ref().filter(|_| f.two.done().is_some_and(|at| at == last.at));
        let scope = f.two.sync.as_ref().and_then(|s| s.scope());
        // Another choice of tabs or kinds since: what counts now, which no sync before can be compared with.
        let other = rows.filter(|_| scope.is_some() && last.scope.is_some() && scope != last.scope).map(|r| r.chaos);
        // Without the rows of it, what they said stays.
        let today = match rows { Some(r) => poe2::gain_today(&points, &poe2::Point::of(0, r, None, scope, None), woke_clock::day_start(now)), None => same.as_ref().and_then(|g| g.today_chaos) };
        // Its rows were let go: the number they gave stays too.
        let kept = same.as_ref().filter(|g| rows.is_none() && g.net_chaos.is_none()).map(|g| (g.chaos, g.divine, g.exalt));
        // Each total with the rates it was counted at.
        let exalt = cx.prices().rates(PriceUnit::default()).exalt;
        let (total, div, ex) = match (other, kept) { (Some(c), _) => (c, divine.or(last.divine), exalt.or(last.exalt)), (_, Some(k)) => k, _ => (last.chaos, last.divine.or(divine), last.exalt.or(exalt)) };
        let selling = match rows { Some(r) => Some(super::count::selling(&r.worth(), divine)), None => same.and_then(|g| g.selling) };
        let g = Glance { league: b.league.to_string(), at: last.at, chaos: total, net_chaos: poe2::gain_at(&points, points.len() - 1).filter(|_| other.is_none() && kept.is_none()), divine: div, exalt: ex, today_chaos: today, selling, ..Glance::default() };
        let hours = self.hours_at(g.at, self.inflation, cx);
        let g = Glance { per_hour_chaos: hours.today().per_hour, rates: Some(crate::glance::Hours::of(&hours)), ..g };
        if let Some(b) = self.books.first_mut() && b.small.glance.get().as_ref() != Some(&g) { b.small.glance.update(cx, move |x| *x = Some(g.clone())); }
    }
    fn points_of_two(&mut self, key: Key, point: Value, cx: &mut Cx<Self>) {
        let adds = !point.is_null();
        let args = if adds { json!({ "league": *key.1, "point": point }) } else { json!({ "league": *key.1 }) };
        cx.ask_later(Lane::Files, "poe2-stash-history", args, move |said, me, cx| {
            let Some(f) = me.at(&key).and_then(|b| b.full.as_mut()) else { return };
            let points = said.ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()).filter(|v| v["points"].is_array()).map(|mut v| woke_sessions::saved::rows(v["points"].take()));
            let read = points.is_some();
            if let Some(p) = points { f.two.points = Some(Arc::new(p)) }
            // Not saved now: tried again with the next prices or sync, or when a window opens.
            if adds { f.two.adding = None }
            if read { me.glance_two(cx); me.run_glance(cx); me.feed(cx) } else { me.show(cx) }
            me.end_two(cx);
        });
    }
    /// What couldn't be read is asked for again while you look.
    pub(super) fn again_two(&mut self, now: i64, cx: &mut Cx<Self>) {
        if self.looked_at() && let Some(f) = self.full() && f.two.again.take_if(|a| *a <= now).is_some() { self.ask_two(false, cx) }
    }
    pub(super) fn due_two(&self) -> Option<i64> { self.books.first().filter(|_| self.looked_at())?.full.as_ref()?.two.again }
    /// The saved sync; `manual` starts one, which tells how it goes by `told`.
    pub(super) fn ask_two(&mut self, manual: bool, cx: &mut Cx<Self>) {
        let key = self.whose(cx);
        if !key.0 || key.1.is_empty() { return }
        let args = json!({ "league": *key.1, "read": if manual { "manual" } else { "none" } });
        let (ask, had) = (cx.asker(cx.played().game), self.full().and_then(|f| f.two.sync.as_ref()).map(|s| s.items.clone()).unwrap_or_default());
        // Read on that thread too: there are megabytes of it.
        let read = move || { let t = ask("poe2-stash", &args).ok()?; Sync::of(&t).map(|s| Ok(s.over(&had))).or_else(|| serde_json::from_str(&t).ok().map(Err)) };
        cx.later(Lane::Files, read, move |said: Option<Result<Sync, Value>>, me, cx| {
            if me.whose(cx) != key { return }
            let answers = said.is_some();
            // A sync that ended meanwhile was told already: what was read before it is no longer so.
            let late = |s: &Sync| me.books.first().and_then(|b| b.full.as_ref()?.two.sync.as_ref()).is_some_and(|is| is.league == s.league && s.status.read_at.is_some_and(|at| is.status.read_at.is_some_and(|now| now > at)));
            match said { Some(Ok(s)) if late(&s) => {} Some(Ok(s)) => me.synced(s, cx), Some(Err(v)) => me.heard_two(v, cx), None => {} }
            if manual && let Some(s) = &mut me.stop { s.asked = true }
            me.end_two(cx);
            let now = me.now();
            let Some(f) = me.full().filter(|f| !f.two.heard) else { return };
            // It has nothing at all yet, or couldn't say.
            if answers && f.two.sync.is_none() { f.two.heard = true } else { f.two.again = Some(now + AGAIN) }
            me.show(cx);
        });
    }
    pub(super) fn heard_two(&mut self, v: Value, cx: &mut Cx<Self>) {
        let league = self.whose(cx).1;
        if v["off"] == true {
            self.two_off = true;
            if let Some(f) = self.full() { (f.two.on, f.two.sync, f.two.rows, f.two.heard, f.two.again) = (Some(false), None, None, true, None); f.two.of = None }
            return self.show(cx)
        }
        if v["league"] != *league { return }
        self.two_off = false;
        if v["statusOnly"] == true {
            let Some(sync) = self.full().and_then(|f| f.two.sync.as_mut()) else { return };
            let next = sync.status.next_sync_at;
            if let Ok(s) = serde_json::from_value::<poe2::Status>(v) { sync.status = s; sync.status.next_sync_at = sync.status.next_sync_at.or(next) }
            return self.show(cx)
        }
        if let Some(sync) = Sync::read(v) { self.synced(sync, cx); self.end_two(cx) }
    }
    /// All of a sync, as it's kept. Its items may be those there already: then their rows stay, until `value` says otherwise.
    fn synced(&mut self, sync: Sync, cx: &mut Cx<Self>) {
        let league = self.whose(cx).1;
        if sync.league != *league { return }
        self.two_off = false;
        let Some(f) = self.open(cx) else { return };
        let sync = match &f.two.sync { Some(was) => sync.over(&was.items).over_left(&was.left), None => sync };
        if !f.two.of.as_ref().is_some_and(|o| Arc::ptr_eq(&o.items, &sync.items)) { (f.two.rows, f.two.of) = (None, None) }
        // What you have up stays as it was until you picked: some of it may not count.
        let read = poe2::listed(&sync).filter(|_| !sync.needs_pick());
        if let Some(f) = self.full() { (f.two.heard, f.two.again) = (true, None); (f.two.on, f.two.sync, f.two.adding, f.two.asked_points) = (Some(true), Some(sync), None, f.two.points.is_some()) }
        // What has a price is up for sale, first seen by the first sync that had it.
        if let Some((at, listings)) = read { self.merge(&league, listed::Read { at, listings, more: false }, cx) }
        self.feed_two(cx);
    }
    pub(super) fn sync_on(&mut self, on: bool, cx: &mut Cx<Self>) {
        cx.ask_later(Lane::Files, "poe2-stash-sync-set", json!({ "on": on }), move |said, me, cx| match said {
            Ok(_) if on => { me.ask_two(false, cx); me.kinds_of_two(None, cx) }
            Ok(_) => me.heard_two(json!({ "off": true }), cx),
            Err(e) => me.tell(&format!("Couldn't change that: {e}"), None, cx),
        });
    }
    /// Which tabs count from now on, in the sums and in Listed. `says`: a note, which can take it back.
    pub(super) fn pick_two(&mut self, to: poe2::Choice, says: Option<String>, cx: &mut Cx<Self>) {
        let key = self.whose(cx);
        let Some(sync) = self.full().and_then(|f| f.two.sync.as_mut()).filter(|s| s.can_pick()) else { return };
        // At once, so that another click goes on from this one.
        let was = sync.choice.replace(Some(to.clone())).flatten();
        // What counts is on its way.
        if was.is_none() && let Some(f) = self.full() { f.two.heard = false }
        let args = json!({ "league": *key.1, "out": to.out, "known": to.known });
        cx.ask_later(Lane::Files, "poe2-stash-tabs", args, move |said, me, cx| {
            if me.whose(cx) != key { return }
            match said {
                Ok(_) => if let Some(t) = says { me.tell(&t, was.map(|w| Do::CountTabs(w, None)), cx) },
                Err(e) => { if let Some(s) = me.full().and_then(|f| f.two.sync.as_mut()) { s.choice = Some(was) } me.tell(&format!("Couldn't change that: {e}"), None, cx) }
            }
            me.ask_two(false, cx);
            me.show(cx);
        });
    }
    /// The kinds a sync leaves out. `set`: from now on, and out of what is shown at once.
    pub(super) fn kinds_of_two(&mut self, set: Option<Vec<String>>, cx: &mut Cx<Self>) {
        let changes = set.is_some();
        let args = set.map_or(json!({}), |s| json!({ "exclude": s }));
        cx.ask_later(Lane::Files, "poe2-sync-exclusions", args, move |said, me, cx| {
            match said.and_then(|t| serde_json::from_str::<Value>(&t).map_err(|e| e.to_string())) {
                Ok(v) => { if let Some(f) = me.full() { f.two.kinds = Arc::new(v) } }
                Err(e) if changes => return me.tell(&format!("Couldn't change that: {e}"), None, cx),
                Err(_) => {}
            }
            if changes { me.ask_two(false, cx) }
            me.show(cx);
        });
    }
    /// With nothing looking, only how the sync goes is kept.
    fn light(&mut self, _cx: &mut Cx<Self>) {
        if self.looked_at() { return }
        if let Some(f) = self.full() && f.two.adding.is_none() && !f.two.owes_point() { (f.two.rows, f.two.of, f.two.heard) = (None, None, false); f.two.left = None; if let Some(s) = &mut f.two.sync { (s.items, s.left) = (Arc::default(), Arc::default()) } }
    }
}
