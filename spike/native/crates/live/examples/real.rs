//! The real thing, by hand: an app with older data asks GitHub, and how long
//! each step takes. `real <public folder> <kept folder> <poe1|poe2> [item file...]`.
//! Uses curl: the app's own connection is Windows'. Changes nothing online.
use std::path::Path;
use std::sync::Arc;
use std::time::Instant;
use woke_core::{Game, GameData, parse};
use woke_live::Sets;
use woke_net::http::Response;
use woke_price::filters::{Options, create_presets};
use woke_price::tables::Tables;

fn load(root: &Path, game: Game) -> (GameData, Tables) { (GameData::load(root, game).expect("data"), Tables::load(&root.join("data"), game).expect("tables")) }
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let (own, kept, game) = (Path::new(&a[0]), Path::new(&a[1]), if a[2] == "poe2" { Game::Poe2 } else { Game::Poe1 });
    let sets = Sets::new(own, kept, Arc::new(|r| {
        let out = std::process::Command::new("curl").args(["-s", "-w", "%{http_code}", &format!("https://{}{}", r.host, r.path)]).output().map_err(|e| e.to_string())?;
        let (body, code) = out.stdout.split_at(out.stdout.len().saturating_sub(3));
        println!("  asked {} : {} bytes", r.path.rsplit("/data/").next().unwrap_or(""), body.len());
        Ok(Response { status: String::from_utf8_lossy(code).parse().unwrap_or(0), body: body.to_vec(), ..Default::default() })
    }));
    let time = |what: &str, f: &mut dyn FnMut()| {
        let mut all: Vec<f64> = (0..15).map(|_| { let t = Instant::now(); f(); t.elapsed().as_secs_f64() * 1000. }).collect();
        all.sort_by(f64::total_cmp);
        println!("{what}: middle {:.1} ms, slowest {:.1} ms", all[7], all[14]);
    };
    let show = |root: &Path| for file in &a[3..] {
        let (data, tables) = load(root, game);
        let text = std::fs::read_to_string(file).expect("item").replace('\r', "");
        println!("  {}: {}", file.rsplit('/').next().unwrap_or(""), match parse(&data, &text) {
            Err(e) => format!("not read, {}", e.as_str()),
            Ok(i) => match create_presets(&data, &tables, &i, &Options::new("Standard")) { Ok(p) => format!("{}, {} rows", i.info.ref_name, p.presets.iter().map(|p| p.stats.len()).sum::<usize>()), Err(e) => format!("{}: {e}", i.info.ref_name) },
        });
    };
    println!("the app's own data, version {}", sets.own_version());
    show(own);
    time("start before (own data, no look for newer)", &mut || drop(load(own, game)));
    time("look for a set, none there", &mut || drop(sets.now(game)));
    let t = Instant::now();
    println!("download: {:?} in {:.0} ms", sets.download(game), t.elapsed().as_secs_f64() * 1000.);
    let t = Instant::now();
    let set = sets.fresh(game, sets.now(game).map(|s| s.version));
    println!("made and tried out in {:.0} ms: {set:?}", t.elapsed().as_secs_f64() * 1000.);
    let Some(set) = sets.now(game) else { return println!("no set") };
    show(&set.root);
    time("look for a set, one there", &mut || drop(sets.now(game)));
    // In turns, so a busy PC is as busy for both.
    let (mut before, mut after) = (vec![], vec![]);
    for _ in 0..60 {
        let t = Instant::now();
        drop(load(own, game));
        before.push(t.elapsed().as_secs_f64() * 1000.);
        let t = Instant::now();
        let s = sets.now(game).unwrap();
        drop(load(&s.root, game));
        after.push(t.elapsed().as_secs_f64() * 1000.);
    }
    for (what, all) in [("start before, in turns", &mut before), ("start after, in turns", &mut after)] {
        all.sort_by(f64::total_cmp);
        println!("{what}: fastest {:.1} ms, middle {:.1} ms", all[0], all[30]);
    }
    time("every file read and hashed (once a run, in the background)", &mut || assert!(sets.is_sound(&set)));
}
