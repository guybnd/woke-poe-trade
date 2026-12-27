//! A run looked at: what each act went on, its levels, and the time in every
//! zone or step beside the run it's compared with.
use super::*;
use crate::feature::Found;
use crate::runs::{Leave, Rules, Run};
use crate::timeline::{Review, Timeline, Visit, end_sec, town_sec};
use gpui::AnyElement;
use std::rc::Rc;
use woke_ui::parts::blocks::{At as Block2, Bar, Block, PLAIN, QUIET, blocks};
use woke_ui::parts::chart::{Chart, Line, Mark, Scale, Side, chart, key};
use woke_ui::parts::choose::segmented;
use woke_ui::parts::in_sight::in_sight;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum View { Zones, Steps }
const COUNT: f32 = 22.;
const TIME: f32 = 58.;

pub struct Looked<'a> {
    pub rules: Rules,
    pub run: &'a Run,
    pub mine: &'a Found,
    pub cmp: Option<(&'a Run, Option<&'a Found>)>,
    /// The other run's name.
    pub beside: String,
    pub leave: Leave,
    /// Its time now, when it's still going, and the area you're in.
    pub now: Option<i64>,
    pub area: Option<&'a str>,
    pub view: View,
    /// The block the mouse is on.
    pub lit: Option<Block2>,
    pub point_at: On<Option<Block2>>,
    pub set_view: On<View>,
}

/// With its timeline, and the time left out gone from both.
struct Cut { run: Run, review: Option<Review> }
impl Cut {
    fn of(run: &Run, tl: Option<&Timeline>, end: Option<i64>, l: &Looked) -> Cut {
        match tl {
            Some(tl) => { let r = Review { run: run.clone(), tl: tl.clone(), end, rules: l.rules }.without(l.leave); Cut { run: r.run.clone(), review: Some(r) } }
            None => Cut { run: run.without(l.leave, 0), review: None },
        }
    }
    fn act(&self, act: i64, rules: Rules) -> Option<i64> { rules.segment(&self.run, act) }
}
fn there(f: &Found) -> Option<&Timeline> { if let Found::Here(tl) = f { Some(tl) } else { None } }
fn less(a: Option<i64>, b: Option<i64>) -> Option<i64> { a.zip(b).map(|(a, b)| a - b) }
fn died(n: usize) -> String { if n == 1 { "Died here".into() } else { format!("Died here {n} times") } }
fn skull(id: impl Into<ElementId>, n: usize, always: bool) -> Option<Stateful<Div>> {
    (n > 0).then(|| div().placed(id).flex().flex_none().items_center().gap(px(3.)).num(XS).text_color(DOWN).child(icon('\u{f54c}', XS)).when(always || n > 1, |d| d.child(n.to_string())).tooltip(tip(died(n))))
}

/// What scrolls under the switches.
pub fn review(l: &Looked) -> Vec<AnyElement> {
    let rules = l.rules;
    let end = l.now.map(|ms| ms.div_euclid(1000)).or_else(|| end_sec(l.run));
    let tl = there(l.mine);
    let (mine, theirs) = (Cut::of(l.run, tl, end, l), l.cmp.map(|(run, found)| Cut::of(run, found.and_then(there), end_sec(run), l)));
    let other = theirs.as_ref().and_then(|t| t.review.as_ref());
    let act_gap = |act: i64| less(mine.act(act, rules), theirs.as_ref().and_then(|t| t.act(act, rules)));
    let full = tl.map(|tl| Review { run: l.run.clone(), tl: tl.clone(), end, rules });
    let mut out = vec![summary(l, &mine, full.as_ref()).into_any_element()];
    let shown = mine.review.as_ref().filter(|r| !r.tl.ev.is_empty());
    // With nothing beside it there's no difference, and the names get the room.
    let beside = l.cmp.is_some();
    let act_row = |i: usize, act: i64| row(("act", i)).text_color(ACCENT).child(first().label(MD).child(rules.label(act))).child(cell(COUNT)).child(time(TIME, mine.act(act, rules))).when(beside, |d| d.child(gap(GAP, act_gap(act), NONE))).into_any_element();
    let heads = |what: &'static str, times: &'static str| head().child(first().child(what)).child(cell(COUNT).child(times)).child(cell(TIME).child("Time")).when(beside, |d| d.child(cell(GAP).num(MD).child("±"))).into_any_element();

    let Some(r) = shown else {
        if matches!(l.mine, Found::Loading | Found::Reading) { out.push(waiting(l).into_any_element()); return out }
        let why = if !l.run.finished { "Nothing recorded yet. Zones show here as you enter them." }
            else if matches!(l.mine, Found::None { gone: true } | Found::Here(_)) { "Client.txt no longer has this run. Act splits only." } else { "No timeline for this run. Act splits only." };
        out.push(nothing('\u{f4d7}', why).into_any_element());
        out.push(heads("Act", ""));
        out.extend(mine.run.splits.iter().enumerate().map(|(i, s)| {
            row(("act", i)).child(first().child(rules.label(s.act)).children(s.level.map(|l| div().text_color(FAINT).child(format!("lv {l}"))))).child(cell(COUNT)).child(time(TIME, mine.act(s.act, rules))).when(beside, |d| d.child(gap(GAP, act_gap(s.act), NONE))).into_any_element()
        }));
        return out
    };

    out.push(acts(l, &mine, r, full.as_ref().map_or(0, |f| f.tl.deaths())).into_any_element());
    if let Some(c) = levels(l, r, other) { out.push(c.into_any_element()) }
    let steps = r.steps(other);
    if !steps.is_empty() {
        out.push(div().flex().flex_none().justify_center().px(px(PAD)).py(px(6.)).border_b_1().border_color(LINE)
            .child(segmented("view", l.view, &[(View::Zones, "Zones", None, FG), (View::Steps, "Steps", None, FG)], l.set_view.clone())).into_any_element());
    }
    // Hundreds of them: only those in sight are made.
    let line = |make: Box<dyn FnOnce() -> AnyElement>| in_sight(row_height().into(), move |_, _| make()).into_any_element();
    if l.view == View::Steps && !steps.is_empty() {
        out.push(heads("Step", ""));
        let mut last = None;
        for (i, s) in steps.into_iter().enumerate() {
            if last.replace(s.act) != Some(s.act) { out.push(act_row(i, s.act)) }
            out.push(line(Box::new(move || {
                let words: SharedString = s.text.into();
                row(("step", i)).child(div().flex_1().min_w_0().truncate().child(words.clone())).child(cell(COUNT)).child(time(TIME, s.took.map(|t| t * 1000))).when(beside, |d| d.child(gap(GAP, less(s.took, s.cmp_took).map(|t| t * 1000), NONE))).tooltip(tip(words)).into_any_element()
            })));
        }
        return out
    }
    out.push(heads("Zone", "×"));
    let zones = r.zones(other);
    let last = zones.last().map(|a| a.0);
    for (a, (act, all)) in zones.into_iter().enumerate() {
        out.push(act_row(a, act));
        for (i, z) in all.into_iter().enumerate().filter(|(_, z)| !(l.leave.town && z.town)) {
            let now = l.area == Some(z.area.as_str()) && last == Some(act);
            out.push(line(Box::new(move || {
                let name = div().min_w_0().truncate().child(z.name);
                row(("zone", a * 1000 + i)).when(z.town, |d| d.text_color(FAINT).tooltip(tip("Town or hideout"))).when(now, here)
                    .child(first().child(name).when(now, |d| d.child(div().flex_none().text_color(FAINT).child("· now"))).children(skull("deaths", z.deaths, false)))
                    .child(number(COUNT, if z.visits > 1 { z.visits.to_string() } else { String::new() }).text_color(FAINT))
                    .child(time(TIME, Some(z.sec * 1000))).when(beside, |d| d.child(gap(GAP, less(Some(z.sec), z.cmp_sec).map(|t| t * 1000), NONE))).into_any_element()
            })));
        }
    }
    out
}

/// Who, when, and the run in three numbers.
fn summary(l: &Looked, mine: &Cut, full: Option<&Review>) -> Div {
    let run = l.run;
    let who = [Some(if run.class_name.is_empty() { "Unknown".into() } else { run.class_name.clone() }), run.level.map(|l| l.to_string())].into_iter().flatten().collect::<Vec<_>>().join(" ");
    let named = |id: &'static str, name: &'static str, words: String| div().placed(id).flex().flex_none().items_center().gap(px(4.)).child(name).child(div().num(SM).child(words));
    // The real one, struck through when it's left out.
    let town = full.map(|r| town_sec(&r.visits()));
    let afk = l.leave.afk && full.is_some_and(|r| !r.tl.afk);
    let total = match l.now {
        Some(ms) => Some(mine.review.as_ref().and_then(|r| r.end).map_or(ms, |s| s * 1000)),
        None => l.rules.total(&mine.run).or(Some(if mine.run.splits.is_empty() { mine.run.elapsed_ms } else { mine.run.last_total() })),
    };
    // A long name or time puts the numbers on a line of their own.
    div().flex().flex_none().flex_wrap().items_center().justify_between().gap_x(px(8.)).gap_y(px(3.)).px(px(PAD)).py(px(6.)).border_b_1().border_color(LINE).body(SM).text_color(DIM).whitespace_nowrap()
        .child(div().flex_none().child(format!("{who} · {}", date(run.started_at))))
        .child(div().flex().flex_none().items_center().gap(px(8.))
            .children(full.map(|r| named("run-deaths", "Deaths", r.tl.deaths().to_string())))
            .children(town.map(|t| named("run-town", "Town", clock(t * 1000)).when(l.leave.town, |d| d.line_through().opacity(0.6).tooltip(tip("Left out of every time here")))))
            .child(div().flex().flex_none().items_center().gap(px(4.)).child("Run").children(rough("run-rough", afk, "AFK wasn't kept for this run, so its AFK time is still in")).child(div().placed("run-total").num(SM).child(total.map_or(NONE.into(), clock)))))
}

/// A bar for each act: a block is a zone, as wide as the time spent there.
fn acts(l: &Looked, mine: &Cut, r: &Review, deaths: usize) -> Div {
    let all = r.strips(!l.leave.town);
    let bars: Vec<Bar> = all.iter().map(|(act, visits)| Bar {
        label: l.rules.short(*act).into(), title: Some(l.rules.label(*act).into()),
        blocks: visits.iter().map(|v| Block { share: v.dur.unwrap_or(0).max(1) as f64, ink: if v.town { QUIET } else { PLAIN }, under: (v.deaths > 0).then_some(DOWN) }).collect(),
        end: mine.act(*act, l.rules).map_or(NONE.into(), |ms| clock(ms).into()),
    }).collect();
    let on: Option<&Visit> = l.lit.and_then(|(a, i)| all.get(a)?.1.get(i));
    let words = div().flex().items_center().gap(px(8.)).h(tall(18.)).body(XS).text_color(DIM).whitespace_nowrap().overflow_hidden();
    let words = match on {
        Some(v) => words.child(div().min_w_0().truncate().text_color(FG).child(v.name.clone())).child(div().digits().child(clock(v.dur.unwrap_or(0) * 1000))).children(v.level.map(|l| format!("lv {l}"))).children(skull("pointed-deaths", v.deaths, true)),
        // Nothing pointed at: that one can, and the run as a whole.
        None => words.child(icon('\u{f245}', px(10.)).text_color(FAINT).opacity(0.6)).child(r.summary()).when(deaths > 0, |d| d.child("·").child(div().flex().items_center().gap(px(4.)).child(icon('\u{f54c}', XS)).child(deaths.to_string()))),
    };
    under_line(div().px(px(PAD)).pt(px(6.)).pb(px(2.)).gap(px(3.)).child(blocks("acts", &bars, l.lit, l.point_at.clone())).child(words))
}
fn under_line(d: Div) -> Div { d.flex().flex_col().flex_none().border_b_1().border_color(LINE) }

/// Its level over the run's time, and the other run's.
fn levels(l: &Looked, mine: &Review, other: Option<&Review>) -> Option<Div> {
    let line = |r: &Review, make: fn(Vec<(f64, f64)>, f64) -> Line| {
        let all = r.tl.levels();
        let end = r.end.unwrap_or(all.last()?.0);
        Some((make(std::iter::once((0., 1.)).chain(all.iter().map(|(t, l)| (*t as f64, *l as f64))).collect(), end as f64), end))
    };
    let (own, end) = line(mine, Line::steps)?;
    let theirs = other.and_then(|r| line(r, Line::other_steps));
    let end = end.max(theirs.as_ref().map_or(0, |t| t.1)).max(1);
    // Where each act but the first began: not the split that ended the run.
    let marks = mine.run.splits.iter().filter(|s| !(l.run.finished && s.act == l.run.act)).map(|s| Mark { at: s.total_ms as f64 / 1000., label: "".into(), title: format!("{} done", l.rules.label(s.act)).into(), ink: LINE_STRONG }).collect();
    let keys = div().flex().items_center().gap(px(12.)).pb(px(6.)).child(key(&own, "Level").body(XS)).children(theirs.as_ref().map(|t| key(&t.0, l.beside.clone()).body(XS)))
        .when(mine.tl.rebuilt, |d| d.child(div().flex_1()).child(div().placed("rebuilt").body(XS).text_color(DIM).child("rebuilt").tooltip(tip("Rebuilt from Client.txt: times between act splits are estimates"))));
    let c = Chart {
        lines: theirs.map(|t| t.0).into_iter().chain([own]).collect(), span: Some((0., end as f64)), scale: Scale::Whole(10.), number: Rc::new(|v| format!("{v:.0}").into()),
        under: vec![(0., Side::Right, "0:00".into()), (end as f64, Side::Left, clock(end * 1000).into())], marks, height: 92., ..Chart::default()
    };
    Some(under_line(div().px(px(PAD)).pt(px(6.)).gap(px(2.)).child(chart("levels", c, None)).child(keys)))
}

/// Grey bars where the acts will be, so nothing jumps when they are there.
fn waiting(l: &Looked) -> Div {
    let run = l.cmp.map_or(l.run, |c| c.0);
    let n = if run.splits.is_empty() { run.act.max(3) } else { run.splits.len() as i64 }.clamp(2, 10);
    let words = if *l.mine == Found::Reading { "Reading Client.txt for this run" } else { "Loading" };
    under_line(div().px(px(PAD)).pt(px(6.)).pb(px(2.)).gap(px(3.))
        .children((0..n).map(|i| div().h(tall(15.)).flex().items_center().pl(wide(27.)).pr(wide(60.)).child(div().h(px(9.)).w(gpui::relative(1. - (i * 13 % 30) as f32 / 100.)).rounded(px(2.)).bg(PANEL_2))))
        .child(div().h(tall(18.)).flex().items_center().body(XS).text_color(FAINT).child(words)))
}
