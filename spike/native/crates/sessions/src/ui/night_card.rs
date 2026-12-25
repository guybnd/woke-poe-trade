//! A play session in short: its strip and its ten numbers. On top of the
//! window's tabs, and the card over the game.
use super::words::{self, Money};
use crate::feature::State;
use crate::night::{Best, Night, Shows, Tile as Fact, farming_profit, tiles as facts};
use crate::rates::RateTime;
use crate::sales;
use gpui::{Entity, IntoElement, SharedString, Stateful, Div, div, prelude::*, px};
use woke_ui::parts::choose::segmented_told;
use woke_ui::parts::item::{Named, art, names};
use woke_ui::parts::look::*;
use woke_ui::parts::popup::Popups;
use woke_ui::parts::price::window_price;
use woke_ui::parts::strip::{Fill, Mark, Part, strip};
use woke_ui::parts::tiles::{Tile, tiles};
use woke_ui::parts::{On, on};
use woke_ui::places::{Placed as _, word};

/// One that ended is still the one shown for so long.
const RECENT: i64 = 12 * 3_600_000;

/// Which one stands on top: the one picked, else the one going on, else the last when it's of today.
pub fn on_top<'a>(s: &'a State, picked: Option<&str>, now: i64) -> Option<(&'a Night, bool)> {
    let last = || s.nights.first().filter(|n| now - n.ended_at < RECENT).map(|n| (n, false));
    all(s).find(|n| Some(n.0.id.as_str()) == picked).or_else(|| s.live.as_deref().map(|n| (n, true))).or_else(last)
}
/// The one going on first.
pub fn all(s: &State) -> impl Iterator<Item = (&Night, bool)> { s.live.as_deref().map(|n| (n, true)).into_iter().chain(s.nights.iter().map(|n| (n, false))) }

pub struct Earned { pub chaos: f64, pub from: String }
/// From the stash reads in it, else what you sold (PoE 2) or Farming's loot (PoE 1).
pub fn earned(s: &State, n: &Night, live: bool) -> Option<Earned> {
    if let Some(chaos) = n.profit_chaos { return Some(Earned { chaos, from: "From stash reads (Net worth)".into() }) }
    let mut next = None;
    for (x, _) in all(s) { if x.id == n.id { break } next = Some(x.started_at) }
    if s.poe2 { return sales::profit(s.desk.sold.as_ref()?, sales::window(n, next, live)).map(|p| Earned { chaos: p.chaos, from: p.words() }) }
    farming_profit(n, next, &s.desk.farmed).map(|(chaos, of)| Earned { chaos, from: format!("From Farming's loot, {}", words::many(of, "session", "sessions")) })
}

/// What every per hour of the app counts.
pub fn per_hour_of(id: &'static str, now: RateTime, set: On<RateTime>) -> Stateful<Div> {
    segmented_told(id, now, &[
        (RateTime::Play, "Play", "Maps and other areas. Hideout, town, AFK and game closed left out.\nEvery per hour in the app uses this."),
        (RateTime::Hub, "+ Hideout", "Hideout and town count too. AFK and game closed left out.\nEvery per hour in the app uses this."),
        (RateTime::All, "All", "All time, AFK and game closed included.\nEvery per hour in the app uses this."),
    ], set)
}

pub fn parts(s: &State, n: &Night) -> Vec<Part> {
    n.strip.iter().map(|p| Part {
        long: p.ms as f64, tip: words::part(&s.desk.rules, n, p).into(), opens: p.map.is_some_and(|m| m < n.maps.len()),
        fill: if p.afk { Fill::Nothing } else if p.skipped { Fill::Faint } else if p.map.is_none() { Fill::Ticks } else { Fill::Full(ACCENT) },
    }).collect()
}

fn tile(s: &State, n: &Night, t: &Fact, from: Option<&Earned>, hours: &str) -> Tile {
    let money = Money(s.desk.rates);
    let price = |text: String| window_price(&text, MD.into(), s.poe2).into_any_element();
    let plain = |text: String| div().children(word(|| format!("{} {text}", t.label))).child(text).into_any_element();
    let shown = match t.value {
        None => Tile::none(t.label),
        Some(v) => Tile::new(t.label, match t.shows {
            Shows::Signed => price(words::signed(v, |c| money.night(c, n.divine))),
            Shows::Chaos => price(money.night(v, n.divine)),
            Shows::Duration => plain(words::duration(v)),
            Shows::Clock => plain(words::clock(v)),
            Shows::Rate => plain(woke_net::js::to_fixed(v, 1)),
            Shows::Count => plain(woke_net::js::num(v)),
        }).ink(match t.key { "profit" | "perMap" if v < 0. => DOWN, "profit" | "perMap" => UP, "deaths" if v > 0. => DOWN, _ => FG }),
    };
    shown.tip(match t.key {
        "profit" => from.map_or("No stash read or sales this session".into(), |f| f.from.clone()),
        "perHour" | "mapsPerHour" => hours.to_string(),
        "perMap" if s.poe2 && n.profit_chaos.is_none() => "What sold during the session, shared out over its maps".into(),
        "perMap" => "Profit shared out over the maps run".into(),
        "out" | "other" => match t.label {
            "Hideout" => "Hideout and town, AFK left out",
            "Other" => "Out of maps but not in the hideout: Delve, Heist, the lab, bosses, vaults, game closed. AFK left out",
            _ => "Hideout, town, vaults and anything else that isn't a map, AFK left out",
        }.into(),
        "afk" => "AFK in the game, left out of the time played. 15 minutes AFK ends the session".into(),
        "break" => "Longest break: the longest time out of maps between two maps".into(),
        _ => String::new(),
    })
}
fn best(s: &State, n: &Night, b: &Best, popups: &Entity<Popups>) -> impl IntoElement + use<> {
    let named = Named::new(SharedString::from(b.item().to_string()));
    div().flex().items_center().gap(px(4.)).min_w_0().child(art(&named, 16., '\u{f005}'))
        .child(names(div().placed("best-drop"), named, popups, Vec::new).min_w_0().truncate().child(b.name.clone())).child("·")
        .child(window_price(&Money(s.desk.rates).night(b.chaos, n.divine), SM.into(), s.poe2))
}

/// `selected` and `pick`: a map, by when you entered it.
pub fn night_card(s: &State, n: &Night, live: bool, selected: Option<i64>, pick: Option<On<i64>>, per: On<RateTime>, popups: &Entity<Popups>) -> Div {
    let from = earned(s, n, live);
    let time = s.desk.time;
    let ms = n.rate_ms(time) as f64;
    let left = if n.hub_ms.is_none() && time == RateTime::Play { "hideout time not recorded for this session" } else { time.left_out() };
    let hours = format!("Per hour of {}: {left}\nPlay, + Hideout or All changes what counts, in every tool at once", words::duration(ms));
    let entered: Vec<Option<i64>> = n.strip.iter().map(|p| p.map.and_then(|m| n.maps.get(m)).map(|m| m.entered_at)).collect();
    let picked = selected.and_then(|at| entered.iter().position(|e| *e == Some(at)));
    let pick = pick.map(|pick| on(move |i: usize, w: &mut gpui::Window, cx: &mut gpui::App| if let Some(at) = entered.get(i).copied().flatten() { pick(at, w, cx) }));
    let marks = n.deaths_at.iter().map(|at| Mark { at: (at - n.started_at) as f64, ink: DOWN }).collect();
    let long = format!("{} · {}", words::duration(n.played_ms() as f64), words::maps(n.maps.len()));
    let line = || div().flex().flex_wrap().items_center().gap_x(px(12.)).gap_y(px(2.)).num(SM);
    let many = n.level_ups.as_ref().is_some_and(|l| l.len() > 1);
    div().flex().flex_col().flex_none().gap(px(4.)).px(px(12.)).pt(px(4.)).pb(px(6.))
        .child(div().flex().items_baseline().gap(px(8.))
            .child(div().label(px(14.5)).text_color(ACCENT).whitespace_nowrap().children(word(|| words::night_title(n, live))).child(words::night_title(n, live)))
            .child(div().num(XS).text_color(DIM).whitespace_nowrap().child(if live { format!("since {}", words::time(n.started_at)) } else { format!("{} \u{2192} {}", words::time(n.started_at), words::time(n.ended_at)) }))
            .child(div().ml_auto().num(XS).whitespace_nowrap().children(word(|| long.clone())).child(long)))
        .child(div().py(px(3.)).child(strip("night-strip", parts(s, n), marks, picked, pick)))
        .child(tiles("night-tiles", 5, facts(n, from.as_ref().map(|f| f.chaos), ms).iter().map(|t| tile(s, n, t, from.as_ref(), &hours).plain()).collect()))
        .child(div().flex().justify_end().child(per_hour_of("card-per-hour", time, per)))
        .when_some(n.level_ups.as_ref().filter(|l| !l.is_empty()), |d, ups| d.child(line().children(ups.iter().map(|l| div().flex().gap(px(4.))
            .child(div().text_color(DIM).child(if many { l.char.clone() } else { "Level".into() })).children(word(|| format!("{} \u{2192} {}", l.from, l.to))).child(format!("{} \u{2192} {}", l.from, l.to))))))
        .when_some(n.best.as_ref(), |d, b| d.child(line().child(best(s, n, b, popups))))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sales::Sold;
    use std::sync::Arc;
    const HOUR: i64 = 3_600_000;
    fn night(from: i64, to: i64) -> Night { Night { id: from.to_string(), started_at: from * HOUR, ended_at: to * HOUR, ..Night::default() } }
    #[test]
    fn the_one_on_top() {
        let mut s = State { nights: Arc::new(vec![night(10, 12), night(1, 3)]), ..State::default() };
        assert_eq!(on_top(&s, None, 20 * HOUR).map(|n| n.0.id.as_str()), Some("10"));
        assert!(on_top(&s, None, 24 * HOUR).is_none());
        assert_eq!(on_top(&s, Some("1"), 90 * HOUR).map(|n| n.0.id.as_str()), Some("1"));
        s.live = Some(Arc::new(night(30, 31)));
        assert!(on_top(&s, Some("gone"), 31 * HOUR).is_some_and(|n| n.1 && n.0.id == "30"));
    }
    #[test]
    fn where_its_profit_is_from() {
        let mut s = State { nights: Arc::new(vec![night(10, 12), night(1, 3)]), ..State::default() };
        s.desk.farmed = Arc::new(vec![(2 * HOUR, 50.), (11 * HOUR, 7.)]);
        let of = |s: &State, i: usize| earned(s, &s.nights[i], false).map(|e| e.chaos);
        assert_eq!((of(&s, 0), of(&s, 1)), (Some(7.), Some(50.)));
        s.poe2 = true;
        assert_eq!(of(&s, 0), None);
        s.desk.sold = Some(Arc::new(vec![Sold { at: 11 * HOUR, chaos: Some(3.) }]));
        assert_eq!((of(&s, 0), of(&s, 1)), (Some(3.), None));
        Arc::make_mut(&mut s.nights)[0].profit_chaos = Some(-4.);
        assert_eq!(of(&s, 0), Some(-4.));
    }
}
