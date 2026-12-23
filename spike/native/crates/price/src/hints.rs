//! Tips that teach a hidden gesture (TypeScript's shared/hints.ts): each shows in
//! a few overlay opens, and never again once closed or once you did what it says.
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;

pub const MOD_KEYS: &str = "price-check-mod-keys";
const SHOWS: u32 = 3;

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct State { shows: BTreeMap<String, u32>, done: Vec<String> }

/// The file both games share. Read again each time: the other game may have written it.
pub struct Hints(PathBuf);
impl Hints {
    pub fn at(file: PathBuf) -> Hints { Hints(file) }
    fn read(&self) -> State {
        std::fs::read(&self.0).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
    }
    fn write(&self, s: &State) {
        if let Some(dir) = self.0.parent() { let _ = std::fs::create_dir_all(dir); }
        if let Ok(b) = serde_json::to_vec(s) { let _ = std::fs::write(&self.0, b); }
    }
    /// Whether the tip may show in this overlay open, counting it if so.
    pub fn take(&self, id: &str) -> bool {
        let mut s = self.read();
        let shown = s.shows.get(id).copied().unwrap_or(0);
        if shown >= SHOWS || s.done.iter().any(|d| d == id) { return false }
        s.shows.insert(id.into(), shown + 1);
        self.write(&s);
        true
    }
    pub fn retire(&self, id: &str) {
        let mut s = self.read();
        if s.done.iter().any(|d| d == id) { return }
        s.done.push(id.into());
        self.write(&s);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_opens_or_until_used() {
        let dir = std::env::temp_dir().join(format!("woke-hints-{}", std::process::id()));
        let hints = Hints::at(dir.join("hints.json"));
        assert_eq!([(); 5].map(|_| hints.take("a")), [true, true, true, false, false]);
        assert!(hints.take("b"));
        Hints::at(dir.join("hints.json")).retire("b");
        assert!(!hints.take("b"));
        std::fs::remove_dir_all(dir).unwrap();
    }
}
