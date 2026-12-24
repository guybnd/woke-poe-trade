//! Small notices at the top of the overlay while it's open (today's
//! AppNotices.vue): an update waiting to install, settings that didn't come
//! from their file, and a crash of the last run to report. And with "Log keys"
//! on, the log's last lines over the game.
use super::Overlay;
use gpui::prelude::FluentBuilder as _;
use gpui::*;
use serde_json::{Value, json};
use woke_ui::theme::*;
use woke_ui::widgets::{button, tip};

/// An update that waits to install: its version, and when it does ("when you quit").
pub struct Update { pub version: String, pub when: &'static str }
#[derive(Default)]
pub(super) struct Notices {
    pub update: Option<Update>,
    hidden_update: Option<String>,
    config_hidden: bool,
    crash: Option<Crash>,
    /// Every key pressed in the game goes to the log, whose end shows over it.
    pub keys: bool,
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
        let pill = |id: &'static str, sign: char, color: Rgba, text: SharedString| div().id(id).occlude().flex().items_center().gap(px(8.)).pl(px(12.)).pr(px(6.)).py(px(4.)).body(SM).text_color(FG)
            .bg(PANEL_SOLID).border_1().border_color(LINE_STRONG).rounded_full().shadow(vec![shadow(0., 8., 24., 0., ca(0, 0.6), false)]).whitespace_nowrap()
            .child(icon(sign, SM).text_color(color)).child(text);
        let update = n.update.as_ref().filter(|u| n.hidden_update.as_ref() != Some(&u.version)).map(|u| {
            let version = u.version.clone();
            pill("notice-update", '\u{f0aa}', ACCENT, format!("Update {version} ready, installs {}", u.when).into())
                .child(button("restart-now").child("Restart now").on_click(cx.listener(|this, _, _, cx| if !crate::updates::install_now() { this.end(true, cx) })))
                .child(div().id("hide-update").p(px(4.)).cursor_pointer().text_color(DIM).hover(|d| d.text_color(FG)).tooltip(tip("Hide")).child(icon('\u{f00d}', SM))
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
        if update.is_none() && config.is_none() && crash.is_none() { return None }
        Some(div().absolute().top(px(36.)).left_0().right_0().flex().flex_col().items_center().gap(px(6.)).children(update).children(config).children(crash))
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
