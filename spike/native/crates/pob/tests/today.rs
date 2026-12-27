//! Against what today's app answers (goldens/pob).
use serde_json::{Value, json};
#[cfg(not(windows))]
use std::collections::BTreeMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
#[cfg(not(windows))]
use std::time::{Duration, SystemTime};
use woke_net::http::{Headers, Request, Response, Transport};
use woke_pob::{Pob, launch::Desk};

fn at(more: &str) -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(more) }
fn golden(name: &str) -> Value {
    let mut text = vec![];
    brotli_decompressor::Decompressor::new(std::fs::File::open(at("goldens/pob").join(name)).unwrap(), 1 << 16).read_to_end(&mut text).unwrap();
    serde_json::from_slice(&text).unwrap()
}
/// 1 and 1.0 are the same number to a page.
fn plain(v: &Value) -> Value {
    match v {
        Value::Number(n) => json!(n.as_f64()),
        Value::Array(a) => a.iter().map(plain).collect(),
        Value::Object(o) => o.iter().map(|(k, v)| (k.clone(), plain(v))).collect::<serde_json::Map<_, _>>().into(),
        v => v.clone(),
    }
}
/// Where two answers first differ.
fn differ(a: &Value, b: &Value, path: &str) -> Option<String> {
    match (a, b) {
        (Value::Object(x), Value::Object(y)) => x.keys().chain(y.keys()).find_map(|k| differ(x.get(k).unwrap_or(&json!("(none)")), y.get(k).unwrap_or(&json!("(none)")), &format!("{path}.{k}"))),
        (Value::Array(x), Value::Array(y)) if x.len() == y.len() => x.iter().zip(y).enumerate().find_map(|(i, (x, y))| differ(x, y, &format!("{path}[{i}]"))),
        _ => (plain(a) != plain(b)).then(|| format!("{path}: ours {} today {}", short(a), short(b))),
    }
}
fn short(v: &Value) -> String { v.to_string().chars().take(300).collect() }

struct Fake { home: PathBuf, calls: Mutex<Vec<Value>> }
impl Fake { fn call(&self, op: &str, p: &Path) { self.calls.lock().unwrap().push(json!([op, p.to_string_lossy()])) } }
impl Desk for Fake {
    fn documents(&self) -> PathBuf { self.home.join("Documents") }
    fn programs(&self) -> Vec<PathBuf> { vec![self.home.join("appData")] }
    fn command(&self, _: &str) -> Option<String> { None }
    fn show(&self, file: &Path) { self.call("showItemInFolder", file) }
    fn trash(&self, file: &Path) -> Result<(), String> { self.call("trashItem", file); std::fs::remove_file(file).map_err(|e| e.to_string()) }
    fn start(&self, exe: &Path) -> Result<(), String> { self.call("start", exe); Ok(()) }
}
struct Web(Value);
impl Transport for Web {
    fn send(&self, r: &Request) -> Result<Response, String> {
        let url = format!("https://{}{}", r.host, r.path);
        assert!(woke_pob::HOSTS.contains(&r.host.as_str()));
        let a = self.0.get(&url).ok_or(format!("Asked for {url}"))?;
        Ok(Response { status: a["status"].as_u64().unwrap() as u16, headers: Headers::default(), body: a["text"].as_str().unwrap().into() })
    }
}
fn temp(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("woke-pob-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir.canonicalize().map(|d| PathBuf::from(d.to_string_lossy().trim_start_matches(r"\\?\"))).unwrap()
}
fn pob(home: &Path, poe2: bool, web: Value) -> (Pob, Arc<Fake>) {
    let desk = Arc::new(Fake { home: home.into(), calls: Mutex::default() });
    (Pob::new(poe2, desk.clone(), Some(Arc::new(Web(web)))), desk)
}

#[test]
fn builds_and_items_read_as_today() {
    let all = golden("parse.json.br");
    let home = temp("parse");
    let (pob, _) = pob(&home, false, json!({}));
    let mut wrong = vec![];
    let mut check = |name: String, xml: &str, is: &Value, brief: &Value| {
        std::fs::write(home.join("b.xml"), xml).unwrap();
        let got = pob.answer("pob-read", &json!({ "dir": home, "relPath": "b.xml" })).unwrap().unwrap();
        wrong.extend(differ(&got, is, &name));
        // A new folder's list has never seen it.
        let list = Pob::new(false, Arc::new(Fake { home: home.clone(), calls: Mutex::default() }), None).answer("pob-list", &json!({ "dir": home })).unwrap().unwrap();
        let mut entry = list["builds"][0].as_object().unwrap().clone();
        for k in ["relPath", "name", "folder", "mtime"] { entry.shift_remove(k); }
        wrong.extend(differ(&entry.into(), brief, &format!("{name} (list)")));
    };
    let mut n = 0;
    for (i, r) in all["read"].as_array().unwrap().iter().enumerate() {
        n += 1;
        if let Some(xml) = r["build"].as_str() { check(format!("read {i}"), xml, &r["is"], &r["short"]) }
    }
    for f in all["files"].as_array().unwrap() {
        n += 1;
        let file = f["file"].as_str().unwrap();
        let mut xml = std::fs::read_to_string(at("../../testing/fixtures").join(file)).unwrap();
        for s in f["bend"]["swap"].as_array().into_iter().flatten() { xml = xml.replace(s[0].as_str().unwrap(), s[1].as_str().unwrap()) }
        if let Some(cut) = f["bend"]["cut"].as_u64() { xml = String::from_utf16_lossy(&xml.encode_utf16().take(cut as usize).collect::<Vec<_>>()) }
        check(format!("{file} {}", f["bend"]), &xml, &f["is"], &f["short"]);
    }
    for (i, r) in all["read"].as_array().unwrap().iter().enumerate() {
        let Some(text) = r["item"].as_str() else { continue };
        let ranges: Vec<(f64, f64)> = r["ranges"].as_array().into_iter().flatten().map(|p| (p[0].as_f64().unwrap(), p[1].as_f64().unwrap())).collect();
        wrong.extend(differ(&json!(woke_pob::item_text(text, &ranges)), &r["is"], &format!("item {i}")));
    }
    std::fs::remove_dir_all(&home).unwrap();
    assert!(wrong.is_empty(), "{} of {n} differ:\n{}", wrong.len(), wrong.iter().take(30).cloned().collect::<Vec<_>>().join("\n"));
    assert!(n > 200, "{n}");
}

#[cfg(not(windows))]
fn files(home: &Path, dir: &Path, out: &mut BTreeMap<String, Value>) {
    for e in std::fs::read_dir(dir).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() { files(home, &p, out); continue }
        let rel = p.strip_prefix(home).unwrap().components().map(|c| c.as_os_str().to_string_lossy().into_owned()).collect::<Vec<_>>().join("/");
        out.insert(rel, String::from_utf8(std::fs::read(&p).unwrap()).unwrap().replace(&*home.to_string_lossy(), "<home>").into());
    }
}

// The saved run is from a disk that tells letter case apart.
#[cfg(not(windows))]
fn ops(game: &str) {
    let all = golden(&format!("ops-{game}.json.br"));
    let home = temp(game);
    let (pob, desk) = pob(&home, game == "poe2", all["web"].clone());
    let here = home.to_string_lossy().into_owned();
    let swap = |v: &Value, from: &str, to: &str| -> Value { serde_json::from_str(&v.to_string().replace(from, to)).unwrap() };
    let mut wrong = vec![];
    for (i, s) in all["steps"].as_array().unwrap().iter().enumerate() {
        if let Some(f) = s["write"].as_str() {
            let f = home.join(f);
            std::fs::create_dir_all(f.parent().unwrap()).unwrap();
            std::fs::write(&f, s["text"].as_str().unwrap()).unwrap();
            std::fs::File::options().write(true).open(&f).unwrap().set_modified(SystemTime::UNIX_EPOCH + Duration::from_secs_f64(s["at"].as_f64().unwrap())).unwrap();
            continue;
        }
        if let Some(f) = s["remove"].as_str() { std::fs::remove_file(home.join(f)).unwrap(); continue }
        let op = s["op"].as_str().unwrap();
        let mut got = match pob.answer(op, &swap(&s["args"], "<home>", &here)).unwrap() { Ok(v) => json!({ "ok": v }), Err(e) => json!({ "error": e }) };
        let mut want = s["is"].clone();
        for v in [&mut got, &mut want] {
            // A file written during the run has the time of the run.
            if let Some(b) = v.pointer_mut("/ok/builds").and_then(Value::as_array_mut) {
                b.sort_by_key(|b| b["relPath"].to_string());
                for b in b { if b["mtime"].as_f64().unwrap() > 1.75e12 { b["mtime"] = json!("now") } }
            }
        }
        let name = format!("{game} step {i} {op} {}", short(&s["args"]));
        wrong.extend(differ(&swap(&got, &here, "<home>"), &want, &name));
        let mut now = BTreeMap::new();
        files(&home, &home, &mut now);
        wrong.extend(differ(&json!(now), &s["files"], &format!("{name} (files)")));
        let calls: Vec<Value> = desk.calls.lock().unwrap().drain(..).filter(|c| c[0] != "start").collect();
        wrong.extend(differ(&swap(&json!(calls), &here, "<home>"), &s["shell"], &format!("{name} (shell)")));
    }
    std::fs::remove_dir_all(&home).unwrap();
    assert!(wrong.is_empty(), "{} differ:\n{}", wrong.len(), wrong.iter().take(30).cloned().collect::<Vec<_>>().join("\n"));
}
#[cfg(not(windows))]
#[test]
fn every_file_op_as_today_poe1() { ops("poe1") }
#[cfg(not(windows))]
#[test]
fn every_file_op_as_today_poe2() { ops("poe2") }

#[test]
fn only_its_own_ops_and_from_any_thread() {
    fn shared<T: Send + Sync + 'static>(_: &T) {}
    let home = temp("own");
    let (pob, desk) = pob(&home, false, json!({}));
    shared(&pob);
    assert!(pob.answer("doc-get", &json!({})).is_none() && pob.answer("pob-else", &json!({})).is_none());
    // Made and dropped, it has looked at nothing.
    drop(pob);
    assert!(desk.calls.lock().unwrap().is_empty() && Arc::strong_count(&desk) == 1);
    assert_eq!(std::fs::read_dir(&home).unwrap().count(), 0);
    std::fs::remove_dir_all(&home).unwrap();
}

/// Nothing is left running between calls, or once it's dropped.
#[cfg(target_os = "linux")]
#[test]
fn no_thread_stays() {
    let ours = || std::fs::read_dir("/proc/self/task").unwrap().flatten().filter(|t| std::fs::read_to_string(t.path().join("comm")).is_ok_and(|n| n.trim() == "no_thread_stays")).count();
    let home = temp("idle");
    for i in 0..40 { std::fs::write(home.join(format!("{i}.xml")), "<PathOfBuilding><Build level=\"1\"/></PathOfBuilding>").unwrap() }
    let (pob, _) = pob(&home, false, json!({}));
    assert_eq!(ours(), 1);
    let list = pob.answer("pob-list", &json!({ "dir": home })).unwrap().unwrap();
    assert_eq!(list["builds"].as_array().unwrap().len(), 40);
    let _ = pob.answer("pob-import", &json!({ "dir": home, "input": "pobb.in/none" }));
    std::thread::sleep(Duration::from_millis(50));
    assert_eq!(ours(), 1);
    drop(pob);
    assert_eq!(ours(), 1);
    std::fs::remove_dir_all(&home).unwrap();
}

/// The same work as goldens/pob/pob.time.ts, in ms.
#[test]
#[ignore]
fn how_fast() {
    use std::io::Write;
    for (game, files) in [("poe1", &["pob/Loadouts.xml", "pob/Showcase.xml"][..]), ("poe2", &["pob-poe2/Flameblast Gemling.xml", "pob-poe2/Forge Hammer Titan.xml", "pob-poe2/Gemling import.xml", "pob-poe2/Hollow Form Monk.xml"])] {
        let mut texts: Vec<String> = files.iter().map(|f| std::fs::read_to_string(at("../../testing/fixtures").join(f)).unwrap()).collect();
        texts.sort_by_key(|t| std::cmp::Reverse(t.len()));
        let mut z = flate2::write::ZlibEncoder::new(vec![], flate2::Compression::default());
        z.write_all(texts[0].as_bytes()).unwrap();
        let code = base64(&z.finish().unwrap());
        let mut times: Vec<(&str, Vec<f64>)> = vec![];
        let home = temp(&format!("time-{game}"));
        let (pob, _) = pob(&home, game == "poe2", json!({}));
        for round in 0..15 {
            let dir = home.join(round.to_string());
            std::fs::create_dir(&dir).unwrap();
            for i in 0..120 { std::fs::write(dir.join(format!("{i}.xml")), &texts[i % texts.len()]).unwrap() }
            for (name, op, args) in [
                ("first list of 120", "pob-list", json!({ "dir": dir })), ("list again", "pob-list", json!({ "dir": dir })), ("read a build", "pob-read", json!({ "dir": dir, "relPath": "0.xml" })),
                ("import a code", "pob-import", json!({ "dir": dir, "input": code, "name": "new" })), ("rename", "pob-rename", json!({ "dir": dir, "relPath": "1.xml", "name": "other" })),
            ] {
                let from = std::time::Instant::now();
                pob.answer(op, &args).unwrap().unwrap();
                let ms = from.elapsed().as_secs_f64() * 1e3;
                match times.iter_mut().find(|t| t.0 == name) { Some(t) => t.1.push(ms), None => times.push((name, vec![ms])) }
            }
        }
        std::fs::remove_dir_all(&home).unwrap();
        for (name, all) in &mut times {
            let first = all.remove(0);
            all.sort_by(f64::total_cmp);
            println!("TIME {game} native {name}: first {first:.2}, usual {:.2}", all[7]);
        }
    }
}
fn base64(b: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    b.chunks(3).map(|c| {
        let n = c.iter().fold(0u32, |n, b| n << 8 | *b as u32) << (8 * (3 - c.len()));
        (0..4).map(|i| if i <= c.len() { A[(n >> (18 - 6 * i) & 63) as usize] as char } else { '=' }).collect::<String>()
    }).collect()
}

/// The file ops where letter case doesn't matter, on Windows too.
#[test]
fn files_move_on_any_system() {
    const XML: &str = "<PathOfBuilding><Build level=\"1\"/></PathOfBuilding>";
    let home = temp("any");
    std::fs::write(home.join("One.xml"), XML).unwrap();
    let (pob, _) = pob(&home, false, json!({}));
    let run = |op: &str, args: Value| {
        let mut args = args;
        args["dir"] = json!(home);
        pob.answer(op, &args).unwrap()
    };
    let there = || {
        let mut names: Vec<String> = run("pob-list", json!({})).unwrap()["builds"].as_array().unwrap().iter().map(|b| b["relPath"].as_str().unwrap().into()).collect();
        names.sort();
        names
    };
    assert_eq!(run("pob-rename", json!({ "relPath": "One.xml", "name": "one" })), Ok(json!({ "relPath": "one.xml" })));
    assert_eq!(there(), ["one.xml"]);
    assert_eq!(run("pob-duplicate", json!({ "relPath": "one.xml" })), Ok(json!({ "relPath": "one (copy).xml" })));
    assert_eq!(run("pob-move", json!({ "relPath": "one.xml", "folder": "A/B" })), Ok(json!({ "relPath": "A/B/one.xml" })));
    assert_eq!(run("pob-move-folder", json!({ "from": "A", "to": "a" })), Ok(json!({ "to": "a" })));
    assert_eq!(there(), ["a/B/one.xml", "one (copy).xml"]);
    assert_eq!(run("pob-delete", json!({ "relPath": "a/B/one.xml" })), Ok(json!({ "xml": XML })));
    assert_eq!(run("pob-restore", json!({ "relPath": "a/B/one.xml", "xml": XML })), Ok(Value::Null));
    assert!(run("pob-read", json!({ "relPath": "a/none.xml" })).unwrap_err().starts_with("ENOENT"));
    assert!(run("pob-read", json!({ "relPath": "../x.xml" })).is_err());
    assert_eq!(there(), ["a/B/one.xml", "one (copy).xml"]);
    std::fs::remove_dir_all(&home).unwrap();
}

/// Finds this PC's own Path of Building and reads its builds.
#[cfg(windows)]
#[test]
#[ignore]
fn on_this_pc() {
    for poe2 in [false, true] {
        let pob = Pob::new(poe2, Arc::new(woke_pob::launch::Windows), None);
        for what in ["first", "again"] {
            let from = std::time::Instant::now();
            match pob.answer("pob-list", &json!({})).unwrap() {
                Ok(l) => println!("TIME poe{} {what}: {} builds in {} in {:.2} ms", poe2 as u8 + 1, l["builds"].as_array().unwrap().len(), l["dir"], from.elapsed().as_secs_f64() * 1e3),
                Err(e) => println!("poe{} {what}: {e}", poe2 as u8 + 1),
            }
        }
    }
}
