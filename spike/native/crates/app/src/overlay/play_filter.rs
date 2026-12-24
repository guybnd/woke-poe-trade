//! The loot filter's icon over the game: how the filter stands goes to it, what
//! it's asked comes back.
use super::Overlay;
use gpui::{Context, Entity, Window};
use serde_json::{Value, json};
use woke_filter_ui::Filter;
use woke_loot::LEVEL_NAMES;

/// The filter's part for playing, until it's in `woke_filter_ui`: its own
/// functions have these names, and go before these once they're there.
#[allow(dead_code)]
trait Later {
    fn wanted(&self) -> Option<usize> { None }
    fn dock_notes(&self) -> Vec<DockNote> { vec![] }
    fn rebuild_league(&self) -> Option<&str> { None }
    fn dock_reload(&self) -> Option<DockReload> { None }
    fn rebuild_saved(&mut self, _: &mut Context<Filter>) -> bool { false }
    fn got_it(&mut self, _: &mut Context<Filter>) {}
    fn turn_off_notes(&mut self, _: &mut Context<Filter>) {}
}
impl Later for Filter {}
struct DockNote { id: String, text: String, value: Value, warn: bool, tab: Option<String>, passing: bool, can_turn_off: bool }
struct DockReload { text: String, new_file: bool }

fn state(f: &Filter) -> Value {
    let (auto, level) = (f.auto(), f.level());
    let ladder: Vec<String> = (0..7).map(|l| auto.ladder.iter().enumerate().filter(|(_, s)| s.level == l).map(|(i, _)| auto.label(i, f.poe2())).collect::<Vec<_>>().join(", ")).collect();
    let mut copies: Vec<(usize, String)> = vec![];
    for (i, words) in ["Your Strictness", "One looser", "Two looser"].into_iter().enumerate() {
        let l = level.saturating_sub(i);
        if !copies.iter().any(|c| c.0 == l) { copies.push((l, format!("{words} ({})", LEVEL_NAMES[l]))) }
    }
    json!({
        "ready": f.ready(), "levels": true, "level": level, "auto": auto.on, "paused": auto.paused, "wanted": f.wanted(), "ladder": ladder,
        "reload": f.dock_reload().map(|r| json!({ "text": r.text, "newFile": r.new_file })),
        "notes": f.dock_notes().into_iter().map(|n| json!({ "id": n.id, "text": n.text, "value": n.value, "warn": n.warn, "tab": n.tab, "passing": n.passing, "canTurnOff": n.can_turn_off })).collect::<Vec<_>>(),
        "league": f.rebuild_league(), "viaChat": f.reload().is_some(), "saving": f.saving, "copies": copies,
    })
}

impl Overlay {
    /// The filter was read: from now on its icon hears how it stands.
    pub(super) fn watch_filter(&mut self, filter: &Entity<Filter>, cx: &mut Context<Self>) {
        let mut last = Value::Null;
        self._play_filter = Some(cx.observe(filter, move |this, f, cx| {
            let now = state(f.read(cx));
            if now != last { last = now; this.play.update(cx, |p, cx| p.tell("loot-filter", "state", &last, cx)) }
        }));
        let now = state(filter.read(cx));
        self.play.update(cx, |p, cx| p.tell("loot-filter", "state", &now, cx));
    }
    pub(super) fn filter_from_play(&mut self, what: &str, arg: &str, window: &mut Window, cx: &mut Context<Self>) {
        match what {
            "step" => return self.filter_key(if arg == "1" { "stricter" } else { "looser" }, window, cx),
            "open" | "tab" => return self.open_loot_at(None, window, cx),
            _ => {}
        }
        let filter = self.filter(cx);
        let mut edit = false;
        filter.update(cx, |f, cx| match (what, arg.parse::<usize>()) {
            ("level", Ok(l)) => { f.set_level(l, cx); f.save(cx) }
            ("copy", Ok(l)) => f.offline_copy(l, cx),
            ("auto", _) => { let mut a = f.auto(); a.paused = false; f.keep_apart(woke_filter_ui::ladder::KEY, a.save(), cx) }
            ("reload", _) => f.reload_now(cx),
            ("save", _) => f.save(cx),
            // Your unsaved changes go through the editor.
            ("rebuild", _) => edit = !f.rebuild_saved(cx),
            ("got-it", _) => f.got_it(cx),
            ("off", _) => f.turn_off_notes(cx),
            _ => {}
        });
        if edit { self.open_loot_at(None, window, cx) }
    }
}
