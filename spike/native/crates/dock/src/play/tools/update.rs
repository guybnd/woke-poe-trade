//! An update of the app: how far its download is, and then the button that
//! restarts the app on it. No update on its way, no icon.
use super::super::look::{Choice, Look, Readout, Tone};
use super::super::view::Ink;
use super::super::{Id, PlayEvent, Tool, World};
use gpui::{AnyElement, prelude::*};
use serde_json::Value;
use woke_ui::theme::*;

pub const ID: Id = "update";
#[derive(Default)]
pub struct Update { version: String, ready: bool, /** 0 to 1, once known. */ part: Option<f32> }
impl Update {
    fn percent(&self) -> Option<String> { self.part.map(|p| format!("{:.0}%", p * 100.)) }
}
impl Tool for Update {
    fn id(&self) -> Id { ID }
    fn look(&self, w: &World) -> Look {
        let page = Choice::new("Open Install & updates", "fas fa-cog", "page");
        let own = Look::of(w.facts, ID, "App update", !self.version.is_empty());
        if self.ready {
            let restart = Choice::new(format!("Restart on {}", self.version), "fas fa-rotate-right", "restart");
            return Look { icon: "fas fa-rotate-right".into(), glow: true, game_click: true, readouts: vec![Readout { text: "Restart to update".into(), ..Default::default() }], menu: vec![restart, page], card_width: 300., ..own };
        }
        let beside = self.percent().map(|text| Readout { text, tone: Some(Tone::Dim), min_ch: 4. });
        Look { icon: "fas fa-download".into(), progress: Some(self.part.unwrap_or(0.)), readouts: beside.into_iter().collect(), menu: vec![page], card_width: 300., ..own }
    }
    fn card(&self, _: &World, ink: &Ink) -> AnyElement {
        let col = ink.col(8.).px(ink.px(12.)).pt(ink.px(6.)).pb(ink.px(10.));
        if self.ready {
            return col.child(format!("{} is downloaded. The app closes and opens again on it; the game keeps running.", self.version))
                .child(ink.row(0.).child(ink.button("restart", "restart", "").child("Restart now"))).into_any_element();
        }
        let far = self.percent().map_or(String::new(), |p| format!(": {p}"));
        col.child(format!("Downloading {}{far}", self.version)).child(gpui::div().text_color(crate::FAINT).child("You can keep playing. This turns into a restart button when it's done.")).into_any_element()
    }
    fn act(&mut self, act: &str, _: &str, w: &mut World) {
        match act {
            "restart" | "game-click" | "activate" if self.ready => w.say(PlayEvent::Restart),
            "page" => w.say(PlayEvent::Settings("install".into())),
            _ => {}
        }
    }
    /// "state": `{version, part}` while it downloads, `{version, ready: true}` once it's here, null when there is none.
    fn told(&mut self, what: &str, v: &Value, _: &mut World) {
        if what == "state" { *self = Update { version: v["version"].as_str().unwrap_or("").into(), ready: v["ready"] == true, part: v["part"].as_f64().map(|p| p.clamp(0., 1.) as f32) } }
    }
}
