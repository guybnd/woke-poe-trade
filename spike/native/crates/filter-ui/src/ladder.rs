//! Strictness that follows your maps (strictness.ts, StrictnessMenu.vue): the
//! ladder, and the Maps chip that folds it out. `follow` switches by it.
use woke_ui::places::Placed as _;
use crate::look::*;
use crate::model::Filter;
use crate::pages::PageCx;
use crate::parts::bits::{info, keys, toggle};
use crate::parts::choose::choose;
use crate::parts::on;
use gpui::{AnyElement, App, Entity, SharedString, Window, div, prelude::*, px, relative};
use serde_json::{Value, json};
use woke_loot::LEVEL_NAMES;
use woke_ui::widgets::{button, tip};

/// The levels on the dock's card.
pub const LEVEL_SHORT: [&str; 7] = ["So", "R", "SS", "S", "VS", "U", "U+"];
pub const KEY: &str = "strictAuto";
pub const RECENT_MAPS: usize = 3;

/// From this area level up, this Strictness.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Step { pub from: f64, pub level: usize }
/// `paused`: a change by hand holds it until you resume.
#[derive(Debug, Clone, PartialEq)]
pub struct Auto { pub on: bool, pub paused: bool, pub ladder: Vec<Step> }

/// The area level of tier 1 maps (PoE 2: waystones).
fn tier_1(poe2: bool) -> f64 { if poe2 { 65. } else { 68. } }
fn steps(poe2: bool) -> Vec<Step> {
    let t = tier_1(poe2);
    [(1., 1), (t, 2), (t + 10., 3), (t + 15., 4)].map(|(from, level)| Step { from, level }).to_vec()
}
impl Auto {
    pub fn read(v: &Value, poe2: bool) -> Auto {
        let read = |x: &Value| Some(Step { from: x["from"].as_f64()?, level: x["level"].as_f64()?.round().clamp(0., 6.) as usize });
        let kept: Option<Vec<Step>> = v["ladder"].as_array().filter(|l| !l.is_empty()).and_then(|l| l.iter().map(read).collect());
        // PoE 1's own in a PoE 2 filter: from before PoE 2 had one.
        let mut ladder = kept.filter(|l| !poe2 || *l != steps(false)).unwrap_or_else(|| steps(poe2));
        ladder.sort_by(|a, b| a.from.total_cmp(&b.from));
        Auto { on: v["on"].as_bool().unwrap_or(true), paused: v["paused"] == true, ladder }
    }
    pub fn save(&self) -> Value {
        json!({ "on": self.on, "paused": self.paused, "ladder": self.ladder.iter().map(|s| json!({ "from": s.from, "level": s.level })).collect::<Vec<_>>() })
    }
    pub fn level_for(&self, area: f64) -> usize {
        self.ladder.iter().rev().find(|s| area >= s.from).or(self.ladder.first()).map_or(1, |s| s.level)
    }
    /// The Strictness your last maps ask for: the highest decides, so one low
    /// map doesn't drop the filter back.
    pub fn target(&self, recent: &[f64]) -> Option<usize> {
        let top = recent.iter().copied().reduce(f64::max)?;
        (self.on && !self.paused).then(|| self.level_for(top))
    }
    /// What a step covers, as players say it: Acts, T1-T10, T16+.
    pub fn label(&self, i: usize, poe2: bool) -> String {
        let first = tier_1(poe2);
        let tier = |area: f64| (area - first + 1.).min(16.);
        let from = self.ladder[i].from;
        if from < first { return "Acts".into() }
        let Some(next) = self.ladder.get(i + 1) else { return format!("T{}+", tier(from)) };
        let (a, b) = (tier(from), tier(next.from - 1.));
        if a == b { format!("T{a}") } else { format!("T{a}-T{b}") }
    }
}
pub fn push_area(recent: &mut Vec<f64>, area: f64) {
    recent.push(area);
    if recent.len() > RECENT_MAPS { recent.remove(0); }
}

impl Filter {
    pub fn auto(&self) -> Auto { Auto::read(self.cfg.rest.get(KEY).unwrap_or(&Value::Null), self.poe2()) }
}
fn set(filter: &Entity<Filter>, cx: &mut App, f: impl FnOnce(&mut Auto)) {
    filter.update(cx, |x, cx| { let mut a = x.auto(); f(&mut a); x.keep_apart(KEY, a.save(), cx) });
}

const FOLLOW: &str = "Strictness changes by the area level of your last maps.\n- It switches only in town or your hideout, never mid-map, with Undo.\n- Press Reload now to use the new strictness.";

/// The chip, and what it folds out.
pub fn maps(p: &PageCx, window: &mut Window, cx: &mut App) -> (AnyElement, Option<AnyElement>) {
    let open = window.use_keyed_state("maps-open", cx, |_, _| false);
    let (is_open, f) = (*open.read(cx), p.filter.read(cx));
    let (a, poe2) = (f.auto(), f.poe2());
    let (looser, stricter) = (f.hotkey("looserHotkey").map(str::to_owned), f.hotkey("stricterHotkey").map(str::to_owned));
    let has = (looser.is_some(), stricter.is_some());
    let chip = div().placed("maps").flex().flex_none().items_center().gap(px(4.)).px(px(7.)).py(px(1.)).border_1().rounded(px(2.)).bg(PANEL_2).body(XS).cursor_pointer().whitespace_nowrap()
        .border_color(if a.on { ACCENT } else { LINE }).text_color(if a.on { FG } else { DIM }).hover(|s| s.text_color(FG)).child(icon('\u{f2f1}', XS)).child("Maps")
        .when(a.on && a.paused, |d| d.child(div().text_color(WARN).child("paused")))
        .tooltip(tip(if a.on { "Strictness follows your maps: click for the ladder" } else { "Strictness stays put: click to follow your maps" }))
        .on_click(move |_, _, cx| open.update(cx, |o, cx| { *o = !*o; cx.notify() }));
    if !is_open { return (chip.into_any_element(), None) }
    let follow = { let f = p.filter.clone(); on(move |v: bool, _: &mut Window, cx: &mut App| set(&f, cx, |a| a.on = v)) };
    let resume = (a.on && a.paused).then(|| {
        let f = p.filter.clone();
        div().flex().items_center().gap(px(8.)).child(div().body(XS).text_color(WARN).child("Paused after a manual change")).child(button("resume").child("Resume").on_click(move |_, _, cx| f.update(cx, |f, cx| f.resume_auto(cx))))
    });
    let levels: Vec<(usize, SharedString)> = LEVEL_NAMES.iter().enumerate().map(|(i, n)| (i, SharedString::from(*n))).collect();
    let steps = a.ladder.iter().enumerate().map(|(i, s)| {
        let f = p.filter.clone();
        let pick = on(move |v: usize, _: &mut Window, cx: &mut App| set(&f, cx, |a| a.ladder[i].level = v));
        div().flex().flex_col().flex_1().min_w_0().gap(px(2.))
            .child(div().flex().body(XS).text_color(DIM).child(a.label(i, poe2)).child(div().text_color(FAINT).child(format!(" · area {}+", s.from))))
            .child(choose(format!("ladder-{i}"), &s.level, levels.clone(), &p.popups, pick).w_full())
    });
    let in_game = (looser.is_some() || stricter.is_some()).then(|| div().flex().items_center().gap(px(8.)).body(XS).text_color(DIM).child("Step in game:")
        .children(looser.map(|k| keys(&k))).when(has.0, |d| d.child("looser")).children(stricter.map(|k| keys(&k))).when(has.1, |d| d.child("stricter")));
    let fold = div().flex().flex_col().gap(px(6.)).w(relative(1.)).px(px(8.)).py(px(6.)).bg(PANEL_2).rounded(px(2.))
        .child(div().flex().items_center().gap(px(8.)).child(toggle("follow", a.on, format!("Follow my last {RECENT_MAPS} maps"), follow)).child(info("follow-info", FOLLOW)).child(div().flex_1()).children(resume))
        .child(div().flex().gap(px(8.)).children(steps.collect::<Vec<_>>())).children(in_game);
    (chip.into_any_element(), Some(fold.into_any_element()))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_ladder_in_words() {
        let words = |poe2| { let a = Auto::read(&Value::Null, poe2); (0..4).map(|i| a.label(i, poe2)).collect::<Vec<_>>() };
        assert_eq!(words(false), ["Acts", "T1-T10", "T11-T15", "T16+"]);
        assert_eq!(words(true), ["Acts", "T1-T10", "T11-T15", "T16+"]);
    }
    #[test]
    fn the_highest_of_the_last_maps() {
        let mut a = Auto::read(&Value::Null, false);
        let mut seen = vec![];
        assert_eq!(a.target(&seen), None);
        for area in [83., 70., 71.] { push_area(&mut seen, area) }
        assert_eq!(a.target(&seen), Some(4));
        push_area(&mut seen, 72.);
        assert_eq!((seen.len(), a.target(&seen)), (3, Some(2)));
        a.paused = true;
        assert_eq!(a.target(&seen), None);
        assert_eq!(a.level_for(30.), 1);
    }
    #[test]
    fn a_kept_ladder() {
        let mut a = Auto::read(&Value::Null, false);
        // PoE 1's ladder isn't PoE 2's; one you changed stays.
        assert_eq!(Auto::read(&a.save(), true), Auto::read(&Value::Null, true));
        a.ladder[1].level = 5;
        assert_eq!(Auto::read(&a.save(), true), a);
        assert_eq!(Auto::read(&json!({ "on": false, "ladder": [{ "from": "x" }] }), false), Auto { on: false, ..Auto::read(&Value::Null, false) });
    }
}
