//! What a start of the app does with today's app's folder, without the app: `first_start <kept> <AppData>`.
//! The steps of `today` in crates/app/src/host.rs, in their order. Its log lines come out as they are, and
//! last a line `{"problem": .., "note": ..}` with what the overlay would show. For tools/test/fake/import.mjs.
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::Arc;
use woke_net::prices::poe2::DaysStore;
use woke_setup::{Desk, Places, Setup, catch_up, filter_again, poe_re, storage, takeover};

struct Quiet;
impl Desk for Quiet {
    fn places(&self) -> Places {
        Places::default()
    }
    fn version(&self) -> String {
        "0".into()
    }
}

fn main() {
    let mut args = std::env::args_os().skip(1).map(PathBuf::from);
    let (Some(kept), Some(app_data)) = (args.next(), args.next()) else { panic!("first_start <kept> <AppData>") };
    let setup = Setup::new(&kept, Arc::new(Quiet), Arc::new(|_: &str, _: Value| {}));
    let days = |all: &serde_json::Map<String, Value>| DaysStore(&kept).take_over(all.iter().filter_map(|(k, v)| Some((k.strip_prefix(storage::DAYS)?, v.as_str()?))));
    let source = || takeover::source(&app_data);
    let first = takeover::at_start(&setup, &kept, source);
    catch_up::older(&kept);
    match first {
        Some((said, over)) => {
            if over {
                days(&setup.page_storage());
                catch_up::done(&kept);
            }
            println!("{said}");
        }
        None => {
            if let Some(a) = catch_up::once(&kept, source) {
                let left = if a.left.is_empty() { String::new() } else { format!("; couldn't read or write now: {}", a.left.join(", ")) };
                println!("Added from the app you had: {} files, {} entries, {} leagues' daily prices{left}", a.files, a.entries, days(&a.days));
            }
        }
    }
    let tables = |g| woke_loot::GameTables::load(&PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../../renderer"), g).ok();
    for said in filter_again::once(&kept, source, tables) {
        println!("{said}");
    }
    for said in poe_re::once(&kept, source) {
        println!("{said}");
    }
    let note = catch_up::note(&kept);
    if let Some(n) = &note {
        println!("{} {}", n.short, n.long.replace('\n', " "));
    }
    let problem = takeover::problem(&kept).filter(|p| !p.closed).map(|p| json!({ "why": p.why, "partly": p.partly }));
    println!("{}", json!({ "problem": problem, "note": note.map(|n| n.short) }));
}
