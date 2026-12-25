//! Watcher's Eye's window (PoE 1): the auras you run, every mod the jewel rolls for them, and one bar
//! that prices a jewel with the ones you pick. What is picked lives in the settings (`crate::eye`).
use super::U;
use super::bits::{Ask, Box as Tick, MOD, bar_of, boxed_number, clear_button, grow, primary, rule_chip, save_mark, tick};
use super::saved::{SavedBox, Sets, saved_button};
use crate::eye::{self, AURAS, Mod, NAME, View};
use crate::feature::{Do, EYE, Got, Jewels, Outside, Shown, Window as Which};
use crate::source::{Build, short};
use gpui::{AnyElement, App, Context, Entity, EventEmitter, FocusHandle, Focusable, KeyDownEvent, Render, ScrollHandle, SharedString, Window, div, prelude::*, px};
use serde_json::{Value, json};
use std::rc::Rc;
use std::sync::Arc;
use woke_builds::feature::{Builds, Shown as BuildsShown};
use woke_feature::Handle;
use woke_panel::mod_tip;
use woke_panel::save_box::{Saving, Searches};
use woke_ui::look::{tall, wide};
use woke_ui::parts::bits::{Spot, ghost, icon_button, info};
use woke_ui::parts::choose::segmented_some;
use woke_ui::parts::item::{Named, art, check, tipped};
use woke_ui::parts::look::*;
use woke_ui::parts::on;
use woke_ui::parts::popup::Popups;
use woke_ui::parts::reach::ByKey as _;
use woke_ui::parts::scrollbar::scrollbar;
use woke_ui::parts::states::{Tone, banner, chip_button, skeleton};
use woke_ui::places::{Placed as _, word};
use woke_ui::text_input::{Field, FieldEvent, well};
use woke_ui::widgets::{button, tip};
use woke_window::{At, Body, Head, Say, Spec, Tall};

const ABOUT: &str = "Pick the auras you run, then the mods you want on your Watcher's Eye.\n- Auras in your **PoB build** start ticked, marked with a gold dot. Click a chip to drop it.\n- **+ Aura**: type to pick another; your build's come first.\n- **Saved** keeps the auras and picks under a name, and loads them back.\n- A mod matches **any roll**. Tick it and type a number to ask for at least that roll.\n- **Price check** runs one trade search for a jewel with all your picks.\n- With fewer than all picks needed, **Search on trade** finds jewels with some of them, on the trade site.";
/// The button that adds an aura, and the box in its place.
const ADD: f32 = 104.;
const ADDS: &str = "auras";

#[derive(Default)]
struct Asked { /** What the search asked for: "aura:Grace", "mod:" and its id. */ want: Option<String>, /** Brought into sight once it's listed. */ to: Option<&'static str>, marked: Option<String> }
pub struct EyeWindow {
    feature: Handle<Jewels>,
    builds: Option<Handle<Builds>>,
    out: Arc<dyn Outside>,
    at: At,
    focus: FocusHandle,
    saving: Option<Entity<Saving>>,
    scroll: ScrollHandle,
    asked: Asked,
    add: Entity<Field>,
    adding: bool,
    spot: Spot,
    lit: usize,
    listed: ScrollHandle,
    saved: SavedBox,
    /// The set last saved or loaded.
    now: Option<String>,
}
impl EventEmitter<Say> for EyeWindow {}
impl Focusable for EyeWindow { fn focus_handle(&self, _: &App) -> FocusHandle { self.focus.clone() } }

/// The auras of the build in use, and what is said about it: its name, and what is behind that.
fn runs(s: &Shown, b: Option<&BuildsShown>) -> (Vec<&'static str>, Option<String>, String) {
    let build = Build::of(&Value::Null, s, b);
    let on = |all: &[woke_pob::parse::Group]| { let gems: Vec<_> = all.iter().filter(|g| g.enabled).flat_map(|g| &g.gems).filter(|g| g.enabled && !g.support).filter_map(|g| eye::aura_of(&g.name)).collect(); AURAS.into_iter().filter(|a| gems.contains(a)).collect::<Vec<_>>() };
    let (rel, auras) = match &build {
        Build::None => return (vec![], None, "No PoB build in use: add the auras you run.".into()),
        Build::Reading(r) => return (vec![], None, format!("Reading {}…", file(r))),
        Build::Unread(r) => return (vec![], None, format!("Couldn't read {}. It may have moved.", file(r))),
        Build::InUse(o) => (&o.rel, o.loadout().skills.map(|s| on(&s.item.groups)).unwrap_or_default()),
        Build::Other(r, d) => (r, on(&d.skills)),
    };
    let note = match auras.len() { 0 => "runs no aura Watcher's Eye has mods for".into(), 1 => "1 aura".into(), n => format!("{n} auras") };
    (auras, Some(file(rel).into()), note)
}
fn file(rel: &str) -> &str { short(rel).rsplit(['/', '\\']).next().unwrap_or(rel) }

impl EyeWindow {
    pub fn new(at: At, feature: Handle<Jewels>, builds: Option<Handle<Builds>>, out: Arc<dyn Outside>, searches: Option<Searches>, w: &mut Window, cx: &mut Context<Self>) -> EyeWindow {
        woke_window::follow(&feature, cx);
        if let Some(b) = &builds { woke_window::follow(b, cx) }
        let body = cx.entity_id().as_u64();
        cx.on_release(move |this, _| this.feature.act(Do::Rest(Which::Eye, body))).detach();
        let saving = searches.and_then(|s| Saving::new(s, cx));
        if let Some(s) = &saving { cx.observe(s, |_, _, cx| cx.notify()).detach() }
        let add = super::field("Aura", w, cx);
        cx.subscribe(&add, |this: &mut EyeWindow, _, e: &FieldEvent, cx| match e {
            FieldEvent::Changed => { this.lit = 0; this.listed.set_offset(Default::default()); this.list_auras(cx) }
            FieldEvent::Submit => if this.at.popups.read(cx).is_open(ADDS) { let to = this.view().and_then(|(_, v)| v.left(this.add.read(cx).text()).get(this.lit).copied()); if let Some(a) = to { this.add_aura(a, cx) } },
            FieldEvent::Blur => this.stop_adding(cx),
            _ => {}
        }).detach();
        EyeWindow { feature, builds, out, focus: cx.focus_handle(), saving, scroll: ScrollHandle::new(), asked: Asked::default(), add, adding: false, spot: Spot::default(), lit: 0, listed: ScrollHandle::new(), saved: SavedBox::new(w, cx), now: None, at }
    }
    fn state(&self) -> Option<Arc<Shown>> { self.feature.state().filter(|s| !s.poe2 && !self.at.poe2) }
    fn view(&self) -> Option<(Arc<Shown>, View)> {
        let s = self.state()?;
        let b = self.builds.as_ref().and_then(|b| b.state());
        let v = View::of(&s.eye, &runs(&s, b.as_deref()).0, s.mods.get().map_or(&[], |m| m));
        Some((s, v))
    }
    fn change(&self, f: impl FnOnce(&mut Value) + Send + 'static, cx: &mut Context<Self>) { self.feature.act(Do::ChangeEye(Box::new(f))); cx.notify() }
    fn show_aura(&self, a: &'static str, on: bool, v: &View, cx: &mut Context<Self>) { let build = v.build.clone(); self.change(move |t| eye::show(t, a, on, &build), cx) }

    // ---- one more aura: typed or picked from the list, your build's first ----

    fn add_aura(&mut self, a: &'static str, cx: &mut Context<Self>) {
        if let Some((_, v)) = self.view() { self.show_aura(a, true, &v, cx) }
        self.add.update(cx, |f, cx| f.set("", cx));
        self.lit = 0;
        self.list_auras(cx)
    }
    fn stop_adding(&mut self, cx: &mut Context<Self>) {
        if !std::mem::take(&mut self.adding) { return }
        self.at.popups.update(cx, |p, cx| if p.is_open(ADDS) { p.close(cx) });
        self.add.update(cx, |f, cx| f.set("", cx));
        cx.notify()
    }
    fn list_auras(&mut self, cx: &mut Context<Self>) {
        let me = cx.weak_entity();
        self.at.popups.update(cx, |p, cx| p.show(ADDS, self.spot.under(), cx, move |_, cx| me.update(cx, |this, cx| this.auras(cx)).unwrap_or_else(|_| div().into_any_element())));
        cx.notify()
    }
    fn auras(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let Some((_, v)) = self.view() else { return div().into_any_element() };
        let left = v.left(self.add.read(cx).text());
        if left.is_empty() { return div().into_any_element() }
        self.lit = self.lit.min(left.len() - 1);
        let rows = left.into_iter().enumerate().map(|(i, a)| {
            // As the mouse goes down, before the box is left and the list goes.
            tipped(div().placed(SharedString::from(format!("add-{a}"))), Named::new(a)).relative().flex().flex_none().items_center().gap(px(6.)).px(px(8.)).py(px(3.)).cursor_pointer().when(i == self.lit, |d| d.bg(WELL))
                .on_mouse_move(cx.listener(move |this, _, _, cx| if this.lit != i { this.lit = i; cx.notify(); this.at.popups.update(cx, |_, cx| cx.notify()) }))
                .on_mouse_down(gpui::MouseButton::Left, cx.listener(move |this, _, w, cx| { w.prevent_default(); cx.stop_propagation(); this.add_aura(a, cx) }))
                .child(art(&Named::new(a), 16., '\u{f111}')).child(div().relative().flex_1().children(word(|| a)).child(a)).when(v.build.contains(&a), |d| d.child(dot()))
        }).collect::<Vec<_>>();
        div().placed("add-list").track_scroll(&self.listed).min_w(wide(224.)).max_h(tall(256.)).overflow_y_scroll().flex().flex_col().py(px(2.)).bg(PANEL_SOLID).border_1().border_color(FRAME).body(SM).text_color(FG).children(rows).into_any_element()
    }
    fn chips(&mut self, v: &View, w: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let chips: Vec<AnyElement> = v.auras.iter().map(|a| {
            let (a, whole) = (*a, v.clone());
            tipped(chip_button(SharedString::from(format!("aura-{a}")), true).relative(), Named::new(a)).child(art(&Named::new(a), 16., '\u{f111}')).child(div().relative().children(word(|| a)).child(a))
                .when(v.build.contains(&a), |d| d.child(dot())).child(icon('\u{f00d}', px(9.)).opacity(0.6)).on_click(cx.listener(move |this, _, _, cx| this.show_aura(a, false, &whole, cx))).into_any_element()
        }).collect();
        let add = div().relative().flex_none().w(wide(ADD)).child(self.spot.mark());
        let add = if self.adding {
            let focused = self.add.read(cx).is_focused(w);
            add.child(well(focused).placed("add-aura").h(tall(22.)).px(px(6.)).flex().items_center().child(div().flex_1().min_w_0().child(self.add.clone())).capture_key_down(cx.listener(|this, e: &KeyDownEvent, w, cx| {
                match e.keystroke.key.as_str() {
                    k @ ("down" | "up") => {
                        let n = this.view().map_or(0, |(_, v)| v.left(this.add.read(cx).text()).len());
                        if n > 0 && this.at.popups.read(cx).is_open(ADDS) { this.lit = (this.lit + if k == "down" { 1 } else { n - 1 }) % n; this.listed.scroll_to_item(this.lit) }
                        this.list_auras(cx)
                    }
                    "escape" => { this.stop_adding(cx); w.focus(&this.focus, cx) }
                    _ => return,
                }
                cx.stop_propagation()
            })))
        } else {
            add.child(ghost("add-open").w_full().justify_center().child(icon('\u{2b}', XS)).child("Aura").tooltip(tip("Add an aura")).on_click(cx.listener(|this, _, w, cx| {
                (this.adding, this.lit) = (true, 0);
                let to = this.add.focus_handle(cx);
                w.focus(&to, cx);
                this.list_auras(cx)
            })))
        };
        div().flex().flex_none().flex_wrap().items_center().gap(px(4.)).children(chips).child(add).into_any_element()
    }

    /// What the search asked for: that aura shown, that mod picked.
    fn asked(&mut self, s: &Shown, v: &View, cx: &mut Context<Self>) {
        let Some(mods) = s.mods.get() else { if s.mods.failed().is_some() { self.asked.want = None } return };
        let Some(want) = self.asked.want.take() else { return };
        let aura = if let Some(id) = want.strip_prefix("mod:") {
            let Some((i, m)) = mods.iter().enumerate().find(|(_, m)| m.id == id) else { return };
            if !v.picks.iter().any(|p| p.0 == i) { let id = m.id.clone(); self.change(move |t| if !t["picks"].as_array().into_iter().flatten().any(|p| p["id"] == *id) { eye::pick(t, &id, true) }, cx) }
            self.asked.marked = Some(m.id.clone());
            Some(m.aura)
        } else { want.strip_prefix("aura:").and_then(eye::aura_of) };
        let Some(a) = aura else { return };
        if !v.auras.contains(&a) { self.show_aura(a, true, v, cx) }
        self.asked.to = Some(a)
    }
    fn row(&self, m: &Mod, picked: Option<Option<f64>>, w: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let id = |what: &str| SharedString::from(format!("{what}-{}", m.id));
        let (text, range) = m.parts();
        let on_it = picked.is_some();
        let key = m.id.clone();
        let cell = match picked.filter(|_| m.tunable) {
            Some(min) => {
                let (lo, hi) = m.ranges[0];
                let (f, key, whole) = (self.feature.clone(), m.id.clone(), m.clone());
                boxed_number(id("least"), min, lo.to_string(), 58., on(move |v: Option<f64>, _: &mut Window, _: &mut App| { let (key, v) = (key.clone(), whole.least(v)); f.act(Do::ChangeEye(Box::new(move |t| eye::set_least(t, &key, v)))) }), w, cx)
                    .tooltip(tip(format!("At least this roll ({lo} to {hi}). Empty: any roll."))).on_click(|_, _, cx| cx.stop_propagation()).into_any_element()
            }
            None => div().relative().flex().flex_none().justify_end().w(wide(58.)).num(SM).text_color(DIM).whitespace_nowrap().children(word(|| range.clone())).child(range.clone()).into_any_element(),
        };
        div().placed(id("mod")).relative().flex().flex_none().items_center().gap(px(8.)).min_h(tall(24.)).px(px(4.)).py(px(1.)).border_b_1().border_color(LINE_SOFT).body(SM).cursor_pointer().reach().hover(|s| s.bg(WELL)).when(on_it, |d| d.bg(WELL))
            .when(self.asked.marked.as_ref() == Some(&m.id), |d| d.child(div().absolute().left_0().top_0().bottom_0().w(px(2.)).bg(GOLD_HI)))
            .on_click(cx.listener(move |this, _, _, cx| { let key = key.clone(); this.change(move |t| eye::pick(t, &key, !on_it), cx) }))
            .child(tick(if on_it { Tick::On } else { Tick::Off }))
            .child(div().placed(id("line")).relative().flex_1().min_w_0().text_color(MOD).children(word(|| text.clone())).child(text.clone()).tooltip(mod_tip(format!("{NAME} · {}", m.aura), &m.line, eye::notes(m))))
            .child(cell).into_any_element()
    }
    fn foot(&self, u: &U, v: &View, mods: &Arc<Vec<Mod>>, cx: &mut Context<Self>) -> AnyElement {
        let (n, some) = (v.picks.len(), v.some());
        let picks = v.picked(mods);
        let query = eye::query(&picks, some);
        let ask: Ask = Rc::new(move || Ok((query.clone(), None)));
        let title = format!("{NAME}: {}", v.name(&u.s.eye));
        let mut left = vec![];
        if n >= 2 {
            left.push(segmented_some("need", v.need(), (1..=eye::MOST).map(|k| (k, k.to_string().into(), if k > n { format!("Pick {k} mods for this") } else { format!("A jewel with at least {k} of the picked mods") }.into(), k <= n)),
                { let f = self.feature.clone(); on(move |k: usize, _: &mut Window, _: &mut App| f.act(Do::ChangeEye(Box::new(move |t| t["atLeast"] = json!(k))))) }).into_any_element())
        }
        let shown: Vec<String> = picks.iter().map(|p| p.0.id.clone()).collect();
        let clear = { let f = self.feature.clone(); on(move |(), _: &mut Window, _: &mut App| { let shown = shown.clone(); f.act(Do::ChangeEye(Box::new(move |t| eye::clear(t, &shown)))) }) };
        let site = { let (u, ask) = (u.clone(), ask.clone()); icon_button("trade-site", '\u{f35d}', "Open on the trade site").text_color(GOLD).map(|d| if n > 0 { d.on_click(move |_, _, cx| u.search(&ask, cx)) } else { d.opacity(0.4) }) };
        let label = if some.is_some() { "Search on trade" } else { "Price check" };
        let says = match some { _ if n == 0 => "Pick mods to search".into(), None => "One trade search for a Watcher's Eye with all picked mods, in the price check".into(), Some(k) => format!("Opens the trade site: at least {k} of the {n} picks") };
        let main = primary("search").min_w(px(70.)).children(word(|| label)).child(label).when(some.is_some(), |d| d.child(icon('\u{f35d}', px(9.)))).tooltip(tip(says)).map(|d| {
            if n == 0 { return d.opacity(0.5) }
            let (text, u, ask) = (eye::text(&picks), u.clone(), ask.clone());
            d.on_click(move |e, w, cx| if some.is_some() { u.search(&ask, cx) } else { check(&text, None, e.position(), w, cx); })
        });
        bar_of(left).children((n > 0).then(|| rule_chip((0, format!("{} of {n}", v.need())), v.rule()))).child(grow()).child(clear_button(n > 0, clear)).children(save_mark(u, n > 0, &ask, Rc::new(move || title.clone()), cx)).child(site).child(main).into_any_element()
    }
}
fn dot() -> impl IntoElement { div().placed("build-dot").flex_none().text_color(GOLD_HI).child("•").tooltip(tip("In your PoB build")) }

impl Sets for EyeWindow {
    fn saved_box(&self) -> &SavedBox { &self.saved }
    fn popups(&self) -> Entity<Popups> { self.at.popups.clone() }
    fn sets(&self) -> (Vec<SharedString>, Option<SharedString>) {
        let Some((s, v)) = self.view() else { return Default::default() };
        // A change since then drops the name.
        let now = self.now.as_ref().filter(|n| s.mods.get().is_some_and(|m| v.is(&s.eye, n, m)));
        (eye::saved(&s.eye).into_iter().map(|n| n.to_string().into()).collect(), now.map(|n| n.clone().into()))
    }
    fn load_set(&mut self, name: String, cx: &mut Context<Self>) {
        let Some((_, v)) = self.view() else { return };
        self.now = Some(name.clone());
        self.change(move |t| eye::load(t, &name, &v.build), cx)
    }
    fn drop_set(&mut self, name: String, cx: &mut Context<Self>) { self.change(move |t| eye::unsave(t, &name), cx) }
    fn save_set(&mut self, name: String, cx: &mut Context<Self>) {
        let Some((s, v)) = self.view() else { return };
        let Got::Is(mods) = s.mods.clone() else { return };
        self.now = Some(name.clone());
        self.change(move |t| eye::save(t, &name, &v, &mods), cx)
    }
}

impl Body for EyeWindow {
    const KIND: &'static str = EYE;
    fn spec(_: bool) -> Spec { Spec { title: "Watcher's Eye finder", picture: None, width: 544., tall: Tall::Fits(0.8), least: (420., 240.) } }
    fn first(_: bool) -> Value { json!({ "wmTitle": "Watcher's Eye finder", "wmFlags": ["invisible-on-blur"], "auras": [], "offAuras": [], "picks": [], "atLeast": null, "saved": [] }) }
    fn head(&mut self, _: &mut Window, _: &mut Context<Self>) -> Head {
        let picture = self.at.data.now().and_then(|d| Some(SharedString::from(d.items_by_ref(woke_core::data::Namespace::Unique, NAME)?.first()?.icon.clone())));
        Head { hotkey: self.state().and_then(|s| s.eye["hotkey"].as_str().filter(|k| !k.is_empty()).map(String::from)), picture, ..Head::default() }
    }
    fn go(&mut self, to: &Value, _: &mut Window, cx: &mut Context<Self>) { if let Some(id) = to["saved"].as_str().filter(|i| !i.is_empty()) { self.asked = Asked { want: Some(id.into()), ..Asked::default() }; cx.notify() } }
    fn shown(&mut self, on: bool, cx: &mut Context<Self>) { if on { self.feature.act(Do::Opened(Which::Eye, cx.entity_id().as_u64())) } else { self.stop_adding(cx) } cx.notify() }
    fn back_out(&mut self, _: &mut Window, cx: &mut Context<Self>) -> bool { self.saving.as_ref().is_some_and(|s| s.update(cx, |s, cx| s.shut(cx))) }
}

impl Render for EyeWindow {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let root = div().flex().flex_col().flex_auto().min_h_0().body(SM).text_color(FG);
        let Some(s) = self.state() else { return root };
        let b = self.builds.as_ref().and_then(|b| b.state());
        let (build, name, note) = runs(&s, b.as_deref());
        if matches!(s.mods, Got::Not) { self.feature.act(Do::Mods(false)) }
        let none = Arc::default();
        let mods = s.mods.get().unwrap_or(&none).clone();
        let v = View::of(&s.eye, &build, &mods);
        self.asked(&s, &v, cx);
        let u = U { feature: self.feature.clone(), source: Arc::default(), s: s.clone(), b, popups: self.at.popups.clone(), says: super::says(cx), out: self.out.clone(), saving: self.saving.clone(), data: self.at.data.now() };

        let whole = name.as_ref().map_or(note.clone(), |n| format!("{n} · {note}"));
        let source = div().placed("source").relative().flex().min_w_0().children(word(|| whole.clone())).children(name.as_ref().map(|n| div().min_w_0().truncate().text_color(GOLD_HI).child(n.clone()))).child(div().flex_none().text_color(DIM).whitespace_nowrap().child(if name.is_some() { format!("\u{a0}· {note}") } else { note })).tooltip(tip(whole));
        let mut body = vec![div().flex().flex_none().items_center().gap(px(8.)).child(source).child(info("about", ABOUT)).child(grow()).child(saved_button(self, (!v.auras.is_empty()).then(|| v.name(&s.eye)), cx)).into_any_element(), self.chips(&v, w, cx)];
        match &s.mods {
            Got::Is(_) => {}
            Got::Failed(e) => { let f = self.feature.clone(); body.push(div().placed("load-failed").flex_none().child(banner(Tone::Error, e.clone(), vec![button("retry").child(icon('\u{f01e}', XS)).child("Try again").on_click(move |_, _, _| f.act(Do::Mods(true))).into_any_element()])).into_any_element()) }
            _ => body.push(skeleton("mods-load", 8).into_any_element()),
        }
        if !mods.is_empty() && v.auras.is_empty() { body.push(div().placed("empty").flex_none().text_color(DIM).child("Add an aura to see its mods.").into_any_element()) }
        for a in v.auras.iter().filter(|_| !mods.is_empty()) {
            if self.asked.to == Some(a) { self.asked.to = None; self.scroll.scroll_to_top_of_item(body.len()) }
            let own: Vec<(usize, &Mod)> = mods.iter().enumerate().filter(|(_, m)| m.aura == *a).collect();
            let head = div().flex().flex_none().items_center().gap(px(6.)).pb(px(2.)).border_b_1().border_color(LINE).text_color(DIM).child(art(&Named::new(*a), 16., '\u{f111}'))
                .child(tipped(div().placed(SharedString::from(format!("head-{a}"))), Named::new(*a)).relative().text_color(GOLD).children(word(|| *a)).child(*a)).child(div().num(XS).child(own.len().to_string()));
            let rows: Vec<AnyElement> = own.into_iter().map(|(i, m)| self.row(m, v.picks.iter().find(|p| p.0 == i).map(|p| p.1), w, cx)).collect();
            body.push(div().placed(SharedString::from(format!("group-{a}"))).flex().flex_col().flex_none().gap(px(1.)).child(head).children(rows).into_any_element())
        }
        let foot = self.foot(&u, &v, &mods, cx);
        root.child(div().relative().flex().flex_col().flex_auto().min_h_0().child(div().placed("eye").flex().flex_col().flex_auto().min_h_0().gap(px(10.)).p(px(8.)).overflow_y_scroll().track_scroll(&self.scroll).children(body)).child(scrollbar("eye-bar", &self.scroll, w, cx)))
            .child(div().flex_none().px(px(8.)).pb(px(6.)).child(foot))
            .children(self.saving.clone().and_then(|s| s.update(cx, |s, cx| s.layer(w, cx))))
    }
}
