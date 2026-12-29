//! The search box over the pages and what it finds (ItemSearchField.vue).
use woke_ui::beside::Beside as _;
use woke_ui::places::Placed as _;
use crate::find::{self, Found, Place};
use crate::drops::Drop;
use crate::ground::text_colour;
use crate::look::*;
use crate::model::Filter;
use crate::nav::{Loot, Nav, Tab};
use crate::pages::PageCx;
use crate::parts::bits::NONE;
use woke_ui::widgets::tip;
use crate::parts::item::{name_tip, picture};
use crate::parts::label::label;
use crate::parts::search::search;
use gpui::{Context, Entity, KeyDownEvent, SharedString, Subscription, Window, deferred, div, prelude::*, px};
use std::collections::HashMap;
use std::sync::Arc;
use woke_loot::Str;
use woke_loot::doc::Block;
use woke_loot::matcher::Facts;
use woke_loot::names::rule_label;
use woke_loot::style::{Colour, Patch};
use woke_ui::text_input::{Field, FieldEvent, Paste};

/// More than fit in the list's height.
const FEW: usize = 20;
const RARITIES: [&str; 3] = ["Normal", "Magic", "Rare"];
struct Hit { facts: Facts, name: Str, art: Str, frame: &'static str, gear: bool, words: SharedString, look: Patch, hidden: bool, line: SharedString, title: String, place: Option<Place>, rule: Option<SharedString> }
type Key = ((u64, usize), String, usize, u64);

pub struct Finder {
    p: PageCx,
    field: Entity<Field>,
    open: bool,
    at: usize,
    rarity: usize,
    /// Every hit is drawn: you went down the list. Else the first of them.
    all: bool,
    /// The last item pasted, while the box still shows its title.
    pasted: Option<(String, Found, Facts)>,
    list: Arc<Vec<Found>>,
    classes: ((u64, usize), HashMap<Str, Str>),
    /// The filter being read ahead for the first letters.
    ahead: (u64, usize),
    found: Option<(Key, Vec<Hit>)>,
    _subs: Vec<Subscription>,
}
impl Finder {
    pub fn new(p: &PageCx, field: &Entity<Field>, window: &mut Window, cx: &mut Context<Self>) -> Finder {
        let subs = vec![
            cx.observe(&p.filter, |this, _, cx| { if this.open { this.read_ahead(cx) } cx.notify() }),
            cx.observe(field, |_, _, cx| cx.notify()),
            cx.subscribe_in(field, window, |this, _, e: &FieldEvent, _, cx| {
                match e {
                    FieldEvent::Changed => (this.open, this.at, this.all) = (true, 0, false),
                    FieldEvent::Focus => this.open = true,
                    FieldEvent::Blur => this.open = false,
                    FieldEvent::Submit => this.pick(this.at, cx),
                    FieldEvent::Step(_) | FieldEvent::Rest => {}
                }
                if this.open { this.read_ahead(cx) }
                cx.notify();
            }),
        ];
        Finder { p: p.clone(), field: field.clone(), open: false, at: 0, rarity: 2, all: false, pasted: None, list: Arc::default(), classes: Default::default(), ahead: (0, 0), found: None, _subs: subs }
    }
    fn typed(&self, cx: &gpui::App) -> String { self.field.read(cx).text().to_string() }
    fn showing(&self, cx: &gpui::App) -> bool { self.open && self.typed(cx).trim().chars().count() >= 2 && self.p.filter.read(cx).built.is_some() }

    /// Lets go of what it read; the next search reads it again.
    pub fn rest(&mut self) { (self.list, self.classes, self.ahead, self.found) = (Arc::default(), Default::default(), (0, 0), None) }
    /// What a search needs of the filter and the game's items, read on another thread while
    /// you reach for the first letters. One typed sooner reads it itself.
    fn read_ahead(&mut self, cx: &mut Context<Self>) {
        let f = self.p.filter.read(cx);
        let (Some(job), at) = (f.job(), f.stamp()) else { return };
        if at == self.ahead || at == self.classes.0 { return }
        self.ahead = at;
        let list = Some(self.list.clone()).filter(|l| !l.is_empty());
        let read = cx.background_spawn(async move { drop(job.built.matcher()); (list.unwrap_or_else(|| Arc::new(find::catalog(job.ctx().tables))), find::classes(&job.built.doc)) });
        cx.spawn(async move |this, cx| {
            let (list, classes) = read.await;
            let _ = this.update(cx, |this, _| if this.ahead == at && this.classes.0 != at { (this.list, this.classes) = (list, (at, classes)) });
        }).detach();
    }
    /// What is found, worked out again only for other words or another filter.
    fn look(&mut self, cx: &gpui::App) {
        let q = self.typed(cx);
        let f = self.p.filter.read(cx);
        let (Some(t), Some(b)) = (f.tables(), f.built.clone()) else { return };
        let area = f.area_level();
        let key = (f.stamp(), q.clone(), self.rarity, area.to_bits());
        if self.found.as_ref().is_some_and(|x| x.0 == key) { return }
        if self.list.is_empty() { self.list = Arc::new(find::catalog(t)) }
        if self.classes.0 != key.0 { self.classes = (key.0, find::classes(&b.doc)) }
        let rarity = RARITIES[self.rarity];
        let copy = self.pasted.as_ref().filter(|p| p.0 == q);
        let m = b.matcher();
        let hit = |i: &Found, facts: &Facts, pasted: bool| {
            let got = m.find(facts);
            let acts: Vec<_> = got.actions().into_iter().cloned().collect();
            let mut look = woke_loot::style::read(&acts);
            if look.text.is_none() { look.text = Some(Colour::new(text_colour(facts), 255.)) }
            let rule = got.rule.map_or("no rule, the game default".to_string(), |r| rule_label(b.game, &r.kind, &r.tier));
            let hidden = if got.hidden() { "Hidden · " } else { "" };
            let unique = i.sort == find::Sort::Unique;
            let who = if pasted { format!("Pasted {}{} · ", facts.rarity.as_deref().unwrap_or("item"), facts.item_level.map(|n| format!(" · item level {}", woke_loot::js::num(n))).unwrap_or_default()) }
                else if unique { format!("{} · ", i.name) } else if i.gear { format!("{rarity} · ") } else { String::new() };
            let place = got.rule.filter(|b| !b.kind.is_empty()).and_then(|r: &Block| { let (kind, tier) = find::origin(r, &f.cfg.edits); find::place(kind, tier, &r.conditions, Some(facts), &b.rows, b.game) });
            Hit {
                facts: facts.clone(), name: i.name.clone(), art: if unique { i.name.clone() } else { i.base.clone() }, gear: i.gear, words: facts.base_type.as_ref().unwrap_or(&i.name).to_string().into(), look, hidden: got.hidden(), line: format!("{who}{hidden}{rule}").into(),
                frame: match i.sort { find::Sort::Unique => "unique", find::Sort::Gem => "gem", find::Sort::Currency => "currency", _ => "normal" },
                title: if pasted { format!("{}, as you copied it", i.name) } else { format!("{}, as it drops in an area of level {}", i.name, woke_loot::js::num(area)) }, place, rule: got.rule.filter(|b| !b.kind.is_empty()).map(|_| rule.into()),
            }
        };
        let mut hits: Vec<Hit> = copy.iter().map(|(_, i, facts)| hit(i, facts, true)).collect();
        hits.extend(find::search(&self.list, &q).into_iter().filter(|i| copy.is_none_or(|c| c.1 != **i)).map(|i| hit(i, &find::facts(i, t, rarity, &self.classes.1, area), false)));
        self.found = Some((key, hits));
    }
    fn pick(&mut self, i: usize, cx: &mut Context<Self>) {
        if !self.showing(cx) { return }
        self.look(cx);
        let Some(h) = self.found.as_ref().and_then(|f| f.1.get(i)) else { return };
        self.open = false;
        if self.p.nav.read(cx).tab == Tab::Preview {
            // It lies on the ground there, and the box is ready for the next one.
            let drop = Drop { label: h.words.to_string(), facts: h.facts.clone() };
            return self.p.nav.update(cx, |n, cx| { n.search("".into(), cx); n.drop_item(drop, cx) });
        }
        let (place, rule) = (h.place.clone(), h.rule.clone());
        match (place, rule) {
            (Some(p), _) => self.p.nav.update(cx, |n, cx| go(n, p, cx)),
            (None, Some(rule)) => self.p.filter.update(cx, |_, cx| cx.emit(crate::model::FilterEvent::Toast(format!("{rule} has no page of its own").into()))),
            _ => {}
        }
        cx.notify();
    }
    fn key(&mut self, e: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        if !self.showing(cx) { return }
        let n = self.found.as_ref().map_or(0, |f| f.1.len());
        match e.keystroke.key.as_str() {
            "down" if n > 0 => self.at = (self.at + 1) % n,
            "up" if n > 0 => self.at = (self.at + n - 1) % n,
            "escape" => self.open = false,
            _ => return,
        }
        self.all = true;
        cx.stop_propagation();
        cx.notify();
    }
    /// A copied item keeps its lines here; the box would run them together.
    fn paste(&mut self, cx: &mut Context<Self>) {
        let Some(text) = cx.read_from_clipboard().and_then(|c| c.text()) else { return };
        let got = {
            let f = self.p.filter.read(cx);
            let Some(t) = f.tables() else { return };
            if self.list.is_empty() { self.list = Arc::new(find::catalog(t)) }
            // Its own lines and mods, as the Alt + F card reads them; the box needs its title and base.
            find::copied(&text, &self.list, t, &self.classes.1, f.area_level()).map(|(title, base, plain)| {
                let parsed = f.data.as_deref().and_then(|d| woke_core::parse(d, &text).ok());
                let own = f.ctx().map(|c| crate::item_facts::item_facts(&c, &text, parsed.as_ref())).filter(|x| x.base_type.is_some());
                (title, base, own.map_or(plain, |x| Facts { area_level: x.area_level.or(Some(f.area_level())), ..x }))
            })
        };
        let Some(got) = got else { return };
        cx.stop_propagation();
        let title = got.0.clone();
        (self.pasted, self.found) = (Some(got), None);
        self.field.update(cx, |f, cx| { f.set(title, cx); cx.emit(FieldEvent::Changed) });
    }
}
/// Goes to a rule's page; the search is done.
pub fn go(n: &mut Nav, to: Place, cx: &mut Context<Nav>) {
    match to {
        Place::Search(k, name) => { n.go(Tab::Loot, Some(Loot::Priced(k)), cx); return n.search(name.to_string().into(), cx) }
        Place::Tab(t) => if n.tab != t { n.go(t, None, cx) },
        Place::Loot(l, at) => { n.focus = at; if (n.tab, n.loot) == (Tab::Loot, l) { cx.notify() } else { n.go(Tab::Loot, Some(l), cx) } }
    }
    n.search("".into(), cx);
}

impl Render for Finder {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let showing = self.showing(cx);
        if showing { self.look(cx) }
        let hits = self.found.as_ref().map_or(&[][..], |f| &f.1).iter().take(if !showing { 0 } else if self.all { 99 } else { FEW });
        let filter: &Entity<Filter> = &self.p.filter;
        let typed = self.typed(cx).trim().to_string();
        let any = hits.len() > 0;
        let gear = hits.clone().any(|h| h.gear);
        let chips = gear.then(|| div().flex().flex_none().items_center().gap(px(4.)).px(px(6.)).py(px(4.)).border_b_1().border_color(LINE).child(div().body(XS).text_color(FAINT).child("Gear as")).children(RARITIES.iter().enumerate().map(|(i, r)| {
            let lit = i == self.rarity;
            div().placed(*r).px(px(7.)).py(px(1.)).border_1().rounded(px(9.)).body(XS).cursor_pointer().map(|d| if lit { d.border_color(ACCENT).bg(ACCENT_SOFT).text_color(GOLD_HI) } else { d.border_color(LINE).text_color(DIM).hover(|s| s.text_color(FG)) }).child(*r)
                .on_click(cx.listener(move |this, _, _, cx| { this.rarity = i; cx.notify() }))
        })));
        let lines: Vec<_> = hits.enumerate().map(|(i, h)| {
            div().placed(i).children(woke_ui::places::word(|| format!("found {}: {}", h.name, h.line))).flex().flex_none().items_center().gap(px(6.)).px(px(6.)).py(px(3.)).cursor_pointer().bg(if i == self.at { ACCENT_SOFT } else { NONE })
                .child(picture(filter.read(cx), &h.art, 18.))
                .child(div().flex().flex_col().flex_1().min_w_0().gap(px(1.)).items_start().child(div().max_w_full().overflow_hidden().child(label(h.words.clone(), &h.look, 1., h.hidden))).child(div().w_full().truncate().body(XS).text_color(DIM).child(h.line.clone())))
                .tooltip(name_tip(filter, h.name.to_string(), h.frame, Some(h.title.clone())))
                .on_mouse_move(cx.listener(move |this, _, _, cx| if this.at != i { this.at = i; cx.notify() })).on_click(cx.listener(move |this, _, _, cx| this.pick(i, cx)))
        }).collect();
        let list = showing.then(|| deferred(div().placed("found").shuts_with_its_box(&self.field).occlude().absolute().top(px(26.)).left_0().w(px(416.)).max_h(px(480.)).overflow_y_scroll().on_scroll(cx.listener(|this, _, _, cx| if !this.all { this.all = true; cx.notify() })).flex().flex_col().border_1().border_color(LINE_STRONG).rounded(px(2.)).bg(woke_ui::theme::POPUP)
            .shadow(vec![shadow(0., 6., 18., 0., ca(0, 0.5), false)]).on_mouse_down(gpui::MouseButton::Left, |_, w, _| w.prevent_default()).children(chips).children(lines)
            .when(!any, |d| d.child(div().px(px(6.)).py(px(4.)).body(XS).text_color(FAINT).child(format!("No item matches \"{typed}\". A rare's name is random: search its base, or copy it in game (Ctrl + C) and paste it here."))))).with_priority(5));
        div().placed("find").relative().flex_none().when_some(self.p.filter.read(cx).hotkey("sampleHotkey").filter(|_| !showing), |d, k| d.tooltip(tip(format!("In game, hover an item and press {k} to find its rule: inventory, stash or ground labels. Hold Alt for items your filter hides."))))
            .capture_action(cx.listener(|this, _: &Paste, _, cx| this.paste(cx))).on_key_down(cx.listener(Self::key)).child(search(&self.field, 304., window, cx)).children(list)
    }
}
