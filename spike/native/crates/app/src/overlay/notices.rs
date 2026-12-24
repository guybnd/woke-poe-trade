//! Small notices at the top of the overlay while it's open (today's
//! AppNotices.vue): an update waiting to install, settings that didn't come
//! from their file, and a crash of the last run to report. And with "Log keys"
//! on, the log's last lines over the game. There too: that Settings is still open.
use super::Overlay;
use gpui::prelude::FluentBuilder as _;
use gpui::*;
use serde_json::{Value, json};
use woke_setup::takeover::{self, Problem};
use woke_ui::places::{self, Placed as _};
use woke_ui::theme::*;
use woke_ui::widgets::{button, tip};

/// An update that waits to install: its version, and when it does ("when you quit").
pub struct Update { pub version: String, pub when: &'static str }
#[derive(Default)]
pub(super) struct Notices {
    pub update: Option<Update>,
    /// The line over a price check, of an update that waits or that you fetch yourself.
    pub there_is: Option<(gpui::SharedString, gpui::SharedString)>,
    hidden_update: Option<String>,
    config_hidden: bool,
    crash: Option<Crash>,
    /// Every key pressed in the game goes to the log, whose end shows over it.
    pub keys: bool,
    pub left_open: LeftOpen,
    /// Today's settings didn't all come over.
    takeover: Option<Problem>,
    /// What today's settings added to the ones that were here.
    joined: Option<woke_setup::catch_up::Note>,
}
/// Settings was opened and the game is in front since: how to get back to it.
/// Once an opening, as today: the overlay opened again, it's known.
#[derive(Default)]
pub(super) struct LeftOpen { open: bool, active: bool, due: bool, pub on: bool }
impl LeftOpen {
    /// A page asks for a file: its window may well come up behind the game.
    pub fn pick(&mut self) { self.due = true }
    /// True when it comes or goes.
    pub fn now(&mut self, open: bool, active: bool) -> bool {
        if std::mem::replace(&mut self.open, open) != open { self.due = open }
        if !std::mem::replace(&mut self.active, active) && active { self.due = false }
        let on = self.due && !active;
        std::mem::replace(&mut self.on, on) != on
    }
}
struct Crash { id: String, count: u64 }

const LINES: usize = 11;

fn about_settings(notice: &str) -> Option<&'static str> {
    Some(match notice {
        "restored" => "Your settings file was damaged, so settings came back from a backup. Recent changes may be missing.",
        "reset" => "Your settings file was damaged and there was no backup, so settings were reset. The old file is in the config folder.",
        "unreadable" => "Your settings file couldn't be read, so defaults are on for now and changes won't be kept. Restart the app to try again.",
        "newer" => "These settings come from a newer version, so changes won't be kept. Update the app to use them.",
        "upgrade-failed" => "Your settings couldn't be upgraded, so defaults are on for now and changes won't be kept. Your file is untouched.",
        _ => return None,
    })
}

impl Overlay {
    /// Asked once a game is up: what the last run left to report.
    pub(super) fn look_for_crash(&self, cx: &mut Context<Self>) {
        let host = self.host.clone();
        let asked = cx.background_spawn(async move { host.ask("crash-pending", &json!({})) });
        let over = cx.background_spawn(async { takeover::problem(&crate::paths::kept()).filter(|p| !p.closed) });
        let joined = cx.background_spawn(async { woke_setup::catch_up::note(&crate::paths::kept()) });
        cx.spawn(async move |this, cx| if let Some(n) = joined.await { let _ = this.update(cx, |this, cx| { this.notices.joined = Some(n); cx.notify() }); }).detach();
        cx.spawn(async move |this, cx| if let Some(p) = over.await { let _ = this.update(cx, |this, cx| { this.notices.takeover = Some(p); cx.notify() }); }).detach();
        cx.spawn(async move |this, cx| {
            let Some(Ok(text)) = asked.await else { return };
            let Ok(c) = serde_json::from_str::<Value>(&text) else { return };
            let Some(id) = c["id"].as_str() else { return };
            let crash = Crash { id: id.into(), count: c["count"].as_u64().unwrap_or(1) };
            let _ = this.update(cx, |this, cx| { this.notices.crash = Some(crash); cx.notify() });
        }).detach();
    }
    /// `report`: a filled-in GitHub issue opens first, which the player reads and sends.
    fn crash_done(&mut self, report: bool, cx: &mut Context<Self>) {
        let Some(crash) = self.notices.crash.take() else { return };
        cx.notify();
        let args = report.then(|| {
            let s = self.settings.borrow();
            let on: Vec<&str> = s.book().modules.iter().filter(|m| !m.id.starts_with("apt-") && s.module_on(&m.id)).map(|m| m.id.as_str()).collect();
            // Names a public issue must not show.
            let account = s.value["accountName"].as_str().unwrap_or("");
            let plain = account.rsplit_once('#').filter(|(_, n)| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())).map_or(account, |(name, _)| name);
            let mut names = vec![plain, account];
            for w in ["woke-campaign", "woke-run-timer"] { for k in ["charName", "charNamePoe2"] { names.extend(s.widget(w)[k].as_str()) } }
            let names: Vec<&str> = names.into_iter().map(str::trim).filter(|n| !n.is_empty()).collect();
            json!({ "id": crash.id, "context": format!("Tools on: {}", if on.is_empty() { "none".into() } else { on.join(", ") }), "names": names })
        });
        let host = self.host.clone();
        cx.background_spawn(async move {
            if let Some(a) = args { host.ask("crash-report", &a); }
            host.ask("crash-dismiss", &json!({}));
        }).detach();
    }

    pub(super) fn notices_drawn(&self, cx: &mut Context<Self>) -> Option<impl IntoElement> {
        if !self.active || self.settings.borrow().widget("settings")["wmWants"] == "show" { return None }
        let n = &self.notices;
        let pill = |id: &'static str, sign: char, color: Rgba, text: SharedString| div().placed(id).occlude().flex().items_center().gap(px(8.)).pl(px(12.)).pr(px(6.)).py(px(4.)).body(SM).text_color(FG)
            .bg(PANEL_SOLID).border_1().border_color(LINE_STRONG).rounded_full().shadow(vec![shadow(0., 8., 24., 0., ca(0, 0.6), false)]).whitespace_nowrap()
            .child(icon(sign, SM).text_color(color)).child(div().relative().children(places::word(|| text.clone())).child(text));
        let update = n.update.as_ref().filter(|u| n.hidden_update.as_ref() != Some(&u.version)).map(|u| {
            let version = u.version.clone();
            pill("notice-update", '\u{f0aa}', ACCENT, format!("Update {version} ready, installs {}", u.when).into())
                .child(button("restart-now").child("Restart now").on_click(cx.listener(|this, _, _, cx| if !crate::updates::install_now() { this.end(true, cx) })))
                .child(div().placed("hide-update").p(px(4.)).cursor_pointer().text_color(DIM).hover(|d| d.text_color(FG)).tooltip(tip("Hide")).child(icon('\u{f00d}', SM))
                    .on_click(cx.listener(move |this, _, _, cx| { this.notices.hidden_update = Some(version.clone()); cx.notify() })))
        });
        let config = self.host.setup.notice().and_then(about_settings).filter(|_| !n.config_hidden).map(|text| pill("notice-config", '\u{f06a}', DOWN, text.into())
            .child(button("config-dismiss").child("Dismiss").on_click(cx.listener(|this, _, _, cx| { this.notices.config_hidden = true; cx.notify() }))));
        let crash = n.crash.as_ref().map(|c| {
            let text = if c.count > 1 { format!("The app ran into {} problems last time", c.count) } else { "The app closed unexpectedly last time".into() };
            pill("notice-crash", '\u{f06a}', DOWN, text.into())
                .child(button("crash-report").child("Report…").tooltip(tip("Opens a pre-filled GitHub issue you can read and edit before sending")).on_click(cx.listener(|this, _, _, cx| this.crash_done(true, cx))))
                .child(button("crash-dismiss").child("Dismiss").on_click(cx.listener(|this, _, _, cx| this.crash_done(false, cx))))
        });
        let takeover = n.takeover.as_ref().map(|p| {
            let text = if p.partly { "Some of your old settings didn't come over" } else { "Your old settings didn't come over" };
            pill("notice-takeover", '\u{f06a}', DOWN, text.into()).tooltip(tip(p.why.clone()))
                .child(button("takeover-again").child("Try again").tooltip(tip("Restarts the app and copies them once more. What you set here since is kept in a folder beside it.")).on_click(cx.listener(|this, _, _, cx| { takeover::ask(&crate::paths::kept()); this.end(true, cx) })))
                .child(button("takeover-dismiss").child("Dismiss").tooltip(tip("The menu of the icon by the clock still has it")).on_click(cx.listener(|this, _, _, cx| { takeover::close(&crate::paths::kept()); this.notices.takeover = None; cx.notify() })))
        });
        let joined = n.joined.as_ref().map(|n| {
            let folder = n.folder.clone();
            pill("notice-joined", '\u{f05a}', ACCENT, n.short.clone().into()).tooltip(tip(n.long.clone()))
                .child(button("joined-folder").child("Old settings").tooltip(tip("Opens the folder with your settings as they were here before")).on_click(cx.listener(move |this, _, _, _| if let Err(e) = woke_pages::desk::Desk::open_folder(&woke_pages::desk::Windows, &folder) { this.say(e) })))
                .child(button("joined-dismiss").child("Dismiss").on_click(cx.listener(|this, _, _, cx| { woke_setup::catch_up::close_note(&crate::paths::kept()); this.notices.joined = None; cx.notify() })))
        });
        if update.is_none() && config.is_none() && crash.is_none() && takeover.is_none() && joined.is_none() { return None }
        Some(div().absolute().top(px(36.)).left_0().right_0().flex().flex_col().items_center().gap(px(6.)).children(update).children(config).children(takeover).children(joined).children(crash))
    }

    pub(super) fn reminder_drawn(&self) -> Option<impl IntoElement> {
        if self.active || !self.notices.left_open.on { return None }
        let key = self.settings.borrow().value["overlayKey"].as_str().unwrap_or("").to_owned();
        Some(div().absolute().top(px(24.)).left_0().right_0().flex().justify_center().child(
            div().placed("settings-left-open").min_w(px(480.)).p(px(24.)).flex().justify_center().whitespace_nowrap().rounded(px(4.)).bg(rgb(0x3182ce)).text_color(FG).body(px(16.))
                .shadow(vec![shadow(0., 1., 3., 0., ca(0, 0.75), false), shadow(0., 1., 2., 0., ca(0, 0.75), false)])
                .child("Press\u{a0}").child(div().px(px(4.)).rounded(px(4.)).bg(rgb(0x2c5282)).child(key)).child("\u{a0}to continue editing.")
        ))
    }

    /// With the game in front and "Log keys" on: the end of the log.
    pub(super) fn log_drawn(&self) -> Option<impl IntoElement> {
        if self.active || !self.notices.keys { return None }
        let text = crate::faults::log().last(LINES);
        Some(div().absolute().top(px(24.)).left_0().right_0().flex().justify_center().child(
            div().w(px(608.)).p(px(16.)).overflow_hidden().bg(ca(0x0a0806, 0.9)).border_1().border_color(LINE).num(XS).text_color(FG).flex().flex_col()
                .children(text.lines().map(|l| div().whitespace_nowrap().child(l.to_string())))
                .when(text.is_empty(), |d| d.child("Nothing yet"))
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::LeftOpen;
    #[test]
    fn settings_left_open_is_said_once_an_opening() {
        let mut l = LeftOpen::default();
        let mut on = |open, active| { l.now(open, active); l.on };
        assert!(!on(false, true) && !on(false, false), "never opened");
        assert!(!on(false, true) && !on(true, true));
        assert!(on(true, false), "the game is in front");
        assert!(on(true, false), "and stays");
        assert!(!on(true, true) && !on(true, false), "back in the overlay once: known");
        assert!(!on(true, true) && !on(false, true) && !on(true, true));
        assert!(on(true, false), "opened again");
        assert!(!on(false, false), "closed meanwhile");
        // A file is asked for, and the game comes in front meanwhile.
        assert!(!on(false, true));
        l.pick();
        l.now(false, false);
        assert!(l.on);
        l.now(false, true);
        assert!(!l.on);
    }
}
