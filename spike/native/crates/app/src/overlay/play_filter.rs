//! The loot filter's icon over the game: how the filter stands goes to it, what
//! it's asked comes back.
use super::Overlay;
use gpui::{Context, Entity, Window};
use serde_json::{Value, json};
use woke_filter_ui::{Filter, nav::{Gear, Loot, Tab}};
use woke_loot::cats::Kind;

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
        let mut last = Value::Null;
        self.play.filter = Some(cx.observe(filter, move |this, f, cx| {
            let now = state(f.read(cx));
            if now != last { last = now; this.play.icons.update(cx, |p, cx| p.tell("loot-filter", "state", &last, cx)) }
        }));
        let now = state(filter.read(cx));
        self.play.icons.update(cx, |p, cx| p.tell("loot-filter", "state", &now, cx));
    }
    pub(super) fn filter_from_play(&mut self, what: &str, arg: &str, window: &mut Window, cx: &mut Context<Self>) {
        match what {
            "step" => return self.filter_key(if arg == "1" { "stricter" } else { "looser" }, window, cx),
            "open" => { self.open_loot_at(None, window, cx); return self.filter_tab(arg, cx) }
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
        if edit { self.open_loot_at(None, window, cx) }
    }
    /// What's new's Show me: the editor, at what the line is about (goto-targets.ts `NEWS_SPOTS`).
    pub(super) fn show_filter_news(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.open_loot_at(None, window, cx);
        let Some(nav) = self.loot.as_ref().map(|e| e.read(cx).nav().clone()) else { return };
        nav.update(cx, |n, cx| match id {
            "loot-base-extra-score" => { n.pick_gear(Gear::Ranks, cx); n.go(Tab::Gear, None, cx) }
            "loot-chancing-bases" => n.go(Tab::Loot, Some(Loot::Chancing), cx),
            "loot-exceptional-rows" => n.go(Tab::Loot, Some(Loot::Priced(Kind::Uniques)), cx),
            "loot-always-show-pin" => n.open_item(Kind::Currency, "Regal Orb".into(), cx),
            "loot-filter-price-review" | "loot-filter-price-log" | "loot-filter-price-apply-now" => n.go(Tab::Prices, None, cx),
            _ => {}
        });
    }
    /// The editor's tab a notice is about, by its name.
    fn filter_tab(&mut self, name: &str, cx: &mut Context<Self>) {
        let tab = match name { "Prices" => Tab::Prices, "History" | "changes" => Tab::History, "Loot" => Tab::Loot, _ => return };
        if let Some(e) = &self.loot { let nav = e.read(cx).nav().clone(); nav.update(cx, |n, cx| n.go(tab, None, cx)) }
    }
}
