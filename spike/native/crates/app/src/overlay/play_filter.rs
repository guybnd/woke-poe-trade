//! The loot filter's icon over the game: how the filter stands goes to it, what
//! it's asked comes back.
use super::Overlay;
use gpui::{Context, Entity, Window};
use serde_json::{Value, json};
use woke_filter_ui::{Filter, nav::Tab};

fn state(f: &Filter) -> Value {
    let (auto, level) = (f.auto(), f.level());
    let ladder: Vec<String> = (0..7).map(|l| auto.ladder.iter().enumerate().filter(|(_, s)| s.level == l).map(|(i, _)| auto.label(i, f.poe2())).collect::<Vec<_>>().join(", ")).collect();
    json!({
        "ready": f.ready(), "levels": true, "level": level, "auto": auto.on, "paused": auto.paused, "wanted": f.wanted(), "ladder": ladder,
        "reload": f.dock_reload().map(|r| json!({ "text": r.text, "newFile": r.new_file })),
        "notes": f.dock_notes().into_iter().map(|n| json!({ "id": n.id, "text": n.text, "value": n.value, "warn": n.warn, "tab": n.tab.map(|t| format!("{t:?}")), "passing": n.passing, "canTurnOff": n.can_turn_off })).collect::<Vec<_>>(),
        "league": f.rebuild_league(), "viaChat": f.reload().is_some(), "saving": f.saving, "copies": f.offline_copies(),
    })
}

impl Overlay {
    /// The filter was read: from now on its icon hears how it stands.
    pub(super) fn watch_filter(&mut self, filter: &Entity<Filter>, cx: &mut Context<Self>) {
        // From the start, and again for one that was let go: its key and its icon reload with no window opened.
        filter.update(cx, |f, _| f.reloads_with(crate::loot::reload()));
        self.filter_told_open(cx);
        let mut last = Value::Null;
        let mut steps = false;
        // Its icon says nothing of it: that shows only while there's something to do.
        let mut told = false;
        let mut tell_read = move |f: &Filter| {
            let now = f.ready() || f.error.is_some();
            if !std::mem::replace(&mut told, now) && now {
                match &f.error {
                    Some(e) => woke_ui::places::say(|| format!("loot filter not read: {e}")),
                    None => woke_ui::places::say(|| format!("loot filter read: PoE {}, {}", if f.poe2() { 2 } else { 1 }, if f.last_save().is_some() { f.file() } else { "never saved".into() })),
                }
            }
        };
        tell_read(filter.read(cx));
        self.play.filter = Some(cx.observe(filter, move |this, f, cx| {
            tell_read(f.read(cx));
            let now = state(f.read(cx));
            if now != last { last = now; this.play.icons.update(cx, |p, cx| p.tell("loot-filter", "state", &last, cx)) }
            this.loot_rules(&f, cx);
            // Drawn by the overlay itself.
            let up = f.read(cx).new_file_steps().is_some();
            if up || steps { cx.notify() }
            // Not once "I've done it" has the line typed: a site that opens would take the keyboard from the game.
            let typed = { let f = f.read(cx); !up && f.reload().is_some() && f.new_file_hint().is_none() };
            if std::mem::replace(&mut steps, up) != up && this.active && !typed { this.show_trade(this.trade_seen(cx), cx) }
        }));
        cx.subscribe(filter, |this, _, e: &woke_filter_ui::FilterEvent, cx| if matches!(e, woke_filter_ui::FilterEvent::Rested) { this.give_back(cx) }).detach();
        let now = state(filter.read(cx));
        self.play.icons.update(cx, |p, cx| p.tell("loot-filter", "state", &now, cx));
    }
    pub(super) fn filter_from_play(&mut self, what: &str, arg: &str, window: &mut Window, cx: &mut Context<Self>) {
        match what {
            // The mouse is on its icon: one that was let go is there again by the time it's clicked.
            "near" => { if let Some(f) = &self.filter { drop(f.update(cx, |f, cx| f.show(cx))) } return }
            "step" => return self.filter_key(if arg == "1" { "stricter" } else { "looser" }, window, cx),
            "open" => { self.picked_in_play(cx); self.open_loot_at(None, window, cx); return self.filter_tab(arg, cx) }
            // The icon opens the window itself.
            "tab" => return cx.defer_in(window, { let tab = arg.to_string(); move |this, _, cx| this.filter_tab(&tab, cx) }),
            _ => {}
        }
        let filter = self.filter(cx);
        let mut edit = false;
        filter.update(cx, |f, cx| match (what, arg.parse::<usize>()) {
            ("level", Ok(l)) => f.pick_level(l, cx),
            ("copy", Ok(l)) => f.offline_copy(l, cx),
            ("auto", _) => f.resume_auto(cx),
            ("reload", _) => f.reload_now(cx),
            ("save", _) => f.save(cx),
            // Your unsaved changes go through the editor.
            ("rebuild", _) => edit = !f.rebuild_saved(cx),
            ("got-it", _) => f.got_it(cx),
            ("off", _) => f.turn_off_notes(cx),
            _ => {}
        });
        if edit { self.picked_in_play(cx); self.open_loot_at(None, window, cx) }
    }
    /// The editor's tab a notice is about, by its name.
    fn filter_tab(&mut self, name: &str, cx: &mut Context<Self>) {
        let tab = match name { "Prices" => Tab::Prices, "History" | "changes" => Tab::History, "Loot" => Tab::Loot, _ => return };
        if let Some(e) = &self.loot { let nav = e.read(cx).nav().clone(); nav.update(cx, |n, cx| n.go(tab, None, cx)) }
    }
}
