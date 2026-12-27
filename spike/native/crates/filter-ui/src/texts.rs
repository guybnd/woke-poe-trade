//! What an item's tooltip says, by name: its stack size, what it does and how.
use serde::Deserialize;
use std::collections::HashMap;
use std::path::Path;

#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct Text {
    #[serde(rename = "n")]
    pub stack: Option<u32>,
    #[serde(rename = "d", alias = "text")]
    pub does: String,
    #[serde(rename = "u", alias = "help")]
    pub how: String,
}
#[derive(Default)]
pub struct Texts(HashMap<String, Text>);

impl Texts {
    pub fn load(public: &Path, poe2: bool) -> Texts {
        #[derive(Deserialize)]
        struct Pack { stackables: HashMap<String, Text> }
        let read = |p: &str| std::fs::read(public.join(p)).ok();
        Texts(if poe2 {
            read("data/poe2/item-text.json").and_then(|b| serde_json::from_slice::<Pack>(&b).ok()).map(|p| p.stackables)
        } else {
            read("data/tips/items.json").and_then(|b| serde_json::from_slice(&b).ok())
        }.unwrap_or_default())
    }
    pub fn get(&self, name: &str) -> Option<&Text> { self.0.get(name) }
}
/// The game's markup as plain words: `<tag>{words}`, `[key|words]`, `[words]`.
pub fn plain(text: &str) -> Vec<String> {
    let mut out = String::new();
    let mut key = None;
    let mut tag = false;
    for ch in text.chars() {
        match ch {
            '<' => tag = true,
            '>' if tag => tag = false,
            _ if tag => {}
            '{' | '}' => {}
            '[' => key = Some(out.len()),
            '|' if key.is_some() => out.truncate(key.unwrap_or_default()),
            ']' if key.is_some() => key = None,
            ch => out.push(ch),
        }
    }
    out.lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn markup() {
        assert_eq!(plain("<uniqueitem>{Mageblood}\r\n<corrupted>{Corrupted}"), ["Mageblood", "Corrupted"]);
        assert_eq!(plain("Adds [Chaos|Chaos Damage] to [Rare] items"), ["Adds Chaos Damage to Rare items"]);
    }
}
