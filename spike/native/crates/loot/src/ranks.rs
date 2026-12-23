//! Which gear bases are worth most (base-ranks.ts) and the facts about them
//! the copied text doesn't show (base-facts.ts).

use crate::{Str, tables_gen as t, tuning::Game};
use serde::Deserialize;
use std::collections::HashMap;
use std::io::{Error, Result};
use std::path::Path;

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct Ranks {
    pub x1: Vec<Str>,
    pub x2: Vec<Str>,
    pub r1: Vec<Str>,
    pub r2: Vec<Str>,
    pub r3: Vec<Str>,
    r4: Vec<Str>,
    j1: Vec<Str>,
    j2: Vec<Str>,
    j3: Vec<Str>,
    j4: Vec<Str>,
}

/// Name to (drop level, width, height), in the table's own order.
pub struct BaseFacts {
    list: Vec<(Str, (u16, u16, u16))>,
    at: HashMap<Str, u32>,
}
impl BaseFacts {
    fn new(list: Vec<(Str, (u16, u16, u16))>) -> BaseFacts {
        let at = list.iter().enumerate().map(|(i, (n, _))| (n.clone(), i as u32)).collect();
        BaseFacts { list, at }
    }
    pub fn get(&self, name: &str) -> Option<(u16, u16, u16)> {
        self.at.get(name).map(|i| self.list[*i as usize].1)
    }
    pub fn names(&self) -> impl Iterator<Item = &Str> {
        self.list.iter().map(|x| &x.0)
    }
}

pub fn json<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T> {
    serde_json::from_str(&std::fs::read_to_string(path).map_err(|e| Error::new(e.kind(), format!("{}: {e}", path.display())))?).map_err(|e| Error::other(format!("{}: {e}", path.display())))
}

/// `dir`: the app's loot-filter source folder, whose JSON tables are read as they are.
pub fn load(dir: &Path, game: Game) -> Result<(Ranks, BaseFacts)> {
    if game == Game::Poe1 {
        return Ok((json(&dir.join("base-ranks.json"))?, BaseFacts::new(t::BASE_FACTS.to_vec())));
    }
    let mut r: Ranks = json(&dir.join("poe2/shadow/base-ranks2.json"))?;
    r.r1.append(&mut r.j1);
    r.r2.append(&mut r.j2);
    r.r3.append(&mut r.r4);
    r.r3.append(&mut r.j3);
    r.r3.append(&mut r.j4);
    #[derive(Deserialize)]
    struct Fresh {
        bases: Vec<Str>,
    }
    let fresh: Fresh = json(&dir.join("poe2/shadow/new-bases10.json"))?;
    let ranked: std::collections::HashSet<Str> = [&r.x1, &r.x2, &r.r1, &r.r2, &r.r3].into_iter().flatten().cloned().collect();
    r.r3.extend(fresh.bases.into_iter().filter(|b| !ranked.contains(b)));
    let facts: serde_json::Map<String, serde_json::Value> = json(&dir.join("poe2/base-facts2.json"))?;
    let mut list = Vec::with_capacity(facts.len());
    for (k, v) in facts {
        let f: (u16, u16, u16) = serde_json::from_value(v).map_err(Error::other)?;
        list.push((Str::from(k), f));
    }
    Ok((r, BaseFacts::new(list)))
}
