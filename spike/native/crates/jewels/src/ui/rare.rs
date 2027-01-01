//! Rare jewels' tab: every mod they roll, by tag, each with its own lowest roll and weight; and the sets you saved.
use super::bits::{Ask, Box, Foot, MOD, boxed_number, finder, foot, number, small, tag_icon, tag_name, tick_button};
use super::saved::{SavedBox, Sets, saved_button};
use super::{JewelWindow, Part, U};
use crate::feature::{Got, Tab};
use crate::megalo;
use crate::rare::{From as Made, Mod};
use crate::rare_view::{self as view, From, Pins, Side, State, View};
use crate::tags::META;
use gpui::{AnyElement, App, Context, Entity, FontWeight, Rgba, SharedString, TextRun, Window, div, prelude::*, px};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::rc::Rc;
use woke_panel::mod_tip;
use woke_ui::look::{tall, wide};
use woke_ui::parts::bits::measured;
use woke_ui::parts::choose::segmented;
use woke_ui::parts::in_sight::in_sight;
use woke_ui::parts::item::{Named, art, tipped};
use woke_ui::parts::look::*;
use woke_ui::parts::popup::Popups;
use woke_ui::parts::reach::ByKey as _;
use woke_ui::parts::{On, on};
use woke_ui::places::{Placed as _, word};
use woke_ui::text_input::Field;
use woke_ui::widgets::tip;

const TEXT: f32 = 13.;
/// A column of a jewel, and of a number.
const COL: f32 = 26.;
const NUM: f32 = 42.;

/// What the shown order and the rows' heights were made for.
#[derive(Clone, PartialEq)]
struct Listed { read: usize, poe2: bool, alt: bool, lit: Vec<&'static str>, query: String }
pub struct Rare {
    pub find: Entity<Field>,
    saved: SavedBox,
    pins: Pins,
    listed: Option<Listed>,
    /// Take the marked ones up at the next draw.
    stale: bool,
    /// The entry before a change that marks others: they are taken up once that is in it.
    before: Option<std::sync::Arc<Value>>,
    seen: Option<(From, Rc<View>)>,
    /// How many lines each text takes, at this width and size.
    lines: ((f32, f32), HashMap<String, usize>),
    /// The one last saved or loaded, and the build it's with.
    now: (String, String),
}
impl Rare {
    pub fn new(w: &mut Window, cx: &mut Context<JewelWindow>) -> Rare {
        Rare { find: super::field("Search mods: crit multi, life, fire res…", w, cx), saved: SavedBox::new(w, cx), pins: Pins::default(), listed: None, stale: true, before: None, seen: None, lines: Default::default(), now: Default::default() }
    }
    pub fn forget(&mut self) { (self.seen, self.listed) = (None, None); self.lines.1.clear() }
    fn view(&mut self, mut from: From) -> Rc<View> {
        if self.before.as_ref().is_some_and(|b| !std::sync::Arc::ptr_eq(b, &from.tool)) { (self.before, self.stale) = (None, true) }
        if let Some((_, v)) = self.seen.as_ref().filter(|s| !self.stale && s.0 == from) { return v.clone() }
        let mut v = View::of(&from);
        let listed = Listed { read: std::sync::Arc::as_ptr(&from.read) as usize, poe2: from.poe2, alt: v.alt, lit: v.lit.clone(), query: from.query.to_lowercase() };
        if std::mem::take(&mut self.stale) || self.listed.as_ref() != Some(&listed) {
            self.listed = Some(listed);
            self.pins = view::pins(&from.tool, from.poe2);
            from.pins = self.pins.clone();
            v = View::of(&from);
        }
        let v = Rc::new(v);
        self.seen = Some((from, v.clone()));
        v
    }
    /// `sign`: how much of the last line a sign after it takes.
    fn lines_of(&mut self, text: &str, sign: f32, width: f32, w: &Window) -> usize {
        let at = (width, f32::from(woke_ui::look::tall(100.)));
        if self.lines.0 != at { self.lines = (at, HashMap::new()) }
        if let Some(n) = self.lines.1.get(text) { return *n }
        let run = |len| TextRun { len, font: gpui::Font { weight: FontWeight::NORMAL, ..gpui::font(woke_ui::theme::BODY) }, color: MOD.into(), background_color: None, underline: None, strikethrough: None };
        let own: Vec<&str> = text.split('\n').collect();
        let n = own.iter().enumerate().map(|(i, l)| { let room = if i + 1 == own.len() { width - sign } else { width }; w.text_system().shape_text(l.to_string().into(), SM, &[run(l.len())], Some(px(room)), None).map_or(1, |all| all.iter().map(|l| l.wrap_boundaries().len() + 1).sum()) }).sum();
        self.lines.1.insert(text.into(), n);
        n
    }
}

impl JewelWindow {
    pub(super) fn rare(&mut self, u: &U, w: &mut Window, cx: &mut Context<Self>) -> Part {
        let poe2 = u.s.poe2;
        let key = u.source.key.clone();
        if self.rare.now.1 != key { self.rare.now = (String::new(), key.clone()) }
        let read = match &u.s.rare { Got::Is(r) => r.clone(), other => {
            let alt = u.s.tool["rare"][if poe2 { "poe2" } else { "poe1" }]["pool"] == "alt";
            let extra = self.pool_and_saved(alt, false, u, cx);
            return Part { body: vec![super::load(u, Tab::Rare, other.failed().map(Into::into), 10, false)], extra: Some(extra), ..Part::default() };
        } };
        let query = self.rare.find.read(cx).text().trim().to_string();
        let build = u.source.build.as_ref().map(|b| megalo::build_tags(b).found).unwrap_or_default();
        let pins = self.rare.pins.clone();
        let v = self.rare.view(From { tool: u.s.tool.clone(), read, poe2, build, query: query.clone(), pins });
        let mut top = vec![finder("find-mod", &self.rare.find, 0., w, cx).into_any_element()];
        if !query.is_empty() { top.push(small(match v.hits { 0 => "No mod has those words.".into(), 1 => "1 mod in every tag".into(), n => format!("{n} mods in every tag") }).placed("search-note").into_any_element()) }
        let extra = self.pool_and_saved(v.alt, !v.ticked.is_empty(), u, cx);
        let icons = v.sides.iter().flat_map(|s| &s.rows).map(|i| v.mods()[*i].tags.len()).max().unwrap_or(1) as f32 * 19. + 6.;
        let (width, mark) = measured("rare-mod-width", 300., w, cx);
        let mut rows = vec![heads(&v, icons, mark)];
        for s in &v.sides {
            rows.push(side_head(s));
            for i in &s.rows {
                let m = &v.mods()[*i];
                let lines = self.rare.lines_of(&m.text, if matches!(m.from, Made::Roll) { 0. } else { 16. }, width, w);
                let high = f32::from(tall(11. + TEXT * lines as f32));
                let (v, u, i) = (v.clone(), u.clone(), *i);
                rows.push(in_sight(high, move |w, cx| row(i, high, icons, &v, &u, w, cx)).into_any_element());
            }
        }
        if v.sides.is_empty() { rows.push(small("No mods have these tags here.").pt(px(6.)).into_any_element()) }
        let me = cx.weak_entity();
        let list = div().id("rare-list").flex().flex_col().flex_none().children(rows).on_hover(move |on, _, cx| if !*on { let _ = me.update(cx, |this, cx| { this.rare.stale = true; cx.notify() }); });
        Part { top, side: Some(rail(&v, u)), body: vec![list.into_any_element()], foot: Some(self.rare_foot(&v, u, w, cx)), extra: Some(extra), ..Part::default() }
    }

    // ---- the pool, and the sets saved by name ----

    fn pool_and_saved(&self, alt: bool, can: bool, u: &U, cx: &mut Context<Self>) -> AnyElement {
        let poe2 = u.s.poe2;
        let pools = [false, true].map(|a| (a, crate::rare::kinds(poe2, a).label, None, GOLD_HI));
        let button = saved_button(self, can.then(|| self.rare.seen.as_ref().map(|x| x.1.name()).unwrap_or_default()), cx);
        div().flex().flex_none().items_center().gap(px(8.)).child(segmented("pool", alt, &pools, u.sets(move |a: bool, t: &mut Value| view::set_pool(t, poe2, a)))).child(button).into_any_element()
    }
    fn change(&self, f: impl FnOnce(&mut Value) + Send + 'static, cx: &mut Context<Self>) { self.feature.act(crate::feature::Do::Change(std::boxed::Box::new(f))); cx.notify() }
    /// Saved to Trade searches: kept in this tab's own list too, under that name.
    pub(super) fn saved(&mut self, name: &str, cx: &mut Context<Self>) {
        if self.state().is_some_and(|s| Tab::shown(&s.tool, s.poe2) == Tab::Rare) { self.save_set(name.trim().to_string(), cx) }
    }
    fn rare_foot(&self, v: &Rc<View>, u: &U, w: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let poe2 = v.poe2;
        let plain = |all: &[(usize, &'static str)]| all.iter().map(|(v, l)| (*v, *l, None, GOLD_HI)).collect::<Vec<_>>();
        let mode = segmented("mode", usize::from(v.weighted), &plain(&[(0, "Count"), (1, "Weight")]), u.sets(move |m: usize, t: &mut Value| view::own(t, poe2)["mode"] = ["count", "weight"][m].into()));
        let how = if v.weighted {
            let set = { let (v, u) = (v.clone(), u.clone()); on(move |n, _: &mut Window, _: &mut App| u.does(Some(v.set_least(n)))) };
            number("least", icon('\u{f5cd}', px(11.)).text_color(DIM).into_any_element(), woke_ui::steps::Steps::from(0.).at(v.least), megalo::num(v.suggested).to_string(), "The lowest weighted total a jewel has", set, w, cx).into_any_element()
        } else {
            div().placed("need-box").child(segmented("need", v.need, &plain(&[(1, "1"), (2, "2"), (3, "3"), (4, "4")]), u.sets(move |n: usize, t: &mut Value| view::own(t, poe2)["need"] = json!(n)))).tooltip(tip("How many of the selected mods a jewel needs")).into_any_element()
        };
        let (asked, cleared, me, this) = (v.clone(), v.clone(), u.clone(), cx.weak_entity());
        let ask: Ask = Rc::new(move || asked.query());
        let title = format!("Rare jewel: {}", if self.rare.now.0.is_empty() { v.name() } else { self.rare.now.0.clone() });
        foot(Foot {
            own: vec![mode.into_any_element(), how], rule: v.rule(), tip: v.summary(), max_div: v.max_div,
            set_max: u.sets(move |n: Option<f64>, t: &mut Value| view::own(t, poe2)["maxDiv"] = n.map_or(Value::Null, megalo::num)), can: !v.ticked.is_empty(),
            clear: on(move |(), _: &mut Window, cx: &mut App| { let _ = this.update(cx, |t, _| t.rare.before = t.state().map(|s| s.tool.clone())); me.does(Some(cleared.clear())) }),
            ask, title: Rc::new(move || title.clone()), warn: v.no_fit().then(|| v.summary()),
        }, u, w, cx)
    }
}

/// The tags, each with how many mods it has and how many of them are marked.
fn rail(v: &Rc<View>, u: &U) -> AnyElement {
    let marked = v.ticked.len();
    div().id("rare-tags").flex().flex_col().flex_none().w(wide(136.)).ml(px(8.)).pr(px(6.)).pb(px(6.)).gap(px(1.)).overflow_y_scroll().border_r_1().border_color(LINE)
        .child(div().placed("marked").flex().flex_none().items_center().gap(px(4.)).px(px(6.)).pt(px(2.)).pb(px(4.)).mb(px(2.)).border_b_1().border_color(LINE_SOFT).whitespace_nowrap().text_color(if marked > 0 { GOLD_HI } else { DIM })
            .child(icon('\u{f00c}', XS)).child(format!("{marked} marked")).when(v.musts > 0, |d| d.child("·").child(icon('\u{f023}', px(10.))).child(v.musts.to_string())))
        .children(v.tags.iter().map(|t| {
            let (id, ink) = (t.tag.id, c(t.tag.colour));
            let lit = v.lit.contains(&id);
            let flip = { let v = v.clone(); u.click(move || Some(v.flip_tag(id))) };
            let spot = if id == META { "meta-tag".into() } else { SharedString::from(format!("tag-{id}")) };
            div().placed(spot).relative().flex().flex_none().items_center().gap(px(6.)).px(px(6.)).py(px(2.)).rounded(px(2.)).label(SM).cursor_pointer().reach()
                .map(|d| if lit { d.text_color(ink).bg(Rgba { a: 0.12, ..ink }).child(div().absolute().left_0().top_0().bottom_0().w(px(2.)).bg(ink)) } else { d.text_color(DIM).hover(|s| s.text_color(FG).bg(WELL)) })
                .tooltip(tip(if t.marked > 0 { format!("{}: {} marked of {}", tag_name(id), t.marked, t.count) } else { tag_name(id) })).on_click(flip)
                .child(div().flex_none().opacity(if lit { 1. } else { 0.45 }).child(tag_icon(id, 12., v.poe2))).child(div().relative().min_w_0().truncate().children(word(|| tag_name(id))).child(tag_name(id)))
                .when(v.found.contains(&id), |d| d.child(div().placed(SharedString::from(format!("own-{id}"))).text_color(GOLD_HI).child("•").tooltip(tip("Your build uses it"))))
                .child(div().flex_1()).when(t.marked > 0, |d| d.child(div().flex_none().px(px(5.)).rounded(px(2.)).bg(GOLD_HI).num(XS).text_color(PANEL_SOLID).child(t.marked.to_string())))
                .child(div().flex_none().num(XS).text_color(DIM).child(t.count.to_string()))
        }))
        .when(!v.lit.is_empty(), |d| { let poe2 = v.poe2; d.child(div().placed("show-all").flex_none().px(px(6.)).py(px(4.)).body(XS).text_color(DIM).cursor_pointer().reach().hover(|s| s.text_color(FG)).children(word(|| "Show All")).child("Show All").on_click(u.click(move || Some(std::boxed::Box::new(move |t| view::own(t, poe2)["tags"] = json!([])))))) })
        .into_any_element()
}
/// The names over the columns.
fn heads(v: &View, icons: f32, mark: AnyElement) -> AnyElement {
    let cell = |width: f32| div().flex().flex_none().justify_center().w(wide(width));
    div().flex().flex_none().items_center().h(tall(26.)).pr(px(4.)).label(SM).text_color(FG)
        .child(cell(COL)).child(div().flex_none().w(px(icons)))
        .child(div().relative().flex_1().min_w_0().child(mark).child("Mod"))
        .children(v.kinds.cols.iter().map(|c| tipped(cell(COL).placed(SharedString::from(format!("col-{}", c.short))), Named::new(c.base)).child(art(&Named::new(c.base), 20., '\u{f3a5}'))))
        .child(cell(NUM).ml(px(6.)).placed("min-head").tooltip(tip("The lowest roll it must have. Empty: any roll.")).child("Min"))
        .child(cell(NUM).ml(px(6.)).placed("weight-head").tooltip(tip("Trade weight: the site multiplies the rolled number by it.")).child("Wt")).into_any_element()
}
fn side_head(s: &Side) -> AnyElement {
    let name = if s.prefix { "Prefixes" } else { "Suffixes" };
    div().placed(name).flex().flex_none().items_end().gap(px(6.)).h(tall(25.)).px(px(4.)).pb(px(2.)).border_b_1().border_color(LINE).label(SM).text_color(FG).child(name).child(div().id("side-count").text_color(DIM).child(format!("{} selected", s.ticked)).tooltip(tip("A jewel has up to 2"))).into_any_element()
}
fn row(i: usize, high: f32, icons: f32, v: &Rc<View>, u: &U, w: &mut Window, cx: &mut App) -> AnyElement {
    let (m, r): (&Mod, _) = (&v.mods()[i], v.rows[i]);
    let on_it = r.state != State::Off;
    let ink = c(crate::tags::rare(m.tags[0]).colour);
    let id = |what: &str| SharedString::from(format!("{what}-{}", m.key));
    let (state, title) = match r.state { State::Off => (Box::Off, "Want it"), State::Want => (Box::On, "Want\n[[Click]] again for Must"), State::Must => (Box::Must, "Must: every result has it\n[[Click]] to deselect") };
    let step = { let v = v.clone(); u.click(move || Some(v.step(i))) };
    let min: On<Option<f64>> = { let (v, u) = (v.clone(), u.clone()); on(move |n, _: &mut Window, _: &mut App| u.does(Some(v.set_min(i, n)))) };
    let weight: On<Option<f64>> = { let (v, u) = (v.clone(), u.clone()); on(move |n, _: &mut Window, _: &mut App| u.does(Some(v.weigh(i, n)))) };
    let (words, sign) = match m.from { Made::Roll => (MOD, None), Made::Desecrated => (MOD_DESECRATED, Some('\u{f54c}')), Made::Instilled => (MOD_CRAFTED, Some('\u{f0c3}')) };
    let (head, notes) = v.told(m);
    let lines = m.text.split('\n').count();
    div().placed(id("mod")).relative().flex().h(px(high)).items_center().pr(px(4.)).border_b_1().border_color(LINE_SOFT).body(SM).map(|d| if on_it { d.bg(WELL) } else { d.hover(|s| s.bg(WELL)) })
        .child(div().absolute().left_0().top_0().bottom_0().w(px(3.)).bg(Rgba { a: if on_it { 1. } else { 0.35 }, ..ink }))
        .child(div().flex().flex_none().justify_center().w(wide(COL)).pl(px(4.)).child(tick_button(id("tick"), state, title).on_click(step)))
        .child(div().flex().flex_none().w(px(icons)).children(m.tags.iter().map(|t| div().placed(id(t)).w(px(19.)).child(tag_icon(t, 13., v.poe2)).tooltip(tip(*t)))))
        .child(div().placed(id("text")).relative().flex().flex_col().flex_1().min_w_0().line_height(tall(TEXT)).text_color(words).when(!on_it, |d| d.opacity(0.78)).tooltip(mod_tip(head, &m.text, notes)).children(word(|| m.text.clone()))
            .children(m.text.split('\n').enumerate().map(|(n, l)| div().flex().items_end().gap(px(5.)).child(div().min_w_0().child(l.to_string())).children(sign.filter(|_| n + 1 == lines).map(|s| icon(s, px(9.)).text_color(words))))))
        .children(v.kinds.cols.iter().enumerate().map(|(n, c)| div().placed(id(c.short)).flex().flex_none().justify_center().w(wide(COL)).when(m.is_on(n), |d| d.child(div().num(MD).text_color(woke_ui::theme::c(c.colour)).child("◆")).tooltip(tip(format!("Rolls on {}", c.base))))))
        .child(div().flex_none().ml(px(6.)).child(boxed_number(id("min"), r.min, m.span.map_or(String::new(), |s| megalo::num(s.0).to_string()), NUM, min, w, cx)))
        .child(div().flex_none().ml(px(6.)).child(boxed_number(id("weight"), woke_ui::steps::Steps::from(0.).by(0.5).at(r.weight), "", NUM, weight, w, cx))).into_any_element()
}
impl Sets for JewelWindow {
    fn saved_box(&self) -> &SavedBox { &self.rare.saved }
    fn popups(&self) -> Entity<Popups> { self.at.popups.clone() }
    fn sets(&self) -> (Vec<SharedString>, Option<SharedString>) {
        let names = self.state().map(|s| view::saved(&s.tool, s.poe2, &self.rare.now.1).into_iter().map(|x| x.0.to_string().into()).collect()).unwrap_or_default();
        (names, Some(self.rare.now.0.clone().into()).filter(|n: &SharedString| !n.is_empty()))
    }
    fn load_set(&mut self, name: String, cx: &mut Context<Self>) {
        let (key, poe2) = (self.rare.now.1.clone(), self.at.poe2);
        self.rare.now.0 = name.clone();
        // One that changes nothing isn't waited for.
        self.rare.before = self.state().map(|s| s.tool.clone()).filter(|t| { let mut to = (**t).clone(); view::load(&mut to, poe2, &key, &name); to != **t });
        self.rare.stale = true;
        self.change(move |t| view::load(t, poe2, &key, &name), cx)
    }
    fn drop_set(&mut self, name: String, cx: &mut Context<Self>) {
        let (key, poe2) = (self.rare.now.1.clone(), self.at.poe2);
        if self.rare.now.0 == name { self.rare.now.0.clear() }
        self.change(move |t| view::unsave(t, poe2, &key, &name), cx)
    }
    fn save_set(&mut self, name: String, cx: &mut Context<Self>) {
        let (Some(s), true) = (self.state(), self.rare.seen.as_ref().is_some_and(|x| !x.1.ticked.is_empty())) else { return };
        let (key, poe2) = (self.rare.now.1.clone(), s.poe2);
        self.rare.now.0 = name.clone();
        let with = view::is_with_build(&s.tool, poe2, &key, &name);
        cx.emit(woke_window::Say::Note(format!("Saved \"{name}\"{}", if with { " with this build" } else { "" }).into(), None));
        self.change(move |t| { view::save(t, poe2, &key, &name); }, cx)
    }
}
