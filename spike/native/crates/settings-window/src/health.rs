//! What the Toolkit's icon warns of: a key on two actions or held by another program, and game
//! files that aren't found. Ported from switchboard/hotkey-health.ts, campaign/log-health.ts and poe2/game-files.ts.
use crate::keys::{all_keys, uses};
use crate::modules;
use serde_json::Value;
use std::sync::Arc;
use woke_options::{Docs, See};
use woke_settings::keys::key_id;

/// Which of the game's files were found.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Files { pub log: bool, pub config: bool }

/// What each key of the icon says, None where all is well. `files`: None until they were looked for.
pub fn problems(settings: &Arc<Value>, poe2: bool, reader: bool, failed: &[String], files: Option<Files>) -> [(&'static str, Option<String>); 3] {
    let wants_log = || if poe2 { modules::needing(settings, true, "log").into_iter().any(|m| !m.opt || reader) } else {
        modules::on(settings, false, "campaign") && settings["widgets"].as_array().into_iter().flatten().any(|w| w["wmType"] == "woke-campaign")
    };
    let log = files.filter(|f| !f.log && wants_log()).map(|_| if poe2 {
        "Path of Exile 2's Client.txt isn't found yet, so the tools that follow your zones and level-ups can't. Start the game, or set it in Settings › Game & league."
    } else { "Client.txt not found, so the campaign tracker can't follow you. Set its path in Settings › Game & league." }.to_string());
    let config = files.filter(|f| poe2 && !f.config).map(|_| "Path of Exile 2's settings file (poe2_production_Config.ini) isn't found, so the overlay can't read your in-game keys or which loot filter the game uses. Set it in Settings › Game & league.".to_string());
    [("hotkeys", hotkeys(settings, poe2, reader, failed)), ("client-log", log), ("game-settings", config)]
}
fn hotkeys(settings: &Arc<Value>, poe2: bool, reader: bool, failed: &[String]) -> Option<String> {
    let docs = Docs { settings: settings.clone(), ..Docs::default() };
    let see = See { docs: &docs, tool: None, poe2 };
    let keys = all_keys(&see, reader);
    let uses = uses(&keys, &see);
    let mut twice: Vec<(String, String)> = vec![];
    for k in keys.iter().filter(|k| !k.off).filter_map(|k| k.whole(&see)) {
        let id = key_id(&k);
        if uses.get(&id).is_some_and(|u| u.len() > 1) && !twice.iter().any(|t| t.0 == id) { twice.push((id, k)) }
    }
    let twice: Vec<String> = twice.into_iter().map(|t| t.1).collect();
    let said: Vec<String> = [("Same key on two actions", &twice[..]), ("Held by another program", failed)].into_iter().filter(|(_, l)| !l.is_empty()).map(|(what, l)| format!("{what}: {}", l.join(", "))).collect();
    (!said.is_empty()).then(|| said.join(". "))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pages::tests::golden;
    use serde_json::json;

    #[test]
    fn says_what_is_wrong_and_no_more() {
        for poe2 in [false, true] {
            let base = golden(poe2).base;
            let of = |s: &Value, failed: &[&str], files| problems(&Arc::new(s.clone()), poe2, false, &failed.iter().map(|k| k.to_string()).collect::<Vec<_>>(), files).map(|p| p.1);
            let all = Some(Files { log: true, config: true });
            assert_eq!(of(&base, &[], all), [None, None, None], "a new player");
            let none = Some(Files { log: false, config: false });
            let [_, log, config] = of(&base, &[], none);
            assert!(log.is_some_and(|l| l.contains("Client.txt")) && config.is_some() == poe2);
            assert_eq!(of(&base, &[], None), [None, None, None], "not looked for yet");
            // The same key written the other way round, on two chat commands.
            let mut two = base.clone();
            two["commands"] = json!([{ "text": "/a", "hotkey": "Ctrl + Alt + F9", "send": true }, { "text": "/b", "hotkey": "Alt + Ctrl + F9", "send": true }]);
            assert_eq!(of(&two, &["F5", "F6"], all)[0].as_deref(), Some("Same key on two actions: Ctrl + Alt + F9. Held by another program: F5, F6"));
            // Nobody reads the log.
            let mut off = base.clone();
            off["woke"]["off"] = crate::data::Data::of(poe2).modules.iter().map(|m| m.id.clone()).collect();
            assert_eq!(of(&off, &[], none)[1], None);
        }
    }
}
