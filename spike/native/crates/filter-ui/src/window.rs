//! The editor's window (FilterEditor.vue): title bar, tabs, search, the page, the foot.
use woke_ui::places::Placed as _;
use crate::all_loot::all_loot;
use crate::finder::Finder;
use crate::footer::{footer, woke_reload::Reload};
use crate::model::{Filter, FilterEvent};
use crate::nav::{Loot, Nav, Tab};
use crate::pages::{self, PageCx};
use crate::parts::bits::{NONE, empty, ghost, info, keys};
use crate::parts::on;
use woke_ui::parts::moves;
use crate::parts::popup::{Popups, item, menu};
use crate::parts::reach::{ByKey, typing, walk};
use crate::share_box::ShareBox;
use crate::tour::{self, Sample, Tour};
use crate::{new_file, profiles, rail};
use gpui::{AnyView, Context, Entity, EventEmitter, FocusHandle, Focusable, KeyDownEvent, MouseButton, SharedString, Subscription, Window, bounds, canvas, div, point, prelude::*, px, size};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;
use woke_loot::cats::Kind;
use woke_loot::history::Part;
use woke_ui::art;
use woke_ui::parts::states::skeleton_of;
use woke_ui::text_input::{Field, FieldEvent};
use crate::look::*;
use woke_ui::widgets::{button, picture, shaded, tip};

/// 68rem wide; as tall as 85% of the game's window, at most this.
pub const SIZE: (f32, f32) = (1088., 860.);

pub enum EditorEvent { Close, /** To its title bar alone, or back. */ Small, /** Back to its own size, where it stands. */ OwnSize, /** The mouse went down on the title bar: whoever shows the window moves it. */ Bar(gpui::MouseDownEvent) }
const KEYS: &str = "Keys and mouse in this window\n- Ctrl + Z: Undo\n- Ctrl + Y: Redo\n- Ctrl + S: Save\n- Tab: To the next button; Enter presses it, arrow keys move a slider\n- Mouse back: Back\n- Double-click: The title: minimize";
const BAR: f32 = 40.;
/// Its title bar alone, and as wide.
pub const SMALL: (f32, f32) = (256., BAR);
/// What a note's Undo puts back.
#[derive(Clone)]
enum Undo { Settings(Arc<Part>, usize), Level(crate::follow::Back) }

pub struct Editor {
    p: PageCx,
    pages: HashMap<(Tab, Loot), AnyView>,
    ask: Entity<profiles::Ask>,
    share: Entity<ShareBox>,
    tour: Entity<Tour>,
    find: Entity<Field>,
    finder: Entity<Finder>,
    focus: FocusHandle,
    /// The keyboard was in here at the last draw.
    had: bool,
    toast: Option<(SharedString, Option<Undo>)>,
    toast_at: std::time::Instant,
    toasts: usize,
    /// The filter right after what the note is about: its Undo is for that alone.
    then: Option<(u64, Part, usize)>,
    /// Its title bar alone. Whoever shows the window sets both.
    pub small: bool,
    /// It was given another size.
    pub sized: bool,
    _subs: Vec<Subscription>,
}
impl EventEmitter<EditorEvent> for Editor {}
impl Focusable for Editor { fn focus_handle(&self, _: &gpui::App) -> FocusHandle { self.focus.clone() } }

impl Editor {
    pub fn new(filter: Entity<Filter>, reload: Option<Reload>, window: &mut Window, cx: &mut Context<Self>) -> Editor {
        filter.update(cx, |f, _| f.reloads_with(reload));
        let popups = cx.new(|cx| Popups::new(&filter, cx));
        let nav = cx.new(|_| Nav::default());
        let find = cx.new(|cx| Field::new("Find any item, or paste one", window, cx));
        let ask = profiles::new(cx);
        let p = PageCx { filter: filter.clone(), popups: popups.clone(), nav: nav.clone() };
        let (share, tour) = (cx.new(|_| ShareBox::new(p.clone())), cx.new(|_| Tour::new(p.clone())));
        let subs = vec![
            cx.observe(&filter, |this, f, cx| {
                let f = f.read(cx);
                // Changed again since: that Undo would throw the later changes away.
                if this.then.as_ref().is_some_and(|(p, part, level)| (*p, *level) != (f.profiles.active(), f.cfg.level) || !f.is_now(part)) {
                    this.then = None;
                    if let Some(t) = &mut this.toast { t.1 = None }
                }
                cx.notify()
            }),
            cx.observe(&popups, |_, _, cx| cx.notify()),
            cx.observe(&ask, |_, _, cx| cx.notify()),
            cx.observe(&share, |_, _, cx| cx.notify()),
            cx.observe(&tour, |_, _, cx| cx.notify()),
            cx.observe(&nav, |this, nav, cx| {
                let q = nav.read(cx).query.clone();
                if this.find.read(cx).text().trim() != q.as_ref() { this.find.update(cx, |f, cx| f.set(&q, cx)) }
                // A rule's tile on Levelling: its page brings it in sight.
                if matches!(nav.read(cx).focus, Some(crate::nav::Focus::Tile(_))) { this.tour.update(cx, |t, cx| t.point_at(crate::show_me::FOCUS, cx)) }
                cx.notify();
            }),
            cx.subscribe(&find, |this, find, e: &FieldEvent, cx| if matches!(e, FieldEvent::Changed) {
                let q = find.read(cx).text().trim().to_string();
                this.p.nav.update(cx, |n, cx| n.search(q.into(), cx));
            }),
            cx.subscribe(&filter, |this, _, e: &FilterEvent, cx| match e {
                FilterEvent::Toast(t) => this.say(t.clone(), None, cx),
                FilterEvent::Steps(t) => this.say_for(crate::STEPS_STAY, t.clone(), None, cx),
                FilterEvent::Undoable(t, part, level) => this.say(t.clone(), Some(Undo::Settings(part.clone(), *level)), cx),
                FilterEvent::Switched(t, back) => this.say(t.clone(), Some(Undo::Level(*back)), cx),
                FilterEvent::Written(_) | FilterEvent::Rested => {}
            }),
        ];
        // What had the keyboard went away with its page: the window keeps the keys, so Ctrl+Z still works.
        let lost = cx.on_focus_lost(window, |this: &mut Self, window, cx| if std::mem::take(&mut this.had) { window.focus(&this.focus, cx) });
        let subs = subs.into_iter().chain([lost]).collect();
        let finder = cx.new(|cx| Finder::new(&p, &find, window, cx));
        Editor { p, pages: HashMap::new(), ask, share, tour, find, finder, focus: cx.focus_handle(), had: false, toast: None, toast_at: std::time::Instant::now(), toasts: 0, then: None, small: false, sized: false, _subs: subs }
    }
    /// The window was closed: it doesn't take the keyboard back, or every key would end in nothing.
    pub fn put_away(&mut self) { self.had = false }
    pub fn filter(&self) -> &Entity<Filter> { &self.p.filter }
    pub fn search_box(&self) -> &Entity<Field> { &self.find }
    pub fn nav(&self) -> &Entity<Nav> { &self.p.nav }
    pub fn tour(&self) -> &Entity<Tour> { &self.tour }
    /// Closed for a while: its pages are made anew when it opens. Where you were and what you typed in the search stay.
    pub fn rest(&mut self, cx: &mut Context<Self>) {
        self.pages.clear();
        self.finder.update(cx, |f, _| f.rest());
    }
    /// The open menu's place, which can lie past the window's edge.
    pub fn popup_at(&self, cx: &gpui::App) -> Option<gpui::Bounds<gpui::Pixels>> { self.p.popups.read(cx).place() }
    pub fn share(&self) -> &Entity<ShareBox> { &self.share }
    /// What opens the Alt+F card on an item's text, for the help page.
    pub fn show_samples(&mut self, by: Sample, cx: &mut Context<Self>) { self.tour.update(cx, |t, _| t.sample = Some(by)) }
    /// The page that owns a rule, from the Alt+F card.
    pub fn go_to(&mut self, rule: &crate::altf::Rule, row: Option<&woke_loot::rows::Row>, cx: &mut Context<Self>) {
        if let Some(t) = crate::card::land(&self.p.filter, &self.p.nav, rule, row, cx) { self.say(t.into(), None, cx) }
    }
    /// What's new's Show me: the tab a line is about, and a flash on its spot.
    pub fn show_me(&mut self, spot: &str, cx: &mut Context<Self>) {
        let game = self.p.filter.read(cx).game;
        let Some((to, mark)) = crate::show_me::of(spot, game) else { return };
        self.p.popups.update(cx, |p, cx| p.close(cx));
        self.p.nav.update(cx, |n, cx| crate::show_me::go(n, to, mark, cx));
        self.tour.update(cx, |t, cx| t.point_at(mark, cx));
    }
    /// Closes what is open over the page. False: nothing was.
    pub fn back_out(&mut self, cx: &mut Context<Self>) -> bool {
        if self.p.popups.read(cx).any() { self.p.popups.update(cx, |p, cx| p.close(cx)); return true }
        if self.tour.read(cx).help_open() { self.tour.update(cx, |t, cx| t.toggle_help(cx)); return true }
        if self.ask.read(cx).any() { self.ask.update(cx, |a, cx| a.stop(cx)); return true }
        if self.share.read(cx).is_open() { self.share.update(cx, |s, cx| s.close(cx)); return true }
        self.tour.update(cx, |t, cx| t.closed(cx));
        false
    }
    /// Shows the steps for a new file, as after its first save.
    pub fn show_new_file(&mut self, cx: &mut Context<Self>) { self.p.filter.update(cx, |f, cx| f.show_new_file(cx)) }
    fn say(&mut self, t: SharedString, undo: Option<Undo>, cx: &mut Context<Self>) { self.say_for(Duration::from_secs(5), t, undo, cx) }
    fn say_for(&mut self, stays: Duration, t: SharedString, undo: Option<Undo>, cx: &mut Context<Self>) {
        let f = self.p.filter.read(cx);
        self.then = undo.is_some().then(|| (f.profiles.active(), f.settings_now(), f.cfg.level));
        (self.toast, self.toast_at) = (Some((t, undo)), std::time::Instant::now());
        self.toasts += 1;
        let mine = self.toasts;
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(stays).await;
            let _ = this.update(cx, |this, cx| if this.toasts == mine { this.toast = None; cx.notify() });
        }).detach();
        cx.notify();
    }
    fn key(&mut self, e: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let k = &e.keystroke;
        if k.key == "tab" && !k.modifiers.control && !k.modifiers.alt { walk(&self.focus, k.modifiers.shift, window, cx); return cx.stop_propagation() }
        if !k.modifiers.control || k.modifiers.alt { return }
        if k.key == "s" {
            if !e.is_held { self.p.filter.update(cx, |f, cx| if f.dirty() && !f.saving { f.save(cx) }) }
            return cx.stop_propagation()
        }
        if self.undo_key(e, window, cx) { cx.stop_propagation() }
    }
    /// Undo and redo by key, wherever the keyboard is while this window is up. False: not one of them.
    pub fn undo_key(&mut self, e: &KeyDownEvent, window: &Window, cx: &mut Context<Self>) -> bool {
        let (k, m) = (e.keystroke.key.as_str(), e.keystroke.modifiers);
        // A box being typed in keeps Undo to itself.
        if !m.control || m.alt || typing(window) { return false }
        match (k, m.shift) {
            // The note's own Undo knows more: it brings the Strictness back too.
            ("z", false) => if !self.undo_note(cx) { self.p.filter.update(cx, |f, cx| f.undo(cx)) },
            ("z", true) | ("y", _) => self.p.filter.update(cx, |f, cx| f.redo(cx)),
            _ => return false,
        }
        true
    }
    /// When its note with an Undo came up.
    pub fn undo_since(&self) -> Option<std::time::Instant> { self.toast.as_ref().filter(|t| t.1.is_some()).map(|_| self.toast_at) }
    /// The Undo of its note. False: none is up.
    pub fn undo_note(&mut self, cx: &mut Context<Self>) -> bool {
        let Some((_, Some(undo))) = self.toast.take_if(|t| t.1.is_some()) else { return false };
        self.take_back(&undo, cx);
        true
    }
    fn take_back(&mut self, undo: &Undo, cx: &mut Context<Self>) {
        self.toast = None;
        self.p.filter.update(cx, |f, cx| match undo { Undo::Settings(p, level) => f.put_back(p, *level, cx), Undo::Level(b) => f.undo_switch(*b, cx) });
        cx.notify();
    }
    /// The title bar: held, it moves the window.
    fn bar(&self, cx: &mut Context<Self>) -> gpui::Div {
        div().absolute().top_0().left_0().right_0().h(px(BAR)).flex().items_center().justify_center().label(LG).text_color(c(0xf3e2bd)).child(shaded("Loot filter".into()))
            .on_mouse_down(MouseButton::Left, cx.listener(|_, e: &gpui::MouseDownEvent, _, cx| cx.emit(if e.click_count == 2 { EditorEvent::Small } else { EditorEvent::Bar(e.clone()) })))
            .on_mouse_down(MouseButton::Right, cx.listener(|this, e: &gpui::MouseDownEvent, _, cx| {
                cx.stop_propagation();
                let (me, popups, small, sized) = (cx.entity(), this.p.popups.clone(), this.small, this.sized);
                let inner = popups.clone();
                popups.update(cx, |p, cx| p.show("window-menu", e.position, cx, move |_, _| {
                    let tell = |what: fn() -> EditorEvent| { let me = me.clone(); on(move |(), _: &mut Window, cx: &mut gpui::App| me.update(cx, |_, cx| cx.emit(what()))) };
                    let mut all = vec![
                        item(if small { "Restore window" } else { "Minimize window" }, tell(|| EditorEvent::Small)).sign(if small { '\u{f2d0}' } else { '\u{f068}' }).into(),
                        item("Hide window", tell(|| EditorEvent::Close)).sign('\u{f00d}').into(),
                    ];
                    if sized && !small { all.push(item("Reset size", tell(|| EditorEvent::OwnSize)).sign('\u{f0e2}').into()) }
                    menu(&inner, all)
                }));
            }))
    }
    /// Minimize and close, at the bar's end.
    fn ends(&self, poe2: bool, cx: &mut Context<Self>) -> gpui::Div {
        let small = self.small;
        div().absolute().top(px(7.)).right(px(if poe2 { 14. } else { 10. })).h(px(22.)).flex().items_center().gap(px(6.))
            .child(div().placed("small").flex().items_center().justify_center().w(px(20.)).h_full().cursor_pointer().text_color(GOLD).hover(|s| s.text_color(GOLD_HI)).child(icon(if small { '\u{f2d0}' } else { '\u{f068}' }, XS)).tooltip(tip(if small { "Restore" } else { "Minimize" })).on_click(cx.listener(|_, _, _, cx| cx.emit(EditorEvent::Small))))
            .child(div().placed("close").cursor_pointer().child(picture(if poe2 { "poe2-ui/close.png" } else { "poe-ui/close.png" }, 22.)).tooltip(tip("Close (Esc)")).on_click(cx.listener(|_, _, _, cx| cx.emit(EditorEvent::Close))))
    }
    fn tabs(&self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let turns = woke_ui::parts::tabs::turns("filter-tabs", w, cx);
        let f = self.p.filter.read(cx);
        let (poe2, now, homeless, waits) = (f.poe2(), self.p.nav.read(cx).tab, f.homeless(), f.waiting());
        let gear = if poe2 { "Rare gear, charms and flasks by a score you tune, and base ranks" } else { "Rare gear, flasks and tinctures by a score you tune, base ranks and special gear" };
        let all = [
            (Tab::Loot, "Everything that drops, by what it is worth, with your own rules first"), (Tab::Gear, gear), (Tab::Style, "The look and sound of the whole filter"),
            (Tab::Prices, "How your filter follows poe.ninja prices: by itself or asking you first, and what moved each day"), (Tab::Preview, "How drops look with your filter as it is now"),
            (Tab::Legend, "Every class from Small to Tink, with its map icon"), (Tab::History, "Your changes, and your earlier saves"),
        ];
        div().relative().child(tour::mark("tabs")).flex().flex_none().px(px(8.)).gap(px(2.)).border_b_1().border_color(LINE).children(all.map(|(t, says)| {
            let (lit, nav, turns) = (t == now, self.p.nav.clone(), turns.clone());
            let name = rail::name_of(t, Loot::OwnRules, poe2);
            let n = match t { Tab::History => homeless, Tab::Prices => waits, _ => 0 };
            let spot = match t { Tab::Gear => Some("tab-gear"), Tab::Preview => Some("tab-preview"), _ => None };
            div().placed(name).relative().children(spot.map(tour::mark)).flex().items_center().gap(px(5.)).px(px(11.)).py(px(6.)).label(MD).cursor_pointer().reach().border_b_2().border_color(if lit { ACCENT } else { NONE }).text_color(if lit { GOLD_HI } else { DIM }).hover(|s| s.text_color(FG))
                .child(if t == Tab::Loot { "Loot" } else { name }).when(n > 0, |d| d.child(waiting(n)))
                .tooltip(tip(says)).on_click(move |_, _, cx| {
                    // These two are big, and just show.
                    if !lit && !matches!(t, Tab::Loot | Tab::Gear) { turns(t as usize > now as usize, cx) }
                    nav.update(cx, |n, cx| n.pick_tab(t, cx))
                })
        }))
    }
    /// Its problems, over the page.
    fn banner(&self, cx: &Context<Self>) -> Option<impl IntoElement + use<>> {
        let f = self.p.filter.read(cx);
        let bar = crate::warning;
        let text = match (&f.error, f.homeless()) {
            (Some(e), _) => e.to_string(),
            (None, 0) if f.rejected => "The game would reject this filter as it is. See History for the rule to fix.".into(),
            (None, 0) if f.game_failed() => return Some(bar("The game couldn't load your filter last time it tried. In Options › Game, press Reload next to Item Filter, then reload it here. Still failing? Save again; the syntax check will name the rule if one is broken.".into())),
            (None, 0) if let Some(why) = f.says_it_waits() => return Some(bar(why)),
            (None, 0) => {
                let filter = self.p.filter.clone();
                let text = format!("Your changes won't show in game: it's using \"{}\", not your saved copy \"{}\".", f.wrong_in_game()?, new_file::listed_as(&f.file()));
                return Some(bar(text).children(f.reload().map(|_| crate::banner_button("use-mine").child("Use mine in game").on_click(move |_, _, cx| filter.update(cx, |f, cx| f.reload_now(cx))))));
            }
            (None, n) => if n == 1 { "1 of your changes does nothing in this filter. See History.".into() } else { format!("{n} of your changes do nothing in this filter. See History.") },
        };
        let nav = self.p.nav.clone();
        Some(bar(text).child(ghost("review").child("Review changes").on_click(move |_, _, cx| nav.update(cx, |n, cx| n.go(Tab::History, None, cx)))))
    }
}

/// How many things wait on a tab: a small gold badge, not a figure.
fn waiting(n: usize) -> gpui::Div {
    div().flex().flex_none().items_center().justify_center().min_w(woke_ui::look::tall(15.)).h(woke_ui::look::tall(15.)).px(px(3.5)).rounded_full().bg(ACCENT).num(XS).line_height(woke_ui::look::tall(15.)).text_color(c(0x17130c)).child(n.to_string())
}
/// Grey rows in the shape of the Loot tab: the list, the page, what stands beside it.
fn loading() -> impl IntoElement {
    div().placed("filter-loads").flex().flex_1().min_h_0().overflow_hidden()
        .child(skeleton_of("loads-list", 10, true).w(woke_ui::look::wide(224.))).child(skeleton_of("loads-page", 8, false).flex_1().min_w_0()).child(skeleton_of("loads-side", 5, false).w(woke_ui::look::wide(304.)))
}

impl Render for Editor {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        tour::frame(cx);
        woke_ui::look::draws(self.p.filter.read(cx).poe2());
        self.had = self.focus.contains_focused(window, cx);
        let (tab, loot, behind) = { let n = self.p.nav.read(cx); (n.tab, n.loot, n.behind().1) };
        let f = self.p.filter.read(cx);
        let (set, dirty, ready, failed) = (woke_ui::look::art(f.poe2()), f.dirty(), f.ready(), f.error.is_some());
        let poe2 = f.poe2();
        let opens = f.hotkey("editorHotkey").map(str::to_owned);
        if self.small {
            return div().placed("loot-filter").track_focus(&self.focus).on_key_down(cx.listener(Self::key)).relative().w(px(SMALL.0)).h(px(SMALL.1)).bg(PANEL_SOLID).occlude()
                .child(canvas(|_, _, _| (), move |b, _, w, _| art::title_bar(w, set, b)).absolute().size_full())
                .child(self.bar(cx)).child(self.ends(poe2, cx)).child(self.p.popups.clone())
        }
        // The Loot pages are told apart; the other tabs are one page each.
        let key = (tab, if tab == Tab::Loot { loot } else { Loot::Priced(Kind::Currency) });
        let body = if !ready && !failed { loading().into_any_element() } else if !ready { div().flex().flex_col().flex_1().child(empty("The filter couldn't be read. Press Retry, or open the filter folder and check the file."))
            .map(|d| { let f = self.p.filter.clone(); d.items_center().pb(px(120.)).child(div().flex().gap(px(8.)).child(button("retry").child("Retry").on_click(move |_, _, cx| f.update(cx, |f, cx| f.retry(cx)))).child(crate::footer::folder(&self.p.filter, cx).child("Open filter folder"))) }).into_any_element() } else {
            if !self.pages.contains_key(&key) { let v = pages::view(tab, loot, &self.p, window, cx); self.pages.insert(key, v); }
            let page = div().relative().child(tour::mark("page")).flex_1().min_w_0().min_h_0().child(gpui::selectable("words", self.pages[&key].clone()));
            if tab == Tab::Loot {
                let top = all_loot(&self.p, window, cx);
                div().flex().flex_col().flex_1().min_h_0().child(top).child(div().flex().flex_1().min_h_0().child(rail::rail(&self.p, cx)).child(page)).into_any_element()
            } else { woke_ui::parts::tabs::page("filter-tabs", div().flex().flex_1().min_h_0().child(page), window, cx).into_any_element() }
        };
        let back = behind.map(|(t, l)| {
            let (name, nav) = (rail::name_of(t, l, poe2), self.p.nav.clone());
            ghost("back").child(icon('\u{f060}', XS)).child(name).tooltip(tip(format!("Back to {name} (mouse back button)"))).on_click(move |_, _, cx| nav.update(cx, |n, cx| n.back_out(cx)))
        });
        let tools = div().flex().flex_none().items_center().gap(px(8.)).px(px(12.)).py(px(6.)).children(back).child(self.finder.clone());
        let note = self.toast.clone().map(|(t, undo)| moves::note(self.toasts as u64, div().absolute().bottom(px(62.)).left_0().right_0().flex().justify_center().child(
                div().flex().items_center().gap(px(10.)).max_w(px(560.)).px(px(12.)).py(px(7.)).bg(TIP_BG).border_1().border_color(ACCENT).rounded(px(3.)).num(SM).occlude().child(div().min_w_0().child(t))
                    .children(undo.map(|undo| ghost("toast-undo").child(icon('\u{f0e2}', XS)).child("Undo").on_click(cx.listener(move |this, _, _, cx| {
                        this.take_back(&undo, cx);
                    }))))))).into_iter().collect();
        let note = moves::come_and_go("note", note, window, cx);
        let nav = self.p.nav.clone();
        div().placed("loot-filter").track_focus(&self.focus).on_key_down(cx.listener(Self::key)).on_mouse_down(MouseButton::Navigate(gpui::NavigationDirection::Back), move |_, _, cx| nav.update(cx, |n, cx| n.back(cx)))
            .relative().size_full().border_1().border_color(c(0)).text_color(FG).num(MD).occlude()
            .when(dirty, |d| d.shadow(vec![shadow(0., 0., 0., 2., ACCENT, false), shadow(0., 0., 18., 0., ca(0xc8a565, 0.45), false)]))
            .child(art::floor(set))
            .child(div().absolute().top(px(40.)).left(px(11.)).right(px(11.)).bottom(px(11.)).flex().flex_col().overflow_hidden().bg(woke_ui::look::VEIL)
                .child(self.tabs(window, cx)).child(tools).children(self.banner(cx)).child(body).child(footer(&self.p, cx)))
            .child(canvas(|_, _, _| (), move |b, _, w, _| {
                if let Some(img) = set.get("frame") { art::frame(w, &img, b, 44., set.frame_width()) }
                let bar = bounds(b.origin, size(b.size.width, px(BAR)));
                art::title_bar(w, set, bar);
                let name = crate::title_width("Loot filter", w);
                art::crest(w, set, bounds(point(bar.center().x - px(name / 2.), bar.origin.y + px(14.)), size(px(name), px(10.))));
            }).absolute().size_full())
            .child(self.bar(cx))
            .child(div().absolute().top_0().right(px(64.)).h(px(40.)).flex().items_center().gap(px(8.)).children(opens.map(|k| div().placed("opens").child(keys(&k)).tooltip(tip(format!("Opens with {k}"))))).child(info("window-keys", KEYS)).child(profiles::switcher(&self.p, &self.ask, &self.share, cx)).children(ready.then(|| self.tour.update(cx, |t, cx| t.button(cx)))))
            .child(self.ends(poe2, cx))
            .child(tour::mark("window")).child(self.tour.clone())
            .child(div().absolute().top(px(40.)).right(px(64.)).child(self.share.clone()))
            .children(note)
            .child(self.p.popups.clone())
    }
}
