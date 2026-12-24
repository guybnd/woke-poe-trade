//! Trades, old offers and deaths: files that hold one list. Ported from
//! main/src/woke/trade-log.ts and death-recap-store.ts.
use super::{Turns, league_name, names, read_file, read_strict_text, write};
use crate::json::{Out, array, fields, rows, string, text, text_to};
use serde::Deserialize;
use serde_json::value::RawValue;
use serde_json::{Value, json};
use std::borrow::Cow;
use std::path::{Path, PathBuf};

pub struct Lists {
    trades: PathBuf,
    offers: PathBuf,
    /// Both games': deaths can still be written after the player changed games.
    deaths: [PathBuf; 2],
    /// Which of them is this game's.
    own: usize,
    writing: Turns,
    writing_deaths: Turns,
}

#[derive(Deserialize)]
struct Head<'a> {
    #[serde(borrow, default)]
    id: Option<&'a RawValue>,
}

#[derive(Deserialize)]
struct Deaths<'a> {
    #[serde(borrow, default)]
    deaths: Option<&'a RawValue>,
    #[serde(borrow, default)]
    runs: Option<&'a RawValue>,
}

/// A file's records with their ids, as the text they are in it.
fn records(file: &str) -> Option<Vec<(Cow<'_, str>, &str)>> {
    Some(rows(file)?.into_iter().filter_map(|r| Some((string(fields::<Head>(r)?.id)?, r.get()))).collect())
}

/// Both lists' text, as today's app answers.
fn both(file: &str) -> Option<String> {
    let of: Deaths = serde_json::from_str(file).ok().filter(|_| file.trim_start().starts_with('{'))?;
    let list = |l: Option<&RawValue>| l.map(RawValue::get).filter(|l| l.starts_with('[')).unwrap_or("[]").to_string();
    Some(format!("{{\"deaths\":{},\"runs\":{}}}", list(of.deaths), list(of.runs)))
}

/// `look` at a file's text, looked through once: when that says None, the file
/// is missing, damaged or odd, and is read with all care. One that can't be
/// read is an error, never empty.
fn read<T>(file: &Path, look: impl Fn(&str) -> Option<T>) -> Result<T, String>
where
    T: Default,
{
    if let Some(t) = read_file(file)?.and_then(|b| String::from_utf8(b).ok())
        && let Some(out) = look(&t)
    {
        return Ok(out);
    }
    Ok(read_strict_text(file)?.and_then(|t| look(&t)).unwrap_or_default())
}

impl Lists {
    pub fn new(dir: &dyn Fn(&str) -> PathBuf, kept: &Path, poe2: bool) -> Self {
        Lists {
            trades: dir("woke-trades"),
            offers: dir("woke-offer-history").join("offers.json"),
            deaths: ["woke-death-recap", "woke-death-recap-poe2"].map(|d| kept.join(d).join("deaths.json")),
            own: usize::from(poe2),
            writing: Turns::default(),
            writing_deaths: Turns::default(),
        }
    }

    fn add(&self, file: &Path, one: &Value) -> Result<(), String> {
        let _one = self.writing.wait();
        let (id, new) = (one["id"].as_str().unwrap_or_default(), text(one));
        let next = read(file, |kept| {
            let mut list = records(kept)?;
            match list.iter_mut().find(|x| x.0 == id) {
                Some(x) => x.1 = &new,
                None => list.push((id.into(), &new)),
            }
            Some(array(list.iter().map(|x| x.1)))
        })?;
        // No file yet, or none that can be used.
        write(file, &if next.is_empty() { array([&*new]) } else { next })
    }

    fn delete(&self, file: &Path, id: &Value) -> Result<(), String> {
        let _one = self.writing.wait();
        let next = read(file, |kept| {
            let mut list = records(kept)?;
            let before = list.len();
            list.retain(|x| Some(&*x.0) != id.as_str());
            Some((list.len() != before).then(|| array(list.iter().map(|x| x.1))))
        })?;
        next.map_or(Ok(()), |t| write(file, &t))
    }

    pub fn answer(&self, op: &str, args: &Value) -> Option<Result<Out, String>> {
        let yes = |r: Result<(), String>| r.map(|_| Out::Value(json!(true)));
        let league = |l: &Value| self.trades.join(format!("{}.json", league_name(l)));
        // The running game's, unless it's said which.
        let deaths = &self.deaths[match args["game"].as_str() { Some("poe1") => 0, Some("poe2") => 1, _ => self.own }];
        Some(match op {
            "offer-history-list" => read(&self.offers, |t| Some(array(records(t)?.iter().map(|x| x.1)))).map(|t| Out::Text(if t.is_empty() { "[]".into() } else { t })),
            "offer-history-add" if !args["offer"]["id"].is_string() => Err("Offer has no id.".into()),
            "offer-history-add" => yes(self.add(&self.offers, &args["offer"])),
            "offer-history-delete" => yes(self.delete(&self.offers, &args["id"])),
            "trades-list" => {
                // One unreadable league doesn't hide the others.
                let files = names(&self.trades).into_iter().filter(|n| n.ends_with(".json"));
                let one = |t: &str| Some(records(t)?.iter().map(|x| x.1).collect::<Vec<_>>().join(","));
                let kept: Vec<String> = files.filter_map(|n| read(&self.trades.join(n), one).ok()).filter(|t| !t.is_empty()).collect();
                Ok(Out::Text(array(kept.iter().map(|t| &**t))))
            }
            "trades-add" if !args["trade"]["id"].is_string() => Err("Trade has no id.".into()),
            "trades-add" => yes(self.add(&league(&args["trade"]["league"]), &args["trade"])),
            "trades-delete" => yes(self.delete(&league(&args["league"]), &args["id"])),
            "death-recap-read" => read(deaths, both).map(|t| Out::Text(if t.is_empty() { both("{}").unwrap_or_default() } else { t })),
            "death-recap-write" if !args["deaths"].is_array() || !args["runs"].is_array() => Err("Deaths history is malformed.".into()),
            "death-recap-write" => {
                let _one = self.writing_deaths.wait();
                let mut out = Vec::with_capacity(1 << 20);
                out.extend(b"{\"deaths\":");
                text_to(&mut out, &args["deaths"]);
                out.extend(b",\"runs\":");
                text_to(&mut out, &args["runs"]);
                out.push(b'}');
                yes(String::from_utf8(out).map_err(|e| e.to_string()).and_then(|t| write(deaths, &t)))
            }
            _ => return None,
        })
    }
}
