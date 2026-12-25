//! The Jewel searcher's window: a tab for each jewel, one strip under them that says whose build it is, and
//! one bar at the foot. What is picked lives in the settings (`picks`); only what is typed and unfolded is here.
mod bits;
mod eye;
mod forbidden;
mod megalo;
mod pale;
mod rare;
mod ring;
mod saved;
mod timeless;

pub use eye::EyeWindow;

use crate::feature::{Do, Jewels, KIND, Outside, Shown, Tab};
use crate::picks::Change;
use crate::source::{From, Source, Strip, other_path};
use bits::grow;
use gpui::{AnyElement, App, ClickEvent, Context, Entity, EventEmitter, FocusHandle, Focusable, MouseButton, NavigationDirection, Render, ScrollHandle, SharedString, Window, div, prelude::*, px};
use serde_json::{Value, json};
use std::rc::Rc;
use std::sync::Arc;
use woke_builds::feature::{Builds, Shown as BuildsShown};
use woke_core::GameData;
use woke_core::data::Namespace;
use woke_feature::Handle;
use woke_panel::save_box::{Saved, Saving, Searches};
use woke_ui::look::tall;
use woke_ui::parts::bits::{Spot, ghost};
use woke_ui::parts::item::Named;
use woke_ui::parts::look::*;
use woke_ui::parts::popup::{Popups, item, menu, opener};
use woke_ui::parts::reach::ByKey as _;
use woke_ui::parts::scrollbar::scrollbar;
use woke_ui::parts::states::{Tone, banner, skeleton};
use woke_ui::parts::tabs::{tab, tabs};
use woke_ui::parts::{On, on};
use woke_ui::places::{Placed as _, word};
use woke_ui::text_input::{Field, FieldEvent};
use woke_ui::widgets::{button, tip};
use woke_window::{At, Body, Head, Say, Spec, Tall};

const ART: &str = "/images/art/o-eternal.png";

/// A box to type in that draws the window anew with each letter.
fn field<B: 'static>(says: &'static str, w: &mut Window, cx: &mut Context<B>) -> Entity<Field> {
    let f = cx.new(|cx| Field::new(says, w, cx));
    cx.subscribe(&f, |_, _, e: &FieldEvent, cx| if matches!(e, FieldEvent::Changed) { cx.notify() }).detach();
    cx.observe(&f, |_, _, cx| cx.notify()).detach();
    f
}

fn says<B: EventEmitter<Say>>(cx: &Context<B>) -> Rc<dyn Fn(SharedString, &mut App)> {
    let me = cx.weak_entity();
    Rc::new(move |text, cx| { let _ = me.update(cx, |_, cx| cx.emit(Say::Note(text, None))); })
}
/// What the pieces of a tab need while they're drawn, and to do something.
#[derive(Clone)]
struct U {
    feature: Handle<Jewels>,
    s: Arc<Shown>,
    b: Option<Arc<BuildsShown>>,
    source: Arc<Source>,
    popups: Entity<Popups>,
    /// A note at the window's foot.
    says: Rc<dyn Fn(SharedString, &mut App)>,
    out: Arc<dyn Outside>,
    saving: Option<Entity<Saving>>,
    data: Option<Arc<GameData>>,
}
impl U {
    fn does(&self, c: Option<Change>) { if let Some(c) = c { self.feature.act(Do::Change(c)) } }
    fn click(&self, what: impl Fn() -> Option<Change> + 'static) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static { let u = self.clone(); move |_, _, cx| { cx.stop_propagation(); u.does(what()) } }
    fn sets<T: Send + 'static>(&self, f: impl Fn(T, &mut Value) + Clone + Send + 'static) -> On<T> { let h = self.feature.clone(); on(move |v, _: &mut Window, _: &mut App| { let f = f.clone(); h.act(Do::Change(Box::new(move |t| f(v, t)))) }) }
}
/// The highest price, in the entry itself or under `part` of it.
fn set_max(u: &U, part: Option<&'static str>) -> On<Option<f64>> {
    u.sets(move |v: Option<f64>, t: &mut Value| { let v = v.map_or(Value::Null, crate::megalo::num); match part { Some(p) => t[p]["maxDiv"] = v, None => t["maxDiv"] = v } })
}
/// What stands for a list that isn't read yet.
fn load(u: &U, t: Tab, failed: Option<String>, rows: usize, builds: bool) -> AnyElement {
    let Some(text) = failed else { return skeleton(SharedString::from(format!("{}-load", t.id())), rows).into_any_element() };
    let (again, open) = (u.feature.clone(), u.feature.clone());
    let mut buttons = vec![];
    if builds { buttons.push(ghost("open-builds").child("Open PoB builds").on_click(move |_, _, _| open.act(Do::OpenBuilds)).into_any_element()) }
    buttons.push(button("retry").child(icon('\u{f01e}', XS)).child("Try again").on_click(move |_, _, _| again.act(Do::Again(t))).into_any_element());
    div().placed("load-failed").flex_none().child(banner(Tone::Error, text, buttons)).into_any_element()
}

/// What a tab draws. `extra`: at the end of the strip. `top`: over the body, `side`: left of it, and neither scrolls with it.
#[derive(Default)]
struct Part { /** Under the body, and not scrolled with it. */ under: Option<AnyElement>, /** What the strip says instead of the shared one, and what stands after it. */ strip: Option<(Strip, Vec<AnyElement>)>, top: Vec<AnyElement>, side: Option<AnyElement>, body: Vec<AnyElement>, foot: Option<AnyElement>, extra: Option<AnyElement> }

pub struct JewelWindow {
    feature: Handle<Jewels>,
    builds: Option<Handle<Builds>>,
    out: Arc<dyn Outside>,
    at: At,
    focus: FocusHandle,
    saving: Option<Entity<Saving>>,
    scrolls: [ScrollHandle; 5],
    from: Spot,
    megalo: megalo::Megalo,
    pale: pale::Pale,
    rare: rare::Rare,
    forbidden: forbidden::Forbidden,
    timeless: timeless::Timeless,
}
impl EventEmitter<Say> for JewelWindow {}
impl Focusable for JewelWindow { fn focus_handle(&self, _: &App) -> FocusHandle { self.focus.clone() } }

impl Tab {
    /// As tab-bar/goto-targets.ts has it.
    pub fn label(self) -> &'static str { ["Megalomaniac", "Forbidden Flame and Flesh", "Pale Sovereign", "Rare jewels", "Timeless"][self as usize] }
    fn wide(self) -> f32 { [592., 592., 592., 704., 800.][self as usize] }
    /// Whose picture is over the title, and whether the tab is about that one item.
    fn item(self, poe2: bool) -> (Namespace, &'static str, bool) {
        match self {
            Tab::Megalo => (Namespace::Unique, crate::megalo::NAME, true),
            Tab::Forbidden => (Namespace::Unique, crate::forbidden::Jewel::Flame.name(), true),
            Tab::Pale => (Namespace::Unique, crate::pale::NAME, true),
            Tab::Rare => (Namespace::Item, if poe2 { "Sapphire" } else { "Cobalt Jewel" }, false),
            Tab::Timeless => (Namespace::Unique, "Lethal Pride", false),
        }
    }
}
impl JewelWindow {
    /// `searches`: the Trade searches tool's settings, when it's on.
    pub fn new(at: At, feature: Handle<Jewels>, builds: Option<Handle<Builds>>, out: Arc<dyn Outside>, searches: Option<Searches>, w: &mut Window, cx: &mut Context<Self>) -> JewelWindow {
        woke_window::follow(&feature, cx);
        if let Some(b) = &builds { woke_window::follow(b, cx) }
        let body = cx.entity_id().as_u64();
        cx.on_release(move |this, _| this.feature.act(Do::Rest(crate::feature::Window::Jewels, body))).detach();
        let saving = searches.and_then(|s| Saving::new(s, cx));
        if let Some(s) = &saving { cx.observe(s, |_, _, cx| cx.notify()).detach(); cx.subscribe(s, |this, _, Saved(name), cx| this.saved(name, cx)).detach() }
        JewelWindow { feature, builds, out, focus: cx.focus_handle(), saving, scrolls: Default::default(), from: Spot::default(), megalo: megalo::Megalo::new(w, cx), pale: pale::Pale::new(w, cx), rare: rare::Rare::new(w, cx), forbidden: Default::default(), timeless: timeless::Timeless::new(w, cx), at }
    }
    fn state(&self) -> Option<Arc<Shown>> { self.feature.state().filter(|s| s.poe2 == self.at.poe2) }
    fn u(&self, s: &Arc<Shown>, cx: &Context<Self>) -> U {
        let b = self.builds.as_ref().and_then(|b| b.state());
        U { feature: self.feature.clone(), source: Arc::new(Source::of(s, b.as_deref())), s: s.clone(), b, popups: self.at.popups.clone(), says: says(cx), out: self.out.clone(), saving: self.saving.clone(), data: self.at.data.now() }
    }
    fn show(&mut self, t: Tab, cx: &mut Context<Self>) { self.feature.act(Do::Retry); self.feature.act(Do::Change(Box::new(move |v| v["tab"] = t.id().into()))); cx.notify() }

    /// The build the tabs are for, or what is wrong with it.
    fn strip(&self, u: &U, strip: &Strip, now: From, all: &'static [From], near: Vec<AnyElement>, extra: Option<AnyElement>) -> AnyElement {
        let one = all.len() < 2;
        let on_forbidden = all.contains(&From::Class);
        let feature = u.feature.clone();
        let picks = opener(&self.from, &u.popups, "source".into(), move |popups| menu(popups, all.iter().map(|f| {
            let (f, feature) = (*f, feature.clone());
            item(f.label(), on(move |(), _: &mut Window, _: &mut App| set_source(&feature, f, on_forbidden))).sign(f.sign()).checked(f == now).into()
        }).collect()));
        let from = div().placed("source").relative().flex().flex_none().items_center().gap(px(5.)).h(tall(28.)).px(px(8.)).bg(WELL).border_1().border_color(WELL_LINE).rounded(px(2.)).body(SM).text_color(FG).child(self.from.mark())
            .child(icon(now.sign(), XS)).children(word(|| now.label())).child(now.label())
            .when(!one, |d| d.cursor_pointer().reach().hover(|s| s.border_color(FRAME_HI)).child(icon('\u{f0d7}', px(9.)).text_color(DIM)).tooltip(tip("Where the build comes from")).on_click(picks));
        let entry = if on_forbidden { &u.s.forbidden } else { &u.s.tool };
        let row = div().flex().flex_none().items_center().gap(px(8.)).px(px(8.)).pt(px(8.)).pb(px(4.)).body(SM).child(from);
        let open = u.feature.clone();
        let row = match &strip.problem {
            Some(p) => row.child(div().placed("build-problem").flex().min_w_0().items_center().gap(px(5.)).text_color(BAD_FG).child(icon('\u{f06a}', SM)).child(div().relative().min_w_0().truncate().children(word(|| p.clone())).child(p.clone())).tooltip(tip(p.clone())))
                .child(if on_forbidden { ghost("fix").child("Pick a class").on_click(move |_, _, _| set_source(&open, From::Class, true)) } else { ghost("fix").child("Open PoB builds").on_click(move |_, _, _| open.act(Do::OpenBuilds)) }),
            None => row.children(strip.name.clone().map(|n| {
                let whole = strip.sub.as_ref().map_or(n.clone(), |s| format!("{n} · {s}"));
                div().placed("build-name").relative().min_w_0().truncate().text_color(GOLD_HI).children(word(|| n.clone())).child(n).tooltip(tip(whole))
            })).children(strip.sub.clone().map(|s| div().min_w_0().truncate().text_color(DIM).child(if strip.name.is_some() { format!("· {s}") } else { s }))),
        };
        let back = other_path(entry, &u.s, u.b.as_deref()).map(|_| {
            let f = u.feature.clone();
            ghost("use-active").child("Use the build in use").tooltip(tip(if on_forbidden { "Use the PoB build other windows use" } else { "Score against the PoB build other windows use" })).on_click(move |_, _, _| { f.act(Do::Change(Box::new(|v| v["pobPath"] = Value::Null))); f.act(Do::ChangeForbidden(Box::new(|v| v["pobPath"] = Value::Null))) })
        });
        row.children(near).children(back).child(grow()).children(extra).into_any_element()
    }
}
/// A build is one for every tab: the pair finder follows, unless it's on a class of its own; picked there, the others do.
fn set_source(feature: &Handle<Jewels>, to: From, on_forbidden: bool) {
    let id = to.id();
    if on_forbidden { feature.act(Do::ChangeForbidden(Box::new(move |v| v["source"] = id.into()))) }
    else if to != From::None { feature.act(Do::ChangeForbidden(Box::new(move |v| if v["source"] != From::Class.id() { v["source"] = id.into() }))) }
    if to != From::Class { feature.act(Do::Change(Box::new(move |v| v["source"] = id.into()))) }
}

impl Body for JewelWindow {
    const KIND: &'static str = KIND;
    fn spec(_: bool) -> Spec { Spec { title: "Jewel searcher", picture: Some(ART), width: Tab::Megalo.wide(), tall: Tall::Fits(0.8), least: (460., 260.) } }
    fn first(_: bool) -> Value {
        let rare = crate::rare_view::first();
        json!({
            "wmTitle": "Jewel searcher", "wmFlags": ["invisible-on-blur"], "source": "pob", "edits": {}, "picks": {}, "mode": "count", "need": 2, "minWeight": null, "maxDiv": null, "tab": "megalo",
            "pale": { "tags": [], "picks": [], "mode": "tier", "need": 2, "maxDiv": null }, "rare": { "poe1": rare.clone(), "poe2": rare, "saved": {} },
            "timeless": { "jewel": null, "conqueror": null, "socket": null, "whole": false, "maxDiv": null, "wants": {} },
        })
    }
    fn head(&mut self, _: &mut Window, _: &mut Context<Self>) -> Head {
        let Some(s) = self.state() else { return Head::default() };
        let t = Tab::shown(&s.tool, s.poe2);
        let (space, name, _) = t.item(s.poe2);
        let art = if t == Tab::Megalo { None } else { self.at.data.now().and_then(|d| Some(SharedString::from(d.items_by_ref(space, name)?.first()?.icon.clone()))) };
        Head { hotkey: s.hotkey.clone(), width: Some(t.wide()), picture: art, ..Head::default() }
    }
    fn go(&mut self, to: &Value, _: &mut Window, cx: &mut Context<Self>) {
        // The search's: "timeless", or "forbidden:" and a notable.
        let (id, name) = to["saved"].as_str().map_or(("", None), |s| s.split_once(':').map_or((s, None), |(t, n)| (t, Some(n))));
        let t = to["tab"].as_str().or(Some(id)).and_then(Tab::of).or(match to["spot"].as_str() { Some("group-tick") => Some(Tab::Megalo), Some("meta-tag") => Some(Tab::Rare), _ => None });
        if t == Some(Tab::Forbidden) { self.forbidden.focus(to["focus"].as_str().or(name)) }
        if let Some(t) = t { self.show(t, cx) }
    }
    fn shown(&mut self, on: bool, cx: &mut Context<Self>) { if on { self.feature.act(Do::Opened(crate::feature::Window::Jewels, cx.entity_id().as_u64())) } else if self.state().is_some_and(|s| s.scanning.is_some()) { self.feature.act(Do::Scan(None)) } cx.notify() }
    fn back_out(&mut self, _: &mut Window, cx: &mut Context<Self>) -> bool { self.saving.as_ref().is_some_and(|s| s.update(cx, |s, cx| s.shut(cx))) }
    fn search_box(&self) -> Option<Entity<Field>> {
        match Tab::shown(&self.state()?.tool, self.at.poe2) { Tab::Megalo => Some(self.megalo.filter.clone()), Tab::Pale => Some(self.pale.find.clone()), Tab::Rare => Some(self.rare.find.clone()), Tab::Timeless => Some(self.timeless.find.clone()), Tab::Forbidden => None }
    }
}

impl Render for JewelWindow {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let root = div().on_mouse_down(MouseButton::Navigate(NavigationDirection::Back), cx.listener(|this, _, _, cx| if this.back(cx) { cx.stop_propagation() })).flex().flex_col().flex_auto().min_h_0().body(SM).text_color(FG);
        let Some(s) = self.state() else { self.megalo.forget(); self.rare.forget(); self.timeless.forget(); return root };
        let t = Tab::shown(&s.tool, s.poe2);
        let u = self.u(&s, cx);
        if s.wants(t) { self.feature.act(Do::Want(t, u.b.as_ref().and_then(|b| b.passives.clone()))) }
        let part = match t { Tab::Megalo => self.megalo(&u, w, cx), Tab::Pale => self.pale(&u, w, cx), Tab::Rare => self.rare(&u, w, cx), Tab::Forbidden => self.forbidden(&u, w, cx), Tab::Timeless => self.timeless(&u, w, cx) };
        let all = Tab::all(s.poe2).iter().map(|x| { let (_, name, one) = x.item(s.poe2); let t = tab(*x, x.label()); if one { t.item(Named::new(name)) } else { t } }).collect();
        let picks = { let me = cx.weak_entity(); on(move |t: Tab, _: &mut Window, cx: &mut App| { let _ = me.update(cx, |this, cx| this.show(t, cx)); }) };
        const SHARED: &[From] = &[From::Pob, From::Character, From::None];
        const PAIRS: &[From] = &[From::Pob, From::Character, From::Class];
        let strip = match part.strip {
            Some((own, near)) => self.strip(&u, &own, From::of(&s.forbidden, false), PAIRS, near, part.extra),
            None => self.strip(&u, &u.source.strip, From::of(&s.tool, s.poe2), if s.poe2 { &SHARED[2..] } else { SHARED }, vec![], part.extra),
        };
        let scroll = &self.scrolls[t as usize];
        root.child(div().flex_none().px(px(8.)).pt(px(8.)).child(tabs("jewel-tabs", &t, all, woke_ui::look::art(s.poe2), picks, w, cx))).child(strip)
            .children(part.top.into_iter().map(|e| div().flex_none().px(px(8.)).pb(px(6.)).child(e)))
            .child(div().flex().flex_auto().min_h_0().children(part.side).child(div().relative().flex().flex_col().flex_1().min_w_0().min_h_0()
                .child(div().placed("jewels").flex().flex_col().flex_auto().min_h_0().gap(px(2.)).px(px(8.)).pb(px(6.)).overflow_y_scroll().track_scroll(scroll).children(part.body)).child(scrollbar("jewels-bar", scroll, w, cx)).children(part.under)))
            .children(part.foot.map(|f| div().flex_none().px(px(8.)).pb(px(6.)).child(f)))
            .children(self.saving.clone().and_then(|s| s.update(cx, |s, cx| s.layer(w, cx))))
    }
}
