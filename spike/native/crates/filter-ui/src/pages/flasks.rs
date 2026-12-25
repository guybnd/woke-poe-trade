//! Flasks, tinctures and charms (FlasksTab.vue): base rank, quality and item
//! level give points, the line follows Strictness, and a chart draws each
//! base's label in five cases. One page each, on Gear and (PoE 2) on Loot.
use woke_ui::places::Placed as _;
use super::PageCx;
use super::gear::change;
use crate::look::*;
use crate::parts::bits::{icon_button, info, toggle};
use crate::parts::drag::held;
use crate::parts::item::{name_tip, picture};
use crate::parts::label::label;
use crate::parts::number::points;
use crate::parts::on;
use crate::parts::points_ruler::{FLASK_CSS, PointsRuler, points_ruler};
use crate::parts::score_row::{NEG, RowDo, ScoreRow, score_row};
use crate::parts::state_chip::{Choice, state_chip_says};
use gpui::{AnyElement, AnyView, App, Context, Window, div, prelude::*, px, relative};
use woke_loot::flask_weights::{self as fw, set_handle, set_quality, starts, top_ilvl};
use woke_loot::style::{self, Colour, Patch};
use woke_loot::weight_settings::{FlaskSet, FlaskSettings, Wk, from_pts, line_at, pts};
use woke_loot::weights::STEP_NAMES;
use woke_loot::weights::score::points_text;
use woke_loot::{LEVEL_NAMES, Str, js};
use woke_ui::widgets::tip;

pub fn view(p: &PageCx, charms: bool, _: &mut Window, cx: &mut App) -> AnyView { page(p, if charms { FlaskSet::Charms } else { FlaskSet::LifeMana }, cx) }
pub fn page(p: &PageCx, set: FlaskSet, cx: &mut App) -> AnyView {
    let p = p.clone();
    cx.new(|cx| {
        cx.observe(&p.filter, |this: &mut Flasks, _, cx| this.heard(cx)).detach();
        cx.observe(&p.nav, |this, _, cx| this.heard(cx)).detach();
        let mut out = Flasks { p, set, key: None, top: 85, level: 0, rows: vec![], looks: vec![] };
        out.read(cx);
        out
    }).into()
}
struct Row { name: &'static Str, rank: Wk, cells: [(u8, f64); 5] }
struct Flasks { p: PageCx, set: FlaskSet, key: Option<(u64, usize)>, top: i64, level: usize, rows: Vec<Row>, looks: Vec<Patch> }

const RANKS: [Choice<Wk>; 4] = [
    Choice { value: Wk::R1, label: "Rank 1", says: "", ink: c(0x5a9cff), sign: '\u{f111}' },
    Choice { value: Wk::R2, label: "Rank 2", says: "", ink: c(0x29d2a0), sign: '\u{f111}' },
    Choice { value: Wk::R3, label: "Rank 3", says: "", ink: c(0xd8d877), sign: '\u{f111}' },
    Choice { value: Wk::Rj, label: "Don't care", says: "", ink: FAINT, sign: '\u{f05e}' },
];
const RANK_INK: [gpui::Rgba; 4] = [c(0xe6c98a), c(0xb89a68), c(0x8a7650), c(0x8a7a6a)];
fn rank_of(f: &FlaskSettings, k: Wk) -> f64 { match k { Wk::R1 => f.rank.r1, Wk::R2 => f.rank.r2, Wk::R3 => f.rank.r3, _ => f.rank.rj } }
fn rank_mut(f: &mut FlaskSettings, k: Wk) -> &mut f64 { match k { Wk::R1 => &mut f.rank.r1, Wk::R2 => &mut f.rank.r2, Wk::R3 => &mut f.rank.r3, _ => &mut f.rank.rj } }
fn name(set: FlaskSet) -> (&'static str, &'static str) {
    match set { FlaskSet::Flasks => ("Flasks", "utility flasks"), FlaskSet::Tinctures => ("Tinctures", "tinctures"), FlaskSet::Charms => ("Charms", "charms"), FlaskSet::LifeMana => ("Life and mana flasks", "life and mana flasks") }
}

impl Flasks {
    fn heard(&mut self, cx: &mut Context<Self>) {
        use crate::nav::{Gear, Loot};
        let (gear, loot) = match self.set { FlaskSet::Flasks => (Gear::Flasks, None), FlaskSet::Tinctures => (Gear::Tinctures, None), FlaskSet::Charms => (Gear::Charms, Some(Loot::Charms)), FlaskSet::LifeMana => (Gear::LifeMana, Some(Loot::Flasks)) };
        let nav = self.p.nav.read(cx);
        if nav.on_gear(gear) || loot.is_some_and(|l| nav.on(l)) { self.read(cx) }
    }
    fn read(&mut self, cx: &mut Context<Self>) {
        cx.notify();
        let x = self.p.filter.read(cx);
        if self.key == Some(x.stamp()) { return }
        let (Some(c), Some(eff)) = (x.ctx(), x.eff()) else { return };
        let (w, f) = (&x.cfg.presets.weights, x.cfg.presets.weights.flasks.get(self.set));
        self.top = top_ilvl(&c);
        self.level = eff.level;
        let bands = [(0, 0), (20, 0), (20, self.top), (25, self.top), (30, self.top)];
        self.rows = fw::set(self.set).bases.iter().map(|b| Row { name: b, rank: fw::rank(w, b), cells: bands.map(|(q, i)| (fw::step(&c, w, f, b, q, i, eff.level), pts(fw::weight(&c, w, f, b, q, i)).round() + 0.)) }).collect();
        let classic = x.currency().palette.is_none();
        self.looks = (0..5).map(|s| { let mut p = style::read(&fw::actions(s, classic)); p.text.get_or_insert_with(|| Colour::new([136., 136., 255.], 255.)); p }).collect();
        self.key = Some(x.stamp());
    }
    fn put(&self, cx: &mut App, f: impl FnOnce(&mut FlaskSettings)) { let set = self.set; change(&self.p, cx, |_, w| f(w.flasks.get_mut(set))) }
    fn card(&self, sign: char, title: &'static str, says: String, body: AnyElement) -> gpui::Stateful<gpui::Div> {
        let head = div().placed("head").flex().items_center().gap(px(6.)).h(woke_ui::look::tall(22.)).px(px(8.)).mb(px(2.)).border_b_1().border_color(LINE).bg(vertical(ca(0xffffff, 0.04), ca(0xffffff, 0.))).label(XS).text_color(GOLD_HI).child(icon(sign, XS).text_color(ACCENT)).child(title);
        let head = if says.is_empty() { head.child(div().body(XS).text_color(FAINT).child("white or magic, in maps")) } else { head.tooltip(tip(says)) };
        div().placed(title).min_w_0().pb(px(2.)).border_1().border_color(LINE).rounded(px(2.)).bg(ca(0, 0.22)).child(head).child(body)
    }
    fn top(&self, f: &FlaskSettings, is_on: bool, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let ladder = crate::all_loot::strictness(&self.p, false, window, cx);
        let bias = (pts(f.need) - pts(4.)).round();
        let maps = if self.p.filter.read(cx).poe2() { 65 } else { 68 };
        let (title, what) = name(self.set);
        let words = format!("In maps (area level {maps}+), white and magic {what} get points: their base rank, quality from 20% and item level {}+.\n- Under the **line** they hide; Strictness moves the line, as on Rare gear.\n- From Strict, from area level 75 on, ones under 20% quality hide whatever their points.\n- {title} have their own settings.\n\nThe same switch as Rare gear.", self.top);
        let p = self.p.clone();
        let tool = |id: &'static str, title: &'static str| icon_button(id, '\u{f0e2}', title).border_1().border_color(LINE).bg(PANEL_2);
        div().flex().flex_none().items_center().gap(px(8.))
            .child(toggle("flasks-on", is_on, "", on(move |v, _, cx: &mut App| change(&p, cx, |_, w| w.on = v))).tooltip(tip(if is_on { "Score endgame rares, flasks and tinctures" } else { "Off: the filter's plain rules decide" })))
            .child(info("info", &words)).child(ladder)
            .child(div().placed("bias").body(XS).text_color(DIM).whitespace_nowrap().child(format!("as Strictness{}", if bias != 0. { format!(" {}", points_text(bias)) } else { String::new() }))
                .tooltip(tip(format!("The line is {} at {}: where Strictness puts it{}. Strictness still moves it.", points_text(pts(line_at(f.need, self.level))), LEVEL_NAMES[self.level], if bias != 0. { format!(", {} from dragging it", points_text(bias)) } else { String::new() }))))
            .when(bias != 0., |d| d.child(tool("line-back", "The line back to where Strictness puts it").on_click(cx.listener(|this, _, _, cx| this.put(cx, |f| f.need = 4.)))))
            .child(div().flex_1())
            .when(*f != FlaskSettings::default(), |d| d.child(tool("defaults", "Back to the defaults").on_click(cx.listener(|this, _, _, cx| this.put(cx, |f| *f = FlaskSettings::default())))))
            .into_any_element()
    }
    fn ruler(&self, f: &FlaskSettings, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let state = held("flask-ruler-drag", window, cx);
        let mut at = starts(f, self.level);
        match state.read(cx).0 {
            Some((0, p)) => at = [p, (p + pts(f.loud[0])).round(), (p + pts(f.loud[1])).round(), (p + pts(f.loud[2])).round()],
            Some((i, p)) => at[i] = p.max(at[i - 1] + 1.),
            None => {}
        }
        let (p, set, level) = (self.p.clone(), self.set, self.level);
        let put = on(move |(i, v): (usize, f64), _, cx: &mut App| change(&p, cx, |_, w| set_handle(w.flasks.get_mut(set), i, v, level)));
        let titles = ["Under the line they hide. Drag it for your own bias over Strictness.", "Normal from here", "Big, with a sound, from here", "Beam from here"].map(String::from);
        points_ruler(PointsRuler { id: "flask-ruler", starts: at, colours: FLASK_CSS, shares: Default::default(), titles }, &state, put, window, cx)
    }
    fn ranks(&self, f: &FlaskSettings, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let rows: Vec<_> = RANKS.iter().enumerate().map(|(i, r)| {
            let (k, p, set) = (r.value, self.p.clone(), self.set);
            let row = ScoreRow { key: format!("flask-{}", k.as_str()).into(), label: r.label.into(), short: None, pts: pts(rank_of(f, k)).max(-99.), sign: if k == Wk::Rj { '\u{f00d}' } else { '\u{f3ed}' }, ink: RANK_INK[i], art: None, moved: false, pinnable: false, pinned: false, title: None, off: f.off.iter().any(|o| o == k.as_str()), mark: false, clearable: false, hand: None };
            let act = on(move |d: RowDo, _, cx: &mut App| change(&p, cx, |_, w| {
                let f = w.flasks.get_mut(set);
                match d {
                    RowDo::Set(n) => *rank_mut(f, k) = if n <= -99. { 0. } else { js::precision(from_pts(n), 4) },
                    RowDo::Toggle => crate::gear::flip(&mut f.off, k.as_str().into()),
                    RowDo::Pin | RowDo::Clear | RowDo::ClearHand => {}
                }
            }));
            score_row(&self.p.filter, row, act, window, cx)
        }).collect();
        div().children(rows).into_any_element()
    }
    fn box_of(v: f64) -> gpui::Div { div().flex().flex_1().min_w_0().justify_center().py(px(1.)).border_1().border_color(LINE).rounded(px(2.)).bg(ca(0, 0.25)).overflow_hidden().text_color(if v < 0. { NEG } else if v == 0. { FAINT } else { GOLD_HI }) }
    fn quality(&self, f: &FlaskSettings, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let line = || div().flex().items_center().gap(px(3.));
        let cells: Vec<_> = f.q.iter().enumerate().map(|(i, x)| {
            let (v, p, set) = (pts(*x).round() + 0., self.p.clone(), self.set);
            let put = on(move |n: Option<f64>, _: &mut Window, cx: &mut App| change(&p, cx, |_, w| {
                let f = w.flasks.get_mut(set);
                // Emptied: the one before's.
                let n = n.unwrap_or_else(|| pts(if i > 0 { f.q[i - 1] } else { FlaskSettings::default().q[0] }).round());
                set_quality(f, i, n)
            }));
            Self::box_of(v).placed(i).when(f.off.iter().any(|o| **o == *format!("q{}", 20 + i)), |d| d.opacity(0.5)).tooltip(tip(format!("Quality {}%{}", 20 + i, if i == 10 { "+" } else { "" }))).child(points(format!("flask-q{i}"), v, put, window, cx))
        }).collect();
        div().flex().flex_col().gap(px(3.)).px(px(8.)).pt(px(3.)).pb(px(4.)).body(XS)
            .child(line().children((0..f.q.len()).map(|i| div().flex().flex_1().justify_center().text_color(FAINT).child((20 + i).to_string())))).child(line().children(cells)).into_any_element()
    }
    fn level_card(&self, f: &FlaskSettings, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let (v, p, set) = (pts(f.i85).round() + 0., self.p.clone(), self.set);
        let put = on(move |n: Option<f64>, _: &mut Window, cx: &mut App| if let Some(n) = n { change(&p, cx, |_, w| w.flasks.get_mut(set).i85 = js::precision(from_pts(n), 4).max(1.)) });
        let line = || div().flex().items_center().gap(px(3.));
        let head = |t: String| div().flex().flex_1().justify_center().text_color(FAINT).child(t);
        div().flex().flex_col().gap(px(3.)).px(px(8.)).pt(px(3.)).pb(px(4.)).body(XS).child(line().child(head(format!("Under {}", self.top))).child(head(format!("{}+", self.top))))
            .child(line().child(Self::box_of(0.).child("0")).child(Self::box_of(v).child(points("flask-i85", v, put, window, cx)))).into_any_element()
    }
    fn chart(&self, f: &FlaskSettings, cx: &mut Context<Self>) -> AnyElement {
        let x = self.p.filter.read(cx);
        let top = self.top;
        let bands = [("Under 20%".to_string(), format!("Quality under 20%, item level under {top}")), ("20%".into(), format!("Quality 20%, item level under {top}")), (format!("20% · {top}+"), format!("Quality 20%, item level {top}+")), (format!("25% · {top}+"), format!("Quality 25%, item level {top}+")), (format!("30% · {top}+"), format!("Quality 30%, item level {top}+"))];
        let line = || div().flex().items_center().gap(px(8.));
        let first = || div().flex().flex_none().w(relative(0.17)).min_w(px(144.)).items_center().gap(px(6.));
        let says: Vec<_> = RANKS.iter().map(|r| format!("{} points.", points_text(pts(rank_of(f, r.value)))).into()).collect();
        let rows: Vec<_> = self.rows.iter().map(|r| {
            let (p, base) = (self.p.clone(), r.name);
            let set = on(move |k: Wk, _, cx: &mut App| change(&p, cx, |_, w| { match w.ranks.iter_mut().find(|x| x.0 == *base) { Some(x) => x.1 = k, None => w.ranks.push((base.clone(), k)) } }));
            line().child(first().placed(r.name.as_str()).text_color(MAGIC).child(picture(x, r.name, 18.)).child(div().min_w_0().truncate().child(r.name.as_str())).tooltip(name_tip(&self.p.filter, r.name.as_str(), "magic", None)))
                .child(div().flex().flex_none().w(px(120.)).child(state_chip_says(format!("rank-{}", r.name), format!("{} rank", r.name), Some(r.rank), &RANKS, says.clone(), false, &self.p.popups, set)))
                .children(r.cells.iter().enumerate().map(|(i, (s, n))| div().placed((r.name.as_str(), i)).flex().flex_1().min_w_0().items_center().justify_center().gap(px(4.)).overflow_hidden()
                    .child(label(r.name.as_str(), &self.looks[*s as usize], 0.7, *s == 0)).child(div().flex_none().text_color(if *s == 0 { FAINT } else { GOLD_HI }).child(points_text(*n)))
                    .tooltip(name_tip(&self.p.filter, r.name.as_str(), "magic", Some(format!("{}: {} points, {}", bands[i].1, points_text(*n), STEP_NAMES[*s as usize]))))))
        }).collect();
        div().flex().flex_col().gap(px(2.)).px(px(8.)).pt(px(3.)).pb(px(4.)).body(XS)
            .child(line().child(first()).child(div().placed("rank").flex().flex_none().w(px(120.)).justify_center().text_color(FAINT).child(icon('\u{f3ed}', XS)).tooltip(tip("Rank"))).children(bands.iter().map(|b| div().flex().flex_1().justify_center().text_color(FAINT).child(b.0.clone()))))
            .children(rows).into_any_element()
    }
}
impl Render for Flasks {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let w = &self.p.filter.read(cx).cfg.presets.weights;
        let (f, is_on) = (w.flasks.get(self.set).clone(), w.on);
        let top = self.top(&f, is_on, window, cx);
        let ruler = self.ruler(&f, window, cx);
        let (ranks, quality, level) = (self.ranks(&f, window, cx), self.quality(&f, window, cx), self.level_card(&f, window, cx));
        let chart = self.chart(&f, cx);
        let vial = matches!(self.set, FlaskSet::Tinctures | FlaskSet::Charms);
        div().placed("flasks").flex().flex_col().size_full().overflow_y_scroll().gap(px(6.)).px(px(10.)).pt(px(6.)).pb(px(8.)).child(top).child(ruler)
            .child(div().flex().flex_none().items_start().gap(px(6.))
                .child(self.card('\u{f3ed}', "Base rank", "A base's rank: pick it on each row of the chart".into(), ranks).w(relative(0.29)))
                .child(self.card('\u{f062}', "Quality", "Points for each % of quality from 20: in order, each at least the one before. Empty a box for the one before's value.".into(), quality).flex_1())
                .child(self.card('\u{f012}', "Item level", format!("Item level {} and up rolls the top mods", self.top), level).w(relative(0.23))))
            .child(self.card(if vial { '\u{e4f3}' } else { '\u{f0c3}' }, name(self.set).0, String::new(), chart).flex_none())
    }
}
