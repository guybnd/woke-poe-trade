//! PoE 2: your public tabs as the background syncs them, a point of the chart a
//! sync, and what has a price in them as your listings. Ported from
//! net-worth/poe2-stash-store.ts and poe2-ledger-store.ts.
use super::*;
use woke_net::prices::units::PriceUnit;

impl NetWorth {
    /// Goes on with what a finished sync or a window needs.
    pub(super) fn feed_two(&mut self, cx: &mut Cx<Self>) {
        let key = self.whose(cx);
        self.value(cx);
        let priced = cx.prices().updated_at.is_some();
        let (divine, exalt) = (cx.prices().divine, cx.prices().rates(PriceUnit::default()).exalt);
        let Some(f) = self.full() else { return };
        let done = f.two.sync.as_ref().filter(|s| !s.status.running && !s.items.is_empty()).and_then(|s| s.status.read_at);
        if f.two.points.is_none() && !f.two.asked_points {
            f.two.asked_points = true;
            self.points_of_two(key, Value::Null, cx);
        } else if let (Some(at), Some(points), Some(rows), None, true) = (done, &f.two.points, &f.two.rows, f.two.adding, priced) && !points.iter().any(|p| p.at == at) {
            let scope = f.two.sync.as_ref().and_then(|s| s.status.scope());
            let p = poe2::Point::of(at, rows, divine, scope, exalt).since(points);
            f.two.adding = Some(at);
            self.points_of_two(key, serde_json::to_value(p).unwrap_or_default(), cx);
        } else { self.light(cx) }
        self.show(cx);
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
    fn points_of_two(&mut self, key: Key, point: Value, cx: &mut Cx<Self>) {
        let adds = !point.is_null();
        let args = if adds { json!({ "league": *key.1, "point": point }) } else { json!({ "league": *key.1 }) };
        cx.ask_later(Lane::Files, "poe2-stash-history", args, move |said, me, cx| {
            let Some(f) = me.at(&key).and_then(|b| b.full.as_mut()) else { return };
            let points = said.ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()).filter(|v| v["points"].is_array()).map(|mut v| woke_sessions::saved::rows(v["points"].take()));
            let read = points.is_some();
            if let Some(p) = points { f.two.points = Some(Arc::new(p)) }
            // Not read or not saved now: asked again with the next sync, or when a window opens.
            if adds && read { f.two.adding = None }
            if read { me.feed(cx) } else { me.show(cx) }
        });
    }
    /// The saved sync; `manual` starts one, which tells how it goes by `told`.
    pub(super) fn ask_two(&mut self, manual: bool, cx: &mut Cx<Self>) {
        let key = self.whose(cx);
        if !key.0 || key.1.is_empty() { return }
        let args = json!({ "league": *key.1, "read": if manual { "manual" } else { "none" } });
        cx.ask_later(Lane::Files, "poe2-stash", args, move |said, me, cx| {
            if me.whose(cx) != key { return }
            let Some(v) = said.ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()) else { return };
            me.heard_two(v, cx);
        });
    }
    pub(super) fn heard_two(&mut self, v: Value, cx: &mut Cx<Self>) {
        let league = self.whose(cx).1;
        if v["off"] == true {
            self.two_off = true;
            if let Some(f) = self.full() { (f.two.on, f.two.sync, f.two.rows) = (Some(false), None, None) }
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
        let Some(sync) = poe2::Sync::read(v) else { return };
        if self.open(cx).is_none() { return }
        let read = poe2::listed(&sync);
        if let Some(f) = self.full() { (f.two.on, f.two.sync, f.two.rows, f.two.adding, f.two.asked_points) = (Some(true), Some(sync), None, None, f.two.points.is_some()) }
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
        if let Some(f) = self.full() && f.two.adding.is_none() && f.two.points.is_some() { f.two.rows = None; if let Some(s) = &mut f.two.sync { s.items = Arc::default() } }
    }
}
