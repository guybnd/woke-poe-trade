//! Every case today's TypeScript answered in goldens/net has to come out the
//! same here. goldens/net/run.sh writes the files.

use flate2::read::GzDecoder;
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use woke_core::{Game, GameData, ParsedItem, parse};
use woke_net::prices::book::{PriceBook, Query, Row};
use woke_net::prices::history::{self, ChartRange, Point, Reading};
use woke_net::prices::poe2::{self as poe2_prices, PriceDays};
use woke_net::prices::trust::{self, CardChances, Category};
use woke_net::prices::units::{Rates, display_rounding};
use woke_net::prices::{card, lookup, unid};
use woke_net::table::bulk::{self, Market, Side};
use woke_net::table::columns::{AddedRow, ListedStats, StatRow, added_columns, columns_that_fit, stat_columns_with_places};
use woke_net::table::currency::{self, View};
use woke_net::prices::units::PriceUnit;
use woke_net::prices::worth::Worth;
use woke_net::table::insight;
use woke_net::table::local::{self, Change, Results};
use woke_net::table::{asks, detail, rows, tip};
use woke_net::trade::bulk::{Offer, split_answer, whisper_text};
use woke_net::trade::leagues::{LastLeague, last_league};
use woke_net::trade::listing::{AccountStatus, Grouped, Listing, fold_seller_listings, raw_listings, read_listing, seller_runs};
use woke_net::trade::poe2::{Kind, api_path, for_game, site_path};

const NOW: f64 = 1_797_854_400_000.0;

fn native() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn lines(file: &Path) -> impl Iterator<Item = String> {
    let f = File::open(file).unwrap_or_else(|e| panic!("{}: {e}", file.display()));
    BufReader::new(GzDecoder::new(f)).lines().map(|l| l.expect("golden file"))
}

/// Some forty cases of each function, spread over all that were written down.
fn some(name: &str) -> Vec<Map<String, Value>> {
    let all: Vec<String> = lines(&native().join(format!("goldens/net/net-{name}.ndjson.gz"))).collect();
    // {"f":"tip","i":...
    let of = |line: &str| line.split('"').nth(3).unwrap_or("").to_string();
    let mut there = HashMap::<String, usize>::new();
    all.iter().for_each(|l| *there.entry(of(l)).or_default() += 1);
    let mut seen = HashMap::<String, usize>::new();
    all.iter()
        .filter(|l| {
            let f = of(l);
            let step = there[&f].div_ceil(40);
            let n = seen.entry(f).or_default();
            *n += 1;
            (*n - 1) % step == 0
        })
        .map(|l| serde_json::from_str(l).expect("case"))
        .collect()
}

/// Where two answers part. Null, false and missing are one, as an absent field is there.
fn diff(path: &str, want: &Value, got: &Value, out: &mut Vec<String>) {
    match (want, got) {
        (Value::Object(w), Value::Object(g)) => {
            for (key, want) in w {
                diff(&format!("{path}.{key}"), want, g.get(key).unwrap_or(&Value::Null), out);
            }
            for (key, got) in g.iter().filter(|(k, v)| !w.contains_key(*k) && !v.is_null() && **v != Value::Bool(false)) {
                out.push(format!("{path}.{key}: not wanted, got {}", short(got)));
            }
        }
        (Value::Array(w), Value::Array(g)) => {
            if w.len() != g.len() {
                out.push(format!("{path}: {} entries, want {}", g.len(), w.len()));
            }
            for (i, (want, got)) in w.iter().zip(g).enumerate() {
                diff(&format!("{path}[{i}]"), want, got, out);
            }
        }
        (Value::Number(w), Value::Number(g)) if w.as_f64() == g.as_f64() => {}
        _ if want == got => {}
        _ => out.push(format!("{path}: {}, want {}", short(got), short(want))),
    }
}

fn short(value: &Value) -> String {
    let text = value.to_string();
    if text.chars().count() > 160 { text.chars().take(160).chain("...".chars()).collect() } else { text }
}

fn num(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}
fn text(v: &Value) -> String {
    v.as_str().unwrap_or("").to_string()
}
fn list<T>(v: &Value, read: impl Fn(&Value) -> T) -> Vec<T> {
    v.as_array().into_iter().flatten().map(read).collect()
}
fn yes(v: &Value) -> bool {
    v.as_bool().unwrap_or(false)
}
fn js(v: impl serde::Serialize) -> Value {
    serde_json::to_value(v).expect("json")
}
fn graph(v: &Value) -> Vec<Option<f64>> {
    list(v, Value::as_f64)
}
fn points(v: &Value) -> Vec<Point> {
    list(v, |p| Point { ts: num(&p["ts"]), chaos: num(&p["chaos"]) })
}

fn listing(v: &Value) -> Listing {
    let some = |k: &str| v[k].as_str().map(String::from);
    Listing {
        id: text(&v["id"]),
        item_level: some("itemLevel"),
        stack_size: v["stackSize"].as_f64(),
        corrupted: v["corrupted"].as_bool(),
        twice_corrupted: yes(&v["twiceCorrupted"]),
        indexed_at: some("indexedAt"),
        listed_item: Arc::new(v["listedItem"].clone()),
        price_amount: num(&v["priceAmount"]),
        price_currency: text(&v["priceCurrency"]),
        is_mine: yes(&v["isMine"]),
        has_note: yes(&v["hasNote"]),
        has_fee: yes(&v["hasFee"]),
        account_name: text(&v["accountName"]),
        account_status: status(&v["accountStatus"]),
        ..Listing::default()
    }
}
fn status(v: &Value) -> AccountStatus {
    serde_json::from_value(v.clone()).unwrap_or_default()
}
fn grouped(v: &Value) -> Grouped {
    let listing = listing(v);
    Grouped { member_ids: vec![listing.id.clone()], listed_times: v["listedTimes"].as_u64().unwrap_or(1) as u32, listing }
}
fn offer(v: &Value) -> Offer {
    Offer {
        id: text(&v["id"]),
        exchange_amount: num(&v["exchangeAmount"]),
        item_amount: num(&v["itemAmount"]),
        stock: num(&v["stock"]),
        is_mine: yes(&v["isMine"]),
        account_name: text(&v["accountName"]),
        ign: text(&v["ign"]),
        ..Offer::default()
    }
}
fn rates(v: &Value) -> Rates {
    Rates { divine: v["divine"].as_f64(), exalt: v["exalt"].as_f64(), pick: serde_json::from_value(v["pick"].clone()).expect("pick") }
}
fn category(v: &Value) -> Category {
    match v.as_str() {
        Some("currency") => Category::Currency,
        Some("cards") => Category::Cards,
        Some("gear") => Category::Gear,
        _ => Category::Other,
    }
}
fn side(v: &Value) -> Side {
    *Side::all(true).iter().find(|s| js(s) == *v).expect("side")
}
fn put(id: &mut String, c: &Change) {
    let n = |v: Option<f64>| v.map(|v| v.to_string()).unwrap_or_default();
    if !id.is_empty() {
        id.push('|');
    }
    id.push_str(&format!("{}:{}:{}:{}", c.row, c.disabled, n(c.min), n(c.max)));
}

struct Run {
    game: Game,
    data: GameData,
    items: HashMap<String, ParsedItem>,
    implicits: detail::ImplicitTable,
    cards: CardChances,
    last_good: HashMap<String, Vec<Row>>,
    days: PriceDays,
}

impl Run {
    /// With the items these cases ask about.
    fn new(game: Game, cases: &[Map<String, Value>]) -> Run {
        let public = native().join("../../renderer/public");
        let data = GameData::load(&public, game).expect("game data");
        let name = if game == Game::Poe2 { "poe2" } else { "poe1" };
        let wanted: HashSet<&str> = cases.iter().filter_map(|c| c["i"]["id"].as_str().or(c["i"].as_str())).collect();
        let mut items = HashMap::new();
        for line in lines(&native().join(format!("goldens/parser-{name}.ndjson.gz"))).skip(1) {
            let v: Value = serde_json::from_str(&line).expect("item");
            if wanted.contains(v["id"].as_str().expect("id")) && let Ok(item) = parse(&data, v["text"].as_str().expect("text")) {
                items.insert(text(&v["id"]), item);
            }
        }
        let read = |f: PathBuf| std::fs::read_to_string(&f).unwrap_or_else(|e| panic!("{}: {e}", f.display()));
        Run {
            game,
            data,
            items,
            implicits: detail::ImplicitTable::read(&read(public.join("data/implicit-sources.json"))).expect("implicits"),
            cards: CardChances::read(&read(native().join("../../renderer/src/web/woke/stacked-decks/pl-weights.json"))).expect("cards"),
            last_good: HashMap::new(),
            days: PriceDays::default(),
        }
    }

    fn poe2(&self) -> bool {
        self.game == Game::Poe2
    }

    fn answer(&mut self, f: &str, i: &Value) -> Value {
        let poe2 = self.poe2();
        match f {
            "tip" => self.tip(&i["item"]),
            "fetch" => {
                let raw = raw_listings(i["body"]["result"].clone());
                Value::Array(raw.iter().map(|r| js(read_listing(r, i["account"].as_str().unwrap_or(""), NOW))).collect())
            }
            "group" => {
                let l = list(&i["listings"], listing);
                let out = fold_seller_listings(&l, yes(&i["collapse"]), &|a, b| a.item_level == b.item_level);
                Value::Array(out.iter().map(|g| json!({ "id": g.listing.id, "times": g.listed_times, "ids": g.member_ids, "stack": g.listing.stack_size })).collect())
            }
            "runs" => js(seller_runs(&fold_seller_listings(&list(&i["listings"], listing), yes(&i["collapse"]), &|a, b| a.item_level == b.item_level))),
            "bulk" => js(split_answer(&i["body"], &list(&i["have"], text), i["account"].as_str().unwrap_or(""), NOW)),
            "bulkWhisper" => {
                let mut o = offer(&i["offer"]);
                let w = &i["offer"]["whisper"];
                o.whisper = w.is_object().then(|| woke_net::trade::bulk::Whisper { text: text(&w["text"]), item: text(&w["item"]), pay: text(&w["pay"]) });
                js(whisper_text(&o, num(&i["lots"])))
            }
            "columns" => self.columns(i),
            "added" => {
                let item = &self.items[i["id"].as_str().expect("id")];
                let read = |v: &Value| serde_json::from_value(v.clone()).expect("added");
                let mods: Vec<AddedRow> = list(&i["mods"], read);
                let rows: Vec<StatRow> = list(&i["rows"], |r| serde_json::from_value(r.clone()).expect("row"));
                let cols = added_columns(&self.data, &mods, &rows, Some(item));
                let values = list(&i["listings"], |l| {
                    let stats = ListedStats::read(&self.data, l, item.category.as_ref());
                    cols.iter().map(|c| c.value(l, &stats, poe2)).collect::<Vec<_>>()
                });
                json!({ "columns": cols, "values": values })
            }
            "fit" => js(columns_that_fit(num(&i[0]), num(&i[1]), num(&i[2]), num(&i[3]) as usize)),
            "local" => self.local(i),
            "insight" => insights(i),
            "bulkTable" => bulk_table(i),
            "currency" => {
                let searched = i["searched"].as_str();
                let views = [View::All, View::Chaos, View::Divine, View::Exalted];
                let id = |v: View| v.tag().unwrap_or("all");
                json!({
                    "steps": currency::steps(poe2, searched).iter().map(|v| json!([id(*v), v.label(), v.what()])).collect::<Vec<_>>(),
                    "next": views.map(|v| id(currency::next(v, poe2, searched))),
                    "titles": views.map(|v| currency::title(v, searched, poe2))
                })
            }
            "chaosHides" => js(currency::chaos_may_hide(&list(&i["listings"], listing), i["searched"].as_str(), poe2)),
            "strikes" => js(currency::strikes_ask(i.as_str().unwrap_or(""), poe2)),
            "lookup" => self.lookup(i.as_str().unwrap_or("")),
            "tradeQuery" => json!([Some(false), None].map(|b| unid::trade_query(&self.data, i.as_str().unwrap_or(""), b))),
            "overviews" => self.overviews(i),
            "trust" => self.trust(i),
            "daily" => {
                let rows = list(i, |r| (text(&r["date"]), num(&r["chaos"])));
                js(trust::daily_series(&rows, "2026-12-21", 14, 2))
            }
            "units" => units(i),
            "details" => self.details(i),
            "series" => series(i),
            "detailsUrls" => {
                let paths = history::details_paths("Hardcore Covens", i.as_str().unwrap_or(""), "maven's-orb", poe2);
                js(paths.iter().map(|p| format!("poe.ninja{p}")).collect::<Vec<_>>())
            },
            "lastLeague" => {
                let last = last_league(i["name"].as_str().unwrap_or(""), i["at"].as_f64(), poe2);
                js(last.map(|l| json!({ "league": l.league, "start": l.start, "thisStart": l.this_start })))
            }
            "paths" => {
                let kind = if i["kind"] == "search" { Kind::Search } else { Kind::Exchange };
                let league = i["league"].as_str().unwrap_or("");
                json!([api_path(kind, league, poe2), site_path(kind, league, poe2)])
            }
            "toPoe2" => for_game(&i["body"], true),
            other => panic!("no Rust side for {other}"),
        }
    }

    fn tip(&self, item: &Value) -> Value {
        let prop = |kind: i64| item["properties"].as_array().into_iter().flatten().find(|p| p["type"] == kind).and_then(|p| p["values"][0][0].as_str());
        let d = detail::detail(&self.data, item);
        let mut shown = js(&d);
        if let Some(shown) = shown.as_object_mut() {
            // Two flags here; there, the last lines ready to draw.
            shown.remove("fractured");
            shown.remove("synthesised");
            let line = |on, text, kind| if on { Some(json!({ "text": text, "kind": kind })) } else { None };
            let tail = [line(d.fractured, "Fractured Item", "fractured"), line(d.synthesised, "Synthesised Item", "dim")];
            shown.insert("tail".into(), tail.into_iter().flatten().collect());
        }
        let marks: Vec<Value> = d
            .implicits
            .iter()
            .map(|l| match l.eldritch.as_ref().or(l.corruption.as_ref()) {
                Some(key) if !self.poe2() => json!({ "corruption": self.implicits.is_corruption(key), "mark": self.implicits.eldritch_mark(key) }),
                _ => Value::Null,
            })
            .collect();
        let mut gem = item.clone();
        gem["frameType"] = json!(4);
        json!({
            "tip": tip::tip_item(item),
            "detail": shown,
            "marks": marks,
            "sockets": tip::socket_summary(item),
            "dots": tip::socket_dots(item),
            "runes": tip::rune_slots(item),
            "skills": tip::skill_lines(item),
            "gem": tip::gem_tip(&gem, prop(5), prop(6)).map(|g| {
                let mut g = js(g);
                g["noPrice"] = json!(true);
                g
            })
        })
    }

    fn columns(&self, i: &Value) -> Value {
        let item = &self.items[i["id"].as_str().expect("id")];
        let rows: Vec<StatRow> = list(&i["rows"], |r| serde_json::from_value(r.clone()).expect("row"));
        let places = list(&i["rows"], |r| r["places"].as_u64().map(|n| n as u8));
        let cols = stat_columns_with_places(&rows, &places);
        let values = list(&i["listings"], |l| {
            let stats = ListedStats::read(&self.data, l, item.category.as_ref());
            cols.iter()
                .map(|c| {
                    let v = c.value(l, &stats, self.poe2());
                    json!([v, c.text(v), c.tone(v).map(|t| json!([t.higher, t.strength]))])
                })
                .collect::<Vec<_>>()
        });
        json!({ "columns": cols, "values": values })
    }

    fn local(&self, i: &Value) -> Value {
        let item = &self.items[i["id"].as_str().expect("id")];
        let rows = |v: &Value| -> Vec<StatRow> { list(v, |r| serde_json::from_value(r.clone()).expect("row")) };
        let (searched, live) = (rows(&i["searched"]), rows(&i["live"]));
        let state = local::compare(i["query"].as_str(), &searched, &live, |changes| {
            let mut id = String::new();
            changes.iter().for_each(|c| put(&mut id, c));
            Some(i["asked"].get(&id).unwrap_or_else(|| panic!("asked for {id:?}")).as_str()?.to_string())
        });
        let (kind, checks) = match state {
            Results::Current => ("current", vec![]),
            Results::Narrowed(c) => ("narrowed", c),
            Results::Stale => ("stale", vec![]),
        };
        let fits = list(&i["listings"], |l| local::fits(&checks, l, &ListedStats::read(&self.data, l, item.category.as_ref()), self.poe2()));
        json!({
            "kind": kind,
            "checks": checks.iter().map(|c| json!({ "key": c.column.key, "min": c.min, "max": c.max, "required": c.required })).collect::<Vec<_>>(),
            "fits": fits
        })
    }

    fn lookup(&self, id: &str) -> Value {
        let item = &self.items[id];
        let poe2 = self.poe2();
        let exact = lookup::exact_query(item, poe2);
        let variant = exact.as_ref().and_then(|q| q.variant.as_deref());
        let book = book_with_divine(poe2);
        json!({
            "q": lookup::query_for(item, poe2),
            "exact": exact,
            "fixed": lookup::is_fixed_price(item, poe2),
            "instant": [lookup::is_instant_kind(item, variant, poe2), lookup::is_instant_kind(item, None, poe2)],
            "unid": [lookup::is_unid_unique_jewel(item), lookup::is_unid_variable_unique(item, poe2), lookup::is_poe2_unid_unique(item, poe2)],
            "chaosOrb": book.chaos_orb(item)
        })
    }

    fn overviews(&mut self, i: &Value) -> Value {
        let league = i["league"].as_str().unwrap_or("");
        let answers: Vec<_> = poe2_prices::sources(league, &[]).into_iter().map(|s| { let kind = s.path.rsplit('=').next().unwrap_or(""); let a = i["answers"].get(kind).cloned(); (s, a) }).collect();
        let out = poe2_prices::overviews(league, &answers, &mut self.last_good, &mut self.days, None, num(&i["now"]));
        // The recorded line of today's app is the one ours is judged by; ours to show has only days with a price.
        let mut text = out.unwrap_or_else(|e| e);
        if let Some(body) = text.strip_suffix(",\"recorded\":true}") { text = format!("{body}}}") }
        while let Some(at) = text.find(",\"judged\":[") {
            let end = at + text[at..].find(']').expect("its end") + 1;
            let judged = text[at + 10..end].to_string();
            let from = text[..at].rfind("\"graph\":[").expect("its line") + 8;
            text.replace_range(from..end, &judged);
        }
        json!({ "text": text, "days": self.days })
    }

    fn trust(&self, i: &Value) -> Value {
        let row: Row = serde_json::from_value(i["row"].clone()).expect("row");
        let rates = rates(&i["rates"]);
        let days = num(&i["days"]) as usize;
        let cat = category(&i["category"]);
        let doubt = trust::doubt(&row, days, &graph(&i["history"]), cat, self.poe2());
        let held = trust::held_price(&row, days, cat, self.poe2());
        let over = trust::with_drop_rate(row.chaos, held.clone(), self.cards.chance(i["card"].as_str().unwrap_or("")), i["deck"].as_f64());
        json!({
            "doubt": doubt,
            "text": doubt.as_ref().map(|d| d.text(&rates)),
            "held": held,
            "over": over,
            "overText": over.as_ref().map(|h| h.text(&rates)),
            "step": trust::saved_step(row.chaos, row.graph.get(5).copied().flatten(), row.graph.first().copied().flatten())
        })
    }

    fn details(&self, i: &Value) -> Value {
        let file = native().join("../../testing/fixtures").join(i["file"].as_str().unwrap_or(""));
        let body: Value = serde_json::from_slice(&std::fs::read(file).expect("fixture")).expect("fixture");
        let days = i["days"].as_object().map(|d| d.iter().map(|(k, v)| (k.clone(), num(v))).collect());
        let poe2 = self.poe2();
        let points_ = history::details_points(&body, &Reading { poe2, now: i["how"]["now"].as_f64(), in_divines: yes(&i["how"]["inDivines"]), pair_days: days });
        let l = &i["last"];
        let last = LastLeague { league: text(&l["league"]), start: num(&l["start"]), this_start: num(&l["thisStart"]) };
        let moved = history::align_last_league(&points_, &last, NOW);
        let extend = moved.as_ref().map(|m| history::same_day_extend(&m.points, &points(&i["mine"])));
        json!({ "pair": history::busiest_pair(&body, poe2), "points": points_, "moved": moved, "extend": extend.unwrap_or_default() })
    }
}

/// A book with only a Divine Orb row, for the Chaos Orb's own.
fn book_with_divine(poe2: bool) -> PriceBook {
    let blob = r#"{"overviews":[{"type":"Currency","lines":[{"name":"Divine Orb","chaos":200,"graph":[0,100,null,-50]}]}]}"#;
    PriceBook::read(blob.replace("overviews", if poe2 { "overviews" } else { "currencyOverviews" }), "x", poe2, NOW).expect("book")
}

fn insights(i: &Value) -> Value {
    let rates = rates(&i["rates"]);
    let other = i["other"].as_object().into_iter().flatten().map(|(k, v)| (k.clone(), num(v))).collect();
    let worth = Worth { rates, other };
    let all = list(&i["listings"], grouped);
    let plain: Vec<Listing> = all.iter().map(|g| g.listing.clone()).collect();
    let times: HashMap<&str, u32> = all.iter().map(|g| (g.listing.id.as_str(), g.listed_times)).collect();
    let ins = insight::build(&plain, |l| times[l.id.as_str()], &worth, NOW);
    let stack = |g: &Grouped| g.listing.stack_size.map(|n| n.to_string()).unwrap_or_default();
    let rows = rows::group(&all, NOW, &ins.dropped, stack);
    let lead = |r: &rows::Row| &all[r.members[0]];
    let shown: Vec<Value> = rows
        .iter()
        .map(|r| {
            json!({
                "ids": r.members.iter().map(|m| &all[*m].listing.id).collect::<Vec<_>>(),
                "count": r.count, "sellers": r.sellers, "status": r.status, "band": r.band, "tone": r.tone,
                "ageText": r.age_text, "dropped": r.dropped, "title": r.title(lead(r))
            })
        })
        .collect();
    let mut sorted: Vec<&rows::Row> = rows.iter().collect();
    rows::sort_by_value(&mut sorted, |r| ins.prices.get(&lead(r).listing.id).copied());
    let a = asks::asks(&plain, &ins.dropped, &worth);
    // Today's quotes, without an exalt's rate, count chaos and divines.
    let few = Worth { rates: Rates { exalt: None, ..rates }, other: HashMap::new() };
    json!({
        "insight": ins,
        "rows": shown,
        "sorted": sorted.iter().map(|r| &lead(r).listing.id).collect::<Vec<_>>(),
        "unvalued": insight::one_unvalued_currency(&plain, &worth),
        "units": plain.iter().map(|l| worth.your_unit(l.price_amount, &l.price_currency)).collect::<Vec<_>>(),
        "asks": a,
        "quote": unid::quote(&plain, &few, 3)
    })
}

fn bulk_table(i: &Value) -> Value {
    let offers = list(&i["offers"], offer);
    let ninja = i["ninja"].as_f64();
    let (pay, items) = bulk::ninja_ratio(num(&i["ninja"]), side(&i["side"]));
    let markets = list(&i["sides"], |m| Market { side: side(&m["curr"]), offers: m["offers"].is_array().then(|| list(&m["offers"], offer)), total: m["total"].as_f64() });
    json!({
        "rows": bulk::cheapest_first(&offers, ninja).iter().map(|n| json!([n, bulk::amount(bulk::unit(&offers[*n]))])).collect::<Vec<_>>(),
        "ratio": { "exchangeAmount": pay, "itemAmount": items },
        "cheapest": bulk::cheapest_side(&markets, num(&i["need"]), &rates(&i["rates"]))
    })
}

fn units(i: &Value) -> Value {
    let r = rates(&i["rates"]);
    let chaos = num(&i["chaos"]);
    let own = i["own"].as_str();
    let own_unit = own.map(|o| match o { "divine" => "div", "exalted" => "ex", _ => "c" });
    let spread = i["spread"].is_object().then(|| unid::Spread {
        low: num(&i["spread"]["low"]),
        high: num(&i["spread"]["high"]),
        median: num(&i["spread"]["median"]),
        count: num(&i["spread"]["count"]) as usize,
    });
    json!({
        "price": card::ninja_price(chaos, &r, own == Some("divine")),
        "total": card::ninja_total(chaos, &r),
        "rates": card::ninja_rates(chaos, &r, own_unit),
        "age": card::data_age(&r, i["at"].as_f64(), NOW, yes(&i["loading"])),
        "div": card::div_rate(&r),
        "text": r.price(chaos),
        "round": [display_rounding(chaos, false), display_rounding(chaos, true)],
        "point": history::point_prices(chaos, &r),
        "range": unid::range_text(chaos, num(&i["hi"]), &r),
        "read": spread.map(|s| unid::unid_read(chaos, &s))
    })
}

fn series(i: &Value) -> Value {
    let week = history::ninja_week(num(&i["chaos"]), &graph(&i["graph"]), NOW);
    let today = points(&json!([i["today"]])).into_iter().find(|p| p.chaos.is_finite());
    let range = ChartRange::for_league_age(Some(NOW - num(&i["age"])), NOW);
    let all = [ChartRange::Day, ChartRange::ThreeDays, ChartRange::Week, ChartRange::League, ChartRange::Mine];
    let can: Vec<ChartRange> = list(&i["can"], |c| *all.iter().find(|r| js(r) == *c).expect("range"));
    json!({
        "three": history::last_days(&week, 3.0, NOW),
        "change": history::series_change(&week),
        "league": history::league_series(&points(&i["rows"]), today),
        "range": range,
        "opening": range.opening(&can),
        "week": week
    })
}

fn book(i: &Value, want: &Value, poe2: bool) -> Vec<String> {
    let book = PriceBook::read(text(&i["text"]), i["league"].as_str().unwrap_or(""), poe2, NOW).expect("book");
    let mut out = vec![];
    diff(".divine", &want["divine"], &js(book.divine), &mut out);
    diff(".exalt", &want["exalt"], &js(book.exalt), &mut out);
    for f in want["found"].as_array().into_iter().flatten() {
        let ns = ["ITEM", "UNIQUE", "GEM", "DIVINATION_CARD"].into_iter().find(|n| f["q"]["ns"] == **n).expect("ns");
        let name = f["q"]["name"].as_str().unwrap_or("");
        let at = format!(" {ns} {name} {}", f["q"]["variant"]);
        diff(&format!("{at}.row"), &f["row"], &js(book.find(&Query::new(ns, name, f["q"]["variant"].as_str()))), &mut out);
        let mut by_name = f["byName"].clone();
        if let Some(row) = by_name.as_object_mut() {
            row.retain(|k, _| k != "slug" && k != "url");
        }
        diff(&format!("{at}.byName"), &by_name, &js(book.by_name(ns, name)), &mut out);
        diff(&format!("{at}.all"), &f["all"], &js(book.variants(ns, name).len()), &mut out);
    }
    // Asks in every orb of both games, by the book's own rates.
    let (cases, wanted) = (i["asks"].as_array().expect("asks"), want["asks"].as_array().expect("asks"));
    assert!(cases.len() > 300 && cases.len() == wanted.len());
    for (case, want) in cases.iter().zip(wanted) {
        let all = list(&case["listings"], grouped);
        let plain: Vec<Listing> = all.iter().map(|g| g.listing.clone()).collect();
        let times: HashMap<&str, u32> = all.iter().map(|g| (g.listing.id.as_str(), g.listed_times)).collect();
        let pick = if poe2 { PriceUnit::Exalt } else { PriceUnit::Chaos };
        let worth = Worth::of_listings(&book, pick, case["league"].as_str().unwrap_or(""));
        let ins = insight::build(&plain, |l| times[l.id.as_str()], &worth, NOW);
        let played = Worth::from_book(&book, pick, &book.league);
        let got = json!({
            "asks": asks::asks(&plain, &ins.dropped, &worth),
            "insight": ins,
            "units": if case["league"] == book.league.as_str() { js(plain.iter().map(|l| worth.your_unit(l.price_amount, &l.price_currency)).collect::<Vec<_>>()) } else { Value::Null },
            "quotes": ([1, 3].map(|min| unid::quote(&plain, &played, min))),
        });
        diff(&format!(" asks {}", plain.iter().map(|l| format!("{} {}", l.price_amount, l.price_currency)).collect::<Vec<_>>().join(", ")), want, &got, &mut out);
    }
    out
}

fn compare(game: Game, name: &str) {
    let cases = some(name);
    let mut run = Run::new(game, &cases);
    let poe2 = game == Game::Poe2;
    // Cases, those that differ, and the first places they part, by function.
    let mut tally: BTreeMap<String, (usize, usize, BTreeMap<String, usize>)> = BTreeMap::new();
    let mut wrong = vec![];
    for case in &cases {
        let f = text(&case["f"]);
        let mut parts = vec![];
        let mut want = case.get("o").cloned().unwrap_or_default();
        // Said with a key cap since 2.0.9, on its own line.
        for t in want.get_mut("titles").and_then(Value::as_array_mut).into_iter().flatten().filter(|_| f == "currency") {
            let (now, rest) = t.as_str().and_then(|t| t.split_once(" Click to change: ")).expect("a title");
            let (all, filters) = rest.split_once(". ").expect("what it filters");
            *t = format!("{now} {filters}\n[[Click]] {all}").into();
        }
        // Your own "12% reduced" is -12 beside the listings' -12; today's app said 12.
        for (i, m) in case["i"]["mods"].as_array().into_iter().flatten().filter(|m| m["disabled"] != true && m["notGroup"] != true).enumerate().filter(|_| f == "added") {
            let own = case["i"]["rows"].as_array().into_iter().flatten().any(|r| r["statRef"] == m["statRef"] && r["roll"]["isNegated"] == true);
            let below = want["values"].as_array().into_iter().flatten().any(|v| v[i].as_f64().is_some_and(|v| v < 0.));
            if own && below && let Some(n) = want["columns"][i]["yours"].as_f64() { want["columns"][i]["yours"] = (-n).into() }
        }
        if f == "book" {
            parts = book(&case["i"], &want, poe2);
        } else {
            let mut got = run.answer(&f, &case["i"]);
            if f == "fetch" {
                // Marked on a listing since 2.0.9, which today's app didn't.
                for l in got.as_array_mut().into_iter().flatten().filter_map(Value::as_object_mut) { l.remove("fractured"); }
            }
            diff("", &want, &got, &mut parts);
        }
        let t = tally.entry(f.clone()).or_default();
        t.0 += 1;
        if let Some(first) = parts.first() {
            t.1 += 1;
            let place: String = first.split(": ").next().unwrap_or("").chars().filter(|c| !c.is_ascii_digit()).collect();
            let seen = t.2.entry(place).or_default();
            *seen += 1;
            if *seen <= 2 {
                wrong.push(format!("{f} {}\n    {}", short(&case["i"]), parts[..parts.len().min(5)].join("\n    ")));
            }
        }
    }
    let (all, bad) = tally.values().fold((0, 0), |s, t| (s.0 + t.0, s.1 + t.1));
    println!("{name}: {}/{all} cases the same", all - bad);
    for (f, (n, bad, places)) in &tally {
        println!("  {f}: {}/{n}{}", n - bad, if *bad > 0 { format!(" {places:?}") } else { String::new() });
    }
    assert!(all > 0, "no goldens");
    assert!(bad == 0, "{name}: {bad} of {all} differ\n{}", wrong.join("\n"));
}

#[test]
fn poe1_as_today() {
    compare(Game::Poe1, "poe1");
}

#[test]
fn poe2_as_today() {
    compare(Game::Poe2, "poe2");
}
