//! A few calls to the real sites, signed out, to see that the client works:
//! `cargo run -p woke-net --example live`. Prints counts and times, no seller.
//! Never more than ten requests to a site, those to the trade site five
//! seconds apart, and none after a refusal.

use serde_json::{Value, json};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use woke_net::client::{Search, SystemClock, user_agent};
use woke_net::http::{Request, Response, Transport, WinHttp};
use woke_net::prices::book::{PriceBook, Query, details_id, poe1_path};
use woke_net::prices::history::{Reading, details_paths, details_points};
use woke_net::prices::{poe2 as poe2_prices, units::PriceUnit};
use woke_net::trade::bulk::BulkQuery;
use woke_net::trade::leagues::{Leagues, Saved};
use woke_net::{Client, ClientOptions};

const MOST: usize = 10;
const GAP: Duration = Duration::from_secs(6);

#[derive(Default)]
struct Sent {
    trade: usize,
    ninja: usize,
    last_trade: Option<Instant>,
    refused: bool,
}

struct Careful {
    http: WinHttp,
    sent: Mutex<Sent>,
}

impl Transport for Careful {
    fn send(&self, req: &Request) -> Result<Response, String> {
        let mut s = self.sent.lock().map_err(|e| e.to_string())?;
        if s.refused {
            return Err("a site refused the client: nothing more is sent".into());
        }
        let trade = req.host.ends_with("pathofexile.com");
        let count = if trade { &mut s.trade } else { &mut s.ninja };
        *count += 1;
        if *count > MOST {
            return Err("ten requests already".into());
        }
        if trade {
            if let Some(at) = s.last_trade {
                std::thread::sleep(GAP.saturating_sub(at.elapsed()));
            }
            s.last_trade = Some(Instant::now());
        }
        let at = Instant::now();
        let answer = self.http.send(req)?;
        let path: String = req.path.split('?').next().unwrap_or("").split("/fetch/").next().unwrap_or("").chars().take(90).collect();
        println!("{} {}{path}: {} in {} ms, {} bytes", if req.body.is_some() { "POST" } else { "GET" }, req.host, answer.status, at.elapsed().as_millis(), answer.body.len());
        for (k, v) in answer.headers.iter().filter(|(k, _)| k.starts_with("x-rate-limit") || *k == "retry-after" || *k == "server") {
            println!("    {k}: {v}");
        }
        if matches!(answer.status, 401 | 403 | 429) {
            s.refused = true;
            println!("    {}", String::from_utf8_lossy(&answer.body).chars().take(300).collect::<String>());
        }
        Ok(answer)
    }
}

fn main() -> Result<(), String> {
    let site = Arc::new(Careful { http: WinHttp::new(&user_agent())?, sent: Mutex::default() });
    struct Shared(Arc<Careful>);
    impl Transport for Shared {
        fn send(&self, req: &Request) -> Result<Response, String> {
            self.0.send(req)
        }
    }
    for poe2 in [false, true] {
        let options = ClientOptions { poe2, ..Default::default() };
        let client = Client::with(options, Box::new(Shared(site.clone())), Box::new(SystemClock::default()));
        println!("--- PoE {}", if poe2 { 2 } else { 1 });
        let mut leagues = Leagues::new(poe2, Saved::default());
        leagues.loaded(client.leagues().wait(), client.now(), 0.0);
        let league = leagues.selected().ok_or_else(|| leagues.error.clone().unwrap_or("no league".into()))?.to_string();
        println!("leagues: {:?}, picked {league:?}, opened {:?}", leagues.list.iter().map(|l| &l.id).collect::<Vec<_>>(), leagues.started_at());
        if let Err(e) = trade(&client, &league, poe2) {
            println!("trade: {e}");
        }
        if let Err(e) = ninja(&site, &league, poe2) {
            println!("poe.ninja: {e}");
        }
    }
    Ok(())
}

fn trade(client: &Client, league: &str, poe2: bool) -> Result<(), String> {
    let name = if poe2 { "Ventor's Gamble" } else { "Goldrim" };
    let body = json!({ "query": { "status": { "option": "securable" }, "name": name, "stats": [{ "type": "and", "filters": [] }], "filters": {} }, "sort": { "price": "asc" } });
    let found = client.search(Search { body, league: league.into(), ..Default::default() }).wait()?;
    println!("{name}: {} found, {} ids", found.total, found.result.len());
    let ids: Vec<String> = found.result.iter().take(10).cloned().collect();
    if !ids.is_empty() {
        let list = client.fetch(found.id.clone(), ids, false).wait()?;
        let asks: Vec<String> = list.iter().map(|l| format!("{} {} ({})", l.price_amount, l.price_currency, l.relative_date)).collect();
        println!("{} listings: {asks:?}", list.len());
    }
    if !poe2 {
        let q = BulkQuery { want: "divine".into(), have: vec!["chaos".into()], league: league.into(), ..Default::default() };
        let got = client.bulk(q, false).wait()?;
        println!("bulk divine for chaos: {:?}", got.iter().flatten().map(|b| (b.total, b.listed.len())).collect::<Vec<_>>());
    }
    println!("next search could go out in {} ms", client.search_wait().round());
    Ok(())
}

fn ninja(site: &Careful, league: &str, poe2: bool) -> Result<(), String> {
    let get = |path: String| -> Result<Response, String> {
        let a = site.send(&Request::get("poe.ninja", path))?;
        if a.ok() { Ok(a) } else { Err(format!("HTTP {}", a.status)) }
    };
    let now = 0.0;
    let text = if poe2 {
        // Two categories of thirty-odd are enough to see the shape.
        let mut answers = vec![];
        for s in poe2_prices::sources(league, &[]).into_iter().filter(|s| s.kind == "Currency" || s.kind == "UniqueWeapon") {
            let a = get(s.path.clone())?.json::<Value>()?;
            answers.push((s, Some(a)));
        }
        let at = Instant::now();
        let text = poe2_prices::overviews(league, &answers, &mut Default::default(), &mut Default::default(), None, now)?;
        println!("read two categories in {:.2} ms", at.elapsed().as_secs_f64() * 1000.0);
        text
    } else {
        String::from_utf8(get(poe1_path(league))?.body).map_err(|e| e.to_string())?
    };
    let size = text.len();
    let at = Instant::now();
    let book = PriceBook::read(text, league, poe2, now)?;
    let read = at.elapsed().as_secs_f64() * 1000.0;
    let rows: Vec<_> = book.blocks.iter().map(|b| (b.ns, book.rows(b))).collect();
    let all = at.elapsed().as_secs_f64() * 1000.0 - read;
    println!("{size} bytes, {} blocks, {} rows: opened in {read:.2} ms, every row read in {all:.1} ms", book.blocks.len(), rows.iter().map(|r| r.1.len()).sum::<usize>());
    // Every row looked up by name, as an item's card does.
    let queries: Vec<Query> = rows.iter().flat_map(|(ns, r)| r.iter().map(|r| Query::new(ns, &r.name, r.variant.as_deref()))).collect();
    let at = Instant::now();
    let found = queries.iter().filter(|q| book.find(q).is_some()).count();
    println!("{found}/{} found again, {:.3} ms each", queries.len(), at.elapsed().as_secs_f64() * 1000.0 / queries.len().max(1) as f64);
    println!("divine {:?}, exalt {:?}", book.divine, book.exalt);
    let Some(d) = book.find(&Query::item("Divine Orb")) else { return Ok(()) };
    println!("Divine Orb {} at {}", book.rates(PriceUnit::Chaos).price(d.row.chaos), d.url);
    if let Some(path) = details_paths(league, "Currency", &details_id("Divine Orb", None), poe2).into_iter().next() {
        let body: Value = get(path)?.json()?;
        println!("its history: {} days", details_points(&body, &Reading { poe2, now: None, in_divines: false, pair_days: None }).len());
    }
    Ok(())
}
