//! What the pages say of the loot filter, which has files of its own: PoB
//! builds' Filter tab switches its build rules, Settings names the file it saves
//! to, and Ctrl + Space and the hotkey list ask whether there is one.
use serde_json::{Value, json};
use woke_loot::build_rules::Switches;

/// Makes the page's copy what the filter has. The rules to take over first, if
/// the page changed them: `native` keeps what was last written here, so what
/// differs from it is yours. `None`: nothing to write.
pub fn meet(w: &mut Value, poe2: bool, now: &Switches, file: &str) -> (Option<Switches>, bool) {
    let here = if poe2 { "poe2" } else { "poe1" };
    let ours: Switches = serde_json::from_value(w["native"][here]["buildRules"].clone()).unwrap_or_default();
    // The other game's fields lie apart (swap-game-fields.ts).
    let mine = if w["fieldsGame"].as_str().unwrap_or("poe1") == here { Some(&mut *w) } else { w.get_mut("byGame").and_then(|b| b.get_mut(here)) };
    let Some(mine) = mine.filter(|m| m.is_object()) else { return (None, false) };
    let page: Option<Switches> = serde_json::from_value(mine["buildRules"].clone()).ok();
    let taken = page.filter(|p| *p != ours && p != now);
    let rules = taken.as_ref().unwrap_or(now);
    let (kept, said) = (json!(rules), json!({ "buildRules": rules, "file": file }));
    let mut changed = mine["buildRules"] != kept || mine["ownBase"] != true;
    if changed { (mine["buildRules"], mine["ownBase"]) = (kept, true.into()) }
    if w["native"][here] != said {
        if !w["native"].is_object() { w["native"] = json!({}) }
        w["native"][here] = said;
        changed = true;
    }
    (taken, changed)
}

#[cfg(test)]
mod tests {
    use super::*;
    const OURS: Switches = Switches { gems: true, links: true, uniques: true, bases: false, hide_weapons: false };
    #[test]
    fn a_switch_goes_both_ways() {
        for poe2 in [false, true] {
            // PoE 2's lie apart while the page has PoE 1's.
            let mut w = json!({ "buildRules": OURS, "ownBase": true, "byGame": { "poe2": { "ownBase": true } } });
            let at = |w: &Value| if poe2 { w["byGame"]["poe2"].clone() } else { w.clone() };
            assert_eq!(meet(&mut w, poe2, &OURS, "Woke.filter"), (None, true));
            assert_eq!((at(&w)["buildRules"].clone(), w["native"][if poe2 { "poe2" } else { "poe1" }]["file"].as_str()), (json!(OURS), Some("Woke.filter")));
            assert_eq!(meet(&mut w, poe2, &OURS, "Woke.filter"), (None, false), "it settles");
            // On the page.
            if poe2 { w["byGame"]["poe2"]["buildRules"]["bases"] = true.into() } else { w["buildRules"]["bases"] = true.into() }
            let both = Switches { bases: true, ..OURS };
            assert_eq!(meet(&mut w, poe2, &OURS, "Woke.filter"), (Some(both), true));
            assert_eq!(meet(&mut w, poe2, &both, "Woke.filter"), (None, false));
            // In the filter's own window.
            assert_eq!(meet(&mut w, poe2, &OURS, "Woke.filter"), (None, true));
            assert_eq!(at(&w)["buildRules"], json!(OURS));
        }
    }
    #[test]
    fn one_switched_before_the_filter_was_ever_opened_counts() {
        let to = Switches { gems: false, ..OURS };
        let mut w = json!({ "buildRules": to });
        assert_eq!(meet(&mut w, false, &OURS, "a"), (Some(to), true));
        // The page hasn't this game's fields yet: later.
        for mut w in [json!({}), json!({ "byGame": {} })] {
            let was = w.clone();
            assert_eq!((meet(&mut w, true, &OURS, "a"), w), ((None, false), was));
        }
    }
}
