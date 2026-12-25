//! The Preview tab (PreviewTab.vue): a pile of sample drops as your filter
//! shows them, beside another filter's if you like.
use woke_ui::places::Placed as _;
use super::PageCx;
use crate::drops::{self, Drop, Shown};
use crate::jump::open_rule;
use crate::look::*;
use crate::nav::Tab;
use crate::parts::bits::{css, empty, game_colour, ghost, glyph, info, measured, text_width, toggle};
use crate::parts::choose::{choose, segmented};
use crate::parts::item::name_tip;
use crate::parts::label::{SIZE, as_in_game, label, sound_name, text_px};
use crate::parts::popup::{Entry, item, menu};
use crate::parts::on;
use crate::pile::{self, Rect};
use crate::sound::can_play;
use gpui::{Animation, AnimationExt, AnyElement, AnyView, App, Context, MouseButton, SharedString, Window, div, prelude::*, px};
use std::sync::Arc;
use woke_loot::currency::STEP_NAMES;
use woke_loot::doc::Doc;
use woke_loot::tuning::Game;
use woke_loot::matcher::Matcher;
use woke_loot::names::rule_label;
use woke_loot::style::Patch;
use woke_loot::{LEVEL_NAMES, js};
use woke_ui::widgets::tip;

const SCALE: f32 = 1.15;
const DROPS: usize = 40;
/// Room above the labels for beams.
const BEAM_ROOM: f32 = 40.;
/// The area level maps start at, where the levelling rules end.
fn maps_from(poe2: bool) -> u16 { if poe2 { 65 } else { 68 } }
fn lv_note(poe2: bool) -> String { format!("🌱 Kept by levelling: below area level {} (hideouts excepted) the levelling rules keep supplies, uniques and gems visible, whatever the strictness. Loot › Levelling turns them off.", maps_from(poe2)) }
/// The area level of a map tier.
fn level_of(poe2: bool, tier: u16) -> u16 { if poe2 { 64 + tier } else { 67 + tier } }
/// Where the pile drops with no area known: PoE 1's default is PoE 2's T16 as well.
fn first_area(poe2: bool, fallback: u16) -> u16 { if poe2 && fallback == 83 { 80 } else { fallback } }

#[derive(Clone, Copy, PartialEq, Eq)]
enum Pile { Steps, Real }
#[derive(Clone, Copy, PartialEq, Eq)]
enum Against { Off, Untouched, Level(usize) }

/// One filter's ground.
#[derive(Default)]
struct Side { list: Vec<Shown>, placed: Vec<Placed>, width: f32, height: f32 }
struct Placed { at: usize, rect: Rect, fit: f32, differs: bool }
type Asked = (usize, u16, u32, Pile, Against, Vec<Drop>);

struct Preview {
    p: PageCx,
    area: u16,
    seed: u32,
    pile: Pile,
    against: Against,
    ghosts: bool,
    drops: Vec<Drop>,
    /// How many of a side's first drops are searched ones.
    picks: usize,
    sides: Vec<Side>,
    asked: Option<Asked>,
    /// The filter compared with, and the build it was made beside.
    other: Option<(Against, usize, Arc<Doc>)>,
    comparing: bool,
    turn: usize,
    /// Grows with each new pile: its labels fall.
    fell: usize,
}

pub fn view(p: &PageCx, _: &mut Window, cx: &mut App) -> AnyView {
    let p = p.clone();
    cx.new(|cx| {
        cx.observe(&p.filter, |this: &mut Preview, _, cx| this.read(cx)).detach();
        cx.observe(&p.nav, |this, _, cx| this.read(cx)).detach();
        let f = p.filter.read(cx);
        let area = f.area_now().map_or_else(|| first_area(f.poe2(), f.area_level() as u16), |a| a as u16);
        let mut out = Preview { p, area, seed: 1, pile: Pile::Steps, against: Against::Off, ghosts: true, drops: vec![], picks: 0, sides: vec![], asked: None, other: None, comparing: false, turn: 0, fell: 0 };
        out.read(cx);
        out
    }).into()
}

impl Preview {
    /// Runs the pile through the filter again when something it hangs on
    /// changed. The same drops stay on the ground after an edit; a new pile
    /// falls on a reroll, another area or kind, and when you come back.
    fn read(&mut self, cx: &mut Context<Self>) {
        cx.notify();
        let nav = self.p.nav.read(cx);
        if nav.tab != Tab::Preview { self.asked = None; return }
        let mut picks = nav.picks.clone();
        for d in &mut picks { d.facts.area_level = Some(self.area.into()) }
        let f = self.p.filter.read(cx);
        let Some(job) = f.job() else { return };
        let built = f.stamp().1;
        let ask: Asked = (built, self.area, self.seed, self.pile, self.against, picks);
        if self.asked.as_ref() == Some(&ask) { return }
        let same = self.asked.as_ref().is_some_and(|a| (a.1, a.2, a.3) == (ask.1, ask.2, ask.3));
        let fresh = !same;
        let kept = same.then(|| self.drops.clone()).filter(|d| !d.is_empty());
        let had = self.other.clone().filter(|o| o.0 == self.against && o.1 == built).map(|o| o.2);
        let make = match (self.against, &had) {
            (Against::Off, _) | (_, Some(_)) => None,
            (Against::Untouched, None) => f.other(None).map(|m| Box::new(m) as Box<dyn FnOnce() -> Doc + Send>),
            (Against::Level(l), None) => f.other(Some(l)).map(|m| Box::new(m) as Box<dyn FnOnce() -> Doc + Send>),
        };
        self.comparing = make.is_some();
        self.turn += 1;
        let turn = self.turn;
        self.asked = Some(ask.clone());
        let work = cx.background_spawn(async move {
            let (_, area, seed, kind, against, picks) = ask;
            let c = job.ctx();
            let doc = &job.built.doc;
            let drops = kept.unwrap_or_else(|| match kind {
                Pile::Steps => drops::steps(&c, doc, &job.built.rows, area, seed),
                Pile::Real if c.poe2() => drops::real2(&c, &job.built.rows, area, seed, DROPS),
                Pile::Real => drops::roll(&c, area, seed, DROPS),
            });
            let through = |doc: &Doc| { let m = Matcher::new(c.game, doc); picks.iter().chain(&drops).map(|d| drops::run(&m, d.clone())).collect::<Vec<_>>() };
            let mine = through(doc);
            let other = had.or_else(|| make.map(|m| Arc::new(m()))).filter(|_| against != Against::Off);
            let theirs = other.as_ref().map(|d| through(d));
            (drops, picks.len(), mine, theirs, other.map(|d| (against, built, d)))
        });
        cx.spawn(async move |this, cx| {
            let (drops, picks, mine, theirs, other) = work.await;
            let _ = this.update(cx, |this, cx| {
                if this.turn != turn { return }
                (this.drops, this.picks, this.comparing) = (drops, picks, false);
                if fresh { this.fell += 1 }
                if other.is_some() { this.other = other }
                this.sides = [Some(mine), theirs].into_iter().flatten().map(|list| Side { list, ..Side::default() }).collect();
                cx.notify();
            });
        }).detach();
    }
    fn place(&mut self, width: f32, window: &Window) {
        if self.sides.first().is_none_or(|s| s.width == width) { return }
        let least = if self.against == Against::Off { 380. } else { 250. };
        let hides: Vec<Vec<bool>> = self.sides.iter().map(|s| s.list.iter().map(Shown::hidden).collect()).collect();
        for (n, side) in self.sides.iter_mut().enumerate() {
            let against = hides.get(1 - n);
            let mut placed: Vec<Placed> = side.list.iter().enumerate().filter(|(_, d)| self.ghosts || !d.hidden())
                .map(|(at, d)| Placed { at, rect: Rect { x: 0., y: 0., w: 0., h: 0. }, fit: SCALE, differs: against.is_some_and(|a| a.get(at).is_some_and(|h| *h != d.hidden())) }).collect();
            let sizes: Vec<(f32, f32)> = placed.iter_mut().map(|x| {
                let d = &side.list[x.at];
                let size = |scale: f32| { let h = text_px(d.look.font_size.unwrap_or(SIZE), scale); ((text_width(&d.drop.label, LABEL, as_in_game(h), window) + 18.).ceil(), (h * 1.35 + 4.).ceil()) };
                x.fit = SCALE * pile::fit(size(SCALE).0, width);
                size(x.fit)
            }).collect();
            let (rects, height) = pile::lay_past(&sizes, width, least, self.seed + u32::from(self.area), BEAM_ROOM, (104., 82.));
            for (x, r) in placed.iter_mut().zip(rects) { x.rect = r }
            (side.placed, side.width, side.height) = (placed, width, height);
        }
    }
    /// Lays the labels out again.
    fn stir(&mut self) { for s in &mut self.sides { s.width = 0. } }

    fn name(&self, against: Against, cx: &App) -> String {
        match against {
            Against::Off => format!("Your filter · {}", LEVEL_NAMES[self.p.filter.read(cx).cfg.level.min(6)]),
            Against::Untouched => "our base, no rules on it".into(),
            Against::Level(l) => format!("{}, with your changes", LEVEL_NAMES[l]),
        }
    }
    fn head(&self, cx: &mut Context<Self>) -> AnyElement {
        let this = cx.entity();
        let mut areas: Vec<(u16, SharedString)> = vec![(45, "Acts".into())];
        let poe2 = self.p.filter.read(cx).poe2();
        areas.extend([1, 10, 16].map(|t| (level_of(poe2, t), SharedString::from(format!("T{t}")))));
        if let Some(now) = self.p.filter.read(cx).area_now().map(|a| a as u16).filter(|n| !areas.iter().any(|a| a.0 == *n)) { areas.push((now, format!("Now {now}").into())) }
        if !areas.iter().any(|a| a.0 == self.area) { areas.push((self.area, self.area.to_string().into())) }
        let set = { let this = this.clone(); on(move |a, _: &mut Window, cx: &mut App| this.update(cx, |t, cx| { t.area = a; t.read(cx) })) };
        let area = choose("preview-area", &self.area, areas, &self.p.popups, set).tooltip(tip("Area level the pile drops in"));
        let level = self.p.filter.read(cx).cfg.level;
        let mut others: Vec<(u8, SharedString)> = vec![(0, "No comparison".into()), (1, "vs our base, no rules on it".into())];
        others.extend(LEVEL_NAMES.iter().enumerate().filter(|(i, _)| *i != level).map(|(i, n)| (i as u8 + 2, format!("vs {n}, with your changes").into())));
        let now = match self.against { Against::Off => 0, Against::Untouched => 1, Against::Level(l) => l as u8 + 2 };
        let set = { let this = this.clone(); on(move |a: u8, _: &mut Window, cx: &mut App| this.update(cx, |t, cx| { t.against = match a { 0 => Against::Off, 1 => Against::Untouched, l => Against::Level(l as usize - 2) }; t.stir(); t.read(cx) })) };
        let compare = choose("preview-compare", &now, others, &self.p.popups, set).w(px(224.));
        let set = { let this = this.clone(); on(move |m, _: &mut Window, cx: &mut App| this.update(cx, |t, cx| { t.pile = m; t.read(cx) })) };
        let kind = segmented("preview-kind", self.pile, &[(Pile::Steps, "Every step", None, GOLD_HI), (Pile::Real, "Real pile", None, GOLD_HI)], set)
            .tooltip(tip(if self.pile == Pile::Steps { "A few drops from each step, Hidden to Tink, as your filter shows them" } else { "Drops as often as they really fall: on a strict filter, mostly hidden" }));
        let show = on(move |v, _: &mut Window, cx: &mut App| this.update(cx, |t, cx| { t.ghosts = v; t.stir(); cx.notify() }));
        div().flex().flex_none().flex_wrap().items_center().gap(px(12.)).child(area).child(compare).child(kind).child(toggle("preview-ghosts", self.ghosts, "Show hidden", show)).child(div().flex_1())
            .child(ghost("reroll").child(icon('\u{f522}', XS)).child("Reroll").tooltip(tip("Drop a new pile")).on_click(cx.listener(|t, _, _, cx| { t.seed += 1; t.read(cx) }))).into_any_element()
    }
    fn searched(&self, cx: &App) -> Option<AnyElement> {
        let nav = &self.p.nav;
        let picks = &nav.read(cx).picks;
        (!picks.is_empty()).then(|| div().flex().flex_none().flex_wrap().items_center().gap(px(4.)).body(XS).child(div().text_color(DIM).child("Searched")).children(picks.iter().enumerate().map(|(i, d)| {
            let nav = nav.clone();
            let gear = d.facts.width.is_some() && matches!(d.facts.rarity.as_deref(), Some("Magic" | "Rare"));
            let words = if gear { format!("{} · {}", d.label, d.facts.rarity.as_deref().unwrap_or_default()) } else { d.label.clone() };
            div().placed(("pick", i)).flex().items_center().gap(px(5.)).h(woke_ui::look::tall(20.)).px(px(8.)).rounded(px(10.)).border_1().border_color(LINE).bg(PANEL_2).cursor_pointer().hover(|s| s.border_color(ACCENT)).child(words).child(icon('\u{f00d}', XS).text_color(DIM))
                .tooltip(name_tip(&self.p.filter, d.facts.name.to_string(), frame(d), Some("Click to take it off the ground".into()))).on_click(move |_, _, cx| nav.update(cx, |n, cx| n.take_pick(i, cx)))
        })).into_any_element())
    }
    fn side(&self, n: usize, cx: &mut Context<Self>) -> AnyElement {
        let side = &self.sides[n];
        let shown: Vec<&Shown> = side.list.iter().filter(|d| !d.hidden()).collect();
        let beams = shown.iter().filter(|d| d.look.effect.clone().flatten().is_some()).count();
        let mut sounds: Vec<(woke_loot::Str, f64, usize)> = vec![];
        for s in shown.iter().filter_map(|d| d.look.sound.clone().flatten()) {
            match sounds.iter_mut().find(|x| x.0 == s.id) { Some(x) => x.2 += 1, None => sounds.push((s.id.clone(), s.volume, 1)) }
        }
        sounds.sort_by_key(|s| std::cmp::Reverse(s.2));
        let heard: usize = sounds.iter().map(|s| s.2).sum();
        let kept = shown.iter().filter(|d| d.levelling).count();
        let only = self.sides.get(1 - n).map_or(0, |o| side.list.iter().zip(&o.list).filter(|(a, b)| !a.hidden() && b.hidden()).count());
        let title = self.name(if n == 0 { Against::Off } else { self.against }, cx);
        let counts = (self.pile == Pile::Steps).then(|| {
            let mut of = [0usize; 6];
            for d in &side.list { of[d.step() as usize] += 1 }
            div().flex().gap(px(8.)).num(XS).text_color(DIM).children(of.into_iter().enumerate().map(|(s, k)| {
                let name = STEP_NAMES[s];
                div().placed(("on", s)).when(k == 0, |d| d.text_color(FAINT)).child(format!("{name} {k}")).tooltip(tip(if k > 0 { format!("{k} on {name}") } else { format!("Nothing in this pile lands on {name}") }))
            }))
        });
        let head = div().flex().flex_wrap().items_center().gap(px(8.)).child(div().font_weight(gpui::FontWeight::BOLD).child(title))
            .child(div().num(XS).text_color(DIM).child(format!("{} of {} shown · {beams} beam{} · {heard} with sound", shown.len(), side.list.len(), if beams == 1 { "" } else { "s" })))
            .when(only > 0, |d| d.child(div().body(XS).text_color(ACCENT).child(format!("· {only} shown here, hidden there"))))
            .when(kept > 0, |d| d.child(div().placed("levelling").flex().items_center().gap(px(4.)).body(XS).text_color(c(0xb8d48a)).child(icon('\u{f4d8}', XS)).child(format!("{kept} kept by levelling, whatever the strictness")).tooltip(tip(format!("Shown by levelling rules below area level {}, whatever the strictness", maps_from(self.p.filter.read(cx).poe2()))))))
            .children(counts);
        let (w, h) = (side.width.max(1.), side.height);
        let ground = div().relative().w_full().h(px(h)).overflow_hidden().rounded(px(2.)).border_1().border_color(LINE).bg(vertical(c(0x24221d), c(0x191814)))
            .children(side.placed.iter().filter_map(|x| {
                let d = &side.list[x.at];
                let fx = d.look.effect.clone().flatten().filter(|_| !d.hidden())?;
                let ink = game_colour(&fx.color);
                Some(div().absolute().top_0().left(px(x.rect.x + x.rect.w / 2. - 1.)).w(px(3.)).h(px(x.rect.y + 2.)).opacity(if fx.temp { 0.4 } else { 0.85 }).bg(vertical(gpui::Rgba { a: 0., ..ink }, ink))
                    .with_animation(format!("beam {n} {} {}", self.fell, x.at), falls(x.at), {
                        let (y, full) = (0., if fx.temp { 0.4 } else { 0.85 });
                        move |d, t| if t < 1. { d.opacity(t * full).top(px(y - 8. * (1. - t))) } else { d }
                    }))
            }))
            .children(side.placed.iter().map(|x| self.drop(n, x, cx)))
            .child(div().absolute().right(px(8.)).top(px(8.)).w(px(92.)).h(px(70.)).rounded(px(2.)).bg(ca(0, 0.55)).border_1().border_color(ca(0xffffff, 0.12)).children(side.placed.iter().filter_map(|x| {
                let d = &side.list[x.at];
                let m = d.look.icon.clone().flatten().filter(|_| !d.hidden())?;
                let s = [15., 11., 8.][(m.size as usize).min(2)];
                let (cx_, cy) = ((x.rect.x + x.rect.w / 2.) / w * 92., (x.rect.y + x.rect.h / 2.) / h.max(1.) * 70.);
                Some(div().absolute().left(px(cx_ - s / 2.)).top(px(cy - s / 2.)).text_size(px(as_in_game(s))).line_height(px(as_in_game(s))).text_color(game_colour(&m.color)).child(glyph(&m.shape)))
            })));
        let sounds = (!sounds.is_empty()).then(|| div().flex().flex_wrap().items_center().gap(px(6.)).body(XS).child(div().text_color(DIM).child("Sounds")).children(sounds.into_iter().enumerate().map(|(i, (id, volume, k))| {
            let (ok, name, filter) = (can_play(&id), sound_name(&id), self.p.filter.clone());
            div().placed(("sound", i)).flex().items_center().gap(px(5.)).px(px(8.)).py(px(1.)).rounded(px(10.)).border_1().border_color(LINE).bg(PANEL_2)
                .tooltip(tip(if ok { format!("Play {name}") } else { "This sound can't be played here".to_string() })).child(icon(if ok { '\u{f04b}' } else { '\u{f028}' }, XS)).child(name).child(div().text_color(FAINT).child(format!("×{k}")))
                .map(|d| if ok { d.cursor_pointer().hover(|s| s.border_color(ACCENT)).on_click(move |_, _, cx| filter.update(cx, |f, cx| f.play(&id, volume, cx))) } else { d.text_color(DIM) })
        })));
        div().placed(("side", n)).flex().flex_col().flex_none().gap(px(4.)).child(head).child(ground).children(sounds).into_any_element()
    }
    fn drop(&self, n: usize, x: &Placed, cx: &mut Context<Self>) -> AnyElement {
        let d = &self.sides[n].list[x.at];
        let look = Patch { text: Some(d.look.text.clone().unwrap_or_else(|| d.plain_colour())), ..d.look.clone() };
        let r = x.rect;
        let picked = x.at < self.picks;
        let at = x.at;
        let el = div().placed((if n == 0 { "drop" } else { "other" }, at)).absolute().left(px(r.x)).top(px(r.y)).w(px(r.w)).h(px(r.h)).cursor(woke_ui::cursors::ROW).hover(|s| s.opacity(0.8))
            .child(label(d.drop.label.clone(), &look, x.fit, d.hidden()));
        // Lines round the label: a searched one, and one the other filter treats otherwise.
        let ring = |far: f32, w: f32| div().absolute().left(px(-far)).top(px(-far)).w(px(r.w + 2. * far)).h(px(r.h + 2. * far)).border(px(w)).border_color(ACCENT);
        el.when(x.differs, |e| e.child(ring(2., 1.).border_dashed())).when(picked, |e| e.child(ring(4., 2.)))
            .when(d.levelling, |e| e.child(div().absolute().top(px(-6.)).right(px(-6.)).text_color(css(&woke_loot::style::Colour::new([184., 212., 138.], 255.))).child(icon('\u{f4d8}', XS))))
            .tooltip(name_tip(&self.p.filter, d.drop.facts.name.to_string(), frame(&d.drop), Some(says(d, self.p.filter.read(cx).poe2()))))
            .on_click(cx.listener(move |this, _, _, cx| { if let Some(d) = this.sides.get(n).and_then(|s| s.list.get(at)).filter(|d| !d.kind.is_empty()).cloned() { open_rule(&this.p, &d, cx) } }))
            .on_mouse_down(MouseButton::Right, cx.listener(move |this, e: &gpui::MouseDownEvent, _, cx| {
                cx.stop_propagation();
                let Some(d) = this.sides.get(n).and_then(|s| s.list.get(at)).cloned() else { return };
                let (p, poe2) = (this.p.clone(), this.p.filter.read(cx).poe2());
                this.p.popups.update(cx, |pop, cx| pop.show("drop-menu", e.position, cx, move |_, _| menu(&p.popups, choices(&p, &d, poe2))));
            }))
            .with_animation(format!("falls {n} {} {at}", self.fell), falls(at), move |d, t| if t < 1. { d.opacity(t).top(px(r.y - 8. * (1. - t))) } else { d })
            .into_any_element()
    }
}
/// A new pile's labels and beams fall into place one after the other: 0.28 s each, 14 ms apart.
fn falls(at: usize) -> Animation {
    let (wait, fall) = (at as f32 * 0.014, 0.28);
    Animation::new(std::time::Duration::from_secs_f32(wait + fall)).with_easing(move |t| { let left = 1. - ((t * (wait + fall) - wait) / fall).clamp(0., 1.); 1. - left * left })
}
fn frame(d: &Drop) -> &'static str {
    match (d.facts.rarity.as_deref(), d.facts.item_class.as_deref().unwrap_or_default()) {
        (Some("Unique"), _) => "unique",
        (_, c) if c.ends_with("Gems") => "gem",
        (_, "Stackable Currency") => "currency",
        _ => "normal",
    }
}
fn rule_of(d: &Shown, poe2: bool) -> String { if d.kind.is_empty() { "no rule (shows by default)".into() } else { rule_label(if poe2 { Game::Poe2 } else { Game::Poe1 }, &d.kind, &d.tier) } }
/// Which rule shows it, and how.
fn says(d: &Shown, poe2: bool) -> String {
    let f = &d.drop.facts;
    let how = if d.hidden() { "Hidden" } else { d.known().map_or("Shown", |s| STEP_NAMES[s as usize]) };
    let mut out = vec![format!("{how} by {}", rule_of(d, poe2))];
    let mut kind = format!("{} {}", f.rarity.as_deref().unwrap_or_default(), f.item_class.as_deref().unwrap_or_default());
    if let Some(t) = f.map_tier.filter(|t| *t > 0.) { kind += &format!(", tier {}", js::num(t)) }
    if let Some(g) = &f.socket_groups { kind += &format!(", sockets {}", g.iter().map(|s| s.to_string()).collect::<Vec<_>>().join("-")) }
    out.push(kind.trim().to_string());
    if let Some(s) = d.look.sound.clone().flatten() { out.push(sound_name(&s.id)) }
    if let Some(e) = d.look.effect.clone().flatten() { out.push(format!("{} beam{}", e.color, if e.temp { " on drop" } else { "" })) }
    if let Some(m) = d.look.icon.clone().flatten() { out.push(format!("Map icon: {} {}", m.color, m.shape.to_lowercase())) }
    if d.levelling { out.push(lv_note(poe2)) }
    out.join("\n")
}
fn choices(p: &PageCx, d: &Shown, poe2: bool) -> Vec<Entry> {
    let mut out: Vec<Entry> = vec![];
    if !d.kind.is_empty() {
        let (p, d) = (p.clone(), d.clone());
        out.push(item(format!("Open {}", rule_of(&d, poe2)), on(move |(), _: &mut Window, cx: &mut App| open_rule(&p, &d, cx))).sign('\u{f35d}').into());
    }
    if let Some(s) = d.look.sound.clone().flatten().filter(|s| can_play(&s.id)) {
        let filter = p.filter.clone();
        out.push(item(format!("Play {}", sound_name(&s.id)), on(move |(), _: &mut Window, cx: &mut App| filter.update(cx, |f, cx| f.play(&s.id, s.volume, cx)))).sign('\u{f04b}').into());
    }
    out
}

impl Render for Preview {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (width, sizer) = measured("preview-ground", 1040., window, cx);
        self.place(width - 2., window);
        let sides: Vec<AnyElement> = (0..self.sides.len()).map(|n| self.side(n, cx)).collect();
        let waits = sides.is_empty();
        div().placed("preview").size_full().overflow_y_scroll().flex().flex_col().gap(px(8.)).px(px(10.)).pt(px(6.)).pb(px(12.)).child(self.head(cx)).children(self.searched(cx))
            .child(div().relative().w_full().h(px(0.)).flex_none().child(sizer)).children(sides)
            .when(waits, |d| d.child(empty("Loading the filter…")))
            .when(self.comparing, |d| d.child(div().body(XS).text_color(FAINT).child(self.name(self.against, cx)).child(" …")))
            .child(div().flex().flex_none().items_center().gap(px(8.)).pt(px(2.)).body(XS).text_color(FAINT).child(format!("Area level {}", self.area)).child(info("preview-says", "Sample drops for this area level. Click a label to open its rule.")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn map_tiers_by_game() {
        assert_eq!([1, 10, 16].map(|t| level_of(false, t)), [68, 77, 83]);
        assert_eq!([1, 10, 16].map(|t| level_of(true, t)), [65, 74, 80]);
        assert_eq!((first_area(true, 83), first_area(false, 83), first_area(true, 70)), (80, 83, 70));
    }
}
