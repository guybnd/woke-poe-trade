//! What a run that is over says: against your others of its name, its best
//! drops, each map's time, what it spent and kept, and what is worth a look.
use super::NetWorthWindow;
use super::bits::*;
use super::run_row::typed_box;
use super::runs::{drop_change, known};
use crate::ledger;
use crate::open_run::OpenRun;
use crate::run_edits::What;
use crate::runs::{count_label, small, unit_of, worth_without};
use crate::summary::{Drop, Summary, clock};
use crate::words;
use gpui::{AnyElement, App, Context, Div, Rgba, SharedString, Stateful, Window, div, prelude::*, px, relative};
use woke_net::js;
use woke_net::prices::units::format_amount;
use woke_sessions::maps::MapRun;
use woke_ui::parts::bits::measured;
use woke_ui::parts::item::{self, Named};
use woke_ui::parts::look::*;
use woke_ui::parts::profit::{Ask, Profit};
use woke_ui::places::{Placed as _, word};
use woke_ui::widgets::{picture, tip};

/// A map this many times over the middle one is a slow one.
const SLOW: f64 = 1.8;
const DROPS_HELP: &str = "What came into the tabs you track, by value.\n- **Currency** shows too, but its count also holds what you traded and sold.\n- **Plain maps and fragments** are left out: they count as restocks (Spent and kept). Special maps (Nightmare, Valdo...) show.\n- **Map tab**: a ticked one's special maps are read; its tier maps and the unique tab aren't.";
const GAP: f32 = 8.;

fn panel(id: &'static str, title: impl Into<SharedString>, more: Option<AnyElement>, right: Option<String>) -> Stateful<Div> {
    div().placed(id).flex().flex_col().gap(px(6.)).min_w_0().p(px(8.)).border_1().border_color(LINE)
        .child(div().flex().items_center().gap(px(8.)).child(div().min_w_0().truncate().label(SM).text_color(GOLD).child(title.into())).children(more).child(div().flex_1()).children(right.map(|t| div().flex_none().body(SM).text_color(DIM).child(t))))
}
fn small_words(text: impl Into<SharedString>) -> Div { div().body(SM).text_color(DIM).child(text.into()) }
fn key(ink: Rgba, text: impl Into<SharedString>) -> Div { div().flex().items_center().gap(px(4.)).child(div().flex_none().size(px(9.)).bg(ink)).child(text.into()) }
fn legend() -> Div { div().flex().flex_wrap().items_center().gap_x(px(12.)).gap_y(px(2.)).num(XS).text_color(DIM) }
/// In a sentence or beside another amount: with its unit, "3.2 div" or "40c".
fn money(ui: &Ui, chaos: f64) -> String { ui.s.unit.price(chaos) }
fn dim(c: Rgba, a: f32) -> Rgba { Rgba { a, ..c } }

pub fn draw(v: &NetWorthWindow, ui: &Ui, o: &OpenRun, s: &Summary, w: &mut Window, cx: &mut Context<NetWorthWindow>) -> AnyElement {
    let (wide, mark) = measured("summary-wide", 640., w, cx);
    let n = (((wide + GAP) / (272. + GAP)) as usize).clamp(1, 4);
    let each = (wide - GAP * (n as f32 - 1.)) / n as f32;
    let parts = [against(ui, o, s), drops(v, ui, o, s, each, w, cx), maps(s), spent(ui, o, s)];
    let mut parts = parts.into_iter().map(|p| p.w(px(each)).flex_none());
    let mut lines = vec![];
    while parts.len() > 0 { lines.push(div().flex().gap(px(GAP)).children(parts.by_ref().take(n))) }
    let mut look = panel("summary-tips", "Worth a look", None, None);
    for t in &s.tips { look = look.child(div().body(SM).child(bold(&format!("**{}.** {}", t.lead, t.text)))) }
    if s.tips.is_empty() { look = look.child(small_words("Nothing stood out.")) }
    let more = link("summary-details", ACCENT).body(SM).self_start().child("See every item in and out").on_click(ui.click(|v, _, _| v.runs.details()));
    div().placed("run-summary").relative().flex().flex_col().gap(px(GAP)).child(mark).children(lines).child(look.child(more)).into_any_element()
}

/// Each number beside what it is on your other runs of the name.
fn against(ui: &Ui, o: &OpenRun, s: &Summary) -> Stateful<Div> {
    let (name, t) = (&o.run.name, &o.totals);
    let title = format!("Vs your {name} runs");
    let Some(u) = &s.usual else { return panel("summary-vs", title, None, None).child(small_words(format!("Your first {name} run. The next one with this name is compared to it."))) };
    let unit = unit_of(t.maps, t.fights);
    let rows = [(format!("Per {unit}"), t.per_map, u.per_map, false), ("Per hour".into(), o.per_hour, u.per_hour, false), (format!("Cost a {unit}"), t.cost_per_map, u.cost_per_map, true)];
    let mut all = vec![];
    for (label, me, usual, lower) in rows {
        let (Some(me), Some(usual)) = (me, usual) else { continue };
        let a = against_text(me, usual, lower, |c| money(ui, c));
        let top = me.abs().max(usual.abs()).max(1e-9);
        let part = |n: f64| relative((n / top).max(0.) as f32);
        let says = format!("Your usual: {}. This run: {}", money(ui, usual), money(ui, me));
        all.push(div().flex().items_center().gap(px(6.)).body(SM).child(div().flex_none().w(px(88.)).truncate().text_color(DIM).child(label))
            .child(div().placed("vs-bar").relative().flex_1().min_w(px(48.)).h(px(8.)).bg(LINE).child(div().absolute().left_0().top_0().bottom_0().w(part(usual)).bg(LINE_STRONG)).child(div().absolute().left_0().top(px(2.)).bottom(px(2.)).w(part(me)).bg(dim(GOLD, 0.6))).tooltip(tip(says)))
            .child(div().flex_none().whitespace_nowrap().child(money(ui, me)))
            .child(div().flex_none().w(px(88.)).flex().justify_end().num(XS).whitespace_nowrap().text_color(match a.1 { None => DIM, Some(true) => UP, Some(false) => DOWN }).child(a.0)));
    }
    let foot = if all.is_empty() { small_words("No maps to compare per map or per hour yet.") } else { legend().child(key(LINE_STRONG, "Usual")).child(key(dim(GOLD, 0.6), "This run")) };
    panel("summary-vs", title, None, Some(format!("{} · {}", words::many(u.count, "earlier run", "earlier runs"), count_label(u.maps, u.fights)))).children(all).child(foot)
}
/// "▲ 1.2 (30%)", and whether that is good. A small step is as usual.
fn against_text(me: f64, usual: f64, lower: bool, money: impl Fn(f64) -> String) -> (String, Option<bool>) {
    let diff = me - usual;
    let share = (usual.abs() > 1e-9).then(|| diff / usual.abs());
    if diff.abs() < 0.05 || share.is_some_and(|s| s.abs() < 0.02) { return ("as usual".into(), None) }
    let part = share.filter(|s| s.abs() < 10.).map_or(String::new(), |s| format!(" ({}%)", js::num(js::round(s.abs() * 100.))));
    (format!("{} {}{part}", if diff > 0. { "▲" } else { "▼" }, money(diff.abs())), Some((diff < 0.) == lower))
}

fn drops(v: &NetWorthWindow, ui: &Ui, o: &OpenRun, s: &Summary, wide: f32, w: &mut Window, cx: &mut Context<NetWorthWindow>) -> Stateful<Div> {
    let info = woke_ui::parts::bits::info("drops-info", DROPS_HELP);
    let p = panel("summary-drops", "Best drops", Some(info.into_any_element()), None);
    // Its frame and the room in it.
    let room = wide - 18.;
    let n = (((room + 4.) / (152. + 4.)) as usize).max(1);
    let each = (room - 4. * (n as f32 - 1.)) / n as f32;
    let tiles: Vec<AnyElement> = s.drops.iter().map(|d| tile(v, ui, &o.run.id, d, each, w, cx)).collect();
    let p = if tiles.is_empty() { p.child(small_words("Nothing came in.")) } else { p.child(div().flex().flex_wrap().gap(px(4.)).children(tiles)) };
    p.children(sample(ui, o).map(|t| small_words(t).pl(px(6.)).border_l_2().border_color(LINE_STRONG)))
}
/// How much of the profit one drop is.
fn sample(ui: &Ui, o: &OpenRun) -> Option<String> {
    let (t, top) = (&o.totals, o.run.top_drop()?);
    let n = t.runs();
    if n <= 0. || t.profit <= 0. { return None }
    let few = small(n, t.profit, Some(&top));
    let share = js::num(js::round((top.chaos / t.profit).min(1.) * 100.));
    let (without, u) = (words::signed_by((t.profit - top.chaos) / n, |c| money(ui, c)), unit_of(t.maps, t.fights));
    Some(match few {
        Some(f) if f.share.is_some() => format!("{} is {share}% of the profit. Without it: {without} a {u}.", top.name),
        Some(f) if f.few => format!("Only {} {}, so per {u} can swing a lot.{}", js::num(n), if u == "run" { "maps and fights".into() } else { format!("{u}s") }, if worth_without(Some(&top), t.profit) { format!(" Without {}: {without} a {u}.", top.name) } else { String::new() }),
        _ => format!("The top drop is {share}% of the profit: per {u} holds up without it ({without})."),
    })
}
fn tile(v: &NetWorthWindow, ui: &Ui, run: &str, d: &Drop, wide: f32, w: &mut Window, cx: &mut App) -> AnyElement {
    let id = SharedString::from(format!("drop {}", d.manual.as_ref().unwrap_or(&d.key)));
    let of = known(v, ui, (!d.key.starts_with("manual:")).then_some(&*d.key), &d.name).count(d.count);
    let what = d.manual.clone().map_or_else(|| What::Item(d.key.clone()), What::Manual);
    let p = Profit { leaves: d.manual.is_none(), removes: d.manual.is_some(), words: (if d.edited { "Change my price…" } else { "Set my price…" }, "Back to as read"), ..Profit::read(d.out, d.edited) };
    let one = d.chaos / d.count.max(1.);
    let (rid, box_id, name) = (run.to_string(), id.clone(), d.name.clone());
    let act = ui.does(move |v, a: Ask, w, cx| if a == Ask::Edit {
        let (run, what) = (rid.clone(), what.clone());
        v.type_over(box_id.clone(), six(one), true, move |v, text| if let Some(n) = text.replace(',', ".").parse::<f64>().ok().filter(|n| n.is_finite() && *n >= 0.) { drop_change(v, &run, what.clone(), n) }, w, cx)
    } else { v.change_run(&rid, &what, a, &name) });
    let text = SharedString::from(d.name.clone());
    let price = typed_box(v.runs.typed.as_ref(), &id, 70.).unwrap_or_else(|| {
        let n = p.number("drop-price", ui.sum(one, 11.), &act);
        if d.count > 1. { n.tooltip(tip(format!("{} for {}", money(ui, d.chaos), format_amount(d.count)))) } else { n }.into_any_element()
    });
    p.row(id.clone(), of.named().clone(), &ui.popups, &act, w, cx).w(px(wide)).gap(px(6.)).px(px(4.)).py(px(3.)).border_1().border_color(LINE)
        .child(div().flex_none().when(d.out, |d| d.opacity(0.5)).child(art(&d.icon, 32.)))
        .child(div().relative().flex().flex_col().flex_1().min_w_0().body(SM)
            .child(of.tipped(div().placed("name").min_w_0().truncate().when(d.out, |d| d.line_through().text_color(DIM))).children(word(|| text.clone())).child(text))
            .child(div().flex().items_center().gap(px(4.)).num(XS).text_color(DIM).children((d.count > 1.).then(|| format!("{} ×", format_amount(d.count)))).child(price).children(p.tag()))
            .child(p.acts(id, of.named().clone(), &ui.popups, &act))).into_any_element()
}
/// Six digits, as short as they go.
fn six(n: f64) -> String {
    if n == 0. { return "0".into() }
    let by = 10f64.powi(5 - n.abs().log10().floor() as i32);
    js::num(((n * by).round() / by * 1e9).round() / 1e9)
}

/// What a line of the log stands for, as its art.
fn mechanic(label: &str) -> Option<AnyElement> {
    let of = |name: &str| item::art(&Named::new(name.to_string()), 14., '\u{f128}');
    Some(match label {
        "Einhar" => of("Bestiary Scarab"),
        "Alva" => picture("incursion.png", 14.),
        "Niko" => picture("delve.png", 14.),
        "Jun" => picture("veiled.png", 14.),
        "Envoy" => picture("maven-witness.png", 14.),
        "Delirium" => of("Simulacrum Splinter"),
        "Blight" => of("Clear Oil"),
        "Zana" => picture("maps/normal.png", 14.),
        "Harvest" => of("Wild Crystallised Lifeforce"),
        "Expedition" => of("Exotic Coinage"),
        "Mirage" => of("Coin of Restoration"),
        "Starfall Crater" => of("Kalguuran Scarab"),
        _ => return None,
    })
}
fn maps(s: &Summary) -> Stateful<Div> {
    let p = panel("summary-maps", "Map times", None, s.average.map(|a| format!("avg {} · {}", clock(a), words::many(s.deaths as usize, "death", "deaths"))));
    if s.maps.is_empty() { return p.child(small_words("No map times: Client.txt didn't cover this run.")) }
    const HIGH: f32 = 64.;
    let met: Vec<Vec<AnyElement>> = s.maps.iter().map(|m| m.npcs.iter().filter_map(|n| mechanic(n)).collect()).collect();
    let any = met.iter().any(|m| !m.is_empty());
    let over = s.maps.iter().zip(&met).map(|(m, a)| a.len() as f32 * 15. + if m.deaths > 0 { 6. } else { 0. }).fold(0., f32::max);
    let most = s.maps.iter().map(|m| m.map_ms as f64).fold(1., f64::max);
    let slow = s.median.filter(|_| s.maps.len() >= 6).map(|m| m * SLOW);
    let is_slow = |m: &MapRun| slow.is_some_and(|s| m.map_ms as f64 > s);
    let avg = s.average.map(|a| (a / most) as f32);
    let bars = s.maps.iter().zip(met).enumerate().map(|(i, (m, signs))| {
        let mut says = format!("{} · {} · entered {}", m.name, clock(m.map_ms as f64), ledger::clock(m.entered_at));
        if m.deaths > 0 { says += &format!(" · {}", words::many(m.deaths as usize, "death", "deaths")) }
        if !m.npcs.is_empty() { says += &format!(" · {}", m.npcs.join(", ")) }
        let stack = (m.deaths > 0 || !signs.is_empty()).then(|| div().flex().flex_col_reverse().flex_none().items_center().gap(px(1.)).mb(px(2.)).children((m.deaths > 0).then(|| div().flex_none().size(px(4.)).rounded_full().bg(DOWN))).children(signs));
        // Its signs may be wider than the bar.
        div().id(i).flex().flex_col().justify_end().items_center().flex_1().min_w(px(2.)).h_full().children(stack)
            .child(div().flex_none().w_full().h(px(HIGH * (m.map_ms as f64 / most).max(0.04) as f32)).bg(if is_slow(m) { dim(GOLD, 0.7) } else { LINE_STRONG }).hover(|s| s.bg(GOLD))).tooltip(tip(says))
    });
    let line = avg.map(|a| div().absolute().left_0().right_0().bottom(px(HIGH * a)).border_t_1().border_dashed().border_color(DIM));
    p.child(div().placed("map-bars").relative().flex().items_end().gap(px(2.)).h(px(HIGH + over)).border_b_1().border_color(LINE_STRONG).children(bars).children(line))
        .child(legend().children(s.maps.iter().any(is_slow).then(|| key(dim(GOLD, 0.7), "Slow"))).children((s.deaths > 0).then(|| div().flex().items_center().gap(px(4.)).child(div().size(px(5.)).rounded_full().bg(DOWN)).child("Death")))
            .children(avg.map(|_| div().flex().items_center().gap(px(4.)).child(div().w(px(9.)).border_t_1().border_dashed().border_color(DIM)).child("Average"))).children(any.then_some("Icons: mechanics met")))
}

fn spent(ui: &Ui, o: &OpenRun, s: &Summary) -> Stateful<Div> {
    let p = panel("summary-spent", "Spent and kept", None, None);
    if s.spent <= 0. { return p.child(small_words("Nothing spent that the stash or your kit shows.")) }
    let profit = o.totals.profit;
    let (red, green) = (dim(DOWN, 0.7), dim(UP, 0.7));
    let whole = s.spent + profit.max(0.);
    let bar = div().flex().h(px(12.)).border_1().border_color(LINE_STRONG).child(div().h_full().w(relative((s.spent / whole) as f32)).bg(red)).children((profit > 0.).then(|| div().h_full().flex_1().bg(green)));
    let on = if s.spent_on.is_empty() { String::new() } else { format!(" ({})", s.spent_on.join(", ")) };
    p.child(bar).child(legend().child(key(red, format!("Spent {}{on}", money(ui, s.spent)))).child(key(green, format!("Kept {}", money(ui, profit)))))
        .children(match s.returned { Some(r) => Some(format!("It brought back {}× what it spent.", js::to_fixed(r, 1))), None if profit <= 0. => Some("The run didn't make back what it spent.".into()), None => None }.map(small_words))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_number_against_the_usual() {
        let say = |me, usual, lower| against_text(me, usual, lower, |c| format!("{c:.1}"));
        assert_eq!(say(13., 10., false), ("▲ 3.0 (30%)".into(), Some(true)));
        assert_eq!(say(13., 10., true), ("▲ 3.0 (30%)".into(), Some(false)));
        assert_eq!(say(8., 10., true), ("▼ 2.0 (20%)".into(), Some(true)));
        assert_eq!(say(10.1, 10., false), ("as usual".into(), None), "under a fiftieth");
        assert_eq!(say(5., 0., false), ("▲ 5.0".into(), Some(true)), "nothing to be a part of");
        assert_eq!(say(200., 10., false).0, "▲ 190.0", "ten times over says no part");
    }
    #[test]
    fn a_price_box_opens_with_six_digits() { assert_eq!([six(123.456789), six(0.0012345678), six(0.), six(1234567.)], ["123.457", "0.00123457", "0", "1234570"]) }
}
