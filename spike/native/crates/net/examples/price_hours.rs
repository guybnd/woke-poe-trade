//! The hourly price job: `price_hours <folder> <renderer/public/data> <archive>`. Asks poe.ninja for the
//! newest league's prices of both games, read as the app reads them, and adds them to
//! <folder>/poe1.json and poe2.json (src/prices/hours.rs). tools/price-hours.sh runs it and
//! uploads them. One request every three seconds; the first refusal ends the run, and the next
//! hour tries again.
//!
//! Every price of the hour also goes to <archive>/<game>/<league>/<ms>.json, as the app saves its own
//! (market.rs), and stays for good: past leagues are compared from there.
use serde_json::{Value, json};
use std::path::Path;
use std::process::Command;
use std::time::Duration;
use woke_net::prices::book::{PriceBook, poe1_path};
use woke_net::prices::hours::Hours;
use woke_net::prices::poe2;

const GAP: Duration = Duration::from_secs(3);
/// PoE 1's gems, uniques and what else has many versions are 9,000 of its 10,700 prices, and every player would
/// download them each hour. Their graphs have what the app saves itself.
fn left_out(kind: &str, poe2: bool) -> bool {
    !poe2 && (kind.starts_with("Unique") || matches!(kind, "SkillGem" | "Viscera" | "ForbiddenJewel" | "Corpse" | "IncursionTemple" | "ScryingOrb" | "ShrineBelt" | "Flask"))
}

/// None: it has no such list.
fn get(path: &str) -> Result<Option<String>, String> {
    std::thread::sleep(GAP);
    let out = Command::new("curl").args(["-sS", "--compressed", "--max-time", "30", "-A", "woke-poe-trade", "-w", "\n%{http_code}"]).arg(format!("https://poe.ninja{path}")).output().map_err(|e| e.to_string())?;
    let text = String::from_utf8(out.stdout).map_err(|e| e.to_string())?;
    let (body, status) = text.rsplit_once('\n').unwrap_or(("", ""));
    match status {
        "200" => Ok(Some(body.into())),
        "404" => Ok(None),
        _ => Err(format!("poe.ninja answered {status} to {path} {}", String::from_utf8_lossy(&out.stderr).trim())),
    }
}
fn json(text: &str) -> Result<Value, String> { serde_json::from_str(text).map_err(|e| e.to_string()) }

fn game(folder: &Path, data: &Path, archive: &Path, poe2: bool) -> Result<String, String> {
    let name = if poe2 { "poe2" } else { "poe1" };
    let leagues = json(&get(&format!("/{name}/api/data/index-state"))?.ok_or("no league list")?)?;
    // The newest league is first.
    let league = leagues["economyLeagues"][0]["name"].as_str().ok_or("no league in the list")?.to_string();
    let now = woke_base::time::now_ms() as f64;
    let text = if poe2 {
        let mut answers = vec![];
        for s in poe2::sources(&league, &poe2::read_groups(data)) {
            let got = get(&s.path)?.map(|t| json(&t)).transpose()?;
            answers.push((s, got));
        }
        poe2::overviews(&league, &answers, &mut Default::default(), &mut Default::default(), None, now)?
    } else {
        get(&poe1_path(&league))?.ok_or("no prices")?
    };
    let book = PriceBook::read(text, &league, poe2, now)?;
    let list = book.list();
    if book.not_live || list.items.is_empty() { return Err(format!("no prices of {league}")) }
    // First: an hour that can't be kept fails the run, and the watchdog mails.
    let kept = archive.join(name).join(league.replace('/', "_"));
    let all = json!({ "league": league, "ts": now, "divine": list.divine, "exalt": list.exalt, "items": list.items });
    let part = kept.join("part");
    std::fs::create_dir_all(&kept).and_then(|_| std::fs::write(&part, all.to_string())).and_then(|_| std::fs::rename(&part, kept.join(format!("{now}.json")))).map_err(|e| format!("archive: {e}"))?;
    let file = folder.join(format!("{name}.json"));
    let mut hours = match std::fs::read(&file) { Ok(b) => Hours::read(&b).ok_or(format!("{} is damaged", file.display()))?, Err(_) => Hours::default() };
    let added = hours.add(&league, now, list.items.iter().filter(|i| !left_out(&i.kind, poe2)).map(|i| (i.key(), i.chaos)));
    let new = file.with_extension("new");
    std::fs::write(&new, serde_json::to_vec(&hours).map_err(|e| e.to_string())?).and_then(|_| std::fs::rename(new, &file)).map_err(|e| e.to_string())?;
    Ok(format!("{name}: {league}, {} archived, {} items, {} hours{}", list.items.len(), hours.items.len(), hours.times.len(), if added { "" } else { ", nothing new" }))
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [folder, data, archive] = &args[..] else { panic!("price_hours <folder> <renderer/public/data> <archive>") };
    for poe2 in [true, false] {
        match game(folder.as_ref(), data.as_ref(), archive.as_ref(), poe2) {
            Ok(said) => println!("{said}"),
            Err(why) => { eprintln!("{why}"); std::process::exit(1) }
        }
    }
}
