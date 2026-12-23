//! How long one check takes: `cargo test -p woke-price --test timing -- --ignored --nocapture`.
#[allow(dead_code)]
mod saved;

use std::path::Path;
use std::time::{Duration, Instant};
use woke_core::{Game, GameData};
use woke_price::actions::{Edits, Panel, Tiers};
use woke_price::tables::Tables;
use woke_price::trade::search_body;
use woke_price::*;

fn best(mut f: impl FnMut()) -> Duration {
    (0..20).map(|_| { let t = Instant::now(); f(); t.elapsed() }).min().unwrap_or_default()
}

#[test]
#[ignore = "a measurement, not a check"]
fn slowest_items() {
    let native = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().find(|p| p.join("goldens").is_dir()).expect("spike folder").to_path_buf();
    let public = native.join("../../renderer/public");
    println!("debug assertions: {}", cfg!(debug_assertions));
    for (game, name) in [(Game::Poe1, "price-poe1"), (Game::Poe2, "price-poe2")] {
        let data = GameData::load(&public, game).expect("game data");
        let tables = Tables::load(&public.join("data"), game).expect("tables");
        let t = Instant::now();
        let tiers = Tiers::load(&public.join("data"), game).expect("tiers");
        println!("{name}: tier tables read in {:.1?}", t.elapsed());
        let options = Options::new("Standard");
        let mut all = Vec::new();
        for g in saved::lines(&native.join(format!("goldens/price/{name}.ndjson.gz"))) {
            let Some(item) = saved::read(&data, &g) else { continue };
            let check = || -> Result<(), Error> {
                let made = create_presets(&data, &tables, &item, &options)?;
                let open = made.presets.iter().find(|p| p.id == made.active).unwrap_or(&made.presets[0]);
                search_body(&data, &open.filters, &open.stats)?;
                Ok(())
            };
            if check().is_ok() { all.push((best(|| { let _ = check(); }), g["id"].to_string(), item)) }
        }
        all.sort_by_key(|a| a.0);
        println!("  presets and body, {} items: median {:.1?}", all.len(), all[all.len() / 2].0);
        for (time, id, item) in all.iter().rev().take(3) {
            let mut made = create_presets(&data, &tables, item, &options).expect("presets");
            let mut edits = Edits::new(&made);
            let preset = made.presets.iter_mut().max_by_key(|p| p.stats.len()).expect("a preset");
            let ids: Vec<RowId> = preset.stats.iter().map(|s| s.head().id).collect();
            let p = Panel::open(&data, &tables, Some(&tiers), item, preset, &mut edits);
            let menus = best(|| ids.iter().for_each(|id| { p.menu(*id); }));
            println!("  {time:.1?}  {id}; all {} rows' menus {menus:.1?}", ids.len());
        }
    }
}
