//! The Timeless jewel seed finder (PoE 1): pick a jewel, a socket and the stats you want, and every seed is gone
//! through; the best stand beside the ring they change, with prices a click away.
use super::bits::{Ask, MOD, bar_of, boxed_number, clear_button, grow, max_box, primary, save_mark};
use super::ring::{Drawn, Ring, Scene};
use super::{JewelWindow, Part, U};
use crate::feature::{self, Do, Rings, Scope, Tab};
use crate::source::Taken;
use crate::timeless::engine::{Jewel, Kind};
use crate::timeless::find::{Hit, Ranked, Scan, Seed, Stat, Want};
use crate::timeless::query::{Price, query};
use crate::timeless_view::{COLOURS, Card, ROWS, Setup, asking, chaos, jewels, price_title, price_word, raw};
use gpui::{AnyElement, App, ClickEvent, Context, Div, Entity, FocusHandle, RenderImage, Rgba, ScrollHandle, SharedString, Stateful, Window, div, prelude::*, px};
use serde_json::Value;
use std::rc::Rc;
use std::sync::Arc;
use woke_base::time::now_ms;
use woke_net::prices::units::Show;
use woke_panel::mod_tip;
use woke_ui::look::{tall, wide};
use woke_ui::parts::bits::{Spot, ghost, icon_button};
use woke_ui::parts::choose::segmented_told;
use woke_ui::parts::in_sight::in_sight;
use woke_ui::parts::item::{Named, art, tipped};
use woke_ui::parts::look::*;
use woke_ui::parts::on;
use woke_ui::parts::popup::{Entry, Item, item, menu, opener};
use woke_ui::parts::price::window_price;
use woke_ui::parts::reach::ByKey as _;
use woke_ui::parts::search::search;
use woke_ui::parts::states::skeleton;
use woke_ui::places::{Placed as _, word};
use woke_ui::text_input::{Field, FieldEvent};
use woke_ui::widgets::{button, tip};

/// A line of the list beside the seeds.
const LINE_TALL: f32 = 20.;
type Card2 = (String, String, Vec<String>);
fn card(c: Card) -> Card2 { (c.head, c.text.join("\n"), c.notes) }

pub struct Timeless {
    pub find: Entity<Field>,
    /// Round the box and its list: the keyboard is in one of them.
    near: FocusHandle,
    /// The list of stats is open.
    adding: bool,
    shown: usize,
    /// The seed last under the mouse.
    hovered: Option<u32>,
    chips: [Spot; 3],
    ring: Entity<Ring>,
    setup: Option<(Arc<Rings>, Value, Taken, Rc<Setup>, Rc<Vec<u64>>)>,
    ranked: Option<(Arc<(feature::Ask, Scan)>, Rc<Setup>, Rc<Ranked>)>,
    scrolls: [ScrollHandle; 2],
}
impl Timeless {
    pub fn new(w: &mut Window, cx: &mut Context<JewelWindow>) -> Timeless {
        let find = super::field("Add a stat: double damage, life, strength…", w, cx);
        cx.subscribe_in(&find, w, |this, _, e, w, cx| {
            let t = &mut this.timeless;
            match e {
                FieldEvent::Changed | FieldEvent::Focus => t.adding = true,
                FieldEvent::Submit => { this.add_first(cx) }
                FieldEvent::Blur => cx.defer_in(w, |this, w, cx| if !this.timeless.near.contains_focused(w, cx) { this.timeless.adding = false; cx.notify() }),
                _ => {}
            }
            cx.notify()
        }).detach();
        let ring = cx.new(Ring::new);
        cx.subscribe(&ring, |_, _, _: &Drawn, cx| cx.notify()).detach();
        Timeless { find, near: cx.focus_handle(), adding: false, shown: ROWS, hovered: None, chips: Default::default(), ring, setup: None, ranked: None, scrolls: Default::default() }
    }
    /// The window is away: what it holds of the lists goes.
    pub fn forget(&mut self) { (self.setup, self.ranked) = (None, None) }
    fn setup(&mut self, u: &U, r: &Arc<Rings>) -> (Rc<Setup>, Rc<Vec<u64>>) {
        let (own, mine) = (&u.s.tool["timeless"], Taken::of(&u.s, u.b.as_deref(), &r.p.jewel_slots));
        if let Some((of, o, m, s, lit)) = &self.setup && Arc::ptr_eq(of, r) && o == own && *m == mine { return (s.clone(), lit.clone()) }
        let had = self.setup.as_ref().filter(|s| Arc::ptr_eq(&s.0, r)).map(|s| (s.3.jewel, s.3.options.clone()));
        let s = Rc::new(Setup::new(&r.p, &r.t, &r.places, own, &mine, had));
        let lit = Rc::new(s.lit.clone());
        self.setup = Some((r.clone(), own.clone(), mine, s.clone(), lit.clone()));
        (s, lit)
    }
    /// The seeds in order, when what was gone through is of this jewel and these stats.
    fn ranked(&mut self, s: &Rc<Setup>, r: &Rings, scan: Option<&Arc<(feature::Ask, Scan)>>) -> Option<Rc<Ranked>> {
        let scan = scan.filter(|x| x.0.jewel == s.jewel && x.0.keys.iter().eq(s.wants.iter().map(|w| &w.key)))?;
        if let Some((of, by, r)) = &self.ranked && Arc::ptr_eq(of, scan) && Rc::ptr_eq(by, s) { return Some(r.clone()) }
        // Another list starts from its top.
        if self.ranked.as_ref().is_none_or(|r| !Arc::ptr_eq(&r.0, scan)) { (self.shown, self.hovered) = (ROWS, None) }
        let got = Rc::new(s.rank(&r.t, &scan.1));
        self.ranked = Some((scan.clone(), s.clone(), got.clone()));
        Some(got)
    }
}

/// A passive's or a stat's picture, round, ringed in a colour; without one the colour alone.
fn stat_icon(at: Option<Arc<RenderImage>>, colour: Option<Rgba>, wide: f32) -> Div {
    match at {
        Some(a) => { let size = tall(wide); div().flex().flex_none().items_center().justify_center().size(size + px(3.)).rounded_full().border(px(1.5)).border_color(colour.unwrap_or(c(0x8a6d3e))).child(gpui::img(a).size(size).aspect_square().rounded_full()) }
        None => dot(colour),
    }
}
fn dot(colour: Option<Rgba>) -> Div { div().flex_none().size(tall(8.)).rounded_full().when_some(colour, |d, c| d.bg(c)) }
/// How many passives get a stat: a dot each up to five, then the number after them, so more never looks like less.
/// `tight`: a dot and the number, for many columns.
fn dots(n: usize, colour: Rgba, tight: bool) -> Div {
    let d = div().flex().items_center().gap(px(3.)).num(SM);
    if n == 0 { return d.text_color(DIM).child("0") }
    if tight { return d.child(dot(Some(colour))).child(n.to_string()) }
    d.children((0..n.min(5)).map(|_| dot(Some(colour)))).when(n > 5, |d| d.child(div().bold().child(n.to_string())))
}
/// A long row of choices: the picked one's picture and name, and the list under it on a click.
fn chip(id: &'static str, spot: &Spot, sign: AnyElement, shown: String, u: &U, entries: impl Fn() -> Vec<Entry> + 'static) -> Stateful<Div> {
    let opens = opener(spot, &u.popups, format!("{id}-list"), move |p| menu(p, entries()));
    div().placed(id).relative().flex().flex_initial().min_w_0().max_w(wide(240.)).items_center().gap(px(6.)).h(tall(23.)).px(px(9.)).border_1().border_color(c(0x6a5030)).rounded(px(2.)).bg(gpui::linear_gradient(180., gpui::linear_color_stop(c(0x211a12), 0.), gpui::linear_color_stop(c(0x16110c), 1.)))
        .label(MD).text_color(c(0xe6c98a)).cursor_pointer().reach().hover(|s| s.text_color(c(0xf2d38c)).border_color(c(0xa07a44))).child(spot.mark()).child(sign).child(div().relative().min_w_0().truncate().children(word(|| shown.clone())).child(shown)).child(icon('\u{f0d7}', px(9.))).on_click(opens)
}
fn choice(u: &U, label: String, now: bool, set: impl Fn(&mut Value) + Clone + Send + 'static) -> Item {
    let f = u.feature.clone();
    let whole = label.clone();
    let i = item(label, on(move |(), _: &mut Window, _: &mut App| if !now { let set = set.clone(); f.act(Do::Change(Box::new(move |v| set(&mut v["timeless"])))) })).checked(now);
    // Longer than the menu shows.
    if whole.len() > 34 { i.title(whole) } else { i }
}

/// All that a row of the table is drawn from.
#[derive(Clone)]
struct Table { u: U, r: Arc<Rings>, s: Rc<Setup>, scan: Arc<(feature::Ask, Scan)>, scope: Scope, now: i64, on: Option<u32>, me: gpui::WeakEntity<JewelWindow> }
impl Table {
    fn art(&self, at: Option<usize>) -> Option<Arc<RenderImage>> { art_at(&self.r, at) }
    fn colour(i: usize) -> Rgba { gpui::rgb(COLOURS[i]) }
    fn cells(&self) -> impl Iterator<Item = (usize, &Want)> { self.s.wants.iter().enumerate() }
    fn head(&self) -> AnyElement {
        div().placed("seeds-head").flex().flex_none().items_end().gap(px(6.)).pt(px(6.)).pb(px(2.)).body(SM)
            .child(div().flex_none().w(wide(56.)).child("Seed")).child(div().placed("score").flex_none().w(wide(52.)).child("Score").tooltip(tip("Each passive's worth, added up")))
            .children(self.cells().map(|(i, w)| {
                let short = self.s.short(&w.key);
                div().placed(SharedString::from(format!("stat-head-{i}"))).flex().flex_1().min_w_0().items_center().gap(px(4.)).child(stat_icon(self.art(self.s.stat(&w.key).and_then(|o| o.icon)), Some(Table::colour(i)), 15.)).child(div().min_w_0().line_clamp(2).child(short)).tooltip(tip(self.s.plain(&w.key)))
            }))
            .when(self.s.ascendancy.is_some(), |d| d.child(div().placed("changes").flex_none().w(wide(58.)).child("Changes").tooltip(tip("The ascendancy notable the seed changes. Red: your build takes it."))))
            .child(div().flex().flex_none().justify_end().w(wide(78.)).pr(px(2.)).child("Price")).into_any_element()
    }
    fn row(&self, seed: &Seed, mine: bool) -> Stateful<Div> {
        let (s, n) = (&self.s, seed.seed);
        let id = |what: &str| SharedString::from(format!("{}{what}-{n}", if mine { "own-" } else { "" }));
        let hits = self.scan.1.hits(seed);
        let me = self.me.clone();
        let points = { let me = me.clone(); move |cx: &mut App| { let _ = me.update(cx, |t, cx| if t.timeless.hovered != Some(n) { t.timeless.hovered = Some(n); cx.notify() }); } };
        let by_key = points.clone();
        div().placed(id("seed")).flex().flex_none().items_center().gap(px(6.)).h(tall(22.)).body(SM).border_t_1().border_color(if mine { LINE_STRONG } else { LINE_SOFT }).reach().when(self.on == Some(n), |d| d.bg(ca(0xffffff, 0.06)))
            .on_hover(move |over, _, cx| if *over { points(cx) }).on_click(move |_, _, cx| by_key(cx))
            .child(div().flex_none().w(wide(56.)).pl(px(4.)).num(SM).text_color(GOLD_HI).children(word(|| n.to_string())).child(n.to_string())).child(div().flex_none().w(wide(52.)).num(SM).child(woke_net::client::number_text(seed.score)))
            .children(self.cells().map(|(i, _)| div().flex_1().min_w_0().child(dots(hits.iter().filter(|h| usize::from(h.want) == i).count(), Table::colour(i), s.wants.len() > 5))))
            .when(s.ascendancy.is_some(), |d| d.child(div().flex_none().w(wide(58.)).children(self.pick(n, id("pick")))))
            .child(div().flex().flex_none().justify_end().w(wide(78.)).pr(px(2.)).whitespace_nowrap().map(|d| if mine { d.text_color(DIM).child("yours") } else { d.child(self.price(n)) }))
    }
    fn pick(&self, seed: u32, id: SharedString) -> Option<Stateful<Div>> {
        let at = self.s.pick_of(&self.r.t, seed)?;
        let n = self.r.p.nodes.get(&u64::from(at))?;
        let yours = self.s.taken.contains(&at);
        let (head, text, notes) = card(self.s.change_card(&self.r.t, &self.r.places, n, Some(seed)));
        Some(div().placed(id).flex().opacity(if yours { 1. } else { 0.55 }).child(stat_icon(self.art(self.r.t.notable_art(at)), Some(if yours { DOWN } else { LINE_STRONG }), 15.)).tooltip(mod_tip(head, &text, notes)))
    }
    fn price(&self, seed: u32) -> Stateful<Div> {
        let p = self.u.s.seed(&self.scope, seed, self.now);
        let d = div().placed(SharedString::from(format!("price-{seed}"))).flex().justify_end().min_w(px(24.)).px(px(2.)).num(SM).cursor_pointer().reach().hover(|s| s.underline()).tooltip(tip(price_title(seed, p, self.s.max_div)));
        let d = match p {
            Some(Price::Listed(l)) => d.child(chaos(l, self.u.s.rates.divine).map_or_else(|| div().child(raw(l)), |c| window_price(&self.u.s.rates.format(c, Show::Auto, false), 12., false))),
            other => d.text_color(DIM).child(price_word(other, self.s.max_div)),
        };
        let (u, ask) = (self.u.clone(), self.ask(vec![seed]));
        d.on_click(move |_: &ClickEvent, _, cx| { cx.stop_propagation(); u.search(&ask, cx) })
    }
    fn ask(&self, seeds: Vec<u32>) -> Ask {
        let s = self.scope.clone();
        Rc::new(move || if seeds.is_empty() { Err("Add a stat first") } else { Ok((query(s.jewel, &s.conquerors, &seeds, s.max_div), None)) })
    }
}
fn art_at(r: &Rings, at: Option<usize>) -> Option<Arc<RenderImage>> { woke_ui::art::image(&format!("timeless/{}.png", r.t.art.get(at?)?)) }

impl JewelWindow {
    pub(super) fn timeless(&mut self, u: &U, w: &mut Window, cx: &mut Context<Self>) -> Part {
        let Some(r) = u.s.rings.get().cloned() else { return Part { body: vec![super::load(u, Tab::Timeless, u.s.rings.failed().map(Into::into), 8, false)], ..Part::default() } };
        let t = &mut self.timeless;
        let (s, lit) = t.setup(u, &r);
        // What has to be gone through, when it isn't the last thing that was.
        let ask = (!s.wants.is_empty() && !s.scope.is_empty()).then(|| feature::Ask { jewel: s.jewel, socket: s.socket, nodes: s.scope.clone(), keys: s.wants.iter().map(|w| w.key.clone()).collect(), ascendancy: s.ascendancy.clone() });
        let done = u.s.scan.as_ref().filter(|x| Some(&x.0) == ask.as_ref());
        let under_way = u.s.scanning.as_deref();
        if if done.is_some() { under_way.is_some() } else { under_way != ask.as_ref() || ask.is_none() && u.s.scan.is_some() } { u.feature.act(Do::Scan(ask.clone())) }
        let old = done.is_none();
        let ranked = if ask.is_some() { t.ranked(&s, &r, u.s.scan.as_ref()) } else { None };
        let rows: Vec<Seed> = ranked.iter().flat_map(|r| r.seeds.iter().take(t.shown).copied()).collect();
        let mine = ranked.as_ref().and_then(|r| r.mine);
        let current = mine.filter(|m| t.hovered == Some(m.1.seed)).map(|m| m.1).or_else(|| rows.iter().find(|x| Some(x.seed) == t.hovered).or(rows.first()).copied());
        let table = u.s.scan.clone().filter(|_| ranked.is_some()).map(|scan| Table { u: u.clone(), r: r.clone(), s: s.clone(), scan, scope: Scope { jewel: s.jewel, conquerors: s.conquerors(), max_div: s.max_div }, now: now_ms(), on: current.map(|c| c.seed), me: cx.weak_entity() });
        let side = self.beside(&s, &r, lit, table.as_ref(), &rows, mine.map(|m| m.1), current, cx);

        let mut body = vec![div().placed("wants").flex().flex_none().justify_between().pb(px(2.)).border_b_1().border_color(LINE).child("Stats you want").child(div().text_color(DIM).mr(px(28.)).child("worth")).into_any_element()];
        body.extend(s.wants.iter().enumerate().map(|(i, x)| want(i, x, &s, &r, u, w, cx)));
        if s.wants.len() < COLOURS.len() { body.push(self.adder(&s, &r, w, cx)) }
        let mut under = None;
        let note = |text: String| div().placed("nothing").flex().flex_none().items_center().gap(px(8.)).py(px(8.)).text_color(DIM).child(div().flex_1().min_w_0().child(text));
        if !s.wants.is_empty() {
            if let Some((why, more)) = s.nothing() {
                body.push(note(why).when(more, |d| d.child(button("count-all").child(s.whole_label()).on_click(u.click(|| Some(Box::new(|v| v["timeless"]["whole"] = true.into())))))).into_any_element())
            } else if let (Some(table), Some(ranked)) = (&table, &ranked) {
                if rows.is_empty() { body.push(note(format!("No seed gives {} here.", if s.wants.iter().any(|w| w.must) { "every locked stat" } else { "any of these" })).into_any_element()) } else {
                    let list = div().placed("seeds").flex().flex_col().flex_none().when(old, |d| d.opacity(0.5)).child(table.head());
                    body.push(list.children(rows.iter().map(|x| { let (t, x) = (table.clone(), *x); in_sight(22. * gpui::text_scale(), move |_, _| t.row(&x, false).into_any_element()) })).into_any_element());
                    under = mine.map(|m| div().flex_none().pl(px(8.)).pr(px(8.)).child(table.row(&m.1, true)).into_any_element());
                    if s.way.as_ref().is_some_and(|w| w.tie) { body.push(div().placed("tie").flex_none().text_color(DIM).child("Your build has two equally short ways from this socket to the start. The seeds count the one lit up beside the list; the game may use the other.").into_any_element()) }
                    let more = ranked.seeds.len() - rows.len();
                    let standing = s.standing(ranked);
                    body.push(div().flex().flex_none().items_center().justify_between().gap(px(8.)).py(px(2.)).child(div().placed("standing").relative().text_color(DIM).children(word(|| standing.clone())).child(standing))
                        .when(more > 0, |d| d.child(ghost("more").child(format!("Show {} more", more.min(ROWS))).on_click(cx.listener(|this, _, _, cx| { this.timeless.shown += ROWS; cx.notify() })))).into_any_element())
                }
            } else { body.push(skeleton("seeds-load", 8).into_any_element()) }
        }
        let foot = timeless_foot(&s, table.as_ref(), &rows, u, w, cx);
        Part { top: vec![self.picks(&s, &r, u)], side: Some(side), body, under, foot: Some(foot), ..Part::default() }
    }
    fn picks(&self, s: &Rc<Setup>, r: &Arc<Rings>, u: &U) -> AnyElement {
        let named = |j: Jewel| Named::new(j.rule().item);
        let (now, u1) = (s.jewel, u.clone());
        let jewel = tipped(chip("jewel", &self.timeless.chips[0], art(&named(now), 17., '\u{f3a5}'), now.rule().item.into(), u, move || {
            std::iter::once(Entry::Head("Timeless jewel".into())).chain(jewels().map(|j| choice(&u1, j.rule().item.into(), j == now, move |v| v["jewel"] = j.rule().id.into()).art(move || art(&named(j), 18., '\u{f3a5}')).into())).collect()
        }), named(now));
        let lord_art = |r: &Rings, k: Option<&str>| art_at(r, k.and_then(|k| r.t.keystones.get(k)).copied());
        let lord = (s.lords.len() > 1).then(|| {
            let (s1, r1, u1) = (s.clone(), r.clone(), u.clone());
            let picked = s.conqueror.map(|c| c.keystone.map_or(c.name, |k| k.0));
            let sign = match s.conqueror { None => icon('\u{f0c0}', px(11.)).into_any_element(), Some(c) => stat_icon(lord_art(r, c.keystone.map(|k| k.0)), None, 15.).into_any_element() };
            let (head, text, notes) = card(s.lord_card());
            chip("conqueror", &self.timeless.chips[1], sign, picked.unwrap_or("Any conqueror").into(), u, move || {
                let any = choice(&u1, "Any conqueror".into(), s1.conqueror.is_none(), |v| v["conqueror"] = "any".into()).sign('\u{f0c0}');
                [Entry::Head("Conqueror's keystone".into()), any.into()].into_iter().chain(s1.lords.iter().map(|l| {
                    let (name, id, art) = (l.keystone.map_or(l.name.into(), |k| format!("{} ({})", k.0, l.name)), l.id, lord_art(&r1, l.keystone.map(|k| k.0)));
                    choice(&u1, name, s1.conqueror.is_some_and(|c| c.id == id), move |v| v["conqueror"] = id.into()).art(move || stat_icon(art.clone(), None, 15.).into_any_element()).into()
                })).collect()
            }).tooltip(mod_tip(head, &text, notes))
        });
        let label = |r: &Rings, (id, has, own): (u32, bool, bool)| format!("{}{}", r.places.socket(id).map_or("Jewel socket", |s| &s.name), if !has { "" } else if own { " (yours)" } else { " (taken)" });
        let of = |r: &Rings, id: u32| art_at(r, r.places.socket(id).and_then(|s| s.by));
        let (s1, r1, u1) = (s.clone(), r.clone(), u.clone());
        let shown = s.sockets.iter().find(|x| x.0 == s.socket).map_or(String::new(), |x| label(r, *x));
        let socket = chip("socket", &self.timeless.chips[2], stat_icon(of(r, s.socket), None, 15.).into_any_element(), shown, u, move || {
            std::iter::once(Entry::Head("Jewel socket, named after what's in its ring".into())).chain(s1.sockets.iter().map(|x| {
                let (id, art) = (x.0, of(&r1, x.0));
                choice(&u1, label(&r1, *x), id == s1.socket, move |v| v["socket"] = id.into()).art(move || stat_icon(art.clone(), None, 15.).into_any_element()).into()
            })).collect()
        }).tooltip(tip("Jewel socket, named after what's in its ring"));
        let parts = if s.ascendancy.is_some() {
            Some(segmented_told("keep", s.keep, &[(false, "Any seed", "Lists seeds that change an ascendancy notable you take, too"), (true, "Keep my ascendancy", "Only seeds that leave the ascendancy notables you take as they are")], u.sets(|k: bool, v: &mut Value| v["timeless"]["keepAsc"] = k.into())))
        } else if s.walks() { None } else {
            let taken = if s.taken.is_empty() { "Needs a build: pick one above" } else { "Only the passives your build takes count" };
            let all = if s.jewel.rule().spreads { "Every passive the seed reaches counts" } else { "Every passive in the ring counts" };
            Some(segmented_told("scope", s.whole, &[(false, "Taken passives", taken), (true, s.whole_label(), all)], u.sets(|k: bool, v: &mut Value| v["timeless"]["whole"] = k.into())))
        };
        div().flex().items_center().gap(px(6.)).child(jewel).children(lord).child(socket).children(parts).into_any_element()
    }
    /// The ring, and what the seed under the mouse gives each passive.
    #[allow(clippy::too_many_arguments)]
    fn beside(&mut self, s: &Rc<Setup>, r: &Arc<Rings>, lit: Rc<Vec<u64>>, table: Option<&Table>, rows: &[Seed], mine: Option<Seed>, current: Option<Seed>, cx: &mut Context<Self>) -> AnyElement {
        let hits_of = |x: &Seed| table.map_or(&[][..], |t| t.scan.1.hits(x));
        // Those that can be looked at: the rows and yours.
        let all = || rows.iter().chain(&mine);
        let view = s.view(&r.p, all().map(hits_of));
        let mut hits: Vec<Hit> = current.iter().flat_map(|c| hits_of(c).iter().copied()).collect();
        // An ascendancy notable isn't in the picture.
        let circles: Vec<(u64, u32)> = hits.iter().filter(|h| r.t.kind_for(s.jewel, h.node) != Some(Kind::Ascendancy)).map(|h| (u64::from(h.node), COLOURS[usize::from(h.want)])).collect();
        hits.sort_by_key(|h| h.want);
        let seed = current.map(|c| c.seed);
        let says = {
            let (s, r, reached) = (s.clone(), r.clone(), std::cell::OnceCell::new());
            Rc::new(move |n: &woke_builds::passives::Node| (!n.name.is_empty()).then(|| {
                let reached = reached.get_or_init(|| s.reached(&r.t, &r.places, seed));
                s.change_card(&r.t, &r.places, n, seed.filter(|_| reached.contains(&(n.id as u32))))
            }))
        };
        let scene = Scene { p: r.p.clone(), lit, socket: u64::from(s.socket), view, ringed: s.jewel.ringed() };
        let node = |h: &Hit| r.p.nodes.get(&u64::from(h.node));
        self.timeless.ring.update(cx, |ring, cx| {
            ring.set(scene, circles.into_iter(), says, cx);
            ring.want(hits.iter().filter(|h| r.t.notable_art(h.node).is_none()).filter_map(|h| node(h).cloned()), cx);
        });
        let ring = self.timeless.ring.read(cx);
        let lines = hits.iter().map(|h| {
            let (colour, own) = (gpui::rgb(COLOURS[usize::from(h.want)]), r.t.notable_art(h.node));
            let art = own.map_or_else(|| node(h).and_then(|n| ring.icon(n)), |a| art_at(r, Some(a)));
            let text = table.zip(seed).map_or(String::new(), |(t, seed)| t.scan.1.lines(&r.t, s.jewel, seed, h).join(", "));
            let name = node(h).map_or(String::new(), |n| n.name.clone());
            let all = SharedString::from(format!("{name} {text}"));
            let styled = gpui::StyledText::new(all).with_highlights([(0..name.len(), gpui::HighlightStyle { color: Some(FG.into()), ..Default::default() })]);
            div().flex().flex_none().items_start().gap(px(6.)).child(div().flex().flex_none().items_center().justify_center().size(tall(18.)).child(stat_icon(art, Some(colour), 15.))).child(div().flex_1().min_w_0().pt(px(1.)).text_color(MOD).child(styled))
        });
        // Room for the longest list any of them has, and past that it scrolls, so moving over them never moves anything.
        let most = (2 * all().map(|x| hits_of(x).len()).max().unwrap_or(0).max(1)).min(14);
        div().placed("beside").flex().flex_col().flex_none().min_h_0().gap(px(6.)).pl(px(8.)).pb(px(6.)).child(self.timeless.ring.clone())
            .child(div().placed("key").flex().flex_col().min_h_0().gap(px(5.)).w(wide(272.)).h(tall(most as f32 * LINE_TALL)).py(px(2.)).pl(px(2.)).overflow_y_scroll().track_scroll(&self.timeless.scrolls[0]).body(SM).children(lines)
                .when(s.wants.is_empty(), |d| d.child(div().text_color(DIM).child("Pick the stats you want to see which seeds give them.")))).into_any_element()
    }
    fn add(&mut self, key: String, s: &Setup, cx: &mut Context<Self>) {
        self.feature.act(Do::Change(s.put(move |all| if all.len() < COLOURS.len() && all.iter().all(|w| w.key != key) { all.push(Want { key, weight: 100., must: false }) })));
        self.timeless.find.update(cx, |f, cx| f.set("", cx));
        self.timeless.adding = false;
        cx.notify()
    }
    /// Enter: the first of what was typed.
    fn add_first(&mut self, cx: &mut Context<Self>) {
        let typed = self.timeless.find.read(cx).text().trim().to_string();
        let Some(s) = self.timeless.setup.as_ref().map(|s| s.3.clone()).filter(|s| !typed.is_empty() && s.wants.len() < COLOURS.len()) else { return };
        if let Some(key) = s.matches(&typed).first().map(|o| o.key.clone()) { self.add(key, &s, cx) }
    }
    fn adder(&self, s: &Rc<Setup>, r: &Rings, w: &Window, cx: &mut Context<Self>) -> AnyElement {
        let t = &self.timeless;
        let typed = t.find.read(cx).text().trim().to_string();
        let list = t.adding.then(|| {
            let all = s.matches(&typed);
            let none = all.is_empty().then(|| div().px(px(6.)).py(px(3.)).text_color(DIM).child(format!("Nothing {} gives has those words.", s.item())));
            let line = |(n, o): (usize, &Stat)| {
                let (key, s) = (o.key.clone(), s.clone());
                div().placed(SharedString::from(format!("option-{n}"))).flex().flex_none().items_center().gap(px(8.)).px(px(6.)).py(px(3.)).text_color(MOD).cursor_pointer().reach().hover(|s| s.bg(ca(0xffffff, 0.06))).when(n == 0 && !typed.is_empty(), |d| d.bg(ca(0xffffff, 0.06)))
                    .child(stat_icon(art_at(r, o.icon), None, 15.)).child(div().flex_1().min_w_0().child(o.lines.join(", "))).children((!o.name.is_empty()).then(|| div().flex_none().text_color(DIM).child(o.name.clone())))
                    .on_click(cx.listener(move |this, _, _, cx| this.add(key.clone(), &s, cx)))
            };
            div().placed("options").flex().flex_col().flex_none().max_h(tall(208.)).overflow_y_scroll().track_scroll(&t.scrolls[1]).border_1().border_color(LINE).rounded(px(2.)).bg(WELL).body(SM).children(all.into_iter().enumerate().map(line)).children(none)
        });
        div().id("adder").track_focus(&t.near).flex().flex_col().flex_none().gap(px(4.)).pt(px(3.))
            .on_mouse_down_out(cx.listener(|this, _, _, cx| if std::mem::take(&mut this.timeless.adding) { cx.notify() }))
            .child(div().placed("add-stat").child(search(&t.find, 0., w, cx)).on_click(cx.listener(|this, _, _, cx| { this.timeless.adding = true; cx.notify() }))).children(list).into_any_element()
    }
}
fn want(i: usize, x: &Want, s: &Rc<Setup>, r: &Rings, u: &U, w: &mut Window, cx: &mut App) -> AnyElement {
    let id = |what: &str| SharedString::from(format!("{what}-{i}"));
    let change = |f: fn(&mut Vec<Want>, usize)| { let (s, key) = (s.clone(), x.key.clone()); u.click(move || Some(s.put_one(&key, f))) };
    let (feature, of, key) = (u.feature.clone(), s.clone(), x.key.clone());
    let worth = boxed_number(SharedString::from(format!("worth-{i}")), woke_ui::steps::Steps::from(0.).by(5.).at(x.weight), "", 48., on(move |v: Option<f64>, _: &mut Window, cx: &mut App| {
        // One that isn't a worth: the box shows the last again.
        match v.filter(|v| *v >= 0.) { Some(v) => feature.act(Do::Change(of.put_one(&key, move |all, i| all[i].weight = v))), None => cx.refresh_windows() }
    }), w, cx).tooltip(tip("What one passive with this stat is worth. A lower roll counts for less."));
    let line = div().placed(id("want-line")).flex_1().min_w_0().text_color(MOD).child(s.plain(&x.key));
    let line = match s.stat_card(&x.key).map(card) { Some((head, text, notes)) => line.tooltip(mod_tip(head, &text, notes)), None => line };
    div().placed(id("want")).flex().flex_none().items_center().gap(px(8.)).min_h(tall(26.)).py(px(2.)).border_b_1().border_color(LINE_SOFT).body(SM)
        .child(div().placed(id("must")).flex().flex_none().items_center().justify_center().size(tall(14.)).rounded(px(2.)).bg(gpui::rgb(COLOURS[i])).cursor_pointer().reach().when(x.must, |d| d.child(icon('\u{f023}', px(8.)).text_color(PANEL_SOLID)))
            .tooltip(tip(if x.must { "Every seed listed has it. Click to make it optional." } else { "Click so every seed listed has it" })).on_click(change(|all, i| all[i].must = !all[i].must)))
        .child(stat_icon(art_at(r, s.stat(&x.key).and_then(|o| o.icon)), None, 15.)).child(line).child(worth)
        .child(icon_button(id("remove"), '\u{f00d}', "Remove").text_color(DIM).on_click(change(|all, i| { all.remove(i); }))).into_any_element()
}
fn timeless_foot(s: &Rc<Setup>, table: Option<&Table>, rows: &[Seed], u: &U, w: &mut Window, cx: &mut App) -> AnyElement {
    let per = s.per_search();
    let batch: Vec<u32> = rows.iter().take(per).map(|x| x.seed).collect();
    let scope = Scope { jewel: s.jewel, conquerors: s.conquerors(), max_div: s.max_div };
    let now = now_ms();
    let a = asking(rows, per, |seed| u.s.seed(&scope, seed, now));
    let ask: Ask = table.map_or_else(|| Rc::new(|| Err("Add a stat first")) as Ask, |t| t.ask(batch.clone()));
    let (of, me) = (s.clone(), u.clone());
    let clear = on(move |(), _: &mut Window, _: &mut App| me.feature.act(Do::Change(of.put(Vec::clear))));
    let title = s.clone();
    let save = save_mark(u, !batch.is_empty(), &ask, Rc::new(move || title.title()), cx);
    let trade = icon_button("trade-site", '\u{f35d}', format!("Open the trade site with the top {} seeds", batch.len())).text_color(GOLD).map(|d| if batch.is_empty() { d.opacity(0.4).cursor_default() } else { let u = u.clone(); d.on_click(move |_, _, cx| u.search(&ask, cx)) });
    let told = format!("One trade search for the cheapest listing of each{}", if scope.conquerors.len() > 1 { ". Pick a conqueror to look up 30 at once" } else { "" });
    let can = !a.busy && !a.seeds.is_empty();
    let (label, me, seeds) = (SharedString::from(a.label), u.clone(), a.seeds);
    let price = primary("price").min_w(px(70.)).tooltip(tip(told)).map(|d| if !can { d.opacity(0.5).cursor_default() } else { d.on_click(move |_, _, cx| if me.s.league.is_none() { me.note("Pick a league in the settings first", cx) } else { me.feature.act(Do::Seeds(scope.clone(), seeds.clone())) }) }).children(word(|| label.clone())).child(label.clone());
    let max = max_box("max-div", s.max_div, super::set_max(u, Some("timeless")), u, w, cx);
    div().flex().flex_none().flex_col().gap(px(4.)).child(bar_of(vec![]).child(max).child(grow()).child(clear_button(!s.wants.is_empty(), clear)).children(save).child(trade).child(price))
        .children(a.failed.map(|t| div().placed("foot-warn").flex().items_center().gap(px(5.)).body(SM).text_color(BAD_FG).child(icon('\u{f06a}', SM)).child(t))).into_any_element()
}
