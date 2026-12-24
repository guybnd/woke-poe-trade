//! Trades, old offers and deaths: files that hold one list. Ported from
//! main/src/woke/trade-log.ts and death-recap-store.ts.
use super::{league_name, names, read_strict_text, write};
use crate::json::{Out, array, fields, rows, string, text};
use serde::Deserialize;
use serde_json::value::RawValue;
use serde_json::{Value, json};
use std::borrow::Cow;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

pub struct Lists {
    trades: PathBuf,
    offers: PathBuf,
    deaths: PathBuf,
    writing: Mutex<()>,
    writing_deaths: Mutex<()>,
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
fn records(file: &str) -> Vec<(Cow<'_, str>, &str)> {
    rows(file).unwrap_or_default().into_iter().filter_map(|r| Some((string(fields::<Head>(r)?.id)?, r.get()))).collect()
}

/// A file as it is. One that can't be read is an error, never empty.
fn read(file: &Path) -> Result<String, String> {
    Ok(read_strict_text(file)?.unwrap_or_default())
}

impl Lists {
    pub fn new(dir: &dyn Fn(&str) -> PathBuf) -> Self {
        Lists {
            trades: dir("woke-trades"),
            offers: dir("woke-offer-history").join("offers.json"),
            deaths: dir("woke-death-recap").join("deaths.json"),
            writing: Mutex::default(),
            writing_deaths: Mutex::default(),
        }
    }

    fn add(&self, file: &Path, one: &Value) -> Result<(), String> {
        let _one = self.writing.lock().unwrap();
        let (kept, id, new) = (read(file)?, one["id"].as_str().unwrap_or_default(), text(one));
        let mut list = records(&kept);
        match list.iter_mut().find(|x| x.0 == id) {
            Some(x) => x.1 = &new,
            None => list.push((id.into(), &new)),
        }
        write(file, &array(list.iter().map(|x| x.1)))
    }

    fn delete(&self, file: &Path, id: &Value) -> Result<(), String> {
        let _one = self.writing.lock().unwrap();
        let kept = read(file)?;
        let mut list = records(&kept);
        let before = list.len();
        list.retain(|x| Some(&*x.0) != id.as_str());
        if list.len() == before { Ok(()) } else { write(file, &array(list.iter().map(|x| x.1))) }
    }

    pub fn answer(&self, op: &str, args: &Value) -> Option<Result<Out, String>> {
        let yes = |r: Result<(), String>| r.map(|_| Out::Value(json!(true)));
        let league = |l: &Value| self.trades.join(format!("{}.json", league_name(l)));
        Some(match op {
            "offer-history-list" => read(&self.offers).map(|t| Out::Text(array(records(&t).iter().map(|x| x.1)))),
            "offer-history-add" if !args["offer"]["id"].is_string() => Err("Offer has no id.".into()),
            "offer-history-add" => yes(self.add(&self.offers, &args["offer"])),
            "offer-history-delete" => yes(self.delete(&self.offers, &args["id"])),
            "trades-list" => {
                // One unreadable league doesn't hide the others.
                let files = names(&self.trades).into_iter().filter(|n| n.ends_with(".json"));
                let kept: Vec<String> = files.filter_map(|n| read(&self.trades.join(n)).ok()).collect();
                Ok(Out::Text(array(kept.iter().flat_map(|t| records(t)).map(|x| x.1))))
            }
            "trades-add" if !args["trade"]["id"].is_string() => Err("Trade has no id.".into()),
            "trades-add" => yes(self.add(&league(&args["trade"]["league"]), &args["trade"])),
            "trades-delete" => yes(self.delete(&league(&args["league"]), &args["id"])),
            "death-recap-read" => read(&self.deaths).map(|t| {
                let saved = serde_json::from_str(&t).ok().and_then(fields::<Deaths>);
                let list = |l: Option<&RawValue>| l.map(RawValue::get).filter(|l| l.starts_with('[')).unwrap_or("[]").to_string();
                let (deaths, runs) = saved.map_or((None, None), |s| (s.deaths, s.runs));
                Out::Text(format!("{{\"deaths\":{},\"runs\":{}}}", list(deaths), list(runs)))
            }),
            "death-recap-write" if !args["deaths"].is_array() || !args["runs"].is_array() => Err("Deaths history is malformed.".into()),
            "death-recap-write" => {
                let _one = self.writing_deaths.lock().unwrap();
                yes(write(&self.deaths, &format!("{{\"deaths\":{},\"runs\":{}}}", text(&args["deaths"]), text(&args["runs"]))))
            }
            _ => return None,
        })
    }
}
