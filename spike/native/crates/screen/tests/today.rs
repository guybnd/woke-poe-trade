//! Against what today's app reads off the same screenshots (goldens/screen).
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Instant;
use woke_screen::image::{Image, Line, Rect, round};
use woke_screen::apart::Helper;
use woke_screen::ocr::Ocr;
use woke_screen::tooltip::Look;
use woke_screen::{Game, Screen, art, picture, scan, tooltip};

fn at(more: &str) -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(more) }
fn golden() -> Value {
    let mut text = vec![];
    brotli_decompressor::Decompressor::new(std::fs::File::open(at("goldens/screen/today.json.br")).unwrap(), 1 << 16).read_to_end(&mut text).unwrap();
    serde_json::from_slice(&text).unwrap()
}
fn model() -> PathBuf { at("../../renderer/public/data/ocr/poe.traineddata") }
fn load(file: &str) -> Image { picture::decode(&std::fs::read(at("../../testing/fixtures").join(file)).unwrap(), u64::MAX).unwrap() }

/// A scene's picture, made as goldens/screen/scenes.ts does.
fn make(m: &Value) -> Image {
    let n = |v: &Value| v.as_i64().unwrap() as i32;
    let mut img = load(m["file"].as_str().unwrap());
    if m["part"].is_array() { img = img.crop(Rect { x: n(&m["part"][0]), y: n(&m["part"][1]), w: n(&m["part"][2]), h: n(&m["part"][3]) }) }
    if m["twice"] == true {
        let mut data = Vec::with_capacity(img.data.len() * 4);
        for y in 0..img.h * 2 { for p in img.row(y / 2) { data.extend_from_slice(p); data.extend_from_slice(p) } }
        img = Image { w: img.w * 2, h: img.h * 2, data: data.into() };
    }
    if let Some(on) = m.get("on") {
        let (w, h, x, y) = (n(&on["w"]), n(&on["h"]), n(&on["x"]), n(&on["y"]));
        let bg = if on["bg"].is_array() { [n(&on["bg"][0]) as u8, n(&on["bg"][1]) as u8, n(&on["bg"][2]) as u8, 255] } else { [0; 4] };
        let mut data = bg.repeat((w * h) as usize);
        let wide = img.w.min(w - x) as usize * 4;
        for r in 0..img.h.min(h - y) {
            let (to, from) = (((y + r) * w + x) as usize * 4, (r * img.w) as usize * 4);
            data[to..to + wide].copy_from_slice(&img.data[from..from + wide]);
        }
        img = Image { w, h, data: data.into() };
    }
    img
}

/// A window that shows one picture.
struct Still { img: Mutex<Arc<Image>>, mouse: Mutex<(i32, i32)> }
impl Game for Still {
    fn bounds(&self) -> Option<Rect> { let i = self.img.lock().unwrap(); Some(Rect { x: 0, y: 0, w: i.w, h: i.h }) }
    fn active(&self) -> bool { true }
    fn focused(&self) -> bool { true }
    fn shot(&self, part: Rect) -> Result<Image, String> { Ok(self.img.lock().unwrap().crop(part)) }
    fn cursor(&self) -> (i32, i32) { *self.mouse.lock().unwrap() }
}
struct Desk { still: Arc<Still>, screen: Screen, ocr: Ocr }
/// The reader: in this process, or apart from it.
fn reader(n: usize, apart: bool) -> Ocr {
    let ocr = Ocr::with(model(), n);
    if apart { ocr.apart(Helper { program: env!("CARGO_BIN_EXE_woke-reader").into(), args: vec![] }) } else { ocr }
}
fn desk(trees: &Value, apart: bool) -> Desk {
    let still = Arc::new(Still { img: Mutex::new(Arc::new(Image { w: 0, h: 0, data: vec![].into() })), mouse: Mutex::default() });
    let screen = Screen::new(still.clone(), Arc::new(|_: &str, _| {}), reader(4, apart), None);
    let ocr = reader(4, apart);
    for (op, what) in [("tree-overlay-points", "tree"), ("atlas-overlay-points", "atlas"), ("atlas-shot-points", "atlas")] { screen.answer(op, &trees[what]["points"]).unwrap().unwrap(); }
    Desk { still, screen, ocr }
}

fn mark(l: &Line) -> String { format!("{}x{}:{:x}", l.w, l.h, l.data.iter().fold(0xcbf29ce484222325u64, |h, b| (h ^ *b as u64).wrapping_mul(0x100000001b3))) }

/// What this makes of a scene, in the shape scenes.ts `answer` gives.
fn answer(d: &Desk, s: &Value, img: &Arc<Image>, trees: &Value) -> Value {
    let mouse = s["cursor"].as_array().map_or((0, 0), |c| (c[0].as_i64().unwrap() as i32, c[1].as_i64().unwrap() as i32));
    let marks = Mutex::new(vec![]);
    let read = |l: &[Line]| { marks.lock().unwrap().extend(l.iter().map(mark)); d.ocr.lines(l).unwrap() };
    let look = |cursor, x| Look { cursor, instant: true, origin: (x, 0), ref_h: img.h, whole: false, stable: None, last_read: None };
    *d.still.img.lock().unwrap() = img.clone();
    *d.still.mouse.lock().unwrap() = mouse;
    let ask = |op: &str, args: Value| d.screen.answer(op, &args).unwrap().unwrap();
    match s["ask"].as_str().unwrap() {
        what @ ("map" | "essence") => {
            let half = round(img.h as f64 * 0.3);
            let x = if what == "essence" { (mouse.0 - half).max(0) } else { 0 };
            let part = if what == "essence" { img.crop(Rect { x, y: 0, w: img.w.min(mouse.0 + half) - x, h: img.h }) } else { img.crop(Rect { x: 0, y: 0, w: img.w, h: img.h }) };
            let Some(found) = tooltip::hovered(&part, &look((mouse.0 - x, mouse.1), x), what == "essence") else { return json!({ "sig": null }) };
            let lines = read(&found.lines.unwrap().into_iter().map(|l| l.0).collect::<Vec<_>>());
            json!({ "sig": found.sig, "lines": lines, "marks": *marks.lock().unwrap() })
        }
        "labels" => ask("essence-scan-once", json!({}))["labels"].clone(),
        "area-mods" => {
            let w = img.w.min(round(img.h as f64 * 0.7));
            match tooltip::area_mods(&img.crop(Rect { x: img.w - w, y: 0, w, h: round(img.h as f64 * 0.75) }), img.h) { None => Value::Null, Some(l) => { let lines = read(&l); json!({ "lines": lines, "marks": *marks.lock().unwrap() }) } }
        }
        "runeshape" => {
            let area = s["area"].as_array().map(|a| [0, 1, 2, 3].map(|i| a[i].as_f64().unwrap()));
            let seen = scan::runeshape(img, &look(mouse, 0), area, &read);
            let combos = seen.data.as_ref().is_some_and(|d| d["kind"] == "combos");
            json!({ "sig": seen.sig, "lines": seen.lines, "data": seen.data, "marks": if combos { marks.into_inner().unwrap() } else { vec![] } })
        }
        "near" => ask("runeshape-scan-tooltip", json!({}))["lines"].clone(),
        what @ ("tree" | "atlas") => {
            let mut a = ask(if what == "tree" { "tree-overlay-fit" } else { "atlas-overlay-fit" }, json!({ "probes": trees[what]["probes"], "extra": trees[what]["extra"], "fresh": true }));
            if a["ok"] == false { return Value::Null }
            json!({ "fit": a["fit"].take(), "lit": a["lit"].take(), "extraLit": a["extraLit"].take() })
        }
        "picture" => {
            use base64::Engine;
            let mut png = vec![];
            let mut rgba = img.data.to_vec();
            for p in rgba.as_chunks_mut::<4>().0 { p.swap(0, 2) }
            let e = ::image::codecs::png::PngEncoder::new_with_quality(&mut png, ::image::codecs::png::CompressionType::Fast, ::image::codecs::png::FilterType::NoFilter);
            ::image::ImageEncoder::write_image(e, &rgba, img.w as u32, img.h as u32, ::image::ExtendedColorType::Rgba8).unwrap();
            ask("atlas-shot-read", json!({ "image": format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(png)), "probes": trees["atlas"]["probes"], "extra": trees["atlas"]["extra"] }))
        }
        "art" => {
            let list = s["icons"].as_array().unwrap();
            let icons: Vec<_> = list.iter().map(|i| art::Icon::of(&load(i["file"].as_str().unwrap()), (1, 1))).collect();
            let square = art::Square { img: img.crop(Rect { x: 0, y: 0, w: img.w, h: img.h }), mouse, cell: s["height"].as_f64().unwrap() * art::CELL };
            let g = art::guess(&square.ready((1, 1)), &icons.iter().map(Option::as_ref).collect::<Vec<_>>(), &list.iter().map(|i| i["file"].as_str().unwrap()).collect::<Vec<_>>());
            json!({ "ranked": g.ranked.iter().map(|(i, score)| json!({ "name": list[*i]["name"], "score": score })).collect::<Vec<_>>(), "sure": g.sure })
        }
        other => panic!("{other}"),
    }
}

/// Where two answers first differ. Texts are counted apart: `texts` gets each
/// pair that isn't the same.
fn differ(ours: &Value, today: &Value, path: &str, texts: &mut Vec<(String, String)>) -> Option<String> {
    let none = Value::Null;
    match (ours, today) {
        (Value::Object(a), Value::Object(b)) => a.keys().chain(b.keys().filter(|k| !a.contains_key(*k))).find_map(|k| differ(a.get(k).unwrap_or(&none), b.get(k).unwrap_or(&none), &format!("{path}.{k}"), texts)),
        (Value::Array(a), Value::Array(b)) if a.len() == b.len() => a.iter().zip(b).enumerate().find_map(|(i, (a, b))| differ(a, b, &format!("{path}[{i}]"), texts)),
        (Value::Number(a), Value::Number(b)) => { let (a, b) = (a.as_f64().unwrap(), b.as_f64().unwrap()); ((a - b).abs() > 1e-6 * b.abs().max(1.)).then(|| format!("{path}: ours {a} today {b}")) }
        (Value::String(a), Value::String(b)) if a != b && !path.ends_with("sig") && !path.ends_with("hash") && !path.contains(".marks") => { texts.push((a.clone(), b.clone())); None }
        _ => (ours != today).then(|| { let s = |v: &Value| v.to_string().chars().take(200).collect::<String>(); format!("{path}: ours {} today {}", s(ours), s(today)) }),
    }
}

#[test]
fn screens_read_as_today() { as_today(false) }
#[test]
fn and_with_the_reader_in_its_own_process() { as_today(true) }
fn as_today(apart: bool) {
    let all = golden();
    let d = desk(&all["trees"], apart);
    let (mut wrong, mut texts, mut saved) = (vec![], vec![], serde_json::Map::new());
    let mut lines = BTreeMap::<String, (usize, usize)>::new();
    for s in all["scenes"].as_array().unwrap() {
        let name = s["name"].as_str().unwrap();
        let ours = answer(&d, s, &Arc::new(make(&s["img"])), &all["trees"]);
        let mut here = vec![];
        wrong.extend(differ(&ours, &s["is"], &format!("{name} [{}]", s["ask"].as_str().unwrap()), &mut here));
        let read = s["is"]["marks"].as_array().map_or(0, Vec::len);
        let n = lines.entry(format!("{} {}", s["game"].as_str().unwrap(), s["ask"].as_str().unwrap())).or_default();
        (n.0, n.1) = (n.0 + read, n.1 + here.len());
        texts.extend(here.into_iter().map(|(a, b)| format!("{name}: ours {a:?} today {b:?}")));
        saved.insert(name.into(), ours);
    }
    if !apart && let Some(file) = std::env::var_os("WOKE_SAVE") { std::fs::write(file, Value::from(saved).to_string()).unwrap() }
    println!("lines read, and those that differ: {lines:?}\n{}", texts.join("\n"));
    // Not a byte of text either.
    assert!(texts.is_empty(), "{} lines read differently", texts.len());
    assert!(wrong.is_empty(), "{} differ:\n{}", wrong.len(), wrong.join("\n"));
}

fn median(v: &[f64]) -> f64 { let mut v = v.to_vec(); v.sort_by(f64::total_cmp); v[v.len() / 2] }
fn line(v: &[f64]) -> String { format!("median {:.1} slowest {:.1}", median(v), v.iter().copied().fold(0., f64::max)) }
fn ms(from: Instant) -> f64 { from.elapsed().as_secs_f64() * 1e3 }
fn setting(name: &str, or: usize) -> usize { std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(or) }
/// Memory this process holds, in MB.
fn held() -> f64 {
    let s = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    s.lines().find_map(|l| l.strip_prefix("VmRSS:")).and_then(|l| l.split_whitespace().next()?.parse::<f64>().ok()).unwrap_or(0.) / 1e3
}

/// One read, from a picture of the window to its lines or rows, with nothing
/// kept for comparing. Gives the ms spent in the text reader.
fn read_once(ocr: &Ocr, s: &Value, img: &Image) -> f64 {
    let mouse = s["cursor"].as_array().map_or((0, 0), |c| (c[0].as_i64().unwrap() as i32, c[1].as_i64().unwrap() as i32));
    let spent = Mutex::new(0.);
    let read = |l: &[Line]| { let from = Instant::now(); let t = ocr.lines(l).unwrap(); *spent.lock().unwrap() += ms(from); t };
    let look = |cursor, x| Look { cursor, instant: true, origin: (x, 0), ref_h: img.h, whole: false, stable: None, last_read: None };
    match s["ask"].as_str().unwrap() {
        "essence" => {
            let half = round(img.h as f64 * 0.3);
            let x = (mouse.0 - half).max(0);
            let part = img.crop(Rect { x, y: 0, w: img.w.min(mouse.0 + half) - x, h: img.h });
            std::hint::black_box(scan::essence(&part, &look((mouse.0 - x, mouse.1), x), &read));
        }
        "area-mods" => {
            let w = img.w.min(round(img.h as f64 * 0.7));
            if let Some(l) = tooltip::area_mods(&img.crop(Rect { x: img.w - w, y: 0, w, h: round(img.h as f64 * 0.75) }), img.h) { std::hint::black_box(read(&l)); }
        }
        "runeshape" => {
            let area = s["area"].as_array().map(|a| [0, 1, 2, 3].map(|i| a[i].as_f64().unwrap()));
            std::hint::black_box(scan::runeshape(img, &look(mouse, 0), area, &read));
        }
        other => panic!("{other}"),
    }
    spent.into_inner().unwrap()
}

/// How many readers, and whether in their own process.
const WAYS: [(usize, bool); 4] = [(1, false), (4, false), (1, true), (4, true)];
fn way((n, apart): (usize, bool)) -> String { format!("{n} reader(s){}", if apart { " apart" } else { "" }) }

/// The same reads as goldens/screen/time.mjs, in ms, with one text reader and
/// with four, each inside this process and in its own. WOKE_RUNS: runs a screen; WOKE_ONLY: just this kind of read.
#[test]
#[ignore]
fn how_fast() {
    let all = golden();
    let (runs, only) = (setting("WOKE_RUNS", 5), std::env::var("WOKE_ONLY").ok());
    let readers = WAYS.map(|(n, apart)| reader(n, apart));
    for r in &readers { r.warm().unwrap() }
    let mut kinds = BTreeMap::<String, (usize, [[Vec<f64>; 3]; 4])>::new();
    let wanted = |s: &&Value| { let ask = s["ask"].as_str().unwrap(); ["essence", "area-mods", "runeshape"].contains(&ask) && only.as_ref().is_none_or(|o| o == ask) };
    for s in all["scenes"].as_array().unwrap().iter().filter(wanted) {
        let img = make(&s["img"]);
        let is = &s["is"];
        let what = if s["ask"] == "runeshape" { format!(" {}", is["data"]["kind"].as_str().unwrap_or(if is["sig"].is_null() { "nothing there" } else { "something else" })) } else if is.is_null() || s["ask"] != "area-mods" && is["sig"].is_null() { " nothing there".into() } else { String::new() };
        let kind = format!("{} {}{what}", s["game"].as_str().unwrap(), s["ask"].as_str().unwrap());
        let k = kinds.entry(kind.clone()).or_default();
        k.0 += 1;
        for r in &readers { read_once(r, s, &img); }
        let mut here = [const { vec![] }; 4];
        for _ in 0..runs {
            for (i, r) in readers.iter().enumerate() {
                // A picture just made, as a real look's is.
                let img = Image { w: img.w, h: img.h, data: img.data.to_vec().into() };
                let from = Instant::now();
                let read = read_once(r, s, &img);
                let whole = ms(from);
                here[i].push(whole);
                for (to, v) in k.1[i].iter_mut().zip([whole, whole - read, read]) { to.push(v) }
            }
        }
        println!("SCREEN {kind} | {}{}", s["name"].as_str().unwrap(), WAYS.iter().zip(&here).map(|(w, h)| format!(" | {} {}", way(*w), line(h))).collect::<String>());
    }
    for (kind, (screens, by)) in kinds {
        for (w, [whole, prepare, read]) in WAYS.iter().zip(by) { println!("KIND {kind}: {screens} screens, {} runs | native {} {} | prepare {} | read {}", whole.len(), way(*w), line(&whole), line(&prepare), line(&read)) }
    }
    for s in all["scenes"].as_array().unwrap().iter().filter(wanted).filter(|s| ["combos-1440p-1", "essence-real-17", "area-mods-real-1"].contains(&s["name"].as_str().unwrap())) {
        let img = make(&s["img"]);
        for w in WAYS {
            let (mut load, mut whole) = (vec![], vec![]);
            for _ in 0..8 {
                let from = Instant::now();
                let r = reader(w.0, w.1);
                r.warm().unwrap();
                load.push(ms(from));
                read_once(&r, s, &img);
                whole.push(ms(from));
            }
            println!("FIRST {}: native {} loading {}, loading and reading {} (8 runs)", s["name"].as_str().unwrap(), way(w), line(&load), line(&whole));
        }
    }
}

/// Run by itself: what WOKE_READERS readers hold once they've read a big panel.
#[test]
#[ignore]
fn how_big() {
    let all = golden();
    let n = setting("WOKE_READERS", 1);
    let s = all["scenes"].as_array().unwrap().iter().find(|s| s["name"] == "combos-1440p-5").unwrap();
    let img = make(&s["img"]);
    let before = held();
    let r = reader(n, std::env::var_os("WOKE_APART").is_some());
    r.warm().unwrap();
    let loaded = held();
    for _ in 0..3 { read_once(&r, s, &img); }
    println!("MEMORY native {n} reader(s): loaded +{:.0} MB, after 3 reads +{:.0} MB", loaded - before, held() - before);
    if let Some(id) = r.process() {
        let of = |file: &str| std::fs::read_to_string(format!("/proc/{id}/{file}")).unwrap_or_default();
        let rss = |s: String| s.lines().find_map(|l| l.strip_prefix("Pss:").or(l.strip_prefix("VmRSS:"))?.split_whitespace().next()?.parse::<f64>().ok()).unwrap_or(0.) / 1e3;
        println!("MEMORY the {n} reader(s)' own process: {:.0} MB, {:.0} MB of it not shared with others", rss(of("status")), rss(of("smaps_rollup")));
        let cpu = || of("stat").rsplit(')').next().unwrap_or("").split_whitespace().skip(11).take(2).filter_map(|n| n.parse::<u64>().ok()).sum::<u64>();
        let was = cpu();
        std::thread::sleep(std::time::Duration::from_secs(10));
        println!("IDLE its CPU over 10 s: {} hundredths of a second", cpu() - was);
    }
}
