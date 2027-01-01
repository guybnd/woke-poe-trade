//! The summary of the map you just left, over the game.
use super::history::mechanic;
use super::words::{self, clock};
use crate::after::{After, Usual};
use gpui::{IntoElement, Rgba, Stateful, div, prelude::*, px, relative};
use woke_dock::play::{Ink, PopSize, Popped};
use woke_play::areas::Rules;
use woke_ui::parts::look::*;
use woke_ui::parts::states::chip;
use woke_ui::places::{Placed as _, word};

/// Under a second is no difference.
fn against(ms: f64) -> (String, Rgba) {
    if ms.abs() < 1000. { return ("\u{b1}0:00".into(), DIM) }
    (words::signed(ms, clock), if ms < 0. { UP } else { DOWN })
}
fn pair(name: impl IntoElement, value: impl IntoElement) -> gpui::Div { div().flex().justify_between().gap(px(8.)).whitespace_nowrap().child(div().min_w_0().truncate().text_color(DIM).child(name)).child(div().flex().flex_none().gap(px(4.)).child(value)) }

/// `bar`: the run whose bar the mouse is on. `asks`: its cog was clicked, what that offers stands at the foot.
#[allow(clippy::too_many_arguments)]
pub(super) fn after(a: &After, rules: &Rules, at: Option<(f32, f32)>, size: Option<PopSize>, bar: Option<usize>, asks: bool, ink: &Ink) -> Popped {
    let took = a.run.map_ms as f64;
    let say = |t: String| word(move || t);
    let lead = div().flex_none().child(div().label(px(44.)).line_height(px(46.)).text_color(GOLD).children(say(clock(took))).child(clock(took)))
        .children(a.usual.map(|u| {
            let (text, tone) = against(took - u.ms());
            div().flex().gap(px(4.)).num(MD).whitespace_nowrap().child(div().text_color(tone).child(text)).child(div().text_color(DIM).child(match u { Usual::Hour(..) => "vs 1h avg", Usual::Maps(_) => "vs usual" }))
        }));
    let hour = a.usual.filter(|u| matches!(u, Usual::Hour(..))).map(Usual::ms);
    let most = a.runs.iter().map(|r| *r as f64).fold(hour.unwrap_or(0.), f64::max).max(1.) * 1.05;
    let share = |ms: f64| relative((ms / most) as f32);
    let now = a.runs.len() - 1;
    let bars = (a.runs.len() > 1).then(|| div().relative().flex().flex_none().items_end().gap(px(3.)).map(|d| if size.is_some_and(|s| s.tall.is_some()) { d.self_stretch().min_h(px(40.)) } else { d.h(px(40.)) })
        .children(a.runs.iter().enumerate().map(|(i, ms)| {
            let (on, off) = (ink.tells("bar", &i.to_string()), ink.tells("bar-left", &i.to_string()));
            // The whole column hears the mouse, so that a low bar is easy to point at.
            let col: Stateful<_> = div().placed(("after-bar", i)).relative().w(px(9.)).self_stretch();
            col.child(div().absolute().left_0().right_0().bottom_0().h(share((*ms as f64).max(most * 0.08))).bg(if bar == Some(i) { INFO } else if i == now { GOLD } else { c(0x5a4c3a) })).on_hover(move |is, _, cx| if *is { on(cx) } else { off(cx) })
        }))
        .children(hour.map(|h| div().absolute().left(px(-3.)).right(px(-3.)).bottom(share(h)).border_t_1().border_dashed().border_color(Rgba { a: 0.7, ..GOLD }))));
    let diff = |ms: f64| { let (t, tone) = against(took - ms); div().text_color(tone).child(t) };
    let time = |ms: f64| div().flex().gap(px(4.)).child(clock(ms));
    let mut rows = vec![];
    match a.usual { Some(Usual::Hour(ms, n)) => rows.push(pair(format!("1h avg ({n})"), clock(ms))), Some(Usual::Maps(ms)) => rows.push(pair("Usual", clock(ms))), None => {} }
    // The run of the bar the mouse is on stands where the last map did.
    if let Some((i, ms)) = bar.and_then(|i| Some((i, *a.runs.get(i)? as f64))) {
        let name = if i == now { "This Map".to_string() } else { a.run.name.clone() };
        rows.push(pair(div().truncate().text_color(INFO).child(name), if i == now { time(ms) } else { time(ms).child(diff(ms)) }));
    } else if let Some((name, ms)) = &a.last {
        let of = if *name == a.run.name { "Last".to_string() } else { format!("Last {name}") };
        rows.push(pair(of, time(*ms as f64).child(diff(*ms as f64))));
    }
    if a.runs.len() > 1 { rows.push(pair("Best", clock(a.best as f64))) }
    let died = (a.run.deaths > 0).then(|| chip(false).text_color(DOWN).children(say(words::deaths(a.run.deaths))).child(words::deaths(a.run.deaths).replace("death", "Death")));
    let met = a.run.npcs.iter().map(|n| chip(false).children(mechanic(n)).child(n.clone()));
    let level = a.run.char_level.filter(|_| a.run.levels_gained > 0).map(|l| chip(false).text_color(ACCENT).child(format!("Level {}", l + a.run.levels_gained)));
    let foot = if asks {
        let small = |act: &str, text: &'static str| ink.does_there(chip(false).px(px(8.)).py(px(1.)).hover(|s| s.text_color(ACCENT).border_color(ACCENT)).children(word(|| text.to_string())).child(text), act.to_string(), act, "");
        div().flex().gap(px(6.)).child(small("pop-off", "Don't Show Again")).child(small("pop-settings", "Settings")).into_any_element()
    } else {
        div().flex().items_end().gap(px(8.)).child(div().flex().flex_1().min_w_0().flex_wrap().gap(px(4.)).children(died).children(met).children(level))
            .child(div().flex_none().text_size(SM).text_color(FAINT).mr(px(12.)).child(woke_ui::parts::help::line("[[Click]] to dismiss"))).into_any_element()
    };
    let body = div().flex().flex_col().flex_1().body(MD).text_color(FG)
        .child(div().flex_1().flex().items_center().gap(px(14.)).pt(px(8.)).pb(px(4.)).child(lead).children(bars).child(div().flex_1().min_w_0().num(MD).children(rows)))
        .child(div().h(px(1.)).mx(px(18.)).mt(px(4.)).mb(px(7.)).bg(LINE))
        .child(foot);
    Popped { title: a.run.name.clone(), small: rules.tier_text(a.run.area_level.max(0) as u32, &a.run.name), body: body.into_any_element(), at, size, cog: Some(("pop-cog", "Settings of This Summary")) }
}
