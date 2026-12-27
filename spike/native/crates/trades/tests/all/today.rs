//! Against what today's app made of the same lines and clicks (goldens/trades).
use serde_json::{Value, json};
use std::{collections::HashMap, io::Read, sync::LazyLock};
use woke_core::Game;
use woke_trades::{book::*, read::{self, Event}, replies, sales::{self, Sale, Totals}};

static ANSWERS: LazyLock<Vec<Value>> = LazyLock::new(|| {
    let mut text = String::new();
    let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../../goldens/trades/trades.ndjson.gz");
    flate2::read::GzDecoder::new(std::fs::File::open(file).unwrap()).read_to_string(&mut text).unwrap();
    text.lines().map(|l| serde_json::from_str(l).unwrap()).collect()
});
fn game(v: &Value) -> Game { if v["game"] == "poe2" { Game::Poe2 } else { Game::Poe1 } }
fn s(v: &Value) -> &str { v.as_str().unwrap_or_else(|| panic!("no text: {v}")) }
fn reply(v: &Value) -> Reply {
    match s(v) { "busy" => Reply::Busy, "sold" => Reply::Sold, "still" => Reply::Still, "again" => Reply::Again, _ => Reply::Step(serde_json::from_value(v.clone()).unwrap()) }
}
/// 1 and 1.0 are the same number.
fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => x.as_f64() == y.as_f64(),
        (Value::Array(x), Value::Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(x, y)| same(x, y)),
        (Value::Object(x), Value::Object(y)) => x.len() == y.len() && x.iter().all(|(k, v)| y.get(k).is_some_and(|w| same(v, w))),
        _ => a == b,
    }
}
#[track_caller]
fn eq(ours: Value, today: &Value, of: &dyn std::fmt::Display) { assert!(same(&ours, today), "{of}\n ours:  {ours}\n today: {today}") }

fn asked(a: &Option<read::Asked>) -> Value {
    a.as_ref().map_or(Value::Null, |a| json!({ "item": a.item, "qty": a.qty, "price": a.price, "league": a.league, "tab": a.tab, "note": a.note, "bulk": a.bulk }))
}

#[test]
fn reads_whispers_as_today() {
    let mut n = [0, 0];
    for v in ANSWERS.iter().filter(|v| v["kind"] == "body") {
        let (g, body) = (game(v), s(&v["body"]));
        let a = read::asked(body, g);
        eq(asked(&a), &v["asked"], &body);
        n[(g == Game::Poe2) as usize] += a.is_some() as usize;
        let Some(a) = a else { continue };
        let mut book = Book::default();
        let sent = v["dir"] == "buy";
        book.hear(&Event::Whisper { sent, who: "Buyer".into(), body: body.into(), asked: Some(a) }, 0);
        let o = &book.offers[0];
        eq(json!(read::label(&o.item, o.qty, o.bulk)), &v["label"], &body);
        eq(json!(read::price_label(o.price.as_ref(), g)), &v["price"], &body);
        eq(json!(read::picture_names(&o.item)), &v["names"], &body);
        let px = |n: &str| match n { "Divine Orb" => Some(160.), "Exalted Orb" => Some(12.5), "Orb of Nothing" => Some(0.), _ => None };
        eq(json!(sales::chaos(o.price.as_ref(), &px)), &v["chaos"], &body);
        let delta = sales::delta(o, &px);
        eq(json!(delta), &v["delta"], &body);
        eq(json!(delta.map(|d| sales::good(o.dir, d))), &v["good"], &body);
        let own = json!({ "busy": " ", "sold": "{item}{item} $& {who}", "thanks": "" });
        for r in v["said"].as_array().unwrap() {
            eq(json!(replies::text(&Value::Null, o, reply(&r[0]), g)), &r[1], &format!("{body} {r}"));
            eq(json!(replies::text(&own, o, reply(&r[0]), g)), &r[2], &format!("{body} {r}"));
        }
    }
    assert!(n[0] > 50 && n[1] > 50, "{n:?}");
    for v in ANSWERS.iter().filter(|v| v["kind"] == "price") { eq(json!(read::price(s(&v["text"]), game(v))), &v["price"], &v["text"]) }
}

#[test]
fn reads_lines_as_today() {
    for v in ANSWERS.iter().filter(|v| v["kind"] == "line") {
        let mut today = v["event"].clone();
        if let Some(t) = today.as_object_mut() { t.remove("at"); }
        let ours = read::line(s(&v["line"]), game(v)).map_or(Value::Null, |e| match e {
            Event::Whisper { sent, who, body, asked: a } => json!({ "kind": if sent { "whisper-out" } else { "whisper-in" }, "who": who, "body": body, "offer": asked(&a) }),
            Event::Joined(who) => json!({ "kind": "joined", "who": who }),
            Event::Left(who) => json!({ "kind": "left", "who": who }),
            Event::Entered => json!({ "kind": "entered" }),
            Event::Accepted => json!({ "kind": "trade-accepted" }),
            Event::Cancelled => json!({ "kind": "trade-cancelled" }),
            Event::Offline(None) => json!({ "kind": "offline" }),
            Event::Offline(Some(who)) => json!({ "kind": "offline", "who": who }),
            Event::Afk(on) => json!({ "kind": "afk", "on": on }),
        });
        eq(ours, &today, &format!("{} {}", v["game"], v["line"]));
    }
}

#[test]
fn follows_offers_as_today() {
    let mut n = 0;
    for (nth, v) in ANSWERS.iter().filter(|v| v["kind"] == "session").enumerate() {
        let g = game(v);
        let (mut book, mut names, mut sent) = (Book::default(), HashMap::<String, String>::new(), Vec::<Sent>::new());
        for (k, st) in v["steps"].as_array().unwrap().iter().enumerate() {
            let at = st["at"].as_i64().unwrap();
            let before = format!("{:#?}", book.offers);
            let here = format!("{g:?} session {nth} step {k}: {}\nbefore: {before}", { let mut o = st.clone(); o.as_object_mut().unwrap().remove("after"); o });
            let own = |names: &HashMap<String, String>, v: &Value| names.iter().find(|(_, n)| *n == s(v)).map(|(id, _)| id.clone()).unwrap();
            let theirs = |names: &HashMap<String, String>, id: Option<&str>| json!(id.map(|i| names[i].clone()));
            if let Some(line) = st["line"].as_str() {
                let did = read::line(line, g).map(|e| book.hear(&e, at)).unwrap_or_default();
                if let Some(id) = &did.added { let n = format!("o{}", names.len()); names.insert(id.clone(), n); }
                eq(theirs(&names, did.added.as_deref()), &st["added"], &here);
                eq(theirs(&names, did.finished.as_deref()), &st["finished"], &here);
                if let Some(id) = &did.finished { eq(json!(Sale::of(book.get(id).unwrap(), at, Some(1.5), None, false)), &st["record"], &here) }
            } else if !st["send"].is_null() {
                if st["first"] == true { sent.clear() }
                sent.push(book.sent(&own(&names, &st["send"]), reply(&st["say"]), at).unwrap());
            } else if st["lost"] == true { book.take_back(&mut sent); sent.remove(0); }
            else if !st["skip"].is_null() { book.get_mut(&own(&names, &st["skip"])).unwrap().skip(at) }
            else if !st["dismiss"].is_null() { book.get_mut(&own(&names, &st["dismiss"])).unwrap().dismiss(at) }
            else if !st["traded"].is_null() {
                let o = book.get_mut(&own(&names, &st["traded"])).unwrap();
                eq(json!(o.mark_traded(at)), &st["log"], &here);
                eq(json!(Sale::of(o, at, None, Some(160.), true)), &st["record"], &here);
            } else if !st["reopen"].is_null() {
                let mut o: Offer = serde_json::from_value(st["reopen"].clone()).unwrap();
                o.id = own(&names, &st["reopen"]["id"]);
                let now = book.reopen(&o, at);
                eq(theirs(&names, Some(&now)), &st["now"], &here);
            } else { eq(json!(book.prune(at)), &st["prune"], &here) }

            let after = &st["after"];
            let ours: Vec<Value> = book.offers.iter().map(|o| {
                let mut j = json!(o);
                j["id"] = json!(names[&o.id]);
                j["states"] = steps(o.dir).iter().map(|x| match o.state(*x) { StepState::Done => "done", StepState::Missed => "missed", StepState::Now => "now", StepState::Todo => "todo" }).collect();
                j["next"] = json!(o.next());
                j["keep"] = json!(o.for_history());
                j
            }).collect();
            eq(json!(ours), &after["offers"], &here);
            eq(json!(book.queue().iter().map(|o| names[&o.id].clone()).collect::<Vec<_>>()), &after["queue"], &here);
            eq(theirs(&names, book.front().map(|o| o.id.as_str())), &after["front"], &here);
            eq(json!(book.afk), &after["afk"], &here);
            n += 1;
        }
    }
    assert!(n > 1000, "{n}");
}
#[test]
fn adds_up_and_speaks_as_today() {
    for v in ANSWERS.iter() {
        if v["kind"] == "totals" {
            let list: Vec<Sale> = serde_json::from_value(v["trades"].clone()).unwrap();
            let t = Totals::of(&list);
            eq(json!({ "sold": t.sold, "spent": t.spent, "sales": t.sales, "buys": t.buys, "unpriced": t.unpriced }), &v["totals"], &"totals");
        }
        if v["kind"] == "words" {
            // "Wrong price" is newer than that app.
            eq(json!(replies::ALL[..9]), &v["replies"], &"replies");
            for d in [Dir::Sell, Dir::Buy] { for x in steps(d) { eq(json!(replies::name(*x)), &v["steps"][s(&json!(x))], &"steps") } }
        }
    }
}
