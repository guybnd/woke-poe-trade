//! One game's items, stats and wording. The ndjson files stay as text; a small
//! table of hashes finds a line, and only that line is parsed, when asked for.

pub mod client_strings;
#[rustfmt::skip] // generated
mod client_strings_gen;
mod index;
mod types;

pub use client_strings_gen::ClientStrings;
pub use types::*;

use index::Index;
use memchr::{memchr, memmem, memrchr};
use regex::Regex;
use serde::Deserialize;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};
use std::{fmt, fs, io};

const NO_ART: &str = "%NOT_FOUND%";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Game {
    Poe1,
    Poe2,
}

#[derive(Debug)]
pub enum DataError {
    Read(PathBuf, io::Error),
    Json(serde_json::Error),
    Pattern(regex::Error),
}
impl fmt::Display for DataError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            DataError::Read(path, e) => write!(f, "Could not read {}: {e}", path.display()),
            DataError::Json(e) => write!(f, "Broken game data: {e}"),
            DataError::Pattern(e) => write!(f, "Broken pattern: {e}"),
        }
    }
}
impl std::error::Error for DataError {}
impl From<serde_json::Error> for DataError {
    fn from(e: serde_json::Error) -> Self {
        DataError::Json(e)
    }
}

/// Everything the reader and the price check look up for one game. Never
/// changes after loading, so an `Arc<GameData>` can be shared between threads.
pub struct GameData {
    pub game: Game,
    pub strings: &'static ClientStrings,
    pub(crate) modifier_line: Regex,
    items: Box<str>,
    items_by_name: Index,
    items_by_ref: Index,
    stats: Box<str>,
    stats_by_ref: Index,
    stats_by_match: Index,
    /// images/poe2-art/files.json as it is: the pictures the app ships.
    local_art: Box<str>,
    drops: Box<str>,
    drops_read: OnceLock<Vec<DropEntry>>,
}

impl GameData {
    /// Reads a game's English data. `public` is the renderer's public folder,
    /// the one with `data` and `images` in it.
    pub fn load(public: &Path, game: Game) -> Result<GameData, DataError> {
        let read = |path: &str| {
            let path = public.join(path);
            fs::read_to_string(&path).map_err(|e| DataError::Read(path, e))
        };
        let dir = match game {
            Game::Poe1 => "data/en",
            Game::Poe2 => "data/poe2/en",
        };
        let mut data = GameData::from_text(
            game,
            read(&format!("{dir}/items.ndjson"))?,
            read(&format!("{dir}/stats.ndjson"))?,
        )?;
        match game {
            // PoE 2 names can be the same as PoE 1's, so PoE 2 has no drop groups.
            Game::Poe1 => data.drops = read("data/item-drop.json")?.into(),
            Game::Poe2 => {
                data.local_art = read("images/poe2-art/files.json").unwrap_or_default().into();
            }
        }
        Ok(data)
    }

    /// From the two files' text, as the app gets them when it downloads newer data.
    pub fn from_text(game: Game, items: String, stats: String) -> Result<GameData, DataError> {
        let strings = match game {
            Game::Poe1 => &client_strings_gen::POE1,
            Game::Poe2 => &client_strings_gen::POE2,
        };
        let (items_by_name, items_by_ref) = index::of_items(&items)?;
        let (stats_by_ref, stats_by_match) = index::of_stats(&stats)?;
        Ok(GameData {
            game,
            strings,
            modifier_line: Regex::new(strings.modifier_line.source().unwrap_or_default())
                .map_err(DataError::Pattern)?,
            items: items.into(),
            items_by_name,
            items_by_ref,
            stats: stats.into(),
            stats_by_ref,
            stats_by_match,
            local_art: Box::default(),
            drops: Box::default(),
            drops_read: OnceLock::new(),
        })
    }

    pub fn is_poe2(&self) -> bool {
        self.game == Game::Poe2
    }

    /// What this holds on the heap, without the one compiled pattern.
    pub fn heap_bytes(&self) -> usize {
        self.items.len()
            + self.stats.len()
            + self.local_art.len()
            + self.drops.len()
            + [&self.items_by_name, &self.items_by_ref, &self.stats_by_ref, &self.stats_by_match]
                .iter()
                .map(|i| i.bytes())
                .sum::<usize>()
    }

    // ------------------------------------------------------------ items

    /// Items by their shown name (`ITEM_BY_TRANSLATED`).
    pub fn items_by_name(&self, ns: Namespace, name: &str) -> Option<Vec<Arc<BaseType>>> {
        self.find_items(&self.items_by_name, ns, name, |item| &item.name)
    }

    /// Items by their reference name (`ITEM_BY_REF`).
    pub fn items_by_ref(&self, ns: Namespace, name: &str) -> Option<Vec<Arc<BaseType>>> {
        self.find_items(&self.items_by_ref, ns, name, |item| &item.ref_name)
    }

    fn find_items(
        &self,
        index: &Index,
        ns: Namespace,
        name: &str,
        prop: impl Fn(&BaseType) -> &String,
    ) -> Option<Vec<Arc<BaseType>>> {
        let mut start = index.find(index::hash_item(ns.as_str(), name))?;
        let mut out = Vec::new();
        while start < self.items.len() {
            let line = line_at(&self.items, start);
            let Some(item) = self.read_item(line) else { break };
            if item.namespace != ns || prop(&item) != name {
                break;
            }
            // PoE 2's data repeats some bases (two Ornate Bucklers with
            // different Evasion); the reader picks the one that fits the copy.
            let only = item.disc.is_none() && item.unique.is_none() && !self.is_poe2();
            out.push(Arc::new(item));
            if only {
                break;
            }
            start += line.len() + 1;
        }
        Some(out)
    }

    fn read_item(&self, line: &str) -> Option<BaseType> {
        serde_json::from_str(line).ok().map(|item| self.with_art(item))
    }

    /// Fills in art for an item the data has none for: the picture shipped with
    /// the app (PoE 2), else for a unique its base's.
    fn with_art(&self, mut item: BaseType) -> BaseType {
        if item.icon != NO_ART {
            return item;
        }
        if let Some(art) = &item.local_art
            && let Some(file) = art.strip_prefix("/images/poe2-art/")
            && self.local_art.contains(&format!("\"{file}\""))
        {
            item.icon.clone_from(art);
            return item;
        }
        if item.namespace == Namespace::Unique
            && let Some(unique) = &item.unique
            && let Some(bases) = self.items_by_ref(Namespace::Item, &unique.base)
            && let Some(base) = bases.iter().find(|b| b.icon != NO_ART)
            && !base.icon.is_empty()
        {
            item.icon.clone_from(&base.icon);
            item.art_from_base = Some(true);
        }
        item
    }

    /// Every item whose line has all these texts (`ITEMS_ITERATOR`), without
    /// those the game dropped.
    pub fn items<'a>(&'a self, includes: &'a str, and: &'a [&'a str]) -> impl Iterator<Item = BaseType> + 'a {
        find_lines(&self.items, includes, and)
            .filter_map(|line| self.read_item(line))
            .filter(|item| item.gone != Some(true))
    }

    /// Which items drop together (PoE 1's item-drop.json), read when first asked for.
    pub fn item_drops(&self) -> &[DropEntry] {
        self.drops_read.get_or_init(|| serde_json::from_str(&self.drops).unwrap_or_default())
    }

    // ------------------------------------------------------------ stats

    /// `STAT_BY_REF_V2`
    pub fn stat_by_ref(&self, text: &str) -> Option<StatOrGroup> {
        read_stat(line_at(&self.stats, self.stats_by_ref.find(index::hash(text))?))
    }

    /// `STAT_BY_MATCH_STR_V2`
    pub fn stat_or_group_by_match(&self, text: &str) -> Option<StatOrGroup> {
        let found = read_stat(line_at(&self.stats, self.stats_by_match.find(index::hash(text))?))?;
        // Another text can have the same hash.
        found.stats().iter().any(|s| s.matcher(text).is_some()).then_some(found)
    }

    /// `STAT_BY_MATCH_STR`: the one stat with this wording, and the wording.
    pub fn stat_by_match(&self, text: &str) -> Option<(Arc<Stat>, StatMatcher)> {
        let found = self.stat_or_group_by_match(text)?;
        let mut stats = found.into_stats().into_iter().filter(|s| s.matcher(text).is_some());
        let stat = stats.next()?;
        if stats.next().is_some() {
            return None;
        }
        let matcher = stat.matcher(text)?.clone();
        Some((Arc::new(stat), matcher))
    }

    /// `pseudoStatByRef`
    pub fn pseudo_stat_by_ref(&self, text: &str) -> Option<Stat> {
        match self.stat_by_ref(text)? {
            StatOrGroup::Group(group) => {
                group.stats.into_iter().find(|s| s.ref_ == text && s.trade.ids.has("pseudo"))
            }
            // PoE 2 has plain stats of the same wording, which aren't pseudo stats.
            StatOrGroup::Stat(stat) if self.is_poe2() && !stat.trade.ids.has("pseudo") => None,
            StatOrGroup::Stat(stat) => Some(*stat),
        }
    }

    /// Every stat whose line has all these texts (`STATS_ITERATOR`). A group's
    /// line gives all its stats.
    pub fn stats<'a>(&'a self, includes: &'a str, and: &'a [&'a str]) -> impl Iterator<Item = Stat> + 'a {
        find_lines(&self.stats, includes, and).filter_map(read_stat).flat_map(StatOrGroup::into_stats)
    }
}

fn read_stat(line: &str) -> Option<StatOrGroup> {
    #[derive(Deserialize)]
    struct Group {
        resolve: StatGroupResolver,
        stats: Vec<Stat>,
    }
    if !line.starts_with(r#"{"ref""#)
        && let Ok(Group { resolve, stats }) = serde_json::from_str(line)
    {
        let stats = stats.into_iter().map(Stat::current).collect();
        return Some(StatOrGroup::Group(StatGroup { resolve, stats }));
    }
    let stat: Stat = serde_json::from_str(line).ok()?;
    Some(StatOrGroup::Stat(Box::new(stat.current())))
}

/// The line that starts here, without its line break (a CR stays; JSON allows it).
fn line_at(text: &str, start: usize) -> &str {
    let rest = &text[start..];
    &rest[..memchr(b'\n', rest.as_bytes()).unwrap_or(rest.len())]
}

fn find_lines<'a>(text: &'a str, includes: &'a str, and: &'a [&'a str]) -> impl Iterator<Item = &'a str> {
    let finder = memmem::Finder::new(includes);
    let mut start = 0;
    std::iter::from_fn(move || {
        while start < text.len() {
            let at = start + finder.find(&text.as_bytes()[start..])?;
            let from = memrchr(b'\n', &text.as_bytes()[..at]).map_or(0, |i| i + 1);
            let line = line_at(text, from);
            start = from + line.len() + 1;
            if and.iter().all(|s| line.contains(s)) {
                return Some(line);
            }
        }
        None
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    fn public() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../renderer/public")
    }

    /// 1 and 1.0 are the same number in JavaScript.
    fn same(a: &Value, b: &Value) -> bool {
        match (a, b) {
            (Value::Number(a), Value::Number(b)) => a.as_f64() == b.as_f64(),
            (Value::Array(a), Value::Array(b)) => a.len() == b.len() && a.iter().zip(b).all(|(a, b)| same(a, b)),
            (Value::Object(a), Value::Object(b)) => {
                a.len() == b.len() && a.iter().all(|(k, v)| b.get(k).is_some_and(|w| same(v, w)))
            }
            _ => a == b,
        }
    }

    /// The types keep every field the files have.
    #[test]
    fn every_line_survives_its_type() {
        for game in [Game::Poe1, Game::Poe2] {
            let data = GameData::load(&public(), game).unwrap();
            for line in data.items.lines() {
                let item: BaseType = serde_json::from_str(line).unwrap_or_else(|e| panic!("{e}: {line}"));
                let want: Value = serde_json::from_str(line).unwrap();
                assert!(same(&serde_json::to_value(&item).unwrap(), &want), "{line}");
            }
            for line in data.stats.lines() {
                let read = read_stat(line).unwrap_or_else(|| panic!("{line}"));
                let mut want: Value = serde_json::from_str(line).unwrap();
                if let Some(Value::Object(now)) = want.as_object_mut().unwrap().remove("now") {
                    for (key, value) in now {
                        if key == "inverted" {
                            want["trade"][key] = value;
                        } else {
                            want[key] = value;
                        }
                    }
                }
                assert!(same(&serde_json::to_value(&read).unwrap(), &want), "{line}");
            }
        }
    }

    #[test]
    fn lists_leave_out_what_the_game_dropped() {
        let data = GameData::load(&public(), Game::Poe2).unwrap();
        let gone = data.items.lines().filter(|l| l.contains(r#""gone":true"#)).count();
        assert!(gone > 0);
        assert_eq!(data.items("", &[]).count(), data.items.lines().count() - gone);
        let poe1 = GameData::load(&public(), Game::Poe1).unwrap();
        assert!(!poe1.item_drops().is_empty());
        assert!(poe1.pseudo_stat_by_ref("+#% total Elemental Resistance").is_some());
    }
}
