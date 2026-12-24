//! What the price check changed of Map mods' settings, laid on its window in
//! the app's settings. Pure, so it is tested without a window
//! (crates/pages/tests/map_mods.rs).
use woke_price::maps::settings::MapMods;
use woke_price::maps::shared;
use woke_settings::Settings;

pub enum Kept { No, Yes, /** And the window is new, with its hotkeys. */ SetUp }

pub fn keep(s: &mut Settings, was: &MapMods, now: &MapMods) -> Kept {
    let new = !shared::is_set_up(s.widget(shared::KIND));
    // Meeting a Valdo mod is no reason to set the tool up: only a click is, as in today's app.
    if new && *now == (MapMods { valdo_seen: now.valdo_seen.clone(), ..was.clone() }) { return Kept::No }
    if new { s.place(shared::KIND); }
    let Some(w) = s.widget_mut(shared::KIND) else { return Kept::No };
    if new { shared::set_up(w) }
    shared::lay(was, now, w);
    if new { Kept::SetUp } else { Kept::Yes }
}
