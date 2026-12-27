//! Your sales and what you have at Faustus. Ported from net-worth/sales-store.ts,
//! pending-store.ts, cheapest-store.ts and line-out-store.ts.
use super::*;
use crate::site;
use woke_core::data::Namespace;

/// After the background's own quiet read of your sales as you come home.
pub(super) const HOME_WAIT: i64 = 5_000;
const NO_ACCOUNT: &str = "Sign in to pathofexile.com, or set your account name in Settings";

impl NetWorth {
    /// Whom to ask for your listings, and through what.
    pub(super) fn asks(&self, cx: &Cx<Self>) -> Result<(Client, String), String> {
        let account = self.reader.account.clone().or_else(|| cx.settings()["accountName"].as_str().map(Into::into)).filter(|a| !a.is_empty());
        let account = account.ok_or_else(|| format!("{NO_ACCOUNT}, to read your Faustus listings"))?;
        Ok((self.rest.client(cx.played().game).ok_or("The trade site can't be asked now")?, account))
    }

    // ---- sales ----

    /// `manual`: from the site; the background keeps to its limits.
    pub(super) fn ask_sales(&mut self, manual: bool, cx: &mut Cx<Self>) {
        let key = self.whose(cx);
        if key.1.is_empty() { return }
        if manual && let Some(b) = self.books.first_mut() { b.sales.reading = true }
        let args = json!({ "league": *key.1, "read": if manual { "manual" } else { "none" } });
        cx.ask_later(if manual { Lane::Aside } else { Lane::Files }, "trade-history", args, move |said, me, cx| {
            let Some(b) = me.at(&key) else { return };
            if manual { b.sales.reading = false }
            match said.ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()).filter(|v| v["sales"].is_array()) {
                Some(v) => me.heard_sales(v, cx),
                None => {
                    if manual { b.sales.error = Some(Trouble { kind: "failed".into(), message: "Couldn't read your sales. Is the stash reader on (Settings › Modules)?".into(), retry_at: None }) }
                    me.show(cx)
                }
            }
        });
    }
    pub(super) fn heard_sales(&mut self, mut v: Value, cx: &mut Cx<Self>) {
        let looked = self.looked_at();
        let Some(b) = self.books.first_mut().filter(|b| v["league"] == *b.league && v["sales"].is_array()) else { return };
        let mut list: Vec<Sale> = woke_sessions::saved::rows(v["sales"].take());
        // Only a tooltip needs the whole item.
        if !looked { for s in &mut list { s.tip = None } }
        let old = &b.sales.list;
        b.sales = Sales { list: if ***old == list { old.clone() } else { Arc::new(list.into()) }, read_at: v["readAt"].as_f64().map(|n| n as i64), known: true, reading: b.sales.reading, error: serde_json::from_value(v["error"].take()).ok().flatten() };
        if b.full.is_some() { self.value(cx) }
        if self.runs().is_some_and(|r| r.live.is_some()) && self.has_points() { self.run_glance(cx) }
        self.show(cx);
    }

    /// What only the search shows. A file that can't be read is as none.
    pub(super) fn find(&mut self, cx: &mut Cx<Self>) {
        fn read<T: serde::de::DeserializeOwned + Send + Sync + 'static>(me: &NetWorth, name: &str, put: fn(&mut Found, Option<Arc<T>>), cx: &mut Cx<NetWorth>) {
            let key = me.whose(cx);
            cx.ask_later(Lane::Files, "doc-get", json!({ "collection": files::collection(key.0), "key": format!("{}-{name}", key.1) }), move |said, me, cx| {
                if me.whose(cx) != key { return }
                let doc = said.ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()).filter(|v| v["league"] == *key.1);
                put(&mut me.found, doc.and_then(|v| serde_json::from_value(v).ok()).map(Arc::new));
                cx.changed();
            });
        }
        // PoE 2 answers with sales only, which are always here.
        let key = self.whose(cx);
        if key.0 || key.1.is_empty() { return }
        read(self, "run-board", |f, d| f.board = d, cx);
        read(self, "run-last", |f, d| f.last = d, cx);
        read(self, "pending", |f, d: Option<Arc<listed::Listed>>| f.listed = d.map(|d| { let mut d = Arc::unwrap_or_clone(d); for l in &mut d.listings { l.tip = None } Arc::new(d) }), cx);
        read(self, "cheapest", |f, d| f.cheapest = d, cx);
    }

    // ---- listings ----

    /// A read of all your listings. One of a league you left is saved in its own file.
    pub(super) fn merge(&mut self, league: &str, read: listed::Read, cx: &mut Cx<Self>) {
        let Some(f) = self.open(cx) else { return };
        f.listed.load(cx);
        let was = f.listed.get().0.clone();
        let next = was.merge(league, read);
        if next == *was { return }
        let new = Shared(Arc::new(next));
        let glance = listed::Glance::of(&new);
        // Not read yet: it goes on top of what the file has.
        f.listed.update(cx, move |l| *l = if l.0.read_at > new.0.read_at && l.0.league == new.0.league { l.clone() } else { Shared(Arc::new(l.0.merge(&new.0.league, listed::Read { at: new.0.read_at, listings: new.0.listings.clone(), more: new.0.more }))) });
        if let Some(b) = self.books.first_mut() { b.small.up.update(cx, move |x| *x = Some(glance.clone())); }
        // PoE 2's come with a sync, and are summed with it.
        if !self.books.first().is_some_and(|b| b.poe2) { self.value(cx) }
    }
    /// `quiet`: by itself, so it makes way for a price check.
    pub(super) fn ask_listed(&mut self, quiet: bool, cx: &mut Cx<Self>) {
        let key = self.whose(cx);
        if key.0 || self.reading_up || key.1.is_empty() { return }
        let asks = match self.asks(cx) { Ok(a) => a, Err(e) => { if !quiet { self.up_error = Some(e); self.show(cx) } return } };
        (self.reading_up, self.up_error) = (true, None);
        let (league, now) = (key.1.clone(), self.now());
        cx.later(Lane::Aside, move || site::own(&asks.0, &asks.1, &league, 0, now, quiet), move |read, me, cx| {
            // Of a league you left: this one's own read may be on its way.
            if me.whose(cx) != key { return }
            me.reading_up = false;
            match read {
                Ok(read) => me.merge(&key.1, read, cx),
                Err(e) => if !quiet { me.up_error = Some(e) },
            }
            me.show(cx);
        });
        self.show(cx);
    }
    /// You've been home for a moment. A try that failed counts too: a limit isn't asked again at every visit.
    pub(super) fn home_read(&mut self, cx: &mut Cx<Self>) {
        let (now, game) = (self.now(), cx.played().game);
        let Some(b) = self.books.first().filter(|b| !b.poe2) else { return };
        // Never before you read them yourself once.
        let Some(up) = b.small.up.get().as_ref().filter(|u| u.league == *b.league) else { return };
        if !self.set.listed_auto || self.reader.account.is_none() || now - up.read_at < listed::REFRESH || now - self.last_home < listed::REFRESH { return }
        if self.rest.client(game).is_none_or(|c| now as f64 - c.last_search() < listed::AFTER_SEARCH as f64) { return }
        self.last_home = now;
        self.ask_listed(true, cx);
    }

    /// "Still cheapest?": one search, on a click.
    pub(super) fn check(&mut self, id: String, cx: &mut Cx<Self>) {
        let key = self.whose(cx);
        if self.checking.contains(&id) { return }
        let Some(l) = self.full().and_then(|f| f.listed.get().listings.iter().find(|l| l.id == id).cloned()) else { return };
        let gem = self.rest.data(cx.played().game).and_then(|d| {
            let find = |n: &str| d.items_by_ref(Namespace::Gem, n).and_then(|l| l.first().cloned());
            let info = find(&l.type_line).filter(|_| l.frame == 4)?;
            Some((find(info.gem.as_ref()?.normal_variant.as_ref()?)?.ref_name.clone(), info.trade_disc.clone()?))
        });
        let Some(body) = listed::cheapest_query(&l, gem.as_ref().map(|g| (g.0.as_str(), g.1.as_str()))) else { return };
        let mine = self.sale_rates.chaos(&l.price);
        let ready = match (mine, self.asks(cx)) {
            (None, _) => Err(format!("No price for {} yet (poe.ninja still loading?)", l.price.currency)),
            (_, Err(_)) if self.reader.account.is_none() => Err(NO_ACCOUNT.into()),
            (_, Err(e)) => Err(e),
            (Some(m), Ok(a)) => Ok((m, a)),
        };
        let (mine, (client, account)) = match ready { Ok(r) => r, Err(e) => { self.check_errors.insert(id, e); return self.show(cx) } };
        self.checking.insert(id.clone());
        self.check_errors.remove(&id);
        let (rates, league, now) = (self.sale_rates.clone(), key.1.clone(), self.now());
        cx.later(Lane::Aside, move || site::cheapest(&client, &account, &league, &l, body, mine, &rates, now), move |said, me, cx| {
            if me.whose(cx) != key { return }
            me.checking.remove(&id);
            match said {
                Ok(c) => me.keep_cheapest(cx, move |d, league| d.keep(league, &id, c.clone())),
                Err(e) => { me.check_errors.insert(id, e); }
            }
            me.show(cx);
        });
        self.show(cx);
    }
    /// The price check writes this file too, so it's read anew before each change.
    pub(super) fn keep_cheapest(&mut self, cx: &mut Cx<Self>, f: impl Fn(&mut listed::Cheapest, &str) + Send + 'static) {
        self.cheapest_again(cx);
        let Some(b) = self.books.first_mut() else { return };
        let league = b.league.clone();
        let Some(full) = b.full.as_mut() else { return };
        if !full.cheapest.update(cx, move |c| f(c.edit(), &league)) { self.tell("Couldn't save that. It is tried again in a minute", None, cx) }
    }
    pub(super) fn cheapest_again(&mut self, cx: &mut Cx<Self>) {
        let Some(b) = self.books.first_mut() else { return };
        let (c, key) = (files::collection(b.poe2), format!("{}-cheapest", b.league));
        let Some(f) = b.full.as_mut().filter(|f| f.cheapest.error().is_none()) else { return };
        let mut new = woke_feature::Doc::new(c, &key);
        // Held for a moment: what was read before stays.
        if new.load(cx) { f.cheapest = new }
    }
    /// Out of its list's total, or in it again.
    pub(super) fn leave_out(&mut self, listed: bool, id: String, out: bool, cx: &mut Cx<Self>) {
        let Some(b) = self.books.first_mut() else { return };
        let league = b.league.to_string();
        if !b.small.out.load(cx) { return self.tell("Couldn't read what you left out", None, cx) }
        let saved = b.small.out.update(cx, move |d| { let d = d.edit(); d.league = league.clone(); listed::LineOut::set(if listed { &mut d.listed } else { &mut d.sale }, &id, out) });
        if !saved { self.tell("Couldn't save what you left out. It is tried again in a minute", None, cx) }
    }
    /// What the unsold ones count for.
    pub(super) fn listed_total(&self, divine: Option<f64>) -> f64 {
        let Some(b) = self.books.first().filter(|b| !b.poe2) else { return 0. };
        let Some(up) = b.small.up.get().as_ref().filter(|u| u.league == *b.league) else { return 0. };
        up.total(b.small.each.get().as_ref().unwrap_or(&listed::Counted::default()), &b.sales.list, divine, &self.out_of(true))
    }
    pub(super) fn out_of(&self, listed: bool) -> HashSet<String> {
        let Some(b) = self.books.first() else { return HashSet::new() };
        let d = b.small.out.get();
        if d.league != *b.league { return HashSet::new() }
        if listed { &d.listed } else { &d.sale }.iter().cloned().collect()
    }
}
