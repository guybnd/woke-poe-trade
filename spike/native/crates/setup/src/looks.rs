//! Settings › Look: how the windows look, by the names today's page keeps them under in
//! its storage. This app owns them (`looks.json`). The page still draws some windows, and
//! can change them too: it is told of each change, and of what it says only that counts
//! which it changed itself.
use crate::files;
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, VecDeque};
use std::path::{Path, PathBuf};

pub const FILE: &str = "looks.json";
/// None: put back to how it was at first. One that isn't there at all is only the page's to know so far.
type Kept = BTreeMap<String, Option<String>>;

pub struct Looks {
    file: PathBuf,
    names: Vec<&'static str>,
    ours: Kept,
    /// The page's as it said last.
    page: Option<BTreeMap<String, String>>,
    /// What it was told since, each with its number: it says which it had heard by then.
    told: VecDeque<(u64, Kept)>,
    nth: u64,
    /// The file can't be read just now: it isn't written over either.
    shut: bool,
}

impl Looks {
    /// With what came over from today's app since they were last kept.
    pub fn open(kept: &Path, names: Vec<&'static str>) -> Looks {
        let file = kept.join(FILE);
        let read = woke_base::file::read(&file);
        let shut = read.is_err();
        let at = std::fs::metadata(&file).and_then(|m| m.modified()).ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_millis() as i64);
        let mut ours = match read.ok().flatten() {
            Some(bytes) => serde_json::from_slice::<Kept>(&bytes).unwrap_or_else(|_| { let _ = std::fs::rename(&file, woke_base::file::broken(&file)); Kept::new() }),
            None => Kept::new(),
        };
        let came = files::read_text(&kept.join(crate::import::LOOKS)).ok().and_then(|t| files::parse(&t)).unwrap_or_default();
        if came["at"].as_i64().unwrap_or(1) > at { ours.extend(came["values"].as_object().into_iter().flatten().filter_map(|(k, v)| Some((k.clone(), Some(v.as_str()?.to_string()))))) }
        let mut l = Looks { file, ours: Kept::new(), names, page: None, told: VecDeque::new(), nth: 0, shut };
        l.ours = ours.into_iter().filter(|(k, _)| l.names.contains(&k.as_str())).collect();
        l
    }
    pub fn get(&self, name: &str) -> Option<&str> { self.ours.get(name)?.as_deref() }
    pub fn all(&self) -> Value { self.ours.iter().filter_map(|(k, v)| Some((k.clone(), v.clone()?.into()))).collect::<Map<_, _>>().into() }

    /// Changed here: a null puts one back. True: something is another now.
    pub fn change(&mut self, patch: &Value) -> bool {
        let was = self.ours.clone();
        for (k, v) in patch.as_object().into_iter().flatten().filter(|(k, _)| self.names.contains(&k.as_str())) { self.ours.insert(k.clone(), v.as_str().map(Into::into)); }
        self.keep(was)
    }
    /// All of the page's, by its own word. `heard`: the last it was told by then.
    pub fn page_said(&mut self, all: &Value, heard: u64) -> bool {
        while self.told.front().is_some_and(|t| t.0 <= heard) {
            let (_, had) = self.told.pop_front().expect("just seen");
            if let Some(page) = &mut self.page { for (k, v) in had { match v { Some(v) => page.insert(k, v), None => page.remove(&k) }; } }
        }
        let now: BTreeMap<String, String> = all.as_object().into_iter().flatten().filter(|(k, _)| self.names.contains(&k.as_str())).filter_map(|(k, v)| Some((k.clone(), v.as_str()?.to_string()))).collect();
        let was = self.ours.clone();
        for name in &self.names {
            let (n, before) = (now.get(*name), self.page.as_ref().map(|p| p.get(*name)));
            // Its first word brings only what isn't known here.
            let its_own = match before { Some(b) => b != n, None => n.is_some() && !self.ours.contains_key(*name) };
            // It is about to hear of a newer one, and takes that.
            if its_own && !self.told.iter().any(|t| t.1.contains_key(*name)) { self.ours.insert((*name).into(), n.cloned()); }
        }
        self.page = Some(now);
        self.keep(was)
    }
    /// For a page that is there: puts these where it keeps them.
    pub fn to_page(&mut self, changed: &Value) -> Value {
        let some: Kept = self.ours.iter().filter(|(k, _)| changed.get(k.as_str()).is_some()).map(|(k, v)| (k.clone(), v.clone())).collect();
        self.nth += 1;
        let out = json!({ "look": some, "nth": self.nth });
        self.told.push_back((self.nth, some));
        out
    }
    /// What was told and not heard so far, once more, as it is now.
    pub fn again(&mut self) -> Option<Value> {
        let names: Map<_, _> = self.told.drain(..).flat_map(|t| t.1).map(|(k, _)| (k, Value::Null)).collect();
        (!names.is_empty()).then(|| self.to_page(&names.into()))
    }
    /// JavaScript that does it as a page starts, before its own.
    pub fn script(&mut self) -> String {
        // It has them all before it says a word, and nothing told to a page before it.
        self.told.clear();
        if let Some(page) = &mut self.page { for (k, v) in &self.ours { match v { Some(v) => page.insert(k.clone(), v.clone()), None => page.remove(k) }; } }
        // No mark in it can end the script, and none is taken for a line end.
        let ours = json!(self.ours).to_string().replace('<', "\\u003c").replace('\u{2028}', "\\u2028").replace('\u{2029}', "\\u2029");
        format!("try {{ for (const [k, v] of Object.entries({ours})) {{ if (v === null) localStorage.removeItem(k); else localStorage.setItem(k, v) }} }} catch {{}}")
    }
    fn keep(&mut self, was: Kept) -> bool {
        if self.ours == was { return false }
        if self.shut { self.shut = woke_base::file::read(&self.file).is_err() }
        if !self.shut { let _ = woke_base::file::keep(&self.file, &serde_json::to_vec(&self.ours).unwrap_or_default()); }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const NAMES: [&str; 3] = ["woke.uiSize", "woke.density", "woke.pinScale"];
    fn folder(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("woke-looks-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }
    fn open(d: &Path) -> Looks { Looks::open(d, NAMES.to_vec()) }

    #[test]
    fn both_sides_change_them_and_neither_undoes_the_other() {
        let d = folder("both");
        std::fs::create_dir_all(d.join("apt-data")).unwrap();
        let brings = |at: i64, size: &str| std::fs::write(d.join(crate::import::LOOKS), json!({ "at": at, "values": { "woke.uiSize": size, "woke.pins": "[]" } }).to_string()).unwrap();
        brings(5, "110");
        let mut l = open(&d);
        assert_eq!(l.all(), json!({ "woke.uiSize": "110" }));
        // The page knows one more.
        assert!(l.page_said(&json!({ "woke.uiSize": "110", "woke.pinScale": "75" }), 0));
        assert!(l.change(&json!({ "woke.uiSize": "120" })) && !l.change(&json!({ "woke.uiSize": "120", "other": "1" })));
        // Said before it heard of that: its size is an old one, its density is new.
        assert!(l.page_said(&json!({ "woke.uiSize": "110", "woke.pinScale": "75", "woke.density": "compact" }), 0));
        assert_eq!(l.all(), json!({ "woke.uiSize": "120", "woke.density": "compact", "woke.pinScale": "75" }));
        let told = l.to_page(&json!({ "woke.uiSize": "120" }));
        assert_eq!(told, json!({ "look": { "woke.uiSize": "120" }, "nth": 1 }));
        // On its way as that was told: the old size once more, and one of its own it is about to lose.
        for size in ["110", "95"] { assert!(!l.page_said(&json!({ "woke.uiSize": size, "woke.pinScale": "75", "woke.density": "compact" }), 0), "{size}") }
        // It has it now, and changes it itself.
        assert!(!l.page_said(&json!({ "woke.uiSize": "120", "woke.pinScale": "75", "woke.density": "compact" }), 1));
        assert!(l.page_said(&json!({ "woke.uiSize": "90", "woke.pinScale": "75" }), 1));
        assert_eq!(l.all(), json!({ "woke.uiSize": "90", "woke.pinScale": "75" }));
        assert_eq!(open(&d).all(), l.all());
        // Today's app taken over once more.
        brings(files::now_ms() as i64 + 5000, "130");
        assert_eq!(open(&d).all(), json!({ "woke.uiSize": "130", "woke.pinScale": "75" }));
        std::fs::remove_dir_all(d).unwrap();
    }
    /// Between a page's start script and the moment it listens.
    #[test]
    fn what_changed_while_a_page_loads_is_told_again() {
        let d = folder("again");
        let mut l = open(&d);
        l.change(&json!({ "woke.uiSize": "110" }));
        l.script();
        assert!(l.again().is_none(), "the script had it");
        for size in ["120", "130"] {
            l.change(&json!({ "woke.uiSize": size }));
            l.to_page(&json!({ "woke.uiSize": size }));
        }
        assert!(!l.page_said(&json!({ "woke.uiSize": "110" }), 0));
        assert_eq!(l.again(), Some(json!({ "look": { "woke.uiSize": "130" }, "nth": 3 })));
        // Heard: from here on its own changes count.
        assert!(!l.page_said(&json!({ "woke.uiSize": "130" }), 3) && l.again().is_none());
        assert!(l.page_said(&json!({ "woke.uiSize": "90" }), 3));
        std::fs::remove_dir_all(d).unwrap();
    }
    #[test]
    fn put_back_with_no_page_stays_put_back() {
        let d = folder("back");
        std::fs::write(d.join(FILE), r#"{"woke.uiSize":"110"}"#).unwrap();
        let mut l = open(&d);
        assert!(l.change(&json!({ "woke.uiSize": null })));
        let mut l = open(&d);
        assert!(l.script().contains(r#"{"woke.uiSize":null}"#), "{}", l.script());
        assert!(!l.page_said(&json!({ "woke.uiSize": "110" }), 0) && l.get("woke.uiSize").is_none());
        // A page can't be led out of the script by a value.
        l.change(&json!({ "woke.density": "</script>" }));
        assert!(!l.script().contains("</script>"));
        std::fs::remove_dir_all(d).unwrap();
    }
}
