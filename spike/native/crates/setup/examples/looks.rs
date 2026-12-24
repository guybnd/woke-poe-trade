//! Reads the page's looks from a made-up copy of today's folder, for
//! goldens/setup/storage.mjs: looks <today's folder> <place for the copy>
use std::path::Path;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let l = woke_setup::storage::bring(Path::new(&a[0]), Path::new(&a[1]));
    let script = woke_setup::storage::script(&serde_json::json!({ "at": 5, "values": l.values }));
    println!("{}", serde_json::json!({ "values": l.values, "problem": l.problem, "script": script, "copyLeft": Path::new(&a[1]).exists() }));
}
