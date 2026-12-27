//! What the Toolkit's icon warns of, looked at here, and What's new's Show me.
use super::{Overlay, settings_game};
use crate::platform;
use crate::sight::cursor;
use crate::host::Host;
use gpui::{AppContext as _, Context, Task, Window};
use woke_builds::feature::Builds;
use futures::StreamExt;
use serde_json::{Value, json};
use std::time::{Duration, Instant};
use woke_core::Game;
use woke_feature::facts::Facts;
use woke_settings::opens::{Opens, opens};
use woke_settings_window::health::{Files, problems};

/// Who is signed in: soon, once the game is connected.
const SOON: Duration = Duration::from_secs(1);
/// The log is looked for once the app knows its settings: give it time. Then again and again: a tool can be placed, and a path set, at any time.
const FIRST_LOOK: Duration = Duration::from_secs(30);
const AGAIN: Duration = Duration::from_secs(60);

fn ask(host: &Host, op: &str) -> Option<Value> { host.ask(op, &Value::Null)?.ok().and_then(|t| serde_json::from_str(&t).ok()) }
/// The account signed in to pathofexile.com.
fn account(host: &Host) -> Option<String> { ask(host, "stash-auth-status").filter(|v| host.reader() && v["signedIn"] == true)?["account"].as_str().map(Into::into) }

#[derive(Default)]
pub(super) struct Health {
    failed: Vec<String>, files: Option<Files>, said: Vec<Value>, builds: bool, build: Option<String>, signed: Option<bool>, pub(super) account: Option<String>,
    /// Its icons are made anew, and it is, for each game that starts: the old one's looks end with it.
    _watch: Option<[Task<()>; 2]>,
}

impl Overlay {
    /// The icons were made anew: they know nothing yet.
    pub(super) fn health_anew(&mut self, cx: &mut Context<Self>) {
        self.health = Health { failed: std::mem::take(&mut self.health.failed), account: self.health.account.take(), ..Health::default() };
        // The build in use can go, or come back, at any time.
        let rings = self.host.features.get::<Builds>().map(|h| h.watch());
        let builds = cx.spawn(async move |this, cx| if let Some(mut rings) = rings {
            while rings.next().await.is_some() {
                let there = this.update(cx, |this, cx| if this.build_now() != (this.health.builds, this.health.build.clone()) { this.see_health(cx) });
                if there.is_err() { return }
            }
        });
        let looks = cx.spawn(async move |this, cx| {
            let mut late = false;
            let mut wait = SOON;
            loop {
                cx.background_executor().timer(wait).await;
                let Ok(host) = this.update(cx, |this, _| this.host.clone()) else { return };
                let (files, who) = cx.background_spawn(async move {
                    let files = late.then(|| ask(&host, "game-files")).flatten();
                    (files.map(|f| Files { log: f["log"].is_string(), config: f["config"].is_string() }), account(&host))
                }).await;
                let there = this.update(cx, |this, cx| {
                    if files.is_some() { this.health.files = files }
                    this.signed(who.is_some(), cx);
                    this.account_is(who, cx);
                    this.see_health(cx);
                });
                if there.is_err() { return }
                wait = if late { AGAIN } else { FIRST_LOOK };
                late = true;
            }
        });
        self.health._watch = Some([builds, looks]);
    }
    /// Who is signed in decides the day's line of What's new, which waits for it.
    pub(super) fn signed(&mut self, is: bool, cx: &mut Context<Self>) {
        if self.health.signed.replace(is) != Some(is) { self.play.icons.update(cx, |p, cx| p.tell("whats-new", "signed", &is.into(), cx)) }
    }
    /// Your own listings are known by it, where Settings has no other name.
    pub(super) fn account_is(&mut self, who: Option<String>, cx: &mut Context<Self>) {
        if self.health.account == who { return }
        self.health.account = who;
        self.apply_choices(cx)
    }
    /// Whether there are PoB builds, and why the one in use can't be read. Nothing of the other game's, nor of a
    /// tool that is off: the feature hears of both a little later.
    fn build_now(&self) -> (bool, Option<String>) {
        if !self.settings.borrow().widget_on("woke-pob-builds") { return (false, None) }
        let s = self.host.features.get::<Builds>().and_then(|h| h.state()).filter(|s| s.poe2 == (self.game == Game::Poe2));
        s.map_or((false, None), |s| (!s.builds.is_empty(), s.unread.clone()))
    }
    pub(super) fn keys_failed(&mut self, keys: Vec<String>, cx: &mut Context<Self>) {
        // They're taken anew at every return to the game: said when it's another list.
        if !keys.is_empty() && keys != self.health.failed { self.say(format!("hotkeys taken: {}", keys.join(", "))) }
        self.health.failed = keys;
        self.see_health(cx)
    }
    /// Tells the icon what is wrong now, if that is something else.
    pub(super) fn see_health(&mut self, cx: &mut Context<Self>) {
        let (builds, unread) = self.build_now();
        self.health.build = unread.clone();
        let build = unread.map(|e| format!("Can't read your active PoB build ({e}). Pick it again in PoB builds."));
        if std::mem::replace(&mut self.health.builds, builds) != builds { self.play.icons.update(cx, |p, cx| p.tell("whats-new", "builds", &builds.into(), cx)) }
        let settings = self.host.setup.settings();
        let now: Vec<Value> = problems(&settings, self.game == Game::Poe2, self.host.reader(), &self.health.failed, self.health.files).into_iter().chain([("pob-active-build", build)]).map(|(key, text)| json!({ "key": key, "text": text })).collect();
        let was = std::mem::replace(&mut self.health.said, now.clone());
        for p in now.iter().filter(|p| !was.contains(p)) { self.play.icons.update(cx, |i, cx| i.tell("toolkit", "problem", p, cx)) }
    }

    /// A line of What's new, shown: a sample, its window on the tab and the part it's about, or its page in
    /// Settings. A tool that is off is switched on; Net worth's is a switch in Settings, which asks first.
    pub(super) fn show_news(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let facts = Facts::of(settings_game(self.game));
        let Some(n) = facts.news.iter().chain(&facts.worth).find(|n| n.id == id) else { return };
        self.say(format!("What's new: Show me {id}"));
        self.picked_in_play(cx);
        let kind = n.wm_type.as_str();
        if n.settings_page.is_none() && kind != "woke-net-worth" && !self.settings.borrow().widget_on(kind) {
            self.settings.borrow_mut().switch_on(kind);
            self.save_settings();
            self.apply_settings(cx);
            self.tools.read(cx).told();
        }
        // It opens the overlay itself.
        if let Some(q) = &n.search {
            if !self.settings.borrow().widget_on("woke-search") { self.settings.borrow_mut().switch_on("woke-search"); self.save_settings(); self.apply_settings(cx); self.tools.read(cx).told(); }
            return self.open_search(q, woke_search_box::By::Click, window, cx)
        }
        if !self.active { platform::open_overlay_now() }
        if let Some(c) = &n.check {
            self.flash = woke_panel::flash::spot_of(id).map(|s| (s, Instant::now()));
            let item = if c.text.is_none() { json!({ "info": { "refName": c.name, "namespace": "UNIQUE" } }) } else { Value::Null };
            return self.check_asked(c.text.clone().unwrap_or_default(), item, cursor(), window, cx);
        }
        let on = self.settings.borrow().widget_on(kind);
        if n.settings_page.is_some() || !on { return self.settings_at(json!({ "page": n.settings_page.as_deref().unwrap_or("modules") }), cx) }
        match opens(kind) {
            // That tool's window is the page's still, and so is the way to its tabs.
            Opens::Page => self.tools.update(cx, |t, cx| t.ask_page(&json!({ "id": "whats-new", "do": "show", "arg": id }), true, cx)),
            Opens::Filter => { self.open_loot_at(None, window, cx); if let (Some(e), Some(spot)) = (&self.loot, &n.spot) { e.update(cx, |e, cx| e.show_me(spot, cx)) } }
            _ => self.open_tool(None, kind, &json!({ "tab": n.goto, "spot": n.spot }), window, cx),
        }
    }
}
