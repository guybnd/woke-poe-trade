//! An item's pages, a tab each, with the saved ones. A page loads when its tab
//! is first opened, and keeps its place while you look at another.
use super::{ItemInfoWindow, PAD};
use crate::bookmarks::{Bookmark, found};
use crate::feature::{Do, KIND, Shown};
use crate::links::{Named, Site as Of, Tab};
use gpui::{AnyElement, App, Context, Div, Entity, SharedString, Subscription, Window, div, prelude::*, px};
use std::collections::BTreeMap;
use std::time::{Duration, Instant};
use woke_ui::parts::bits::{icon_button, keys};
use woke_ui::parts::look::*;
use woke_ui::parts::on;
use woke_ui::parts::search::search;
use woke_ui::parts::states::{empty_with, list_row, no_match, sign, skeleton};
use woke_ui::parts::tabs::{page, tab, tabs};
use woke_ui::places::{Placed as _, word};
use woke_ui::text_input::{Field, FieldEvent};
use woke_ui::widgets::button;
use woke_window::Say;
use woke_window::site::{Site, SiteEvent, pane};

fn glyph(t: Tab) -> char { match t { Tab::Site(Of::Wiki) => '\u{f02d}', Tab::Site(Of::Poedb) => '\u{f1c0}', Tab::Site(Of::Coe) => '\u{f6e3}', Tab::Page => '\u{f02e}', Tab::Bookmarks => '\u{f005}' } }

struct Open { site: Entity<Site>, _heard: [Subscription; 2] }
pub(super) struct Pages {
    pub visit: u32,
    /// None: only the saved pages.
    pub item: Option<Named>,
    poe2: bool,
    pub tab: Tab,
    asked: Option<Of>,
    open: BTreeMap<Tab, Open>,
    /// The saved one that has a tab.
    page: Option<Bookmark>,
    pub typed: Entity<Field>,
    jumped: Instant,
}
impl Pages {
    pub fn new(visit: u32, item: Option<Named>, poe2: bool, tab: Tab, typed: Entity<Field>) -> Pages {
        Pages { visit, item, poe2, tab, asked: if let Tab::Site(s) = tab { Some(s) } else { None }, open: BTreeMap::new(), page: None, typed, jumped: Instant::now() }
    }
    pub fn sites(&self) -> &'static [Of] { self.item.as_ref().map_or(&[], |i| i.sites(self.asked)) }
    /// Where its tab starts.
    fn home(&self, t: Tab) -> Option<String> { match t { Tab::Site(s) => Some(self.item.as_ref()?.url(s, self.poe2)), Tab::Page => Some(self.page.as_ref()?.url.clone()), Tab::Bookmarks => None } }
    fn site(&self) -> Option<&Entity<Site>> { self.open.get(&self.tab).map(|o| &o.site) }
    /// The page that is seen: where the player went on it, if that is a web page.
    pub fn url(&self, cx: &App) -> Option<String> { let home = self.home(self.tab)?; Some(self.site().map(|s| s.read(cx).url().to_string()).filter(|u| woke_pages::desk::is_web(u)).unwrap_or(home)) }
    pub fn title(&self, cx: &App) -> String { self.site().map(|s| s.read(cx).title().to_string()).unwrap_or_default() }
    pub fn jumped(&mut self) { self.jumped = Instant::now() }
    pub fn since(&self) -> Duration { self.jumped.elapsed() }
    pub fn keys(&self, s: &Shown, cx: &mut App) { for o in self.open.values() { o.site.update(cx, |site, cx| site.keys(s.keys.all(), cx)) } }
    pub fn pick(&mut self, t: Tab, s: &Shown, cx: &mut Context<ItemInfoWindow>) {
        self.tab = t;
        let Some(url) = self.home(t).filter(|_| !self.open.contains_key(&t)) else { return };
        let site = Site::new(KIND, cx);
        site.update(cx, |site, cx| { site.keys(s.keys.all(), cx); site.go(url, cx) });
        let heard = cx.subscribe(&site, |this, _, e: &SiteEvent, cx| if let SiteEvent::Key(key) = e { this.pressed(key, false, cx); });
        self.open.insert(t, Open { _heard: [cx.observe(&site, |_, _, cx| cx.notify()), heard], site });
    }
    /// A saved one, in the tab they share.
    fn saved(&mut self, b: &Bookmark, s: &Shown, cx: &mut Context<ItemInfoWindow>) {
        self.page = Some(b.clone());
        if let Some(o) = self.open.get(&Tab::Page) { o.site.update(cx, |site, cx| if site.url() != b.url || site.failed() { site.go(b.url.clone(), cx) }) }
        self.pick(Tab::Page, s, cx);
    }
}

impl ItemInfoWindow {
    pub(super) fn drawn(&self, root: Div, s: &Shown, w: &mut Window, cx: &mut Context<Self>) -> Div {
        let Some(p) = &self.pages else { return root };
        let named = |t: Tab| -> SharedString { match t { Tab::Site(s) => s.name().into(), Tab::Page => p.page.as_ref().map_or(SharedString::default(), |b| b.name.clone().into()), Tab::Bookmarks => "Bookmarks".into() } };
        let all = p.sites().iter().map(|s| Tab::Site(*s)).chain(p.page.is_some().then_some(Tab::Page)).chain([Tab::Bookmarks]).map(|t| {
            let it = tab(t, short(&named(t))).sign(glyph(t)).keys(s.keys.of(t).map(String::from));
            if t == Tab::Bookmarks && !s.bookmarks.is_empty() { it.count(s.bookmarks.len()) } else { it }
        }).collect();
        let me = cx.entity().downgrade();
        let row = tabs("pages", &p.tab, all, woke_ui::look::art(self.at.poe2), on(move |t: Tab, _: &mut Window, cx: &mut App| { let _ = me.update(cx, |this, cx| this.pick(t, cx)); }), w, cx);
        let inside = if p.tab == Tab::Bookmarks { self.list(p, s, w, cx) } else { self.page(p, named(p.tab), cx) };
        let hint = |k: &str, words: &'static str| div().flex().flex_none().items_center().gap(px(5.)).child(keys(k)).child(words);
        let foot = div().flex().flex_none().items_center().gap(px(12.)).px(px(PAD)).py(px(4.)).border_t_1().border_color(LINE).num(SM).text_color(DIM)
            .children(s.keys.of(p.tab).filter(|_| p.tab != Tab::Bookmarks).map(|k| hint(k, "Your browser"))).child(hint("Esc", "Back to game"));
        root.child(div().flex_none().pt(px(6.)).child(row)).child(page("pages", inside, w, cx)).child(foot)
    }
    fn page(&self, p: &Pages, name: SharedString, cx: &mut Context<Self>) -> Div {
        let room = div().placed("page").relative().flex().flex_col().flex_1().min_h_0();
        let Some(site) = p.site() else { return div().flex().flex_1() };
        let (now, again) = (site.read(cx), site.clone());
        // Its address, for a test: a page draws itself.
        let url = now.url().to_string();
        let room = room.children(word(|| url.clone()));
        if now.failed() {
            let buttons: Vec<AnyElement> = vec![
                button("page-again").child("Try again").on_click(move |_, _, cx| again.update(cx, |s, cx| { let to = s.url().to_string(); s.go(to, cx) })).into_any_element(),
                button("page-out").child("Open in your browser").on_click(cx.listener(|this, _, _, cx| this.out(cx))).into_any_element(),
            ];
            return div().flex().flex_col().flex_1().min_h_0().child(room.items_center().justify_center().child(empty_with(Some(sign(glyph(p.tab))), format!("{name} didn't load"), buttons)))
        }
        // The page lies over what is drawn under its pane, once it has something to show.
        let line = div().flex_none().h(px(2.)).when(now.loads(), |d| d.bg(gpui::Rgba { a: 0.6, ..ACCENT }));
        div().flex().flex_col().flex_1().min_h_0().child(line).child(room.when(now.loads(), |d| d.child(div().absolute().top_0().left_0().right_0().pt(px(8.)).child(skeleton("page-rows", 7)))).child(pane(site, cx).flex_1()))
    }
    fn list(&self, p: &Pages, s: &Shown, w: &mut Window, cx: &mut Context<Self>) -> Div {
        let room = div().flex().flex_col().flex_1().min_h_0();
        if s.bookmarks.is_empty() { return room.child(empty_with(Some(sign('\u{f005}')), "No bookmarks yet. Press the star on a page to save it here.", vec![])) }
        let typed = p.typed.read(cx).text().to_string();
        let rows = found(&s.bookmarks, &typed);
        let none = rows.is_empty().then(|| { let f = p.typed.clone(); no_match(&typed, None, on(move |(), _: &mut Window, cx: &mut App| f.update(cx, |f, cx| { f.set("", cx); cx.emit(FieldEvent::Changed) }))) });
        let rows: Vec<_> = rows.into_iter().map(|b| {
            let (it, gone, url) = (b.clone(), b.clone(), b.url.clone());
            let ends = vec![
                icon_button(SharedString::from(format!("bookmark-out-{}", b.id)), '\u{f35d}', "Open in your browser").on_click(cx.listener(move |this, _, _, cx| { cx.stop_propagation(); this.outside(&url, cx) })).into_any_element(),
                icon_button(SharedString::from(format!("bookmark-remove-{}", b.id)), '\u{f1f8}', "Remove").on_click(cx.listener(move |this, _, _, cx| { cx.stop_propagation(); this.remove(&gone, cx) })).into_any_element(),
            ];
            let me = cx.entity().downgrade();
            list_row(SharedString::from(format!("bookmark-{}", b.id)), p.page.as_ref().is_some_and(|o| o.id == b.id), div().min_w_0().truncate().children(word(|| b.name.clone())).child(b.name.clone()), Some(div().truncate().child(b.url.clone()).into_any_element()), ends,
                move |_, cx| { let _ = me.update(cx, |this, cx| { if let (Some(s), Some(p)) = (this.state(), &mut this.pages) { p.saved(&it, &s, cx) } cx.notify() }); })
        }).collect();
        room.child(div().flex().flex_none().px(px(PAD)).py(px(8.)).child(search(&p.typed, 0., w, cx))).child(div().id("bookmarks").flex().flex_col().flex_1().min_h_0().overflow_y_scroll().children(rows).children(none))
    }
    /// At once, with a way back.
    fn remove(&mut self, b: &Bookmark, cx: &mut Context<Self>) {
        let Some(at) = self.state().and_then(|s| s.bookmarks.iter().position(|o| o.id == b.id)) else { return };
        self.feature.act(Do::Remove(b.id));
        let (f, back) = (self.feature.clone(), b.clone());
        cx.emit(Say::Note(format!("Removed \"{}\"", b.name).into(), Some(on(move |(), _: &mut Window, _: &mut App| f.act(Do::Put(at, back.clone()))))));
    }
}
/// A saved page's name can be as long as a title.
fn short(name: &str) -> String { if name.chars().count() <= 34 { name.into() } else { format!("{}…", name.chars().take(32).collect::<String>().trim_end()) } }
