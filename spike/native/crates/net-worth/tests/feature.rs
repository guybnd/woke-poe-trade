//! Net worth in a made-up app, with no window and no game: what lands in its files.
mod common;
use common::*;
use common::fake::*;
use serde_json::{Value, json};
use std::sync::atomic::Ordering::SeqCst;
use std::sync::Arc;
use std::time::{Duration, Instant};
use woke_feature::{Features, Handle};
use woke_net::prices::book::PriceBook;
use woke_net_worth::feature::{Do, KIND, NetWorth, PickDo, State};
use woke_net_worth::tabs::Pick;
use woke_sessions::rates::RateTime;
use woke_settings::Game;

/// The same, but for the last digits of a sum.
fn near(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(a), Value::Number(b)) => { let (a, b) = (a.as_f64().unwrap(), b.as_f64().unwrap()); (a - b).abs() <= 1e-9 * a.abs().max(b.abs()).max(1.) }
        (Value::Array(a), Value::Array(b)) => a.len() == b.len() && a.iter().zip(b).all(|(a, b)| near(a, b)),
        (Value::Object(a), Value::Object(b)) => a.len() == b.len() && a.iter().all(|(k, v)| b.get(k).is_some_and(|w| near(v, w))),
        (a, b) => a == b,
    }
}
fn differ(at: &str, a: &Value, b: &Value, out: &mut Vec<String>) {
    match (a, b) {
        _ if near(a, b) => {}
        (Value::Object(x), Value::Object(y)) => for k in x.keys().chain(y.keys().filter(|k| !x.contains_key(*k))) { differ(&format!("{at}.{k}"), a.get(k).unwrap_or(&json!("<none>")), b.get(k).unwrap_or(&json!("<none>")), out) },
        (Value::Array(x), Value::Array(y)) if x.len() == y.len() => for i in 0..x.len() { differ(&format!("{at}[{i}]"), &a[i], &b[i], out) },
        _ => out.push(format!("{at}: got {}, want {}", a.to_string().chars().take(300).collect::<String>(), b.to_string().chars().take(300).collect::<String>())),
    }
}
/// Waits until its files are those.
fn leaves(what: &str, app: &Fake, want: &Value) {
    let end = Instant::now() + Duration::from_secs(4);
    loop {
        let got = app.files();
        if near(&got, want) { return }
        if Instant::now() > end { let mut out = vec![]; differ("", &got, want, &mut out); panic!("{what}\n{}", out.iter().take(25).cloned().collect::<Vec<_>>().join("\n")) }
        std::thread::sleep(Duration::from_millis(2));
    }
}
fn zone() { unsafe { std::env::set_var("TZ", "Australia/Melbourne") } }

/// Read after read, with what you do in between and with no window open: the
/// files are those of today's app (goldens/net-worth/store.golden.ts).
#[test]
fn a_leagues_reads_leave_todays_files() {
    zone();
    let (mut steps, mut acts) = (0, 0);
    for v in lines("store") {
        let league = v["league"].as_str().unwrap();
        let app = Arc::new(Fake::default());
        *app.settings.lock().unwrap() = v["settings"].clone();
        app.settings.lock().unwrap()["widgets"] = json!([{ "wmType": KIND, "wmId": 1 }]);
        *app.docs.lock().unwrap() = v["first"].as_object().unwrap().iter().map(|(k, v)| (k.clone(), v.clone())).collect();
        *app.sales.lock().unwrap() = v["sales"].clone();
        *app.log.lock().unwrap() = read(&v["log"]);
        app.now.store(v["begun"].as_i64().unwrap(), SeqCst);
        let (all, h) = begin(&app, Game::Poe1, league);
        // Today's page saved the last league's dock number once more as the prices came.
        let own = |d: &Value| Value::Object(d.as_object().unwrap().iter().filter(|(k, _)| k.strip_prefix("net-worth/").and_then(|k| k.strip_prefix(league)).is_some_and(|r| r.is_empty() || r.starts_with('-'))).map(|(k, v)| (k.clone(), v.clone())).collect());
        let mut was = v["begun"].as_i64().unwrap();
        until("it starts", &h, |s| s.sales.known);
        for (k, s) in v["steps"].as_array().unwrap().iter().enumerate() {
            let now = s["now"].as_i64().unwrap();
            let new: Vec<String> = app.log.lock().unwrap().iter().filter(|l| woke_clock::line_time(l).is_some_and(|t| t > was && t <= now)).cloned().collect();
            was = now;
            rests(&app);
            app.now.store(now, SeqCst);
            all.log_lines("Client.txt", &new, |l| woke_clock::line_time(l), 1);
            (*app.stash.lock().unwrap(), *app.days.lock().unwrap(), *app.unids.lock().unwrap()) = (s["stash"].clone(), s["days"].clone(), s["unids"].clone());
            all.prices(Arc::new(PriceBook::read(s["text"].as_str().unwrap().into(), league, false, now as f64).unwrap()));
            all.told("stash-reader", &json!({ "running": false, "progress": null, "league": league, "account": "a", "lastReadAt": now, "waiting": 0, "error": null }));
            leaves(&format!("{league} read {k}"), &app, &own(&s["docs"]));
            steps += 1;
            let act = &s["act"];
            if act.is_null() { continue }
            acts += 1;
            if let Some(p) = act["price"].as_array() { h.act(Do::Price { key: p[0].as_str().unwrap().into(), chaos: p[1].as_f64() }); }
            if let Some(p) = act["ignore"].as_array() { h.act(Do::Ignore { key: p[0].as_str().unwrap().into(), name: "x".into(), on: true }); }
            if let Some(p) = act["spend"].as_array() { h.act(Do::Spend { at: p[0].as_i64().unwrap(), mark: p[1].as_str().map(|m| if m == "spend" { "spend" } else { "counted" }), chaos: p[2].as_f64() }); }
            leaves(&format!("{league} act {k} {act}"), &app, &own(&s["acted"]));
        }
    }
    assert!(steps > 150 && acts > 40, "{steps} {acts}");
}

/// The same in PoE 2: sync after sync, some leagues with files from an older version
/// (goldens/net-worth/store-poe2.golden.ts), and what is seen of them.
#[test]
fn a_leagues_syncs_leave_todays_files() {
    zone();
    let (mut syncs, mut acts, mut old) = (0, 0, 0);
    for v in lines("store-poe2") {
        let league = v["league"].as_str().unwrap();
        let app = Arc::new(Fake::default());
        *app.settings.lock().unwrap() = v["settings"].clone();
        let first = &v["first"];
        *app.docs.lock().unwrap() = first["docs"].as_object().unwrap().iter().map(|(k, v)| (k.clone(), v.clone())).collect();
        if let Some(p) = first["history"]["points"].as_array() { *app.points.lock().unwrap() = p.clone(); old += 1 }
        app.now.store(v["begun"].as_i64().unwrap(), SeqCst);
        *app.sales.lock().unwrap() = json!([]);
        let (all, h) = begin(&app, Game::Poe2, league);
        until("it starts", &h, |s| s.sales.known);
        h.act(Do::Shown(true));
        for (k, s) in v["steps"].as_array().unwrap().iter().enumerate() {
            let now = s["now"].as_i64().unwrap();
            app.now.store(now, SeqCst);
            let shown = |out: &Value| { let mut r = s["reply"].clone(); r["excluded"] = out.clone(); r["items"].as_array_mut().unwrap().retain(|i| !out.as_array().unwrap().contains(&i["category"])); r };
            all.prices(Arc::new(PriceBook::read(one_base_each(s["text"].as_str().unwrap()), league, true, now as f64).unwrap()));
            all.told("trade-history", &json!({ "league": league, "readAt": now, "sales": s["sales"], "error": null }));
            *app.sync.lock().unwrap() = shown(&s["reply"]["excluded"]);
            all.told("poe2-stash", &shown(&s["reply"]["excluded"]));
            kept(&format!("{league} sync {k}"), &app, &h, s);
            syncs += 1;
            let act = &s["act"];
            if act.is_null() { continue }
            acts += 1;
            let text = |v: &Value| v.as_str().unwrap().to_string();
            if let Some(p) = act["price"].as_array() { h.act(Do::Price { key: text(&p[0]), chaos: p[1].as_f64() }); }
            if let Some(p) = act["ignore"].as_array() { h.act(Do::Ignore { key: text(&p[0]), name: "x".into(), on: p[1] == true }); }
            for (listed, p) in [(true, &act["listed"]), (false, &act["sale"])] { if let Some(p) = p.as_array() { h.act(Do::LeaveOut { listed, id: text(&p[0]), name: "x".into(), out: p[1] == true }); } }
            if act["exclude"].is_array() {
                *app.sync.lock().unwrap() = shown(&act["exclude"]);
                h.act(Do::LeaveKinds(read(&act["exclude"])));
            }
            kept(&format!("{league} act {k} {act}"), &app, &h, &s["acted"]);
            all.settings(&|_| true);
        }
    }
    assert!(syncs > 100 && acts > 40 && old > 5, "{syncs} {acts} {old}");
}
/// Its files, its settings and what the window shows are those, soon. Today's
/// app also writes the sync's own words with each listing, and reads none back.
fn kept(what: &str, app: &Fake, h: &Handle<NetWorth>, want: &Value) {
    let mut want = want.clone();
    // Left-out picks from PoE 1's folder are moved at once, not with the next one.
    let docs = want["docs"].as_object_mut().unwrap();
    let old: Vec<_> = docs.iter().filter_map(|(k, v)| Some((k.strip_prefix("net-worth/line-out:")?.to_string(), v.clone()))).collect();
    for (league, picks) in old { docs.entry(format!("net-worth-poe2/line-out:{league}")).or_insert(picks); }
    for (_, d) in want["docs"].as_object_mut().unwrap().iter_mut().filter(|d| d.0.ends_with("-pending")) {
        for l in d["listings"].as_array_mut().unwrap() {
            let l = l.as_object_mut().unwrap();
            for k in ["category", "ask", "indexed", "x", "y", "readAt", "mods"] { l.remove(k); }
            if l.get("corrupted") == Some(&json!(false)) { l.remove("corrupted"); }
        }
    }
    let end = Instant::now() + Duration::from_secs(4);
    loop {
        let s = h.state().unwrap();
        // What came and went with each of PoE 2's syncs is new: today's app keeps it for PoE 1 only.
        let ours = |k: &str| k.starts_with("net-worth-poe2/") && ["-ledger", "-gains", "-baseline", "-baseline-tabs", "-glance"].iter().any(|e| k.ends_with(e));
        let docs: serde_json::Map<String, Value> = app.docs.lock().unwrap().iter().filter(|(k, _)| !ours(k)).map(|(k, v)| (k.clone(), v.clone())).collect();
        let tool = app.settings.lock().unwrap()["widgets"][0].clone();
        let out: std::collections::HashSet<&str> = s.out.listed.iter().map(String::as_str).collect();
        let gone: std::collections::HashSet<&str> = s.out.sale.iter().map(String::as_str).collect();
        let up = woke_net_worth::listed::Totals::of(s.rows.iter().filter(|r| !out.contains(s.listed.listings[r.at].id.as_str())));
        let sold = woke_net_worth::sale::Totals::of(s.sales.list.iter().filter(|x| !gone.contains(x.id.as_str())), &s.rates);
        let two = s.two.as_deref();
        let rates: serde_json::Map<String, Value> = ["divine", "exalted", "chaos", "regal", "annul"].into_iter().filter_map(|t| Some((t.to_string(), json!(s.rates.of.get(t)?)))).collect();
        let sees = json!({
            "chaos": two.map(|t| t.chaos), "unpriced": two.map(|t| t.unpriced), "ignored": two.map(|t| t.ignored), "lines": two.map(|t| t.lines.iter().map(|l| json!([l.key, l.count, l.chaos])).collect::<Vec<_>>()),
            "rows": s.rows.iter().map(|r| json!([s.listed.listings[r.at].id, r.first, r.chaos, r.stale])).collect::<Vec<_>>(),
            "listed": { "count": up.count, "askChaos": up.asks, "worthChaos": up.worth, "stale": up.stale, "staleChaos": up.stale_chaos, "unpriced": up.unpriced },
            "sold": { "chaos": sold.chaos, "count": sold.count, "unpriced": sold.unpriced },
            "rates": rates,
        });
        let points = app.points.lock().unwrap().clone();
        let mut config = json!({});
        for k in ["poe2Prices", "poe2Ignored"] { if !tool[k].is_null() { config[k] = tool[k].clone() } }
        let got = json!({ "docs": docs, "points": points, "config": config, "sees": sees });
        let want = json!({ "docs": want["docs"], "points": want["history"]["points"], "config": want["config"], "sees": want["sees"] });
        // Today's app counts neither an ask far over poe.ninja's price of just that one, nor a price that is another base's: `far_over_poe_ninja` has those rules.
        let far = s.rows.iter().any(|r| { use woke_net_worth::listed::Version::*; match r.version { Any => false, Own => r.versus.is_some_and(|v| v > 2.), Plain | Sockets => true } });
        let (mut got, mut want) = (got, want);
        if far { for v in [&mut got, &mut want] { v["sees"]["listed"]["worthChaos"] = Value::Null } }
        if near(&got, &want) { return }
        if Instant::now() > end { let mut all = vec![]; differ("", &got, &want, &mut all); panic!("{what}\n{}", all.iter().take(12).cloned().collect::<Vec<_>>().join("\n")) }
        std::thread::sleep(Duration::from_millis(3));
    }
}

// ---- what needs no golden: the parts put together ----

const T0: i64 = 1_797_100_000_000;
const HOUR: i64 = 3_600_000;
fn tabs(at: i64, divines: f64, scarabs: f64) -> Value {
    let item = |name: &str, n: f64| json!({ "name": "", "typeLine": name, "baseType": name, "frameType": 5, "icon": "", "stack": n });
    json!({ "league": "L", "account": "me#1", "skipped": 0, "tabs": [{ "id": "a", "name": "Money", "type": "CurrencyStash", "colour": null, "readAt": at, "items": [item("Divine Orb", divines), item("Ambush Scarab", scarabs)] }] })
}
fn book(poe2: bool, league: &str, at: i64) -> Arc<PriceBook> {
    let text = json!([{ "type": "Currency", "url": "", "lines": [{ "name": "Divine Orb", "chaos": 200., "graph": [] }, { "name": "Exalted Orb", "chaos": 10., "graph": [] }] }, { "type": "Scarab", "url": "", "lines": [{ "name": "Ambush Scarab", "chaos": 5., "graph": [] }] }]);
    Arc::new(PriceBook::read(text.to_string(), league, poe2, at as f64).unwrap())
}
fn status(at: i64) -> Value { json!({ "running": false, "progress": null, "league": "L", "account": "me#1", "lastReadAt": at, "waiting": 0, "error": null }) }
fn made(poe2: bool) -> (Arc<Fake>, Features, Handle<NetWorth>) {
    zone();
    let app = Arc::new(Fake::default());
    *app.settings.lock().unwrap() = json!({ "widgets": [{ "wmType": KIND, "wmId": 1 }] });
    (*app.sales.lock().unwrap(), *app.days.lock().unwrap()) = (json!([]), json!({ "dates": [], "rows": {} }));
    app.now.store(T0, SeqCst);
    let (all, h) = begin(&app, if poe2 { Game::Poe2 } else { Game::Poe1 }, "L");
    until("it starts", &h, |s| s.sales.known);
    all.prices(book(poe2, "L", T0));
    (app, all, h)
}
/// Your stash was read, with that in it.
fn stash_read(app: &Fake, all: &Features, at: i64, divines: f64, scarabs: f64) {
    app.now.store(at, SeqCst);
    *app.stash.lock().unwrap() = tabs(at, divines, scarabs);
    all.told("stash-reader", &status(at));
}
/// Waits for a file to be so.
fn file(app: &Fake, at: &str, f: impl Fn(&Value) -> bool) -> Value {
    let end = Instant::now() + Duration::from_secs(8);
    loop {
        let d = app.doc(at);
        if f(&d) { return d }
        assert!(Instant::now() < end, "{at}: {d}");
        std::thread::sleep(Duration::from_millis(2));
    }
}

/// Start, a read in between, and Stop with its last read and your listings.
#[test]
fn a_run_from_start_to_stop() {
    let (app, all, h) = made(false);
    let site = Site::default();
    site.up.lock().unwrap().extend([("old", "me#1", "Divine Orb", 150., T0 - HOUR), ("other", "you#2", "Divine Orb", 1., T0)]);
    asks(&app, &site);
    stash_read(&app, &all, T0, 1., 10.);
    file(&app, "net-worth/L-glance", |g| g["chaos"] == json!(250));
    h.act(Do::Start { name: "Strand".into(), at: None, kit: Some(vec![]), craft: false });
    let run = file(&app, "net-worth/L-runs", |r| !r["live"].is_null());
    assert_eq!((&run["live"]["name"], &run["live"]["startAt"]), (&json!("Strand"), &json!(T0)));
    assert_eq!(app.doc("net-worth/L-pending")["listings"].as_array().unwrap().len(), 1, "yours only");
    // A second Start while one goes on ends the first; so only one is live.
    stash_read(&app, &all, T0 + HOUR, 3., 10.);
    file(&app, "net-worth/L-run-glance", |g| g["profitChaos"] == json!(400));
    // One more listing since, and one more divine in the last read.
    site.up.lock().unwrap().push(("new", "me#1", "Ambush Scarab", 30., T0 + HOUR));
    let end = T0 + 2 * HOUR;
    app.now.store(end, SeqCst);
    *app.stash.lock().unwrap() = tabs(end, 4., 10.);
    *app.read.lock().unwrap() = Some(Ok(status(end).to_string()));
    std::thread::sleep(Duration::from_millis(60));
    h.act(Do::Stop);
    let runs = file(&app, "net-worth/L-runs", |r| r["done"].as_array().is_some_and(|d| d.len() == 1));
    let done = &runs["done"][0];
    assert!(runs["live"].is_null());
    assert_eq!(done["stoppedAt"], json!(end));
    assert_eq!(done["final"]["stashChaos"].as_f64(), Some(600.), "{done}");
    assert_eq!(done["faustus"]["listings"].as_array().unwrap().iter().map(|l| l["id"].clone()).collect::<Vec<_>>(), [json!("new")]);
    file(&app, "net-worth/L-run-glance", Value::is_null);
    let s = until("its summary", &h, |s| s.summary.is_some());
    assert_eq!(s.summary.as_deref(), done["id"].as_str());
    assert_eq!(*app.opened.lock().unwrap(), [json!({ "tab": "runs" })]);
    // Atlas, which counts what each strategy earned, is told that they're written.
    let by = Instant::now() + Duration::from_secs(8);
    while !app.heard.lock().unwrap().contains(&("doc-changed".into(), json!({ "collection": "net-worth", "key": "L-run-board" }))) { assert!(Instant::now() < by, "Atlas wasn't told"); std::thread::sleep(Duration::from_millis(2)) }
    assert!(!app.doc("net-worth/L-run-board").is_null());
    // Its summary, looked at, is what the search says of your last run.
    h.act(Do::Look(s.summary.clone()));
    let last = file(&app, "net-worth/L-run-last", |l| !l.is_null());
    assert_eq!((&last["name"], &last["profitChaos"], &last["stoppedAt"], &last["perMapChaos"]), (&json!("Strand"), &json!(600), &json!(end), &Value::Null), "{last}");
    h.act(Do::Delete(done["id"].as_str().unwrap().into()));
    file(&app, "net-worth/L-run-last", Value::is_null);
}

/// The stash can't be read at the end: it stops on the last read, and says so.
#[test]
fn a_run_stops_without_the_reader() {
    let (app, all, h) = made(false);
    stash_read(&app, &all, T0, 1., 0.);
    file(&app, "net-worth/L-glance", |g| g["chaos"] == json!(200));
    h.act(Do::Start { name: "Strand".into(), at: None, kit: None, craft: false });
    until("it says why", &h, |s| s.note.as_ref().is_some_and(|n| n.text.starts_with("Started without your Faustus listings")));
    app.now.store(T0 + HOUR, SeqCst);
    h.act(Do::Stop);
    let runs = file(&app, "net-worth/L-runs", |r| r["done"].as_array().is_some_and(|d| d.len() == 1));
    assert_eq!(runs["done"][0]["stoppedAt"], json!(T0 + HOUR));
    assert_eq!(runs["done"][0]["final"]["profitChaos"], json!(0));
}

/// Its window says a note only when it was shown as it was told; else the icon does, whatever opens or shuts after.
#[test]
fn who_says_a_note_is_settled_as_its_told() {
    for poe2 in [false, true] {
        let (_app, _all, h) = made(poe2);
        for shown in [false, true, false] {
            h.act(Do::Shown(shown));
            h.act(Do::LeaveOut { listed: false, id: "s".into(), name: "Divine Orb".into(), out: true });
            let n = until("told", &h, |s| s.note.as_ref().is_some_and(|n| n.in_window == shown)).note.clone().unwrap();
            h.act(Do::Shown(!shown));
            h.act(Do::Card(!shown));
            until("still the same one's", &h, |s| s.note.as_ref().is_some_and(|m| (m.n, m.in_window) == (n.n, shown)));
            for _ in 0..2 { h.act(Do::Undo(n.n)) }
            until("taken back", &h, |s| s.note.is_none() && s.out.sale.is_empty());
        }
    }
}

/// Held by another program: nothing goes over a file that wasn't read, and what it had is there after.
#[test]
fn held_files_are_never_written_over() {
    let (app, all, h) = made(false);
    stash_read(&app, &all, T0, 1., 0.);
    file(&app, "net-worth/L-glance", |g| g["chaos"] == json!(200));
    // Long enough for the big ones to be let go of.
    app.now.store(T0 + HOUR, SeqCst);
    h.act(Do::Card(true));
    h.act(Do::Card(false));
    let was = app.files();
    let (_, h) = { drop(h); let (a, h) = { app.locked.store(true, SeqCst); begin(&app, Game::Poe1, "L") }; a.prices(book(false, "L", T0)); (a.told("stash-reader", &status(T0 + HOUR)), h) };
    until("it runs", &h, |s| s.sales.known);
    std::thread::sleep(Duration::from_millis(100));
    assert_eq!(app.files(), was);
    app.locked.store(false, SeqCst);
}

/// "Still cheapest?" and a price you'd ask, and what was left out, with an Undo.
#[test]
fn listings_are_read_checked_and_left_out() {
    let (app, all, h) = made(false);
    let site = Site::default();
    site.up.lock().unwrap().extend([("mine", "me#1", "Ambush Scarab", 9., T0 - HOUR), ("a", "x#2", "Ambush Scarab", 4., T0), ("b", "y#3", "Ambush Scarab", 6., T0)]);
    asks(&app, &site);
    stash_read(&app, &all, T0, 1., 0.);
    h.act(Do::Shown(true));
    h.act(Do::ReadListed);
    let s = until("the listings", &h, |s| s.rows.len() == 1);
    assert_eq!((s.listed.listings[0].id.as_str(), s.at_faustus), ("mine", 9.));
    // The site's own pace: right after a read it asks you to wait a few seconds.
    std::thread::sleep(Duration::from_millis(60));
    h.act(Do::Check("mine".into()));
    until("the answer", &h, |s| s.checking.is_empty() && !s.cheapest.checks.is_empty());
    let kept = file(&app, "net-worth/L-cheapest", |c| !c.is_null());
    assert!(kept.to_string().contains("mine"), "{kept}");
    h.act(Do::LeaveOut { listed: true, id: "mine".into(), name: "Ambush Scarab".into(), out: true });
    let s = until("it's out", &h, |s| s.at_faustus == 0. && s.note.is_some());
    h.act(Do::Undo(s.note.as_ref().unwrap().n));
    until("it's back", &h, |s| s.at_faustus == 9.);
    // The site is down: it says so, and what was read stays.
    site.down.store(true, SeqCst);
    std::thread::sleep(Duration::from_millis(60));
    h.act(Do::ReadListed);
    let s = until("the error", &h, |s| s.listed_error.is_some());
    assert_eq!(s.rows.len(), 1);
}

/// The answer to a read comes after you went to another league: what it says is not that league's.
#[test]
fn a_late_answer_is_not_the_next_leagues() {
    for poe2 in [false, true] {
        let (app, all, h) = made(poe2);
        let site = Site::default();
        site.down.store(true, SeqCst);
        asks(&app, &site);
        stash_read(&app, &all, T0, 1., 0.);
        h.act(Do::Shown(true));
        h.act(Do::ReadListed);
        all.played(woke_feature::Played::new(if poe2 { Game::Poe2 } else { Game::Poe1 }, "M"));
        std::thread::sleep(Duration::from_millis(300));
        assert!(h.state().unwrap().listed_error.is_none(), "{poe2}");
    }
}

/// An Undo after the window went, when the big files were let go of.
#[test]
fn an_undo_is_never_lost() {
    let (app, all, h) = made(false);
    stash_read(&app, &all, T0, 1., 10.);
    file(&app, "net-worth/L-glance", |g| g["chaos"] == json!(250));
    h.act(Do::Shown(true));
    let key = until("the rows", &h, |s| s.worth.is_some()).worth.as_ref().unwrap().lines.iter().find(|l| &*l.name == "Ambush Scarab").unwrap().key.to_string();
    h.act(Do::Ignore { key: key.clone(), name: "Ambush Scarab".into(), on: true });
    let n = until("the note", &h, |s| s.note.is_some()).note.as_ref().unwrap().n;
    file(&app, "net-worth/L-prices", |p| p["ignored"] == json!([key]));
    h.act(Do::Shown(false));
    app.now.store(T0 + HOUR, SeqCst);
    all.settings(&|_| true);
    h.act(Do::NoteOver(n + 1));
    h.act(Do::Undo(n));
    file(&app, "net-worth/L-prices", |p| p["ignored"] == json!([]));
}

/// PoE 2: nothing counts before you picked your tabs, and those left out count nowhere.
#[test]
fn poe2_tabs_are_picked_before_they_count() {
    let (app, all, h) = made(true);
    let item = |id: &str, n: i64, tab: &str, ask: Value| json!({ "id": id, "name": "", "typeLine": "Divine Orb", "baseType": "Divine Orb", "frameType": 5, "category": "currency", "icon": "", "stack": n, "tab": tab, "x": 0, "y": 0, "ask": ask, "indexed": T0 - HOUR, "readAt": T0 });
    let asks = |n: f64| json!({ "amount": n, "currency": "divine" });
    let sync = |at: i64, choice: Value, items: Value| json!({ "league": "L", "readAt": at, "running": false, "phase": null, "progress": null, "waiting": 0, "unseen": 0, "error": null, "excluded": [], "nextSyncAt": null, "resumeAt": null, "readOnce": [], "tabChoice": choice, "items": items });
    let first = sync(T0, Value::Null, json!([item("1", 2, "Money", Value::Null), item("2", 1, "Shop", asks(3.)), item("3", 5, "~b/o 14 divine", asks(14.))]));
    *app.sync.lock().unwrap() = first.clone();
    h.act(Do::Shown(true));
    all.told("poe2-stash", &first);
    let s = until("it asks which", &h, |s| s.needs_pick && s.left.is_some());
    assert_eq!(s.sync.as_ref().unwrap().tabs.iter().map(|t| (&*t.name, t.on, t.new)).collect::<Vec<_>>(), [("Money", true, false), ("Shop", true, false), ("~b/o 14 divine", false, false)]);
    std::thread::sleep(Duration::from_millis(50));
    assert!(s.two.is_none() && app.points.lock().unwrap().is_empty(), "nothing counts yet");
    assert!(app.docs.lock().unwrap().get("net-worth-poe2/L-pending").is_none(), "nor is it up for sale");

    let names = |l: &[&str]| l.iter().map(|n| n.to_string()).collect::<Vec<_>>();
    h.act(Do::CountTabs(woke_net_worth::poe2::Choice { out: names(&["~b/o 14 divine"]), known: names(&["Money", "Shop", "~b/o 14 divine"]) }, None));
    let s = until("three divines", &h, |s| !s.needs_pick && s.two.as_ref().is_some_and(|t| t.chaos == 600.) && s.points.len() == 1);
    assert_eq!((s.listed.listings.len(), &*s.left.as_ref().unwrap()[0].name, s.left.as_ref().unwrap()[0].chaos), (1, "~b/o 14 divine", 1000.));

    // Straight from Listed, with a way back. The dock's number goes with it, before the next sync.
    file(&app, "net-worth-poe2/L-glance", |g| g["chaos"] == json!(600));
    h.act(Do::CountTab { name: "Shop".into(), on: false });
    let n = until("the shop is out", &h, |s| s.note.is_some() && s.two.as_ref().is_some_and(|t| t.chaos == 400.) && s.listed.listings.is_empty()).note.as_ref().unwrap().n;
    file(&app, "net-worth-poe2/L-glance", |g| g["chaos"] == json!(400));
    h.act(Do::Undo(n));
    until("it's back", &h, |s| s.two.as_ref().is_some_and(|t| t.chaos == 600.) && s.listed.listings.len() == 1);
    file(&app, "net-worth-poe2/L-glance", |g| g["chaos"] == json!(600));

    // Later tabs go by their name, and say they're new; another total isn't compared with this one.
    let choice = app.sync.lock().unwrap()["tabChoice"].clone();
    let next = sync(T0 + HOUR, choice, json!([item("1", 2, "Money", Value::Null), item("4", 1, "More", Value::Null), item("5", 9, "~price 1 exalted", asks(1.))]));
    *app.sync.lock().unwrap() = next.clone();
    app.now.store(T0 + HOUR, SeqCst);
    all.told("poe2-stash", &next);
    let s = until("the next one", &h, |s| s.points.len() == 2 && s.two.as_ref().is_some_and(|t| t.chaos == 600.));
    assert_eq!(s.sync.as_ref().unwrap().tabs.iter().map(|t| (&*t.name, t.on, t.new)).collect::<Vec<_>>(), [("Money", true, false), ("More", true, true), ("~price 1 exalted", false, true)]);

    // A third with the same tabs tells a change. Fewer tabs than it had are no loss, also once the window is shut.
    let choice = app.sync.lock().unwrap()["tabChoice"].clone();
    let third = sync(T0 + 2 * HOUR, choice, json!([item("1", 3, "Money", Value::Null), item("4", 1, "More", Value::Null), item("5", 9, "~price 1 exalted", asks(1.))]));
    *app.sync.lock().unwrap() = third.clone();
    app.now.store(T0 + 2 * HOUR, SeqCst);
    all.told("poe2-stash", &third);
    file(&app, "net-worth-poe2/L-glance", |g| g["chaos"] == json!(800) && g["netChaos"] == json!(200));
    h.act(Do::CountTab { name: "More".into(), on: false });
    file(&app, "net-worth-poe2/L-glance", |g| g["chaos"] == json!(600) && g["netChaos"].is_null());
    h.act(Do::Shown(false));
    std::thread::sleep(Duration::from_millis(100));
    file(&app, "net-worth-poe2/L-glance", |g| g["chaos"] == json!(600) && g["netChaos"].is_null());
}

/// PoE 2 keeps what came and went with each sync, as PoE 1 does with each read: also what is gone altogether, and what you bought.
#[test]
fn poe2_syncs_say_what_came_and_went() {
    let (app, all, h) = made(true);
    let item = |id: &str, name: &str, n: i64| json!({ "id": id, "name": "", "typeLine": name, "baseType": name, "frameType": 5, "category": "currency", "icon": "", "stack": n, "tab": "Sell", "x": 0, "y": 0, "ask": null, "indexed": T0 - HOUR, "readAt": T0 });
    let put = |at: i64, items: Value| {
        let v = json!({ "league": "L", "readAt": at, "running": false, "phase": null, "progress": null, "waiting": 0, "unseen": 0, "error": null, "excluded": [], "nextSyncAt": null, "resumeAt": null, "readOnce": [], "items": items });
        *app.sync.lock().unwrap() = v.clone();
        app.now.store(at, SeqCst);
        all.told("poe2-stash", &v);
    };
    h.act(Do::Shown(true));
    put(T0, json!([item("1", "Divine Orb", 25), item("2", "Exalted Orb", 4)]));
    until("the first", &h, |s| s.ledger.points.len() == 1 && s.worth.as_ref().is_some_and(|w| w.chaos == 5040.));
    put(T0 + HOUR, json!([item("1", "Divine Orb", 26)]));
    let s = until("the second", &h, |s| s.ledger.diffs.len() == 1 && s.ledger.points.len() == 2);
    let d = &s.ledger.diffs[0];
    assert_eq!((d.net_chaos, d.added[0].name.as_str(), d.removed[0].name.as_str(), d.removed[0].count), (160., "Divine Orb", "Exalted Orb", 4.));
    assert_eq!((s.ledger.points[1].net_chaos, s.ledger.points[1].top.len()), (Some(160.), 2));
    // 24 divines less with nothing for them is a purchase, and yours to say it isn't.
    put(T0 + 2 * HOUR, json!([item("1", "Divine Orb", 2)]));
    let s = until("the third", &h, |s| s.ledger.diffs.len() == 2 && s.ledger.points.len() == 3);
    assert_eq!((s.ledger.points[2].net_chaos, s.ledger.points[2].gain()), (Some(-4800.), Some(0.)), "{:?}", s.gains.0);
    h.act(Do::Spend { at: T0 + 2 * HOUR, mark: Some("counted"), chaos: None });
    until("it counts", &h, |s| s.ledger.points[2].gain() == Some(-4800.));
    // Other tabs or a sync that was missed: nothing to set it against.
    assert_eq!(file(&app, "net-worth-poe2/L-baseline-tabs", |_| true), json!((T0 + 2 * HOUR).to_string()));
}

/// PoE 2: a run goes from a sync to a sync, and asks nothing about Faustus.
#[test]
fn poe2_runs_go_from_sync_to_sync() {
    let (app, all, h) = made(true);
    let item = |id: &str, name: &str, n: i64| json!({ "id": id, "name": "", "typeLine": name, "baseType": name, "frameType": 5, "category": "currency", "icon": "", "stack": n, "tab": "Sell", "x": 0, "y": 0, "ask": null, "indexed": T0 - HOUR, "readAt": T0 });
    let sync = |at: i64, running: bool, items: Value| json!({ "league": "L", "readAt": at, "running": running, "phase": if running { json!("listing") } else { Value::Null }, "progress": null, "waiting": 0, "unseen": 0, "error": null, "excluded": [], "nextSyncAt": null, "resumeAt": null, "readOnce": [], "items": items });
    let put = |at: i64, items: Value| {
        let v = sync(at, false, items);
        *app.sync.lock().unwrap() = v.clone();
        app.now.store(at, SeqCst);
        all.told("poe2-stash", &v);
    };
    let start = |name: &str| h.act(Do::Start { name: name.into(), at: None, kit: None, craft: false });
    // Sessions keeps PoE 2's maps in files of their own.
    let map = |k: &str, at: i64| json!({ "key": k, "name": "Augury", "enteredAt": at, "leftAt": at + 600_000, "mapMs": 600_000, "areaLevel": 79 });
    app.docs.lock().unwrap().insert("session-story-poe2/recent-maps".into(), json!([map("m1", T0 + 60_000), map("m2", T0 + 20 * 60_000)]));
    app.docs.lock().unwrap().insert("session-story/recent-maps".into(), json!([map("other", T0 + 60_000)]));
    h.act(Do::Shown(true));
    put(T0, json!([item("1", "Divine Orb", 25), item("2", "Exalted Orb", 4)]));
    until("the first", &h, |s| s.points.len() == 1 && s.worth.is_some());
    start("Waystones");
    let s = until("it starts", &h, |s| s.runs.live.is_some());
    assert_eq!((s.runs.live.as_ref().unwrap().start_at, s.runs.live.as_ref().unwrap().faustus.is_some()), (T0, false));
    // Nothing synced since: there is nothing to end on, and the run isn't lost.
    app.now.store(T0 + 60_000, SeqCst);
    h.act(Do::Stop);
    let s = until("it goes on", &h, |s| s.stopping.is_none() && s.note.as_ref().is_some_and(|n| n.text.contains("goes on")));
    assert!(s.runs.live.is_some() && s.runs.done.is_empty());
    put(T0 + HOUR, json!([item("1", "Divine Orb", 26)]));
    let s = until("the number", &h, |s| s.run.as_ref().is_some_and(|r| r.profit_chaos == 160.));
    let tally = &s.runs.live.as_ref().unwrap().tally;
    assert_eq!(tally.values().map(|t| (t.name.as_str(), t.net())).collect::<Vec<_>>(), [("Divine Orb", 1.), ("Exalted Orb", -4.)]);
    // The site can't be asked again yet: it ends with the sync it has.
    app.now.store(T0 + HOUR + 5 * 60_000, SeqCst);
    h.act(Do::Stop);
    let s = until("it stops", &h, |s| s.runs.live.is_none() && s.runs.done.len() == 1);
    let done = &s.runs.done[0];
    let sums = done.done.as_ref().unwrap();
    assert_eq!((done.stopped_at, sums.profit_chaos, sums.maps, sums.per_map_chaos), (Some(T0 + HOUR), 160., 2., Some(80.)));
    let end = Instant::now() + Duration::from_secs(8);
    while app.settings.lock().unwrap()["widgets"][0]["poe2View"] != "runs" { assert!(Instant::now() < end, "{}", app.settings.lock().unwrap()); std::thread::sleep(Duration::from_millis(2)) }
    assert!(app.settings.lock().unwrap()["widgets"][0]["view"].is_null());
    // One under way at Stop is waited for.
    start("Again");
    until("the second", &h, |s| s.runs.live.is_some());
    let last = T0 + 2 * HOUR;
    app.now.store(last - 60_000, SeqCst);
    *app.sync.lock().unwrap() = sync(T0 + HOUR, true, json!([item("1", "Divine Orb", 26)]));
    h.act(Do::Stop);
    until("it waits", &h, |s| s.stopping.is_some() && s.sync.as_ref().is_some_and(|x| x.status.running));
    std::thread::sleep(Duration::from_millis(30));
    assert!(h.state().unwrap().runs.live.is_some());
    put(last, json!([item("1", "Divine Orb", 28)]));
    let s = until("it stops too", &h, |s| s.runs.done.len() == 2);
    assert_eq!((s.runs.done[0].stopped_at, s.runs.done[0].done.as_ref().unwrap().profit_chaos), (Some(last), 400.));
    assert_eq!(file(&app, "net-worth-poe2/L-runs", |r| r["done"].as_array().is_some_and(|d| d.len() == 2))["live"], Value::Null);
    assert!(app.files().as_object().unwrap().is_empty(), "nothing of PoE 1's: {}", app.files());
}
/// What sold after the last sync is still in what that counted; what sold before it is the run's until its currency came in.
#[test]
fn poe2_sales_count_as_of_the_last_sync() {
    use woke_net_worth::{baseline::{Change, Diff}, feature::counted_sales, outside, runs::Run, sale::{Rates, Sale}};
    let sale = |id: &str, at: i64| Sale { id: id.into(), at, stack: 1., price: woke_net_worth::sale::Price { amount: 2., currency: "divine".into(), ..Default::default() }, ..Default::default() };
    let all = [sale("a", 20), sale("b", 40)];
    assert_eq!((counted_sales(&all, true, Some(30)).len(), counted_sales(&all, true, None).len(), counted_sales(&all, false, Some(30)).len()), (1, 0, 2));
    let mut run = Run::new("r".into(), "L", "x", 10);
    let rates = Rates { of: [("divine".to_string(), 200.)].into(), days: vec![] };
    assert_eq!(outside::of(&run, &all[..1], &rates).waiting_chaos, 400.);
    run.take(&Diff { at: 30, added: vec![Change { key: "5||Divine Orb".into(), name: "Divine Orb".into(), count: 2., chaos: 400., ..Default::default() }], ..Default::default() });
    assert_eq!(outside::of(&run, &all[..1], &rates).waiting_chaos, 0.);
}

/// PoE 2: every finished sync is a point, and what has a price is a listing; with no window.
#[test]
fn poe2_syncs_are_kept_with_no_window() {
    let (app, all, h) = made(true);
    let item = |id: &str, name: &str, n: i64, ask: Value| json!({ "id": id, "name": "", "typeLine": name, "baseType": name, "frameType": 5, "category": "currency", "icon": "", "stack": n, "tab": "Sell", "x": 0, "y": 0, "ask": ask, "indexed": T0 - HOUR, "readAt": T0 });
    let sync = |at: i64, items: Value| json!({ "league": "L", "readAt": at, "running": false, "phase": null, "progress": null, "waiting": 0, "unseen": 0, "error": null, "excluded": [], "nextSyncAt": null, "resumeAt": null, "readOnce": [], "items": items });
    all.told("poe2-stash", &sync(T0, json!([item("1", "Divine Orb", 2, Value::Null)])));
    let end = Instant::now() + Duration::from_secs(8);
    while app.points.lock().unwrap().is_empty() { assert!(Instant::now() < end, "no point"); std::thread::sleep(Duration::from_millis(2)) }
    let later = T0 + HOUR;
    app.now.store(later, SeqCst);
    all.told("poe2-stash", &sync(later, json!([item("1", "Divine Orb", 3, Value::Null), item("2", "Exalted Orb", 1, json!({ "amount": 12, "currency": "chaos" }))])));
    while app.points.lock().unwrap().len() < 2 { assert!(Instant::now() < end, "no second point"); std::thread::sleep(Duration::from_millis(2)) }
    let p = app.points.lock().unwrap().clone();
    assert_eq!((p[0]["at"].as_i64(), p[0]["chaos"].as_f64(), p[0]["divine"].as_f64()), (Some(T0), Some(400.), Some(200.)));
    assert_eq!((p[1]["chaos"].as_f64(), p[1]["gain"].as_f64()), (Some(610.), Some(210.)), "{}", p[1]);
    let up = file(&app, "net-worth-poe2/L-pending", |d| d["listings"].as_array().is_some_and(|l| l.len() == 1));
    assert_eq!(up["listings"][0]["id"], json!("2"));
    // The icon's number.
    let g = file(&app, "net-worth-poe2/L-glance", |g| g["at"] == later);
    assert_eq!((g["chaos"].as_f64(), g["netChaos"].as_f64(), g["exalt"].as_f64()), (Some(610.), Some(210.), Some(10.)), "{g}");
    file(&app, "net-worth-poe2/L-pending-glance", |g| g["items"].as_array().is_some_and(|l| l.len() == 1));
    assert!(app.files().as_object().unwrap().is_empty(), "nothing of PoE 1's: {}", app.files());
    // The same sync told again is no other point.
    let last = sync(later, json!([item("1", "Divine Orb", 3, Value::Null)]));
    *app.sync.lock().unwrap() = last.clone();
    all.told("poe2-stash", &last);
    // By now its items are let go: the window asks for them again.
    std::thread::sleep(Duration::from_millis(30));
    h.act(Do::Shown(true));
    until("the points", &h, |s| s.points.len() == 2 && s.two.as_ref().is_some_and(|t| t.lines.len() == 1));
    std::thread::sleep(Duration::from_millis(30));
    assert_eq!(app.points.lock().unwrap().len(), 2);
    // Your own price and what is left out are this league's, in the settings.
    h.act(Do::Price { key: until("rows", &h, |s| s.two.is_some()).two.as_ref().unwrap().lines[0].key.to_string(), chaos: Some(50.) });
    until("your price", &h, |s| s.two.as_ref().is_some_and(|t| t.chaos == 150.));
    assert_eq!(app.settings.lock().unwrap()["widgets"][0]["poe2Prices"]["L"].as_object().unwrap().len(), 1);
}

/// An entry from an older version, in both games: hideout time counted by its old box, and none of the newer keys.
#[test]
fn old_entries_are_read() {
    for poe2 in [false, true] {
        let (app, all, h) = made(poe2);
        *app.settings.lock().unwrap() = json!({ "widgets": [{ "wmType": KIND, "wmId": 1, "rateWithHub": true, "tableUnits": null, "poe2Prices": null, "poe2Ignored": { "Old": ["x"] }, "hiddenSections": null }] });
        all.settings(&|_| true);
        h.act(Do::Shown(true));
        let s = until("it's shown", &h, |s| s.hours.time == RateTime::Hub);
        assert_eq!(s.poe2, poe2);
        h.act(Do::Ignore { key: "k".into(), name: "K".into(), on: true });
        if poe2 { until("saved", &h, |_| app.settings.lock().unwrap()["widgets"][0]["poe2Ignored"] == json!({ "Old": ["x"], "L": ["k"] })); }
        else { file(&app, "net-worth/L-prices", |p| p["ignored"] == json!(["k"])); }
    }
}

/// Which tabs to read: the list opens by itself, and a set can be saved, dropped and brought back.
#[test]
fn tabs_are_picked() {
    let (app, all, h) = made(false);
    let tab = |id: &str, name: &str, kind: &str| json!({ "id": id, "index": 0, "name": name, "type": kind, "colour": null });
    let set = |name: &str, ids: &[&str]| json!({ "name": name, "ids": ids });
    let list = |sets: Value| json!({ "league": "L", "tabs": [tab("a", "Money", "CurrencyStash"), tab("b", "Dump", "QuadStash"), tab("u", "Uniques", "UniqueStash")], "fits": { "reasonable": ["a"], "league": ["a", "b"] }, "choice": null, "sets": sets });
    let says = |op: &str, v: Value| { app.says.lock().unwrap().insert(op.into(), v); };
    let asked = |op: &str| app.asked.lock().unwrap().iter().rev().find(|a| a.0 == op).map(|a| a.1.clone());
    let picker = |s: &State| s.picker.clone().unwrap();
    h.act(Do::Shown(true));
    let mut new = status(0);
    new["lastReadAt"] = Value::Null;
    all.told("stash-reader", &new);
    until("it asks which", &h, |s| s.needs_pick);
    says("stash-tab-list", json!({ "error": "Rate-limited" }));
    h.act(Do::Tabs(PickDo::Open));
    assert_eq!(picker(&until("why not", &h, |s| s.picker.as_ref().is_some_and(|p| !p.loading))).failed, "Rate-limited");
    says("stash-tab-list", list(json!([])));
    h.act(Do::Tabs(PickDo::Open));
    let p = picker(&until("the list", &h, |s| s.picker.as_ref().is_some_and(|p| p.tabs.is_some())));
    assert_eq!((p.picked.clone(), p.count()), (Pick::Template("reasonable".into()), 1));
    h.act(Do::Tabs(PickDo::Tick("b".into(), true)));
    assert_eq!(picker(&until("a tick", &h, |s| picker(s).count() == 2)).picked, Pick::Mine);
    says("stash-tab-set-save", json!({ "sets": [set("Farm", &["a", "b"])], "choice": null }));
    h.act(Do::Tabs(PickDo::Save("  Farm ".into())));
    until("the set", &h, |s| picker(s).picked == Pick::Set("Farm".into()));
    assert_eq!(asked("stash-tab-set-save").unwrap(), json!({ "league": "L", "name": "Farm", "ids": ["a", "b"] }));
    says("stash-tab-set-delete", json!({ "sets": [], "choice": null }));
    h.act(Do::Tabs(PickDo::Drop("Farm".into())));
    let s = until("it's gone", &h, |s| s.note.is_some());
    assert_eq!((s.note.as_ref().unwrap().text.as_str(), picker(&s).picked), ("Farm deleted", Pick::Mine));
    h.act(Do::Undo(s.note.as_ref().unwrap().n));
    until("it's back", &h, |s| picker(s).picked == Pick::Set("Farm".into()));
    assert_eq!(asked("stash-tab-set-save").unwrap()["restoreAt"], json!(0));
    // The league changed under it: nothing was saved.
    says("stash-tab-choice", Value::Null);
    h.act(Do::Tabs(PickDo::Read));
    until("it says so", &h, |s| picker(s).error);
    says("stash-tab-choice", json!({ "template": "custom", "ids": ["a", "b"], "set": "Farm" }));
    *app.read.lock().unwrap() = Some(Ok(new.to_string()));
    h.act(Do::Tabs(PickDo::Read));
    until("it reads", &h, |s| s.picker.is_none() && !s.needs_pick);
    assert_eq!(asked("stash-tab-choice").unwrap(), json!({ "league": "L", "template": "custom", "ids": ["a", "b"], "set": "Farm" }));
}

/// The divine against everyday orbs, from the prices the app saved; and what every tool counts.
#[test]
fn what_prices_did_is_told() {
    let (app, all, h) = made(false);
    let snap = |ts: i64, divine: f64| json!({ "ts": ts, "items": woke_net_worth::basket::ORBS.iter().map(|n| json!({ "type": "Currency", "name": n, "chaos": 5. })).chain([json!({ "type": "Currency", "name": "Divine Orb", "chaos": divine })]).collect::<Vec<_>>() });
    app.says.lock().unwrap().extend([("market-latest".to_string(), json!([snap(T0, 220.)])), ("market-at".to_string(), snap(T0 - 21 * HOUR, 200.))]);
    stash_read(&app, &all, T0, 1., 10.);
    h.act(Do::Shown(true));
    let b = until("the basket", &h, |s| s.basket.is_some()).basket.clone().unwrap();
    assert_eq!((b.span.as_str(), b.items, b.sentence()), ("21h", 12, "Mostly the divine rose, not your items.".into()));
    h.act(Do::Inflation(true));
    h.act(Do::Count(RateTime::All));
    let end = Instant::now() + Duration::from_secs(8);
    while app.settings.lock().unwrap()["woke"] != json!({ "inflation": true, "rateTime": "all" }) { assert!(Instant::now() < end); std::thread::sleep(Duration::from_millis(2)) }
    all.settings(&|_| true);
    until("both", &h, |s| s.inflation && s.loot.is_some() && s.hours.time == RateTime::All);
    h.act(Do::Inflation(false));
    while app.settings.lock().unwrap()["woke"] != json!({ "rateTime": "all" }) { assert!(Instant::now() < end); std::thread::sleep(Duration::from_millis(2)) }
}

// ---- what is owed, late or never comes ----
/// How often it looked at the clock in that time: about four times whenever it wakes.
fn clocks(app: &Fake, ms: u64) -> i64 { let a = app.clocks.load(SeqCst); std::thread::sleep(Duration::from_millis(ms)); app.clocks.load(SeqCst) - a }
#[test]
fn rests_while_a_read_waits_for_prices() {
    zone();
    let app = Arc::new(Fake::default());
    *app.settings.lock().unwrap() = json!({ "widgets": [{ "wmType": KIND, "wmId": 1 }] });
    (*app.sales.lock().unwrap(), *app.days.lock().unwrap()) = (json!([]), json!({ "dates": [], "rows": {} }));
    app.now.store(T0, SeqCst);
    let (all, h) = begin(&app, Game::Poe1, "L");
    until("it starts", &h, |s| s.sales.known);
    std::thread::sleep(Duration::from_millis(100));
    let before = clocks(&app, 1000);
    stash_read(&app, &all, T0 + 30_000, 1., 1.);
    std::thread::sleep(Duration::from_millis(100));
    let early = clocks(&app, 1000);
    app.now.store(T0 + HOUR, SeqCst);
    all.told("stash-reader", &status(T0 + HOUR));
    std::thread::sleep(Duration::from_millis(100));
    let late = clocks(&app, 1000);
    assert!(late < 50, "clock asked in a second: idle {before}, waiting early {early}, waiting after an hour {late}");
}
#[test]
fn rests_while_a_file_is_held() {
    let (app, all, h) = made(false);
    stash_read(&app, &all, T0, 1., 0.);
    file(&app, "net-worth/L-glance", |g| g["chaos"] == json!(200));
    *app.held.lock().unwrap() = "L-gains".into();
    stash_read(&app, &all, T0 + HOUR, 2., 0.);
    file(&app, "net-worth/L-glance", |g| g["chaos"] == json!(400));
    std::thread::sleep(Duration::from_millis(100));
    let n = clocks(&app, 1000);
    drop(h);
    assert!(n < 50);
}
#[test]
fn there_and_back() {
    let (app, all, h) = made(false);
    stash_read(&app, &all, T0, 1., 0.);
    file(&app, "net-worth/L-glance", |g| g["chaos"] == json!(200));
    h.act(Do::Shown(true));
    until("open", &h, |s| s.worth.is_some());
    app.slow.store(150, SeqCst);
    all.played(woke_feature::Played::new(Game::Poe1, "M"));
    std::thread::sleep(Duration::from_millis(30));
    all.played(woke_feature::Played::new(Game::Poe1, "L"));
    all.prices(book(false, "L", T0));
    std::thread::sleep(Duration::from_millis(20));
    all.played(woke_feature::Played::new(Game::Poe1, "M"));
    std::thread::sleep(Duration::from_millis(20));
    all.played(woke_feature::Played::new(Game::Poe1, "L"));
    all.prices(book(false, "L", T0));
    std::thread::sleep(Duration::from_millis(1500));
    app.slow.store(0, SeqCst);
    stash_read(&app, &all, T0 + HOUR, 2., 0.);
    file(&app, "net-worth/L-glance", |g| g["chaos"] == json!(400));
}
#[test]
fn poe2_sync_before_prices() {
    zone();
    let app = Arc::new(Fake::default());
    *app.settings.lock().unwrap() = json!({ "widgets": [{ "wmType": KIND, "wmId": 1 }] });
    *app.sales.lock().unwrap() = json!([]);
    app.now.store(T0, SeqCst);
    let (all, h) = begin(&app, Game::Poe2, "L");
    until("it starts", &h, |s| s.sales.known);
    all.told("poe2-stash", &json!({ "league": "L", "readAt": T0, "running": false, "phase": null, "progress": null, "waiting": 0, "unseen": 0, "error": null, "excluded": [], "nextSyncAt": null, "resumeAt": null, "readOnce": [], "items": [{ "id": "1", "name": "", "typeLine": "Divine Orb", "baseType": "Divine Orb", "frameType": 5, "category": "currency", "icon": "", "stack": 2, "tab": "Sell", "x": 0, "y": 0, "ask": null, "indexed": T0, "readAt": T0 }] }));
    std::thread::sleep(Duration::from_millis(200));
    // Prices may never come: it rests meanwhile, long after its files would go.
    app.now.store(T0 + HOUR, SeqCst);
    h.act(Do::Card(true));
    h.act(Do::Card(false));
    std::thread::sleep(Duration::from_millis(100));
    let n = clocks(&app, 1000);
    assert!(n < 50, "{n}");
    assert!(app.points.lock().unwrap().is_empty());
    all.prices(book(true, "L", T0));
    std::thread::sleep(Duration::from_millis(500));
    assert_eq!(app.points.lock().unwrap().len(), 1, "the sync's point");
}
/// The items go once a sync is counted. A window that opens then says that it reads them again, not that there are none.
#[test]
fn poe2_tabs_are_asked_for_again() {
    let (app, all, h) = made(true);
    let last = json!({ "league": "L", "readAt": T0, "running": false, "phase": null, "progress": null, "waiting": 0, "unseen": 0, "error": null, "excluded": [], "nextSyncAt": null, "resumeAt": null, "readOnce": [], "items": [{ "id": "1", "name": "", "typeLine": "Divine Orb", "baseType": "Divine Orb", "frameType": 5, "category": "currency", "icon": "", "stack": 2, "tab": "Sell", "x": 0, "y": 0 }] });
    all.told("poe2-stash", &last);
    until("its items are let go", &h, |s| s.points.len() == 1 && s.two_waits);
    // The answer is late.
    *app.sync.lock().unwrap() = last.clone();
    app.slow.store(200, SeqCst);
    h.act(Do::Shown(true));
    let t = Instant::now();
    while t.elapsed() < Duration::from_millis(100) {
        let s = h.state().unwrap();
        assert!(s.two.is_none() && s.two_waits, "{:?}", s.two.as_ref().map(|t| t.chaos));
        assert_eq!(s.points.last().map(|p| p.chaos), Some(400.), "what it was worth last");
        std::thread::sleep(Duration::from_millis(5));
    }
    until("they are back", &h, |s| !s.two_waits && s.two.as_ref().is_some_and(|t| t.chaos == 400.));
    h.act(Do::Shown(false));
    // They stay until the next read comes with nothing looking.
    all.told("poe2-stash", &last);
    until("and go again", &h, |s| s.two_waits);
    // It fails: that is said, and it's tried again.
    app.slow.store(0, SeqCst);
    app.fails.store(true, SeqCst);
    h.act(Do::Shown(true));
    until("it says so", &h, |s| s.two.is_none() && s.two_waits && s.two_fails);
    let n = clocks(&app, 500);
    assert!(n < 50, "{n}");
    app.fails.store(false, SeqCst);
    app.now.fetch_add(2000, SeqCst);
    until("it came after all", &h, |s| !s.two_fails && s.two.as_ref().is_some_and(|t| t.chaos == 400.));
}
/// The app ended after a read was counted, before the dock's number was written: it's there after the next start.
#[test]
fn a_cut_count_gets_its_number() {
    let (app, all, _) = made(false);
    stash_read(&app, &all, T0, 1., 0.);
    file(&app, "net-worth/L-glance", |g| g["chaos"] == json!(200));
    let was = app.doc("net-worth/L-glance");
    stash_read(&app, &all, T0 + HOUR, 2., 0.);
    file(&app, "net-worth/L-glance", |g| g["chaos"] == json!(400));
    assert!(all.stop(Duration::from_secs(2)));
    let points = app.doc("net-worth/L-ledger")["points"].as_array().unwrap().len();
    app.docs.lock().unwrap().insert("net-worth/L-glance".into(), was);
    let (all, _h) = begin(&app, Game::Poe1, "L");
    all.prices(book(false, "L", T0 + HOUR));
    all.told("stash-reader", &status(T0 + HOUR));
    let g = file(&app, "net-worth/L-glance", |g| g["chaos"] == json!(400));
    assert_eq!((g["at"].as_i64(), g["netChaos"].as_f64()), (Some(T0 + HOUR), Some(200.)));
    assert_eq!(app.doc("net-worth/L-ledger")["points"].as_array().unwrap().len(), points, "counted once");
}

// ---- PoE 2: opened again ----

fn orb(id: &str, name: &str, n: i64, kind: &str, ask: Value) -> Value { json!({ "id": id, "name": "", "typeLine": name, "baseType": name, "frameType": 5, "category": kind, "icon": "", "stack": n, "tab": "Sell", "x": 0, "y": 0, "ask": ask, "indexed": T0 - HOUR, "readAt": T0 }) }
fn synced(league: &str, at: i64, items: Value) -> Value { json!({ "version": 1, "account": "me#1", "league": league, "readAt": at, "running": false, "phase": null, "progress": null, "waiting": 0, "unseen": 0, "error": null, "excluded": [], "nextSyncAt": null, "resumeAt": null, "readOnce": [], "items": items }) }
/// Shut and opened, all of it answered.
fn again(app: &Fake, h: &Handle<NetWorth>) -> Arc<State> {
    h.act(Do::Shown(false));
    rests(app);
    h.act(Do::Shown(true));
    rests(app);
    h.state().unwrap()
}
fn sum(s: &State) -> Option<f64> { s.two.as_ref().map(|t| t.chaos) }
/// Nothing changed: the window gets the very same items, rows and sales, and makes nothing anew. Anything that did shows.
#[test]
fn poe2_opened_again() {
    let (app, all, h) = made(true);
    let two = json!([orb("1", "Divine Orb", 2, "currency", Value::Null), orb("2", "Exalted Orb", 3, "gem", json!({ "amount": 1, "currency": "divine" }))]);
    *app.sales.lock().unwrap() = json!([{ "id": "s", "at": T0 - HOUR, "typeLine": "Divine Orb", "frameType": 5, "stack": 1, "price": { "amount": 9, "currency": "chaos" } }]);
    let put = |v: Value| *app.sync.lock().unwrap() = v;
    put(synced("L", T0, two.clone()));
    let first = again(&app, &h);
    assert_eq!((sum(&first), first.points.len()), (Some(430.), 1));
    let kept = |a: &State, b: &State| Arc::ptr_eq(a.two.as_ref().unwrap(), b.two.as_ref().unwrap()) && Arc::ptr_eq(&a.sync.as_ref().unwrap().items, &b.sync.as_ref().unwrap().items);
    let same = again(&app, &h);
    assert!(kept(&first, &same) && Arc::ptr_eq(&first.sales.list, &same.sales.list) && Arc::ptr_eq(&first.rates, &same.rates) && Arc::ptr_eq(&first.asks, &same.asks) && Arc::ptr_eq(&first.rows, &same.rows));
    // Only how it stands is new: a sync that failed, and when the next may start.
    let mut failed = synced("L", T0, two.clone());
    (failed["error"], failed["nextSyncAt"]) = (json!({ "kind": "limited", "message": "x", "retryAt": T0 + HOUR }), json!(T0 + HOUR));
    put(failed);
    let s = again(&app, &h);
    let st = &s.sync.as_ref().unwrap().status;
    assert!(kept(&first, &s) && st.error.as_ref().is_some_and(|e| e.kind == "limited") && st.next_sync_at == Some(T0 + HOUR));

    // A new sync with the same in it is a new point, and one with more in it is counted.
    app.now.store(T0 + HOUR, SeqCst);
    put(synced("L", T0 + HOUR, two.clone()));
    let s = again(&app, &h);
    assert_eq!((sum(&s), s.points.len(), s.sync.as_ref().unwrap().status.read_at), (Some(430.), 2, Some(T0 + HOUR)));
    app.now.store(T0 + 2 * HOUR, SeqCst);
    let mut three = two.clone();
    three.as_array_mut().unwrap().push(orb("3", "Divine Orb", 1, "currency", Value::Null));
    put(synced("L", T0 + 2 * HOUR, three.clone()));
    let s = again(&app, &h);
    assert_eq!((sum(&s), s.points.len(), s.sync.as_ref().unwrap().items.len()), (Some(630.), 3, 3));
    // Something else about one of them only: its price.
    three[1]["ask"]["amount"] = json!(2);
    put(synced("L", T0 + 2 * HOUR, three.clone()));
    let s = again(&app, &h);
    assert_eq!((s.sync.as_ref().unwrap().items[1].sale.price.amount, s.listed.listings[0].price.amount), (2., 2.));
    // The same by the news of a sync, with the window open all the while.
    app.now.store(T0 + 3 * HOUR, SeqCst);
    all.told("poe2-stash", &synced("L", T0 + 3 * HOUR, two.clone()));
    rests(&app);
    let s = h.state().unwrap();
    assert_eq!((sum(&s), s.points.len()), (Some(430.), 4));

    // A kind left out, and back.
    let base = synced("L", T0 + 3 * HOUR, two.clone());
    let mut less = base.clone();
    (less["excluded"], less["items"]) = (json!(["gem"]), json!([two[0].clone()]));
    put(less);
    let s = again(&app, &h);
    assert_eq!((sum(&s), s.sync.as_ref().unwrap().status.excluded.len()), (Some(400.), 1));
    put(base.clone());
    let s = again(&app, &h);
    assert_eq!((sum(&s), s.sync.as_ref().unwrap().status.excluded.len()), (Some(430.), 0));

    // Your own price, and poe.ninja's again; left out, and back. Also set elsewhere while it's shut.
    let key = s.two.as_ref().unwrap().lines[0].key.to_string();
    let act = |what: Do| { h.act(what); all.settings(&|_| true); rests(&app); sum(&h.state().unwrap()) };
    assert_eq!(act(Do::Price { key: key.clone(), chaos: Some(50.) }), Some(130.));
    assert_eq!(sum(&again(&app, &h)), Some(130.));
    assert_eq!(act(Do::Price { key: key.clone(), chaos: None }), Some(430.));
    assert_eq!(act(Do::Ignore { key: key.clone(), name: "x".into(), on: true }), Some(30.));
    assert_eq!(again(&app, &h).two.as_ref().unwrap().ignored, 1);
    assert_eq!(act(Do::Ignore { key: key.clone(), name: "x".into(), on: false }), Some(430.));
    h.act(Do::Shown(false));
    app.settings.lock().unwrap()["widgets"][0]["poe2Prices"] = json!({ "L": { key.clone(): 60 } });
    all.settings(&|_| true);
    assert_eq!(sum(&again(&app, &h)), Some(150.));
    app.settings.lock().unwrap()["widgets"][0]["poe2Prices"] = json!({});
    all.settings(&|_| true);

    // Other prices, come while it's shut.
    h.act(Do::Shown(false));
    let text = json!([{ "type": "Currency", "url": "", "lines": [{ "name": "Divine Orb", "chaos": 300., "graph": [] }, { "name": "Exalted Orb", "chaos": 10., "graph": [] }] }]);
    all.prices(Arc::new(PriceBook::read(text.to_string(), "L", true, T0 as f64).unwrap()));
    assert_eq!(sum(&again(&app, &h)), Some(630.));
    all.prices(book(true, "L", T0));

    // Signed out: nothing of that account. In again.
    let mut out = synced("L", T0, json!([]));
    (out["account"], out["readAt"]) = (Value::Null, Value::Null);
    put(out);
    let s = again(&app, &h);
    assert_eq!((sum(&s), s.sync.as_ref().unwrap().items.len()), (Some(0.), 0));
    put(base.clone());
    assert_eq!(sum(&again(&app, &h)), Some(430.));

    // The sync off, and on.
    put(json!({ "off": true }));
    let s = again(&app, &h);
    assert!(s.sync_on == Some(false) && s.sync.is_none() && s.two.is_none());
    put(base.clone());
    let s = again(&app, &h);
    assert_eq!((s.sync_on, sum(&s)), (Some(true), Some(430.)));

    // Another league and back, the other game and back: each its own.
    let other = synced("M", T0, json!([orb("9", "Exalted Orb", 1, "currency", Value::Null)]));
    put(other);
    app.points.lock().unwrap().clear();
    all.played(woke_feature::Played::new(Game::Poe2, "M"));
    all.prices(book(true, "M", T0));
    let s = again(&app, &h);
    assert_eq!((&*s.league, sum(&s)), ("M", Some(10.)));
    put(base.clone());
    all.played(woke_feature::Played::new(Game::Poe2, "L"));
    all.prices(book(true, "L", T0));
    let s = again(&app, &h);
    assert_eq!((&*s.league, sum(&s)), ("L", Some(430.)));
    all.played(woke_feature::Played::new(Game::Poe1, "L"));
    all.prices(book(false, "L", T0));
    assert!(!again(&app, &h).poe2);
    all.played(woke_feature::Played::new(Game::Poe2, "L"));
    all.prices(book(true, "L", T0));
    let s = again(&app, &h);
    assert_eq!((s.poe2, sum(&s)), (true, Some(430.)));
}
/// The window opens as a sync ends: what was read of the one before comes later than the new one, and doesn't take its place.
#[test]
fn poe2_an_older_answer_comes_late() {
    let (app, all, h) = made(true);
    let of = |at: i64, n: i64| synced("L", at, json!([orb("1", "Divine Orb", n, "currency", Value::Null)]));
    *app.sync.lock().unwrap() = of(T0, 1);
    assert_eq!(sum(&again(&app, &h)), Some(200.));
    h.act(Do::Shown(false));
    rests(&app);
    app.slow.store(300, SeqCst);
    h.act(Do::Shown(true));
    let end = Instant::now() + Duration::from_secs(8);
    while app.asking.load(SeqCst) == 0 { assert!(Instant::now() < end, "it asks"); std::thread::sleep(Duration::from_millis(1)) }
    std::thread::sleep(Duration::from_millis(50));
    app.now.store(T0 + HOUR, SeqCst);
    *app.sync.lock().unwrap() = of(T0 + HOUR, 3);
    all.told("poe2-stash", &of(T0 + HOUR, 3));
    until("the new one", &h, |s| sum(s) == Some(600.));
    rests(&app);
    let s = h.state().unwrap();
    assert_eq!((sum(&s), s.sync.as_ref().unwrap().status.read_at), (Some(600.), Some(T0 + HOUR)));
}
/// What an unidentified unique sells for can be looked up by another window at any time.
#[test]
fn poe2_an_unidentified_one_looked_up_later() {
    let (app, _all, h) = made(true);
    let d = data(true);
    let u = d.items("\"namespace\":\"UNIQUE\"", &[]).find(|i| woke_net::prices::variable::is_variable(&i.ref_name, true) && {
        let one = woke_net_worth::item::Item { type_line: i.unique.as_ref().unwrap().base.clone(), frame: 3, icon: i.icon.clone(), ..Default::default() };
        woke_net_worth::item::Uniques::read(&d).by_art(&one) == Some(&*i.ref_name)
    }).expect("one that is told by its picture");
    let mut it = orb("1", &u.unique.as_ref().unwrap().base, 1, "accessory", Value::Null);
    (it["frameType"], it["icon"]) = (json!(3), json!(u.icon));
    *app.sync.lock().unwrap() = synced("L", T0, json!([it]));
    let s = again(&app, &h);
    assert_eq!((sum(&s), s.two.as_ref().unwrap().unpriced), (Some(0.), 1));
    *app.unids.lock().unwrap() = json!({ u.ref_name.to_string(): 77 });
    assert_eq!(sum(&again(&app, &h)), Some(77.));
    assert_eq!(sum(&again(&app, &h)), Some(77.));
}
/// Nothing new but the day, with the window shut or open: today begins again.
#[test]
fn poe2_the_day_turns() {
    let (app, all, h) = made(true);
    let day = woke_clock::day_start(T0);
    let put = |at: i64, n: i64| { app.now.store(at, SeqCst); *app.sync.lock().unwrap() = synced("L", at, json!([orb("1", "Divine Orb", n, "currency", Value::Null)])) };
    for (k, n) in [(1, 1), (2, 3)] { put(day + k * HOUR, n); again(&app, &h); }
    let today = |s: &State| { let a = s.against.clone().expect("today"); (a.day, a.today) };
    assert_eq!(today(&again(&app, &h)), (day, Some(400.)));
    app.now.store(woke_clock::day_start(day + 30 * HOUR) + HOUR, SeqCst);
    let next = woke_clock::day_start(day + 30 * HOUR);
    let s = again(&app, &h);
    assert!(next > day && s.sync.is_some());
    let (at, gain) = today(&s);
    assert_eq!((at, gain.unwrap_or(0.)), (next, 0.));
    // Open all the while: whatever comes next brings it.
    let after = woke_clock::day_start(next + 30 * HOUR);
    app.now.store(after + HOUR, SeqCst);
    all.told("poe2-stash", &app.sync.lock().unwrap().clone());
    rests(&app);
    assert_eq!(today(&h.state().unwrap()).0, after);
}
/// PoE 1's the same: its stash isn't read again, and its rows and sales stay the ones there are.
#[test]
fn poe1_opened_again() {
    let (app, all, h) = made(false);
    *app.sales.lock().unwrap() = json!([{ "id": "s", "at": T0 - HOUR, "typeLine": "Divine Orb", "frameType": 5, "stack": 1, "price": { "amount": 9, "currency": "chaos" } }]);
    stash_read(&app, &all, T0, 2., 3.);
    let a = again(&app, &h);
    let b = again(&app, &h);
    assert_eq!(a.worth.as_ref().unwrap().chaos, 415.);
    let kept = [Arc::ptr_eq(a.worth.as_ref().unwrap(), b.worth.as_ref().unwrap()), Arc::ptr_eq(&a.sales.list, &b.sales.list), Arc::ptr_eq(&a.rates, &b.rates), Arc::ptr_eq(&a.asks, &b.asks), Arc::ptr_eq(&a.rows, &b.rows)];
    assert_eq!(kept, [true; 5], "{:?} {:?}", (&a.worth, &a.rates), (&b.worth, &b.rates));
    h.act(Do::Shown(false));
    stash_read(&app, &all, T0 + HOUR, 3., 3.);
    assert_eq!(again(&app, &h).worth.as_ref().unwrap().chaos, 615.);
    all.prices({ let t = json!([{ "type": "Currency", "url": "", "lines": [{ "name": "Divine Orb", "chaos": 210., "graph": [] }] }]); Arc::new(PriceBook::read(t.to_string(), "L", false, T0 as f64).unwrap()) });
    assert_eq!(again(&app, &h).worth.as_ref().unwrap().chaos, 630.);
}
