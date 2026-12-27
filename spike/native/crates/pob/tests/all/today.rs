//! Against what today's app answers (goldens/pob).
use serde_json::{Value, json};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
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

const XML: &str = "<?xml version=\"1.0\"?>\n<PathOfBuilding>\n<Build level=\"90\" className=\"Witch\" ascendClassName=\"Necromancer\" mainSocketGroup=\"1\"/>\n<Skills><Skill enabled=\"true\"><Gem nameSpec=\"Raise Zombie\" level=\"20\"/></Skill></Skills>\n</PathOfBuilding>";
/// The same as a code, and a build of PoE 2.
const CODE: &str = "eJxdj80KwjAQhO8+xbIPYKs3IWlBD71VsQfBW5quujQ/JWmLj2+oFMHTLAPz7Ywo39bATCGydxJ32xzLYiMuanydH8eJTcfumYzlBEMzGYmHHEEbFWOtLEm88ahfCCpqct3p59ekg7fKaQoIVrFrvO5prIKfhvQKs8RtejYmFl8Fcqo11Ekcw0RYiIosuMRqBtISr4ojwd3blgnXLvs8cUS25FeNCZz9TfgAkzBN9Q==";
const CODE2: &str = "eJxdjkEKwjAQRfeeIswBbO1OSCroohtRsQvBXZqOdugkKU1bPL6xUgRXf3jw33y5e1kWE/aBvFOwWaewy1fyoofm/NiPxDW5ZxbJfAvGCVnBNgVhWIdw0hYV3GgwDQgdDLr68ONH+mCryZXetDgUvR+7+ASSKCxbYg75NwU6XTHWCoZ+RMhlgVa4KCk7NAqumgKKu7cVISwjsjR6ZDL3lwxRnPyPfwOoQkts";

/// Builds from links and codes, your character's own file, and opening one in Path of Building.
#[test]
fn imported_kept_live_and_opened() {
    let home = temp("imported");
    let page = |status: u16, text: &str| json!({ "status": status, "text": text });
    let (pob, desk) = pob(&home, false, json!({
        "https://pobb.in/pob/good": page(200, CODE), "https://pastebin.com/raw/good": page(200, CODE), "https://maxroll.gg/poe/api/pob/abc-1": page(200, CODE), "https://poe.ninja/poe1/pob/raw/7f3a": page(200, CODE),
        "https://pobb.in/pob/gone": page(404, "no"), "https://pobb.in/pob/page": page(200, "<html><body>nope</body></html>"),
    }));
    let ask = |op: &str, args: Value| pob.answer(op, &args).unwrap();
    let made = |rel: &str| -> Result<Value, String> { Ok(json!({ "relPath": rel })) };
    let import = |input: &str| ask("pob-import", json!({ "input": input }));
    for (i, input) in ["pobb.in/good", "https://www.pastebin.com/good?x=1", "https://maxroll.gg/poe/pob/abc-1", "poe.ninja/poe1/pob/7f3a", CODE].into_iter().enumerate() {
        let more = if i == 0 { String::new() } else { format!(" ({})", i + 1) };
        assert_eq!(import(input), made(&format!("Imported/Raise Zombie Necromancer{more}.xml")), "{input}");
    }
    assert_eq!(ask("pob-import", json!({ "input": XML, "name": "My: build" })), made("Imported/My build.xml"));
    for (input, why) in [
        ("https://pobb.in/gone", "Couldn't download the build (404)"), ("https://pobb.in/page", "That code is not a Path of Building build"), ("https://example.com/x", "That site isn't one PoB imports from"),
        ("solvedexile.com", "Solved Exile links don't carry a PoB code"), ("hello", "That code is not a Path of Building build"), (CODE2, "That's a PoE 2 build"), ("  ", "Paste a build link"),
    ] {
        let said = import(input).unwrap_err();
        assert!(said.starts_with(why), "{input}: {said}");
    }

    // Your character's file is written over only while it says it's this app's.
    let docs = home.join("Documents/Path of Building");
    let live = |xml: &str| ask("pob-live-save", json!({ "name": "Me & you", "xml": xml }));
    let kept = || std::fs::read_to_string(docs.join("Builds/Live/Me _ you.xml")).unwrap();
    let mine = XML.replace("<Skills>", "<Tree activeSpec=\"1\"><Spec treeVersion=\"latest\"/></Tree><Notes>Woke PoE Trade writes this file again on each read</Notes><Skills>");
    assert_eq!(live(&mine), made("Live/Me _ you.xml"));
    assert_eq!(kept(), mine.replace("latest", "3_29"));
    assert_eq!(live(XML), made("Live/Me _ you.xml"));
    assert_eq!(live(&mine).unwrap_err(), "Live/Me _ you.xml isn't a file this app wrote, so it was left as it is.");
    assert_eq!(kept(), XML);

    let open = |rel: &str| ask("pob-open", json!({ "relPath": rel }));
    let calls = || desk.calls.lock().unwrap().drain(..).map(|c| c[0].clone()).collect::<Vec<_>>();
    assert_eq!(open("Missing.xml").unwrap_err(), "There's no Missing.xml in the builds folder yet.");
    assert!(open("Imported/My build.xml").unwrap_err().starts_with("Path of Building isn't installed"));
    assert_eq!(calls(), ["showItemInFolder"]);
    let app = home.join("appData/Path of Building Community");
    std::fs::create_dir_all(&app).unwrap();
    for file in ["Path of Building.exe", "installed.cfg"] { std::fs::write(app.join(file), "").unwrap() }
    let settings = docs.join("Settings.xml");
    std::fs::write(&settings, "<?xml version=\"1.0\"?>\n<PathOfBuilding>\n\t<Mode mode=\"LIST\"/>\n\t<Misc a=\"1\"/>\n</PathOfBuilding>\n").unwrap();
    assert_eq!(open("Imported/My build.xml"), Ok(Value::Null));
    let now = std::fs::read_to_string(&settings).unwrap();
    assert!(now.contains("/Builds/Imported/My build.xml\"/>\n\t\t<Arg string=\"My build\"/>\n\t</Mode>\n\t<Misc a=\"1\"/>") && !now.contains("LIST"), "{now}");
    std::fs::write(&settings, "not PoB's").unwrap();
    assert!(open("Imported/My build.xml").unwrap_err().ends_with("doesn't look like PoB's; left as it is."));
    assert_eq!(calls(), ["start"]);
    std::fs::remove_dir_all(&home).unwrap();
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
