//! The Alt+F card over the game: whether the item under the mouse shows, why,
//! what it's worth and its step, set with one key (SampleCard.vue). `says` works
//! out the words; the rule is looked for off the window's thread.
pub mod says;

use woke_ui::places::{self, Placed as _};
use crate::altf::{self, Found, Rule, Spot, Trail};
use crate::edit::set_item;
use crate::footer::woke_reload::Reload;
use crate::item_facts::item_facts;
use crate::look::*;
use crate::model::{Filter, FilterEvent, Showing};
use crate::nav::{Focus, Gear, Loot, Nav, Tab};
use crate::pages::PageCx;
use crate::parts::bits::{dotted, empty, ghost, icon_button, info, keys};
use crate::parts::item::picture as item_art;
use crate::parts::label::{extras, label};
use crate::parts::number::number;
use crate::parts::on;
use woke_ui::parts::moves;
use crate::parts::popup::{Popups, item, menu};
use crate::score_card::{self, Score};
use gpui::{AnyElement, App, Bounds, Context, Entity, EventEmitter, FocusHandle, Focusable, DispatchPhase, KeyDownEvent, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point, SharedString, Subscription, Task, Window, bounds, canvas, div, point, prelude::*, px, size};
use std::cell::Cell;
use std::rc::Rc;
use says::{Act, Key, Says, own_edit, says, stepped};
use std::sync::{Arc, Weak};
use std::time::Duration;
use woke_core::ParsedItem;
use woke_loot::Str;
use woke_loot::cats::Kind;
use woke_loot::compose::Built;
use woke_loot::doc::Doc;
use woke_loot::edits::{self, Edit, What};
use woke_loot::history::Part;
use woke_loot::matcher::Facts;
use woke_loot::rows::Row;
use woke_loot::weight_settings::{BaseMode, Weights};
use woke_ui::art;
use woke_ui::widgets::{button, shaded, tip};

/// 27rem, and no smaller than its keys need.
const WIDTH: f32 = 432.;
const LEAST: (f32, f32) = (330., 220.);
/// Its title bar, and how wide that is alone.
const BAR: f32 = 40.;
const SMALL: f32 = 256.;
#[derive(Clone, Copy, PartialEq)]
enum Edge { Title, Right, Bottom, Corner }
/// A drag: what of, the mouse, where the card was moved to and how big it was then.
#[derive(Clone, Copy)]
struct Grab { edge: Edge, from: Point<Pixels>, moved: Point<Pixels>, size: (f32, f32) }

pub enum CardEvent {
    Close,
    /// The editor, on a rule's own page if one is named.
    Open(Option<(Rule, Option<Row>)>),
}
/// What was copied.
struct Copy { text: String, parsed: Option<Arc<ParsedItem>>, facts: Option<Facts> }

/// The first Alt+F's cards (filter-tour.ts), and what remembers they were seen.
const TOUR: [(&str, &str); 3] = [
    ("Shows or hidden", "What your filter does with the item, why, and its price."),
    ("Its step", "Press 1 to 5 to set how loud it is, 0 to hide it. The first button gives it back to its price."),
    ("Ctrl+Z", "Ctrl + Z undoes the last change."),
];
const SEEN: &str = "hint-loot-filter-altf-tour";
/// "Go to rule" waits this long for the first prices.
const PRICES_WAIT: Duration = Duration::from_secs(5);

pub struct ItemCard {
    p: PageCx,
    focus: FocusHandle,
    copy: Option<Copy>,
    /// The area level you typed for this item; else the one you're in.
    area: Option<f64>,
    found: Option<Arc<Found>>,
    /// The build and area level `found` is of, and the one being looked in.
    of: Option<(Weak<Built>, f64, Option<Weak<Doc>>)>,
    /// The filter stays built while the card is up.
    showing: Option<Showing>,
    /// What the game does with it on the older version it still runs.
    older: Option<String>,
    finding: Option<Task<()>>,
    /// "Go to rule" was pressed before the prices were in: it opens once the item has its row, or after this.
    going: Option<Task<()>>,
    /// The filter's settings when the facts below were worked out.
    stamp: Option<(u64, usize)>,
    score: Option<Score>,
    says: Option<Says>,
    trail: Option<Trail<Part>>,
    tour: usize,
    toast: Option<(SharedString, usize)>,
    toasts: usize,
    /// How far its title bar was dragged, and a drag now: the mouse, and where it was then.
    moved: Point<Pixels>,
    grab: Option<Grab>,
    /// Its title bar alone, and how far that moves it: the bar stays where it was.
    folded: Option<Pixels>,
    /// The size you gave it: its width, and its height once you dragged that.
    size: (f32, Option<f32>),
    /// Where it was last drawn, and whether it stands at the right.
    drawn: Rc<Cell<Bounds<Pixels>>>,
    pub right: bool,
    /// It has the keyboard, by itself or one of its buttons, and what happens when that one goes.
    had: bool,
    lost: Option<Subscription>,
    _subs: Vec<Subscription>,
}
/// How far you moved the card from where it opens, kept with the settings.
const PLACE: &str = "cardMoved";
fn placed(f: &Filter) -> Option<Point<Pixels>> {
    let at = f.cfg.rest.get(PLACE)?;
    Some(gpui::point(px(at[0].as_f64()? as f32), px(at[1].as_f64()? as f32)))
}
const SIZE: &str = "cardSize";
fn sized(f: &Filter) -> (f32, Option<f32>) {
    let at = f.cfg.rest.get(SIZE);
    let n = |i: usize, least: f32| at.and_then(|v| v[i].as_f64()).map(|v| (v as f32).max(least));
    (n(0, LEAST.0).unwrap_or(WIDTH), n(1, LEAST.1))
}
/// A card's new size and place as an edge is dragged by `by`: the other sides
/// stay where they are. It hangs from its middle, and from the right when it stands there.
fn pulled(g: &Grab, by: (f32, f32), tall: Option<f32>, right: bool, most: (f32, f32)) -> ((f32, Option<f32>), Point<Pixels>) {
    let w = if g.edge == Edge::Bottom { g.size.0 } else { (g.size.0 + by.0).min(most.0).max(LEAST.0) };
    let h = if g.edge == Edge::Right { None } else { Some((g.size.1 + by.1).min(most.1).max(LEAST.1)) };
    let x = if right { w - g.size.0 } else { 0. };
    ((w, h.or(tall)), g.moved + gpui::point(px(x), px(h.map_or(0., |h| (h - g.size.1) / 2.))))
}
impl EventEmitter<CardEvent> for ItemCard {}
impl Focusable for ItemCard { fn focus_handle(&self, _: &App) -> FocusHandle { self.focus.clone() } }

impl ItemCard {
    pub fn new(filter: Entity<Filter>, reload: Option<Reload>, cx: &mut Context<Self>) -> ItemCard {
        filter.update(cx, |f, _| f.reloads_with(reload));
        let popups = cx.new(|cx| Popups::new(&filter, cx));
        let nav = cx.new(|_| Nav::default());
        let subs = vec![
            cx.observe(&filter, |this, f, cx| {
                // Where you left it, once the settings are in.
                if this.grab.is_none() { let f = f.read(cx); (this.moved, this.size) = (placed(f).unwrap_or(this.moved), sized(f)) }
                this.work(cx);
                cx.notify()
            }),
            cx.observe(&popups, |_, _, cx| cx.notify()),
            cx.subscribe(&filter, |this, _, e: &FilterEvent, cx| if let FilterEvent::Toast(t) | FilterEvent::Switched(t, _) = e { this.say(t.clone(), cx) }),
        ];
        let (moved, size) = (placed(filter.read(cx)).unwrap_or_default(), sized(filter.read(cx)));
        ItemCard {
            p: PageCx { filter, popups, nav }, focus: cx.focus_handle(), copy: None, area: None, found: None, of: None, showing: None, older: None, finding: None, going: None, stamp: None, score: None, says: None,
            trail: None, tour: 0, toast: None, toasts: 0, moved, grab: None, folded: None, size, drawn: Rc::default(), right: false, had: false, lost: None, _subs: subs,
        }
    }
    /// It was closed: it doesn't take the keyboard back.
    pub fn put_away(&mut self) { (self.had, self.showing, self.going) = (false, None, None) }
    /// Another item under the mouse.
    pub fn show(&mut self, text: String, parsed: Option<Arc<ParsedItem>>, cx: &mut Context<Self>) {
        self.copy = Some(Copy { text, parsed, facts: None });
        (self.area, self.folded, self.going) = (None, None, None);
        (self.found, self.of, self.older, self.finding, self.stamp, self.trail, self.score, self.says, self.toast) = (None, None, None, None, None, None, None, None, None);
        self.p.popups.update(cx, |p, cx| if p.any() { p.close(cx) });
        self.showing = Some(self.p.filter.update(cx, |f, cx| f.show(cx)));
        self.work(cx);
        cx.notify();
    }
    /// Closes what is open over the card. False: nothing was.
    pub fn back_out(&mut self, cx: &mut Context<Self>) -> bool {
        let any = self.p.popups.read(cx).any();
        if any { self.p.popups.update(cx, |p, cx| p.close(cx)) }
        any
    }
    fn say(&mut self, text: SharedString, cx: &mut Context<Self>) {
        self.toasts += 1;
        let n = self.toasts;
        self.toast = Some((text, n));
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_secs(5)).await;
            let _ = this.update(cx, |this, cx| if this.toast.as_ref().is_some_and(|t| t.1 == n) { this.toast = None; cx.notify() });
        }).detach();
        cx.notify();
    }

    // ---- its size and place ----

    fn hold(&mut self, edge: Edge, e: &MouseDownEvent, cx: &mut Context<Self>) {
        if edge == Edge::Title && e.click_count == 2 { return self.fold(cx) }
        let b = self.drawn.get().size;
        self.grab = Some(Grab { edge, from: e.position, moved: self.moved, size: (b.width.into(), b.height.into()) });
        cx.notify();
    }
    /// To its title bar alone, or back (Widget.vue's Minimize). It hangs from its middle, so the bar is held up to where it was.
    fn fold(&mut self, cx: &mut Context<Self>) {
        self.grab = None;
        self.folded = if self.folded.is_some() { None } else { Some((self.drawn.get().size.height - px(BAR)) / 2.) };
        cx.notify();
    }
    /// The title bar's right-click.
    fn menu(&mut self, at: Point<Pixels>, cx: &mut Context<Self>) {
        let (me, small, own) = (cx.entity(), self.folded.is_some(), self.size == (WIDTH, None) && self.moved == Point::default());
        let inner = self.p.popups.clone();
        self.p.popups.update(cx, |p, cx| p.show("window-menu", at, cx, move |_, _| {
            let act = |f: fn(&mut Self, &mut Context<Self>)| { let me = me.clone(); on(move |(), _: &mut Window, cx: &mut App| me.update(cx, f)) };
            let mut all = vec![
                item(if small { "Restore window" } else { "Minimize window" }, act(Self::fold)).sign(if small { '\u{f2d0}' } else { '\u{f068}' }).into(),
                item("Hide window", act(|_, cx| cx.emit(CardEvent::Close))).sign('\u{f00d}').into(),
            ];
            if !own && !small { all.push(item("Reset size", act(|this, cx| { (this.moved, this.size) = (Point::default(), (WIDTH, None)); this.keep(cx); cx.notify() })).sign('\u{f0e2}').into()) }
            menu(&inner, all)
        }));
    }
    fn pull(&mut self, g: &Grab, to: Point<Pixels>, window: &Window, cx: &mut Context<Self>) {
        let by = to - g.from;
        if g.edge == Edge::Title { self.moved = g.moved + by } else {
            let screen = window.viewport_size();
            (self.size, self.moved) = pulled(g, (by.x.into(), by.y.into()), self.size.1, self.right, (f32::from(screen.width) - 16., f32::from(screen.height) - 16.));
        }
        cx.notify();
    }
    fn keep(&self, cx: &mut Context<Self>) {
        let (at, size) = ([f32::from(self.moved.x), f32::from(self.moved.y)], self.size);
        self.p.filter.update(cx, |f, cx| if f.ready() {
            f.keep_apart(PLACE, serde_json::json!(at), cx);
            f.keep_apart(SIZE, serde_json::json!([size.0, size.1]), cx);
        });
    }

    // ---- facts ----

    /// Works out what changed: called on a new item, an edit and a finished build.
    fn work(&mut self, cx: &mut Context<Self>) {
        let filter = self.p.filter.clone();
        if self.copy.is_none() { return }
        let old = filter.update(cx, |f, cx| f.older(cx));
        if old.is_none() { self.older = None }
        let f = filter.read(cx);
        let (Some(copy), Some(c)) = (&mut self.copy, f.ctx()) else { return };
        let facts = copy.facts.get_or_insert_with(|| item_facts(&c, &copy.text, copy.parsed.as_deref()));
        let area = self.area.unwrap_or_else(|| f.area_level());
        facts.area_level = Some(area);
        let now = f.settings_now();
        self.trail.get_or_insert_with(|| Trail::new(now.clone())).look(&now, |a, b| f.describe(a, b));
        if self.stamp != Some(f.stamp()) {
            self.stamp = Some(f.stamp());
            self.score = self.found.as_ref().filter(|x| x.scored()).and_then(|x| score_card::score(&c, &f.cfg.presets.weights, f.level(), facts, x.rule.as_ref()?, &f.mods_of(facts)));
            self.says = self.found.as_ref().zip(says::View::of(f)).map(|(x, v)| says(&v, facts, x, self.score.as_ref()));
        }
        let Some(built) = f.built.clone() else { return };
        if self.of.as_ref().is_some_and(|(b, of, o)| b.as_ptr() == Arc::as_ptr(&built) && *of == area && o.as_ref().map(Weak::as_ptr) == old.as_ref().map(Arc::as_ptr)) { return }
        self.of = Some((Arc::downgrade(&built), area, old.as_ref().map(Arc::downgrade)));
        let (facts, prices) = (facts.clone(), f.currency().on);
        let job = cx.background_spawn(async move {
            let found = altf::find(&built, &facts, prices);
            let older = old.and_then(|o| altf::in_older(&built, &o, &facts, found.row.as_ref()));
            (found, older)
        });
        self.finding = Some(cx.spawn(async move |this, cx| {
            let (found, older) = job.await;
            let _ = this.update(cx, |this, cx| { (this.found, this.older) = (Some(Arc::new(found)), older); this.stamp = None; this.work(cx); if this.going.is_some() && !this.row_to_come(cx) { this.open(cx) } cx.notify() });
        }));
    }
    fn facts(&self) -> Option<&Facts> { self.copy.as_ref()?.facts.as_ref() }

    // ---- changing ----

    fn weights(&self, cx: &mut App, f: impl FnOnce(&mut Weights)) { self.p.filter.update(cx, |x, cx| x.edit(cx, |c| f(&mut c.presets.weights))) }
    fn run(&mut self, act: Act, cx: &mut Context<Self>) {
        let Some(found) = self.found.clone() else { return };
        let base = self.score.as_ref().and_then(|s| Some((s.base.clone()?, s.ours, s.rank)));
        match act {
            Act::Step(_) | Act::Always | Act::Back => {
                let Some(name) = found.row.as_ref().map(|r| r.name.clone()) else { return };
                self.p.filter.update(cx, |f, cx| f.edit(cx, |c| {
                    // A special row's points and Always on Gear would decide over the step.
                    if matches!(act, Act::Step(_)) {
                        let w = &mut c.presets.weights;
                        w.cases.retain(|x| x.0 != name);
                        w.case_off.retain(|x| *x != name);
                        w.case_always.retain(|x| *x != name);
                    }
                    let items = &mut c.presets.currency.items;
                    let to = stepped(&items.get(&name).cloned().unwrap_or_default(), &act);
                    set_item(items, &name, Some(to));
                }));
            }
            Act::Rank(to) => if let Some((base, ours, now)) = base {
                self.weights(cx, |w| { w.bases.retain(|b| b.0 != base); if now != Some(to) { w.set_rank(&base, ours, to) } });
            },
            Act::HideBase => if let Some((base, ..)) = base { self.weights(cx, |w| { w.bases.retain(|b| b.0 != base); w.bases.push((base, BaseMode::Off)) }) },
            Act::Unrank => if let Some((base, ..)) = base { self.weights(cx, |w| { w.bases.retain(|b| b.0 != base); w.ranks.retain(|r| r.0 != base) }) },
            Act::Own(visibility, patch) => {
                let pin = (visibility == woke_loot::doc::Visibility::Show || found.source == altf::Source::Net).then_some(true);
                let (Some((rule, tier, anchor)), Some(base)) = (self.origin(cx), self.facts().and_then(|f| f.base_type.clone())) else { return };
                self.p.filter.update(cx, |f, cx| f.edit(cx, |c| {
                    let id = c.edits.iter().fold(crate::store::now(), |n, e| n.max(e.id + 1.));
                    edits::add(&mut c.edits, Edit { id, rule, what: What::Item { tier, base, visibility, patch, anchor, pin } }, false);
                }));
            }
            Act::DropOwn => {
                let Some(id) = own_edit(&self.p.filter.read(cx).cfg.edits, &found).map(|e| e.id) else { return };
                self.p.filter.update(cx, |f, cx| f.edit(cx, |c| c.edits.retain(|e| e.id != id)));
            }
        }
    }
    /// The rule a change of the item is written against.
    fn origin(&self, cx: &App) -> Option<(Str, Str, Option<Str>)> {
        let found = self.found.as_ref()?;
        if let Some(Edit { rule, what: What::Item { tier, anchor, .. }, .. }) = own_edit(&self.p.filter.read(cx).cfg.edits, found) { return Some((rule.clone(), tier.clone(), anchor.clone())) }
        let r = found.rule.as_ref()?;
        Some((r.kind.clone(), r.tier.clone(), Some(r.signature.clone())))
    }
    fn save(&mut self, cx: &mut Context<Self>) { self.p.filter.update(cx, |f, cx| f.save(cx)) }
    fn step_back(&mut self, redo: bool, cx: &mut Context<Self>) {
        let Some(to) = self.trail.as_mut().and_then(|t| if redo { t.redo() } else { t.undo() }) else { return };
        self.p.filter.update(cx, |f, cx| f.restore(&to, cx));
    }
    /// The item's row isn't there yet, but prices may still bring it.
    fn row_to_come(&self, cx: &App) -> bool { !self.p.filter.read(cx).no_prices && self.found.as_ref().is_some_and(|f| f.row_to_come()) }
    fn go(&mut self, cx: &mut Context<Self>) {
        if self.going.is_some() { return }
        if !self.row_to_come(cx) { return self.open(cx) }
        self.going = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(PRICES_WAIT).await;
            // poe.ninja is out or you're offline: only the first press waits.
            let _ = this.update(cx, |this, cx| { this.p.filter.update(cx, |f, _| f.no_prices = true); this.open(cx) });
        }));
        cx.notify();
    }
    fn open(&mut self, cx: &mut Context<Self>) {
        self.going = None;
        cx.notify();
        let Some(mut rule) = self.found.as_ref().and_then(|f| f.rule.clone()).filter(Rule::goes) else { return };
        rule.class = self.facts().and_then(|f| f.item_class.clone());
        let row = self.found.as_ref().and_then(|f| f.row.clone());
        cx.emit(CardEvent::Open(Some((rule, row))));
    }
    fn go_words(&self) -> Option<String> { self.found.as_ref()?.rule.as_ref().filter(|r| r.goes()).map(|r| format!("Open the editor on {} (G)", r.place)) }
    pub fn end_tour(&mut self, cx: &mut Context<Self>) { self.p.filter.update(cx, |f, cx| if f.is_open(SEEN) { f.fold(SEEN, cx) }) }

    fn key(&mut self, e: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let (k, m) = (e.keystroke.key.as_str(), &e.keystroke.modifiers);
        if m.control && !m.alt {
            match k {
                "s" => { let f = self.p.filter.read(cx); if !e.is_held && f.dirty() && !f.saving { self.save(cx) } }
                "z" => self.step_back(m.shift, cx),
                "y" => self.step_back(true, cx),
                _ => return,
            }
            return cx.stop_propagation();
        }
        // A box being typed in takes its own keys.
        if m.modified() || e.is_held || !self.focus.contains_focused(window, cx) || crate::parts::reach::typing(window) { return }
        match k {
            "g" => self.go(cx),
            // The card's even when it can't act now.
            "0" | "1" | "2" | "3" | "4" | "5" => {
                let n = k.as_bytes()[0] - b'0';
                let act = self.says.as_ref().and_then(|s| std::iter::once(&s.hide).chain(&s.keys).find(|k| k.key == n)?.act.clone());
                if let Some(a) = act { self.run(a, cx) }
            }
            _ => return,
        }
        cx.stop_propagation();
    }

    // ---- drawing ----

    /// The game uses another filter, or an older version of this one.
    fn banner(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let f = self.p.filter.read(cx);
        let (can, off) = (f.reload().is_some(), f.saving);
        let reload = |words: &'static str, cx: &mut Context<Self>| crate::banner_button("banner-reload").child(words).on_click(cx.listener(|this, _, _, cx| this.p.filter.update(cx, |f, cx| f.reload_now(cx))));
        let (text, act) = if let Some(name) = f.wrong_in_game() {
            (format!("Your changes won't show in game: it's using \"{name}\", not your saved copy."), can.then(|| reload("Use mine in game", cx)))
        } else {
            let (is, old) = (self.older.as_ref()?, f.dirty());
            let act = if old { Some(crate::banner_button("banner-save").child("Save").map(|d| if off { d.opacity(0.5) } else { d.on_click(cx.listener(|this, _, _, cx| this.save(cx))) })) } else { can.then(|| reload("Reload", cx)) };
            (format!("Your game is still on an older version of this filter. There, this item {is}. {}", if old { "Save to bring it up to date." } else { "Reload it to use this one." }), act)
        };
        Some(crate::warning(text).children(act).into_any_element())
    }

    fn cap(key: impl Into<SharedString>, lit: bool) -> gpui::Div {
        div().px(px(5.)).border_1().border_b_2().border_color(LINE_STRONG).rounded(px(2.)).mono(XS).bold().when(!lit, |d| d.opacity(0.55)).child(key.into())
    }
    /// The item: its art, its name in its rarity's colour, its base under it.
    fn head(&self, facts: &Facts, levels: bool, lit: bool, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let (title, sub) = named(facts);
        let ink = match facts.rarity.as_deref() { Some("Unique") => c(0xaf6025), Some("Rare") => c(0xffff77), Some("Magic") => c(0x8888ff), _ => FG };
        // An identified unique has its own art; anything else its base's.
        let own = facts.rarity.as_deref() == Some("Unique") && !sub.is_empty();
        let art = item_art(self.p.filter.read(cx), if own { title } else { facts.base_type.as_deref().unwrap_or(&facts.name) }, 40.);
        let me = cx.entity();
        let area = levels.then(|| {
            let set = on(move |v: f64, _: &mut Window, cx: &mut App| me.update(cx, |this, cx| if (1. ..=86.).contains(&v) { this.area = Some(v.round()); this.work(cx); cx.notify() }));
            div().placed("area").flex().flex_none().items_center().gap(px(4.)).body(XS).text_color(DIM).child("AL").child(div().w(px(51.)).px(px(4.)).py(px(1.)).bg(PANEL_2).border_1().border_color(LINE).rounded(px(2.)).text_color(FG).child(number("area-level", self.area.unwrap_or_else(|| self.p.filter.read(cx).area_level()), set, window, cx))).tooltip(tip("Area level: AreaLevel conditions use it. It follows the last map or zone you entered."))
        });
        let go = self.go_words().map(|words| div().placed("go").flex().flex_none().items_center().gap(px(6.)).px(px(10.)).py(px(4.)).border_1().border_color(c(0xe0b860)).rounded(px(2.)).body(SM).text_color(c(0xf3d48a)).bg(ca(0xe0b860, 0.16)).cursor_pointer().hover(|s| s.bg(ca(0xe0b860, 0.26)))
            .child(Self::cap("G", lit)).child(if self.going.is_some() { "Loading prices…" } else { "Go to rule ›" }).tooltip(tip(words)).on_click(cx.listener(|this, _, _, cx| this.go(cx))));
        div().flex().items_center().gap(px(8.)).child(art)
            .child(div().flex_1().min_w_0().flex().flex_col().child(div().label(LG).line_clamp(2).text_color(ink).child(title.to_string()).children(places::word(|| format!("card: {title}{}{sub}", if sub.is_empty() { "" } else { " " })))).when(!sub.is_empty(), |d| d.child(div().body(XS).text_color(DIM).truncate().child(sub.to_string()))))
            .children(area).children(go).into_any_element()
    }
    fn answer(&self, s: &Says, found: &Found, facts: &Facts) -> gpui::Div {
        let up = s.visible || s.verdict == "Faint";
        let stack = facts.stack_size.unwrap_or(1.);
        let text = if s.look.is_some() && stack > 1. { format!("{}x {}", woke_loot::js::num(stack), s.name) } else { s.name.clone() };
        let drawn = match &s.look { Some(l) => div().min_w_0().child(label(text, l, 0.6, !s.visible)), None => div().flex().min_w_0().items_center().gap(px(6.)).child(label(text, &found.look, 1.15, !s.visible)).child(extras(&found.look, &self.p.filter)) };
        div().flex().flex_col().gap(px(4.)).px(px(10.)).py(px(8.)).bg(PANEL_2).border_1().border_color(LINE_STRONG).rounded(px(2.))
            .child(div().flex().items_center().gap(px(8.)).child(div().flex_none().label(LG).text_color(if s.maybe { WARN } else if up { UP } else { DOWN }).child(s.verdict.clone()).children(places::word(|| format!("card says: {}", s.verdict))).children(places::word(|| format!("card keys: {}", std::iter::once(&s.hide).chain(&s.keys).chain([&s.auto]).filter(|k| k.on).map(|k| k.label.as_ref()).collect::<Vec<_>>().join(", "))))).child(drawn))
            .child(div().body(XS).text_color(DIM).child(s.why.clone()).children(places::word(|| format!("card why: {}", s.why))))
            // Rules above that may catch it first, when the copy doesn't say (Vaal...).
            .when(!found.maybe.is_empty(), |d| d.child(div().placed("maybe").body(XS).text_color(WARN).child(found.maybe_label()).tooltip(tip(found.maybe_tip()))))
            .child(div().body(XS).child(s.price.clone()))
    }
    /// What the filter picks, Hide, and the steps on their number keys.
    fn bar(&self, s: &Says, lit: bool, cx: &mut Context<Self>) -> gpui::Div {
        let key = |k: &Key, cx: &mut Context<Self>| {
            let (auto, off) = (k.key == 9, k.act.is_none() && k.key != 9);
            let top = if auto { div().text_color(DIM).child(icon('\u{f0e2}', XS)) } else { Self::cap(k.key.to_string(), lit) };
            div().placed(("key", k.key as usize)).flex_1().min_w_0().flex().flex_col().items_center().gap(px(2.)).px(px(2.)).py(px(4.)).border_1().rounded(px(2.)).body(XS)
                .border_color(if k.on { ACCENT } else { LINE }).bg(if k.on { ACCENT_SOFT } else { PANEL_2 }).tooltip(tip(k.title.clone())).when(off, |d| d.opacity(0.4))
                .child(top).child(div().w_full().flex().flex_wrap().items_center().justify_center().gap_x(px(4.)).text_center().line_height(woke_ui::look::tall(14.)).children(k.css.map(|ink| div().flex_none().size(px(7.)).rounded_full().bg(ink))).child(div().max_w_full().child(k.label.clone())))
                .when_some(k.act.clone(), |d, act| d.cursor_pointer().hover(|s| s.border_color(ACCENT)).on_click(cx.listener(move |this, _, _, cx| this.run(act.clone(), cx))))
        };
        let last = s.keys.last().map_or(1, |k| k.key);
        div().flex().flex_col().gap(px(4.)).child(div().flex().gap(px(4.)).child(key(&s.auto, cx)).child(key(&s.hide, cx)).children(s.keys.iter().map(|k| key(k, cx))))
            .when(!lit, |d| d.child(div().body(XS).text_color(FAINT).child(format!("Move the mouse onto this card, then press {}, or 0 to hide it.", if last > 1 { format!("1-{last}") } else { "1".into() }))))
    }
    /// The tour's card under the part it is about.
    fn tour(&self, at: usize, cx: &mut Context<Self>) -> Option<AnyElement> {
        if at != self.tour || !self.p.filter.read(cx).is_open(SEEN) { return None }
        let (title, text) = TOUR[at];
        let more = at + 1 < TOUR.len();
        Some(div().flex().flex_col().gap(px(4.)).px(px(8.)).py(px(6.)).bg(PANEL_SOLID).border_1().border_color(ACCENT).body(XS)
            .child(div().flex().items_center().justify_between().label(XS).text_color(ACCENT).child(format!("{} of {} · {title}", at + 1, TOUR.len())).child(icon_button("tour-end", '\u{f00d}', "End the tour").on_click(cx.listener(|this, _, _, cx| this.end_tour(cx)))))
            .child(div().body(XS).child(text))
            .child(div().flex().justify_end().gap(px(4.)).child(ghost("tour-done").child("Got it").on_click(cx.listener(|this, _, _, cx| this.end_tour(cx))))
                .when(more, |d| d.child(button("tour-next").child("Next").on_click(cx.listener(|this, _, _, cx| { this.tour += 1; cx.notify() }))))).into_any_element())
    }
    fn body(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let (Some(s), Some(found), Some(facts)) = (self.says.clone(), self.found.clone(), self.facts().cloned()) else { return waiting() };
        let lit = self.focus.contains_focused(window, cx);
        let head = self.head(&facts, s.levels, lit, window, cx);
        let answer = self.answer(&s, &found, &facts);
        let bar = found.rule.is_some().then(|| self.bar(&s, lit, cx));
        let [one, two, three] = [0, 1, 2].map(|i| self.tour(i, cx));
        div().flex().flex_col().gap(px(12.)).px(px(12.)).py(px(10.)).child(head).child(answer).children(one).children(bar).children(two).children(three).into_any_element()
    }
    fn footer(&self, cx: &mut Context<Self>) -> AnyElement {
        let f = self.p.filter.read(cx);
        let mine = if f.dirty() { self.trail.as_ref().map_or_else(Vec::new, Trail::labels) } else { vec![] };
        let saved = f.last_save().is_some();
        let left = match (&f.error, mine.len()) {
            (Some(e), _) => div().text_color(DOWN).truncate().child(e.clone()).into_any_element(),
            (None, 0) if f.dirty() => "Unsaved changes".into_any_element(),
            (None, 0) => (if f.waits_for_reload() { "Saved, not in the game until you reload" } else if saved { "Saved" } else { "" }).into_any_element(),
            (None, n) => {
                let list = mine.iter().rev().take(12).cloned().collect::<Vec<_>>().join("\n");
                div().flex().child("Unsaved · ").child(div().placed("changes").child(dotted(format!("{n} change{}", if n == 1 { "" } else { "s" }))).tooltip(tip(list))).into_any_element()
            }
        };
        let off = f.saving || !f.ready();
        let undo = mine.last().map(|l| ghost("undo").child(icon('\u{f0e2}', XS)).child("Undo").child(keys("Ctrl + Z")).tooltip(tip(format!("Undo: {l}"))).on_click(cx.listener(|this, _, _, cx| this.step_back(false, cx))));
        let open = self.go_words().is_none().then(|| ghost("editor").child("Open editor").on_click(cx.listener(|_, _, _, cx| cx.emit(CardEvent::Open(None)))));
        div().flex().flex_none().items_center().gap(px(8.)).min_h(px(36.)).px(px(10.)).py(px(5.)).border_t_1().border_color(LINE).num(XS).text_color(DIM)
            .child(div().flex_1().min_w_0().child(left)).children(undo).children(open)
            .child(button("save").when(off, |d| d.opacity(0.5).cursor_default()).child(f.save_name()).child(keys("Ctrl + S"))
                .when(!off, |d| d.on_click(cx.listener(|this, _, _, cx| this.save(cx))))).into_any_element()
    }
}
/// Three grey bars while the filter loads.
fn waiting() -> AnyElement { div().flex().flex_col().gap(px(8.)).p(px(12.)).children([0.6, 0.9, 0.75].map(|w| div().h(px(14.)).w(gpui::relative(w)).rounded(px(2.)).bg(PANEL_2))).into_any_element() }

impl Render for ItemCard {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.had = self.focus.contains_focused(window, cx);
        // The button just pressed went away (Got it, the last Undo): the keys stay the card's.
        self.lost.get_or_insert_with(|| cx.on_focus_lost(window, |this: &mut Self, window, cx| if std::mem::take(&mut this.had) { window.focus(&this.focus, cx) }));
        let f = self.p.filter.read(cx);
        let (poe2, dirty) = (f.poe2(), f.dirty());
        woke_ui::look::draws(poe2);
        let failed = f.error.clone().filter(|_| !f.ready());
        let set = woke_ui::look::art(poe2);
        let most: Pixels = window.viewport_size().height * 0.85 - px(40. + 11. + 38.);
        let body = match (&failed, self.found.is_some()) {
            (Some(e), _) => div().p(px(12.)).flex().child(empty(e.clone())).into_any_element(),
            (None, false) => waiting(),
            _ => self.body(window, cx),
        };
        let toast = self.toast.as_ref().map(|t| moves::note(t.1 as u64, div().absolute().bottom(px(56.)).left_0().right_0().flex().justify_center().child(
            woke_ui::widgets::note(t.0.clone(), None).occlude()))).into_iter().collect();
        let toast = moves::come_and_go("note", toast, window, cx);
        let (footer, banner) = (self.footer(cx), self.banner(cx));
        let (me, held, drawn) = (cx.entity().downgrade(), self.grab, self.drawn.clone());
        let follow = canvas(move |b, _, _| drawn.set(b), move |_, _, window, _| {
            let Some(g) = held else { return };
            let up = me.clone();
            window.on_mouse_event(move |e: &MouseMoveEvent, phase, window, cx| if phase == DispatchPhase::Capture { let _ = me.update(cx, |this, cx| { this.pull(&g, e.position, window, cx) }); });
            window.on_mouse_event(move |_: &MouseUpEvent, phase, _, cx| if phase == DispatchPhase::Capture { let _ = up.update(cx, |this, cx| {
                let was = this.grab.take();
                if was.is_some_and(|g| g.edge != Edge::Title || g.moved != this.moved) { this.keep(cx) }
                cx.notify()
            }); });
        }).absolute().top_0().left_0().size_full();
        let edge = |id: &'static str, edge: Edge, cursor: gpui::CursorStyle| div().placed(id).absolute().occlude().cursor(cursor).on_mouse_down(MouseButton::Left, cx.listener(move |this, e: &MouseDownEvent, _, cx| { this.hold(edge, e, cx); cx.stop_propagation() }));
        let edges = [
            edge("card-right", Edge::Right, gpui::CursorStyle::ResizeLeftRight).right_0().top(px(40.)).bottom(px(14.)).w(px(6.)),
            edge("card-bottom", Edge::Bottom, gpui::CursorStyle::ResizeUpDown).bottom_0().left_0().right(px(14.)).h(px(6.)),
            edge("card-corner", Edge::Corner, gpui::CursorStyle::ResizeUpLeftDownRight).right_0().bottom_0().size(px(14.)),
        ];
        let folded = self.folded.is_some();
        let (wide, tall) = if folded { (SMALL, None) } else { self.size };
        // No room for the crest between the carved ends: a plain name at the left, as in every tool's window (title-fit.ts).
        let name = crate::title_width(TITLE, window);
        let crest = (name + 12.) / 2. + if poe2 { 85. } else { 33. } <= wide / 2. - 138.;
        div().placed("item-card").track_focus(&self.focus).on_key_down(cx.listener(Self::key)).relative().left(self.moved.x).top(self.moved.y - self.folded.unwrap_or_default()).w(px(wide)).when_some(tall, |d, h| d.h(px(h)).flex().flex_col()).map(|d| if folded { d.h(px(BAR)) } else { d.pt(px(BAR)).px(px(11.)).pb(px(11.)) }).border_1().border_color(c(0)).text_color(FG).body(MD).occlude()
            .when(dirty && !folded, |d| d.shadow(vec![shadow(0., 0., 0., 2., ACCENT, false), shadow(0., 0., 18., 0., ca(0xc8a565, 0.45), false)]))
            .child(art::floor(set))
            .when(!folded, |d| d.child(div().relative().flex().flex_col().when(tall.is_some(), |d| d.flex_1().min_h_0()).bg(woke_ui::look::VEIL).children(banner).child(div().placed("card-body").flex().flex_col().map(|d| if tall.is_some() { d.flex_1().min_h_0() } else { d.max_h(most) }).overflow_y_scroll().child(body)).child(footer)))
            .child(canvas(|_, _, _| (), move |b, _, w, _| {
                if let Some(img) = set.get("frame").filter(|_| !folded) { art::frame(w, &img, b, 44., set.frame_width()) }
                let bar = bounds(b.origin, size(b.size.width, px(40.)));
                art::title_bar(w, set, bar);
                if crest { art::crest(w, set, bounds(point(bar.center().x - px(name / 2.), bar.origin.y + px(14.)), size(px(name), px(10.)))) }
            }).absolute().top_0().left_0().size_full())
            .child(follow).child(div().placed("title").absolute().top_0().left_0().right_0().h(px(40.)).cursor(woke_ui::cursors::MOVE).on_mouse_down(MouseButton::Left, cx.listener(|this, e: &MouseDownEvent, _, cx| this.hold(Edge::Title, e, cx))).on_mouse_down(MouseButton::Right, cx.listener(|this, e: &MouseDownEvent, _, cx| { cx.stop_propagation(); this.menu(e.position, cx) })).flex().items_center().label(LG).text_color(c(0xf3e2bd))
                .map(|d| if crest { d.justify_center().child(shaded(TITLE.into())) } else { d.pl(px(52.)).pr(px(if folded { 102. } else { 130. })).child(div().min_w_0().truncate().child(TITLE)) }))
            .when(!folded, |d| d.child(div().absolute().top(px(8.)).right(px(102.)).child(info("window-keys", KEYS))))
            .child(div().placed("small").absolute().top(px(7.)).right(px(76.)).flex().items_center().justify_center().w(px(20.)).h(px(22.)).cursor_pointer().text_color(GOLD).hover(|s| s.text_color(GOLD_HI)).child(icon(if folded { '\u{f2d0}' } else { '\u{f068}' }, XS)).tooltip(tip(if folded { "Restore" } else { "Minimize" })).on_click(cx.listener(|this, _, _, cx| this.fold(cx))))
            .child(div().placed("close").absolute().top(px(7.)).right(px(if poe2 { 14. } else { 10. })).cursor_pointer().child(woke_ui::parts::bits::close_coin(woke_ui::look::art(poe2))).tooltip(tip("Close (Esc)")).on_click(cx.listener(|_, _, _, cx| cx.emit(CardEvent::Close))))
            .when(!folded, |d| d.children(edges).children(toast)).child(self.p.popups.clone())
    }
}

const TITLE: &str = "Filter rule for this item";
const KEYS: &str = "Keys and mouse in this window\n- Ctrl + Z: Undo\n- Ctrl + Y: Redo\n- Ctrl + S: Save\n- Double-click: The title: minimize";
/// "Briskwrap Rhoahide Coat": the name on top, the base under it.
fn named(f: &Facts) -> (&str, &str) {
    let full: &str = if f.name.is_empty() { f.base_type.as_deref().unwrap_or_default() } else { &f.name };
    let split = matches!(f.rarity.as_deref(), Some("Unique" | "Rare")).then_some(()).and(f.base_type.as_deref()).and_then(|b| Some((full.strip_suffix(b)?.strip_suffix(' ')?, b)));
    split.unwrap_or((full, ""))
}

/// Opens the editor's page that owns a rule. Some: it has none, and what to say.
pub fn land(filter: &Entity<Filter>, nav: &Entity<Nav>, rule: &Rule, row: Option<&Row>, cx: &mut App) -> Option<String> {
    let f = filter.read(cx);
    let poe2 = f.poe2();
    // An item's own rule belongs to the rule it was made from.
    let mut rule = rule.clone();
    if let Some(e) = rule.edit_id.filter(|_| rule.own()).and_then(|id| f.cfg.edits.iter().find(|e| e.id == id)) && let What::Item { tier, .. } = &e.what {
        (rule.kind, rule.tier) = (e.rule.clone(), tier.clone());
    }
    let go = |tab: Tab, loot: Option<Loot>, find: Option<SharedString>, cx: &mut App| nav.update(cx, |n, cx| { n.go(tab, loot, cx); n.search(find.unwrap_or_default(), cx) });
    match altf::spot(&rule, row) {
        Spot::Row(kind, name) => go(Tab::Loot, Some(Loot::Priced(kind)), Some(name.to_string().into()), cx),
        Spot::Section(cat) => { go(Tab::Loot, Some(Loot::Priced(cat.kind())), None, cx); nav.update(cx, |n, cx| n.open(cat.kind(), Focus::Section(cat), cx)) }
        Spot::Kind(kind) => go(Tab::Loot, Some(Loot::Priced(kind)), None, cx),
        Spot::Recipes => go(Tab::Loot, Some(Loot::Recipes), None, cx),
        Spot::Chancing => go(Tab::Loot, Some(Loot::Chancing), None, cx),
        Spot::Maps => go(Tab::Loot, Some(if poe2 { Loot::Waystones } else { Loot::Priced(Kind::Maps) }), None, cx),
        Spot::Rares | Spot::Flasks => {
            go(Tab::Gear, None, None, cx);
            let page = match rule.tier.as_str() { t if t.starts_with("flasktinc") => Gear::Tinctures, t if t.starts_with("flaskcharm") => Gear::Charms, t if t.starts_with("flasklm") => Gear::LifeMana, t if t.starts_with("flask") => Gear::Flasks, _ => Gear::Rares };
            nav.update(cx, |n, cx| n.pick_gear(page, cx));
        }
        Spot::Levelling => {
            let tile = rule.class.as_ref().filter(|_| rule.kind != woke_loot::build_rules::TYPE).and_then(|c| crate::pages::levelling::tile_of(filter.read(cx), c));
            go(Tab::Loot, Some(Loot::Levelling), None, cx);
            nav.update(cx, |n, cx| { n.focus = tile; cx.notify() })
        }
        Spot::Own => go(Tab::Loot, Some(Loot::OwnRules), None, cx),
        Spot::Style => go(Tab::Style, None, None, cx),
        Spot::Nowhere => return Some(format!("{} has no page of its own", woke_loot::names::rule_label(f.game, &rule.kind, &rule.tier))),
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_pulled_edge_moves_alone() {
        let g = |edge| Grab { edge, from: Point::default(), moved: point(px(10.), px(10.)), size: (432., 400.) };
        assert_eq!(pulled(&g(Edge::Right), (50., 99.), None, false, (900., 900.)), ((482., None), point(px(10.), px(10.))));
        // At the right the card hangs from that side, and it's always centred down.
        assert_eq!(pulled(&g(Edge::Corner), (50., 40.), None, true, (900., 900.)), ((482., Some(440.)), point(px(60.), px(30.))));
        assert_eq!(pulled(&g(Edge::Bottom), (50., -900.), None, false, (900., 900.)).0, (432., Some(LEAST.1)));
    }
    #[test]
    fn a_name_over_its_base() {
        let f = |name: &str, base: &str, rarity: &str| Facts { name: name.into(), base_type: Some(base.into()), rarity: Some(rarity.into()), ..Default::default() };
        assert_eq!(named(&f("Briskwrap Rhoahide Coat", "Rhoahide Coat", "Rare")), ("Briskwrap", "Rhoahide Coat"));
        assert_eq!(named(&f("Leather Belt", "Leather Belt", "Unique")), ("Leather Belt", ""));
        assert_eq!(named(&f("Heated Iron Ring", "Iron Ring", "Magic")), ("Heated Iron Ring", ""));
    }
}
