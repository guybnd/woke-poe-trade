//! A page whose items show by their price: Currency now, every other kind of
//! loot with a price as its sections are named (CurrencyTab.vue).
use super::{PageCx, item_card, soon};
use crate::edit::{self, Do, Scope, State};
use crate::facts::{self, Cut, Group, Only, Page, Section, Whole};
use crate::model::Filter;
use crate::names;
use crate::parts::bits::{NAME, NONE, STEP_CSS, Spot, control, css, empty, game_colour, ghost, glyph, icon_button, info, measured, text_width, toggle};
use crate::parts::item::{frame_of, name_tip, picture, price_note};
use crate::parts::label::{SIZE, label, text_px};
use crate::parts::look_box::{LookBox, look_box, opener};
use crate::parts::popup::{Entry, item, menu};
use crate::parts::ruler::{RulerOpts, ruler};
use crate::parts::section::{bar, card, count, header, name};
use crate::parts::slider::bias;
use crate::parts::state_chip::{MODES, state_chip};
use crate::parts::on;
use crate::pile::{self, Rect};
use gpui::{AnyElement, AnyView, App, Context, Entity, SharedString, Window, div, pattern_slash, prelude::*, px, relative};
use std::collections::HashSet;
use std::sync::Arc;
use woke_loot::Str;
use woke_loot::cats::{Cat, Kind, Mode};
use woke_loot::currency::STEP_NAMES;
use woke_loot::js;
use woke_loot::look::{cat_colour, faint, full};
use woke_loot::rows::Row;
use woke_loot::style::Patch;
use crate::look::*;
use woke_ui::widgets::tip;

const INFO: &str = "In maps (area level 68+), currency show by poe.ninja price, in place of NeverSink's tiers.\n- A stack counts at its whole price. Big stacks of cheap items count less.\n- Under the **line** it hides. Above it, each step starts at the price you set.\n- A step's dot on the ruler hides it everywhere. A section can set its own.\n- Each section's chip sets **Hide**, **By price** or **Always**, and a **Price bias**.\n- [[Click]] an item to set its step, price or look by hand.\n- No solid price: a guess, marked **est.** None at all: **no price**.\n\nOnly this profile. Your own rules, build rules and presets still win.";
/// Sections a popover's step is shown in too.
const SAMPLES: [Cat; 5] = [Cat::Orbs, Cat::Essences, Cat::Oils, Cat::Fossils, Cat::Catalysts];
const SAMPLES2: [Cat; 4] = [Cat::Orbs2, Cat::Essences2, Cat::Omens2, Cat::Catalysts2];
const SIDE: f32 = 352.;
/// The page gives way with the drops preview, down to what its ruler needs.
const PAGE: (f32, f32) = (960., 576.);

pub fn view(p: &PageCx, kind: Kind, _: &mut Window, cx: &mut App) -> AnyView {
    if names::sections(kind, p.filter.read(cx).poe2()).is_none() { return soon(names::page_name(kind), cx) }
    let p = p.clone();
    cx.new(|cx| Priced::new(p, kind, cx)).into()
}
/// One section's rows alone, for the Always on page.
pub fn section(p: &PageCx, cat: Cat, _: &mut Window, cx: &mut App) -> AnyView {
    let p = p.clone();
    cx.new(|cx| { let mut out = Priced::new(p, cat.kind(), cx); out.alone = Some(cat); out.open.insert((cat, "")); out }).into()
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Panel { Look, Steps }
type FactsKey = ((u64, usize), SharedString, Only);
struct Pile { key: ((u64, usize), u32, i32, bool), drops: Vec<Fallen>, hidden: usize, height: f32 }
struct Fallen { name: Str, words: SharedString, fit: f32, look: Patch, step: u8, hidden: bool, at: Rect }

pub struct Priced {
    p: PageCx,
    kind: Kind,
    key: Option<FactsKey>,
    facts: Arc<Page>,
    rows: Arc<Vec<Row>>,
    only: Only,
    open: HashSet<(Cat, &'static str)>,
    panel: Option<(Cat, Panel)>,
    picked: Option<Str>,
    seed: u32,
    ghosts: bool,
    pile: Option<Pile>,
    alone: Option<Cat>,
}

impl Priced {
    fn new(p: PageCx, kind: Kind, cx: &mut Context<Self>) -> Priced {
        cx.observe(&p.filter, |this, _, cx| this.read(cx)).detach();
        cx.observe(&p.nav, |this, _, cx| { this.read(cx); this.sought(cx) }).detach();
        let mut out = Priced { p, kind, key: None, facts: Arc::default(), rows: Arc::default(), only: Only::All, open: HashSet::new(), panel: None, picked: None, seed: 1, ghosts: true, pile: None, alone: None };
        out.read(cx);
        out.sought(cx);
        out
    }
    /// Works the page out again when the filter, the search or the chip changed.
    fn read(&mut self, cx: &mut Context<Self>) {
        cx.notify();
        let f = self.p.filter.read(cx);
        let key = (f.stamp(), self.p.nav.read(cx).query.clone(), self.only);
        if self.key.as_ref() == Some(&key) { return }
        let (Some(b), Some(eff), Some(s)) = (&f.built, f.eff(), names::sections(self.kind, f.poe2())) else { return };
        // Only this page's rows, so a finished build can go once all pages let go of it.
        if self.key.as_ref().is_none_or(|k| k.0.1 != key.0.1) { self.rows = Arc::new(b.rows.iter().filter(|r| r.cat.kind() == self.kind).cloned().collect()) }
        self.facts = Arc::new(facts::page(&eff, &self.rows, s, &key.1, self.only));
        self.key = Some(key);
    }
    /// Opens an item's row, with its card.
    fn go_to(&mut self, name: &Str, cx: &mut Context<Self>) {
        self.only = Only::All;
        self.p.nav.update(cx, |n, cx| n.search("".into(), cx));
        self.read(cx);
        if let Some(r) = self.facts.rows.iter().find(|r| r.name == *name) {
            self.open.insert((r.cat, ""));
            self.open.insert((r.cat, names::group_of(name, r.cat)));
            self.picked = Some(name.clone());
        }
        cx.notify();
    }
    /// The item a link to this page names.
    fn sought(&mut self, cx: &mut Context<Self>) {
        let here = crate::nav::Loot::Priced(self.kind);
        if self.alone.is_some() || self.key.is_none() || self.p.nav.read(cx).loot != here { return }
        if let Some(name) = self.p.nav.update(cx, |n, _| n.seek.take()) { self.go_to(&name, cx) }
    }
    fn set_only(&mut self, only: Only, cx: &mut Context<Self>) { self.only = only; self.read(cx) }
    /// A search or a chip opens every section.
    fn filtered(&self) -> bool { self.only != Only::All || self.key.as_ref().is_some_and(|k| !k.1.trim().is_empty()) }
    fn is_open(&self, at: (Cat, &'static str)) -> bool { self.filtered() || self.open.contains(&at) || (at.1.is_empty() && self.panel.is_some_and(|p| p.0 == at.0)) }
    fn fold(&mut self, at: (Cat, &'static str), cx: &mut Context<Self>) {
        if self.is_open(at) {
            self.open.remove(&at);
            if at.1.is_empty() && self.panel.is_some_and(|p| p.0 == at.0) { self.panel = None }
        } else { self.open.insert(at); }
        cx.notify();
    }
    fn show_panel(&mut self, cat: Cat, which: Panel, cx: &mut Context<Self>) {
        // Its section stays open once the panel shuts.
        self.open.insert((cat, ""));
        self.panel = if self.panel == Some((cat, which)) { None } else { Some((cat, which)) };
        cx.notify();
    }
    fn others(&self, poe2: bool, but: Cat) -> Vec<Cat> { (if poe2 { &SAMPLES2[..] } else { &SAMPLES[..] }).iter().copied().filter(|c| *c != but).collect() }
    fn edit(&self, cx: &mut Context<Self>, f: impl FnOnce(&mut woke_loot::currency::Currency)) { self.p.filter.update(cx, |x, cx| x.edit_currency(cx, f)) }

    // ---- over the list ----

    fn top(&self, cats: &[Cat], cx: &mut Context<Self>) -> AnyElement {
        let f = self.p.filter.read(cx);
        let c = f.currency();
        let (is_on, waits, game) = (c.on, f.market.prices.is_none(), f.game);
        let state = if !is_on { "Off: NeverSink decides" } else if waits { "Waiting for prices: NeverSink decides meanwhile" } else { "" };
        let changed = edit::page_changed(c, game, cats);
        let size = f.built.as_ref().map(|b| format!("{} rules", js::num(b.doc.blocks().count() as f64))).unwrap_or_default();
        let filter = self.p.filter.clone();
        let cats = cats.to_vec();
        div().flex().flex_wrap().items_center().gap(px(8.))
            .child(toggle("prices-decide", is_on, "Prices decide", on(move |v, _, cx: &mut App| filter.update(cx, |f, cx| f.edit_currency(cx, |c| c.on = v))))
                .tooltip(tip(format!("Prices decide endgame currency. {}", if state.is_empty() { size.as_str() } else { state }))))
            .child(info("info", INFO)).when(!state.is_empty(), |d| d.child(div().num(XS).text_color(FAINT).child(state))).child(div().flex_1())
            .when(changed, |d| d.child(icon_button("defaults", '\u{f0e2}', "Defaults: min price, step prices and section price bias back to the start. Your item edits stay")
                .on_click(cx.listener(move |this, _, _, cx| { let cats = cats.clone(); this.edit(cx, move |c| edit::reset_page(c, game, &cats)) }))))
            .into_any_element()
    }
    fn page_card(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let f = self.p.filter.read(cx);
        let (c, poe2) = (f.currency(), f.poe2());
        let title = names::page_name(self.kind);
        let scope = Scope::Page(self.kind);
        let (off, prices) = (c.off_by.contains_key(scope.key()), c.rulers.contains_key(scope.key()));
        let custom = off || prices;
        let says = if custom { format!("{title}: custom steps, instead of All loot's{}", if prices { ". Strictness still moves its prices" } else { "" }) } else { format!("{title}: same as All loot. Drag a handle or click a dot to give {} custom steps", title.to_lowercase()) };
        let cat = if poe2 { SAMPLES2[0] } else { SAMPLES[0] };
        let opts = RulerOpts { scope, cat, name: Some(title.into()), samples: Default::default(), built_in: "All loot's".into(), others: self.others(poe2, cat) };
        let r = ruler("page-steps", &self.p.filter, &self.p.popups, opts, window, cx);
        div().flex().flex_none().items_center().gap(px(10.)).px(px(8.)).pt(px(4.)).pb(px(2.)).border_1().border_color(LINE).rounded(px(2.)).bg(PANEL_2)
            .child(div().flex().flex_col().flex_none().gap(px(2.))
                .child(div().id("page-name").flex().items_center().gap(px(4.)).num(MD).bold().child(title).when(custom, |d| d.child(div().size(px(6.)).rounded_full().bg(ACCENT))).tooltip(tip(says)))
                .child(div().flex().gap(px(2.))
                    .when(off, |d| d.child(icon_button("off-back", '\u{f0e2}', format!("{title} steps back to All loot's")).on_click(cx.listener(move |this, _, _, cx| this.edit(cx, |c| edit::set_off(c, scope.key(), None))))))
                    .when(prices, |d| d.child(icon_button("prices-back", '\u{f1de}', format!("{title} back to All loot's step prices")).on_click(cx.listener(move |this, _, _, cx| this.edit(cx, |c| edit::set_ruler(c, scope.key(), None))))))))
            .child(r).into_any_element()
    }
    fn chips(&self, cx: &mut Context<Self>) -> AnyElement {
        let all = self.facts.rows.len();
        let chip = |id: &'static str, only: Only, sign: char, n: usize, title: &'static str, cx: &mut Context<Self>| {
            let lit = self.only == only;
            div().id(id).flex().items_center().gap(px(5.)).h(px(20.)).px(px(8.)).rounded(px(10.)).border_1().num(XS).cursor_pointer().border_color(if lit { ACCENT } else { LINE }).text_color(if lit { GOLD_HI } else { DIM })
                .when(lit, |d| d.bg(ACCENT_SOFT)).hover(|s| s.text_color(FG)).child(icon(sign, XS)).child(n.to_string()).tooltip(tip(title)).on_click(cx.listener(move |this, _, _, cx| this.set_only(only, cx)))
        };
        div().flex().flex_none().items_center().gap(px(8.))
            .child(chip("all", Only::All, '\u{f03a}', all, "All items", cx)).child(chip("shown", Only::Shown, '\u{f06e}', self.facts.shown, "Can show", cx))
            .child(chip("hidden", Only::Hidden, '\u{f070}', all - self.facts.shown, "Always hidden: never shows in maps", cx)).child(chip("edited", Only::Edited, '\u{f304}', self.facts.edited, "Edited, custom price bias included", cx))
            .into_any_element()
    }
    fn heads(&self) -> AnyElement {
        let h = |id: &'static str, sign: char, title: &'static str| div().id(id).child(icon(sign, XS)).tooltip(tip(title));
        div().flex().flex_none().items_center().gap(px(10.)).px(px(9.)).max_w(px(960.)).num(XS).text_color(FAINT)
            .child(div().flex_none().w(px(10.))).child(div().flex_none().w(px(18.))).child(div().w(px(NAME_W)).min_w(px(112.)).flex_shrink(1.))
            .child(div().flex_none().w(px(LADDER)).child(h("looks", '\u{f53f}', "Looks: the section's label on each step")))
            .child(div().flex_none().w(px(67.)).flex().justify_end().child(h("shows", '\u{f06e}', "Shows: how many of its items can show")))
            .child(div().flex_1().min_w(px(64.)).child(h("by-step", '\u{f5fd}', "By step: its items on each step")))
            .child(div().flex_none().w(px(MODE_W)).child(h("when", '\u{f017}', "When they show: by price, always or hidden"))).into_any_element()
    }

    // ---- sections ----

    fn section(&self, s: &Section, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let cat = s.cat;
        let is_open = self.is_open((cat, ""));
        let f = self.p.filter.read(cx);
        let c = f.currency();
        let (mode, look_set, custom) = (c.mode(cat), c.cats.contains_key(cat.as_str()), edit::is_custom(c, Scope::Section(cat)));
        let group: SharedString = format!("sec-{}", cat.as_str()).into();
        let this = cx.entity();
        let tool = |which: Panel, sign: char, set: bool, title: String| {
            let lit = self.panel == Some((cat, which));
            let this = this.clone();
            icon_button(if which == Panel::Look { "look" } else { "steps" }, sign, title).when(set || lit, |d| d.text_color(ACCENT)).when(lit, |d| d.bg(PANEL_2)).when(!set && !lit, |d| d.opacity(0.)).group_hover(group.clone(), |s| s.opacity(1.))
                .on_click(move |_, _, cx| { cx.stop_propagation(); this.update(cx, |p, cx| p.show_panel(cat, which, cx)) })
        };
        let ladder = div().id("ladder").flex().flex_none().gap(px(2.)).w(px(LADDER)).children((1..=5u8).map(|k| mini(k, cat, f))).tooltip({
            let (page, rows, filter, s) = (self.facts.clone(), self.rows.clone(), self.p.filter.clone(), s.clone());
            move |_, cx| cx.new(|_| Ladder { page: page.clone(), rows: rows.clone(), filter: filter.clone(), s: s.clone() }).into()
        });
        let set = { let filter = self.p.filter.clone(); on(move |m: Mode, _, cx: &mut App| filter.update(cx, |f, cx| f.edit_currency(cx, |c| edit::set_mode(c, cat, m)))) };
        let head = header(format!("head-{}", cat.as_str()), is_open, { let this = this.clone(); on(move |(), _, cx| this.update(cx, |p, cx| p.fold((cat, ""), cx))) }).group(group.clone())
            .child(picture(f, s.art, 18.))
            .child(div().flex().flex_none().items_center().w(px(NAME_W)).min_w(px(112.)).flex_shrink(1.).child(name(s.name, s.edited).flex_1().min_w_0()).child(div().flex_none().w(px(2.)))
                .child(tool(Panel::Look, '\u{f53f}', look_set, format!("Look: {}'s colour, map icon and beam{}", s.name, if look_set { " (custom)" } else { "" })))
                .child(tool(Panel::Steps, '\u{f1de}', custom, if custom { format!("Customize (custom: {})", self.custom_words(c, cat)) } else { "Customize".into() })))
            .child(ladder).child(count(s.shown, s.all)).child(bar(&s.steps))
            .child(div().flex().flex_none().w(px(MODE_W)).child(state_chip(format!("mode-{}", cat.as_str()), s.name, Some(mode), &MODES, mode != cat.mode(), &self.p.popups, set)));
        let body = is_open.then(|| {
            let panel = self.panel.filter(|p| p.0 == cat).map(|p| match p.1 { Panel::Look => self.look_panel(s, window, cx), Panel::Steps => self.steps_panel(s, window, cx) });
            div().px(px(8.)).pb(px(6.)).flex().flex_col().children(panel).child(self.row_head(cx)).children(s.groups.iter().map(|g| self.group(s, g, window, cx)).collect::<Vec<_>>())
        });
        card().child(head).children(body).into_any_element()
    }
    fn custom_words(&self, c: &woke_loot::currency::Currency, cat: Cat) -> String {
        let mut out = vec![];
        if c.off_by.contains_key(cat.as_str()) { out.push("steps".to_string()) }
        if c.rulers.contains_key(cat.as_str()) { out.push("step prices".into()) }
        let b = edit::bias(c, cat);
        if b != 100. { out.push(format!("price bias {}%", js::num(b))) }
        out.join(", ")
    }
    fn look_panel(&self, s: &Section, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let cat = s.cat;
        let f = self.p.filter.read(cx);
        let c = f.currency();
        let sample = s.sample.map(|i| &self.rows[self.facts.rows[i].at]);
        let text: SharedString = sample.map_or(s.art.into(), |r| r.name.to_string().into());
        let look = |c: &woke_loot::currency::Currency| full(2, cat, c, sample.and_then(|r| r.conds.as_deref()), sample.map(|r| &*r.name), false);
        let (now, own) = (look(c), c.cats.get(cat.as_str()).cloned());
        let mut plain = c.clone();
        plain.cats.shift_remove(cat.as_str());
        let base = look(&plain);
        let of = cat_colour(cat, c);
        let lab = |t: &'static str| div().num(XS).text_color(c_(0xa89a7a)).child(t);
        let drop = |id: &'static str, words: String, ink: gpui::Rgba| control(id).relative().cursor_pointer().child(div().text_color(ink).child(words)).child(icon('\u{f0d7}', XS).opacity(0.6));
        let filter = self.p.filter.clone();
        let pick = |shape: Option<&'static str>, color: Option<&'static str>| { let f = filter.clone(); on(move |(), _: &mut Window, cx: &mut App| f.update(cx, |f, cx| f.edit_currency(cx, |c| edit::set_icon(c, cat, shape, color)))) };
        let (a, b) = (Spot::default(), Spot::default());
        let shapes = { let shape = of.shape.clone(); let acts: Vec<_> = crate::parts::bits::SHAPES.iter().map(|x| (x, pick(Some(x.0), None))).collect(); opener(&a, &self.p.popups, format!("shape-{}", cat.as_str()), move |pop| menu(pop, acts.iter().map(|(x, act)| Entry::from(item(format!("{} {}", x.1, x.0), act.clone()).checked(*shape == *x.0))).collect())) };
        let inks = { let color = of.color.clone(); let acts: Vec<_> = crate::parts::bits::COLOURS.iter().map(|x| (x, pick(None, Some(x.0)))).collect(); opener(&b, &self.p.popups, format!("ink-{}", cat.as_str()), move |pop| menu(pop, acts.iter().map(|(x, act)| Entry::from(item(x.0, act.clone()).ink(x.1).checked(*color == *x.0))).collect())) };
        let set = { let f = filter.clone(); on(move |p: Option<Patch>, _: &mut Window, cx: &mut App| f.update(cx, |f, cx| f.edit_currency(cx, |c| edit::patch_look(c, cat, p.as_ref())))) };
        let row = div().flex().flex_wrap().items_center().gap(px(8.)).child(lab("Look")).child(label(text.clone(), &now, 0.75, false))
            .child(lab("Icon")).child(drop("shape", format!("{} {}", glyph(&of.shape), of.shape), FG).child(a.mark()).tooltip(tip(format!("{} map icon shape", s.name))).on_click(shapes))
            .child(drop("ink", format!("● {}", of.color), game_colour(&of.color)).child(b.mark()).tooltip(tip(format!("{} map icon and beam colour", s.name))).on_click(inks));
        let bx = LookBox { id: format!("look-{}", cat.as_str()).into(), text, base, own, after: Some(now), scope: format!("every item in {}", s.name).into(), back_to: "its own colours".into() };
        panel_box().child(row).child(look_box(bx, &self.p.popups, set, window, cx)).into_any_element()
    }
    fn steps_panel(&self, s: &Section, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let cat = s.cat;
        let f = self.p.filter.read(cx);
        let (c, poe2) = (f.currency(), f.poe2());
        let page = self.kind.as_str();
        let base = if c.rulers.contains_key(page) || c.off_by.contains_key(page) { names::page_name(self.kind) } else { "All loot" };
        let ruled = c.rulers.contains_key(cat.as_str()) || c.rulers.contains_key(page);
        let hidden = c.mode(cat) == Mode::Off;
        let custom = edit::is_custom(c, Scope::Section(cat));
        let b = edit::bias(c, cat);
        let state = if hidden { "Hidden".to_string() } else if c.rulers.contains_key(cat.as_str()) { "Custom step prices".into() } else if c.rulers.contains_key(page) { format!("{} step prices", names::page_name(self.kind)) } else if custom { "Custom".into() } else { String::new() };
        let opts = RulerOpts { scope: Scope::Section(cat), cat, name: Some(s.name.into()), samples: std::array::from_fn(|k| s.picks[k].map(|i| self.facts.rows[i].name.to_string().into())), built_in: format!("{base}'s").into(), others: self.others(poe2, cat) };
        let r = ruler(format!("steps-{}", cat.as_str()), &self.p.filter, &self.p.popups, opts, window, cx);
        let set = { let f = self.p.filter.clone(); on(move |n: f64, _: &mut Window, cx: &mut App| f.update(cx, |f, cx| f.ruler_do(Scope::Section(cat), Do::Bias(n), cx))) };
        let name = s.name;
        panel_box().child(div().flex().child(r)).child(div().flex().items_center().gap(px(8.))
            .child(div().id("bias").num(XS).text_color(c_(0xa89a7a)).child("Price bias").tooltip(tip("Every item in this section counts at this share of its price. An item's own bias is on its Alt + F card")))
            .child(div().flex().w(px(260.)).child(bias("section-bias", &format!("{name} price bias"), b, ruled || hidden, set, window, cx)))
            .child(div().num(XS).text_color(FAINT).child(state))
            .when(custom, |d| d.child(icon_button("reset", '\u{f0e2}', format!("{name}: steps, step prices and price bias back to {base}'s")).on_click(cx.listener(move |this, _, _, cx| this.edit(cx, |c| edit::reset_section(c, cat)))))))
            .into_any_element()
    }

    // ---- rows ----

    fn row_head(&self, cx: &App) -> AnyElement {
        let coin = picture(self.p.filter.read(cx), "Chaos Orb", 14.);
        line().h(px(20.)).num(XS).text_color(FAINT).child(div().flex_none().w(px(20.)))
            .child(div().flex_1().min_w(px(128.)).max_w(px(240.)).flex().child(div().id("eye").child(icon('\u{f06e}', XS)).tooltip(tip("Click a row's spot here: the price decides, hidden, or always shown (pinned)"))))
            .child(div().id("price").flex().flex_none().justify_end().w(px(PRICE)).child(coin).tooltip(tip("Price for one, poe.ninja"))).child(div().flex_none().w(px(TAG)))
            .child(div().id("steps").flex().flex_1().items_center().gap(px(4.)).child(icon('\u{f5fd}', XS)).child("1 → full").tooltip(tip("Its step by pile size, from 1 to a full stack. Hover a piece for its sizes")))
            .into_any_element()
    }
    fn group(&self, s: &Section, g: &Group, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let at = (s.cat, g.name);
        let is_open = g.name.is_empty() || self.is_open(at);
        let head = (!g.name.is_empty()).then(|| {
            let (names, f) = (g.names.clone(), self.p.filter.clone());
            let set = on(move |m: Mode, _: &mut Window, cx: &mut App| f.update(cx, |f, cx| f.edit_currency(cx, |c| edit::set_items_mode(&mut c.items, &names, m))));
            let now = match g.whole { Whole::One(m) => Some(m), Whole::Mixed => None };
            div().flex().items_center().gap(px(8.)).px(px(2.)).py(px(3.)).mt(px(2.)).border_b_1().border_color(LINE)
                .child(div().id(g.name).flex().items_center().gap(px(8.)).cursor_pointer().on_click(cx.listener(move |this, _, _, cx| this.fold(at, cx)))
                    .child(div().w(px(10.)).text_color(DIM).child(icon(if is_open { '\u{f078}' } else { '\u{f054}' }, px(9.)))).child(div().min_w(px(88.)).num(SM).text_color(c_(0xd8c89c)).child(g.name))
                    .child(div().num(XS).text_color(DIM).child(format!("{} of {} show", g.shown, g.all))).child(div().flex().w(px(128.)).child(bar(&g.steps))))
                .child(div().flex_1()).child(div().num(XS).text_color(DIM).child("Whole tier"))
                .child(state_chip(format!("whole-{}", g.name), format!("Every {} item", g.name), now, &MODES, now != Some(Mode::Auto), &self.p.popups, set))
        });
        let rows: Vec<AnyElement> = if is_open { g.rows.iter().flat_map(|i| {
            let cut = g.cuts.get(i).map(|c| self.cut(*c, s.cat, cx));
            let row = self.row(*i, window, cx);
            let r = &self.facts.rows[*i];
            let under = (self.picked.as_ref() == Some(&r.name)).then(|| item_card::card(&self.p, &self.rows[r.at], window, cx));
            cut.into_iter().chain([row]).chain(under)
        }).collect() } else { vec![] };
        div().flex().flex_col().children(head).children(rows).into_any_element()
    }
    fn cut(&self, cut: Cut, cat: Cat, cx: &App) -> AnyElement {
        let f = self.p.filter.read(cx);
        let look = full(cut.step, cat, f.currency(), None, None, false);
        let price = cut.price.map(|p| f.rates().ruler_text(p)).unwrap_or_default();
        div().id(("cut", cut.step as usize)).flex().items_center().gap(px(6.)).py(px(2.)).num(XS).child(chip_of(&look).px(px(6.)).child(STEP_NAMES[cut.step as usize]))
            .child(div().text_color(GOLD_HI).child(price.clone())).child(div().flex_1().h(px(1.)).bg(LINE))
            .tooltip(tip(format!("Above: one shows as at least {}. Below: one is under {price}", STEP_NAMES[cut.step as usize]))).into_any_element()
    }
    fn row(&self, i: usize, _: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let r = &self.facts.rows[i];
        let it = &self.rows[r.at];
        let f = self.p.filter.read(cx);
        let Some(eff) = f.eff() else { return div().into_any_element() };
        let rates = f.rates();
        let gold = it.kind == "gold";
        let (sign, ink) = match r.state { State::Hidden => ('\u{f070}', DOWN), State::Always => ('\u{f08d}', UP), State::Price => ('\u{f06e}', if r.shows { DIM } else { FAINT }) };
        let (name, pinnable) = (r.name.clone(), r.pinnable);
        let state = div().id("state").flex().flex_none().items_center().justify_center().w(px(18.)).h(px(18.)).mr(px(4.)).rounded(px(2.)).text_color(ink)
            .when(r.locked, |d| d.opacity(0.4)).when(!r.locked, |d| d.cursor_pointer().hover(|s| s.bg(PANEL_2).text_color(GOLD_HI)))
            .child(icon(sign, XS)).tooltip(tip(facts::state_tip(r))).when(!r.locked, |d| d.on_click(cx.listener({
                let name = name.clone();
                move |this, _, _, cx| { cx.stop_propagation(); let name = name.clone(); this.edit(cx, move |c| { let e = edit::cycle(c.items.get(&name), pinnable); edit::set_item(&mut c.items, &name, Some(e)) }) }
            })));
        let price = if gold { "by size".to_string() } else if r.fixed || it.none { "–".into() } else { rates.text(it.chaos, Some(&it.name)) };
        let tag = facts::price_tag(it, r.fixed, &rates).unwrap_or_default();
        let picked = self.picked.as_ref() == Some(&r.name);
        let steps = match &r.segs {
            Some(segs) => {
                let pin = r.pinnable && !r.pinned;
                let bar = div().flex().flex_none().w(px(144.)).h(px(13.)).bg(c_(0x2a261e)).rounded(px(1.)).overflow_hidden().children(segs.iter().enumerate().map(|(k, (s, w))| {
                    let hid = s.step == 0 || s.off;
                    let can = pin && s.step == 0;
                    let words = format!("{}{}", facts::seg_text(s, r.under, &r.why), if can { format!(". Click to always show {} (at least Small)", r.name) } else { String::new() });
                    let d = div().id(k).relative().h_full().w(relative((*w / 100.) as f32)).flex().items_center().justify_center().overflow_hidden().tooltip(tip(words));
                    if hid {
                        d.child(div().absolute().size_full().bg(pattern_slash(c_(0x3a352b), 3., 4.))).when(can, |d| d.cursor_pointer().on_click(cx.listener({
                            let name = name.clone();
                            move |this, _, _, cx| { cx.stop_propagation(); let name = name.clone(); this.edit(cx, move |c| { let e = edit::pin(c.items.get(&name)); edit::set_item(&mut c.items, &name, Some(e)) }) }
                        })))
                    } else {
                        let look = full(s.step, r.cat, f.currency(), None, None, false);
                        d.bg(look.background.as_ref().map_or(STEP_CSS[s.step as usize], css)).border_1().border_color(look.border.as_ref().and_then(|b| b.as_ref()).map_or(NONE, css))
                            .num(px(8.)).bold().text_color(look.text.as_ref().map_or(FG, css)).when(*w > 7., |d| d.child(&STEP_NAMES[s.step as usize][..1]))
                    }
                }));
                let note = if !r.note.is_empty() { r.note.clone() } else if it.full >= 2. { format!("1–{}", crate::price::grouped(it.full.floor())) } else { String::new() };
                div().flex().flex_1().min_w_0().items_center().gap(px(6.)).child(bar).child(div().min_w_0().truncate().num(XS).text_color(DIM).child(note))
            }
            None => div().flex().flex_1().min_w_0().flex_wrap().gap(px(3.)).children(r.pills.iter().map(|p| div().px(px(5.)).rounded(px(2.)).num(XS).bg(STEP_CSS[p.step as usize]).text_color(if p.step >= 3 { c_(0x140f08) } else { c_(0xefe4cc) }).child(p.text.clone()))),
        };
        line().id(SharedString::from(format!("row-{}", r.name))).group("row").cursor_pointer().rounded(px(2.)).hover(|s| s.bg(PANEL_2)).when(picked, |d| d.bg(PANEL_2))
            .child(picture(f, &it.name, 20.))
            .child(div().flex().flex_1().min_w(px(128.)).max_w(px(240.)).items_center().child(state)
                .child(div().id("name").min_w_0().truncate().when(r.never, |d| d.opacity(0.5)).text_color(NAME).child(r.name.to_string()).tooltip(name_tip(&self.p.filter, r.name.to_string(), frame_of(it), price_note(f, it))))
                .children(r.bias.clone().map(|b| div().flex_none().pl(px(5.)).num(XS).text_color(ACCENT).child(b))))
            .child(div().id("price").flex().flex_none().justify_end().w(px(PRICE)).num(SM).whitespace_nowrap().when(r.never, |d| d.opacity(0.5)).when(it.own, |d| d.text_color(GOLD_HI)).child(price).tooltip(tip(facts::price_tip(it, r.fixed, &eff, &rates))))
            .child(div().flex_none().w(px(TAG)).num(XS).text_color(FAINT).whitespace_nowrap().overflow_hidden().child(tag))
            .child(steps)
            .child(div().flex_none().w(px(14.)).text_color(if r.edited { ACCENT } else { FAINT }).when(!r.edited, |d| d.opacity(0.)).group_hover("row", |s| s.opacity(1.)).child(icon('\u{f304}', XS)))
            .on_click(cx.listener(move |this, _, _, cx| { this.picked = if this.picked.as_ref() == Some(&name) { None } else { Some(name.clone()) }; cx.notify() }))
            .into_any_element()
    }

    // ---- the drops preview ----

    fn drop_pile(&mut self, width: f32, window: &Window, cx: &App) {
        let f = self.p.filter.read(cx);
        let key = (f.stamp(), self.seed, width as i32, self.ghosts);
        if self.pile.as_ref().is_some_and(|p| p.key == key) { return }
        let Some(eff) = f.eff() else { return };
        let c = f.currency();
        let at: Vec<usize> = (0..self.rows.len()).collect();
        let fallen: Vec<(Str, String, Patch, u8, bool)> = pile::drops(&self.rows, &at, &eff, self.seed).into_iter().map(|d| {
            let r = &self.rows[d.at];
            let st = eff.stacks(r);
            let raw = (1..=5u8).rev().find(|k| st[*k as usize - 1].is_some_and(|from| d.stack >= from)).unwrap_or(0);
            let off = raw > 0 && eff.off_steps(r).contains(&raw);
            let step = if off { 0 } else { raw };
            let dim = step == 0 && !off && eff.faint() && !eff.forced_hidden(r);
            let look = if dim { full(0, r.cat, c, None, None, false).under(&faint(cat_colour(r.cat, c).rgb)) } else {
                let l = full(step, r.cat, c, r.conds.as_deref(), Some(&r.name), false);
                match c.items.get(&r.name).and_then(|e| e.look.as_ref()).filter(|_| step > 0) { Some(own) => l.under(own), None => l }
            };
            let words = if d.stack > 1. { format!("{}{} {}", js::num(d.stack), if r.kind == "gold" { "" } else { "x" }, r.name) } else { r.name.to_string() };
            (r.name.clone(), words, look, step, step == 0 && !dim)
        }).collect();
        let hidden = fallen.iter().filter(|x| x.4).count();
        let fallen: Vec<_> = fallen.into_iter().filter(|x| self.ghosts || !x.4).collect();
        let size = |x: &(Str, String, Patch, u8, bool), fit: f32| { let h = text_px(x.2.font_size.unwrap_or(SIZE), fit); ((text_width(&x.1, LABEL, h, window) + 18.).ceil(), (h * 1.35 + 4.).ceil()) };
        // A label wider than the ground shrinks just enough, never cut.
        let fits: Vec<f32> = fallen.iter().map(|x| pile::fit(size(x, 1.).0, width)).collect();
        let sizes: Vec<(f32, f32)> = fallen.iter().zip(&fits).map(|(x, k)| size(x, *k)).collect();
        let (rects, height) = pile::lay(&sizes, width, 200., self.seed, 36.);
        let drops = fallen.into_iter().zip(fits).zip(rects).map(|(((name, words, look, step, hidden), fit), at)| Fallen { name, words: words.into(), fit, look, step, hidden, at }).collect();
        self.pile = Some(Pile { key, drops, hidden, height });
    }
    fn side(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let side = div().flex().h_full().border_l_1().border_color(LINE).bg(PANEL);
        if !self.p.filter.read(cx).is_open("ground") {
            return side.flex_none().child(div().id("strip").flex().flex_col().items_center().gap(px(2.)).w(px(24.)).py(px(10.)).label(MD).text_color(ACCENT).cursor_pointer().hover(|s| s.bg(PANEL_2))
                .child(icon('\u{f053}', XS)).children("Drops preview".chars().map(|c| div().line_height(px(12.)).child(c.to_string())))
                .tooltip(tip("Open the drops preview: how this page's loot drops as it is now")).on_click(cx.listener(|this, _, _, cx| this.p.filter.update(cx, |f, cx| f.fold("ground", cx))))).into_any_element();
        }
        let (width, sizer) = measured("ground", SIDE - 18., window, cx);
        self.drop_pile(width, window, cx);
        let nav = self.p.nav.clone();
        let hidden = self.pile.as_ref().map_or(0, |p| p.hidden);
        let ghosts = self.ghosts;
        let all = self.pile.as_ref().map_or(0, |p| p.drops.len()) + if ghosts { 0 } else { hidden };
        let chip = |id: &'static str, sign: char, n: usize| div().id(id).flex().flex_none().items_center().gap(px(4.)).h(px(18.)).px(px(6.)).rounded(px(9.)).border_1().num(XS).border_color(LINE).text_color(DIM).child(icon(sign, XS)).child(n.to_string());
        let head = div().flex().flex_wrap().items_center().gap(px(4.)).pb(px(6.))
            .child(icon_button("fold", '\u{f054}', "Fold the drops preview to a strip").on_click(cx.listener(|this, _, _, cx| this.p.filter.update(cx, |f, cx| f.fold("ground", cx)))))
            .child(div().label(MD).text_color(ACCENT).whitespace_nowrap().child("Drops preview"))
            .child(icon_button("legend", '\u{f518}', "Legend: every class from Small to Tink, with its map icon").on_click(move |_, _, cx| nav.update(cx, |n, cx| n.go(crate::nav::Tab::Legend, None, cx))))
            .child(icon_button("dice", '\u{f522}', "Drop a new pile").on_click(cx.listener(|this, _, _, cx| { this.seed += 1; cx.notify() })))
            .child(chip("falls", '\u{f06e}', all - hidden).tooltip(tip(format!("{} of {all} drops show", all - hidden))))
            .child(chip("ghosts", '\u{f070}', hidden).cursor_pointer().when(ghosts, |d| d.border_color(ACCENT).text_color(GOLD_HI).bg(ACCENT_SOFT))
                .tooltip(tip(format!("Show filtered: also show the {hidden} drops the filter hides, struck through. Click a label to open its item"))).on_click(cx.listener(|this, _, _, cx| { this.ghosts = !this.ghosts; cx.notify() })));
        let ground = self.pile.as_ref().map(|p| {
            div().relative().w_full().h(px(p.height)).overflow_hidden().rounded(px(2.)).border_1().border_color(LINE).bg(vertical(c_(0x24221d), c_(0x191814))).child(sizer)
                .children(p.drops.iter().filter(|d| d.step > 0).filter_map(|d| {
                    let ink = game_colour(&d.look.effect.clone().flatten()?.color);
                    Some(div().absolute().top_0().left(px(d.at.x + d.at.w / 2. - 1.)).w(px(3.)).h(px(d.at.y + 2.)).opacity(0.85).bg(vertical(gpui::Rgba { a: 0., ..ink }, ink)))
                }))
                .children(p.drops.iter().enumerate().map(|(i, d)| {
                    let (q, r) = (d.name.clone(), d.at);
                    let frame = self.rows.iter().find(|x| x.name == d.name).map_or("currency", frame_of);
                    div().id(i).absolute().left(px(r.x)).top(px(r.y)).w(px(r.w)).h(px(r.h)).cursor_pointer()
                        .hover(|s| s.border_1().border_color(ACCENT)).child(label(d.words.clone(), &d.look, d.fit, d.hidden)).tooltip(name_tip(&self.p.filter, d.name.to_string(), frame, None))
                        .on_click(cx.listener(move |this, _, _, cx| this.go_to(&q, cx)))
                }))
        });
        side.flex_basis(px(SIDE)).flex_shrink(1.).min_w(px(224.)).child(div().id("side").flex().flex_col().size_full().overflow_y_scroll().px(px(8.)).pt(px(6.)).pb(px(10.)).child(head).children(ground)).into_any_element()
    }
}

const NAME_W: f32 = 224.;
const LADDER: f32 = 90.;
const MODE_W: f32 = 168.;
const PRICE: f32 = 64.;
const TAG: f32 = 42.;
fn c_(hex: u32) -> gpui::Rgba { c(hex) }
fn line() -> gpui::Div { div().flex().flex_none().items_center().gap(px(8.)).px(px(2.)).py(px(1.)).min_h(px(23.)).num(SM) }
fn panel_box() -> gpui::Div { div().flex().flex_col().gap(px(6.)).mt(px(2.)).mb(px(4.)).px(px(8.)).py(px(6.)).border_1().border_color(LINE).rounded(px(2.)).bg(PANEL_2) }
fn chip_of(look: &Patch) -> gpui::Div {
    div().flex_none().border_1().text_color(look.text.as_ref().map_or(FG, css)).bg(look.background.as_ref().map_or(c(0), css)).border_color(look.border.as_ref().and_then(|b| b.as_ref()).map_or(NONE, css))
}
/// A step's look as one letter.
fn mini(step: u8, cat: Cat, f: &Filter) -> gpui::Div {
    chip_of(&full(step, cat, f.currency(), None, None, false)).w(px(16.)).h(px(13.)).flex().items_center().justify_center().num(px(8.)).bold().child(&STEP_NAMES[step as usize][..1])
}

/// The section's label on each step, over its five letters.
struct Ladder { page: Arc<Page>, rows: Arc<Vec<Row>>, filter: Entity<Filter>, s: Section }
impl Render for Ladder {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let f = self.filter.read(cx);
        woke_ui::widgets::tip_frame().max_w(px(420.)).flex().flex_col().gap(px(4.)).child(div().text_color(GOLD).semibold().child(format!("{}: an item on each step", self.s.name)))
            .children((1..=5u8).rev().map(|k| {
                let pick = self.s.picks[k as usize].map(|i| &self.rows[self.page.rows[i].at]);
                let sample = match pick {
                    Some(r) => chip_of(&full(k, self.s.cat, f.currency(), r.conds.as_deref(), Some(&r.name), false)).px(px(6.)).max_w(px(256.)).truncate().semibold().child(r.name.to_string()),
                    None => chip_of(&full(k, self.s.cat, f.currency(), None, None, false)).px(px(6.)).opacity(0.45).italic().child("none on this step"),
                };
                div().flex().items_center().gap(px(8.)).text_color(DIM).child(div().w(px(52.)).child(STEP_NAMES[k as usize])).child(sample).child(div().flex_1()).child(facts::count_of(self.s.steps[k as usize], "item"))
            }))
    }
}

impl Render for Priced {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if let Some(cat) = self.alone {
            let facts = self.facts.clone();
            return div().p(px(6.)).children(facts.sections.iter().filter(|s| s.cat == cat).map(|s| self.section(s, window, cx)).collect::<Vec<_>>());
        }
        let (page, f) = (self.facts.clone(), self.p.filter.read(cx));
        let (built, poe2, waits) = (f.built.is_some(), f.poe2(), f.market.prices.is_none());
        let cats: Vec<Cat> = names::sections(self.kind, poe2).unwrap_or(&[]).iter().map(|s| s.cat).collect();
        let side = self.side(window, cx);
        let list: Vec<AnyElement> = page.sections.iter().map(|s| self.section(s, window, cx)).collect();
        let none = (page.rows.is_empty() || list.is_empty()).then(|| empty(if !built { "Building your filter…" } else if waits { "Waiting for prices from poe.ninja." } else if page.rows.is_empty() { "No currency found in this filter." } else { "Nothing here fits." }));
        let clear = self.filtered().then(|| {
            let nav = self.p.nav.clone();
            ghost("clear").child(icon('\u{f00d}', XS)).child("Show all").on_click(cx.listener(move |this, _, _, cx| { nav.update(cx, |n, cx| n.search("".into(), cx)); this.set_only(Only::All, cx) }))
        });
        div().flex().size_full().min_h_0().child(
            div().id("page").flex().flex_col().flex_basis(px(PAGE.0)).flex_grow(1.).flex_shrink(1.).min_w(px(PAGE.1)).h_full().overflow_y_scroll().gap(px(8.)).px(px(10.)).pt(px(6.)).pb(px(10.))
                .child(self.top(&cats, cx)).child(self.page_card(window, cx)).child(div().flex().items_center().child(self.chips(cx)).child(div().flex_1()).children(clear)).child(self.heads()).children(list).children(none))
            .child(side)
    }
}
