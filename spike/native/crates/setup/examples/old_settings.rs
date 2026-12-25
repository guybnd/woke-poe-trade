//! What a start of the app does with its own settings file, without the app: `old_settings <kept> <poe1|poe2>`.
//! First a line with what the overlay would say of them, then one for each line it is given: `tick` changes a
//! setting, `poe1` and `poe2` are a game's window. For tools/test/fake/old-settings.mjs.
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::Arc;
use woke_setup::{Desk, Game, Places, Setup};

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
    let mut args = std::env::args().skip(1);
    let (Some(kept), Some(game)) = (args.next(), args.next()) else { panic!("old_settings <kept> <game>") };
    let game_of = |s: &str| if s == "poe2" { Game::Poe2 } else { Game::Poe1 };
    let setup = Setup::new(&PathBuf::from(kept), Arc::new(Quiet), Arc::new(|_: &str, _: Value| {}));
    setup.start(&[game_of(&game)]);
    setup.settings();
    println!("{}", json!(setup.notice()));
    for line in std::io::stdin().lines().map_while(Result::ok) {
        if line == "tick" {
            setup.edit(|v| {
                let w = v["widgets"].as_array_mut().and_then(|l| l.iter_mut().find(|w| w["wmType"] == "price-check")).expect("a price check");
                w["wokeTickPrefs"] = json!({ "made up": "off" });
            });
        } else {
            setup.playing(game_of(&line));
        }
        setup.store_flushed();
        println!("done");
    }
}
