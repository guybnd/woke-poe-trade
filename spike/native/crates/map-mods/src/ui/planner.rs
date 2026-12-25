//! The Planner of both games (MapPlanner.vue, Poe2Planner.vue): pick a bonus,
//! tick the mods that give it, say how many of them it must have.
use super::bits::*;
use super::flow::flow;
use super::side::code;
use super::{MapModsWindow, Now};
use crate::bonus::Bonus;
use crate::feature::{Count, Do, Goal, Planned};
use crate::plan;
use crate::poe2::{plan as plan2, waystone_tip};
use crate::token::MAX_SEARCH;
use gpui::{FontWeight, HighlightStyle, StrikethroughStyle, AnyElement, App, Context, Div, SharedString, Window, div, prelude::*, px};
use std::sync::Arc;
use woke_price::maps::num;
use woke_ui::parts::bits::{ghost, info, spaced_width};
use woke_ui::parts::choose::{choose, number_or_none};
use woke_ui::parts::look::*;
use woke_ui::parts::on;
use woke_ui::parts::states::{chip_button, empty_with, sign};
use woke_ui::parts::tick::tick;
use woke_ui::places::{Placed as _, word};
use woke_ui::widgets::tip;

const COLUMNS: [(Bonus, &str); 6] = [(Bonus::Drops, "Drops"), (Bonus::Rarity, "Rarity"), (Bonus::Pack, "Pack"), (Bonus::Currency, "Currency"), (Bonus::Maps, "Maps"), (Bonus::Threads, "Threads")];

fn goal_words(g: Goal) -> &'static str { match g { Goal::One(g) => g.bonus().label(), Goal::Two(g) => g.word() } }
/// What the trade search asks for, in words.
fn asked(p: &Planned) -> String {
    let c = &p.counts;
    let mut all = vec![format!("{} or more of the {} ticked mods", c.need, p.ticked.len())];
    if c.pre > 0 { all.push(format!("{}+ ticked prefixes", c.pre)) }
    if c.suf > 0 { all.push(format!("{}+ ticked suffixes", c.suf)) }
    if p.total > 0. {
        match p.goal {
            Goal::One(plan::Goal::Pack) => all.push(format!("{}%+ pack size", num(p.total))),
            Goal::One(g) => all.push(format!("{}%+ more {}", num(p.total), g.bonus().thing())),
            Goal::Two(g) => all.push(format!("{}%+ {}", num(p.total), g.word().to_lowercase())),
        }
    }
    if p.tier > 0. { all.push(format!("tier {}+", num(p.tier))) }
    format!("{} with {}", if matches!(p.goal, Goal::Two(_)) { "Waystones" } else { "T17 maps" }, all.join(", "))
}

/// "… at least": the game's font has no sign for it.
fn least(words: impl Into<SharedString>) -> Div { div().flex().items_center().gap(px(4.)).child(words.into()).child(div().num(SM).child("≥")) }

impl MapModsWindow {
    pub(super) fn planner(&mut self, n: &Now, w: &mut Window, cx: &mut Context<Self>) -> (AnyElement, AnyElement) {
        let what = if self.at.poe2 { "the waystone mods" } else { "what each mod gives" };
        // With its file missing there is no plan, and never will be until it's read again.
        let Some(p) = n.s.plan.clone() else { return (waiting(n.s.failed || n.s.book.as_ref().is_some_and(|b| b.one().is_some_and(|b| b.bonuses.is_none()) || b.two().is_some_and(|b| b.mods.is_none())), what, &n.tell).into_any_element(), div().into_any_element()) };
        (self.plan_list(n, &p, w), self.plan_side(n, &p, w, cx))
    }
    fn plan_list(&self, n: &Now, p: &Arc<Planned>, w: &Window) -> AnyElement {
        let goals: Vec<(Goal, Pic)> = match p.goal { Goal::One(_) => plan::Goal::ALL.iter().map(|g| (Goal::One(*g), bonus_pic(g.bonus()))).collect(), Goal::Two(_) => plan2::GOALS.iter().map(|g| (Goal::Two(*g), reward_pic(*g))).collect() };
        let chips = div().flex().flex_wrap().items_center().gap(px(4.)).child(div().mr(px(4.)).body(SM).text_color(DIM).child("I want")).children(goals.into_iter().map(|(g, pic)| {
            let tell = n.tell.clone();
            chip_button(SharedString::from(format!("goal-{}", goal_words(g))), g == p.goal).child(pic.draw(15.)).child(goal_words(g)).on_click(move |_, _, _| tell(Do::PlanGoal(g)))
        }));
        let (how, reset) = match p.goal {
            Goal::One(g) => (format!("T17 mods that give it{}. Untick the ones your build can't run: they're avoided. Mods you rated avoid in Maps start unticked, and are avoided even when not listed.", if g == plan::Goal::Pack { " (the 17-20% ones; every mod gives about 5%)" } else { "" }), "Tick and untick by your Maps ratings again"),
            Goal::Two(_) => ("Waystone mods that add it. The best start ticked, as many as the stash search fits (8 at most); the rest are left out until you tick them. Untick the ones your build can't run: they're avoided. Mods you rated Bad start unticked, and are avoided even when not listed.".into(), "Tick and untick by your Waystones ratings again"),
        };
        let tell = n.tell.clone();
        let words = div().flex().items_center().gap(px(8.)).child(hint(how).flex_1().min_w_0()).when(p.counts.by_hand(), |d| d.child(ghost("reset-ticks").child("Reset ticks").tooltip(tip(reset)).on_click(move |_, _, _| tell(Do::PlanReset))));
        let top = div().flex().flex_col().flex_none().gap(px(6.)).px(px(PAD)).py(px(8.)).border_b_1().border_color(LINE).child(chips).child(words);
        let book = n.s.book.as_deref().map(|b| (b.one().and_then(|b| b.bonuses.as_ref()), b.two().and_then(|b| b.mods.as_ref())));
        // What each row adds, in its column, and which column is the one picked.
        let cells: Vec<Vec<String>> = p.rows.iter().map(|r| match (p.goal, book) {
            (Goal::One(_), Some((Some(b), _))) => COLUMNS.iter().map(|(c, _)| { let v = b.mods[r.at].of(*c); if v == 0. { "–".into() } else { format!("{}{}%", if c.is_more() { "+" } else { "" }, num(v)) } }).collect(),
            (Goal::Two(_), Some((_, Some(b)))) => plan2::GOALS.iter().map(|c| { let v = c.from(&b.waystone.mods[r.at]); if v == 0. { "–".into() } else { format!("{}%", num(v)) } }).collect(),
            _ => vec![],
        }).collect();
        let picked = match p.goal { Goal::One(g) => COLUMNS.iter().position(|c| c.0 == g.bonus()), Goal::Two(g) => plan2::GOALS.iter().position(|c| *c == g) };
        // Each column is as wide as what stands in it, so the mods have the rest.
        let run = |t: &str, family: &'static str, size: f32| spaced_width(t, family, 0., size * gpui::text_scale(), w) * 1.08 + 8.;
        let wide: Vec<f32> = (0..if matches!(p.goal, Goal::Two(_)) { plan2::GOALS.len() } else { COLUMNS.len() }).map(|i| {
            let head = if matches!(p.goal, Goal::Two(_)) { 22. } else { run(COLUMNS[i].1, BODY, 11.) };
            cells.iter().filter_map(|c| c.get(i)).max_by_key(|t| t.chars().count()).map_or(0., |t| run(t, NUM, 11.5)).max(head).ceil()
        }).collect();
        let heads: Vec<AnyElement> = match p.goal {
            Goal::One(_) => COLUMNS.iter().enumerate().map(|(i, (b, t))| div().id(b.key()).flex_none().w(px(wide[i])).pr(px(4.)).text_right().when(Some(i) == picked, |d| d.text_color(ACCENT).semibold()).child(*t).tooltip(tip(b.label())).into_any_element()).collect(),
            Goal::Two(_) => plan2::GOALS.iter().enumerate().map(|(i, r)| div().id(r.key()).flex().flex_none().justify_end().w(px(wide[i])).pr(px(4.)).child(reward_pic(*r).draw(14.)).tooltip(tip(format!("More {}", r.word()))).into_any_element()).collect(),
        };
        let row = || div().flex().w_full().items_center().pl(px(PAD));
        let head = row().pr(self.plan.bar_room()).flex_none().py(px(4.)).body(XS).text_color(DIM).border_b_1().border_color(LINE_SOFT).child(div().flex_none().w(px(26.)))
            .child(div().flex().flex_1().items_center().gap(px(4.)).child("Mod").child(affix(true)).child("prefix").child(affix(false)).child("suffix")).children(heads);
        let rows = p.rows.iter().enumerate().map(|(i, r)| {
            let (on_it, left) = (p.ticked.contains(&r.key), p.left.contains(&r.key));
            let off = !on_it && !left;
            let (key, tell, again) = (r.key.clone(), n.tell.clone(), n.tell.clone());
            let ticked = { let key = key.clone(); on(move |_: bool, _: &mut Window, _: &mut App| again(Do::PlanTick(key.clone()))) };
            let (name, lines, tag, hover): (Option<SharedString>, SharedString, Option<&str>, (String, String, Vec<String>)) = match (p.goal, book) {
                (Goal::One(_), Some((Some(b), _))) => {
                    let m = &b.mods[r.at];
                    (Some(r.key.clone().into()), m.lines.join(" · ").into(), None, (format!("{} (T17 {})", r.key, if r.prefix { "prefix" } else { "suffix" }), m.lines.join("\n"), vec![m.words()]))
                }
                (Goal::Two(_), Some((_, Some(b)))) => {
                    let m = &b.waystone.mods[r.at];
                    let t = waystone_tip(m);
                    let mut notes = t.notes;
                    if left { notes.push("Left out: not counted and not avoided. Tick it to count it.".into()) }
                    (None, m.lines.join(", ").into(), r.desecrated.then_some("Desecrated"), (t.head, t.text.join("\n"), notes))
                }
                _ => return div().into_any_element(),
            };
            let ink = if off { FAINT } else if left { DIM } else { FG };
            let strike = off.then(|| StrikethroughStyle { thickness: px(1.), color: None });
            // The name runs on into what the mod does.
            let (words, looks): (SharedString, _) = match &name {
                Some(n) => { let whole = format!("{n} {lines}"); let (a, b) = (n.len(), whole.len()); (whole.into(), vec![(0..a, HighlightStyle { font_weight: Some(FontWeight::BOLD), strikethrough: strike, ..Default::default() }), (a..b, HighlightStyle { color: (!off).then(|| DIM.into()), strikethrough: strike, ..Default::default() })]) }
                None => (lines.clone(), vec![(0..lines.len(), HighlightStyle { strikethrough: strike, ..Default::default() })]),
            };
            row().placed(("plan", i)).py(px(3.)).border_b_1().border_color(LINE_SOFT).body(SM).text_color(ink).cursor(woke_ui::cursors::ROW).hover(|s| s.bg(PANEL_2)).on_click(move |_, _, _| tell(Do::PlanTick(key.clone())))
                .child(div().flex_none().w(px(26.)).child(tick(("plan-tick", i), on_it, Some(ticked))))
                .child(div().id(("plan-mod", i)).relative().flex_1().min_w_0().pr(px(4.)).line_height(px(17.)).children(word(|| name.clone().unwrap_or(lines)))
                    .child(flow(words, looks).head(div().pr(px(5.)).child(affix(r.prefix))).tail(tag.map(|t| div().pl(px(6.)).body(XS).text_color(if off { FAINT } else { DIM }).when(off, |d| d.line_through()).child(t))))
                    .tooltip(woke_panel::mod_tip(hover.0, &hover.1, hover.2)))
                .children(cells[i].iter().enumerate().map(|(c, t)| div().flex_none().w(px(wide[c])).pr(px(4.)).num(SM).text_right().whitespace_nowrap().when(Some(c) == picked && !off, |d| d.text_color(ACCENT).semibold()).child(t.clone())))
                .into_any_element()
        });
        let list = div().id("plan-rows").track_scroll(&self.plan).flex().flex_col().flex_1().min_h_0().overflow_y_scroll().children(rows).when(p.rows.is_empty(), |d| d.child(empty_with(Some(sign('\u{f002}')), "No waystone mod adds this.", vec![])));
        div().flex().flex_col().flex_1().min_h_0().child(top).child(head).child(list).into_any_element()
    }
    fn plan_side(&self, n: &Now, p: &Planned, w: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let two = matches!(p.goal, Goal::Two(_));
        let noun = if two { "waystone" } else { "map" };
        let line = || div().flex().flex_wrap().items_center().gap(px(8.)).body(SM).text_color(DIM);
        let count = |id: &'static str, now: usize, most: usize, what: Count| { let tell = n.tell.clone(); choose(id, &now, (0..=most).map(|i| (i, i.to_string().into())).collect(), &self.at.popups, on(move |i: usize, _: &mut Window, _: &mut App| tell(Do::PlanCount(what, i as f64)))) };
        let mut boxed = |id: &'static str, now: f64, none: &'static str, unit: &'static str, what: Count| { let tell = n.tell.clone(); number_or_none(id, Some(now).filter(|v| *v > 0.), none, unit, 80., on(move |v: Option<f64>, _: &mut Window, _: &mut App| tell(Do::PlanCount(what, v.unwrap_or(0.)))), w, cx) };
        let total = match p.goal { Goal::One(g) => Some(format!("Map total {}", g.bonus().label().to_lowercase())), Goal::Two(g) => Some(format!("Waystone {}", g.word().to_lowercase())) };
        let need = part(true).child(group(format!("A {noun} must have")))
            .child(line().child("At least").child(count("need", p.counts.need, 6, Count::Need).tooltip(tip("How many of the ticked mods"))).child(format!("of the {} ticked mods", p.ticked.len())))
            .child(line().child(least("of them prefixes")).child(count("prefixes", p.counts.pre, 3, Count::Pre).tooltip(tip(format!("Ticked prefixes a {noun} needs")))).child(least("suffixes")).child(count("suffixes", p.counts.suf, 3, Count::Suf).tooltip(tip(format!("Ticked suffixes a {noun} needs")))))
            .children(total.map(|t| line().child(least(t)).child(boxed("total", p.total, "–", "%", Count::Total))))
            .when(two, |d| d.child(line().child(least("Tier")).child(boxed("tier", p.tier, "any", "", Count::Tier)).child(div().text_color(FAINT).child("trade search"))));
        let off = p.ticked.is_empty() || p.problem.is_some();
        let tell = n.tell.clone();
        let note = p.problem.clone().or_else(|| match &p.no_stat[..] { [] => None, all => Some(format!("The trade site has no filter for {}: it counts the rest.", if let [one] = all { one.clone() } else { format!("{} of the ticked mods", all.len()) })) });
        let trade = part(false).child(group("Trade search")).child(hint(format!("{}. The trade site counts the mods itself, so any number works.", asked(p)))).children(note.map(|t| div().id("trade-note").body(SM).text_color(WARN).child(t).when(p.no_stat.len() > 1, |d| d.tooltip(tip(p.no_stat.join(", "))))))
            .child(small("search-trade", Some('\u{f35d}'), "Search trade", off).w_full().justify_start().when(!off, |d| d.on_click(move |_, _, _| tell(Do::Trade))));
        let s = &p.search;
        let about = (!two && s.usable()).then(|| if s.least > 3 {
            format!("There was room, so each mod is searched by {} or more characters of its text where its text allows, instead of the shortest 3.\n- Longer text is less likely to also match a rare map's random name.\n- It shortens again by itself when you tick more mods.", s.least)
        } else { "Each mod is searched by the shortest text (3 characters or more) that no other T17 mod has, so the search fits.\n- Text that short can, rarely, also match a rare map's random name.\n- Tick fewer mods and it uses longer text by itself.".into() });
        let stash = part(false).child(div().flex().items_center().gap(px(8.)).child(group("Stash search").flex_1()).children(about.map(|t| info("about-search", &t))));
        let stash = if s.too_long {
            stash.child(hint(format!("Too many mods to fit the stash box: it can't count, so \"{} of {}\" needs a term for every group of mods. Use the trade search above, or tick fewer mods.", p.counts.need, p.ticked.len())))
        } else {
            let off = !s.usable();
            let (copy, paste, tell) = (s.text.clone(), s.text.clone(), n.tell.clone());
            stash.child(woke_ui::text_input::well(false).px(px(8.)).py(px(6.)).child(code(&s.text, s.problem.as_deref().unwrap_or("Tick mods to build a search"))))
                .when(!s.is_empty(), |d| d.child(div().flex().items_center().gap(px(8.)).num(XS).text_color(DIM).child(meter(s.len() as f32 / MAX_SEARCH as f32, 4., UP)).child(format!("{} / {MAX_SEARCH}", s.len()))))
                .child(div().flex().items_center().gap(px(8.)).child(small("copy", Some(if self.copied.is_some() { '\u{f00c}' } else { '\u{f0c5}' }), "Copy", off).when(!off, |d| d.on_click(cx.listener(move |this, _, _, cx| this.copy(&copy, cx)))))
                    .child(small("paste", Some('\u{f002}'), "Paste in stash", off).tooltip(tip("Type it into the open stash's search box")).when(!off, |d| d.on_click(move |_, _, _| tell(Do::Paste(paste.clone()))))))
        };
        div().flex().flex_col().child(need).child(trade).child(stash).into_any_element()
    }
}
