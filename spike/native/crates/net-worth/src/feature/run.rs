//! The run of a strategy going now, and those over: started and stopped here,
//! so that a run's end reads your stash with no window open. Ported from
//! net-worth/run-store.ts, run-start.ts, run-stop.ts and run-time.ts.
use super::*;
use crate::open_run::{From, OpenRun};
use crate::outside;
use crate::runs::{Final, MOST};
use crate::summary::Last;
use crate::{ledger, site};
use woke_sessions::maps::MapRun;
use woke_sessions::saved::rows;

/// The area you were in as it began needs a line from before it.
pub(super) const LOOKBACK: i64 = 6 * 3_600_000;
/// Stop waits this long for its last read of the stash.
const READ_WAIT: i64 = 90_000;
/// PoE 2's sync takes minutes: price checks go first.
const SYNC_WAIT: i64 = 5 * 60_000;
const MOST_DAYS: usize = 60;

/// Stop, step by step: your stash is read once more, then what you have at Faustus.
pub(super) struct Stop { pub id: String, pub key: Key, pub at: i64, pub phase: Phase, until: i64, /** PoE 2: the background said whether a sync is under way. */ pub asked: bool }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase { Stash, Listings }
/// What the log says of a stretch.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Spent { pub time: Times, pub maps: f64, pub fights: f64 }
/// The run the Runs tab shows, with its maps, oldest first.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Shown { pub id: String, pub maps: Vec<MapRun>, pub spent: Option<Spent>, pub to: i64 }

fn base36(mut n: i64) -> String { let mut s = vec![]; while n > 0 { s.push(char::from_digit((n % 36) as u32, 36).unwrap()); n /= 36 } s.iter().rev().collect() }
fn spent_in(w: &Where, from: i64, to: i64) -> Spent {
    let n = |l: &[i64]| l.iter().filter(|at| **at >= from && **at <= to).count() as f64;
    Spent { time: crate::marks::time_in(&w.until(to), from, to), maps: n(&w.maps), fights: n(&w.fights) }
}
/// PoE 2: what sold since the last sync is still in what that counted.
pub fn counted_sales(all: &[Sale], poe2: bool, last: Option<i64>) -> std::borrow::Cow<'_, [Sale]> {
    let last = last.unwrap_or(0);
    if !poe2 || all.iter().all(|s| s.at <= last) { all.into() } else { all.iter().filter(|s| s.at <= last).cloned().collect::<Vec<_>>().into() }
}
fn sales_of(b: &super::files::Book) -> std::borrow::Cow<'_, [Sale]> { counted_sales(&b.sales.list, b.poe2, b.full.as_ref().and_then(|f| f.two.points.as_ref()?.last()).map(|p| p.at)) }
/// Any item is asked for by its name alone.
fn by_name(book: &PriceBook, name: &str) -> Option<f64> { book.worth(name).or_else(|| ["DIVINATION_CARD", "GEM", "UNIQUE", "CAPTURED_BEAST"].iter().find_map(|ns| book.by_name(ns, name)).map(|r| r.chaos)).filter(|c| *c > 0.) }

/// Today's price for a line of a kit: its item's in the stash, else by its name.
pub fn kit_price(worth: Option<&Worth>, book: &PriceBook, key: Option<&str>, name: &str) -> Option<f64> {
    let lines = || worth.into_iter().flat_map(|w| &w.lines).filter(|l| l.unit > 0.);
    let n = name.to_lowercase();
    key.and_then(|k| lines().find(|l| *l.key == *k)).or_else(|| lines().find(|l| l.name.to_lowercase() == n)).map(|l| l.unit).or_else(|| if name == "Divine Orb" { book.divine } else { by_name(book, name) })
}

impl NetWorth {
    fn id(&mut self, now: i64) -> String { self.ids += 1; format!("{}{}", base36(now), base36(self.ids)) }
    pub(super) fn runs(&self) -> Option<&Runs> { self.books.first()?.full.as_ref().filter(|f| f.runs.ready()).map(|f| &**f.runs.get()) }
    fn points(&self) -> Vec<ledger::Point> { self.books.first().and_then(|b| Some(b.full.as_ref()?.line(b.poe2).into_owned())).unwrap_or_default() }
    fn poe2(&self) -> bool { self.books.first().is_some_and(|b| b.poe2) }

    pub(super) fn has_points(&self) -> bool { self.books.first().is_some_and(|b| b.full.as_ref().is_some_and(|f| if b.poe2 { f.two.points.as_ref().is_some_and(|p| !p.is_empty()) } else { !f.ledger.get().points.is_empty() })) }

    /// The log between two times. None: there is none.
    fn spent(&self, from: i64, to: i64, cx: &Cx<Self>) -> Option<Spent> {
        let poe2 = self.poe2();
        let seen = &self.seen[poe2 as usize];
        if seen.read && seen.from <= from - LOOKBACK { return Some(spent_in(&seen.at, from, to)) }
        let mut w = Where::new(from - LOOKBACK);
        for l in read_log(&cx.ask("game-log-range", &json!({ "from": from - LOOKBACK, "to": to, "sessions": true })).ok()?, poe2)? { w.hear(&self.rules[poe2 as usize], &l) }
        Some(spent_in(&w, from, to))
    }
    /// The maps Sessions kept from its first day to its last, oldest first. The
    /// recent ones too: today's file may not be written yet.
    fn maps_of(&self, run: &Run, now: i64, cx: &Cx<Self>) -> Vec<MapRun> {
        let end = run.stopped_at.unwrap_or(now);
        let mut days = vec![];
        let mut at = woke_clock::day_start(run.start_at) + 12 * 3_600_000;
        loop {
            let k = woke_clock::day_key(at.min(end));
            if !days.contains(&k) { days.push(k) }
            if at >= end || days.len() > MOST_DAYS { break }
            at += ledger::DAY_MS;
        }
        // The last day too, when noon of the one before was past the end's own hour.
        let last = woke_clock::day_key(end);
        if days.len() <= MOST_DAYS && !days.contains(&last) { days.push(last) }
        let read = |c: &str, k: &str| cx.ask("doc-get", &json!({ "collection": c, "key": k })).ok().and_then(|t| serde_json::from_str(&t).ok()).map_or(vec![], rows::<MapRun>);
        // Sessions' files, by game.
        let game = if self.poe2() { "-poe2" } else { "" };
        let mut by: IndexMap<String, MapRun> = IndexMap::new();
        for m in days.iter().flat_map(|k| read(&format!("map-history{game}"), k)).chain(read(&format!("session-story{game}"), "recent-maps")) {
            if by.get(&m.key).is_none_or(|was| m.left_at >= was.left_at) { by.insert(m.key.clone(), m); }
        }
        let r = &self.rules[self.poe2() as usize];
        let mut out: Vec<MapRun> = by.into_values().filter(|m| !r.is_skipped(&m.name) && !r.is_logbook_run(&m.key) && m.left_at > run.start_at && m.entered_at <= end).collect();
        out.sort_by_key(|m| m.entered_at);
        out
    }
    pub(super) fn outside(&self, run: &Run) -> outside::Sums { self.books.first().map_or(Default::default(), |b| outside::of(run, &sales_of(b), &self.sale_rates).sums()) }

    /// What a run that is over keeps. The log and Sessions' files may be gone since: it never loses what it had.
    fn finish(&self, run: Run, cx: &Cx<Self>) -> Run {
        let Some(end) = run.stopped_at else { return run };
        let had = run.done.clone().unwrap_or_default();
        let read = if had.time.is_some() { None } else { self.spent(run.start_at, end, cx).filter(|s| s.time.there() + s.time.off > 0.) };
        let fights = read.map_or(had.fights, |s| s.fights);
        let maps = (self.maps_of(&run, end, cx).len() as f64).max(read.map_or(0., |s| s.maps)).max(had.maps);
        let t = run.totals(&self.points(), maps, fights, end, &[], self.outside(&run));
        let done = Final { profit_chaos: t.profit, maps, fights, per_map_chaos: t.per_map, per_hour_chaos: t.per_hour, faustus_chaos: t.faustus, stash_chaos: Some(t.stash), time: read.map(|s| s.time).or(had.time) };
        Run { done: Some(done), ..run }
    }

    /// False: past runs couldn't be read, and nothing is saved over them.
    fn save_runs(&mut self, next: Runs, cx: &mut Cx<Self>) -> bool {
        let Some(f) = self.full() else { return false };
        if !f.runs.load(cx) { self.tell("Couldn't read your saved runs. Try again", None, cx); return false }
        let next = Shared(Arc::new(next));
        if !f.runs.update(cx, move |r| *r = next.clone()) { self.tell("Couldn't save the run. It is tried again in a minute", None, cx) }
        self.save_board(cx);
        true
    }
    /// Past runs by strategy, for the search.
    pub(super) fn save_board(&mut self, cx: &mut Cx<Self>) {
        let Some(b) = self.books.first() else { return };
        let Some(f) = b.full.as_ref().filter(|f| f.runs.ready() && !b.poe2) else { return };
        let board = runs::board(&b.league, &f.runs.get().done);
        if self.board == board { return }
        let args = json!({ "collection": "net-worth", "key": format!("{}-run-board", b.league), "value": board });
        self.board = board;
        // Atlas, which shows what each strategy earned, hears of it from the host.
        cx.ask_later(Lane::Files, "doc-put", args, |said, me, _| if said.is_err() { me.board = Value::Null });
    }

    /// The dock's number and the search's answer for the run going on.
    pub(super) fn run_glance(&mut self, cx: &mut Cx<Self>) {
        let now = self.now();
        let Some(b) = self.books.first() else { return };
        let (league, run) = (b.league.to_string(), self.runs().and_then(|r| r.live.clone()));
        let g = run.map(|run| {
            let points = self.points();
            // The profit is as of the last read, so its time is too.
            let to = points.last().map_or(run.start_at, |p| p.at.max(run.start_at));
            let spent = self.spent(run.start_at, to, cx);
            let maps = (self.maps_of(&run, now, cx).len() as f64).max(spent.map_or(0., |s| s.maps));
            let fights = spent.map_or(0., |s| s.fights);
            let t = run.totals(&points, maps, fights, now, &[], self.outside(&run));
            runs::Glance { league, name: run.name.clone(), start_at: run.start_at, at: now, profit_chaos: t.profit, maps, fights, per_hour_chaos: t.per_hour, craft: run.craft(), time: spent.map(|s| s.time), time_to: spent.map(|_| to), cost_per_map_chaos: t.cost_per_map, divine: cx.prices().divine, faustus_chaos: t.faustus, top: run.top_drop() }
        });
        if let Some(b) = self.books.first_mut() && *b.small.run.get() != g { b.small.run.update(cx, move |x| *x = g.clone()); }
    }

    fn relive(&self, run: &mut Run, cx: &Cx<Self>) -> bool {
        let w = self.books.first().and_then(|b| b.full.as_ref()).and_then(|f| f.two.shown.as_ref().and_then(|x| x.worth.clone()).or(f.worth.clone()));
        run.relive(&|key, name| kit_price(w.as_deref(), cx.prices(), key, name))
    }

    /// A counted read's changes join the run going on.
    pub(super) fn run_read(&mut self, d: Option<&crate::baseline::Diff>, cx: &mut Cx<Self>) {
        self.save_board(cx);
        let Some(r) = self.runs().filter(|r| r.live.is_some()).cloned() else { return };
        let mut run = r.live.clone().unwrap();
        // Past the press of Stop nothing is the run's any more.
        let ending = self.stop.as_ref().filter(|s| s.id == run.id && s.phase == Phase::Listings).map(|s| s.at);
        let own = run.stopped_at;
        if ending.is_some() { run.stopped_at = ending }
        let mut moved = d.is_some_and(|d| run.take(d));
        run.stopped_at = own;
        if ending.is_none() { moved |= self.relive(&mut run, cx) }
        if moved { self.save_runs(Runs { live: Some(run), ..r }, cx); }
        self.run_glance(cx);
    }

    // ---- start ----

    pub(super) fn begin(&mut self, name: String, at: Option<i64>, kit: Option<Vec<Cost>>, craft: bool, cx: &mut Cx<Self>) {
        if self.starting || self.stop.is_some() { return }
        let poe2 = self.poe2();
        let Some(f) = self.open(cx) else { return };
        if !f.runs.ready() { return self.tell("Couldn't read your saved runs. Try again", None, cx) }
        let Some(at) = at.or_else(|| f.line(poe2).last().map(|p| p.at)) else { return self.tell(if poe2 { "Sync your tabs first: a run starts from a sync" } else { "Read your stash first: a run starts from a read" }, None, cx) };
        // What is priced in PoE 2 is in the tabs, and counted there: nothing is up beside them.
        if poe2 { self.started(name, at, kit, craft, None, cx); return self.show(cx) }
        self.starting = true;
        let key = self.whose(cx);
        let read = self.asks(cx).map(|(c, account)| (c, account, key.1.clone()));
        let now = self.now();
        // What is up now is from before the run.
        cx.later(Lane::Aside, move || read.and_then(|(c, a, l)| site::own(&c, &a, &l, 0, now, false)), move |read, me, cx| {
            me.starting = false;
            if me.whose(cx) != key { return me.show(cx) }
            me.started(name, at, kit, craft, Some(read), cx);
            me.show(cx);
        });
        self.show(cx);
    }
    fn started(&mut self, name: String, at: i64, kit: Option<Vec<Cost>>, craft: bool, read: Option<Result<listed::Read, String>>, cx: &mut Cx<Self>) {
        let now = self.now();
        let Some(f) = self.open(cx) else { return };
        let (doc, diffs, league) = ((**f.runs.get()).clone(), f.ledger.get().diffs.clone(), self.books[0].league.clone());
        let known = self.full().map(|f| f.listed.get().0.clone()).filter(|l| l.league == *league).map_or(IndexMap::new(), |l| l.first_seen.clone());
        let id = self.id(now);
        let mut run = Run::new(id, &league, &name, at);
        if craft { run.kind = Some("craft".into()) }
        run.take_all(&diffs);
        // The costs you typed for this name last time, without what was bought then.
        let costs = kit.unwrap_or_else(|| doc.done.iter().find(|r| r.name == run.name && !r.craft()).map_or(vec![], |r| r.costs.iter().map(|c| Cost { bought: None, ..c.clone() }).collect()));
        run.costs = costs.into_iter().map(|c| Cost { id: self.id(now), ..c }).collect();
        // What the last one left outside the stash isn't this one's.
        if let Some(last) = doc.live.as_ref().or(doc.done.first()) && !doc.all().any(|r| r.carried_from.as_deref() == Some(&last.id)) {
            let (held, sales) = outside::left_over(&last.with_gap(&diffs, at), &sales_of(&self.books[0]), &self.sale_rates);
            (run.carried, run.carried_sales, run.carried_from) = (held, sales, Some(last.id.clone()));
        }
        match read {
            None => {}
            Some(Ok(read)) => {
                run.start_listings = outside::at_start(&read.listings, &known, at);
                let after: Vec<Sale> = read.listings.iter().filter(|l| l.at > at).cloned().collect();
                if !after.is_empty() { run.faustus = Some(listed::Read { at: read.at, listings: after, more: false }) }
                self.merge(&league, read, cx);
            }
            Some(Err(e)) => {
                run.start_listings = outside::at_start(&[], &known, at);
                self.tell(&format!("Started without your Faustus listings: {e}"), None, cx);
            }
        }
        self.relive(&mut run, cx);
        let mut done = doc.done;
        if let Some(live) = doc.live { let end = live.stopped_at.unwrap_or(now); done.insert(0, self.finish(Run { stopped_at: Some(end), ..live }, cx)) }
        done.truncate(MOST);
        if self.save_runs(Runs { live: Some(run), done }, cx) { self.mark_back(cx); self.run_glance(cx) }
    }

    // ---- stop ----

    pub(super) fn end(&mut self, cx: &mut Cx<Self>) {
        if self.stop.is_some() || self.open(cx).is_none() { return }
        let Some(run) = self.runs().and_then(|r| r.live.as_ref()) else { return };
        let now = self.now();
        let (id, key) = (run.id.clone(), self.whose(cx));
        self.stop = Some(Stop { id: id.clone(), key, at: now, phase: Phase::Stash, until: now + if self.poe2() { SYNC_WAIT } else { READ_WAIT }, asked: false });
        if self.poe2() { self.ask_two(true, cx); return self.show(cx) }
        cx.ask_later(Lane::Aside, "stash-reader-read", Value::Null, move |said, me, cx| {
            if !me.stop.as_ref().is_some_and(|s| s.id == id && s.phase == Phase::Stash) { return }
            let last = |why: &str| format!("Stopped on the last stash read: {why}");
            let status = said.map(|t| serde_json::from_str::<Reader>(&t).unwrap_or_default());
            match status {
                Err(e) => { me.tell(&last(&e), None, cx); me.listings_of_end(None, cx) }
                Ok(s) if s.error.is_some() => { me.tell(&last(&s.error.as_ref().unwrap().message), None, cx); me.heard_reader(s, cx); me.listings_of_end(None, cx) }
                Ok(s) => {
                    let read = s.last_read_at.filter(|_| !s.running && s.league.as_deref() == Some(&*me.whose(cx).1));
                    me.heard_reader(s, cx);
                    // Counted already, or as soon as its answers are in (`read_done`).
                    let counting = read.is_some_and(|_| me.books.first().is_some_and(|b| b.want.is_some()));
                    if !counting { let at = read.filter(|r| me.counted_at() == Some(*r)); me.listings_of_end(at, cx) }
                }
            }
        });
        self.show(cx);
    }
    pub(super) fn counted_at(&self) -> Option<i64> { self.books.first()?.full.as_ref()?.history.get().counted_read_at }
    /// A read was counted, or couldn't be: Stop goes on.
    pub(super) fn read_done(&mut self, read: i64, counted: bool, cx: &mut Cx<Self>) {
        if self.stop.as_ref().is_some_and(|s| s.phase == Phase::Stash && read >= s.at) { self.listings_of_end(Some(read).filter(|_| counted), cx) }
    }
    /// The last read of the stash took too long.
    pub(super) fn end_waited(&mut self, now: i64, cx: &mut Cx<Self>) {
        if !self.stop.as_ref().is_some_and(|s| s.phase == Phase::Stash && s.until <= now) { return }
        if self.poe2() { return self.end_on_last("the sync took too long", cx) }
        self.tell("Stopped on the last stash read: the read took too long", None, cx);
        self.listings_of_end(None, cx);
    }
    /// PoE 2: the last sync is in, or there is none to wait for.
    pub(super) fn end_two(&mut self, cx: &mut Cx<Self>) {
        let Some((at, true)) = self.stop.as_ref().filter(|s| s.phase == Phase::Stash).map(|s| (s.at, s.asked)) else { return };
        let Some(f) = self.books.first().filter(|b| b.poe2).and_then(|b| b.full.as_ref()) else { return };
        let Some(st) = f.two.sync.as_ref().map(|s| s.status.clone()) else { return self.end_on_last("the tabs couldn't be read", cx) };
        if st.running || f.two.adding.is_some() { return }
        if let Some(read) = f.two.points.as_ref().and_then(|p| p.last()).map(|p| p.at).filter(|r| *r >= at) { return self.end_at(read, cx) }
        // Read, and not counted yet.
        if st.read_at.is_some_and(|r| r >= at) && f.two.owes_point() && st.error.is_none() { return }
        let why = match (&st.error, st.next_sync_at.filter(|n| *n > self.now())) {
            (Some(e), _) => e.message.trim_end_matches('.').to_string(),
            (None, Some(n)) => format!("the next one can start in {} min", (n - self.now() + 59_999) / 60_000),
            _ => "no new one came".into(),
        };
        self.end_on_last(&why, cx)
    }
    /// The run ends with the last sync it has. With none since its start there is nothing to end on: it goes on.
    fn end_on_last(&mut self, why: &str, cx: &mut Cx<Self>) {
        let Some(start) = self.runs().and_then(|r| r.live.as_ref()).map(|r| r.start_at) else { self.stop = None; return self.show(cx) };
        let Some(last) = self.points().last().map(|p| p.at).filter(|at| *at > start) else {
            self.stop = None;
            self.tell(&format!("The run goes on: nothing was synced since it began, and {why}"), None, cx);
            return self.show(cx)
        };
        self.end_at(last, cx);
        self.tell(&format!("Stopped as of the sync at {}: {why}", ledger::clock(last)), None, cx);
    }
    fn end_at(&mut self, at: i64, cx: &mut Cx<Self>) {
        let Some(s) = &mut self.stop else { return };
        (s.at, s.phase) = (at, Phase::Listings);
        let id = s.id.clone();
        self.ended(&id, None, cx);
        self.show(cx)
    }
    pub(super) fn end_due(&self) -> Option<i64> { self.stop.as_ref().filter(|s| s.phase == Phase::Stash).map(|s| s.until) }
    /// `read`: the last one, when the run has it: the run ends with it, else at the press.
    fn listings_of_end(&mut self, read: Option<i64>, cx: &mut Cx<Self>) {
        let Some(start) = self.runs().and_then(|r| r.live.as_ref()).map(|r| r.start_at) else { self.stop = None; return self.show(cx) };
        let asks = self.asks(cx);
        let Some(s) = &mut self.stop else { return };
        s.phase = Phase::Listings;
        s.at = read.unwrap_or(s.at).max(start);
        let (id, league, now) = (s.id.clone(), s.key.1.clone(), self.now());
        cx.later(Lane::Aside, move || asks.and_then(|(c, a)| site::own(&c, &a, &league, start, now, false)), move |read, me, cx| { me.ended(&id, Some(read), cx); me.show(cx) });
        self.show(cx);
    }
    fn ended(&mut self, id: &str, read: Option<Result<listed::Read, String>>, cx: &mut Cx<Self>) {
        let Some(s) = self.stop.take_if(|s| s.id == id) else { return };
        if self.whose(cx) != s.key { return self.tell("League changed: the run was not stopped", None, cx) }
        let Some(mut r) = self.runs().cloned() else { return };
        let Some(mut run) = r.live.take_if(|l| l.id == id) else { return };
        match read { None => {} Some(Ok(l)) => run.faustus = Some(l), Some(Err(e)) => self.tell(&format!("Stopped without your Faustus listings: {e}"), None, cx) }
        run.stopped_at = Some(s.at);
        let run = self.finish(run, cx);
        r.done.insert(0, run);
        r.done.truncate(MOST);
        if !self.save_runs(r, cx) { return }
        self.run_glance(cx);
        // Its summary opens by itself, unless you're in a map again by now.
        self.summary = Some((id.into(), self.now()));
        let view = if self.poe2() { "poe2View" } else { "view" };
        self.change(cx, |w| w[view] = "runs".into());
        if self.in_field() { self.tell("Run stopped. Its summary is in Net worth › Runs", None, cx) } else if !self.shown { cx.open(KIND, json!({ "tab": "runs" })) }
    }

    // ---- the Runs tab ----

    /// `keep`: a change that moves no number, so that a run's saved totals stay.
    pub(super) fn edit_run(&mut self, id: &str, keep: bool, f: &dyn Fn(&mut Run), cx: &mut Cx<Self>) {
        let Some(mut r) = self.runs().cloned() else { return self.tell("Couldn't read your saved runs. Try again", None, cx) };
        let live = r.live.as_ref().is_some_and(|l| l.id == id);
        if live { f(r.live.as_mut().unwrap()) }
        else if let Some(i) = r.done.iter().position(|x| x.id == id) {
            f(&mut r.done[i]);
            if !keep { r.done[i] = self.finish(r.done[i].clone(), cx) }
        } else { return }
        if self.save_runs(r, cx) && live && self.has_points() { self.run_glance(cx) }
    }
    /// One search: what the run has listed since it began.
    pub(super) fn read_run(&mut self, id: String, cx: &mut Cx<Self>) {
        if self.reading_up || self.stop.is_some() { return }
        let Some(start) = self.runs().and_then(|r| r.find(&id)).map(|r| r.start_at) else { return };
        let (key, now, asks) = (self.whose(cx), self.now(), self.asks(cx));
        self.reading_up = true;
        let league = key.1.clone();
        cx.later(Lane::Aside, move || asks.and_then(|(c, a)| site::own(&c, &a, &league, start, now, false)), move |read, me, cx| {
            if me.whose(cx) != key { return }
            me.reading_up = false;
            match read { Ok(r) => me.edit_run(&id, false, &move |x| x.faustus = Some(r.clone()), cx), Err(e) => me.tell(&format!("Couldn't read your Faustus listings: {e}"), None, cx) }
            me.show(cx);
        });
    }
    pub(super) fn delete_run(&mut self, id: &str, cx: &mut Cx<Self>) {
        let Some(mut r) = self.runs().cloned() else { return self.tell("Couldn't read your saved runs. Try again", None, cx) };
        r.done.retain(|x| x.id != id);
        if !self.save_runs(r, cx) { return }
        // The search's last run, when it was this one.
        let key = format!("{}-run-last", self.books[0].league);
        let last = cx.ask("doc-get", &json!({ "collection": "net-worth", "key": key })).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok());
        if last.is_some_and(|l| l["id"] == id) { cx.ask_later(Lane::Files, "doc-put", json!({ "collection": "net-worth", "key": key, "value": null }), |_, _, _| {}) }
    }
    /// Its maps and where its time went.
    pub(super) fn look_run(&mut self, id: Option<String>, cx: &mut Cx<Self>) {
        let Some(run) = id.as_ref().and_then(|id| self.runs()?.find(id)).cloned() else { self.looked = None; return };
        let now = self.now();
        let last = self.points().last().map_or(run.start_at, |p| p.at.max(run.start_at));
        let to = run.stopped_at.unwrap_or(last);
        let read = self.spent(run.start_at, to, cx);
        // A log that has lost those days reads as nearly no play: what was kept stands.
        let kept = if run.stopped_at.is_some() { run.done.as_ref().and_then(|f| f.time) } else { self.books[0].small.run.get().as_ref().and_then(|g| g.time) };
        let played = read.map_or(0., |s| s.time.there());
        let spent = match kept.filter(|k| k.there() > 0. && (played == 0. || run.stopped_at.is_some() && k.there() > played)) { Some(time) => Some(Spent { time, ..read.unwrap_or_default() }), None => read };
        self.looked = Some(Arc::new(Shown { maps: self.maps_of(&run, now, cx), spent, to, id: run.id }));
    }
    /// The run over last, for the search: once its maps are read.
    pub(super) fn keep_last(&mut self, cx: &mut Cx<Self>) {
        let Some(b) = self.books.first().filter(|b| !b.poe2) else { return };
        let Some(f) = b.full.as_ref().filter(|f| f.runs.ready()) else { return };
        let done = &f.runs.get().done;
        let Some(run) = done.first().filter(|r| !r.craft() && self.looked.as_ref().is_some_and(|l| l.id == r.id)) else { return };
        let from = From { points: &f.ledger.get().points, sales: &b.sales.list, rates: &self.sale_rates, worth: f.worth.as_deref(), shown: self.looked.clone(), time: self.time, now: self.now() };
        let open = OpenRun::of(run.clone(), from);
        let s = open.summary(done, &|c| self.unit.price(c));
        let t = open.totals;
        let last = Last { league: b.league.to_string(), id: run.id.clone(), name: run.name.clone(), start_at: run.start_at, stopped_at: run.stopped_at.unwrap_or(0), profit_chaos: t.profit, maps: t.maps, fights: (t.fights > 0.).then_some(t.fights),
            per_map_chaos: t.per_map, usual_per_map_chaos: s.usual.and_then(|u| u.per_map), best: run.top_drop(), tips: s.tips };
        let last = serde_json::to_value(last).unwrap_or_default();
        if self.last == last { return }
        let args = json!({ "collection": "net-worth", "key": format!("{}-run-last", b.league), "value": last });
        self.last = last;
        cx.ask_later(Lane::Files, "doc-put", args, |said, me, _| if said.is_err() { me.last = Value::Null });
    }
}
