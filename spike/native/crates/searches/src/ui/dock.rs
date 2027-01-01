//! A live search's icon over the game: what is new since you last looked, and
//! the newest results in its card (WidgetTradeSearches.vue's DockItem).
use super::*;
use gpui::{FontWeight, Rgba};
use woke_dock::play::look::{Choice, Led, Look, Tone};
use woke_dock::play::{Id, Ink, Tool, World};
use woke_ui::parts::item::{art as picture, names};
use woke_ui::parts::item_text::from_text;
use woke_ui::widgets::{Act, tip_acts};

const ID: Id = "trade-live";

pub struct LiveIcon { feature: Handle<Searches>, /** How often something new had come when it last put up a line, on which visit. */ told: (u32, u32) }
impl LiveIcon {
    pub fn new(feature: Handle<Searches>) -> LiveIcon {
        // What came before isn't told again.
        let told = feature.state().map_or((0, 0), |s| came(&s));
        LiveIcon { feature, told }
    }
    /// While a live search of this game is open.
    fn state(&self, w: &World) -> Option<Arc<Shown>> { self.feature.state().filter(|s| s.poe2 == w.poe2() && s.site.as_ref().is_some_and(|s| s.live)) }
}
fn came(s: &Shown) -> (u32, u32) { (s.site.as_ref().map_or(0, |s| s.visit), s.live.came) }

impl Tool for LiveIcon {
    fn id(&self) -> Id { ID }
    fn look(&self, w: &World) -> Look {
        let Some(s) = self.state(w) else { return Look::of(w.facts, ID, "Live search", false) };
        let new = s.live.unseen;
        Look {
            icon: "fas fa-bolt".into(), badge: (new > 0).then(|| new.to_string()), tone: if new > 0 { Tone::Down } else { Tone::Accent }, led: Some(Led::On), wm_id: Some(w.window(KIND)), wake: new as u32,
            menu: vec![
                Choice::new("Stop live search", "fas fa-stop", "stop"),
                Choice { disabled: new == 0, ..Choice::new("Mark results as seen", "fas fa-check-double", "seen") },
                Choice::new("Beep on new results", "fas fa-volume-up", "ping").checked(s.ping),
                Choice::new("Open in your browser", "fas fa-external-link-alt", "browser"),
            ],
            ..Look::of(w.facts, ID, s.open().map(|o| o.name.as_str()).filter(|n| !n.is_empty()).unwrap_or("Live search"), true)
        }
    }
    fn card(&self, w: &World, ink: &Ink) -> AnyElement {
        let Some(s) = self.state(w) else { return div().into_any_element() };
        let new = s.live.unseen;
        let count = if new > 0 {
            div().placed("new-results").flex().flex_none().items_center().justify_center().min_w(ink.px(18.)).h(woke_ui::look::tall(18. * ink.z)).px(ink.px(4.)).rounded_full().border_1().border_color(GOLD).bg(Rgba { a: 0.18, ..GOLD }).shadow(vec![shadow(0., 0., 4., 0., Rgba { a: 0.5, ..GOLD }, false)])
                .num(ink.px(11.5)).font_weight(FontWeight::SEMIBOLD).text_color(GOLD).child(new.to_string()).tooltip(tip(format!("{new} new since you last looked")))
        } else { ink.chip().placed("seen").child(ink.sign("fa-check", 11.)).child("seen").tooltip(tip("No new results since you last looked")) };
        let total = s.live.total.map(|n| ink.chip().placed("listed").child(div().num(ink.px(13.)).child(n.to_string())).child("listed").tooltip(tip(format!("{n} on the page"))));
        let rows = s.live.latest.iter().enumerate().map(|(i, r)| {
            let item = from_text(&r.name);
            let text: SharedString = if r.name.is_empty() { "Item".into() } else { r.name.clone().into() };
            let name = div().placed(("result", i)).min_w_0().truncate().children(word(|| text.clone())).child(text);
            ink.row(6.).min_w_0()
                .child(match &item { Some(n) => picture(n, 18. * ink.z, ' '), None => div().flex_none().size(ink.px(18.)).into_any_element() })
                .child(match item { Some(n) => names(name, n, ink.popups(), Vec::new), None => name })
                .children((i < new).then(|| div().flex_none().px(ink.px(4.)).rounded(px(2.)).border_1().border_color(Rgba { a: 0.45, ..GOLD }).text_size(ink.px(11.5)).text_color(GOLD).child("new")))
                .child(div().ml_auto().flex_none().num(ink.px(13.)).text_color(ACCENT).whitespace_nowrap().child(r.price.clone()))
        });
        let ping = ink.does(ink.chip(), "ping", "ping", "").hover(|s| s.text_color(GOLD_HI).border_color(FRAME_HI)).when(s.ping, |d| d.text_color(GOLD_HI).bg(CHIP_ON).border_color(FRAME_HI))
            .child(ink.sign(if s.ping { "fa-bell" } else { "fa-bell-slash" }, 11.)).child("ping").tooltip(tip_acts(if s.ping { "Ping on: beeps when a new result appears" } else { "Ping off" }, vec![(Act::Click, "Switch".into())], None));
        ink.col(3.).px(ink.px(PAD)).pt(ink.px(4.)).pb(ink.px(6.)).child(ink.row(6.).child(count).children(total)).children(rows)
            .child(ink.row(6.).justify_between().mt(ink.px(2.))
                .child(ink.row(4.).body(ink.px(11.5)).text_color(DIM).child(Act::Click.sign()).child("whisper").placed("cue-whisper").tooltip(tip("[[Click]] the icon to whisper")))
                .child(ping)).into_any_element()
    }
    fn act(&mut self, act: &str, _: &str, w: &mut World) {
        let Some(s) = self.state(w) else { return };
        match act {
            "stop" => self.feature.act(Do::Close),
            "seen" => self.feature.act(Do::Seen),
            "ping" => self.feature.act(Do::Ping(!s.ping)),
            "browser" => if let Some(site) = &s.site { self.feature.act(Do::Open(site.id, Where::Browser)) },
            _ => {}
        }
    }
    fn opened(&mut self, on: bool, _: &mut World) { if !on { self.feature.act(Do::Seen) } }
    fn changed(&mut self, w: &mut World) {
        let Some(s) = self.state(w) else { return };
        let now = came(&s);
        if now == self.told { return }
        self.told = now;
        // With the overlay open the site itself is there.
        if now.1 > 0 && !w.active && let Some(line) = s.live.line() { w.peek(ID, &line) }
    }
}
