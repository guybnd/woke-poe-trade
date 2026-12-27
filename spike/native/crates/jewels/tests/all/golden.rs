//! The questions of goldens/jewels asked of this crate, against today's answers. When a sum
//! differs: make the goldens again with WOKE_JEWELS_FULL=<folder> and run this with it set,
//! and it says where.
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicU32;
use std::time::Instant;
use woke_core::{Game, GameData};
use woke_jewels::megalo::{self, Edits, Find, Found, Read, num};
use woke_jewels::timeless::{engine::*, find::*, query as seeds};
use woke_jewels::{forbidden, pale, rare, tags};

fn sum(text: &str) -> String {
    let (mut a, mut b) = (0x811c9dc5u32, 0x01234567u32);
    for c in text.bytes() { a = (a ^ c as u32).wrapping_mul(0x01000193); b = (b ^ c as u32).wrapping_mul(0x01000193) }
    format!("{a:x}.{b:x}")
}
fn text(v: &Value) -> &str { v.as_str().unwrap() }
fn list(v: &Value) -> &[Value] { v.as_array().unwrap() }
fn texts(v: &Value) -> Vec<String> { list(v).iter().map(|t| text(t).to_string()).collect() }
fn int(v: &Value) -> u32 { v.as_u64().unwrap() as u32 }
fn ints(v: &Value) -> Vec<u32> { list(v).iter().map(int).collect() }
fn yes(v: &Value) -> bool { v.as_bool().unwrap() }
fn or_null(v: Option<f64>) -> Value { v.map_or(Value::Null, num) }

struct Check { full: Vec<String>, at: usize, bad: Vec<String> }
impl Check {
    fn same(&mut self, what: &str, asked: &Value, want: &Value, got: Value) {
        if *want != got { let cut = |v: &Value| v.to_string().chars().take(700).collect::<String>(); self.bad.push(format!("{what} {}\n  want {}\n  got  {}", cut(asked), cut(want), cut(&got))) }
    }
    fn long(&mut self, what: &str, asked: &Value, want: &Value, got: Value) {
        let got = got.to_string();
        let full = self.full.get(self.at);
        self.at += 1;
        if sum(&got) == text(want) { return }
        let from = full.map_or(0, |f| f.bytes().zip(got.bytes()).position(|(a, b)| a != b).unwrap_or(f.len().min(got.len())).saturating_sub(150));
        let cut = |t: &str| String::from_utf8_lossy(&t.as_bytes()[from.min(t.len())..(from + 400).min(t.len())]).into_owned();
        self.bad.push(format!("{what} {}\n  want {}\n  got  {}", asked.to_string().chars().take(100).collect::<String>(), full.map_or("?".into(), |f| cut(f)), cut(&got)))
    }
}
struct World { public: PathBuf, data: GameData, tree: Value, read: Read }
impl World {
    fn bytes(&self, file: &str) -> Vec<u8> { std::fs::read(self.public.join("data").join(file)).unwrap() }
    fn new(poe2: bool) -> World {
        let public = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../renderer/public");
        let data = GameData::load(&public, if poe2 { Game::Poe2 } else { Game::Poe1 }).unwrap();
        let tree: Value = serde_json::from_slice(&std::fs::read(public.join(if poe2 { "data/poe2/passive-tree.json" } else { "data/tree/passive-tree.json" })).unwrap()).unwrap();
        let of: Vec<(u64, String, Vec<String>)> = if poe2 {
            list(&tree["nodes"]).iter().filter(|n| n["kind"] == "notable" && n["asc"].as_str().unwrap_or("").is_empty() && n["anointOnly"] != true).map(|n| (n["id"].as_u64().unwrap(), text(&n["name"]).into(), texts(&n["stats"]))).collect()
        } else { tree["clusters"]["named"].as_object().unwrap().iter().filter(|(_, n)| n["key"].as_i64().unwrap_or(0) == 0).map(|(k, n)| (0, k.clone(), texts(&n["stats"]))).collect() };
        let pool = if poe2 { megalo::pool2(of.iter().map(|n| (n.0, &*n.1, &*n.2)), &data) } else { megalo::pool1(of.iter().map(|n| (&*n.1, &*n.2)), &data) };
        World { public, data, tree, read: Read::new(pool, tags::of(poe2)) }
    }
}
fn rule_of(v: &Value) -> (bool, usize, Option<f64>, Option<f64>) { (v["mode"] == "weight", v["need"].as_u64().unwrap() as usize, v["minWeight"].as_f64(), v["maxDiv"].as_f64()) }

fn run(name: &str, poe2: bool) {
    let w = World::new(poe2);
    let here = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../goldens/jewels").join(format!("{name}.ndjson.gz"));
    let full = std::env::var_os("WOKE_JEWELS_FULL").map(|d| std::fs::read_to_string(Path::new(&d).join(format!("{name}.txt"))).unwrap().lines().map(Into::into).collect()).unwrap_or_default();
    let mut c = Check { full, at: 0, bad: vec![] };
    let t = tags::of(poe2);
    let id = |s: &str| t.get(s).unwrap().id;
    let mods = rare::read(&w.bytes(rare::file(poe2)), poe2.then(|| w.bytes("poe2/emotions.json")).as_deref(), poe2).unwrap();
    let jewels = poe2.then(|| rare::jewel_stats(&w.bytes("poe2/explicit-pools.json")).unwrap());
    let mod_stat = |m: &rare::Mod| rare::stat(&w.data, &m.text, m.from, jewels.as_ref());
    // PoE 1's own.
    let nodes: HashMap<u64, (Vec<String>, Option<String>)> = if poe2 { HashMap::new() } else { list(&w.tree["nodes"]).iter().map(|n| (n[0].as_u64().unwrap(), (texts(&n[5]), n[11].as_str().filter(|a| !a.is_empty()).map(Into::into)))).collect() };
    let pairs = forbidden::notables(&w.data, |id| nodes.get(&id).map(|n| (&*n.0, n.1.as_deref())));
    let seer = (!poe2).then(|| Timeless::read(&w.bytes("tree/timeless.json")).unwrap());
    let mut starts: Vec<(u32, HashSet<u32>)> = vec![];
    if !poe2 {
        let all = list(&w.tree["nodes"]);
        starts = all.iter().filter(|n| n[3] == "start").map(|n| (int(&n[0]), ints(&n[6]).into_iter().collect())).collect();
        for n in all { for to in ints(&n[6]) { if let Some(s) = starts.iter_mut().find(|s| s.0 == to) { s.1.insert(int(&n[0])); } } }
    }
    let list2 = if poe2 { pale::read(&w.bytes("poe2/affinities.json")).unwrap() } else { vec![] };
    let (mut now, mut then) = (0., 0.);
    let mut n = 0;
    for line in BufReader::new(flate2::read::GzDecoder::new(std::fs::File::open(here).unwrap())).lines() {
        let line: Value = serde_json::from_str(&line.unwrap()).unwrap();
        let (what, a, want) = (text(&line[0]), &line[1], &line[2]);
        n += 1;
        match what {
            "pool" => c.same(what, a, want, json!([w.read.pool.unknown, w.read.pool.list.iter().map(|n| json!([n.name, n.stats])).collect::<Vec<_>>()])),
            "tags" => c.same(what, a, want, json!(w.read.score(&[]).iter().map(|r| &r.tags).collect::<Vec<_>>())),
            "score" => {
                let ids = |v: &Value| texts(v).iter().map(|s| id(s)).collect::<Vec<_>>();
                let by = megalo::weights(&Found { found: ids(&a[0]), main: ids(&a[1]) }, &Edits { add: texts(&a[2]["add"]), drop: texts(&a[2]["drop"]) }, t);
                let rows = w.read.score(&by);
                let say = |r: &megalo::Scored| json!([w.read.of(r).name, r.matched, r.weak, num(r.weight)]);
                let on = megalo::default_on(&rows);
                let mut sorted: Vec<Value> = by.iter().map(|(i, n)| json!([i, num(*n)])).collect();
                sorted.sort_by(|a, b| text(&a[0]).cmp(text(&b[0])));
                let ticked = || rows.iter().filter(|r| on.contains(&r.at));
                c.same(what, a, want, json!([sorted, sum(&json!(rows.iter().map(say).collect::<Vec<_>>()).to_string()), rows.iter().take(5).map(say).collect::<Vec<_>>(), ticked().map(|r| &w.read.of(r).name).collect::<Vec<_>>(), num(megalo::suggested(ticked().map(|r| r.weight)))]));
            }
            "megalo" => {
                let finds: Vec<(&Find, f64, bool)> = list(&a[0]).iter().map(|p| (&w.read.pool.list.iter().find(|n| n.name == text(&p[0])).unwrap().find, p[1].as_f64().unwrap(), yes(&p[2]))).collect();
                let picks: Vec<megalo::Pick> = finds.iter().map(|p| megalo::Pick { find: p.0, weight: p.1, must: p.2 }).collect();
                let (weighted, need, least, max_div) = rule_of(&a[1]);
                c.same(what, a, want, megalo::query(&picks, &megalo::Rule { weighted, need, least: least.unwrap(), max_div }, poe2));
            }
            "build" => { let s = megalo::Source { main: texts(&a["mainGems"]), gems: texts(&a["gems"]), stats: a["stats"].as_object().unwrap().iter().map(|(k, v)| (k.clone(), v.as_f64().unwrap())).collect() }; let f = megalo::build_tags(&s); c.same(what, a, want, json!({ "found": f.found, "main": f.main })) }
            "rare" => c.same(what, a, want, json!(mods[usize::from(yes(a))].iter().map(|m| {
                let stat = mod_stat(m).map(|(id, flip)| json!({ "id": id, "flip": flip }));
                json!([m.key, if m.prefix { "prefix" } else { "suffix" }, m.text, or_null(m.span.map(|s| s.0)), or_null(m.span.map(|s| s.1)), m.tags, (0..8).filter(|i| m.is_on(*i)).collect::<Vec<_>>(), match m.from { rare::From::Roll => "roll", rare::From::Desecrated => "desecrated", rare::From::Instilled => "instilled" }, m.emotions, stat])
            }).collect::<Vec<_>>())),
            "rare-without-emotions" => c.same(what, a, want, json!(rare::read(&w.bytes(rare::file(poe2)), None, poe2).unwrap()[0].iter().map(|m| &m.key).collect::<Vec<_>>())),
            "rare-search" => {
                let (alt, k) = (yes(&a[0]), rare::kinds(poe2, yes(&a[0])));
                let on: Vec<(rare::Ticked, Option<f64>)> = list(&a[1]).iter().map(|p| (rare::Ticked { m: &mods[usize::from(alt)][int(&p[0]) as usize], weight: p[2].as_f64().unwrap(), must: yes(&p[3]) }, p[1].as_f64())).collect();
                let picks: Vec<rare::Pick> = on.iter().filter_map(|(t, min)| mod_stat(t.m).map(|(stat, flip)| rare::Pick { stat, flip, min: *min, weight: t.weight, must: t.must })).collect();
                let ticked: Vec<rare::Ticked> = on.iter().map(|t| t.0).collect();
                let (weighted, need, least, max_div) = rule_of(&a[2]);
                let q = rare::query(&picks, &rare::Rule { weighted, need, least, max_div, category: k.category, base: k.base(&ticked) });
                c.same(what, a, want, json!([q, k.only(&ticked).map(|c| c.base), k.none_fits(&ticked, weighted, need), num(k.best_total(&ticked))]));
            }
            "rare-shown" => { let tags = texts(&a[2]); c.same(what, a, want, json!(rare::shown(&mods[usize::from(yes(&a[0]))], &tags.iter().map(|t| &**t).collect::<Vec<_>>(), text(&a[1])))) }
            "rare-tags" => c.same(what, a, want, json!(list(want).iter().map(|t| json!([t[0], tags::of_mod(text(&t[0]))])).collect::<Vec<_>>())),
            "looks" => c.same(what, a, want, json!(list(want).iter().map(|n| { let l = tags::look_of(text(&n[0])); json!([n[0], l.id, format!("#{:06x}", l.colour), l.picture(poe2)]) }).collect::<Vec<_>>())),
            "from-build" => c.same(what, a, want, json!(tags::from_build(&texts(a)))),

            "pairs" => c.same(what, a, want, json!(pairs.iter().map(|n| json!([n.name, n.node, n.class, n.group, n.stats, n.query(forbidden::Jewel::Flame, "securable"), n.query(forbidden::Jewel::Flesh, "any")])).collect::<Vec<_>>())),
            "pair-text" => c.same(what, a, want, json!(pairs.iter().take(5).map(|n| [n.text(forbidden::Jewel::Flame), n.text(forbidden::Jewel::Flesh)]).collect::<Vec<_>>())),
            "classes" => c.same(what, a, want, json!(list(want).iter().map(|n| json!([n[0], forbidden::class_of(text(&n[0])), forbidden::ascendancy(text(&n[0]))])).collect::<Vec<_>>())),
            "groups" => c.same(what, a, want, json!(forbidden::groups(&pairs, text(&a[0]), a[1].as_str()).iter().map(|g| json!([g.group, g.mine, g.rows.iter().map(|r| r.node).collect::<Vec<_>>()])).collect::<Vec<_>>())),
            "cheapest" => { let l = list(a); let x = forbidden::cheapest(l.iter().map(|p| (p[0].as_f64().unwrap(), text(&p[1]))), l.len() as u32 + 3, 180.5); c.same(what, a, want, json!({ "chaos": or_null(x.chaos), "listings": x.listings })) }

            "options" => { let (t, j) = (seer.as_ref().unwrap(), Jewel::of_id(text(a)).unwrap()); c.same(what, a, want, json!(options(t, j).iter().map(|o| json!([o.key, o.name, o.lines, o.kinds.iter().map(|k| *k as u8 + 1).collect::<Vec<_>>(), o.icon])).collect::<Vec<_>>())) }
            "made" => {
                let (t, j) = (seer.as_ref().unwrap(), Jewel::of_id(text(&a[0])).unwrap());
                let mut made = Made::default();
                let got: Vec<Value> = text(&a[1]).split(',').map(|p| {
                    let (node, seed) = p.split_once(' ').unwrap();
                    if !t.make(j, node.parse().unwrap(), seed.parse().unwrap(), &mut made) { return Value::Null }
                    json!([made.skill.as_ref().map(|s| json!([t.rows[s.row].name.as_deref().unwrap_or(""), made.rolls(s), rolled_lines(t, &made, s)])), made.adds.iter().map(|x| json!([made.rolls(x), rolled_lines(t, &made, x)])).collect::<Vec<_>>()])
                }).collect();
                c.long(what, &a[0], want, json!(got));
            }
            "spread" => { let t = seer.as_ref().unwrap(); let mut walk = Walk::default(); let got: Vec<_> = ints(&a[1]).iter().map(|s| { t.spread(int(&a[0]), *s, &mut walk); walk.reached.clone() }).collect(); c.long(what, &a[0], want, json!(got)) }
            "scan" => {
                let (t, j) = (seer.as_ref().unwrap(), Jewel::of_id(text(&a[0])).unwrap());
                let (scope, wants) = (ints(&a[2]), list(&a[4]).iter().map(|w| Want { key: text(&w["key"]).into(), weight: w["weight"].as_f64().unwrap(), must: yes(&w["must"]) }).collect::<Vec<_>>());
                let keys: Vec<String> = wants.iter().map(|w| w.key.clone()).collect();
                let from = Instant::now();
                let found = scan(t, &Ask { jewel: j, socket: int(&a[1]), nodes: &scope, keys: &keys, ascendancy: a[3].as_str() }, &AtomicU32::new(1)).unwrap();
                let took = from.elapsed().as_secs_f64() * 1000.;
                now += took; then += a[7].as_f64().unwrap();
                let third = yes(&a[6]);
                let r = rank(j, &found, &wants, a[5].as_u64().map(|s| s as u32), |s| !third || s % 3 == 0);
                println!("{} with {} passives: {took:.0} ms, today {}; {} seeds", text(&a[0]), scope.len(), a[7], r.seeds.len());
                let hits = |s: &Seed| found.hits(s).iter().map(|h| json!([h.want, h.node, num((h.part * 1e9).round() / 1e9), found.lines(t, j, s.seed, h)])).collect::<Vec<_>>();
                c.long(what, &json!([a[0], a[1], a[3], a[4], a[5], a[6]]), want, json!([
                    r.seeds.iter().map(|s| json!([s.seed, num(s.score), found.hits(s).len()])).collect::<Vec<_>>(),
                    r.seeds.iter().take(60).map(hits).collect::<Vec<_>>(),
                    r.mine.as_ref().map(|(rank, s)| json!([rank, num(s.score), hits(s)]))
                ]));
            }
            "seeds" => { let (j, by) = (Jewel::of_id(text(&a[0])).unwrap(), texts(&a[1])); let s = ints(&a[2]); assert_eq!(s.len(), seeds::per_search(by.len())); c.same(what, a, want, seeds::query(j, &by, &s, a[3].as_f64())) }
            "seed" => c.same(what, a, want, json!(seeds::read_seed(&["Something else", text(&a[1])], Jewel::of_id(text(&a[0])).unwrap()))),
            "prices" => {
                let l = |n: f64, c: &str| seeds::Listed { amount: n, currency: c.into() };
                let say = |p: seeds::Price| match p { seeds::Price::None => json!({ "state": "none" }), seeds::Price::Listed(l) => json!({ "state": "listed", "amount": num(l.amount), "currency": l.currency }), seeds::Price::Dear(o) => json!({ "state": "dear", "over": o.map(|l| json!({ "amount": num(l.amount), "currency": l.currency })) }), p => panic!("{p:?}") };
                c.same(what, a, want, json!(seeds::prices(&[1, 2, 3], &[(Some(2), l(5., "chaos")), (None, l(7., "chaos")), (Some(2), l(9., "divine"))], yes(a)).into_iter().map(|(s, p)| json!([s, say(p)])).collect::<Vec<_>>()));
            }
            "way" => { let t = seer.as_ref().unwrap(); let p = t.path(int(&a[0]), &ints(&a[1]).into_iter().collect(), a[3].as_str(), &starts, a[2].as_u64().map(|s| s as u32)); c.same(what, a, want, p.map_or(Value::Null, |p| json!({ "way": p.nodes, "tie": p.tie }))) }
            "starts" => {}
            "picks" => { let (t, n) = (seer.as_ref().unwrap(), text(a)); c.same(what, a, want, json!([t.has_picks(n), t.class_start(n), (0..60).map(|i| t.ascendancy_pick(n, 100 + i * 131)).collect::<Vec<_>>()])) }

            "pale-stats" => c.same(what, a, want, json!(list2.iter().map(|x| json!([x.tier.word(), x.name, pale::stat(&w.data, x.tier, &x.name)])).collect::<Vec<_>>())),
            "pale-counts" => c.same(what, a, want, json!(pale::counts(&list2))),
            "pale-groups" => c.same(what, a, want, json!(pale::groups(&list2, &texts(&a[1]), text(&a[0])).iter().map(|(t, rows)| json!([t, rows.iter().map(|r| json!([r.name, r.tiers.map(|t| t.map(|a| &a.lines))])).collect::<Vec<_>>()])).collect::<Vec<_>>())),
            "pale" => {
                let picks: Vec<(pale::Tier, &str, String)> = list(&a[0]).iter().map(|p| (*pale::TIERS.iter().find(|t| t.word() == text(&p[0])).unwrap(), text(&p[1]), text(&p[2]).into())).collect();
                let any = (a[1] == "any").then(|| a[2].as_u64().unwrap() as usize);
                c.same(what, a, want, json!([pale::query(&picks.iter().map(|p| (p.0, p.2.clone())).collect::<Vec<_>>(), any, a[3].as_f64()), pale::summary(&picks.iter().map(|p| (p.0, p.1)).collect::<Vec<_>>(), any)]));
            }
            w => panic!("{w}?"),
        }
    }
    if then > 0. { println!("scans: {now:.0} ms, today {then:.0}") }
    println!("{} of {n} differ", c.bad.len());
    let mut by: HashMap<&str, usize> = HashMap::new();
    for b in &c.bad { let k = by.entry(b.split(' ').next().unwrap()).or_default(); *k += 1; if *k <= 2 { println!("{b}") } }
    assert!(c.bad.is_empty(), "{} differ: {by:?}", c.bad.len());
}
#[test] fn poe1() { run("jewels-poe1", false) }
#[test] fn poe2() { run("jewels-poe2", true) }
